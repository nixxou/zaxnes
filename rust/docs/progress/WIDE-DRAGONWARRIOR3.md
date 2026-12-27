# WIDE: Dragon Warrior III (USA)

Night lot of 2026-12-27, game 13 of the list (`widescreen-nuit/PROMPT.md`).

## State: not done (the disassembly only)

Done: the disassembly (`dragonwarrior3wide/disasm/zaxnes-local`, rebuilt byte for byte, SHA-1
`A867549B...`).

## Why it stopped there

- The map format is not in the disassembly's notes (`HANDOFF.md` maps the camera `$06D0`/`$06D1`,
  `$06D3` bit 0 the nametable, the player's tile `$2A`/`$2B`, the map `$8B`, the column drawers
  `$C6C2`/`$9C21`, a tile property table `$6DE0` in PRG-RAM), and reaching the overworld goes
  through the name entry and the personality quiz: more than the time the night left a game.
- Next step: find where `$C6C2` reads the map's tiles (likely a decoded window in PRG-RAM, which a
  decoder could read for the margins), from a state on the overworld.