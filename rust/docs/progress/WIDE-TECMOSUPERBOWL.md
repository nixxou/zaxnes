# Tecmo Super Bowl widescreen (night lot, 2026-12-27)

Branch `feat/wag-tsb` (worktree `wt-ag-tsb`, from `feat/wide-new`); sources in
`zaxnes_zxpksources/tecmosuperbowlwide` (branch `wag-tsb`, worktree `zxpk-ag-tsb`).

## State

| # | Requirement | State |
|---|---|---|
| A1 | margins from the game's data | done: decoder `wide_decode/tecmosuperbowl.rs` from the field tables of bank 23 |
| A2 | objects in the margins | done: the 22 players, their jump sprites, the P1/P2 and pass target markers (arrows at the wide edge), the ball |
| A3 | asleep, grey | waived: nothing is made ahead; the players' task (`$DA7D`) runs over the same 22 records (`LDA #$16` `$DA8A`) the formation code fills at the snap, none made or freed by a position |
| A4 | attacks 4:3 | waived: the original removes nothing at the 4:3 edge; passes go to any receiver whatever its screen position (an off-screen target gets the original's edge arrow, bank 20 `$A29C`/`$A2A9`), tackles and catches compare world positions |
| A5 | generators | waived: none, the 22 players are there from the snap |
| A6 | reserve, slotless | waived: 22 records for the 22 players, a fixed number; the margins take no record |
| A7 | invincible | done: no injury to the players of a side a person plays (bank 19 `$9E6A`/`$9E82`); tackles kept (the rules, not damage: an untackleable carrier would be a cheat, as Final Fantasy's battle engine); checked with a test build that injures at every check |
| A8 | no slowdown | done (overclock 255, default on; off: 48 lines with the players, 12 without, measured against the original's frame counter: never behind) |
| A9 | smooth scrolling | done (`$DCE5`, bank 20 `$A2FE`), constant +16 offset on 408 moving frames at M 128 and M 0 |
| A10 | level select | done: Select in a game sets the clock to 0:01 (the clock task's waits, bank 18 `$A269`-`$A2C7`), the quarter ends the game's way; toggle-safe (the task waits with the game's return address) |
| A11 | parity | done: margin 0 and options off, RAM equal at frame 1000 with the randoms pinned (stack and NMI/IRQ saved registers apart); later one or two frames ahead (fewer lag frames) |
| A12 | other builds | Japan done (same places, its pack rebuilt; level select checked in play); USA beta (prototype) not done: code moved, needs a port |
| A13 | disasm, doc, probes | done |

Extra option: `no_flicker` (bit 11, off): the game's own sprite limiter off.

## Notes

- The disassembly (bruddog, asm6) was not rebuilt to check its SHA-1: getting an asm6 was not
  allowed in this session; the builder checks the bytes of every hook and check instead.
- States made without the pack load with the extension locked (no sprite high bytes): make the
  probe's states with the pack.
- No idle loop: the overclock is always spent.
- The probe's `WTRACE` frames run the CPU by hand and skip the margin decoder: their pictures show
  the nametables in the margins. Not a defect of the pack.
- The first overclock values (24 / 6 lines) made the pack fall up to 8 frames behind the original
  in a play: measured again, now 48 / 12.
- The level select's first hook waited inside the hack's routine: turning the option off while the
  clock task waited there resumed it in the middle of the game's restored bytes (garbage on the
  screen). The wait is now the game's own, entered by a `JMP`.
- Not checked: invincible in the Japanese build (its menus not played into a season game; the
  same bytes and places as the USA's); invincible on the P2 side with two persons playing.
