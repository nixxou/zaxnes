# Ninja Gaiden widescreen (night lot, 2026-12-27) - PARTIAL

Branch `feat/wide-new` (worktree `wt-widenew`); sources in `zaxnes_zxpksources/ninjagaidenwide`.

| # | Requirement | State |
|---|---|---|
| A1 | margins from the game's data | done: decoder `wide_decode/ninjagaiden.rs` from the rooms' layouts |
| A2 | enemies in the margins | NOT DONE: 8-bit screen x, made at the right edge, freed past the left; needs NG3-style 9th-bit tracking, moved spawn/removal bands, behaviour and touches kept to 4:3 |
| A3 | asleep enemies | not done (with A2) |
| A4 | attacks 4:3 | not done (with A2) |
| A5 | generators | waived: none (rooms' lists) |
| A6 | reserve | not done (with A2) |
| A7 | invincible | done (`$E1AC`), knockback, pits and timer kept |
| A8 | no slowdown | done |
| A9 | smooth scrolling | done (`$C085`), offset 0 on 976 moving frames |
| A10 | level select | done: pause + Select, next area through the exit tiles' path (`$E8A0`) |
| A11 | parity | done: RAM equal at margin 0 / options off |
| A12 | other builds | done: beta, Europe VC (USA code), Japan + Wii + Wii U VC, Europe PAL (moved code) |
| A13 | disasm, doc, probes | done (rebuild SHA-1 verified) |
