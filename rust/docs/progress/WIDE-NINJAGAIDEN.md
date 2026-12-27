# Ninja Gaiden widescreen (2026-12-27)

Branch `feat/wag-ninjagaiden` (worktree `wt-ag-ninjagaiden`); sources in the packs worktree
`zxpk-ag-ninjagaiden` (branch `wag-ninjagaiden`), folder `ninjagaidenwide`. The hack doc:
`docs/hacks/ninjagaiden/WIDESCREEN-HACK.md` (from `tools/doc_body.md`).

| # | Requirement | State |
|---|---|---|
| A1 | margins from the game's data | done: decoder `wide_decode/ninjagaiden.rs` from the rooms' layouts; rooms that start at their right end shifted by 32 x `scroll_pages` (checked 2-2, 5-2, 5-3, 6-1, 6-2) |
| A2 | enemies in the margins | done: 16-bit x per slot, list read ahead by M / 16 columns, translated turns for every x outside `[8, 248)` (D22), ground past the screen read from the room's layout, sprites with high bytes; the lanterns too; the entries behind the camera made at the wide edge (no generators: part of this option, `margin_edge_spawns` removed); turned off in play, enemies, lanterns and weapons in a margin dropped the game's way; a made-ahead entry killed before its column not made again there |
| A3 | asleep enemies + tint | done: the list's entries made ahead sleep (first turn run) until on the screen; tint on their pieces |
| A4 | `ryu_attacks_4_3` | done: on, nothing outside the screen hit, weapons lost at the edge; off, weapons fly on, sword/spin/weapons hit there (translated), pictures made again in a slot when an attack nears them |
| A5 | edge spawns | waived as an option (no generators): folded into `margin_enemies` |
| A6 | `margin_reserve`, `margin_freeze_slotless` | done: spawns ahead leave two slots free (fallback of C7; reason: 19 tables per slot, slots reached by index); sleepers as pictures in the extension's RAM (8), the game making them again at their column |
| A7 | invincible | done (`$E1AC`), knockback, pits and timer kept |
| A8 | no slowdown | done; without it 0 lines at margin 0, 128 with the margins, 192 awake: no lag frame in 1-1 (2500 frames, slashing and throwing) nor in the whole game walk (32 900 frames); 32 lines lag |
| A9 | smooth scrolling | done (`$C085`), offset 0 at M = 128; no report on a room's load and the next frame |
| A10 | level select | done: pause + Select, next area through the exit tiles' path (`$E8A0`) |
| A11 | parity | margin 0, every option off: camera equal every frame of 2500 (NMI hook moved after the pad reads); 3 presses read a frame apart through the DPCM DMA (cycle phase of the wait loop), doc section 5 |
| A12 | other builds | done: beta, Europe VC (USA code), Japan + Wii + Wii U VC, Europe PAL (moved code, places found by the bytes): every pack rebuilt, Japan, Europe and the beta played into 1-1 |
| A13 | disasm, doc, probes | done; probes (with `kills.py`, `made.py`, `lagcount.py`, the walk's inputs) in `ninjagaidenwide/probes` |

Checks: see the hack doc, section 5. Test builds of `wide.s`: `FORCE_TRANSLATE`,
`FORCE_LAYOUT`, `LAYOUT_CHECK`, `ALL_WAIT`, `HACK_LINES=n` (set `WIDE_TEST` for `build.py`).

Not checked in play: the lanterns' left edge, the stone man in a margin, the smooth scrolling's
missing report on a room's load during play.
