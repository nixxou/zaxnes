# WIDE-IRONSWORD: IronSword: Wizards & Warriors II widescreen

Branch `feat/wag-ironsword` (Zaxnes, worktree `G:/3DSen/wt-ag-ironsword`), packs branch
`wag-ironsword` (`G:/3DSen/zxpk-ag-ironsword`, folder `ironswordwide/`). Not merged, not pushed.

## State (2026-12-27)

USA (2328046E) and Europe (694C801F, PAL) done: every option of the Options window, no waiver.

| | Requirement | State |
|---|---|---|
| A1 | margins from the room's map (`wide_decode/ironsword.rs`) | done |
| A2 | `margin_enemies`: the list's objects made in the margins, spawn points registered there, every object drawn by a second sprite pass after the status bar's split | done |
| A3 | `margin_freeze` / `margin_freeze_tint`: list objects made in a margin and enemies of a margin's spawn point asleep until the game's band (the point on the screen); off, awake and run held | done (room `$1C`: born asleep, woken when the point came on the screen) |
| A4 | `kuros_attacks_4_3`: Kuros' spells (timer, slots 1-2) unseen past the edge as the original, drawn in the margins when off | done |
| A5 | `margin_edge_spawns`: the generators `$F3E1` / bank 4 `$F9DD` pushed out by OM | done |
| A6 | `margin_reserve` (two item slots kept, the entry waits) and `margin_freeze_slotless` (pictures) | done |
| A7 | `invincible`: the eleven hurts of `$6A` made `SBC #$00` | done |
| A8 | `no_slowdown` (overclock 255, the aid's alone); lag: the hack's code timeless (zone hold), each hook giving back the game's cycles it stands in for | done |
| A9 | `smooth_scroll`: camera at the camera's move `$87C8` | done |
| A10 | `level_select`: pause, then Select: the next domain's main room through the doors' way | done |
| A11 | parity: margin 0 and every option off, 6000 frames from power-on, RAM equal byte for byte; margin 128 options off the same; margin 0 options on (7E1) the stack alone | done |
| A12 | Europe (`694C801F`, PAL): the same pack built by `BUILDS`, parity exact, lag frames the original's | done |
| A13 | disassembly (`disasm/zaxnes-local`, copied from the local project), doc, probes | done |

Lag (brief item 23): margin 0 frame for frame the original's lag frames, `$87EA` on the same
machine cycle on 1985 of 1991 frames (first room), 5914 of 5991 (room `$39`, 6000 frames); margin
128 on the same inputs the same lag counts in the first room, rooms `$28`, `$39`, `$04` and `$21`
(bosses), Europe, `margin_freeze` on and off; the split's wait where the original reaches it.

## Choices made without asking

- Objects' margin capped at 160 (the list's band must stay within the builder's `[-256, 512)`).
- The reserve is the "slots kept" form (two of the eight item slots) with the list as the record.
- Slotless pictures are taken from the list itself (8 at most); asleep list objects only.
- The level select uses existing doors into the five domains' main rooms.
- An asleep object's slot is given back the time of an empty slot (42 cycles), the original not
  having that object yet; awake margin objects (`margin_freeze` off) run held.
- A new room removes the margins' objects still marked.

## Not checked in play

The ending; the bosses' fights played through.
