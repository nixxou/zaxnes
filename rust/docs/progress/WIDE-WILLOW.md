# WIDE: Willow (USA)

Night lot of 2026-12-27, game 22 of the list (`widescreen-nuit/PROMPT.md`), done by a widescreen
agent in its own worktrees (`feat/wag-willow`, packs `wag-willow`).

## State: done for every build here (USA, Europe, Japan); not yet judged

The game is played screen by screen (a grid of 32 x 32 screens, the next one scrolled to at an
edge), as Zelda's overworld: the margins show the neighbouring screens from the map, the objects
belong to the screen in play.

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/willow.rs` from the map (bank 3 `$B800` screens, bank 2/3 descriptors, bank 3 blocks), matched on the centre (24 of 32 columns, the status box covering 8); a neighbour only past an open edge (collision type 0 on both sides, `$C439`/`$832D`) and in the same CHR bank and palette (`$9DC9`'s tables) |
| A2 enemies in the margins | not here: every object belongs to the screen in play (`$DCF1` clears the 24 slots, `$C394`; `$DD31` makes the next screen's; positions are bytes of the screen, `$0480`/`$04B0`; pieces past the edge not made, bank 5 `$A9BC`) |
| A3 asleep, tint | not here: nothing is made ahead, the neighbours hold nobody (as A2) |
| A4 attacks 4:3 | not here: the sword and magic hit the screen's objects only (`$D4D7`, `$D8C4`, 8-bit positions); past the edge is another screen with nothing to hit |
| A5 edge spawns | not here: the spawners at the screen's border (`$AF12`, `$B028`) are the screen's own list, making its enemies at their places in it (`$880F`) |
| A6 reserve, slotless | not here: no margin object ever needs a slot (as A2) |
| A7 invincible | done: the five additions to the damage `$79` (`$D465`, `$D470`, bank 5 `$ACBA`, bank 6 `$84B6`, `$8592`) made nothing; no instant death in the game. Checked: life 24 kept over 2400 frames among enemies (off: 24 to 12; Japan 24 to 18) |
| A8 no slowdown | done (`$C0EB`, 255); the core writes the overclock every frame (0 off: the frame counter `$23` equal to the original's over 6000 frames at margin 0 and 128) |
| A9 smooth scrolling | done (`$DF45`, `$DCE6`; Japan `$E04E`, `$DDEF`): x and y of the scrolls between screens; 64 of 64 moving frames offset 0 (USA, Europe, Japan) |
| A10 level select | done: a warp (Left/Right held + Select, bank 6 `$801C`) to the game's 8 restart places (`$B90C`) through the continue's tail (`$DE44`); no debug menu in the title's code (`$DD9A`-`$DE77`: Start and Password only) |
| A11 parity | done: margin 0 or 128, options off, 6000 frames changing screens: RAM, PRG-RAM, nametables equal but for up to 5 dead stack bytes below the stack pointer; smooth_scroll: 2 more dead stack bytes; level_select unpressed: as options off |
| A12 builds | done: Europe `D9323EE6` (same places, PAL pack), Japan `752743EC` (fixed bank shifted, own places), both run into the village with every part found, warp and smooth checked, Japan invincible checked |
| A13 | done: disassembly (`willowwide/disasm/lb-local`, `SOURCE.txt`), doc, probes and the accessors patch |

Not checked in play: the poison and hurting places with invincible (same byte patch as the touch,
not met in the runs), the text boxes and the map screen with margins (the centre match leaves
rows it does not find empty), Europe's invincible.

Choices made without asking: the margins leave a neighbour empty when the game would draw it in
another CHR bank or palette (the decoder hands back tiles of the frame's pattern table), and when
its edge with the screen in play is closed (the grid holds caves and houses beside unrelated
screens: the cave `$02`/`$18` showed a forest screen in its right margin before the rule).
