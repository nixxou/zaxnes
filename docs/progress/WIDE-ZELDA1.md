# WIDE-ZELDA1: The Legend of Zelda (USA) widescreen

Branch `feat/wide-new`, worktree `wt-widenew`. Pack sources: `zaxnes_zxpksources/zelda1wide`
(aldonunez's disassembly in `disasm/`, `SOURCE.txt`). Not merged, not pushed.

## Done

- Margin decoder `wide_decode/zelda1.rs` (002cac67): the overworld's neighbour screens built from
  the game's room data (layout = attribute D & `$7F`, column tables, squares, secrets, palettes);
  the row's place found by matching the centre against the room and its neighbours, so the
  margins follow the scrolling across and down. The 112 overworld screens checked against the
  game's tile map.
- Margins empty (decoder returns true without tiles) in the status bar, the dungeons, the caves,
  the menus and past the grid: with the pack the extents are open, the nametable ring showed a
  copy of the status bar.
- Pack `zelda1-widescreen.zxpk` (b7dbf25f, packs dfbf312): `wide_nmi` at `$E561` (`JSR
  DriveAudio`): margin + overclock. Aids: `invincible` (bit 0), `no_slowdown` (bit 1, on).
- Invincible: Link_BeHarmed runs from the PRG-RAM copy of bank 1 (`$A500` -> `$6C90`), so a ROM
  hook is never executed. `wide_update` wraps `JSR UpdateMode` (`$E570`): the copy's `LDY InvRing`
  (`$7B5B`) becomes `JSR wide_harm` (damage 0) for the update only, the game's bytes back before
  the NMI ends (savestates made at the wait and the battery file never hold them).
- `for_game_name` now also finds No-Intro titles with the article after them ("Legend of
  Zelda, The (USA)" -> "The Legend of Zelda").

## Checks

- Invincible: 2400 frames into the octoroks above the start: off, Link dies; on, hearts full,
  `$7B5B` = `AC 62 06` at every frame's end.
- Off parity: RAM and PRG-RAM equal to the game without the pack at f800/f1600, M = 0 and 128.
- tests8 (builtin 10, hack 8, wide 69, pack 13), zax-app packs_follow 1: ok. Clippy: nothing new.

## Open

- During a scroll up or down a row being drawn may show empty margins for a frame.
- Dungeons have no margins (each room is one screen; nothing to show beside it but walls).

## Other builds (2026-12-26, 67421806 / packs 67af366)

- USA Rev 1, Collector's Edition, GameCube Edition: the USA pack (same code at the hooks/checks).
- Europe and Europe Rev 1: zelda1-europe-widescreen.zxpk (PAL, DriveAudio at $9810).
- Japan (Zelda no Densetsu 1, 1994 cartridge): zelda1-japan-widescreen.zxpk; its frame runs in the
  main loop after the NMI's signal ($F0, wait $E463): sound call $E473, update call $E4BF.
- Decoder registered for every CRC; margins now empty outside GameMode 3-7 (a cleared screen
  could match a room).
- Checked from power-on (new game, name registered) on Rev 1, Europe, Japan: margins, invincible
  (Japan off: Link dies), off parity Europe exact, Japan exact but 4 stack bytes below SP.
