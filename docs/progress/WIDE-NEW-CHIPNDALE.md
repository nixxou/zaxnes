# Lot WIDE-NEW — Chip 'n Dale Rescue Rangers (USA), a new widescreen pack

Branch `feat/wn-chipndale` (from dev); pack sources `zaxnes_zxpksources/chipndalewide` (the
coordinator commits them there), local probes in its `probes`. One ROM first: Chip 'n Dale Rescue
Rangers (USA), data CRC `8BF29CB6` (MMC1, 128 KiB PRG, 128 KiB CHR); the other builds at the end.

## Study (from the owner's disassembly, `chipndalewide/disasm`, byte-identical rebuild)

- A zone is a grid of screens of 256 x 240 (`$2E` across): the map's screen numbers at the
  pointer `$32` (fixed bank), each cell's flags at `$34` (bit 6 the camera may scroll right into
  it, bit 5 left out of it, bit 7 the vertical join). A screen is 8 x 8 blocks of 32 px at
  `$8000 + 64 (s - 1)` of bank 0 (1 from tile bank 6), a block 4 metatiles at `$B6E0 + 4 b` of
  the tile bank `$36`, a metatile's tiles at `$BAE0`/`$BBE0`/`$BCE0`/`$BDE0 + m`, its palette
  and terrain in `$BEE0 + m` (low 2 bits, high nibble).
- Camera `$FD:$FC` across (screen column, pixel), `$FB:$FA` down (screen row, line 0-239); it
  follows Chip at 136/137, at most 6 px a frame (`$D6A3`, `$D9F6`, `$DA50`).
- Objects: 16 slots (0-1 the rangers, 2-4 what they carry and throw, 5-15 enemies), x `$04F0`/
  `$0500`, y `$0510`/`$0520`, flags `$0400` (bit 7 on the screen, bit 4 world placed), status
  `$04D0` (bit 7 alive), behaviour `$04E0`. Bank 5 `$802F` each frame: screen test (on the
  screen when x - camera's high byte is 0, removed 96 px past the edges, or at once on another
  screen row), animation and sprites (`$8164`, 8-bit screen x). Bank 6 `$8000`: every live
  object's routine, on screen or not. Collisions (`$F92B`, `$F977`, `$F696`) are 16-bit and
  need both objects' bit 7.
- Spawns: the zone's list sorted by x (bank 4 `$8090`), an entry made when it is on the screen
  (`$80D8`: x - camera's high byte 0 and on the screen row): at the screen's edge.
- Terrain: a ring of two screens in RAM (`$0600`, a nibble a metatile) the column and row
  drawers fill from the map; read by `$EB3B` (16-bit world x, screen row).

## Done

- [x] Disassembly copied to `chipndalewide/disasm` (SOURCE.txt), rebuild byte-identical.
- [x] Margin decoder `wide_decode/chipndale.rs`: the map's screens, the cells the camera's row of
      cells joins across (flags), rows checked against the nametables at 4 columns.
- [x] Pack `chipndale-usa-widescreen.zxpk` (`tools/build.py --pack`): sprites' 16-bit x, objects
      shown and removed within the margins, list spawns at the wide edges, asleep enemies, the
      terrain past the screen from the map, crates thrown into the margins, a flyer's edge
      re-entry, smooth scrolling and invincibility components.
