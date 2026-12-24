# Journey to Silius (USA) — new widescreen pack (2026-12-25)

Branch `feat/wn-journeytosilius` (worktree `C:/zaxbuild/wt-wn-journeytosilius`, from dev). Pack
sources: `zaxnes_zxpksources/journeytosiliuswide` (not committed there by this branch: the
coordinator commits them).

ROM: Journey to Silius (USA), MMC1, 8 x 16 KiB PRG, 128 KiB CHR-ROM, data CRC `E2C4EDCE`.

## Step 1 — disassembly

- [x] The owner's disassembly (G:/LB/FakeCatalog/nes/journeytosilius-disasm, made 2026-12-24)
      copied into `journeytosiliuswide/disasm` with `SOURCE.txt` (no ROM, no `__pycache__`).
- [x] `tools/rebuild_disasm.py`: every bank assembled with ca65/ld65 (a segment and `.org` added,
      `a:` for the absolute operands in the zero page, a branch into data by its address):
      byte-identical to the ROM.

## Step 2 — widescreen

- [x] Margin decoder `wide_decode/journeytosilius.rs`: screen map `$3A` → 8 x 8 blocks of 32 px
      (`$D9`) → 4 metatiles (`$3E`) → 4 tiles (`$40`), sub-palette `$42`, all in bank `$D8`;
      ring 512 x 240 (x modulo 512, y within its screen); the screens shown follow the camera's
      ways out (`$54` nibbles: right, left, down, up, `$F` a transition). Stage 1 at margin 128:
      both margins drawn, the left one empty at the level's start.
