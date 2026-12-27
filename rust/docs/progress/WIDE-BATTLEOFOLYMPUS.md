# WIDE: The Battle of Olympus (USA)

Night lot of 2026-12-27, game 28 of the list (`widescreen-nuit/PROMPT.md`).

## State: blocked (study only, nothing shipped)

- The probe did not get past the name entry (a keyboard of letters: the cursor moves, `END` is
  not reached reliably with timed presses). A savestate in play would unblock the rest.
- From the disassembly: the main loop (`$C05C`) calls the random number generator (`$D7DD`) once
  a frame, then waits for the NMI (`$D419`): an NMI hook would not move the random numbers, a
  per-frame hook is possible (StarTropics' design).
- A room is at most 3 screens wide (`$CA98`, `$CAF6`: `CPX #$03`), wider than the two
  nametables: the game redraws columns. Its collision map is decoded in RAM (`$0500`, from the
  level pointers `$36`/`$38`/`$3A`); the margins would take Blades of Steel's design (what the
  screen showed, by world column, keyed by the room).
- The camera is `$64:$63` (`$65` its limit), the PPU scroll `$28` (coarse, nametable) and `$25`
  (fine); the game state `$2E`.
