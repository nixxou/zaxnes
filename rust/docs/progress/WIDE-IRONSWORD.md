# WIDE-IRONSWORD: IronSword: Wizards & Warriors II widescreen

Branch `feat/wag-ironsword` (Zaxnes, worktree `G:/3DSen/wt-ag-ironsword`), packs branch
`wag-ironsword` (`G:/3DSen/zxpk-ag-ironsword`, folder `ironswordwide/`). Not merged, not pushed.

## State (2026-12-27)

USA (2328046E) and Europe (694C801F, PAL) done: every option of the Options window, no waiver.

| | Requirement | State |
|---|---|---|
| A1 | margins from the room's map (`wide_decode/ironsword.rs`) | done |
| A2 | `margin_enemies`: the list's objects made in the margins (the game's scan going on past a margin's entry as the original's), every object drawn by a second sprite pass after the status bar's split; spawn points stay the game's | done |
| A3 | `margin_freeze` / `margin_freeze_tint`: list objects made in a margin asleep until the game's band; off, awake, their handler and the spells' test on them run held | done |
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
machine cycle on every frame (first room, 1990 of 1990, USA and Europe, after the merge of the
core lot 5cdbdf8d); margin 128 on the same inputs the same lag frames, and with the edge spawns
off `$87EA` on the same cycle on 1987 of 1990 (the other 3 the first frames after the state's
load, 1-2 cycles off).

Judge round 1 (CHANGES), all fixed: margin spawn points removed (they took the spawners' turns
and the enemy slots: room `$1C` 91 of 133 births missing), only a make marks a slot (a kind
change is the game's), the list's scan going on past a margin's entry (it ended the scan, the
original's 4 entries a frame broken), the game's scratch and `$5E` given back after it; the
charges where the original spends them (loop 11/13, tail 4 + debt 8, start `$87B8` debt 3,
next entry, spells' test and next slot, builders' tests); `wide_near` 8-bit at OM 0;
`wide_nmi` keeps the flags, its +7 removed with the core lot; the room's clear at the frame's
start; edge spawns not pushed with `margin_enemies` off; the generators' choice in two-screen
rooms the original's; with `kuros_attacks_4_3` the spells pass the margins' objects; the
decoder leaves the rows straddling the split (176) and the first column to the game. Births
against the original at margin 128 (7E1), 3000 frames: room `$1C` 133/133, `$39` 3/3, `$28`
64/64 with the edge spawns off (the RAM the same frame for frame), none missing or late.

## Choices made without asking

- Objects' margin capped at 160 (the list's band must stay within the builder's `[-256, 512)`).
- The reserve is the "slots kept" form (two of the eight item slots) with the list as the record.
- Slotless pictures are taken from the list itself (8 at most); asleep list objects only.
- The level select uses existing doors into the five domains' main rooms.
- An asleep or held object's slot is given back the time of an empty slot, the original not
  having that object yet; awake margin objects (`margin_freeze` off) run held.
- No spawn point is registered from a margin: the enemies of the levels' spawners are the game's,
  born where the original makes them; the margins show them once they are made.
- A new room removes the margins' objects still marked.

## Not checked in play

The ending; the bosses' fights played through.
