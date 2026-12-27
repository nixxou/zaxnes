# WIDE: Rygar (USA)

Night lot of 2026-12-27, game 9 of the list (`widescreen-nuit/PROMPT.md`); resumed 2026-12-27
in its own worktrees (`feat/wag-rygar`, packs `wag-rygar`).

## State: partial (every option but the slotless sleepers; other builds not done)

| # | Point | State | Check |
|---|---|---|---|
| A1 | Margins | done: `wide_decode/rygar.rs` runs the game's strip routine `$C1D4` in a sandbox per margin column (side views and views from above) | margins against the centre of later frames: 97-100 % of pixels the same, the rest sprites |
| A2 | `margin_enemies` | done: bands widened (bank 5 `$B107`), margin sprites drawn (bank 3), touches gated past the band, the area's list read ahead with a sweep (task 4 wrapper) | objects seen in both margins; spawn lists compared with and without |
| A3 | `margin_freeze`, `margin_freeze_tint` | done: the read-ahead's objects asleep until the game's spawn place (bank 5 `$AF7A`) | sleepers in `WV_SLEEP` (`$5220`) seen and woken |
| A4 | `rygar_attacks_4_3` | done: the Diskarmor (slot 1) as the game's / drawn and touching on its page | run with the option off without fault; reaching a margin needs an area's edge, not seen in a probe |
| A5 | `margin_edge_spawns` | done: task 8's enemy at the wide edge (bank 6 `$AB7E`), not past the area's left end | spawns at 344 / -88 seen |
| A6 | `margin_reserve` | done: margin objects not counted in `$31`, 3 slots left to the game | test build `RES_KEEP=14`: the original's spawns |
| A6 | `margin_freeze_slotless` | **not done yet** | |
| A7 | `invincible` | done: bank 5 `$AEAF` | `$CB` 6 kept, 0 without |
| A8 | `no_slowdown` | done: overclock + the tasks' and enemies' budgets; 32/64 lines without | |
| A9 | `smooth_scroll` | done: `$C135` | `SMOOTHLOG`: 448 of 448 at offset 0 |
| A10 | `level_select` | done: Up/Down + Select, 16 areas through the doors' way | all 16 reached |
| A11 | parity | timing only: RAM equal until play; in play the hooks' cycles move lag frames (the game is NMI-bound and chaotic) | |
| A12 | other builds | USA Rev 1 done (USA pack by signatures, catalogue `RYGAR_USA_REV1`, decoder CRC); **Europe (PAL) and Japan not done yet**: code moved, own ports needed | Rev 1 played into the first area at M128, every part found |
| A13 | disasm, doc, probes | done | |

## Choices made without asking

- Views from above: the margins show the area map's neighbouring cells (the game never scrolls
  across there); kept, as the game's own data.
- OM at most 88 pixels (9-bit screen x).
- Parity judged as timing (see the doc, section "CPU time and parity").

## Left

- The slotless sleepers (records drawn through the sprite build in lent slots, made again from
  their list entry where they wake).
- A12: Europe (PAL pack) and Japan ports.
- Coordinator's round 2 (2026-12-27) not finished: slotless sleepers, D31 terrain check, the
  area's right bound for the generator push, task 5 decorations in the margins, the Diskarmor in a
  margin with attacks off, the no_slowdown lines measure. The tint was tried in play: the areas
  tried make almost no sleepers drawn in a margin, so no pixel difference could be produced.
- The generator's push at an area's right end (the area's width).
- A judge round against REVIEW.md.
