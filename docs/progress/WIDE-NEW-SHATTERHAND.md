# Lot WIDE-NEW: Shatterhand (USA) widescreen (new game)

Branch `feat/wn-shatterhand` (worktree `C:/zaxbuild/wt-wn-shatterhand`, from dev). Pack sources in
`zaxnes_zxpksources/shatterhandwide` (not committed there: the coordinator commits). One ROM first:
Shatterhand (USA), data CRC-32 `AA20F73D` (whole file `80B3FFAF`), MMC3, 128 KiB PRG + 128 KiB
CHR. The other builds (Europe, Japan's Tokkyuu Shirei Solbrain) at the end.

## Steps

- [x] 1. Disassembly: the owner's (`G:/LB/FakeCatalog/nes/shatterhand-disasm`, read only) copied
      to `shatterhandwide/disasm` with `SOURCE.txt`; `disasm/assemble.py` assembles its listings
      with ca65/ld65 (WSL) and compares each bank with the ROM: byte-identical. Caution: the
      owner's files show every switchable bank at `$8000`; the game maps the odd banks at `$A000`
      (bank n at `$8000`, n + 1 at `$A000`), so an odd bank's `L_8xxx` runs at `$Axxx`. A second,
      linear listing at the runtime addresses (`tools/disasm.py`, realigned on the addresses a probe
      saw executed, `probes/traced.txt`) is in `disasm/linear`. The HANDOFF's section 3 (spawn
      interpreter in bank 0, records at `$03D0`) is the sound driver, not the enemies.
- [x] 2a. Margin decoder (`wide_decode/shatterhand.rs`, for the unpatched ROM too): the stage map
      (`$1E` screens 16 a row, `$14` 8 x 8 blocks of 32 px, `$12` 4 metatiles, `$10` 4 tiles,
      `$16` attribute: palette in bits 6-7, bit 5 + flag `$0540` a swapped metatile `$18`), banks
      `$C4D6 + $55`. Nametables: a ring of 64 x 30 tiles (world tile row mod 30). Checked: 768/768
      tiles of the screen match at stage 1; margins cut at the camera bounds `$38`-`$3B`.
- [ ] 2b. Pack: sprites in the margins, objects kept/spawned in the margins.
- [ ] 3. Common options.
- [ ] 4. Catalogue, pack, doc, tests.
- [ ] 5. Other builds.

## The game (study)

- Coordinates are 12.4 fixed point everywhere: camera `$31:$30` (x), `$33:$32` (y); player
  `$81:$80`, `$83:$82`; objects `$B0,X:$A0,X` and `$D0,X:$C0,X`, 12 slots (0-11), `$0600,X` bit 7
  in use (bit 6: never removed, bits 0-5 its spawn entry), `$0650` behaviour, `$0660`/`$0670` its
  picture, `$0680` facing, `$06E0` age.
- Object loop `$C97C` (fixed): per slot, `$C9A3` places it (`$5C`-`$5F` = position minus the camera
  in 12.4) and removes it outside a 12 x 12 grid of 64-pixel cells around the camera (table
  `$CA19`: kept from -64 to +320 px across and down, the cell code returned), `$CA85` draws it
  (metasprite `$F16C`), then its behaviour (bank 2 `$8004` = `$81A9`: dispatch on `$0650`, hit tests
  `$C02A`/`$C02D`).
- Spawning (bank 9 `$AE1D`, at each new strip of background drawn, `$05EC`): the strip's group of
  entries (x, y in 12.4), each made when `$8059` (bank 8) puts it in the 64-pixel band around the
  screen (codes 1 left, 2 right/bottom, 3 top; table `$8072`) and its side flag allows; `$0560` the
  entries' live flags.
- Sprites: every sprite goes through `$E281` (a pair from 12.4, `$E2B9` from pixels) or the
  metasprite routines (`$F16C` from 12.4, `$F18E` from pixels; per-sprite clipping `$F20F` forward,
  `$F30E` backward; `$F413` unclipped), the OAM order rotating every frame (`$6B`).
- Frame wait `$FF79`-`$FF7E` (`LDA $0F / CMP #$FF / BEQ`).
