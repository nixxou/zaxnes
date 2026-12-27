# WIDE: Blades of Steel (USA)

Night lot of 2026-12-27, game 24 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | partial: decoder `wide_decode/bladesofsteel.rs`, the rink (832 px, camera 16-568) from what the screen showed, no fallback (the ring's columns beside the screen can be stale); the rink's data not read yet (parts not shown since the game began stay empty) |
| A2 | not done (players and puck: x on 16 bits at `$0596/$0598`) |
| A3-A6, A10 | not applicable as such (sport) |
| A7 | not studied (the fights do damage) |
| A8 no slowdown | done (`$C225`) |
| A9 smooth scrolling | done (`$C25A`, the camera `$41:$40`) |
| A11 parity | done: RAM identical at frame 2999 against the ROM without the pack (margin asked through the reset vector, 14 cycles = 2 polls) |
| A12 | Europe, Japan: not done yet |
| A13 | done |
