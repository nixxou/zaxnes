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
- [x] Margins' columns the nametables still hold for that place come from them (a crate taken
      away does not come back in the left margin), `megaman::column_is_current` shared.
- [x] A crate thrown at an asleep enemy wakes it (`$F977` from `wide_awake`), its routine takes
      the hit.
- [x] Options (common keys, bits and defaults): 1 `invincible` (off), 2 `no_slowdown` (on), 3
      `smooth_scroll` (off, component), 4 `margin_enemies`, 5 `margin_freeze`, 6
      `margin_freeze_tint`, 7 `chip_attacks_4_3`, 8 `margin_edge_spawns` (all on).
- [x] Hack doc `rust/docs/hacks/chipndale/WIDESCREEN-HACK.md` (from `tools/doc_body.md`,
      `tools/make_doc.py`).

## Checks (probes `chipndalewide/probes/zz_cnd_probe.rs`, headless)

- Zones 0-10 loaded (zone forced through a death, `$37`): every right margin decoded from the map.
- Zone A: the robot dog made asleep at x 328 (camera 0), awake at once without `margin_freeze`,
  landing at screen x 281 on the map's ground (y `$B0`, the screen's).
- A crate thrown at a dog held at x 299: knocked out at crate x 272 with `chip_attacks_4_3` off,
  no hit with it on.
- `margin_enemies` off: no sprite off the original screen; `invincible`: no hurt state in the same
  run that gets 21 frames of it without.
- `smooth_scroll`: the report is the next picture's camera, walking in steady 1.797 px steps.
- RAM parity at margin 0 against the plain game: not reached frame for frame (the hooks' cycles,
  about 1900 a frame in the sprites' clear, shift the task scheduler's frames in the long loops
  of a zone's start, and the inputs then fall elsewhere); the code paths are the game's with M 0.

## Other builds (Hackset, checked at the end)

Hook bytes, checks and the code around them compared with the USA ROM, then booted headless with
the packs (zone A, margin 128):

- (Europe) `84F7FC31` [!], PAL: the same code at the same places (banks 0-6 differ in data, bank 4
  `$8000`-`$803E` its spawn lists' pointers): its own pack `chipndale-europe-widescreen.zxpk`,
  catalogue entry `CHIPNDALE_EUROPE`; boots, the dog made asleep in the right margin as on the USA.
- Chip to Dale no Daisakusen (Japan) `D923EB5B` [!!] and the Disney Afternoon Collection's ROM
  (World) `9E8A45B7` [!!] (the USA's but 31 bytes of bank 2), NTSC: the USA pack by its
  signatures (whole pack); boot and play as the USA.
- USA translations (Spanish Darkc checked: bank 2 text only) take the USA pack by signatures.
- (Europe) (Beta) `24C5EF30` [!!], NTSC: other code (banks 6 and 7 moved): the widescreen's core
  hooks of bank 6 are not there, so only the two aids (invincible, smooth scroll: their places are
  the same code) and the decoder apply; the game in its simple mode (margins drawn, objects 4:3).
- The margin decoder alone (`for_rom`) knows USA, Europe, Japan and World.

## Open

- Vertical scrolling not played through (the probes could not drive the camera up a shaft).
- The second sprite page is not used: past 64 sprites the game's own flicker.
- Bosses' own sprite routines not widened.

## 2026-12-26/27: owner movies mv2 and mv3 (fix/chipndale-margins)

- mv2 (zone A, the shaft): the black squares beside it are cells of screen 0, the shaft being
  alone on its row of the map (row 4: `00 00 00 00 00 07 00`). The game's backdrop is black, its
  sky block 1 (metatile 3, tile `$11`). The decoder now fills a place with no screen with the
  block that fills most of that row of blocks on the camera's screen; option `margin_fill`
  (host bit 11, `MARGIN_FILL_BIT`, on; fillers carry `FILLER_TILE`, dropped by the composers of
  zax-nes and NesHawk while it is off). Zone A's start (off the grid on the left) gets the
  fence/sky/pavement rows.
- mv3 (ghost pole columns at the right edge, f394-f422): not reproduced. The app's own replay
  and the harness's show the wall at the same camera; the app logs "movie explorer: its
  checkpoint differs from the session's own" on the replay: some state is outside the savestate.
  Open; suspect a rollback or state load during the recording (owner asked).
- mv5 (the lab inside zone A, row 0 of its grid): the brown square on the table and on the big
  box was a crate taken away (metatile `$E0`, sub-palette 2) drawn over by the game with the wall
  in sub-palette 3; the decoder took the nametable's tile with the map's sub-palette. Now the
  nametable's sub-palette where its tile is not the map's. The junk columns at the lab's right
  end were ring columns the game never drew for that place (their other instance off the map):
  blank rows from an old clear matched the wall, the rule (4 matching rows, differences newer)
  took them. Now 24 of 30 rows must match (Chip's column drawer writes a column in two halves,
  frames 2261-2262 in the movie; a taken crate changes 2 rows).
- mv6 (the diner, zone 2, after a roll back; reproduced from the owner's own .ssauto turned into a
  movie's start state, `--load-state` does not run the decoder): row 6 had lost five crates (10 of
  32 columns differ) and was refused, black bars. The nametables' write times are 0 after a state
  load (not in the savestate), so no column of it could be current either. Now the map's takeable
  things (metatile terrain types 1 crate, $E flower box, $F lab crate: the high nibble of `$BEE0+m`)
  count as the map's in the row check and in `column_is_current`; with unknown times a column is
  current only if nothing else differs (a count alone let a wall column of another place through,
  a gap in the counter). This also likely explains live-only defects (mv3): a roll back clears
  the write times.
