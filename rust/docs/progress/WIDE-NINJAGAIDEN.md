# Ninja Gaiden widescreen (2026-12-27)

Branch `feat/wag-ninjagaiden` (worktree `wt-ag-ninjagaiden`); sources in the packs worktree
`zxpk-ag-ninjagaiden` (branch `wag-ninjagaiden`), folder `ninjagaidenwide`. The hack doc:
`docs/hacks/ninjagaiden/WIDESCREEN-HACK.md` (from `tools/doc_body.md`).

| # | Requirement | State |
|---|---|---|
| A1 | margins from the game's data | done (night): decoder `wide_decode/ninjagaiden.rs` from the rooms' layouts |
| A2 | enemies in the margins | done: 16-bit x per slot, list read ahead by M / 16 columns, translated turns outside the screen (and near its edges), ground past the screen read from the room's layout, sprites with high bytes; the lanterns too |
| A3 | asleep enemies + tint | done: the list's entries made ahead sleep (first turn run) until on the screen; tint on their pieces |
| A4 | `ryu_attacks_4_3` | done: on, nothing outside the screen hit, weapons lost at the edge; off, weapons fly on, sword/spin/weapons hit there (translated) |
| A5 | `margin_edge_spawns` | done: the list's entries made at the edge behind the camera (n = 1 going right) made at the wide edge, MO further, keeping the game's 8 pixels of slack |
| A6 | `margin_reserve`, `margin_freeze_slotless` | done: spawns ahead leave two slots free (fallback of C7; reason: 19 tables per slot, slots reached by index); sleepers as pictures in the extension's RAM (8), the game making them again at their column |
| A7 | invincible | done (`$E1AC`), knockback, pits and timer kept; 16 health kept over 3000 frames (5 without) |
| A8 | no slowdown | done; without it 0 lines at margin 0, 128 with the margins, 192 awake (measured, doc section 3) |
| A9 | smooth scrolling | done (`$C085`), offset 0 on 745 moving frames at M = 128 with the enemies |
| A10 | level select | done: pause + Select, next area through the exit tiles' path (`$E8A0`); 18 areas walked |
| A11 | parity | done: RAM equal at margin 0 (no_slowdown off) and at 128 with every option off, but the sprite page's rotation on frames where the sprite build was still running |
| A12 | other builds | done: beta, Europe VC (USA code), Japan + Wii + Wii U VC, Europe PAL (moved code, places found by the bytes): every pack with the enemies, played into 1-1 |
| A13 | disasm, doc, probes | done (rebuild SHA-1 verified); probes and the accessors patch in `ninjagaidenwide/probes`, `tools/` |

Checks: see the hack doc, section 5. Test builds of `wide.s`: `FORCE_TRANSLATE`,
`FORCE_LAYOUT`, `LAYOUT_CHECK`, `ALL_WAIT` (set `WIDE_TEST` for `build.py`).

Not checked in play: rooms starting at their right end beyond their first entry (stage 2-2: one
entry made ahead in the left margin, x -49), boss rooms with the margins, asleep enemies hit with
the attacks into the margins.
