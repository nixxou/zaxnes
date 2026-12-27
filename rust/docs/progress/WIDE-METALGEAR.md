# WIDE-METALGEAR: Metal Gear widescreen

Branch `feat/wag-metalgear` (Zaxnes), `wag-metalgear` (packs, folder `metalgearwide`). The hack doc
is `rust/docs/hacks/metalgear/WIDESCREEN-HACK.md` (generated from `metalgearwide/tools/doc_body.md`).

## State (2026-12-27)

| # | Point | State |
|---|---|---|
| A1 | margins from the game's data | done: `wide_decode/metalgear.rs`, the rooms left and right from the room data (bank 5 rooms, bank 4 metatiles and exits), drawn when their background set is the room in play's; 18 rooms checked tile for tile |
| A2 | objects in the margins | done as still pictures: the rooms beside's lists (bank 4 `$801C`) drawn on the second sprite page with the game's metasprite draw; awake guards waived (the game runs one room: slots cleared and the room's objects made anew at each entry) |
| A3 | asleep, tint | the pictures are always still (no `margin_freeze` bit: waived with the reason above); tint done (`margin_freeze_tint`, bit 6) |
| A4 | attacks 4:3 | waived: Snake's shots end at the room's edges (`$F10C`), nothing to hit past them |
| A5 | edge spawns | done: the alarm's generator (bank 0 `$A765`), its edge soldiers held at the wide edge and walked in (`margin_edge_spawns`, bit 8) |
| A6 | reserve, slotless | waived: the pictures take no game slot; a held soldier keeps the generator's slot, as the original's |
| A7 | invincible | done: every damage path (touch, bullets, two floors, bank 3, two traps); the timer's end kept |
| A8 | no slowdown | done (`$C09E`) |
| A9 | smooth scrolling | waived: the screen never scrolls (rooms cut; only a shake moves the scroll) |
| A10 | level select | done as a warp: Left / Right + Select in play, the game's five start places (new game, four demos) |
| A11 | parity | done: 6000 frames with the pad, margins 0 and 128, options off: RAM identical but two stack bytes |
| A12 | builds | Europe done (PAL pack, places moved); Japan done (every bank's places moved, decoder tables per build); the MGS collection's build not found locally |
| A13 | disassembly, doc, probes | done |

## Choices made without asking

- The core's frame hook sits at the NMI's call of the logic (`$C0AA`), after both pad reads: a
  hook before the second read moved it by its cycles, and the pad loses bits at DPCM fetches, so
  any cycle there changed the game (found by a 6000-frame parity run).
- Edge spawns: a soldier walks in at most 64 pixels (and within the margin); one with no room
  shown beside still walks in from the empty margin (the game makes him at that edge).
- The warp's places are the game's own start places, not a hand-picked list of rooms.

## Bugs met

- The pictures first read the metasprites with bank 4 mapped (they are bank 6's at the sprite
  build): wrong sprites. Fixed.
- Sprites past 128 pixels were cut until `$5007` bit 1 (sprites free of the extents) was set.
- Parity broke at margin 0 from the cycles before the pad's second read (see above).
- The decoder's row-by-row self-check matched the title's blank top row against room 0's sky:
  now the whole playfield (every other column) must show the room in play.
