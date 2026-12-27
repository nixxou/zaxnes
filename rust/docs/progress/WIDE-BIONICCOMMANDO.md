# Bionic Commando widescreen - DONE (USA, Europe, Japan)

Branches: Zaxnes `feat/wag-bioniccommando` (worktree `G:/3DSen/wt-ag-bioniccommando`), packs
`wag-bioniccommando` (worktree `G:/3DSen/zxpk-ag-bioniccommando`). Hack doc:
`docs/hacks/bioniccommando/WIDESCREEN-HACK.md`.

## State (2026-12-27, third session)

| Point | State |
|---|---|
| A1 margins | done (decoder `bioniccommando.rs`); vertical scrolling fixed: the camera's row tries the neighbouring screens, the first row (fine Y past 1) decoded from the camera (`decode_extra_row`) |
| A2 `margin_enemies` (0) | done: `$DF87` band widened, `$DC80` removal moved, 16-bit sprites (`$DA0B`, `$EA33`), 16-bit collision distances (`$F0A6`, `$F325`, `$ECFB`) and aim (`$E044`), the own-test handlers (bank 14 `$82FC`, `$874E`, `$AFAC`, `$B292`) |
| A3 `margin_freeze` (5), tint (6) | done: the area list's objects in a margin kept as the game keeps them off the screen, drawn grey; one without a picture let act up to 8 frames, its fields, place and the RNG given back |
| A4 `rad_attacks_4_3` (7) | done: slots 1-5 keep the game's band and removal; off, 16-bit hits in the margins |
| A5 `margin_edge_spawns` (8) | done: the area generators pushed out by OM (`$AD60`); the type `$89` flyer (bank 10 `$BF4F`, not met) |
| A6 `margin_reserve` (9) | done and checked in play: area 2's generator hand-over at frame 1163, slot dump against a fresh spawn (doc section 5) |
| A6 `margin_freeze_slotless` (10) | waived: every area object has its own slot from the area's load; asleep ones keep it as in the original |
| A7 `invincible` (1) | done: the life's decrements made reads, the instant kill's store; falls still kill |
| A8 `no_slowdown` (2) | done, a component (`$C129`); without it the hack's lines given in an area's play only (USA 0 / 16, Japan 24 / 96) |
| A9 `smooth_scroll` (3) | done, in play only |
| A10 `level_select` (4) | done: on the map, Select next node, Left+Select previous |
| A11 parity | done: margin 0 and every option off, RAM equal to the ROM without the pack (USA 6400 frames, Japan 4300 and 6500 on two routes) |
| A12 | Europe (PAL) done; Japan (Hitler no Fukkatsu, `16A0A3A3`) done: its own places found by role (doc section 6), `-D JAPAN`, `bc-japan-widescreen.zxpk`, its decoder reading PRG-RAM |
| A13 | disassembly, doc, probes in `bioniccommandowide/` |
| Truck fights | checked from power-on: original, margin 0, defaults, margin_enemies off, invincible; the arena is one screen wide (backdrop margins) |
| Areas past 3 | 5, 7, 9, 11 played by the level select; 13 and 17 neutral zones (dialogue blanks rows, margins with them) |

## Facts found (the disassembly's HANDOFF.md is wrong on them)

- Bank 12 `$8000` (called each frame) is the sound driver, not the objects' spawn.
- Bank 13 `$847F` (x 10 / 248) is the shots' removal of the trucks' top-down fights, not the
  enemies' removal band.
- Every object of an area is made at its load (bank 3 `$AC10`); the generators are bank 3's.
- `$82F5` is a motion table whose last byte is the code at `$82F9`: hooking `$82F9` whole broke
  parity (found by the RAM diff, fixed by hooking `$82FC`).
- A savestate made with the pack keeps the pack's overclock when loaded without it: compare
  runs from power-on, not from such a state.

## Routes used for the checks (real play from power-on)

USA: `fullpress.py` (title, briefing, map, area 1) then the title's demonstration's own pad
(`demo2press.py`), aligned on the frame the player lands. Japan: `jp_full.txt` (title, briefing,
map, area 1, then the Japanese demonstration's pad from `jpdemo2press.py`: the value its script
stores at `$C156`). Copies in `bioniccommandowide/probes/`.

## Not checked in play

The type `$89` flyer (never made by the game's lists); Japan: the reserve's hand-over and the
edge spawns (no generator on its route), its truck fights.
