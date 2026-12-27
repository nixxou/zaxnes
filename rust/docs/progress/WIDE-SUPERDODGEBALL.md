# WIDE: Super Dodge Ball (USA)

Night lot of 2026-12-27, game 19 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/superdodgeball.rs`, the court drawn whole in the two nametables, only rows scrolling with the camera, `$C5` bit 7 |
| A2 | not done (players and ball: x on 16 bits, the game's cull at `$E3F7`) |
| A3-A6 | not applicable as such (sport) |
| A7, A10 | not studied (the players have hit points; World Cup is a chain of matches) |
| A8 no slowdown | done (`$EFDE`) |
| A9 smooth scrolling | done (`$F12E`, 52 moving frames, offset 0) |
| A11 parity | done: RAM identical at frame 2999 against the ROM without the pack (margin asked at the reset, 15 cycles like the game's) |
| A12 | Europe, Japan: not done yet |
| A13 | done |
