# WIDE: Ice Hockey (USA)

Night lot of 2026-12-27, game 16 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | done: the rink the game draws whole in the two nametables, nothing past the boards |
| A2 skaters and puck in the margins | not done (9-bit world x already; the sprite builder `$A148` is the place) |
| A3-A6, A7, A10 | not applicable (a hockey game; its menus choose the teams and speed) |
| A8 no slowdown | done, the main loop declared as the wait (`$8050`-`$8058`) |
| A9 smooth scrolling | done (`$8108`, 171 moving frames, offset 0) |
| A11 parity | done: RAM identical but for dead stack bytes |
| A12 | the European build not done yet |
| A13 | done |

## Note

The attract game is the easy way to the rink in the probe: the menus' line-up screen did not
let the probe's presses start a game.