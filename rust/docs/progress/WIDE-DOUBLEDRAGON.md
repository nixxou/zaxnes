# WIDE: Double Dragon (USA)

Night lot of 2026-12-27, game 27 of the list (`widescreen-nuit/PROMPT.md`).

## State: blocked (study only, nothing shipped)

- In the probe the title screen never reacts: Start (5 or 40 frames), A, from power-on over 2400
  frames and from a state, the picture stays the same; the camera `$DB/$DC` stays 0. To check in
  the app (an emulation or input question: `HANDOFF.md` notes the IRQ vector `$E165` as close to
  the main loop).
- Known from the disassembly: the camera `$DB/$DC` (x) and `$DD/$DE` (y), the scroll `$FD`/`$FC`,
  the column buffer `$0528` uploaded by `$CB9E` (fixed bank); the producer of the columns and the
  level format are still to be read (the Double Dragon II decoder does not apply as is).
