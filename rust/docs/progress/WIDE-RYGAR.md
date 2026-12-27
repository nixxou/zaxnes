# WIDE: Rygar (USA)

Night lot of 2026-12-27, game 9 of the list (`widescreen-nuit/PROMPT.md`); resumed 2026-12-27
in its own worktrees (`feat/wag-rygar`, packs `wag-rygar`), twice.

## State: done (every option; USA, Rev 1, Europe, Japan), awaiting the judge

| # | Point | State | Check |
|---|---|---|---|
| A1 | Margins | done: `wide_decode/rygar.rs` runs the game's strip routine in a sandbox per margin column (`$C1D4`; Europe `$C1DA`) | margins against the centre of later frames: 97-100 % of pixels the same, the rest sprites |
| A2 | `margin_enemies` | done: bands widened (bank 5 `$B107`), margin sprites drawn (bank 3), touches gated past the band, the area's list read ahead with a sweep | objects seen in both margins; spawn lists compared with and without |
| A3 | `margin_freeze`, `margin_freeze_tint` | done: asleep until the game's place (x 256 / 0, the list's whole cells), drawn with the frame their first run gives (run on a copy, put back) | tint: 465 pixels differ in the right margin (area `$14`, frame 1730); margin 0: entries made at x 256 |
| A4 | `rygar_attacks_4_3` | done: on, the game's (the Diskarmor drawn back at the screen's edges, bank 5 `$AC6D`); off, its x on 9 bits into the margins (`$AC6A`) | area `$0E`, long chain, thrown left at the wall: on back at -1, off to -9 drawn in the left margin |
| A5 | `margin_edge_spawns` | done: task 8's enemy at the wide edge (bank 6 `$AB7E`), capped at the area's scroll ends (bank 5 stops' tables `$A5EF`) | spawns at 344 / -88; left capped at a screen's start; a test build forcing the end: right spawns at 256 |
| A6 | `margin_reserve` | done: margin objects not counted in `$31`, 3 slots left to the game | test build `RES_KEEP=14`: the original's spawns |
| A6 | `margin_freeze_slotless` | done: records in hack RAM drawn in lent slots (bank 3 `$803D`), made again by `$CD46` where they wake (task 9's word `$C1BA`) | slot dump at the hand-over (fresh bytes); wake places = margin 0's (1311/1313, 1392, 1423/1424) |
| D31 | terrain | nothing to do: no object reads the terrain (only the player's code, slot 0) | searched every indexed read of `$0100` / `$0378` in banks 5 and 7 |
| - | ropes (task 5) | done: a pass after the objects draws the margin cells of the decoration list's lines through the game's `$9D8D` | area `$14` frame 950: rope at x -56 drawn (absent without the pass); RAM equal with no_slowdown |
| A7 | `invincible` | done: bank 5 `$AEAF` | `$CB` 6 kept, 0 without |
| A8 | `no_slowdown` | done: overclock + the tasks' and enemies' budgets; without it no overclock | missed NMIs standing 2100 frames: original 76, no_slowdown 63 |
| A9 | `smooth_scroll` | done: `$C135` | `SMOOTHLOG`: 448 of 448 at offset 0 |
| A10 | `level_select` | done: Up/Down + Select, 16 areas through the doors' way | all 16 reached |
| A11 | parity | done: every per-frame hook in the `margin_enemies` component; the core is the reset alone | judge's `par.sh`, margin 0 options 0: RAM equal to the original over 6000 frames |
| A12 | other builds | done: Rev 1 (USA pack), Europe (PAL pack, fixed bank +6, no tasks' budget), Japan (own pack) | each played into the first area at M128, every part found |
| A13 | disasm, doc, probes | done | |

## Choices made without asking

- Views from above: the margins show the area map's neighbouring cells (the game never scrolls
  across there); kept, as the game's own data.
- OM at most 88 pixels (9-bit screen x).
- The ropes' records stay the game's two (gameplay: the player hangs on them); only their drawing
  reaches the margins.
- The area's ends for the generator push: the camera's scroll range from the stops' tables (a
  locked screen past it is a room the camera pans into whole).

## Not checked

- The right-side partial cap of the generator push in play (no generator fired near an end; the
  left partial cap and the full cap were seen).
- The Diskarmor touching a margin object with attacks off (drawing seen, no enemy in reach).
- Europe and Japan beyond the first area.

## Judge round 1 (2026-12-27): fixed

Parity (component), the weapon's 9-bit touch, the special cell ``/`` kept, the margins'
sprite pass after the screen's, generator objects counted and the reserve by group size, the
picture's restore, level select only in play, the decoder's self-check by colour. The status
screen's left 8 pixels in the probe are the host's maskX (the core reports the mask).

## Left

- Judge round 2.
