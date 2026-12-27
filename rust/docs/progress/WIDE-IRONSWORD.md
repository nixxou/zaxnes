# WIDE-IRONSWORD: IronSword: Wizards & Warriors II widescreen

Branch `feat/wag-ironsword` (Zaxnes, worktree `G:/3DSen/wt-ag-ironsword`), packs branch
`wag-ironsword` (`G:/3DSen/zxpk-ag-ironsword`, folder `ironswordwide/`). Not merged, not pushed.

## State (2026-12-27)

USA (2328046E) and Europe (694C801F, PAL) done: every option of the Options window, no waiver.

| | Requirement | State |
|---|---|---|
| A1 | margins from the room's map (`wide_decode/ironsword.rs`) | done |
| A2 | `margin_enemies`: the list's objects made in the margins, spawn points registered there, every object drawn by a second sprite pass after the status bar's split | done |
| A3 | `margin_freeze` / `margin_freeze_tint`: list objects made in a margin and enemies of a margin's spawn point asleep until the game's band | done (the spawn-point case read in the code only) |
| A4 | `kuros_attacks_4_3`: Kuros' spells (timer, slots 1-2) unseen past the edge as the original, drawn in the margins when off | done |
| A5 | `margin_edge_spawns`: the generators `$F3E1` / bank 4 `$F9DD` pushed out by OM | done |
| A6 | `margin_reserve` (two item slots kept, the entry waits) and `margin_freeze_slotless` (pictures) | done |
| A7 | `invincible`: the eleven hurts of `$6A` made `SBC #$00` | done |
| A8 | `no_slowdown` (255); without it 40 lines pay for the second pass (0 with no objects' margin) | done |
| A9 | `smooth_scroll`: camera at the camera's move `$87C8` | done |
| A10 | `level_select`: pause, then Select: the next domain's main room through the doors' way | done |
| A11 | parity: margin 0 and every option off, 6000 frames from power-on, RAM equal byte for byte | done |
| A12 | Europe (`694C801F`, PAL): banks 2-6 the same, bank 0's places 11/22/56 bytes on, bank 1's sprite tables 39 back: the same pack built by `BUILDS`, parity exact, margins and level select checked | done |
| A13 | disassembly (`disasm/zaxnes-local`, copied from the local project), doc, probes | done |

Lag (2000 frames, first room): original 10; pack margin 0 options off 10; margin 128 margins'
options on, no_slowdown off, 9 (second pass cut on 1 frame); with no_slowdown 6. Europe: original 10,
margin 128 no_slowdown off 9; the split's wait at line 154 at most (original), 165 (pack), before the
split at 176.

## Choices made without asking

- Objects' margin capped at 160 (the list's band must stay within the builder's `[-256, 512)`).
- The reserve is the "slots kept" form (two of the eight item slots) with the list as the record:
  a refused entry is read again by the game's own scan and made at the latest in its band.
- Slotless pictures are taken from the list itself (8 at most); asleep list objects only.
- The level select uses existing doors into the five domains' main rooms (`$62`, `$2F`, `$20`,
  `$26`, `$47`).

## Not checked in play

Room `$10`'s own builder with margin objects, an enemy born at a margin spawn point, the bosses,
the ending.
