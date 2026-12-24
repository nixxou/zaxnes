# DuckTales — a new widescreen pack (lot WIDE-PARITY, new game)

Branch `feat/wn-ducktales` (worktree `C:/zaxbuild/wt-wn-ducktales`, from dev). Pack sources in
`zaxnes_zxpksources/ducktaleswide` (private repository, committed by the coordinator). First ROM:
**DuckTales (USA)**, mapper 2 (UNROM, 8 x 16 KiB PRG, CHR-RAM), vertical mirroring, data CRC-32
`EFB09075`. Other builds at the very end (owner rule: one ROM first).

## Step 1 — the disassembly (done)

`ducktaleswide/disasm`: the owner's byte-identical disassembly (from
`G:/LB/FakeCatalog/nes/ducktales-disasm`, 2026-12-24) with `SOURCE.txt`; `tools/check_disasm.py`
runs its `build.py` (the disassembler and rebuild check) in a temporary copy and checks it writes
the committed listings: `REBUILD: OK (byte-identical)`. Its HANDOFF.md is a first map; several of
its guesses are wrong (below), the findings here are from the code and traces.

## What the game does (read in the disassembly, checked with probes)

- **Camera:** `$F3:$F2` (screen of the grid row, pixel); `$2D` the grid index of the screen at the
  camera, `$F1` the grid row, `$F6` the level, `$F7` its tileset bank. The NMI writes `$FD/$FC`
  (0, the status bar at the top) then waits for sprite 0 and writes `$F2/$F0` and `$2000` with
  `$F3 & 1` (or `$2006` `$EE:$ED` during a vertical transition, `$E9` set): the playfield split.
- **Level layout:** a grid of screens per level (`$CE57,X` rows, `$CE61,X` width, pointer
  `$CF7F/$CF89,X`), `$FF` no screen. Screen `s` is 72 bytes at `$8000 + 72 s` of bank 4: 64 bytes
  of 32 x 32 metatiles (row first, 8 x 8), then 8 bytes of one bit per metatile (row byte, bit
  `$80 >> column`) choosing the second page of definitions. A 32 x 32 metatile is 4 bytes at
  `$B300 + $400 page + 4 m` of the tileset bank `$F7` (16 x 16 tiles, row first); a 16 x 16 tile
  `t` is CHR tiles `$BB00/$BC00/$BD00/$BE00 + t` (top left, top right, bottom left, bottom right),
  sub-palette `$BF00 + t` bits 0-1, collision bits 4-5. Checked: the decoded screen equals the
  nametables (rows 6-29; rows 0-5 of nametable 0 hold the status bar).
- **Columns:** the game draws 128 pixels ahead; the collision map `$0580` holds the two screens
  of the nametable ring (64 metatiles each).
- **Vertical moves** are transitions (`$C976`, `$E9` set): the camera scrolls a screen in a loop.
- **Objects:** 16 slots, slot 0 Scrooge; `$0700` flags (bit 7 active, bit 5 world object, bit 4
  hidden), `$0600` flags (bit 7 on the screen this frame, bit 6 facing), `$0710` kind,
  `$0720/$0730` x, `$0670` x fraction, `$0640` y (a screen y: no vertical camera), `$0650` the
  screen x for the sprites, `$07F0` the level list entry. AI loop: bank 6 `$8000` (slots 1-15, by
  kind); drawing and off-screen cull: bank 5 `$8000`/`$80BE` (an object more than 64 pixels off
  the screen is removed, one within 64 hidden and flagged off the screen); the sprite loop
  `$81DD`-`$8239` (8-bit x, 64 sprites).
- **Spawning:** bank 6 `$AEA0`: the level's list (per grid row, sorted by x) spawns an entry when
  it enters `[camera, camera + 255]` (`$AEA5`); `$B0AB` the edge spawner (one at a time, `$4F`):
  made at camera + 248 or camera + 8.
- **Distances:** player/object and object/object tests take the low byte of a 16-bit difference
  (`$D23E`, `$D2AD`, `$F383`, `$F3EC`, `$F460`, bank 6 `$80FB`): aliases past 256 pixels.
