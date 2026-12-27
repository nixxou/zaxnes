# WIDE-GAUNTLET: Gauntlet (USA, Tengen) widescreen

Branch `feat/wag-gauntlet` (Zaxnes), `wag-gauntlet` (pack sources, `gauntletwide/`).

## State

Done for the licensed build (`EC968C51`, the disassembly's) and the unlicensed one (`CD50A092`,
same code): every option of the Options window but `margin_freeze_slotless` (waived, below).
Hack doc: `docs/hacks/gauntlet/WIDESCREEN-HACK.md`.

| # | Point | State |
|---|---|---|
| A1 | margins | decoder `wide_decode/gauntlet.rs`: the room (512 x 480) is the four nametables; nothing past a non-wrapping room's edge; menus empty |
| A2 | `margin_enemies` | the object scan widened ($990D), sprite-drawn objects and shots drawn with high bytes |
| A3 | `margin_freeze`, `margin_freeze_tint` | margin monsters not run (the game's own off-screen rule); grey on sprite-drawn ones only (tile monsters: background) |
| A4 | `hero_attacks_4_3` | the heroes' shots keep the band `[2, $80)` ($B0FB) |
| A5 | `margin_edge_spawns` | the game's generators in the margins make monsters |
| A6 | `margin_reserve` | margin generators leave 12 slots free; `margin_freeze_slotless` waived |
| A7 | `invincible` | $8F64 (every hit), $985F (drain) |
| A8 | `no_slowdown` | 255; off: 32 lines with a margin, 1 without (measured) |
| A9 | `smooth_scroll` | $C4B9, x and y, 133/133 frames at offset 0 |
| A10 | `level_select` | Select in a room: the game's exit to the next level |
| A11 | parity | 6000 frames from power-on, play and attract, margin 0 and 128, all options off: RAM, PRG-RAM, nametables equal |
| A12 | builds | licensed + unlicensed packs; PlayChoice-10 dump taken by the licensed pack; no Europe/Japan release exists |
| A13 | disasm, doc, probes | `gauntletwide/disasm/cipher544`, `tools/doc_body.md`, `probes/` |

## Choices made without asking

- Margin capped at 128: the room is 512 pixels across.
- `margin_freeze` uses the game's own sleep; edge spawns make the margins' generators work, their
  monsters asleep while freeze is on.
- Slotless waived: every object has its slot from the room's start; reserve caps the generators.
- Tint on sprite-drawn objects only: the extension's grey is a sprite flag.

## Not checked

The Hydra's wide heads in a margin; two players.
