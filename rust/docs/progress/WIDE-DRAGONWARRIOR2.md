# WIDE: Dragon Warrior II (USA), Dragon Quest II (Japan)

Night lot of 2026-12-27, game 35 of the list (`widescreen-nuit/PROMPT.md`), worked in its own
worktrees (`wt-ag-dragonwarrior2`, branch `feat/wag-dragonwarrior2`, `feat/wide-new` merged in;
packs `zxpk-ag-dragonwarrior2`, branch `wag-dragonwarrior2`). Disassembly: Nathan-R-Og's `dq2`
(commit `0fb64a4`), copied into `dragonwarrior2wide/disasm/` with `SOURCE.txt`.

## State: both builds done, every option or a waiver from the code

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/dragonwarrior2.rs`: the overworld's runs (bank 3, shores, special places), towns, caves and towers (USA from PRG-RAM `$7800`, Japan from bank 2 with its roof runs) with roofs, chests and doors; self-check on the centre (tile and palette, 6 of 32) |
| A2 people in the margins | done: the people loop's x test widened, the people past the band and the halves past the screen drawn on the second sprite page, page cleared with the game's, rotation past 64 sprites |
| A3 asleep, tint | done: `margin_freeze` (off: the game moves everyone everywhere) keeps a person past the game's band still until it comes into it (`$D924`, Japan `$D724`); `margin_freeze_tint` draws it grey |
| A4 attacks 4:3 | waived: no attacks on the map, the fights on their own screen |
| A5 edge spawns | waived: no generators |
| A6 reserve, slotless | waived: every person has its record from the start; the margins' people take none of the game's 13 sprite groups |
| A7 invincible | done: battle damage, Defeat and Sacrifice, own Sacrifice, the field's loss; each path tested by forcing it |
| A8 no slowdown | done; off: 128 lines after a frame the people were drawn (the original's place and random numbers at margins 128 and 248, both builds) |
| A9 smooth scrolling | done: x and y, field only |
| A10 level select | done: Select in the field, the next of 7 save points through the game's Return |
| A11 parity | every option off: the original byte for byte (RAM and PRG-RAM, 20000 frames from power-on, margins 0 and 128), both builds |
| A12 | Dragon Quest II (Japan) `48349B0B`: own pack, catalogue entry and decoder layout, places found by masked instruction runs; the GoodSet USA dump is the USA build plus 128 bytes |
| A13 | done: disassembly, hack doc, probes, accessors patch |

## The joypad in the overclock

The first build guarded the joypad read against the overclock's all-1s read (`$C48E`, `$C493`);
the core fix of `feat/wide-new` ("Let the controller ports see time pass during the widescreen
overclock") makes the guard useless: it is gone, and the command menu no longer opens by itself
at margin 248 (Tantegel, 1200 frames, people on, with and without `no_slowdown`; the Japanese
build's Cannock too).

## Checks

See the hack doc, sections 5 and 6 (`docs/hacks/dragonwarrior2/WIDESCREEN-HACK.md`); probes and
scripts in `dragonwarrior2wide/probes/`.
