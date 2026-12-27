# Tecmo Super Bowl widescreen (night lot, 2026-12-27)

Branch `feat/wide-new` (worktree `wt-widenew`); sources in `zaxnes_zxpksources/tecmosuperbowlwide`.

## State

| # | Requirement | State |
|---|---|---|
| A1 | margins from the game's data | done: decoder `wide_decode/tecmosuperbowl.rs` from the field tables of bank 23 |
| A2 | objects in the margins | done: the 22 players, their jump sprites, the P1/P2 and pass target markers (arrows at the wide edge) |
| A3 | asleep enemies | waived: nothing is made ahead, the 22 players exist from the snap |
| A4 | attacks 4:3 | waived: no attacks; tackles and catches are between world positions |
| A5 | generators | waived: none |
| A6 | reserve | waived: 22 players, a fixed number |
| A7 | invincible | waived: no life; injuries are the season's simulation |
| A8 | no slowdown | done (overclock 255, default on; off: 24 lines with the players' code, 4 without) |
| A9 | smooth scrolling | done (`$DCE5`, bank 20 `$A2FE`), constant +16 offset on 79 moving frames |
| A10 | level select | waived: the game's own menus pick mode, teams, quarter length; no stages |
| A11 | parity | done: the game's own code at margin 0; logic equal, timing (lag frames, NMI randoms) differs, no more lag than the original |
| A12 | other builds | Japan done (same places); USA beta (prototype) not done: code moved, needs a port |
| A13 | disasm, doc, probes | done |

Extra option: `no_flicker` (bit 11, off): the game's own sprite limiter off.

## Notes

- The disassembly (bruddog, asm6) was not rebuilt to check its SHA-1: getting an asm6 was not
  allowed in this session; the builder checks the bytes of every hook and check instead.
- States made without the pack load with the extension locked (no sprite high bytes): make the
  probe's states with the pack.
- No idle loop: the overclock is always spent.
