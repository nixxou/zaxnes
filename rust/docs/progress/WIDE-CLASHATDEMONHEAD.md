# WIDE: Clash at Demonhead (USA)

Agent lot of 2026-12-27 (branch `feat/wag-clashatdemonhead`; packs `wag-clashatdemonhead`,
folder `clashatdemonheadwide`). The hack doc: `rust/docs/hacks/clashatdemonhead/WIDESCREEN-HACK.md`.

## State: done for the USA and Japanese builds and the Japanese prototype

| | Point | State |
|---|---|---|
| A1 | margins from the map | done (decoder `wide_decode/clashatdemonhead.rs`: the screens' strips, blocks and metatiles, the event patches, self-check of 28 of 31 columns tile and palette, the masked column drawn, the 13 masking sprites given to the host); model 960 of 960 tiles; the areas up and down are one screen wide, their margins empty |
| A2 | `margin_enemies` | done: the game's hidden objects and the list's entries of the margins drawn on the second sprite page (cleared on first use, hidden after 6 NMIs without a build), the gone objects' pictures kept; every per-frame hook in the component, the core is the reset hook alone; the scan before the sprite-0 wait, the drawing after it |
| A3 | `margin_freeze` + tint | done: entries asleep as pictures (or, slotless off, objects whose handler is skipped, hidden on the screen) until the game makes them at its own column and time (`made_asleep`); grey flag on the second page. Off: every margin object acts as on the screen at its place in the objects' loop (`run_inloop`: the original's hidden path first on the game's time and undone, then held under a moved camera); terrain probes answered from the map; no pass after the split. Every `margin_freeze` option set is dot-exact against the original (the loop's and the build's gates, the original's count `WV_N`, removals on the original's slots, margin objects parked through each original iteration and out of `$81C1`, kept mode for slotless off) |
| A4 | attacks 4:3 | the game's own rule: shots removed at x >= `$F8` (`$897E`), hits only on shown objects (`$F5D7`, `$FCB0`); no option needed (doc 3) |
| A5 | edge spawns | waived: no generators (all from the list, bank 4 `$8262`; emitters shoot from their place) |
| A6 | reserve, slotless | both done (bits 9, 10, on); with them on the game's RAM equals the original's at margin 128 (900 frames, only the stack differs) and the births are identical (1500 frames) |
| A7 | invincible | done (`$C4F9` no-damage path, bank 5 `$907F` pit): energy `$10` kept 6000 frames |
| A8 | no slowdown | done (`$FF09`); off with `margin_enemies` on: 2212 NMIs against the original's 2212 (2400 frames, margin 128, 7 option sets, and `601`/`621` with freeze off), 2592 = 2592 in a busy scene; all the hack's work held in the zone (`$5007` bit 6, `$501F`), no overclock of its own; the overclock ends at the idle loop `$FF28`; the original's replaced instructions charged one by one (`$501E`, `$5024`, `$5023`), hooks entered by JMP except `$FF09` and `$AE52` (JSRs standing for the game's own 6-cycle JSR) |
| A9 | smooth scrolling | done (`$B9D1`): the camera equals the PPU scroll modulo 256 on 595 of 595 moving frames |
| A10 | level select | done on the route map (new game and each route's end): Select/Up, Down, Left/Right ten, all 42 routes, entered by the game's code |
| A11 | parity | done: options off, margin 0, 6000 frames from power-on with fighting inputs, RAM (stack included), nametables and picture hashed every frame: 0 differ, USA and Japan |
| A12 | builds | Dengeki - Big Bang! (Japan) (`23BF0507`): `-D JAPAN` + `JAPAN_PLACES`, its pack `clashatdemonhead-japan-widescreen.zxpk`, the USA decoder; parity 0 of 6000, lag 2212 = 2212, invincible and level select checked. the Japanese prototype (Beta, `0C462638`): `-D BETA` + `BETA_PLACES`, its pack `clashatdemonhead-japan-beta-widescreen.zxpk`, the decoder's Beta tables, dot-exact like the USA build. Not done: the Hackset's fan hacks and translation |
| A13 | disasm, doc, probes | done (`clashatdemonheadwide/disasm/zaxnes-local`, `probes/`, accessors patch) |

## Not checked

- Every route to its end; the areas up and down at length; every kind awake in a margin (bosses).
- feat/wide-new merged into the branch four times: fa77d823 (merge 2ed223e9), then 96d9d24c with core lot 2 (merge eb08d841): builtin_patches.rs
  taken from it, the three Clash entries put after its own (258 entries).
