# WIDE: Dragon Warrior II (USA)

Night lot of 2026-12-27, game 35 of the list (`widescreen-nuit/PROMPT.md`), worked in its own
worktrees (`wt-ag-dragonwarrior2`, branch `feat/wag-dragonwarrior2`; packs `zxpk-ag-dragonwarrior2`,
branch `wag-dragonwarrior2`). Disassembly: Nathan-R-Og's `dq2` (commit `0fb64a4`), copied into
`dragonwarrior2wide/disasm/` with `SOURCE.txt`.

## State: USA build done (every option or a waiver from the code); A12 Japan not done yet

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/dragonwarrior2.rs`: the overworld's runs (bank 3, shores, special places), towns, caves and towers from PRG-RAM `$7800` with roofs, chests and doors; self-check on the centre (tile and palette, 6 of 32) |
| A2 people in the margins | done: the people loop's x test widened (`$DB41`), the people past the band and the halves past the screen drawn on the second sprite page (`$DB91`), page cleared with the game's (`$C468`), rotation past 64 sprites |
| A3 asleep, tint | waived: nothing made ahead, all people made at the map's entry and moved wherever they are (`$D91A`) |
| A4 attacks 4:3 | waived: no attacks on the map, the fights on their own screen |
| A5 edge spawns | waived: no generators |
| A6 reserve, slotless | waived: every person has its record from the start; the margins' people take none of the game's 13 sprite groups |
| A7 invincible | done: bank 4 `$AF31` (battle damage), `$AD63` (Defeat, Sacrifice), `$A394` (own Sacrifice), bank 6 `$A1C7` (poison, swamps, floors) |
| A8 no slowdown | done (`$C0C6`); off: 64 lines while the people are drawn (measured: 32 and 64 give the original's place and random numbers over 2400 frames in Tantegel, 0 does not) |
| A9 smooth scrolling | done (`$C1DC`): x and y, field only; 16 of 16 moving frames at a constant offset |
| A10 level select | done: Select in the field, the next of 7 save points through the game's Return (`$C707`) |
| A11 parity | every option off: the original byte for byte (RAM and PRG-RAM, 20000 frames from power-on, margins 0 and 128) |
| A12 | Dragon Quest II (Japan), `48349B0B`: mapper 2, 128 KiB, code moved and rewritten: a port of its own, not done yet |
| A13 | done: disassembly, hack doc, probes, accessors patch |

## Core bug found (not fixed here: core file)

`nes_bus.rs` `tick_as`: during the overclock's stall the bus returns before `self.cycles += 1`,
so the `$4016` strobe's reload (`input/mod.rs`: `reload_at = (cycle + 1) | 1`, settled against
`self.cycles`) never happens inside a stall: a joypad read there gives eight 1s (every button).
Seen in DW2 at margin 248 with the people on (Tantegel, frame 219 of `probes/press_walk2.txt` from
a town state): the command menu opened by itself. The pack guards the game's only joypad read
(a read of `$FF` keeps the last buttons) in both components that ask for CPU time; every other
game polling the joypad in the overclock (with `no_slowdown`, the default) is exposed until the
core counts the stall's cycles for the input ports (or settles a strobe made in a stall at once).

## Checks

See the hack doc, section 5 (`docs/hacks/dragonwarrior2/WIDESCREEN-HACK.md`); probes and scripts in
`dragonwarrior2wide/probes/`.
