# Bionic Commando widescreen - PARTIAL (the Japanese build not done)

Branches: Zaxnes `feat/wag-bioniccommando` (worktree `G:/3DSen/wt-ag-bioniccommando`), packs
`wag-bioniccommando` (worktree `G:/3DSen/zxpk-ag-bioniccommando`). Hack doc:
`docs/hacks/bioniccommando/WIDESCREEN-HACK.md`.

## State (2026-12-27, second session)

| Point | State |
|---|---|
| A1 margins | done (decoder `bioniccommando.rs`, night lot) |
| A2 `margin_enemies` (0) | done: `$DF87` band widened, `$DC80` removal moved, 16-bit sprites (`$DA0B`, `$EA33`), 16-bit collision distances (`$F0A6`, `$F325`, `$ECFB`) and aim (`$E044`), the own-test handlers (bank 14 `$82FC`, `$874E`, `$AFAC`, `$B292`) |
| A3 `margin_freeze` (5), tint (6) | done: the area list's objects in a margin kept as the game keeps them off the screen, drawn grey; one without a picture let act up to 8 frames, its fields, place and the RNG given back |
| A4 `rad_attacks_4_3` (7) | done: slots 1-5 keep the game's band and removal; off, 16-bit hits in the margins |
| A5 `margin_edge_spawns` (8) | done: the area generators (bank 3 `$ACBE`, kinds 1, 2, 3, 5 at x 16/24/232/240) pushed out by OM (`$AD60`); the type `$89` flyer (bank 10 `$BF4F`, not met) |
| A6 `margin_reserve` (9) | done: margin askers leave a slot free; screen askers and generators take a slot the margins kept past the game's removal |
| A6 `margin_freeze_slotless` (10) | waived: every area object has its own slot from the area's load; asleep ones keep it as in the original |
| A7 `invincible` (1) | done: the life's decrements made reads (`$E7D7`, bank 13 `$AE72`, `$9138`), the instant kill's store (`$F03C`); falls still kill |
| A8 `no_slowdown` (2) | done, a component (`$C129`); CPU lines measured: 0 suffice, 16 with an objects' margin |
| A9 `smooth_scroll` (3) | done, in play only (`$CC` 3, `$CD` 2, not `$34`, not `$6C`): 622 frames offset 0 |
| A10 `level_select` (4) | done: on the map, Select next node, Left+Select previous (bank 13 `$A493`) |
| A11 parity | done: margin 0 and every option off, RAM equal to the ROM without the pack but the stack, 6400 frames |
| A12 | Europe (PAL) done (two places moved, `$E80E`/`$E7D7` to `$E7DE`/`$E7A7`); Japan (Hitler no Fukkatsu) not done yet: all 37 places differ |
| A13 | disassembly, doc, probes in `bioniccommandowide/` |

## Facts found (the disassembly's HANDOFF.md is wrong on them)

- Bank 12 `$8000` (called each frame) is the sound driver, not the objects' spawn.
- Bank 13 `$847F` (x 10 / 248) is the shots' removal of the trucks' top-down fights, not the
  enemies' removal band.
- Every object of an area is made at its load (bank 3 `$AC10`); the generators are bank 3's.
- `$82F5` is a motion table whose last byte is the code at `$82F9`: hooking `$82F9` whole broke
  parity (found by the RAM diff, fixed by hooking `$82FC`).

## Route used for the checks (real play from power-on)

`tmp-ag-bioniccommando/fullpress.py` (title, briefing, map, area 1) then the title's
demonstration's own pad (`demo2press.py` from a WATCH log of `$FA`), aligned on the frame the
player lands (`$0647` 1, `$065A` 0). Copies in `bioniccommandowide/probes/`.

## Not checked in play

The reserve's hand-over of a kept slot, the type `$89` flyer, the trucks' fights with the
options, the areas past 3.
