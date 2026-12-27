# WIDE: Adventure Island II (USA)

Night lot of 2026-12-27, game 23 of the list (`widescreen-nuit/PROMPT.md`); taken up again the
same day after the owner's review (every option of the Options window, unless the game cannot).

## State: done for the USA build; other builds have no ROM here

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/adventureisland2.rs` from the round's screens, layouts and metatiles (bank `$C8`), self-check on the centre |
| A2 enemies in the margins | done: read-ahead and removal band moved out by OM (at most 160), every passed column swept (`$DA1D`), sprites placed on 16 bits (`$E786`), the game's flags kept |
| A3 asleep, tint | done: entries made past `[-96, 352)` skip their script (`$DD08`) until x < 320 / -32 and up |
| A4 attacks 4:3 | done: on, unseen past the edge as the original's; off, drawn and colliding in the same margin (`$FD55`) |
| A5 edge spawns | done: the one edge spawn (bank 11 `$A9C3`, mount `$40`) made at the wide edge |
| A6 reserve, slotless | done: margin spawns leave two slots, wait when they cannot (made at the game's column at the latest); slotless sleepers drawn by the game's draw in a lent slot |
| A7 invincible | done: `$DEBE`, `$DF47`, `$D034` (pits and water still kill) |
| A8 no slowdown | done (`$E0FD`); off: 16 lines, ended at the wait `$E0B5` (`idle_loop`) |
| A9 smooth scrolling | done (`$E142`, 109 moving frames, offset 0) |
| A10 level select | done: Select in play ends the stage the game's own way (`$F448`) |
| A11 parity | widescreen off: the original; on at margin 0 or every option off: the game's logic, timing within a lag frame (`$6F` 189/189 and 190/189 at frame 2400), never more lag |
| A12 | Europe and Japan (*Takahashi Meijin no Bouken Jima II*): no ROM on the disk, never downloaded |
| A13 | done |

Checks: probe runs in round 1-1 (`adventureisland2wide/probes`), see the hack doc section 5.

Note: the Adventure Island (1) decoder does not apply: Adventure Island II has another engine
(screens and 32x32 metatiles, both axes).
