# Audit of the recent widescreen packs against REQUIREMENTS.md (2026-12-26)

Scope: the WIDE-NEW games (11), WIDE-NEW8 (7), CV3, Zelda 1, Dragon Warrior, Crystalis, DD2.
Method:

- the catalogue's options of each USA entry (`builtin_patches.rs`), compared with the common keys
  and bits of REQUIREMENTS part A;
- each hack doc searched for a written reason for each key it lacks;
- the smooth scrolling's timing measured (below).

## Done (owner: "fait tout dans cet ordre")

1. **Written reasons** for every option a game cannot have:
   - Zelda 1 (owner: "Zelda 1 c'est particulier"; its bits made the common ones, 1 and 2);
   - Ghosts 'n Goblins, Journey to Silius, Kung Fu, DuckTales 1 and 2;
   - Castlevania II, Legacy of the Wizard;
   - City Connection, Kage, Goonies, Gradius, Felix.

   Zaxnes 9935274f / 48d5cc58, packs 13c5fa7 / abdc680.
2. **Castlevania III edge spawns** (`margin_edge_spawns`, bit 8): the spawners' edge tables
   (bank `$14`) and `sub_8DFF`, E = M at most 72, three builds (Japan's places found by their
   code). The kinds the game removes at once on the other page are left at the edge. Measured: as
   many edge spawns with as without. Zaxnes 2486f883, packs daa7366.
3. **Castlevania II town warp** (`level_select`): Left or Right held + Select, the seven towns,
   through the game's change of area (`$2C` = `$0A`). Same commits.
4. **Goonies level select**: in play Select enters the next stage's first screen (the table
   `$D7CC`, the game's entry `$CA43`). Zaxnes f5376e68, packs e147b4b.
5. **Smooth scrolling timing**, measured with the probe's `SMOOTHLOG` (the reported camera of
   each picture against the PPU's playfield scroll; checked on SMB1 first, 0 off):

   | Game | Before | Fix | After |
   |---|---|---|---|
   | CV3 | one picture late | reported after the main script (`$E0B1`, EU `$E0D6`, JP `$E0CA`) | 0 off |
   | CV2 | one late | reported where the main loop sets the scroll (`$D2F5`) | 0 off |
   | Goonies | one late | the NMI's logic run first, then the report | 0 off |
   | Dragon Warrior | one late | `ScrollX` reported at WaitForNMI (`$FF74`) | 0 off |
   | Gradius | one early | the last NMI's camera reported | 0 off |

   City Connection: 0 off already. Zaxnes acb1921c, packs 75c63c2.
6. **Legacy of the Wizard**: the level select, a warp (`level_select`, bit 4): Left or Right
   held + Select in play gives the previous or next of twelve places (the home, the entrance,
   ten rooms), at the play state's Select test (`$D475`), through the game's room entry `$D895`
   (a door's, `$D5F3`: the room `$47` `$48`, the player `$44` `$45`). Smooth scrolling measured
   on states made from power-on (before the house, and in the dungeon's room (1, 3)): one picture
   late at the NMI's scroll (`$D357`), moved to the main loop's last call (`$C0C3`): 0 off, best
   k = +0, margin 128 and 0.

   Measured right already (no change, check lines in their docs; margin 128 and 0, lag 0):
   Batman 773 moving frames 0 off, Ghosts 'n Goblins 328 (3 px every third frame) 0 off,
   Shatterhand 373 play frames 0 off (64 frames of the black screen before the stage select one
   ahead, nothing drawn), Shadow of the Ninja 381 0 off, Journey to Silius 522 0 off (x; y from
   the same place), Jackie Chan 650 constant +256, Felix 261 constant -248.

7. **Second round by four agents** (owner: "fais aussi Kage et LotW, et mesure les autres"):
   - Legend of Kage, smooth: one picture late. The NMI writes the PPU's scroll from `$0109` first
     and moves `$0109` after (`$8AEE`). Now reported at that store: 0 off, k = +0 (828/828).
   - Crystalis, smooth: one picture late. Now reported at the main loop's end (bank `$1E`
     `$C919`): 0 off, k = +0 (208/208 right, 106/106 left).
   - Measured right, no change: DD2, Contra, DuckTales 1 and 2, Chip 'n Dale.
   - The Japanese Kage pack (`yami-no-shigotonin-kage-japan`) is Shadow of the Ninja's Japanese
     build, measured with it.

## Left

- **Kung Fu**: not measurable with the probe (its playfield band is below a fixed status bar; the
  probe's `playfield_origin` returned the bar's 0). By the code's order (the split's scroll
  written before the state machine moves `$12`), the report at the NMI's end is the next
  picture's.
- The vertical report (`REPORT + 4`) of Journey to Silius and Jackie Chan is not measured: the
  probe logs x only. It is written at the same place as their x, which is right.
- Chip 'n Dale and Journey to Silius keep `level_select` on bit 0 and `margin_enemies` on bit 4
  (keys right).
