# WIDE: Teenage Mutant Ninja Turtles III: The Manhattan Project (USA)

Night lot of 2026-12-27, game 30 of the list (`widescreen-nuit/PROMPT.md`); finished by the
widescreen agent of the same day (branches `feat/wag-tmnt3`, packs `wag-tmnt3`).

## State: USA build done (judge not run yet); Japan build not done yet

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/tmnt3.rs` from the stage's screen table, blocks and attributes (pointers `$86`/`$88`/`$8A`, bank `$59`), self-check on the centre |
| A2 enemies in the margins | done (`margin_enemies`, bit 0, on): the enemies live off the screen already (16-bit place relative to the screen, moved by the scroll, acting); the hack draws them (the list of the objects to draw `$973A`, the place `$9369`/`$93CF`, the sprites `$96A7`/`$970B`, high bytes per sprite page) and keeps the stage's objects from kind `$C0` within the wide view when the scroll leaves them (bank 11 `$CF15`) |
| A3 asleep, tint | waived: nothing is made ahead (every enemy appears at or just past the screen's edge and walks in; the list is camera events, not a read-ahead) |
| A4 attacks | done (`turtle_attacks_4_3`, bit 7, on): a knocked or thrown enemy, the turtles' only thing that flies, keeps its missile bit in a margin and hits enemies of the same margin when off (bank 1 `$DAAD`, bank 14 `$A8C7`) |
| A5 edge spawns | done (`margin_edge_spawns`, bit 8, on): the waves' places at x -1/257 (bank 1 `$DC2E`) and on the side pages (`$DBB9`) pushed out by OM |
| A6 reserve, slotless | waived: the hack makes no enemy and takes no slot (the waves keep their cap `$076F`, the list its moment) |
| A7 invincible | done: the four stores of a player's health after a hit and the two drains while held (bank 6 `$AD0C`, `$B22E`); falls still kill (bank 7 `$D826`) |
| A8 no slowdown | done (`$F822`); without it, 8 lines without an objects' margin, 24 with one (frame counter measured) |
| A9 smooth scrolling | done (`$F856`): x and y, in play only (128 moving frames, offset 0; 1427 frames of menus with nothing) |
| A10 level select | done: pause, then Select ends the stage the way a boss's defeat does (`$40 = $0F`); the game's own OPTION menu (code on the title's menu) kept as is |
| A11 parity | timing only: options off, margin 0, the frame counter equal at 2400 frames; the random number `$43/$44` differs (the hooks take NMI cycles from the main loop that stirs it, D11) |
| A12 | Japan (*TMNT 2*, CRC `490E8A4C`): looked at, fixed banks moved (bank 30 -115 bytes, bank 31 +227..+255, `$9300`/NMI calls not found as such): needs a port of its own, not done yet |
| A13 | done: disassembly, doc `docs/hacks/tmnt3`, probes `tmnt3wide/probes` |

## Choices made without asking

- The objects' margin is capped at 224: an enemy's x is never below -256 (bank 1 `$DB1A`).
- The per-frame code runs in the NMI (it cannot run at the reset only, as the night's version
  did): the random number's timing changes, as in Castlevania III and Contra (D11). The frame
  counter is kept equal to the original's without `no_slowdown` by the overclock lines chosen.
- The level select uses the pause (Select is free there); the game's own OPTION menu is left as
  the game has it (reachable by its code), documented.
- The invincible label says that falls still kill.

## What was learned

- `ram.inc`/`HANDOFF.md` mislabel the objects: `$047A,e`/`$0539,e` are the enemies' x on the
  screen (slots 2-9 of the 30-slot tables), not a world x; `$04B4` is the height, not a sub-pixel;
  bit 5 of `$0400` is the blink (hidden when set), not "shown".
- The disassembly shows every bank at `$8000`; at run time the pairs of banks go at
  `$A000`/`$C000` and bank 30 is at `$8000` (`bank_fixed.asm` shows it at `$C000`).

## Commits

- zaxnes_zxpksources `wag-tmnt3`: see `git log` (tmnt3wide: enemies in the margins, edge spawns,
  attacks, level select, invincible drains, doc).
- Zaxnes `feat/wag-tmnt3`: `builtin_patches` TMNT III entries, pack, doc copy, this note.
