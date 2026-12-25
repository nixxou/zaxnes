# Lot WIDE-PARITY, new game: Contra (USA)

Branch `feat/wn-contra` (worktree `C:/zaxbuild/wt-wn-contra`, from dev). Pack sources in
`zaxnes_zxpksources/contrawide` (not committed there by this lot: the coordinator commits them):
`disasm` (the owner's byte-identical disassembly, `SOURCE.txt`), `src/wide.s`, `tools/build.py`,
`probes` (local only, never in Zaxnes). One ROM first: Contra (USA), data CRC `F6035030`.

How the game works (read in the disassembly, `disasm/HANDOFF.md` and `ram.inc`):
- the whole game runs in the NMI; the camera is `$64:$65` (screen, pixel), the PPU scroll `$FD`
  and `$FF` bit 0; the game draws its columns 384 pixels ahead of the camera, so its two
  nametables hold the level from 128 pixels left of the screen to 128 right of it: no margin
  decoder, margins up to 128 (120 on the left, the column drawn next takes the place of the
  128th);
- 16 enemy slots, an enemy's x a screen x of 8 bits (`$033E + slot`) moved by its speed and the
  scroll (`$68`) each frame, removed past x 8 or 256 by the common movers (`$E837`, `$E8A7`);
- the level's list (bank 2 `$B419`) makes an enemy when the scroll reaches its column, at x 240;
  the soldiers' generator (bank 2 `$B523`) runs soldiers in from x 10 or 250;
- objects drawn by bank 1 `$AE9D` (26 objects: 2 players, 8 shot sprites, 16 enemies).

Steps:
- [x] 1. Disassembly copied into `contrawide/disasm` with `SOURCE.txt`; `build.py` rebuilds the
      ROM byte-identical (REBUILD OK, the regenerated listings equal to the copies).
- [x] 2. Widescreen: margins from the nametables (extents 0 off the horizontal levels and left of
      the level's start); enemies with a 16-bit screen x (the nearest value to the last one with
      the game's low byte), the list read ahead of the scroll by the margin, the game's removal at
      the wide view's edges, an enemy outside the original screen touching nothing; the
      background lookups of an enemy from its 16-bit x; sprites with their high bytes and the
      second page. Probe (level 1, invincible, holding right and fire): the list's enemies made
      at 256-368 at the start, asleep, waking on the original screen; soldiers from 379 and -117
      at margin 128; the level played to the boss.
- [x] 3. Common options (bits as the other packs): `margin_enemies` (0, on), `invincible` (1, off,
      component: the death call `$E2C9` NOPed), `no_slowdown` (2, on: 255 lines, else 64),
      `smooth_scroll` (3, off, component: `$64:$65` reported after the logic; probe: reported =
      drawn scroll on 624/624 frames at margin 128 and 622/622 at 0, none with the option off),
      `margin_freeze` (5, on) and `margin_freeze_tint` (6, on): the list's enemies made in the right
      margin asleep until the original screen, grey; `contra_attacks_4_3` (7, on): off, the players'
      shots with a 16-bit x, removed at the wide edges, the enemies' touch by them moved to x 128
      (probe: 2 of the 3 soldiers coming in at 317-347 killed in the margin, none with it on);
      `margin_edge_spawns` (8, on): the soldiers' generator at 10 - M / 250 + M, its ground looked
      for there; `margin_reserve` (9, on): a margin spawn leaves two slots free, else waits (made
      later at its true place). Not done: `level_select` (none in the game),
      `margin_freeze_slotless`.
- [x] Lag (probe_lag, 4000 frames of level 1, invincible): original 0 of 3220 play frames; pack at
      margin 0: 0; margin 128, 64 lines: 14; with "No slowdown": 0; freeze and 4:3 shots off: 9.
- [x] Levels 2-8 run (level forced at load): margins hidden on the base levels and the waterfall,
      enemies in the margins on the snow field, energy zone and hangar; the camera stops where the
      original's does with the same inputs (the probe's simple play).
- [x] Background extents: 96 on the left, 112 on the right (the game's attribute columns, written
      with the columns 384 pixels ahead, take the colours of the leftmost 32 pixels of a 128 margin;
      seen on Probotector), 0 left of the level's start and right of the scroll's end ($58 kept).
- [x] 4. Catalogue entries `CONTRA_USA`, `PROBOTECTOR_EUROPE`, `PROBOTECTOR_EUROPE_NTSC` (options
      `CONTRA_OPTIONS`), packs `contra-usa-widescreen.zxpk`, `probotector-europe-widescreen.zxpk`,
      `probotector-europe-ntsc-widescreen.zxpk`; hack doc `rust/docs/hacks/contra/WIDESCREEN-HACK.md`
      (source `contrawide/tools/doc_body.md`, `tools/make_doc.py`); `cargo test -p zax-nes` green.
- [x] 5. Other builds (Hackset, `Probotector.7z`):
      - Contra (World) (Anniversary Collection) `755B7D59`, Contra (World) (Konami Collector's
        Series) `7708B286`: the USA pack by its signatures (only bank 2 text and three data bytes
        differ), same run as the USA's;
      - Probotector (Europe) `B13F00D4`, PAL: its own pack (-D EUROPE, every place found by the bytes
        around it, the code compared: only address operands differ); runs with enemies in the
        margins (probe and picture);
      - PlayChoice-10 (GoodSet dump only, `zz_`): its fixed bank's code moved from `$E9ED`: the
        enemies group refused by its checks, the Base alone (the hack then keeps the enemies to the
        original screen: `ENEMY_HOOK` test);
      - Contra (Japan) and Contra (World) (Ja): VRC2 (mapper 23) with CHR-ROM and other code: not
        done (a port of its own).
- [x] End of a level (camera put on screen 10 of level 1 at its load): the scroll slides to `$0C00`
      and stops, the right extent 0 there, the left 96; the boss's screen drawn.
- [x] Portable states survey (`ZAXNES_PACK_ROMS`, USA and Probotector): no load refused, the idle
      loop reached; the pictures and RAM diverge as the margins' enemies make them.
- [x] `margin_enemies` off, and margin 0: no enemy outside 0-255, none asleep, the same run.
Open: an owner run in the app; enemies awake in a margin decide from the game's 8-bit x (a turret
left behind may fire away from the players).
