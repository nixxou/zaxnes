# WIDE-MANIACMANSION: Maniac Mansion widescreen

Branch `feat/wag-maniacmansion` (Zaxnes), `wag-maniacmansion` (pack sources,
`maniacmansionwide/`). Hack doc: `rust/docs/hacks/maniacmansion/WIDESCREEN-HACK.md`.

## State: done for the USA build, its beta and the six European builds

| | Requirement | State |
|---|---|---|
| A1 | margins from the game's data | done: decoder `wide_decode/maniacmansion.rs`, the room read from the nametables where the game draws it whole, black past its ends and beside the text line and the verbs |
| A2 | objects in the margins | done: the room's characters (actors) drawn, `margin_enemies` "Characters in the margins" |
| A3 | asleep, tint | waived: nothing is made ahead; every actor of the room has its slot from the room's entry (`$D9E5`) and acts off the screen |
| A4 | attacks 4:3 | waived: the kids have no attacks |
| A5 | edge spawns | waived: no generator |
| A6 | reserve, slotless | waived: the four slots are given at the room's entry, whatever the camera; the margins take none |
| A7 | invincible | done: no kid locked in the dungeon (the script opcode putActorInRoom, `$CFD4`); the puzzles' deaths remain (label says so) |
| A8 | no slowdown | done (overclock 255; off: 6/20 lines USA, 40/40 Europe with the characters on, measured; none with them off) |
| A9 | smooth scrolling | done (`$07` after the NMI's split and at its store `$E4B5`; 0 offset on every frame) |
| A10 | level select | done: room select in the pause menu (Select / Left + Select, then Back to the Mansion) |
| A11 | parity | done: no core hook; every option off, RAM/PRG-RAM/nametables equal to the original's from power-on through play over 10000 frames, all 7 packs (judge's defect fixed: the characters' hooks moved into their component, quick ways at OM 0) |
| A12 | builds | USA beta (same pack), Europe, France, Germany, Italy, Spain, Sweden (PAL packs); Japan is Jaleco's other game (UNROM): not done yet |
| A13 | disassembly, doc, probes | done |

## Steps

1. Disassembly: the two public repositories are not code disassemblies (gzip's decoded mod,
   Dovgalyuk's resource reader); copied, plus a local listing of the fixed bank and bank 0.
2. Margins first with the nametables and extents (no decoder), then a decoder: the extents left
   the area past the room in the backdrop colour (the room's colour 0) where the console shows
   black tiles; the decoder gives the blank tile there and also lifts the 128-pixel cap.
3. Characters: visibility, screen x, sprites' x, mask column, sprite page.
4. Overclock measured (lag.ps1 / lag2.ps1 in `maniacmansionwide/probes`).
   Judge: the characters' hooks in the core cost cycles with the option off; moved into the
   `margin_enemies` component (its NMI hook included), quick ways at OM 0, the padding replaced
   by jumps; the core keeps checks only; lines measured again with the component on.
5. Smooth scrolling: first one picture late (NMI only); fixed with the store at `$E4B5`.
6. Invincible: the capture reproduced (Ed answering the doorbell finds Bernard in the hall).
7. Room select: all 27 rooms of the list checked loaded and walkable.
8. Builds: places found by their bytes (mapper2.py), PAL lines measured.

## Choices made without asking

- `level_select` is a room select in the pause menu: Select is the verb key in play.
- The room list leaves out the pool's bottom (drowning), the dungeon, the tentacle's stairs, the
  story's last rooms and the cut scenes.
- Invincible covers the Edisons' capture only; the puzzles' deaths are the story's.
- Pack files named `maniacmansion[-<country>]-widescreen.zxpk`.

## Not checked

- A capture by Edna or Fred (they wait in room 0 at the game's start); the invincible in the
  European builds in play (their hook's bytes only).
- `cargo test -p zax-app --features bundled --lib -- hack_options` (the app's suite is not run
  here).
