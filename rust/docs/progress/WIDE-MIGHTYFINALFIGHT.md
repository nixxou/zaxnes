# WIDE: Mighty Final Fight

Night lot of 2026-12-27 (`widescreen-nuit/PROMPT.md`). The hack's document:
`docs/hacks/mightyfinalfight/WIDESCREEN-HACK.md`; sources in
`zaxnes_zxpksources/mightyfinalfightwide` (disassembly: ghostdogtm's, rebuilt byte for byte).

## State: done in the three builds (USA, Europe, Japan)

| Item | State |
|---|---|
| A1 decoder | done: `wide_decode/mightyfinalfight.rs`, the section from the stage's own map (screens, metatiles, blocks, tiles), playfield rows 4-23, the ring resolved by the camera; the same tables in the three builds |
| A2 enemies in the margins | done (`margin_enemies`, bit 0): DrawObject's band 104 + OM (OM at most 128), 16-bit sprite x, margin sprites after the game's; the AI's distance kept true past 255 pixels; the list read ahead |
| A3 asleep, tint | done (bits 5, 6): a list entry seen in the margin skipped by UpdateEnemies until `$9E` passes it, then wakes facing the player; grey flag |
| A4 attacks 4:3 | done (bit 7): bit 7 of `$0560` kept clear off the 4:3 screen; off: an awake margin enemy within 256 px is hit and hits |
| A5 edge spawns | done (bit 8): the generator's gangs at 256 + OM + 16 / -(OM + 16); stage 4 section 2's generator drops from above (left as it is) |
| A6 reserve, slotless | done (bits 9, 10): two enemy slots left to the game, asleep ones given back; slotless pictures drawn by the game's DrawObject in a lent slot |
| no_slowdown | done (bit 2): overclock 255 |
| smooth_scroll | done (bit 3): reported from the play loop after the camera's move; none on lag frames |
| invincible | done (bit 1): the hit's and the special move's health losses subtract 0 (every loss of `$3A` in the game) |
| level_select | done (bit 4): Select in play ends the section the game's own way (action `$0E`), through the stages to the ending |
| parity | core = reset vector + checks only; options off, margin 0: all RAM equal at 24 points of 6000 frames in the three builds; margins on, no_slowdown off: 96 lines (16 at margin 0) give the original's lag (USA no real lag in both; Europe 56/55; Japan 53/51, the extra frames in fights the margins changed; margin 0 frame for frame) |
| judge round 1 | fixed: margin sprites hidden when the page is given up (pause, game over, continue); beaten only on the game's defeat, other removals drop the made-ahead mark; no slots ahead in stage 4 section 2 nor with a stage-bank object; awake made-ahead foes counted on screen; screen-coordinate sprites and far pages keep the game's tests; grey flag read from the right bit; French label |
| A12 | done: Europe (PAL, same places), Japan (play loop and object drawer 29 bytes lower, `-D JAPAN`) |

## Lessons

- The game's frame is nearly full: the hack's work without extra lines lags 1717 frames of 4612;
  the lines must be measured per margin state (16 at margin 0: 8 lagged one frame more).
- Level select at the player's action needs a latch: Select works only when the player is free
  (action 0), and fighting inputs keep him busy.
- Smooth scrolling from the NMI was one picture late: the play loop's camera after its move is
  the next picture's.
- A margin picture with y above `$28` would be drawn in the status bar: skipped.
- Probes in `mightyfinalfightwide/probes` (`run.ps1` wraps the local `zz_new.rs`; `scan.py` and
  `reloc.py` check and find the hooks' places in another build).
