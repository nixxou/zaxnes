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

## Round 3 (2026-12-26, owner: CV3/CV2 incomplete, Chip movie)

- Chip 'n Dale: owner's movie (black bars in both margins, zone A start). Cause: decoder row check
  on 4 columns, 2 on taken crates (game draws the wall, map keeps the crate): row refused, margins
  fell back to the stale ring. Fixed: 3/4 of 32 columns (06040986, doc bc1b5d5). Other decoders
  (SMB1-3, MM, AI, FF1, Excitebike, MetalForce) use the same 4-column check: lead only.
- Partial packs found: CV3 (A3 asleep, A6 reserve), CV2 (A6 not measured in mansions, lavender
  column in owner's screenshot to check), Goonies (A3: "list window not moved" is a choice).
- CV3 A3 design (in progress): spawner loop FDEB-FE7E fixed bank (objects 1-12), spawners
  handler bank 14 84EA (JSR 8505 per spawner), scripts check 07E0 page and return off page.
  Plan: previews = an asleep object made in a free slot (>= 2 free: one kept) at a spawner on the
  other page inside the margin, kind/ai from tbl_92DA/9282 by script, anim from a cache of the
  kind's first drawn anim; skipped in the object loop (hook FDF3 -> FE73), grey, removed when its
  spawner reaches the screen page (before the script runs: original timing kept).
- CV3 A3 facts (round 3): horizontal rooms keep spawners on the other page (sub_83CD drops only
  in vertical rooms, 8401); 6 spawner slots = 6 columns of 64 px, [-64-k, 320-k) around the
  screen (k = cam & 63; load sub_80FC: slot = col mod 6, template tbl_A03F: script, x, y, cfg,
  delay). Scripts test 07E0 (page) and make nothing off page. Object loop FDEB-FE7E: FE03 scroll
  shift B906, FE0B JSR B1FB, AI, move, anim, FE73 B730 (not drawn + removal: kinds 90+ and
  B806=0 removed at once on page 1). Sprite engine bank 1A 8001: per slot anim 0400, flags 0470,
  spr_A 0454 (to 00), y, x (to 01/02), sub_8079 reads type 048C, anim, facing 04A8.
- CV3 A3 plan: slotless previews. Spawner hook (fixed FE8B JSR 84EA): after the handler, list
  previews = spawners on the other page inside the margin (+ room data columns past the loaded
  window), kind tbl_92DA[script], positional scripts only (not the edge-table ones). Builder hook
  bank 1A 8041 (LDX 04 / LDY 07): draw each preview through sub_8079 on a borrowed empty slot
  (anim 0, restored after), grey via WIDE_SPRHI+1 bit 0. Anim/type/facing/palette per kind from a
  cache filled in wide_vis by real objects (EXT 3400/3500/3600/3800). Gameplay untouched: the
  real spawner's script runs as in the original. A6: previews take no slot (slotless inherent);
  margin_reserve = objects kept past the game's 48-px band removed when no enemy slot is free.
- Castlevania II now offers every common option (margin_freeze with slotless pictures,
  simon_attacks_4_3, margin_edge_spawns, margin_reserve, margin_freeze_slotless): merged from
  feat/wide-cv2 (2106c053, 753af0b3; packs feat/cv2-wide 8d5c1d7, 493977b). Details in
  [WIDE-CV2.md](WIDE-CV2.md).
- CV3 after the owner's five Akumajou movies: candles shown ahead, previews at the game's place,
  Japanese kinds 16 lower, rooms that scroll down (empty margins, smooth scroll reported down),
  edge kinds (zombie, Medusa head, bat) pushed out, facing and aim on the other page, decoder ring
  of 256 (ca602c24, 8d0e7421; packs 61f1c2e, c5413af).
