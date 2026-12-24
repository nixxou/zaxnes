# Lot WIDE-NEW — Shadow of the Ninja (USA) widescreen

New widescreen hack pack for Shadow of the Ninja (Natsume, MMC3), first ROM the USA build (data
CRC-32 `DDD90C39`). Zaxnes branch `feat/wn-shadowoftheninja`; pack sources
`zaxnes_zxpksources/shadowoftheninjawide` (committed there by the coordinator).

## Step 1 — disassembly (2026-12-25)

- [x] The owner's byte-identical disassembly copied into `shadowoftheninjawide/disasm` (no ROM,
      no `__pycache__`, `SOURCE.txt`). Checked twice: its `build.py` rebuilds the ROM
      byte-identical (and rewrites the same `bank_*.asm`), and `tools/check_disasm.py` assembles
      every `bank_*.asm` with ca65 (equates for the labels the listing leaves inside data runs,
      `a:` for its absolute operands below `$100`): all 16 PRG banks identical.
