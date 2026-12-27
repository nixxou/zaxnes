# WIDE: Dragon Warrior IV (USA)

Night lot of 2026-12-27, game 17 of the list (`widescreen-nuit/PROMPT.md`), agent worktree
`feat/wag-dragonwarrior4` (packs: `wag-dragonwarrior4`, folder `dragonwarrior4wide`).

## State: done (USA, Japan, Japan Rev 1), judge pending

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/dragonwarrior4.rs` (towns from PRG-RAM `$7800`, overworlds from bank `$0B`'s runs, tile tables `$7600`/`$76C0`), registered by data CRC `506E259D` |
| A2 people in the margins | done: `margin_enemies` "People in the margins", drawn on the extension's second sprite page from each person's place and picture (bank 15 `$E1D3`), the game's sprites and slots untouched |
| A3 asleep, tint | waived: nothing made ahead; every person made at the map's entry, moved wherever it is each frame (`$E2EE`) |
| A4 attacks 4:3 | waived: no attacks on the map, fights on their own screen |
| A5 edge spawns | waived: no generators |
| A6 reserve, slotless | waived: every person has its object slot from the map's start, and the margins' people take none of the 15 sprite slots |
| A7 invincible | done: bank 16 `$8460`, the stat subtraction leaves the party's hit points (checked in battle) |
| A8 no slowdown | done: `$C1B9` overclock 255; without it 64 lines while the people are drawn |
| A9 smooth scrolling | done: `$CA08`, the object pass's camera x and y with fractions |
| A10 level select | done: Select in the field, the overworld at the next of 20 towns through the game's exit |
| A11 parity | checked: margin 0 / options off, RAM equal but the random numbers `$12`/`$13` (`INC $12` in the wait, D11) and `$0516` |
| A12 builds | Japan and Japan Rev 1 (`2DD71ACB`, `0794F2A5`): one pack `dragonquest4-japan-widescreen.zxpk` (`JAPAN_PLACES`, `-D JAPAN`), decoder `DRAGON_QUEST_4_JAPAN` (widths `$D2D6`); both run from power-on to the throne room, margins, people and level select checked; invincible and smooth scrolling not run there (same bytes and places as the USA's) |
| A13 | disassembly (TheAnsarya, d57050b) with `SOURCE.txt`, doc, probes and the accessors patch in `dragonwarrior4wide/` |

## Choices made without asking

- The people drawn on the second sprite page rather than given 16-bit x's in the game's sprites:
  the game lends 15 sprite slots and rotates its page after each NMI (`$C91F`), so the margins'
  people would have taken slots the 4:3 screen's people need. This way the centre is the
  original's and A6 needs nothing.
- The level select sets the town's map number and lets the game's own exit place the party (the
  entrance table, bank 14 `$BE0D`), rather than writing coordinates.
- World 3's random tile `$19` drawn as `$18` in the margins (the game keeps no record of it).

## Not checked

- Poison and hurting floors (none reached; a status set by hand did not hurt).
- The wagon's chapters after a warp; worlds 1-3 and dark caves in pictures.
