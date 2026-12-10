# MAPPER-NUMBERING — Zaxnes's mapper numbers against nesdev and nes20db 2026-09-26

Lot NES20DB. The question: which of the 426 numbers Zaxnes builds a board for mean something else
in nesdev's numbering, which the NES 2.0 header database (`nes20db.xml`, NewRisingSun) follows.

## Method

1. **Sources.** For each number: Zaxnes's own description of its board (the Mesen, puNES or
   NintendulatorNRS file it comes from), NintendulatorNRS's name for the number (the database
   author's emulator), and the titles the database files under it. Every line read; the doubtful
   ones checked against NintendulatorNRS's code.
2. **Execution.** Up to five images per number from the owner's collections (512 images, 168
   numbers), 900 frames each, twice: under their own header and under a NES 2.0 header written from
   the database (`rust/tools/nes20db.py`, bench B4).

## Results

**489 of the 512 images run under both headers.** On the 168 numbers measured, Zaxnes's numbering
gives the same result as the database's, except below.

### Two numbers whose meaning differs

| Number | nesdev / nes20db | Zaxnes before this lot | Now |
|---|---|---|---|
| 171 | BBK floppy computers (NintendulatorNRS `mapper171.cpp`) | Kaiser KS-7058 (Mesen `Kaiser7058.h`, as FCEUX and NesHawk) | the three BBK BIOS of the database are refused by name (`cartdb::unsupported_machine`); every other 171 stays KS-7058 |
| 122 | JY043: two 4 KiB CHR registers in `$8000-$FFFF`, A0 (`mapper122.cpp`) | the Sunsoft-1 wiring puNES reads there (`mapper_184.c`) | a NES 2.0 header gets `LatchKind::Jy043`; an iNES 1.0 one keeps the Sunsoft-1 |

The database also moved the two known KS-7058 dumps of *Tui Do Woo Ma Jeung*: `7621D572` to 1.7
and `4366F0C2` to 122. They cross to those numbers only once the bench proves it (`RENUMBERED`).

### Same number, submappers Zaxnes does not read

* **6** (Front Fareast Magic Card): 343 entries, submappers 0-7 = the copier's start mode
  (`mc1Mode = submapper << 5`). Zaxnes's board is Mesen's, mode 1 only: *Ankoku Shinwa* and
  *100万 Dollar Kid* (UNROM 256 KiB) run under their header 2 and freeze as 6.2 (the CPU starts in
  page 7, not 15). Lot 2.
* 101 (mapper, submapper) pairs the Mesen table never used, on 57 Zaxnes numbers (1 132 entries):
  1 046 are dumps absent from Mesen's table, 76 refinements, 10 renumberings. 692 are OneBus 256;
  28 are commercial (27 Famicom Network System 1.6, *Bases Loaded* rev0 patched 1.8). Lots 6-7.

### Numbers the database no longer uses

39 (→ 241), 54 (→ 201), 146 (→ 79), 151 (→ 75 on a VS. System), 179 (Hengge). Read, never written
into a corrected header. 323, 390, 431 are still valid but have no dump in the database.

### Headers from other emulators

Dumps whose header names another number than the database's; Zaxnes follows the header unless the
bench proves the database right (`cartdb::RENUMBERED`). Measured gains: *Mahjong Companion*
(113 → 136), *Bio-Warrior Dan* (66 → 140), *湯姆歷險記* (4 → 199), *Dragon Quest VII* Chinese
(4 → 245), *Gyruss* KS-7057 (220 → 302), *F-15 City War* and *Adventures of Lolo* (Bung, → 561).
The Subor images with a 168 header (the database's 518 and 514) do not run today either.

### Failures unrelated to numbering

Frozen under both headers: *Ganbare Goemon Gaiden* VC (25.3), *Nantettatte!! Baseball* ×2 (68.1,
they need the subcartridge), *Dancing Blocks* (143), *Othello* rev0 (185.6), *Family Tennis* Bung
(561.0). In `FIDELITY-LEADS.md`.

## Limits

258 of the 426 numbers have no image in the collections: sources only. "Frozen" compares four
frames; a still title screen from frame 1 would be a false positive.
