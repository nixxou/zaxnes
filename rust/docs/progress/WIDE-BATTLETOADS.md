# WIDE: Battletoads (USA)

Night lot of 2026-12-27, game 10 of the list (`widescreen-nuit/PROMPT.md`).

## State: not done (the disassembly only)

Done: the disassembly (`battletoadswide/disasm/zaxnes-local`, rebuilt byte for byte, SHA-1
`5C3A497A...`).

## Why it stopped there

- AxROM with one-screen mirroring: one nametable for the whole picture, so the margins can only
  come from the level data (no off-screen nametable to lean on).
- Every stage is its own engine path (`$10` the mode): horizontal scrolling with a parallax
  raster split (`$0700` a scroll per line, `$FEDA`-`$FF17`), vertical stages (bank 6's writes
  to `$2005` at `$9148`, `$9991`, `$9D83`, `$A586`), the speeder bikes, the descent, the
  surfboard: each needs its own decoder, with its own data in banks 1, 2, 4, 5, 6.
- With the other games of the night waiting, it was left for a lot of its own. Its HANDOFF
  (`disasm/zaxnes-local/HANDOFF.md`) maps the camera (`$87`/`$88`), the objects (`$87C2`) and the
  banks.
