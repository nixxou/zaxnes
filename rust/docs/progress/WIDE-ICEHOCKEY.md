# WIDE: Ice Hockey (USA)

Night lot of 2026-12-27, game 16 of the list (`widescreen-nuit/PROMPT.md`); finished on
`feat/wag-icehockey` (packs: `wag-icehockey`), not merged.

## State: the USA build done; the other builds have no ROM here

| | |
|---|---|
| A1 margins | done: the rink the game draws whole in the two nametables, nothing past the boards |
| A2 players in the margins | done (`margin_enemies`): skaters, both goalies (the far one too), the puck and the teams' flags drawn with 16-bit x; only the drawing changes, every player already acts on the whole rink |
| A3 asleep / tint | waived: nothing is made ahead; 8 skaters, 2 goalies and the puck in fixed slots all match long, placed at each face-off (`$8BED`, `$8F52`), never removed or stopped by the camera (the only logic read of `$FD` is the goalies' half, `$A9EF`, the game's own rule) |
| A4 attacks 4:3 | waived: checks (`$AF35`), shots and passes use world positions anywhere on the rink in the original; no removal band, nothing cut at the screen's edge |
| A5 edge spawns | waived: no generators |
| A6 reserve / slotless | waived: no spawns, the eight slots are the eight skaters |
| A7 invincible | done (component): the knock-downs `$B21A`/`$B221` skipped for the pad teams' skaters (checks, goalie bumps, hard shots, lost fights); the game has no other damage; penalties stay |
| A8 no slowdown | done (component, `$807C`); without it 24 lines (no objects' margin) or 44 (with), measured for the same RAM as the ROM over 2400 frames |
| A9 smooth scrolling | done (`$8108`, x and y), 417 moving frames, offset 0 at margins 128 and 0 |
| A10 level select | done (component): Select in play puts the clock at 0:00 (`$CEB1`), the game ends the period its own way |
| A11 parity | done: margin 0/64/128/248 with no_slowdown off, game RAM identical to the ROM's after 2400 frames from power-on (menus and play) |
| A12 | Europe (`92924548`) and its Virtual Console build (`8C36176E`): not done yet, no ROM on this machine; the Japanese original (FDS, which Zaxnes runs): not done yet, no image here; a pirate copy of the USA ROM (`36BEF702`) looked at, not a build |
| A13 | done: disassembly, doc, probes and accessors patch in `icehockeywide/` |

## Notes

- Starting a game in the probe: Start on the title, right then A for the team, A, A, A, Start, then
  on the line-up down then A (the cursor goes to End).
- Choices made without asking: invincible means "never knocked down" (the game's only harm to a
  player); level select ends the period (a match has no stages).
- Not checked: the app with a real pad, a two-player game.
