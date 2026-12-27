# WIDE-DARKWINGDUCK: Darkwing Duck (USA) widescreen

Branch `feat/wag-darkwingduck` (Zaxnes), `wag-darkwingduck` (pack sources, `darkwingduckwide/`).

## State

Done for the USA build (`5DCE2EEA`, the disassembly's), Europe (`66F6A39E`, PAL) and the Disney
Afternoon Collection (`EDC7E8C6`): every option of the Options window but `margin_edge_spawns`
(waived, below). Hack doc: `docs/hacks/darkwingduck/WIDESCREEN-HACK.md`.

| # | Point | State |
|---|---|---|
| A1 | margins | decoder `wide_decode/darkwingduck.rs`: the stage's grid of screens, joined screens only, rows checked against the PPU (28/32 tiles with palette) |
| A2 | `margin_enemies` | the list's window widened to the joined screens, objects alive 16 px past the wide view, drawn on the second sprite page, 16-bit distances, aim and walker edges |
| A3 | `margin_freeze`, `margin_freeze_tint` | entries made in a margin asleep until the screen or a hit; grey flag on their sprites and pictures |
| A4 | `darkwing_attacks_4_3` | the gas keeps the game's band (removed at x 257 as the original, frame for frame); off: gas to 383 px, hits in the margins |
| A5 | `margin_edge_spawns` | waived: no edge generators, every enemy is a list entry (doc section 3) |
| A6 | `margin_reserve`, `margin_freeze_slotless` | margin spawns wait while 2 slots or fewer are free; slotless asleep entries are 8 records drawn as pictures |
| A7 | `invincible` | $F9C2 returns (every heart loss); pits still kill (label) |
| A8 | `no_slowdown` | 255; off: 48 lines + per drawn/awake margin object, play frames only (loads 0) |
| A9 | `smooth_scroll` | $CADB, x with Darkwing's fraction, y; 1357 moving frames at offset 0 |
| A10 | `level_select` | pause, then Select: state $11, the game's stage clear |
| A11 | parity | 6000 frames from power-on, margin 0 and 128, all options off: RAM and PRG-RAM equal every frame (USA, Europe, Afternoon) |
| A12 | builds | Europe and Afternoon packs; Germany (fixed bank moved by $0C, CHR differs) and the beta not built |
| A13 | disasm, doc, probes | `darkwingduckwide/disasm/zaxnes-local`, `tools/doc_body.md`, `probes/` |

## Choices made without asking

- The board is MMC1 (the hand-off said UNROM).
- Overclock 48 fixed lines: between the two measured routes (sewers 2 vs the original's 8, power-on 9 vs 6).
- Invincible leaves the knock-back of a hit (no heart lost).

## Not checked

The bosses' rooms and the stages after the first three; the tint in the app's renderers other
than the probe's picture.
