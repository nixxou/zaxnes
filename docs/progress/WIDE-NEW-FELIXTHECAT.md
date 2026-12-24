# Lot WIDE-NEW: Felix the Cat (USA) — a new widescreen hack

Branch `feat/wn-felixthecat`. Pack sources: `zaxnes_zxpksources/felixthecatwide` (the owner's
byte-identical disassembly in its `disasm`, local probes in its `probes`). One ROM first: Felix
the Cat (USA), MMC3, data CRC-32 `2CAAE01C`.

## Steps

- [x] 1. Disassembly copied into `felixthecatwide/disasm` (no ROM, no `__pycache__`), with
      `SOURCE.txt`; `python -I build.py <rom>` re-disassembles and checks the banks:
      `REBUILD: OK (byte-identical)`, the `.asm` regenerated identical to the copy. The listings do
      not assemble with ca65 on their own (labels in the middle of instructions or data).
- [x] 2a. Margin decoder `wide_decode/felix.rs`: the stage's columns from the game's ring at
      `$6000` (32 columns of 16 px, 24 metatiles), past it decoded from PRG-ROM as `$EFB8` does
      (pointer list `($0304)`, metatiles, pairs `($CE)`, runs `$A617`, overlay `$6C00`/`$6D00`
      through `$7000`); checked equal to the ring on every in-play column of a 1500-frame run.
      Nametables mirrored horizontally (one 256-px ring across): stage line `y` on plane line
      `y + 96`; the PPU's x = camera `$B7:$B9` - 8. Masked column 0 decoded, the screen's last
      column redrawn and its 12 masking sprites at x 248 dropped (`masking_sprites`). New
      decoder option `fills_first_row_margins` (core, `ppu/tiles.rs`): without a vertical margin,
      the side margins of the screen's first row when the PPU kept none of it (fine Y past 1).
- [x] 2b. Pack `felix-usa-widescreen.zxpk` (widescreen MMC5, code at `$2000`): NMI-end settings,
      a sprite page per build (`$500C`), the objects' cull test widened to M + 32 and each
      sprite's high byte (bank 2 `$8071`, `$81A0`, `$8085`, `$80D5`). The game itself runs its
      objects some 96 px past each edge (its spawn window, `$0300 + 12` / `$0302 - 12` in 8-px
      units, the ring of 512 px it keeps for the terrain), so they are seen in the margins as the
      game runs them.
- [ ] 3. Options: margin_enemies, invincible, no_slowdown, smooth_scroll done; freeze/tint, edge
      spawns, attacks 4:3: see below.
- [ ] 4. Catalogue entry, doc, sync, tests.
- [ ] 5. Other builds.

## Notes

- Felix's attacks (slot 1, kind `$0C`) end on a timer (`$071E`), not at the screen's edge, and hit
  what they meet in the game's window, seen or not (the original 4:3 game too).
- Probe: `felixthecatwide/probes/zz_felix_probe.rs` (FX_KEEP `03CD=C0` keeps Felix unhurt).
