# EverDrive N8 Pro file API (lot EVERDRIVE)

Branch `feat/everdrive`, worktree `C:/zaxbuild/wt-everdrive`, based on `feat/nes20db` 2bfebb8c.
Cargo target `G:/tmp/vte` (never shared with another worktree).

## Goal

Emulate the EverDrive N8 Pro I/O co-processor as seen from the NES CPU (`$40F0` FIFO data,
`$40F1` FIFO status, `$40FF` mapper status), with a host folder standing for the SD card, so that
homebrews written for the cart run: *Former Dawn* (800), the N8 builds of 220.1, *Hoverboots* (801).

Option: Off / Auto (default) / Always. Auto arms on the command handshake `2B D4 cmd cmd^FF`
written to `$40F0`, or on a `$40F0` write followed by a `$40F1`/`$40FF` read (the library's
`ed_fifo_flush`, which polls `$40F1` before any command). Before arming nothing changes.

## Sources

- `G:/3DSen/ext-tools/edn8-pro-pub` (krikzz, MIT, cloned 2026-12-15 with owner OK):
  - `edio/everdrive.c`, `everdrive.h`, `everdrive_asm.s`: commands, argument layouts, halt/DMA protocol.
  - `fpga/base_sv/base_io.sv`: register semantics (FIFO 2 KiB each way, `$40F1` = rxf_cp<<7 | rxf_pi<<6 | 1,
    `$40FF` = A0 | strobe<<3 | fpg_pend<<2 | mcu_pend<<1 | unlock, strobe toggles after each read).
  - `edio/edio.nes`: the official sample, built.
- Missing: the MCU firmware (error codes on edge cases, timings), the `registry.bin` format.

## Safety (owner, 2026-12-15)

The SD root is a jail: `..`, absolute paths, drive letters, reserved Windows names, trailing dots and
spaces, control characters are refused; the final path is checked against the canonical root
(symlinks/junctions included); a quota bounds total size and file count.

## Steps

1. [x] Wrong-header fix committed on feat/nes20db (2bfebb8c), base of this branch.
2. [x] Core module: registers, FIFOs, command parser, status, sys info, RTC.
3. [x] SD jail + file commands (open/read/write/close/seek/info/dir/mkdir/del/copy/move/crc/avb).
4. [x] Bus hook (write `$40F0` cold path, read flag), option, savestate.
5. [ ] Detection passes: dynamic over refroms + benches (log only), static over G:/ever (read only).
6. [x] Test ROM with the edio library (cc65 in G:/3DSen/tools/cc65), automated test.
7. [ ] Former Dawn, 220.1 N8, Hoverboots.
8. [ ] App option + libretro, docs, perf (callgrind, clean builds).

## Findings

- Former Dawn (`m800_6A927AE7`): own code at PRG `$3FD0E0`, no flush, sends `2B D4 CA 35` (file
  read) + 4-byte length 0x64, polls `$40F1` with a 0x8000 timeout, then its error screen.
  Reads `EDN8/sysdata/registry.bin` (path string at PRG `$3FD3B0`).
- Former Dawn v4.8 (Mesen build, header 800): its path length counts the terminating zero (FatFs reads a C string, fixed). The file API then answers (registry opens, status 00 A5), but the game stores the reply at $8000/$8001 and reads it back: it expects RAM there after writing $5011=, $5012, $5013. NintendulatorNRS's 800 has its registers at $4020-, so this build's 800 is a later MXM than the one NRS describes (the developers keep MXM-0 in a private Mesen fork, nesdev t=23679). Blocked on the mapper, not on the cart.

## The archive as the card (lot EVERDRIVE-ARCHIVE, 2026-12-15)

A game loaded from a `.zip` or `.7z` sees the archive's folder holding it as the SD card,
read-only, under the player's card (`systems/everdrive/sd`, or memory on a host without that
folder), which takes every write: a file of the archive the game writes to is copied up first,
so the archive is never changed. `ArchiveCard` in `everdrive/archive_card.rs`, fed by
`rom_file::everdrive_source`. A file is decompressed when the game first opens it and kept (128
MiB at most, oldest dropped first); nothing is read while the cart is not used, so a game that
never talks to the EverDrive behaves exactly as before. The archive's names go through the same
jail as the game's paths (an entry `../x` is not on the card); 64 MiB a file, 8192 files and the
card quota at most; a file that inflates to another size than its directory says is refused. The
archive's own files and folders cannot be deleted or renamed (`FR_DENIED`).

Checked: Former Dawn N8 Pro on an archive card of its release's files against the same folder as
a host card, 1500 frames, pixel-identical (scratch test). Unit tests: the jail, lazy reading,
copy-up, the inflate check, a real zip through `everdrive_source`.

On the web the release zip opens through the page's Open ROM. `?play=` with the studio's own
address cannot work: its server sends no `Access-Control-Allow-Origin`, so the browser refuses
the download, and the licence (all rights reserved) gives no right to host a copy.
