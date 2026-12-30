# WIDE-DARKWINGDUCK: Darkwing Duck (USA) widescreen

Branch `feat/wag-darkwingduck` (Zaxnes), `wag-darkwingduck` (pack sources, `darkwingduckwide/`).

## State

Done for the USA build (`5DCE2EEA`, the disassembly's), Europe (`66F6A39E`, PAL), the Disney
Afternoon Collection (`EDC7E8C6`) and Germany (`443FC6CD`, PAL, `-D GERMANY`): every option of the Options window but `margin_edge_spawns`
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
| A8 | `no_slowdown` | 255 in play frames; off: no lines, the whole hack in the timeless zone (`$5007` bit 6), each hook giving back the original's cycles instruction by instruction; objects the original removes hidden from the game's slot loops (the removal's four bytes in their place), their turns and draws held; the wide scan run again held on its own indices |
| A9 | `smooth_scroll` | $CADB, x with Darkwing's fraction, y; 1357 moving frames at offset 0 |
| A10 | `level_select` | pause, then Select: state $11, the game's stage clear |
| A11 | parity | 6000 frames from power-on, margin 0 and 128, all options off: RAM and PRG-RAM equal every frame, NMI and idle on the same dot (USA, Europe, Germany, Afternoon); defaults at margin 0: busy frames one for one, NMI and idle on the same dot (power-on for the four builds, the three stages, freeze off too); margin 128 from power-on: busy frames 6 one for one, every frame on the dot to 3890 |
| A12 | builds | Europe, Afternoon and Germany packs (Germany: places moved, bank 5's tables, decoder table `$DF5C`); the beta (`8DB43824`) is another program, not built |
| A14 | states | `ASKED_AT_RESET` holds the four builds: a state made without the pack gets its margin when loaded, and `HOLD_IN` at every hook sets the timeless bit (a `PATCH=0` sewers state with the pack: 3000 frames on the original's dot) |
| A13 | disasm, doc, probes | `darkwingduckwide/disasm/zaxnes-local`, `tools/doc_body.md`, `probes/` |

## Choices made without asking

- The board is MMC1 (the hand-off said UNROM).
- The timeless zone instead of counted overclock lines (AGENT-BRIEF item 23); margin-only game work held rather than paid by a measured charge.
- Invincible leaves the knock-back of a hit (no heart lost).

## Not checked

The bosses' rooms and the stages after the first three; the tint in the app's renderers other
than the probe's picture.
