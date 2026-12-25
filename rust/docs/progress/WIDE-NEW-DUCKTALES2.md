# Lot WIDE-NEW — DuckTales 2 (USA)

A new widescreen hack pack for DuckTales 2 (USA) (data CRC `73C7FCF4`, UNROM, CHR-RAM, vertical
mirroring), to the feature set of `docs/progress/WIDE-PARITY.md`. Branch `feat/wn-ducktales2`
(worktree `C:/zaxbuild/wt-wn-ducktales2`); pack sources in
`zaxnes_zxpksources/ducktales2wide` (the coordinator commits them).

## Step 1 — disassembly

`ducktales2wide/disasm`: the owner's byte-identical disassembly (from `G:/LB`, 2026-12-24, its
`SOURCE.txt`), without the ROM. `tools/check_disasm.py` assembles the eight banks with ca65/ld65
(absolute operands below `$100` forced, labels of branches into data equated) and finds them
identical to the ROM; `disasm/build.py` rebuilds them the same.

## What the engine gives (read in the disassembly)

- **Level:** read straight from the ROM, banks 4-5 (`$C925`, the column drawer `$CA57`): a grid of
  8 screens across (256 px) by 6 down (240 lines; `$F106` carries line `$F0` into the row), room
  `($4B)[8 row + screen]`, 64 bytes of 32 x 32 structures at `[$8000] + 64 room` (bit 14: bank
  5), four metatile tables `$4D/$4F/$51/$53`, four tile tables `$55/$57/$59/$5B`, attributes
  `$5D` (pointers copied to RAM at the level's start, `$C1B6`). The margin decoder needs nothing
  else: `wide_decode/ducktales2.rs`.
- **Camera:** `$18:$17` = Scrooge's x - `$80`, kept to `[0, $700]` and snapped to a screen's edge
  where the room map has no screen next (`$EA97`); `$1B:$1A` down, `$1A` 0 but in the vertical
  scrolls between screens (objects stop then: `$C25E`). The status bar covers the top 48 lines
  (a `$2006` split, `$C720`).
- **Objects:** 16 slots, type `$03FE + slot`, x `$04AE/$04BE`, y `$04DE/$04EE` (world, 16-bit),
  19 fields `$03FE + 16 k`. The object loop (`$F244`) removes one outside `[max(camera - 16, 0),
  +288)` (four types excepted) and dispatches the rest (bank 5 `$8E51` table, bank 6 handlers),
  each drawing itself through the one metasprite routine `$D0E6`, which drew a sprite only with
  both screen high bytes 0. Collisions with Scrooge and with the terrain are in world coordinates
  (`$F2D9`, `$C925`): a margin enemy collides by itself.
- **Spawns:** the list of (level `$C8`, screen row `$1B`) (`$F430`), entries (column / 8, y,
  type) sorted by column; a 16-pixel strip past the edge the camera moved towards (`$F395` right,
  `$F3B7` left), the whole window when a room starts (`$F3DB`); an entry alive (`$041E`) is not
  made again, one killed is flagged in the list (`$8D44`).
- **Edge flyers:** bank 6 `$93ED` (an object at screen x 76-179 sends one from camera + 268 or
  camera - 12, by Scrooge's facing), `$AC9F` (camera + 264).

## Step 2-3 — the widescreen and the common options

- [x] Margin decoder (`wide_decode/ducktales2.rs`): 1406 of 1406 playfield tiles of the
      nametables matched on the first screen of the Niagara level (Python check from the probe's
      dump); the status bar's rows left to the nametables.
- [x] Pack (`ducktales2wide/tools/build.py`, `src/wide.s`): sprites in 16 bits; the objects'
      window and the list's strips past the margin (`margin_enemies`); asleep in the margins
      (`margin_freeze`, frame run and undone, children refused) and grey (`margin_freeze_tint`);
      `margin_reserve`; `margin_edge_spawns`; the distance to Scrooge saturated; `smooth_scroll`.
      Probe (Niagara, margin 128, walking right): enemies made at 316-391 asleep and grey (38
      sprites at most), awake on reaching the original's window; off, the original's places
      (made at 257-264).
- [x] `invincible` (bit 1, component, no code: the damage routine `$F211` returns at once;
      probe: HP `$CF` stays `$30` over 30000 frames of random play) and `scrooge_attacks_4_3`
      (bit 7, on): a thing of type `$8D` up (rocks, chests) away from its home place keeps the
      original's window. Probe: such an object moved to screen x 300 is removed with the option
      (or with `margin_enemies` off), kept without it.
- [x] `smooth_scroll` (bit 3): `picture_camera()` = the scroll the PPU drew on 400 of 400 frames
      of a walk, margin 128 and 0; none reported with the option off.
- [x] Options and bits: 0 `margin_enemies` (on), 1 `invincible` (off), 2 `no_slowdown` (on),
      3 `smooth_scroll` (off), 5 `margin_freeze` (on), 6 `margin_freeze_tint` (on),
      7 `scrooge_attacks_4_3` (on), 8 `margin_edge_spawns` (on), 9 `margin_reserve` (on): the
      common defaults. Not done: `level_select` (the game's map already picks the level),
      `margin_freeze_slotless` (a sleeping enemy is the game's object in its slot).

## Step 4 — catalogue, packs, doc

- [x] `DUCKTALES2_USA` (`ducktales2-usa-widescreen.zxpk`), hack doc
      `docs/hacks/ducktales2/WIDESCREEN-HACK.md` (from `tools/doc_body.md`, `tools/make_doc.py`).
- [x] `cargo test -p zax-nes` green (2005 passed) with the five entries.

## Step 5 — the other builds (Hackset, [!]/[!!] first)

| Build | Data CRC | Status |
|---|---|---|
| (Europe) [!] | `096D8364` | own pack, PAL: boots, margins drawn, enemies made asleep in the margins (probe) |
| (France) [!!] | `30C5E6CF` | own pack, PAL: the same |
| (Germany) [!!] | `0D14285A` | own pack, PAL: the same |
| (Japan) [!!] | `EDDCC468` | own pack: the same (its GoodSet patched copy `B624C4D8` takes it by signatures) |
| (World) (Unl) [!!] (Disney Afternoon Collection) | `57085979` | the USA pack by its signatures: the same |
| (USA) Spanish translation, sprite fix | | the USA pack by its signatures |
| (Europe) (Beta) [!!] | `89EC53C8` | not taken (its code differs where the hack hooks) |
| UNROM to MMC3 conversion | `B224E622` | the USA pack by its signatures (the bank switch checked up to its write only, 7 bytes: the conversion writes its register otherwise) |
| DuckTales 2 Deluxe | `F825B2A3` | takes the USA pack by its signatures; its own level format (12 rows down, rooms from the grid, bank 7 + `$C8`) is read by the decoder: margins drawn (checked on Niagara) |

The builds before the USA one have 10 object slots (fields 10 bytes apart, the RAM after them
`$72` lower) and their code moved by a few bytes: `ducktales2wide/tools/port.py` finds every
place, `build.py` assembles with `-D SLOTS10`.

## Open

- The vertical scrolls between screens were not reached by the probes (random play and the
  walk never left the first screen row); the decoder places each row by the camera's line.
- A sleeping enemy's frame is run and undone: side effects outside its fields stay.
- Owner test in the app.
