# WIDE-TMNT: Teenage Mutant Ninja Turtles (USA) widescreen

Branch `feat/wag-tmnt` (Zaxnes), `wag-tmnt` (packs, folder `tmntwide`). The hack doc is
`rust/docs/hacks/tmnt/WIDESCREEN-HACK.md` (source `tmntwide/tools/doc_body.md`).

## State

| Point | State |
|---|---|
| A1 margins | done: `wide_decode/tmnt.rs`, the game's column routines (`$D82A` side views, `$DB1F` overworld) run in a sandbox, both queues read, self-check at the edges, masked column and the masking sprites at x 248 redrawn |
| A2 enemies | done: ninth bit of x tracked per slot, band out by OM (128 at most), wide list pass (side views; overworld across) with records, sprites in the margins, terrain from the terrain port (`margin_terrain`), 16-bit boxes, distance and the handlers' compares |
| A3 asleep, tint | done (wake on the screen at x 7-248) |
| A4 attacks 4:3 | done: slots 2-4 keep the game's band and their own edge test (`$FD7B`) with it on; off, a shuriken flies into the left margin and hits a soldier there at x -46 (probe, weapons poked in) |
| A5 edge spawns | waived: no generator (placed lists only; standing still makes nothing; the Technodrome's `$4D` is a placed spawner, asleep in a margin like the others) |
| A6 reserve, slotless | done: the game's own slot searches take a margin object's slot when needed (kept as a picture with its 48 bytes, put back), asleep enemies as pictures drawn by the game's own sprite build in a lent slot |
| A7 invincible | done (3 byte patches; falls and time limits kept) |
| A8 no slowdown | done (overclock 255; none without: the hack's code is timeless) |
| A9 smooth scrolling | done (x, fraction, y; checked with SMOOTHLOG) |
| A10 level select | done (information screen, Select: next area) |
| A11 parity | done: from power-on, pads changing, 6000 frames, every option off: RAM, nametables and stack equal to the original at margin 0 and 128, USA and Europe (the enemies' hooks a component, the reset the core's only); enemies on at margin 0: the original's timing to the cycle but where a DPCM fetch lands in a hook |
| A12 builds | Europe, Europe VC, Italy done (PAL pack `tmnt-widescreen-europe.zxpk`, `-D EUROPE`, decoder `tmnt::EUROPE`); Japan (Gekikame Ninja Den) and its VC done (NTSC pack `tmnt-widescreen-japan.zxpk`, `-D JAPAN`, places moved by pieces with `JAPAN_SHIFTS` and every moved byte checked, decoder `tmnt::JAPAN`); the USA prototype not done yet (hack doc section 6); USA VC not found locally |
| A13 | disassembly, doc, probes in `tmntwide` |

## Choices made without asking

- Objects' margin capped at 128 (slots: 11 for the enemies).
- The hack's code timeless (Zaxnes: `$5007` bit 6 and `$501E`/`$501F`/`$5020`, the RTS's return
  read its own): the margins' work made the Technodrome lag 43 frames in 500 against the
  original's 4 (the side views' sprite-0 split missed); now 4 at every margin.
- The wide pass leaves to the game's pass an entry that would start a new group of enemies
  (`$0605`, `$0614`): the group's first spawn sets its kind and CHR bank.

## Measured

- Lag frames, the Technodrome, 500 frames from its start (power-on, level select): original 4,
  enemies on at margin 0/64/128: 4/4/4, `no_slowdown` 1. Area 1's sewer, 2300 frames: 2/2/2.
- Spawns, the Technodrome 2340-4000: the same 28 objects at the same frames enemies off at 0 and
  on at 128 (`$4D` 2640, 16 `$4E`).

## Not checked

- An entry of a margin's column made by the overworld's vertical wide pass (the pass runs, traced
  in area 3 scrolling up; that route's rows had no such entry).
