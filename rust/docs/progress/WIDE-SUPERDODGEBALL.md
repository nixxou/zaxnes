# WIDE: Super Dodge Ball

Night lot of 2026-12-27, game 19 of the list (`widescreen-nuit/PROMPT.md`); finished by the agent
of `feat/wag-superdodgeball` (packs: branch `wag-superdodgeball`), after the Adventure Island II
model. The hack doc: `docs/hacks/superdodgeball/WIDESCREEN-HACK.md`.

## State: every option done or waived with a code reason; to the judge

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/superdodgeball.rs`, the court drawn whole in the two nametables, only rows scrolling with the camera, `$C5` bit 7 |
| A2 `margin_enemies` | done: the game's off-screen freeze (`$E3F7`, 160 from the centre) moved out by the margin at its frozen path (`$E463`); the sprite build's entry (bank 5 `$8000`) goes to the hack's copy of the build, which draws a sprite past the screen's edge in the margins |
| A3 `margin_freeze`, `margin_freeze_tint` | done: in a margin a player stays frozen as the game freezes him, his draw record made from his slot (`asleep_record`), grey; he wakes within 160 as the game wakes him |
| A4 `sam_attacks_4_3` | done: the wrap of a player knocked across the screen (bank 1 `$9AC3`, shots of kinds 8 and 11): at the 4:3 edges (on, the game's) or the wide view's (off). The ball is never removed nor wrapped by the game |
| A5 `margin_edge_spawns` | waived: no generators; the twelve players are made when the teams are set (bank 4 `$80BF`), nothing is made in a match (`$C2D9` picks a pass's team-mate) |
| A6 `margin_reserve`, `margin_freeze_slotless` | waived: twelve fixed slots for twelve players from the match's start (`$C998`), none freed nor asked for |
| A7 `invincible` | done: the one damage place (bank 3 `$966D`) keeps the life of the player's team (`$7A`/`$7B` bit 7) |
| A8 `no_slowdown` | done (`$EFDE`); without it 8 overclock lines with an objects' margin, 0 without |
| A9 `smooth_scroll` | done: `$FD`/`$EC` reported at `$F12E` and `$F13A` (every frame the game reaches its sprite 0 wait); 60 of 61 moving frames offset 0 |
| A10 `level_select` | done: World Cup match, pause, Select: the other team emptied, the match won the game's way, the next match |
| A11 parity | timing only, but real: RAM equal to the original but the stack through frame 1480 from power-on (options off, margin 0); the hooks' 9 cycles (sprite build entry, per frozen player) then move a lag frame (the game runs late one frame in two), so a movie made without the pack desyncs after about frame 1500; the logic's frame counter within 1 at 2400 frames |
| A12 | done: USA Virtual Console (USA pack by signatures), Japan (`-D JAPAN`, its own pack), Japan Virtual Console (Japanese pack by signatures); no European build on this machine |
| A13 | done: disassembly, doc, probes, accessors patch in `superdodgeballwide/` |

## Choices made without asking

- The per-frame work in the match NMI (`$EFE1`), not in the logic: the logic is cut by the NMI
  and runs late, so cycles there change the match; the NMI's time is absorbed by the sprite 0
  wait.
- The sprite build copied (generated from each ROM, `tools/copy_build.py`) rather than hooked
  per sprite: per-sprite hooks cost cycles at margin 0 on every sprite and moved the game's lag
  far more (the logic counter 4 frames off at 2400).
- `margin_freeze` uses the game's own freeze (D27): with it on the original's rule is the asleep.
- The hero key `sam_attacks_4_3` (Sam, the USA team's captain).
- `HACK_LINES_0` 0: one line already ran the logic 4 frames ahead at 1600.

## Judge round 1 (fixed)

- The margins' records filled the 64-sprite page before the screen's players: the copy's draw loop (`wide_draw`) draws the records near the screen first; E5 and E4 centres equal on the judge's `s1195.st` (40 frames).
- The World Cup's screens after a match showed the airplane in the margins (stale high bytes): no objects' margin outside a match or once it is over (`$78` bit 2), the page cleared then; the build outside the match's NMI (`$0100` not `$C0`) is the game's.
- The decoder limited to tile columns 4-59 (the camera's clamps `$20`-`$E0`).
- `asleep_record` sets the draw flags as `$C0F9`-`$C149` and skips the sort entry as `$E34A`.
- The frame's settings moved from `$EFE1` to `$F00D` (not on NMIs that cut a late phase); the desync did not move.

## Not checked

- The wrap of a knocked player at run time (the special shots of kinds 8 and 11 were not
  reached by the probe's inputs).
- The owner's movies: none for this game.
