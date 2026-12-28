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
- Fifth review: JMP-shaped patches and per-instruction charges (an interrupt taken where the
  original takes it); the margins' objects also held in the draw, contact, hit, mover and fall
  loops' slot tests (free-slot cycles charged) and through a touch's or hit's handling; the
  handover charges the original's spawn path; a refused game entry is no longer reserved; objects
  kept past the original band stay the margins' (WV_GONE: the galleries' end no longer waits);
  cold code in the zone's page 1; wide_frame keeps X and Y.
- Not here (code reasons in the hack doc): margin_edge_spawns (no generators), driving stages'
  margins (road = screen width), climbing stages' margins, smooth scrolling in the parallax modes.

## Checks

- Parity: 6000 frames, options off: RAM equal every 250 frames, margins 0 and 128 (USA), 0 (Japan).
- Entries: ENTRYLOG build, 10 stages, 2000 frames: all made with the defaults plus invincible; with
  the defaults alone one entry of 8-1 waits in the reserve for a slot its live in-band holder
  never frees (the plays differ: the original's player stalls and dies elsewhere).
- Lag at margin 0 (margin_enemies on, no_slowdown off): walk1 and walk2, 2000 frames, USA 1-1,
  3-1, 8-1, 9-1 and Japan 2-1, 3-1, 8-1, 9-1: the original's lag frames frame for frame in all 16;
  RAM equal in 1596 of 1600 snapshots, the 4 others one scratch byte (a charge's last-cycle poll,
  the core's to settle).
- Lag at margins 64 and 128, matched cameras in the first life: 1-1, 3-1, 7-1, 8-1, 9-1 equal;
  whole runs 128/128/128, 34/33/69, 151/150/150, 124/115/115. Galleries' end equal (2560).
- Aids checked in the probe (level select, invincible, time, smooth report).
- Round 6: the game's entry finding its slot held by an object kept past the original's band now
  or since (`WV_GONE`) removes it, as the original did (9-1 `$941D` slot 12 at frame 444 again,
  was 1720); every original entry made on its frame or before at margin 128 from 8 stage starts,
  `$6E5`/`$6E7` (`entrychk`). The NMI vector goes through `wide_nmi`: a state made without the
  hold (PATCH=0) gets `$5007` before the game's NMI code: gallery from such a state, margin 0,
  lag 21/21 frame for frame, RAM equal at 37 snapshots. `break_x` refuses both sides past the
  ring (`c - 14` to `c + 22`). Gallery end at margin 128 now 2869 (the original 2566): the game's
  `$9C4A`, refused by the original for its slot, is made in the right margin and the end waits for
  it.
- Round 7: the children's free slot search (bank 12 $8A99, $8AA9, $8AB2) gives back a margin
  object's slot (reserve or removal) and takes the original's way; an object just past the band
  stays the original's until its band test (script, removal, moves on status 0 in the game's
  time); wide_nmi sets the hack RAM as at power-on for a state without the hold. EXTRACHK over
  30 runs (stages 1-9, 14, 15; $001, $021, $6E5): no unheld read of a hack-marked object but the
  loop's own slot test $F1F4. Judge's shn.st: lag 12/12, RAM 100/100. Gallery end at 128 back to
  2567 (the original's). m0suite unchanged (16/16 lag, 1596/1600 RAM).

## Not checked

- No owner movie for the game; the app's Options window not driven (catalogue only).
- Gun-Dec checked to 3-1 with the margins, not every stage.

Doc: `docs/hacks/vice/WIDESCREEN-HACK.md`.
