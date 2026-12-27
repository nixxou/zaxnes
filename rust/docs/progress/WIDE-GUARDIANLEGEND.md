# WIDE: The Guardian Legend (USA)

Night lot of 2026-12-27, game 8 of the list (`widescreen-nuit/PROMPT.md`).

## State: blocked on A1

Done: the disassembly (`guardianlegendwide/disasm/zaxnes-local`, rebuilt byte for byte, SHA-1
`D00D73C7...`), the probe wrapper (`tgl.sh`), the intro corridor reached.

## What is known

- UNROM, 8 banks of 16 KiB, CHR-RAM; the code bank in `$04` (6 in the intro corridor).
- Scroll: `$A6`/`$A7` down (line, nametable), `$A8`/`$A9` across; committed by `$D4FD`.
- The corridors (the shooter, banks 5 and 1) are exactly 256 pixels wide: walls at both sides,
  nothing in the level past them, so their margins have nothing real to show (empty, or the
  backdrop).
- The labyrinth (the top-down "Area", bank 0, `$E560` sets an area up from `$18`/`$19`; `$B0`/`$B1`
  the screen across, `$B2`/`$B3` the map's size, `$BC`/`$BD` the map data) is flip-screen: its
  margins would be the neighbouring rooms, as Zelda's.

## Where it stopped

The intro corridor ends at a gate (frame ~2400 of `tgl_f2400.st`, `$A6` = `$3B`) where the ship no
longer moves with the probe's inputs (Up, A); the labyrinth was not reached in the time given to
the game, so its room format was not read.
