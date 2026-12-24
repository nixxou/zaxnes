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
- [ ] 3. Common options (in progress): `margin_enemies` (0), `invincible` (1, component),
      `no_slowdown` (2), `smooth_scroll` (3, component), `margin_freeze` (5), `margin_freeze_tint`
      (6), `contra_attacks_4_3` (7), `margin_edge_spawns` (8), `margin_reserve` (9).
- [ ] 4. Catalogue entry (done: `CONTRA_USA`, `contra-usa-widescreen.zxpk`), hack doc, tests.
- [ ] 5. Other builds (Japan, Europe Probotector, PlayChoice-10, revisions).
