# WIDE: Kid Icarus (USA, Europe)

Night lot of 2026-12-27, game 6 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | vertical stages only (worlds 1 and 3): the stage closes on itself across, the margins are its other side (the row the game drew, around). World 2 (across), the sky world and the fortresses: not done |
| A2 objects in the margins | not done: 8-bit object positions (`$0700`, 16 bytes each), the enemies wrap like Pit |
| A3-A6 | not done (A2); A5 no generator found |
| A7 invincible | done (`SBC ($00),Y` at `$DB2E` to `SBC #$00`) |
| A8 no slowdown | done (`$EB2E`, the NMIs' sprite copy) |
| A9 smooth scrolling | done for the vertical stages (y = screen x 240 + line, read back: `$EFFE`) |
| A10 level select | done in the stages (paused, Select: bit 7 of `$AB`); not in a fortress |
| A11 parity | done: RAM identical to the ROM without the pack at frames 1000-3999, margins 0 and 128 |
| A12 other builds | done: Rev 1 and its Virtual Console release (places moved by `$38`, `configure`) |
| A13 | done: `kidicaruswide/disasm/zaxnes-local`, `docs/hacks/kidicarus`, `kidicaruswide/probes` |

## To validate by the owner

The vertical stages' margins repeat the screen's own rows: it is the stage (256 pixels wide,
closed on itself), not a copy, but it looks like the picture three times side by side. If that is
not wanted, the decoder should leave those margins empty (`$BE` = 2 and `$012F` 0 or 2).

## Commits

- zaxnes_zxpksources: `78d8f91` (disassembly), `1f5b33b` (pack), `8bd3dcb` (other builds, doc).
- Zaxnes: `6a7a1b9b` (decoder, pack, catalogue), the builds and doc commit.
