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
- [x] Step 3: options (the other packs' bits and the common defaults): 0 `margin_enemies` (on),
      1 `invincible` (off, component: `$DBE7 LDA #$FF` -> `#$00`), 2 `no_slowdown` (on, 255 lines;
      32 without), 3 `smooth_scroll` (off, component: `$7A:$62` after the frame's logic, the status
      bar's top `$5A x 32`), 5 `margin_freeze` (on: an enemy made ahead runs no behaviour, once it
      has a picture, until x in [-16, 272)), 6 `margin_freeze_tint` (on, `$3101 + 4n`),
      7 `jackie_attacks_4_3` (on: slots 1-6 keep the game's bounds), 9 `margin_reserve` (on: the
      pass ahead needs two free enemy slots). Not offered: `margin_edge_spawns` (nothing but the
      list is made at the edge), `margin_freeze_slotless`, `level_select` (not done).
      Probes: grey sprites 4-5 on the first corridor; `picture_camera()` follows the camera; an
      enemy put over Jackie in page + 256 neither hits nor is hit (page 0: both); invincible keeps
      the life at 6; 9000 frames, 43 entries made in every configuration, frames with the 9 slots
      busy 0 / 49 at margins 128 / 248 with the reserve (76 / 238 without).
- [x] Margin 0, no overclock (`WIDE_DEFINES=OVERCLOCK_LINES=0,NO_SLOWDOWN_LINES=0`): 3000 frames,
      the game's RAM but 19 frames of scratch bytes at section loads.
- [x] Step 4: catalogue `JACKIECHAN_USA` (`jackiechan-usa-widescreen.zxpk`), hack doc
      `docs/hacks/jackiechan/WIDESCREEN-HACK.md` (from `tools/doc_body.md`, `make_doc.py`).
- [x] Step 5, the Hackset's 20 ROMs of the game: Europe [!] (`7AE5C002`, PAL) the USA's code at the
      same places: `JACKIECHAN_EUROPE`, the same pack built for PAL; Japan [!!] (`59280BEC`) the
      same code and RAM with moved jump targets: `JACKIECHAN_JAPAN` (`JAPAN_PLACES` in build.py).
      `pack_for` over the 20: all take a pack (the Russian translation of the European build, NTSC,
      the USA pack by its signatures; the French/Spanish/Chinese translations and the Japanese
      t1-t5 theirs); three ROM hacks (super_bros_10, brave_boy, hulk_unl) without the enemies
      group (their spawn code differs). All 20 play to the second section with the margins'
      enemies (1600 frames, scripted). Portable states survey: 0 differences from 1800 on.

## Open / limits

- Vertical sections are one screen wide: empty margins (and the game's bounds there).
- Jackie's special attacks (Up + B, `$0706`) not followed into the margins.
- `level_select` not done (scenes `$DFA3`, `$C5`; the restart path at `$DB82`).
- Owner test in the app pending.
