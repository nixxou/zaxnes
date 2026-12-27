# WIDE-VICE: Vice: Project Doom widescreen

Branch `feat/wag-vice`, packs from `vicewide` (branch `wag-vice` of the packs' sources).

## Done

- Decoder `wide_decode/vice.rs`: the stage's map as the column draw reads it, parallax and status
  rows from the nametables, climbing stages (mode 1) and driving stages empty. USA and Gun-Dec.
- Packs `vice-widescreen.zxpk` (USA, CRC 753768A6) and `vice-japan-widescreen.zxpk` (Gun-Dec
  Japan, CRC 619BEA12; its code from $D58B to $DFD2 31 bytes lower).
- Options: margin_enemies (band, edge spawns, entries made once, slot rules, second sprite page,
  hurt from afar, children, the stand-on op's 16-bit distance, the galleries' sight),
  margin_freeze, margin_freeze_tint, quinn_attacks_4_3, margin_reserve, margin_freeze_slotless;
  aids invincible, no_slowdown, smooth_scroll, level_select.
- Not here (code reasons in the hack doc): margin_edge_spawns (no generators), driving stages'
  margins (road = screen width), climbing stages' margins, smooth scrolling in the parallax modes.

## Checks

- Parity: 6000 frames, margin 0, options off: RAM equal every 250 frames, USA and Japan.
- Entries: ENTRYLOG build, stages 1-9 (no 4), 2000 frames: all made but two of 8-1 (slots held by
  a live on-screen enemy whose path the asleep option changed); RES_TEST build: all made.
- Aids checked in the probe (level select, invincible, time, smooth report).

## Not checked

- No owner movie for the game; the app's Options window not driven (catalogue only).
- Gun-Dec checked to 3-1 with the margins, not every stage.

Doc: `docs/hacks/vice/WIDESCREEN-HACK.md`.
