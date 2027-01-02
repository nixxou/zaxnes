# Former Dawn widescreen (branch feat/wag-formerdawn)

Started 2026-12-31, new game. Source: `former_dawn_demo_v3_2_mesen.nes` (Something Nerdy Studios,
demo v3.2, MesenMXM build), mapper 800 (MXM-1), data CRC-32 `6A927AE7`; also the N8 Pro build
(`54EF47AC`). Hack sources in the packs repository, `formerdawnwide/` (code, build, local
disassembly, probes); document `docs/hacks/formerdawn/WIDESCREEN-HACK.md`.

## Core

- MXM-1 registers `$5000`-`$50FF` and sound `$4200`-`$42FF`, `$5120`-`$5125`: the pack uses the
  zone data mode (its registers and RAM at `$3000`-`$3FFF`), no collision.
- The game draws through descriptor windows into CHR memory, not the PPU nametables: the board
  gives the core the rows of each captured background tile (`Mapper::captured_background_rows`,
  `mxm.rs`, behind `board-mmc5-exattr-split` like the MMC5 split), asked once per row
  (`gives_background_rows`) so the MMC5, 284 and 682 pay nothing per tile; the lap past the
  two-screen plane extrapolated to the world's next screens; a tile with several palettes in its
  rows captured in parts (`TileBuffer::add_tile_parts`). See `docs/progress/MXM.md`.
- The old host hack (smooth scrolling only) is replaced by the catalogue entries `FORMER_DAWN` and
  `FORMER_DAWN_N8` (`boot_zone`, `zone_data`, `idle_loop` `$F77C`-`$F77F`).

## Options

| Req | Option | State |
|---|---|---|
| A1 | margins | done; none out of the field (`$0615` != 0) or in a dialog (`$04F2`) |
| A2 | `margin_enemies` (0, on), people and enemies | done: drawn, handlers run with the player's x kept 95+ px away, 16-bit sprite x; sprite high bytes cleared out of the field |
| A3 | `margin_freeze` (5), `margin_freeze_tint` (6) | done (the game's own sleep, NES greys) |
| A4 | `former_dawn_attacks_4_3` (7) | waived: both collision loops 8-bit, +$B5 = 0 only; attacks stay 4:3 |
| A5 | `margin_edge_spawns` (8) | waived: no generators (run-time spawns on deaths and events only) |
| A6 | `margin_reserve` (9), `margin_freeze_slotless` (10) | waived: no entity waits for a slot because of the margins |
| A7 | `invincible` (1) | done for the real-time combat; the turn-based battles not covered |
| A8 | `no_slowdown` (2, on) | done (overclock 255); no lag frame found in the scenes tried |
| A9 | `smooth_scroll` (3) | done: walking 2/3, running 1.5, camera = picture on every moving frame |
| A10 | `level_select` (4) | done: Up + Select in the field, town / world / west / east forests |
| A11 | off | RAM, `$6000`-`$7FFF` and PRG-RAM identical to the original over 6000 frames, margin 0 and 128, both builds |
| A12 | other builds | N8 Pro: pack with moved places (`-D N8`), margins, entities, level select, smooth and parity checked; invincible not played there. Hoverboots is another game |
| A13 | disassembly, doc, probes | done (`formerdawnwide/disasm/zaxnes-local`, made from code-data logs) |

## Not checked

- Long play with the options on (combat with entities awake in the margins over a whole forest),
  saving and loading the battery; the libretro core; Android.
- A scene with the player at a screen edge and an awake entity in the opposite margin.
- The 120 Hz / frame-blend paths with the smooth scrolling.
