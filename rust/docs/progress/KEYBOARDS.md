# Lot KEYBOARDS (owner request, 2026-12-10)

The Famicom keyboards and their tape: Family BASIC keyboard + Data Recorder, Subor keyboard
(+ mouse), Dongda PEC-586, Bit-79 (BIOS, keyboard, tape, printer), and Pokkun Moguraa as a mat
variant once its protocol is read from the game.

## References (read, not copied)

- Family BASIC keyboard: MesenCE `FamilyBasicKeyboard.h`, FCEUX `input/fkb.cpp`. 9 rows (a 10th
  without keys), 2 halves of 4 keys, read on `$4017` D1-D4 (0 = down), `$4016` write: D0 row 0,
  D1 half (a 1 -> 0 change moves to the next row), D2 keyboard on.
  They differ: FCEUX moves rows only while D2 is set, MesenCE always (lead KB1).
- Data Recorder: MesenCE `FamilyBasicDataRecorder.h`: one sample per 88 master clocks, out = D0
  of the `$4016` writes, in = `$4016` D1 while D2 of the last write is set; file = the samples,
  8 a byte, least significant first.
- Bit-79: `docs/review/BIT79-NOTES.md` (from its BIOS).
- NintendulatorNRS 2026-11-06 sources (GPL-2, the owner's archive, extracted outside the repo in
  `cleanroom/nintendulatornrs/src`): keyboards `c_e_keyboard_nintendo.cpp` (Family BASIC),
  `_subor`, `_dongda` (PEC-586), `_bit` (Bit-79), `_keda`, `_kingwon`, `_zecheng`; mice
  `c_s_mouse_subor.cpp` and others; `Tape.cpp`; `plugThruDevice_Bit79.cpp`.
- Pokkun Moguraa (`c_e_moguraa.cpp`): 12 buttons, a `$4016` write selects the rows by its 3 low
  bits, active low (D0: buttons 8-11, D1: 4-7, D2: 0-3); `$4017` D1-D4 the 4 buttons, 0 = hit.
  The Family Trainer's protocol: a mat variant (owner's idea).

## Steps

1. [x] Core: Family BASIC keyboard on the expansion port (`InputPorts`), 72 keys set by the host.
2. [x] Core: Data Recorder (play / record, cycle-based, MesenCE file format).
3. [x] gamedb: expansion 0x23 (keyboard + recorder) and 0x20 (recorder alone).
4. [x] Host: the PC keyboard as the Famicom keyboard in those games (a key toggles it), tape
   play / record / stop, files in the user data.
5. [~] UI: Accessories tab "Keyboard and tape" done; Visualiser device to do.
   Checked headless on Family BASIC V3 (`tests/family_keyboard_probe.rs`, ignored): PRINT 12*3
   gives 36; SAVE "A" on tape, NEW, LOAD, LIST gives the line back (a SAVE takes about 30 s).
6. [x] Subor keyboard (13 x 8, MesenCE's rules; NintendulatorNRS's grid) and Subor's mouse
   (24 bits from NintendulatorNRS, 3 x 8 bits from MesenCE), gamedb `$26`-`$28` (51 images),
   typing as for Family BASIC, the mouse from the Mouse tab. Unit-tested only: no Subor
   cartridge in the hackset. Leads KB3 (row wrap, keyboard off, extended bit).
7. [x] Dongda PEC-586 keyboard (serial, 13 rows, `$4017` D1; NintendulatorNRS) and its tape
   (out D1, in `$4016` D1+D2), gamedb `$24` (4 images; Golden Key 442 and PEC-9588 164 run,
   Sonic REC-9388 needs mapper 440). One `SerialKeyboard` serves the Bit-79 too. Unit-tested.
8. [x] Pokkun Moguraa: gamedb `$1A` -> the Family Trainer, side A (same protocol), bound in the
   Mat tab. Its own picture in the Visualiser: later.
9. [x] Visualiser: the game's keyboard as a console device (Family BASIC, Subor / PEC-586
   pictures), Scroll Lock its switch, the PC keyboard's lines replaced by "types on the game's
   keyboard" while typing; the Moguraa's own mat picture and title; gallery ranks 19-21.
10. [ ] Bit-79 machine: left for the owner's review, it changes the bus (see below).

## Bit-79 machine: design (not started)

It sits between the console and the cartridge (`docs/review/BIT79-NOTES.md`). What the bus has
to do, mode D1 = 0 (BIOS): `$0000-$1FFF` a RAM of 8 KiB in place of the 2 KiB mirrored;
`$3000-$3FFF` writes go to the machine (printer data `$3000-$33FF`, mode `$3800-$3BFF`,
printer control `$3C00`) and **not** to the PPU registers mirrored there; `$C000-$FFFF` the
BIOS, `$8000-$BFFF` the cartridge; CHR `$0000-$1FFF` the 4 KiB font twice; nametables the
console's, mirrored by the mode's D0; `$4017` D2 the printer's ready line. Mode D1 = 1: the
cartridge as without the machine. Keyboard and tape: done (`SerialKeyboard` Bit79,
`TapeWiring::Bit79`, `BIT79_ROWS`).
Why it waits: the CPU bus is the core's hot path, specialised by board (lot CORE-2); the 8 KiB
RAM and the `$3000` window need a branch there, to measure against the perf budget. Proposal:
a board wrapper for the cartridge side (BIOS, CHR, mirroring) plus a cold, off-by-default bus
flag for the RAM and the `$3000` window, the BIOS supplied by the user (`bios/BIT79.BIN`), a
"Bit-79" option that boots any cartridge through it.
