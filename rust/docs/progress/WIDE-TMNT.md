# WIDE-TMNT: Teenage Mutant Ninja Turtles (USA) widescreen

Branch `feat/wag-tmnt` (Zaxnes), `wag-tmnt` (packs, folder `tmntwide`). The hack doc is
`rust/docs/hacks/tmnt/WIDESCREEN-HACK.md` (source `tmntwide/tools/doc_body.md`).

## State

| Point | State |
|---|---|
| A1 margins | done: `wide_decode/tmnt.rs`, the game's column routines (`$D82A` side views, `$DB1F` overworld) run in a sandbox, both queues read, self-check at the edges, masked column and the masking sprites at x 248 redrawn |
| A2 enemies | done: ninth bit of x tracked per slot, band out by OM (128 at most), wide list pass (side views; overworld across) with records, sprites in the margins, terrain from the terrain port (`margin_terrain`), 16-bit boxes, distance and the handlers' compares |
| A3 asleep, tint | done (wake on the screen at x 7-248) |
| A4 attacks 4:3 | done (slots 2-4 keep the game's band); checked by code only, no thrown weapon was in hand in the probes |
| A5 edge spawns | waived: no generator (placed lists only; standing still makes nothing; the Technodrome's `$4D` is a placed spawner, asleep in a margin like the others) |
| A6 reserve, slotless | done: the game's own slot searches take a margin object's slot when needed (kept as a picture with its 48 bytes, put back), asleep enemies as pictures drawn by the game's own sprite build in a lent slot |
| A7 invincible | done (3 byte patches; falls and time limits kept) |
| A8 no slowdown | done (overclock 255; 48/16 lines without) |
| A9 smooth scrolling | done (x, fraction, y; checked with SMOOTHLOG) |
| A10 level select | done (information screen, Select: next area) |
| A11 parity | done: margin 0 and margin 128 options off, 6000 frames held: RAM equal but `$45` (idle RNG) and the stack |
| A12 builds | Europe, Europe VC, Italy done (PAL pack `tmnt-widescreen-europe.zxpk`, `-D EUROPE`, decoder `tmnt::EUROPE`); Japan and its VC (code differs in ~56 000 bytes) and the USA prototype not done yet; USA VC not found locally |
| A13 | disassembly, doc, probes in `tmntwide` |

## Choices made without asking

- Objects' margin capped at 128 (slots: 11 for the enemies).
- The overworld's vertical scrolling has no wide pass (the game makes those entries only across).
- The wide pass leaves to the game's pass an entry that would start a new group of enemies
  (`$0605`, `$0614`): the group's first spawn sets its kind and CHR bank.

## Not checked

- A thrown weapon flying into a margin with `turtle_attacks_4_3` off.
- The overworld's enemies in the margins in play (area 1-5 overworlds made few enemies on the
  probe's paths).
- The CPU time with margins measured against the original's lag (the frame counter differs also
  by the game's own transitions once the play diverges); `no_slowdown` on by default.
