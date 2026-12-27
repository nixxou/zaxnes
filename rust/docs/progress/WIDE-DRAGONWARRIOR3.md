# WIDE: Dragon Warrior III (USA)

Agent lot of 2026-12-27 (worktree `wt-ag-dragonwarrior3`, branch `feat/wag-dragonwarrior3`; packs
`zxpk-ag-dragonwarrior3`, branch `wag-dragonwarrior3`, folder `dragonwarrior3wide`). The hack's
document: `docs/hacks/dragonwarrior3/WIDESCREEN-HACK.md`.

## State: done for the USA build and the two Japanese, not merged

| Point | State |
|---|---|
| A1 margins | done: `wide_decode/dragonwarrior3.rs`, the overworlds' run-length rows (bank 5), towns from PRG-RAM `$7400`, metatiles from `$7200`/`$7300`; checked 960/960 tiles on a town and mid-step, 896/960 on the overworld (the status window) |
| A2 people | done: the towns' people drawn in the margins from their records on the second sprite page, in the NMI after the DMA (`$C999`); still (the game's own rule, default) and grey, or awake (the two screen tests of the steps widened) |
| A3 margin enemies off | done: `margin_enemies` off gives the original game to the cycle |
| A4 attacks in 4:3 | not listed: no attacks in the field (fights on their own screen) |
| A5 edge spawns | not listed: no generator nor spawn band (every record made with the map) |
| A6 reserve / slotless | not listed: no person left out for a slot; the margins take no OAM group |
| A7 invincible | done: bank 0 `$9302`, the one routine that takes hit points (fights, instant deaths, poison, damage floors; every store to `$071C` read), takes nothing; checked in a fight, by poison and a damage floor (pokes), in the three builds |
| A8 no slowdown | done: overclock 255 at `$C981` |
| A9 smooth scrolling | done: x and y at `$C341`; camera - playfield constant on the moving frames |
| A10 level select | done: Select in the field, the Return spell's 20 places (bank 6 `$B59D`, then its `$B561`); checked Reeve, Romaly, Reeve entered |
| A11 parity | done: from power-on, 6000 frames, PATCH=0 OPTS=0 against every bit off at margin 0, RAM every 500 frames, USA, Japan, Rev 1: equal but a dead return-address byte under the stack pointer (trace: never read); also margin 0 or options off, idle and played 1200 frames in Reeve and on the overworld: RAM, PRG-RAM, nametables the same but the hook's return address under the stack pointer (`$01CC`) |
| A12 builds | done: *Dragon Quest III* (Japan) `A49B48B8` and its Rev 1 `869501CA`, ported by role (doc 3.9): their own packs, catalogue entries, decoder CRCs (row tables 4 bytes on), NMI hooks cycle-exact from the NMI's bank-write calls; each played from power-on into Aliahan and Reeve at M128, every option checked, parity exact |
| A13 | disassembly in `disasm/zaxnes-local`, the doc, the probes (`probes/`, `tools/zaxnes-probe-accessors.patch`) |

## Notes

- The map format (not in the disassembly's notes): the decoder's head comment and the doc 2.2.
- The NMI hook replaces the second, redundant bank restore (`$C999`) and takes its 120 cycles
  exactly when nothing is drawn: a lag frame ends as late as in the original (an earlier hook at
  `$C99F`, `INC $06D2`, shifted the steps by a frame in played runs).
- The people are drawn in the NMI, not in the main loop: the game's NMI reads the byte at the
  interrupted PC (`$C9D0`), which a zone-fantome PC would make a PPU read.
- To reach the overworld from a new game without the story: from the town state, the player's
  cell poked next to the town's left edge (`$30`=1, `$31`=$1D) and Left (the mother blocks the
  bridge until the king is met).
- Probe `OPTS` is hexadecimal; `POKE` is `frame:addr:val`; `ROM` selects the build.
