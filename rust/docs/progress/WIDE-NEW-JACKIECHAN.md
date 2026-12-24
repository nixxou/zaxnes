# Jackie Chan's Action Kung Fu (USA): a new widescreen hack

Lot of the WIDE-PARITY family (`docs/progress/WIDE-PARITY.md` gives the feature set), on
`feat/wn-jackiechan`. Pack sources: `zaxnes_zxpksources/jackiechanwide` (the owner's byte-identical
ca65 disassembly in `disasm/`, `src/wide.s`, `tools/build.py`, local probes in `probes/`).
First ROM: Jackie Chan's Action Kung Fu (USA), data CRC-32 `45A41784` (file `6F371F16`), MMC3,
128 KiB PRG, 128 KiB CHR.

## What the game does (read in the disassembly)

- Banks: each 8 KiB bank holds its number at offset 2 and can be mapped at `$8000` or `$A000`;
  the disassembly assembles every bank at `$8000`, so bank 11's code (mapped at `$A000`) reads
  with its labels `$2000` low. The HANDOFF's x and y of objects are swapped: `$0610,X` is the
  screen x, `$0620,X` the y.
- Objects: 16 slots, 0 Jackie, 1-6 his and the game's objects, 7-15 enemies (`$F6B7`). The x is
  9-bit: `$0600,X` bit 6 means x + 256, bit 7 x - 256 (bits 4/5 the same for y); bit 0 the object
  scrolls with the screen, bits 0+1 drawn. The scroll moves every object (`$C474`, `$C4DD`,
  `$C52D`) and removes one past 64 pixels left or right of the screen (`$C509`, `$C559`,
  `REMOVE = $C603`).
- Background: a section's map is column-first 32 x 32 metatiles in the level bank `$87`
  (`$7D:$7E` the entry under the camera, `$5A` a column, `$7F:$80` the tiles, `$81:$82` the
  attribute bytes); camera `$7A:$62`, last screen `$78`, `$AB` bit 7 a vertical section, `$EA`
  bit 6 no more columns drawn (the bonus stage's endless sky).
- Enemies: a list of entries per 32-pixel column (`$8A:$8B`, entries at `$AC`), read at the
  scrolling edge by `$F42D` (bank 11's `$A03F`, called from `$B490`): an entry is made at x 256 +
  13 (or -3) at its 8-pixel step of the column; the game makes no second object of an entry
  alive (`$05B0,X`, `$F695`).
- Life `$0702` (6), the damage routine `$DBE7: LDA #$FF / JSR $CA72`; lives `$0701`.

## Done

- [x] Step 1: disassembly copied to `jackiechanwide/disasm` (SOURCE.txt), `assemble.py` rebuilds
      the ROM with ca65/ld65: byte-identical.
- [x] Step 2: margin decoder `wide_decode/jackiechan.rs` (the section's map, checked against the
      nametables through `megaman::decode_row`; the nametables' ring while no columns are drawn;
      vertical sections left blank). Hack pack: sprites with their 16-bit x, removal bounds
      64 px past the wide view, list enemies made K = M / 32 columns ahead (memo of the entries
      made ahead, by entry and column), objects that moved past the bounds by themselves removed.
