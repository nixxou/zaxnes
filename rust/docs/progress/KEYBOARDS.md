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
9. [ ] Bit-79 machine (BIOS in front of the cartridge), Visualiser.
