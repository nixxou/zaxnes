# WIDE-SUPERC: Super C (USA) widescreen

Branches: Zaxnes `feat/wag-superc` (worktree `G:/3DSen/wt-ag-superc`), packs `wag-superc`
(`G:/3DSen/zxpk-ag-superc/supercwide`). ROM: Super C (USA), MMC3, data CRC `305B4E62`.
The document: `docs/hacks/superc/WIDESCREEN-HACK.md` (from `supercwide/tools/make_doc.py`).

## Disassembly

`supercwide/disasm/vermiceli` (vermiceli/nes-super-c `be6ccce`, annotated, rebuilt byte for byte
with our own ca65/ld65 and its labels) and `supercwide/disasm/cyneprepou4uk`.

## Steps

- [x] A1 decoder `wide_decode/superc.rs`: the layout grid, screens of 8 x 8 super-tiles, rows 0-29
      of each screen shown (`Y_SCREEN` from the scroll's row down, the next screen above it).
      Model: every row 32/32 on levels 1, 2, 5, 7, 8; pictures continuous on levels 1-8.
- [x] Pack: frame settings, sprites (16-bit x, second page), enemy loop, list read ahead,
      records (asleep without a slot, the reserve), generator, shots.
- [x] A11 parity: margin 0 and options off against no pack, RNG `$23` pinned, 2400 frames from
      power-on: RAM equal but the stack and `$07ED` (the bank switch's X backup), nametables equal.
- [x] A2-A6 in play: enemies born to dx 383, asleep and grey, soldiers at the wide edges (375-378),
      shots off 4:3 kill in the right margin (3 against 0), REVIEW 2 entry sets equal (levels 1, 3;
      4 and 8 only extra entries), the reserve seen with a FEW_SLOTS test build.
- [x] Aids: invincible (2 lives kept against 0), no slowdown (0 lag), level select (level 4 picked),
      smooth x (394/394 level 3) and y (69/69 level 7, 185/185 level 2, 988/988 level 6).
- [x] Sleepers' pictures: a sleeper whose sprite is still 0 drawn with its kind's (seeded per level
      from the original's first frames, then learned); only kinds that never draw stay unseen.
- [x] CPU time: 160 lines with enemies in the margins (0-2 lag frames measured; 128 lines gave 9).
- [x] A12: Super C (World) Anniversary `6CA0B45C` and Konami Collector's Series `69603DB7` by
      signatures (catalogue entries, decoder CRCs), first level played. Probotector II Europe
      (own pack, -D PROBOTECTOR; World by signatures) and Super Contra (own pack, -D JAPAN): places
      found by bank alignment then by routine, first level at M128 with margins and enemies,
      invincible, level select, smooth x checked; parity Japan equal, Probotector RNG only.
- [x] Doc, probes (`supercwide/probes`, `tools/zaxnes-probe-accessors.patch`), pack in `packs/`.

## Judge round 1 (fixed)

- [x] Margin enemies decided from SCREEN_SCROLL_TYPE (level 5's top scrolls across); level 5 top
      reached by probes/zz_climb.rs; REVIEW 2, edge spawns, shots, smooth x/y checked there.
- [x] Shots off 4:3: out shots parked for the enemy loop, moved test only for awake margin
      enemies with a live shot near; lag measured per configuration.
- [x] Parity: widescreen = reset vector only, everything else in component margin_enemies; RAM
      equal over 6000 frames (judge's two-core probe) at margin 0 and 128 options off, ports too.
      200 lines with the component on.
- [x] Generator's left high byte from the borrow; slot-search victims limited (FLAGS).
- [x] Decoder: empty margins out of play, tile + palette match.
- [x] D22 aim: an awake margin enemy's frame runs with it and the players moved by S (wide_shift_on/off);
      bullets checked toward the player from both margins (aim.ps1).
- [x] REVIEW 2 level 8 34/2F: made by the original too when play goes further right (lv8path0.txt).
- [x] Lines per configuration: 120 none in the margins, 205 enemies, 230 shots off 4:3.

## Judge round 2 (fixed)

- [x] Second sprite page hidden at table set-up and shown only on frames that build sprites.
- [x] Background-drawn enemies: supertile writes only for a true x on the screen ($F0A9, bank 3 $BC08).
- [x] Projectiles (bullets, grenade, mortar, blobs...) no longer make their maker a part; blobs home from
      their true place; FL_PART (no victim) and FL_TRACK/FL_PARTS (not moved) split.
- [x] Code page 1 ($500B = $C1) for the once-a-level routines; lines 120 / 205 / 250.

## Judge round 3 (fixed)

- [x] Probotector II black screen: its IRQ's clear_pattern_tbls ($FFA0) left $8000 on a CHR register,
      an IRQ inside the NMI's bank switch then switched the wrong register; the component (Europe
      build only) restores $25 into $8000 at $FFCA. Levels 1, 3, 4, 8 at 7F3 / 7F7 / 763 3000 frames
      without a stall; parity still exact.
- [x] Lines: 130 none in the margins (USA level 8 margin 0 lagged 8 at 120), 230 margins' enemies for
      Probotector II (its 50 Hz frames do more).

## Choices made

- Enemies in the margins only in the horizontal levels (1, 3, 4, 8): the vertical and overhead
  levels (2, 5, 6, 7) are one screen across (the layout's other column is the empty screen 0).
- A margin's enemy gives its slot to the game's own when none is free (one past the left edge
  first), never to the hack's read ahead: the game's spawns are never refused for the margins.
- Records keep a picture and the list entry; the enemy is made again by the game's own spawn
  (a full copy of the slot broke links between slots: a CPU jam on level 3).
