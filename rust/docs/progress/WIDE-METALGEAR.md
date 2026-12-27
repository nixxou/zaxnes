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
| A7 | invincible | done: every damage path (touch, bullets, two floors, bank 3, the gas rooms `$B487`, the sound `$27` floors `$BA5E`, two traps), in the three builds; the escape timer still kills (said in the label) |
| A8 | no slowdown | done (`$C09E`) |
| A9 | smooth scrolling | waived: the screen never scrolls (rooms cut; only a shake moves the scroll) |
| A10 | level select | done as a warp: Left / Right + Select in play, the game's five start places (new game, four demos) |
| A11 | parity | done: 6000 frames with the pad (the judge's inputs), margins 0 and 128, options off: the whole RAM identical, stack included (USA; Europe and Japan at 128) |
| A12 | builds | Europe done (PAL pack, places moved); Japan done (every bank's places moved, decoder tables per build); the MGS collection's build not found locally |
| A13 | disassembly, doc, probes | done |

## Choices made without asking

- The core group is only the reset vector and the checks; every frame hook is its option's
  component (`margin_enemies` at `$C0AA`; `margin_edge_spawns` at `$A7BA`, `$D824` and `$C0AD`;
  `no_slowdown` at `$C09E`), so nothing of the hack runs with every option off. A hook before
  the pad's second read moved it by its cycles (the pad loses bits at DPCM fetches), and even
  the 27 cycles of an idle hook at `$C0AA` put a lag frame in a near-full room build (judge).
- Edge spawns: a soldier walks in at most 64 pixels (and within the margin); one with no room
  shown beside still walks in from the empty margin (the game makes him at that edge).
- The warp's places are the game's own start places, not a hand-picked list of rooms.

## Bugs met

- The pictures first read the metasprites with bank 4 mapped (they are bank 6's at the sprite
  build): wrong sprites. Fixed.
- Sprites past 128 pixels were cut until `$5007` bit 1 (sprites free of the extents) was set.
- Parity broke at margin 0 from the cycles before the pad's second read (see above).
- The decoder's row-by-row self-check matched the title's blank top row against room 0's sky:
  now the whole playfield (every other column) must show the room in play. Rooms `$2D`/`$2E`
  are nearly all blank tiles, so a blank screen matched them: the blank tile `$00` is left out
  of the count (judge).
- The no_slowdown hook went on to the game's logic instead of the bank switch after a failed
  edit (the logic twice a frame with the option on): fixed, its hook ends in `JMP $C94A`.
- The idle paths of the frame hook did not write the overclock: a walker's 12 lines stayed once
  the hack went idle. The overclock is now written every frame by the options' hooks (0 when
  nothing needs it); turning an option off clears it.
- The gas rooms and the sound `$27` floors still drained the life with invincible on (judge).
