# WIDE-SUPERC: Super C (USA) widescreen

Branches: Zaxnes `feat/wag-superc` (worktree `G:/3DSen/wt-ag-superc`), packs `wag-superc`
(`G:/3DSen/zxpk-ag-superc/supercwide`). ROM: Super C (USA), MMC3, data CRC `305B4E62`.

## Disassembly

`supercwide/disasm/vermiceli` (vermiceli/nes-super-c `be6ccce`, annotated, rebuilt byte for byte
with our own ca65/ld65 and its labels) and `supercwide/disasm/cyneprepou4uk`.

## Steps

- [x] A1 decoder `wide_decode/superc.rs`: the layout grid, screens of 8 x 8 super-tiles, rows 0-29
      of each screen shown (`Y_SCREEN` from the scroll's row down, the next screen above it).
- [x] Pack skeleton: frame settings, sprites (16-bit x, second page), enemy loop, list read ahead,
      records, generator, shots.
- [x] A11 parity: margin 0 and options off against no pack, RNG `$23` pinned, 2400 frames from
      power-on: RAM equal but the stack and `$07ED` (the bank switch's X backup), nametables equal.
- [ ] A2-A6 checks in play, every option
- [ ] Aids A7-A10 checks
- [ ] Doc, probes, other builds (A12)

## Choices made

- Enemies in the margins only in the horizontal levels (1, 3, 4, 8): the vertical and overhead
  levels (2, 5, 6, 7) are one screen across (the layout's other column is the empty screen 0).
- A margin's enemy gives its slot to the game's own when none is free (one past the left edge
  first), never to the hack's read ahead: the game's spawns are never refused for the margins.
