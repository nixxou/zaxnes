# WIDE: Dragon Warrior III (USA)

Agent lot of 2026-12-27 (worktree `wt-ag-dragonwarrior3`, branch `feat/wag-dragonwarrior3`; packs
`zxpk-ag-dragonwarrior3`, branch `wag-dragonwarrior3`, folder `dragonwarrior3wide`).

## State: in progress

| Point | State |
|---|---|
| A1 margins | done: `wide_decode/dragonwarrior3.rs`, the overworlds' run-length rows (bank 5), towns from PRG-RAM `$7400`, metatiles from `$7200`/`$7300`; checked 960/960 tiles on a town and the overworld, at rest and mid-step |
| A2 people | in progress |
| A7 invincible | done: bank 0 `$9302` takes nothing (checked in a fight: 17 kept, 17 to 14 without) |
| A8 no slowdown | done: overclock 255 at `$C981` |
| A9 smooth scrolling | done: x and y at `$C341`; camera - playfield constant (+48) on 48 moving frames |
| A10 level select | done: Select in the field, the Return spell's 20 places (bank 6 `$B59D`) then `$D18B` (checked: Reeve, Romaly) |

## Notes

- The map format (not in the disassembly's notes): see the decoder's head comment.
- To reach the overworld from a new game without the story: from the town state, the player's
  cell poked next to the town's left edge (`$30`=1, `$31`=$1D) and Left (the mother blocks the
  bridge until the king is met).
