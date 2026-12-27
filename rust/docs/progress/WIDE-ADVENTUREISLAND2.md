# WIDE: Adventure Island II (USA)

Night lot of 2026-12-27, game 23 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/adventureisland2.rs` from the round's screens, layouts and metatiles (bank `$C8`), self-check on the centre |
| A2-A6 | not done (enemies: x on 16 bits, `$0610`/`$0590`) |
| A7 invincible, A10 level select | not studied yet |
| A8 no slowdown | done (`$E0FD`) |
| A9 smooth scrolling | done (`$E142`, 109 moving frames, offset 0) |
| A11 parity | done: RAM identical at frame 2299 against the ROM without the pack (margin asked through the reset vector, +14 cycles = 2 polls) |
| A12 | Europe, Japan: not done yet |
| A13 | done |

Note: the Adventure Island (1) decoder does not apply: Adventure Island II has another engine
(screens and 32x32 metatiles, both axes).
