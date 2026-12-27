# River City Ransom widescreen (2026-12-27) - USA, Europe and Japan done

Branches: Zaxnes `feat/wag-rivercityransom` (worktree `wt-ag-rivercityransom`), packs
`wag-rivercityransom` (`zxpk-ag-rivercityransom`, folder `rivercityransomwide`). Hack doc:
`docs/hacks/rivercityransom/WIDESCREEN-HACK.md` (the facts, the addresses, the checks).

The block of the night is lifted: the column drawer is `$C163`-`$C474` (fixed bank). A section's
screens are 7-byte records (`$C599 + 3 x section`), each a table of 24 row pointers (raw tiles,
32 a row), 64 attribute bytes and a bank. The decoder (`wide_decode/rivercityransom.rs`) reads them
as the drawer does; it matched the nametables on every row it draws.

| Point | State |
|---|---|
| A1 margins | done: decoder from the screen records, the section's camera bounds (bank 1 `$B9EC`) |
| A2 objects | done (`margin_enemies`): all 7 slots act off the screen; sprites drawn in the margins (`$EF2B`), the running enemy's removal and the walking enemy's turn back moved past the wide view |
| A3 asleep / tint | margin_freeze done (bit 5); the tint dropped (nothing to grey): the game's off-screen gates (bank 12 `$9BEC` come-in mark, bank 9 `$B4AC` boss wait) kept on the 4:3 view with the held object greyed, or widened by OM with freeze off; boss wait checked in play (Otis, section $1D: fight at camera $1FF with freeze, in the right margin without); the come-in mark (script 23) NOT checked in play |
| A4 attacks | done (`alex_attacks_4_3`, bit 7): the hit loop's box test (bank 8 `$82DC`) kept or widened; not checked in play |
| A5 edge spawns | done (`margin_edge_spawns`): the gang spawner's points off the wide view, the game's test as fallback |
| A6 reserve / slotless | waived: fixed number of enemies (two gang slots, three list slots) |
| A7 invincible | done: bank 8 `$8CF1` (hits) and bank 13 `$A8C6` (grabs) |
| A8 no slowdown | done: `$F16D`; 16 / 48 lines without it, measured |
| A9 smooth | done: `$F2A2`, 218 of 218 moving frames equal to the picture |
| A10 level select | done: Down / Up + Select, the five districts' starts (`$F49A`) through the game's exit |
| A11 parity | margin 0, defaults: RAM equal but the stack's return addresses |
| A12 builds | Street Gangs (Europe) and its VC: PAL pack, run into Cross Town. Downtown Nekketsu Monogatari (Japan) and its VC: own pack (`-D JAPAN`, places moved in the fixed bank, bounds `$B942`), run into the first street, aids checked |
| A13 | disassembly, doc, probes and the accessors patch in `rivercityransomwide` |

Choices made without asking: the level select's warp list is the game's respawn table, not its
dead debug skip (which needs `$F0` bit 7 and goes to `$42 + 1`); the decoder shows nothing past a
section's camera bounds.

Checked: the spawner's second round (all eight points in the wide view at camera `$1A3`-`$1B3`).
Not checked at run time: the come-in mark (script 23) in play; the 2-player game; the Europe and Japan builds past their first street.
