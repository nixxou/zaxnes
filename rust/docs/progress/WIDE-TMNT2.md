# WIDE: TMNT II: The Arcade Game (USA)

Night lot of 2026-12-27, game 5 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | done: `wide_decode/tmnt2.rs`, every stage from its screen list, layouts and blocks (792/792 tiles, 768/768 palettes against the nametables) |
| A2 objects in the margins | not done: 8-bit screen positions, moved back by each scroll and stopped at 0 (`$F793`); needs a rework of the whole object system |
| A3-A6 | not done (they need A2) |
| A7 invincible | done (health `$0568`/`$056A` refilled at `$FE6C`) |
| A8 no slowdown | done (overclock 255, `$FE47`) |
| A9 smooth scrolling | done (`$FE75`, 61 moving frames, offset 0) |
| A10 level select | done (paused, Select: state 4 step 2, the next stage) |
| A11 parity | done: RAM identical to the ROM without the pack at frames 2000-4999, margins 0 and 128, options off |
| A12 other builds | not done yet (Japan, Europe) |
| A13 disassembly, doc, probes | done: `tmnt2wide/disasm/zaxnes-local`, `docs/hacks/tmnt2`, `tmnt2wide/probes` |

## What was learned

- The game runs whole in its NMI; the main loop stirs the random number `$22` that the enemies
  read. Code in the NMI each frame, even cycle for cycle the same length as what it replaces,
  moved `$22` (an interrupt lands in another instruction). The widescreen asks for the margin
  once at the reset, before the wait for the PPU, with a path 28 cycles longer (4 polls of 7):
  the game is then exactly the original. The aids run code only while they are on.
- The `HANDOFF.md` of the local disassembly mislabels the camera (`$B7`/`$BA` are the scroll's
  step, the camera is `$B4:$B1`, fraction `$AE`) and the health (`$0568,X`, named `objTimer`).

## Commits

- zaxnes_zxpksources: `19ec087` (disassembly), `2a2b42b` (pack), doc commit.
- Zaxnes: `0013cf8a` (decoder, pack, catalogue), doc commit.
