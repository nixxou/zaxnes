# WIDE-GAUNTLET: Gauntlet (USA, Tengen) widescreen

Branch `feat/wag-gauntlet` (Zaxnes), `wag-gauntlet` (pack sources, `gauntletwide/`).

## State

Done for the licensed build (`EC968C51`, the disassembly's) and the unlicensed one (`CD50A092`,
same code): every option of the Options window but `margin_freeze_slotless` and `margin_edge_spawns` (waived, below).
Hack doc: `docs/hacks/gauntlet/WIDESCREEN-HACK.md`.

| # | Point | State |
|---|---|---|
| A1 | margins | decoder `wide_decode/gauntlet.rs`: the room (512 x 480) is the four nametables; nothing past a non-wrapping room's edge; menus empty |
| A2 | `margin_enemies` | the object scan widened ($990D), sprite-drawn objects and shots drawn with high bytes |
| A3 | `margin_freeze`, `margin_freeze_tint` | margin monsters not run (the game's own off-screen rule); grey on sprite-drawn ones only (tile monsters: background) |
| A4 | `hero_attacks_4_3` | the heroes' shots keep the band `[2, $80)` ($B0FB) |
| A5 | `margin_edge_spawns` | waived: no edge generators; the placed generators follow margin_freeze / margin_reserve |
| A6 | `margin_reserve` | margin generators leave 12 slots free; `margin_freeze_slotless` waived |
| A7 | `invincible` | $8F64 (every hit), $985F (drain) |
| A8 | `no_slowdown` | 255; off: 18 lines with a margin (450 vs 449 lag frames), 1 without (measured) |
| A9 | `smooth_scroll` | $C4B9, x and y, 133/133 frames at offset 0 |
| A10 | `level_select` | Select in a room: the game's exit to the next level |
| A11 | parity | 6000 frames from power-on, play and attract, margin 0 and 128, all options off: RAM, PRG-RAM, nametables equal |
| A12 | builds | licensed + unlicensed packs; PlayChoice-10 dump taken by the licensed pack; no Europe/Japan release exists |
| A13 | disasm, doc, probes | `gauntletwide/disasm/cipher544`, `tools/doc_body.md`, `probes/` |

## Choices made without asking

- Margin capped at 128: the room is 512 pixels across.
- `margin_freeze` uses the game's own sleep, for monsters, generators, the Hydra's body and pickups.
- Judge round 1 fixed: the scan and the drawing no longer wrap to the far side of a room that does
  not wrap; edge spawns dropped; French labels re-encoded; overclock retuned.
- Slotless waived: every object has its slot from the room's start; reserve caps the generators.
- Tint on sprite-drawn objects only: the extension's grey is a sprite flag.

## Not checked

The Hydra's wide heads in a margin; two players.
