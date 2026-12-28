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
| A6 reserve, slotless | done (bits 9, 10): two enemy slots left to the game, asleep ones given back; slotless pictures drawn by the game's DrawObject in a lent slot; off, the enemies made ahead kept in the hack's RAM (never in a game slot) |
| no_slowdown | done (bit 2): overclock 255; no lag in play in the three builds |
| smooth_scroll | done (bit 3): reported from the play loop after the camera's move; none on lag frames |
| invincible | done (bit 1): the hit's and the special move's health losses subtract 0 (every loss of `$3A` in the game) |
| level_select | done (bit 4): Select in play ends the section the game's own way (action `$0E`), through the stages to the ending |
| parity | core = reset vector (the zone made timeless, its cycles given back) + checks only; options off, margin 0: all RAM equal at 24 points of 6000 frames in the three builds; margins on, no_slowdown off: the whole hack in the timeless zone, each hook giving back the original's cycles by charges and debts, the game's work the margins add under the explicit hold: at margin 0 the PPU's position at the idle scan and the sprite build equal to the original's at every frame (USA, Europe, Japan, 6000 frames), RAM equal but the dead stack; at margin 128 too while the play is the original's (Japan, 5600 frames); with freeze and slotless off too (Japan 2E1, 6C1: every frame of 5500 equal, the game's RAM equal at 13 points); lag frames the original's where the play is (Europe 6 of 6, Japan 3831 and 7354 kept) |
| judge round 1 | fixed: margin sprites hidden when the page is given up (pause, game over, continue); beaten only on the game's defeat, other removals drop the made-ahead mark; no slots ahead in stage 4 section 2 nor with a stage-bank object; awake made-ahead foes counted on screen; screen-coordinate sprites and far pages keep the game's tests; grey flag read from the right bit; French label |
| judge round 2 | done: the pause, the game over and the $B7 path keep the margins' sprites with their high bytes (frozen enemies), cleared when the game rewrites the page or leaves play; lag by the timeless zone (AGENT-BRIEF item 23) instead of lines |
| judge round 3 | done: feat/wide-new merged again (the core counts an interrupt entry taken in the zone as game time: the tick's and the IRQ hook's charge-back removed, the IRQ hook with it); enemies made ahead live in the hack's RAM, never in the game's slots (item 27): lent a free slot only for their draw and, awake, their run, the game's RAM kept and put back around a run and the hack's SpawnEnemy, so every loop of the game sees its own slots with every option; a state of the original loaded with the pack: the first NMI makes the zone timeless and gives back the cycles it ran before (item 26) |
| A12 | done: Europe (PAL, same places), Japan (play loop and object drawer 29 bytes lower, `-D JAPAN`) |

## Lessons

- The game's frame is nearly full: lines of overclock never matched the original frame for frame;
  the timeless zone did, once the zone was made timeless at the reset (the first DMA's hook ran
  timed and shifted every later frame by 6 cycles) and the charges reached the core (78bb161d).
- The probe's CYCLOG loop steps the CPU by hand: it does not answer the decoder, so its pictures
  show the raw nametables; take pictures from the normal loop.
- Level select at the player's action needs a latch: Select works only when the player is free
  (action 0), and fighting inputs keep him busy.
- Smooth scrolling from the NMI was one picture late: the play loop's camera after its move is
  the next picture's.
- A margin picture with y above `$28` would be drawn in the status bar: skipped.
- A slot of the game lent to the hack must hold exactly what it held before, and the game must
  never see the hack's objects: keeping them in the zone RAM and lending a free slot for each
  draw or run was simpler and exact, where hiding them at each of the game's 23 slot loops left
  the slots' other bytes differing.
- Probes in `mightyfinalfightwide/probes` (`run.ps1` wraps the local `zz_new.rs`; `scan.py` and
  `reloc.py` check and find the hooks' places in another build).
