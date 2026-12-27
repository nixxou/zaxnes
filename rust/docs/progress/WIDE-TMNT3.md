# WIDE: Teenage Mutant Ninja Turtles III: The Manhattan Project (USA)

Night lot of 2026-12-27, game 30 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/tmnt3.rs` from the stage's screen table, blocks and attributes (pointers `$86`/`$88`/`$8A`, bank `$59`), self-check on the centre |
| A2-A6 | not done |
| A7 invincible | done: the two stores of a player's health after a hit skipped (bank 6 `$A449`, bank 7 `$D214`) |
| A10 level select | not studied yet |
| A8 no slowdown | done (`$F822`) |
| A9 smooth scrolling | done (`$F856`, 43 moving frames, offset 0; the high byte is `$FF` bit 0) |
| A11 parity | done: RAM identical at frame 2399 against the ROM without the pack (margin asked through the reset vector, 14 cycles = 2 polls) |
| A12 | Japan (TMNT 2): not done yet |
| A13 | done |

Notes: the PRG is 256 KiB (the file also has 256 KiB of CHR): the bank `$59` wraps on 32 banks.
