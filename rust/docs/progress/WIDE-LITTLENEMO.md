# WIDE: Little Nemo: The Dream Master (USA)

Night lot of 2026-12-27, game 20 of the list (`widescreen-nuit/PROMPT.md`).

## State: blocked (study only, nothing shipped)

What is known, for the next session:
- In play in Dream 1 (Mushroom Forest) through the probe: from power-on Start every 100 frames
  from 300 to 1400, then A and B every 10 frames for 1400 frames (the dialogue), then right with
  A every 40 frames (Nemo has to jump the mushroom).
- The camera across is `$55:$56` (screen, pixels; `$1C` = `$56` is the scroll), not `$58/$59`
  as `HANDOFF.md` says; `$58` holds a constant 1-2 there.
- The nametable columns are queued in the buffer `$0400` (NMI upload `$F530`...), written by code
  at `$B885` and `$BAA8` with the bank at `$8000` = 0: the code runs from the 8 KiB bank at
  `$A000`, which the local disassembly does not split out (its banks are 16 KiB); the level format
  is still to be read there.
- The main loop / NMI split, the reset and the parity design are not studied yet.
