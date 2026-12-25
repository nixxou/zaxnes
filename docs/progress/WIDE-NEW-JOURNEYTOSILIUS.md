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
- [x] Decoder: a screen counts as shown from 8 of its pixels (scrolling down, the camera stands up
      to 7 px into a screen): stage 2's shaft shows only what it opens to.
- [x] Hack pack (`journeytosiliuswide/src/wide.s`, `tools/build.py`, zone fantôme at `$2000`, no
      data read in the zone): `$CD88` (an object's place) and `$E47F` (its sprites) rewritten in 16
      bits, the sprites' high bytes through a shadow moved with the game's flicker (`$C283`
      rewritten), the despawn band (96 px, 64 down) moved out by the margin for the enemies and
      their shots, Jay's shots by their own margin (`jay_attacks_4_3`).
- [x] Spawn lists read at the wide edge (bank 2 `$9020`), the columns between caught up once
      each way (level start, camera moves): made at 414 at margin 128, 542 at 248 (286 without).

## Step 3 — common options

Bits: 1 `invincible`, 2 `no_slowdown`, 3 `smooth_scroll` (component), 4 `margin_enemies`,
5 `margin_freeze`, 6 `margin_freeze_tint`, 7 `jay_attacks_4_3`, 8 `margin_edge_spawns`,
9 `margin_reserve`; defaults = the common ones (`jay_attacks_4_3` on as Blaster Master's).
- [x] Asleep: an enemy of a margin drawn with its last sprite set, not run (its first frame there
      runs to know its look); grey through `$3101 + 4n`; woken for good by a shot of Jay's
      (16-bit test, 12 px). Awake (freeze off): its `$16` held to the screen's edge for the game's
      8-bit tests, the collision tests in 16 bits (`$E72A` callers), no platform for Jay.
- [x] Invincible: `$EA36`, bank 6 `$AD35`, `$A332`; not the pits (`$CFA9`: Jay would fall for ever).
- [x] Smooth scroll: camera x and y with fractions at `$C0FB`: reported = drawn on every frame at
      margin 128.
- [x] M = 0: RAM (OAM included) the plain game's for 844 frames (the first lag frame of the plain
      game, which the overclock removes).
- Skipped: `level_select` (none in the game), `margin_freeze_slotless`.

## Step 5 — other builds (Hackset)

- Journey to Silius (Europe) [!] `AB671224`, PAL: the USA's code laid out otherwise, every place
  found once by its bytes (`probes/find_places.py`); pack `-D EUROPE`.
- Raf World (Japan) [!!] `9EFF96D2`: banks 6-7 and every place identical to the USA's (banks 1-2
  differ in data: title, sprites); the USA's pack built from its ROM.
- [x] Europe and Raf World packs: the same enemies and places as the USA's over 3000 scripted
      frames, the margins drawn (stage 1 Europe, stage 3 Raf World pictures).
- [x] Five ROM hacks / translations of the USA build (font change, Spanish, Brazilian, Arabic,
      Journey to Silius Plus) take the USA pack by its signatures and play.
- [x] Portable states survey (USA, Europe, Raf World): no load refused; the divergence is the
      margins' enemies'.

## Step 4 — catalogue, packs, tests

- [x] Entries `JOURNEYTOSILIUS_USA`, `JOURNEYTOSILIUS_EUROPE` (PAL), `RAFWORLD_JAPAN`; packs
      `journeytosilius-usa-widescreen.zxpk`, `journeytosilius-europe-widescreen.zxpk`,
      `rafworld-japan-widescreen.zxpk`; hack doc `rust/docs/hacks/journeytosilius/WIDESCREEN-HACK.md`
      (from `tools/doc_body.md`, `tools/make_doc.py`).
- [x] `cargo test --release -p zax-nes`: all green (90 test binaries); clippy: nothing new.
- [x] OAM: at margin 248 the sprites of the margins filled OAM (52 frames of 3000, the gauges
      overwritten); they now stop 16 places before its end (2 frames, as the plain game).

## Open

- Objects of screens the room does not open to (beside stage 2's shaft) are drawn over the
  margins' backdrop.
- Scrolling down or up the lists are the game's (rows at the screen's edges): the neighbouring
  screens' enemies come only when the camera goes across. No vertical margin.
- An awake enemy of a margin sees its screen x held to the edge for its own 8-bit AI tests.
- The beam drawn sprite by sprite (bank 6 `$B011`) keeps the original screen.
- Invincible does not cover the pits. No level select (the game has none).
- Owner test in the app pending.
