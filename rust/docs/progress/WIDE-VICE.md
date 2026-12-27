# WIDE-VICE: Vice: Project Doom widescreen

Branch `feat/wag-vice`, packs from `vicewide` (branch `wag-vice` of the packs' sources).

## Done

- Decoder `wide_decode/vice.rs`: the stage's map as the column draw reads it, parallax and status
  rows from the nametables (a row is the map's when tile and sub-palette match on 26 of 32 columns
  and 3/4 of its non-blank tiles match), climbing stages (mode 1) and driving stages empty. USA
  and Gun-Dec.
- Packs `vice-widescreen.zxpk` (USA, CRC 753768A6) and `vice-japan-widescreen.zxpk` (Gun-Dec
  Japan, CRC 619BEA12; its code from $D58B to $DFD2 31 bytes lower).
- Options: margin_enemies (band, edge spawns, entries made once, slot rules, second sprite page,
  hurt from afar, children, the stand-on op's 16-bit distance, the galleries' sight),
  margin_freeze, margin_freeze_tint, quinn_attacks_4_3, margin_reserve, margin_freeze_slotless;
  aids invincible, no_slowdown, smooth_scroll, level_select.
- After the judge's review: sleepers woken and pictures remade at the game's own column only; the
  game's own entry refused for its slot kept in the reserve (made while in the band, its holder
  removed when past the original band); eviction only of objects still ahead of their column,
  children marked by parent slot; a new area keeps the live objects' records; pictures drawn from
  a turning start.
- Second review: the overclock with a margin is the frame's counted work (objects kept and past
  the original band, asleep skips, sprites, entries read and spawned, pictures, second-page
  sprites) times cycles from the probe's CYCLOG profile, plus a fixed part set by lag measures;
  the drawn object's asleep state cached for its sprites (the hack's own time about halved).
  Merged feat/wide-new (4db06ee3).
- Fourth review: the overclock and its counts dropped. The hack runs in the zone with the machine
  held ($5007 bit 6, from the reset): each hook gives back the 6502 cycles of the code it replaces
  ($501E charges, $5020 debts, page crossings counted), the game's work for the objects of the
  margins (update, draw, overlap tests, the wide edge's spawns) runs held ($501F), the NMI and IRQ
  vectors run the 7 entry cycles an interrupt taken in the zone had held. Merged feat/wide-new
  (c69b4508, 9aa2740b).
- Not here (code reasons in the hack doc): margin_edge_spawns (no generators), driving stages'
  margins (road = screen width), climbing stages' margins, smooth scrolling in the parallax modes.

## Checks

- Parity: 6000 frames, options off: RAM equal every 250 frames, margins 0 and 128 (USA), 0 (Japan).
- Entries: ENTRYLOG build, 10 stages, 2000 frames: all made with the defaults plus invincible; with
  the defaults alone one entry of 8-1 waits in the reserve for a slot its live in-band holder
  never frees (the plays differ: the original's player stalls and dies elsewhere).
- Lag at margin 0 (margin_enemies on, no_slowdown off): walk1 2000 frames, USA 1-1, 3-1, 8-1, 9-1
  and Japan 2-1, 3-1, 8-1, 9-1: the original's lag frames frame for frame; RAM equal every 20th
  frame but single scratch bytes of a few frames that end mid-logic (an interrupt taken inside a
  hook's patch).
- Lag at margins 64 and 128, matched cameras in the first life: 1-1, 3-1, 7-1, 9-1 equal; 8-1
  17/13, 63/66, 83/97 (an enemy made ahead hits Quinn); 64 and 128 give the same frames.
- Aids checked in the probe (level select, invincible, time, smooth report).

## Not checked

- No owner movie for the game; the app's Options window not driven (catalogue only).
- Gun-Dec checked to 3-1 with the margins, not every stage.

Doc: `docs/hacks/vice/WIDESCREEN-HACK.md`.
