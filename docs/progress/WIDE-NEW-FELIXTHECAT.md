# Lot WIDE-NEW: Felix the Cat (USA) — a new widescreen hack

Branch `feat/wn-felixthecat`. Pack sources: `zaxnes_zxpksources/felixthecatwide` (the owner's
byte-identical disassembly in its `disasm`, local probes in its `probes`). One ROM first: Felix
the Cat (USA), MMC3, data CRC-32 `2CAAE01C`; then (Europe) `FBD48274`. Hack doc:
`rust/docs/hacks/felixthecat/WIDESCREEN-HACK.md` (from `felixthecatwide/tools/doc_body.md`).

## Steps

- [x] 1. Disassembly copied into `felixthecatwide/disasm` (no ROM, no `__pycache__`), with
      `SOURCE.txt`; `python -I build.py <rom>` re-disassembles and checks the banks:
      `REBUILD: OK (byte-identical)`, the `.asm` regenerated identical to the copy. The listings do
      not assemble with ca65 on their own (labels in the middle of instructions or data).
- [x] 2a. Margin decoder `wide_decode/felix.rs`: the stage's columns from the game's ring at
      `$6000` (32 columns of 16 px, 24 metatiles), past it decoded from PRG-ROM as `$EFB8` does;
      checked equal to the ring on every in-play column of a 1500-frame run. Masked column 0
      decoded, the screen's last column redrawn and its 12 masking sprites at x 248 dropped. Past
      the stage's ends, its first or last column repeated. New decoder option
      `fills_first_row_margins` (core, `ppu/tiles.rs`): without a vertical margin, the side
      margins of the screen's first row when the PPU kept none of it (fine Y past 1). Unit test
      of the column decoding.
- [x] 2b. Pack `felix-usa-widescreen.zxpk` (widescreen MMC5, code at `$2000`): NMI-end settings,
      a sprite page per build (`$500C`), the objects' cull test widened to M + 32 and each
      sprite's high byte. The game runs its objects some 96 px past each edge (its window).
- [x] 3. Options (Mega Man bits): 0 `margin_enemies`, 1 `invincible`, 2 `no_slowdown`, 3
      `smooth_scroll`, 5 `margin_freeze` (the map's objects past the window made ahead with the
      game's spawn, asleep, woken where the game makes them; 3 enemy slots kept free), 6
      `margin_freeze_tint`. Not applicable (doc 5): `felix_attacks_4_3` (timer-limited attacks
      that already hit unseen objects in the original), `margin_edge_spawns` (nothing made at the
      screen's edge), reserve/slotless (slots enough), `level_select` (not done).
- [x] 4. Catalogue entries `FELIX_USA`, `FELIX_EUROPE`, packs, doc; zax-nes tests.
- [x] 5. Hackset: Europe [!] its own PAL pack (fixed bank places moved); 32 of 38 files take a
      pack (translations and hacks by their bytes), the 6 mapper-254 pirate builds none.

## Checks

- 3000 frames, default options, no slowdown off: game RAM equal to the unpatched game's one frame
  later from the stage's start on (one lag frame of the hooks' cycles there).
- Stages 1-24 (`$33` poked): margins right on every kind seen; bonus room framed.
- Smooth scrolling: `picture_camera()` steady 2.08 px a frame running.
- Portable states survey (USA): no load refused, idle loop found; zax-nes tests green (-j 2).

## Open

- Owner test in the app; the grey tint is not shown by the harness picture (the core flags it:
  `sprite_tinted`).
- ~~Objects past the game's window cannot live awake~~ (2026-12-25): the hack decodes the terrain
  of an object past the ring from the stage (`$F284`, a cache of 8 columns, checked equal to the
  ring on 106 columns), keeps awake objects to the wider of the game's window and the wide view
  (`$E035`), and makes the map's objects ahead awake without `margin_freeze`. Margin 0: the game's
  state equal to the previous pack's on 8000 frames (only scratch bytes and the stack differ, the
  NMI landing elsewhere).
