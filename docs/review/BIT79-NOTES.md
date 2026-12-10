# Bit-79 (BIT Corp, Taiwan, 1989): what its BIOS shows (2026-12-10)

Source: `BIT79.BIN` of the Inkbox archive (archive.org `bit-79-archive`, 2026-07-04),
CRC32 37568BAF, SHA-256 27a62ada59c8b52c1e1b18d51c700d4ef27256907452fe2a78676c2fdeadc085,
20480 bytes = 16 KiB PRG + 4 KiB CHR (as NintendulatorNRS's `dir.txt` names it). The user
supplies it, as the Disk System's BIOS. Read with a small 6502 disassembler; PRG at
`$C000-$FFFF` (vectors NMI `$C17A`, RESET `$C380`, IRQ `$C95A`).

Other sources: Hackaday 2026-07-06; assemblergames thread 5253 (16 KiB BASIC on a 27128, 4 KiB
font on a 2732, "pseudo PAL": Famicom timings, 50 Hz picture, as a Dendy); famicomplus blog
(2013): boot menu "1" BASIC, "2" the cartridge; ports A/V, RF, printer, cassette.

## Keyboard (`$C687`, called through `$C647`)

- Reset of the scan: write `$00` then `$02` to `$4016`.
- For each of 10 rows (`$0503` = 0..9):
  - latch: write `$03` then `$02` to `$4016` (D0 pulse, D1 held);
  - read 8 bits: 8 reads of `$4016`, the bit on **D1** (`LSR LSR` into carry), `ROL` into A:
    the first bit read ends in bit 7;
  - next row: write `$06` then `$02` to `$4016` (D2 pulse, D1 held).
- 1 = key down (a row of 0 is skipped). Key number = `row * 8 + bit` (bit 0 = the last read).
- Bit 4 of rows 1, 2, 4 and 5 (key numbers `$0F`, `$14`, `$24`, `$2C`, table `$C259`) are the
  modifiers; four character tables of 80 bytes by key number: `$C031` (plain), `$C081`,
  `$C0D1`, `$C121`, chosen by the modifier state `$79`.
- Plain table, row: bits 0..7 (`--` none; `Fx` = byte `$Fx`, an edit/cursor code):
  - 0: -- SPACE -- F0 F2 -- -- --
  - 1: , . -- -- -- / -- --
  - 2: M N X Z -- B V C
  - 3: K L -- -- -- ; ' RETURN
  - 4: J H S A -- G F D
  - 5: U Y W Q -- T R E
  - 6: I O -- -- -- P [ ]
  - 7: 7 6 2 1 ` 5 4 3
  - 8: 8 9 -- -- -- 0 - =
  - 9: BS \ -- -- -- F1 -- F3
- To check: which modifier is which (Shift, Ctrl, the graphic/Chinese shifts), and the codes
  `$F0-$F3` (cursor keys?): the user manual's scans.

## Other ports seen in the BIOS

- Cassette out: `$4016` D1, toggled (`$02` / `$00`) with delay loops (`$C781`-`$C7CB`).
- Cassette in: `$4016` D2, pulse widths counted (`$C7CD`-`$C7EB`).
- Printer: data written to `$3000`, strobe through `$3C00` (`$06`, `$01`, `$03`, then `$02`,
  `$03`), busy on `$4017` D2; message "PRT ERR !!" (`$C2A3`).
- IRQ (`$C95A`): `$3800` D0 (status, acknowledged by writing `$00`/`$01`), serial bits read on
  `$4017` D1 into `$052D`/`$052E`, 13 bits a frame: likely the serial side of the printer
  port. To study.
- `$C228`: 8 bits read on `$4016` D1 after a `$03`/`$02` strobe (the same latch as a keyboard
  row).

## Confirmed by an emulator's source (2026-12-10)

Furbtendulator (github.com/FurblandChannel/Furbtendulator, GPL-2, a NintendulatorNRS fork,
read not copied): `c_e_bit79key.cpp`, `plugThruDevice_Bit79.cpp`.

- Keyboard, `$4016` write: a rise of D1 goes back to row 0, a fall of D0 to the first key of
  the row, a fall of D2 to the next row (10 rows, then the first); D1 is also the tape's
  output. `$4016` read: D1 = the key at bit `7 - n` of the row for the n-th read (n moves on
  each read while the row is under 10), D2 = the tape's input. 1 = key down.
- Its key map confirms the table above, and names the codes: row 0 bits 3/4 = Up/Left, row 9
  bits 5/7 = Down/Right; the modifiers are row 1 bit 7 right Shift, row 2 bit 4 left Shift,
  row 4 bit 4 Ctrl, row 5 bit 4 Tab.
- The machine (a "plug-through" in front of the cartridge), mode register written at
  `$3800-$3BFF`, 0 at a hard reset:
  - D1 = 0 (BIOS): CPU `$0000-$1FFF` 8 KiB of RAM (in place of the 2 KiB), `$8000-$BFFF` the
    cartridge, `$C000-$FFFF` the 16 KiB BIOS; PPU `$0000-$1FFF` the 4 KiB of CHR (offset
    `$4000` of the 20 KiB file) in both pattern tables; nametables the console's 2 KiB,
    mirrored by D0 (1 horizontal, 0 vertical). `$3000-$33FF` write: a byte to the printer
    (busy); `$4017` read D2: printer ready (1), busy clears after one read. `$3C00`: printer
    control, nothing to do.
  - D1 = 1 (menu "2"): everything goes to the cartridge, as without the Bit-79. Going there
    ends the printout (the emulator offers to save it as a text file).
  - Savestate: the mode, and the 8 KiB of RAM.

## Open

- The serial bits the IRQ handler reads (`$3800` D0, `$4017` D1): not in the emulator; perhaps
  never enabled.
