# Lot WIDE-NEW8: eight more widescreen games (owner, 2026-12-26 night, autonomous)

The owner's agent prepared byte-identical disassemblies (`G:/LB/FakeCatalog/nes/<game>-disasm`,
read only; copied with `SOURCE.txt` into `zaxnes_zxpksources/<game>wide/disasm`, the ROMs into
`C:/zaxbuild/tmp-widenew/roms8`). Each game: the pack (margins, objects), the aids smooth scrolling,
no slowdown, invincible and level select, checked against `zaxnes_zxpksources/REVIEW.md`. Done by
hand one after the other on `feat/wide-new` (no agents: credits, and C: holds one target).

| Game | ROM (data CRC) | Status |
|---|---|---|
| Kung Fu (Japan, USA) | NROM `D5C64257` | DONE: packs 03f575f, Zaxnes 9c5d7316; margins from the nametables' ring (decoder empties the status bar's), objects in the margins, enemies in at the wide edges; M = 0 RAM equal 2000 frames |
| City Connection | CNROM `AE8666B4` | DONE: packs 3b0de22, Zaxnes 4abc8a2d; ring margins, objects 4:3; M = 0 options off RAM equal |
| Gradius | CNROM `350D835E` | DONE: packs 8e58248, Zaxnes 21a3201d; decoder (left margin from `history.rs`), objects 4:3; M = 0 options off RAM equal |
| The Legend of Kage | CNROM `BBED6E6E` | DONE: packs f9c7c8b, Zaxnes d85292d9; decoder (forest and castle maps), objects 4:3; M = 0: idle-loop random numbers differ (timing only) |
| The Goonies | mapper 87 `E6DF6616` | DONE: packs f1f7f2d, Zaxnes e3827516; ring margins (88) limited to the zone, objects 4:3, no level select (stages go through doors); M = 0: only the main loop's task index `$0D` |
| Legacy of the Wizard | MMC3 `F181C021` | DONE: packs 610a793, Zaxnes 243db8f6; decoder (the room's map in RAM $0500), objects 4:3, no level select (one dungeon); M = 0 options off RAM equal |
| Castlevania II | MMC1 `C471E42D` | DONE: packs 17d6812, Zaxnes b8dc8a04; ring margins (88) limited to the area (size kept at the area's load), objects 4:3, no level select (open world); M = 0: idle-loop random number only. The handoff's "fixed rooms" is wrong: areas scroll across |
| Elevator Action | NROM `2AC87283` (vertical scroll only) | SET ASIDE: the building is the screen's width (one nametable across, horizontal mirroring, `$8E` never moves): the margins could only show the backdrop beside a cut building; a widescreen needs the level widened (owner's agent's note), not a margin hack. Lives `$0590` found; the player's hit is in the undecoded task code |

Probe: `rust/crates/zax-nes/tests/zz_new.rs` (local, never committed) with the accessor
`zz_nametable` (local `nes_core.rs` / `ppu/mod.rs` edits, never committed); scripts in
`C:/zaxbuild/tmp-widenew` (`nw.sh`, `sheet.py`, `ntdump.py`, `addcat.py` + `cat_<game>.json`,
`finish_game.sh`).

Parity checks run with `OPTS=0`: `no_slowdown` (on by default) removes the game's own lag frames.

## Second pass: enemies in the margins (owner, 2026-12-26 morning)

Owner: go further than the background: spawns in the margins, an optional reserve where needed.
One game at a time, measured before and after, REVIEW.md each.

- Kung Fu: DONE (packs 8da3e7e, Zaxnes 8d52e82d). The spawner waited on its last enemy until page 1: sent in M further out it held new spawns back (4166 of 5700 frames instead of 341); now over once in the wide view. margin_reserve (bit 9): walkers sent in at the wide edge wait in 8 entries outside the 4 slots, walk by the game's routine in slot 3 lent, handed over at the game's entry point; enemies on the screen back to the original level (1.10/1.50/1.46/1.60 vs 1.17/1.54/1.46/1.57, without it down to 1.37). No freeze or attacks option: the game keeps hits, contact and knives to page 1 itself. M = 0 and margin 128 options off: RAM equal (stack excepted).
- Legacy of the Wizard: DONE (packs 80737ee, Zaxnes 8d73d8ca). Its objects are made with the room and live in all of it; only the draw ($C2DB) kept them to 16 columns. margin_enemies (bit 0): the draw on 16 bits at $C30D, high bytes per sprite, 24 overclock lines with it (without them a frame was lost after 1750). No spawn, reserve, freeze or attacks option (nothing made ahead, collisions in room coordinates). RAM: M = 0 and 248 options off equal; option on at 248 equal but for the OAM page and $08.
- Castlevania II: DONE (packs 76c4400, Zaxnes f7367188). x is $0348 (handoff names swapped), $03C6 bit 0 the other page (a ninth bit): kept within M + 32 (band [M+32, 224-M) removed), drawn in the margins (status bits 0/7), area list (bank 1 $8036) makes objects at the wide edges, the screen's edges kept as fallback for entries on the screen's page (a Jova zombie at x 192 was never made without it). Objects off the screen wait (the game runs status 0 only): margin_freeze_tint grey. No reserve (2 zombies at once in Jova). Timing: $2E only for 350 frames (the idle-loop random number). Preview pictures: sheet.py maps palette entries with & 0x3F, so tinted sprites look yellow there, not grey.
- The Goonies: DONE (packs 719f9c2, Zaxnes a3039fa4). $0410 bit 0 the other page (a ninth bit, like Castlevania II); objects there run as on the screen (the rats walk out and back) and are removed 64 px out ($A5DC band [M+32, 224-M) with the option). Draw ($8995) in the NMI after the DMA: $8997 lets the other page through within the zone's extents, $8A2F gives each sprite its high byte, hidden past the extents; 16 lines of overclock (lag frames only change). No margin_edge_spawns: the list $0700 holds doors/keys/items the player opens, no edge generators (REVIEW point 1); no tint (objects off the screen are not frozen). Off or M = 0: RAM equal to the previous pack's but $0D. Checked: rats drawn in the right margin and the left one (extent 56 at the zone's stop), none without the option.
- The Legend of Kage, Gradius, City Connection: NOT DONE in this pass, analysis kept. No page bit: Kage's ninjas ($89 state, $8C x, $8F y, 3 slots) have an 8-bit screen x, made at x 3 or $F5 ($B03B/$B043) and removed past $F8 after the scroll's shift ($AC8B); about 12 moves (INC/DEC $8C,X at $AE37-$AE6E, $B26A-$B3D4) and some 25 reads (player and shuriken boxes, AI, $9A5F-$B765) use that x. Gradius's objects ($0120 type, $0320 x, $0360 y, 32 slots, drawn by $8B10/$8AAC) have an 8-bit x and a fraction ($034C), not a page; City Connection's objects keep 8-bit screen positions moved by each kind's code. An object kept past the screen's edge would wrap to the other edge for every one of those reads (false hits), so margin enemies need either a ninth bit carried through every move and gated at every read, or a reserve of entry/exit stand-ins (not touchable, the player staying on the 4:3 screen) that holds the game's slot while an enemy crosses the margin. Both change the game's code widely; left for the owner's choice.
- The Legend of Kage: DONE after the owner chose the edge-side tracking (packs e9671e4, Zaxnes 04a3829f). Each ninja's x gets a high byte (ext RAM, 3 slots). All reads of a ninja's x are in its update ($942B JSR $AC69): a margin ninja is updated with its x at the edge it is past ($00/$FF), the player's x put half a screen the other way ($7F/$80) and the player's shurikens hidden, all restored after; its move is added to the 16-bit x; removed past M + 16 ($AC89 game removal off when on). margin_edge_spawns: sends at x 3/$F5 moved to the wide edges ($B039/$B041). Draw: $BF4A gives the builder the high byte, $BA22 writes each sprite's high byte, $B777 clears them each frame. Checked at M = 128 over 4000 frames (left then right): ninjas in both margins, walking in from the wide edges, removed past them. Off or M = 0: the game's paths, timing only (idle-loop $0E/$0F).
- Gradius: DONE (packs 8bff4bd, Zaxnes 0a75f2b5). x is $036C (handoff swaps x/y), removed below 8 at the handlers' common end $AEDD. An enemy leaving there goes to a reserve of 8 (23 fields: 21 object tables + $0460/$0496 by slot, from $A527), the game's removal then frees its slot; each entry runs its own handler in lent slot 9 ($ADB3 hook) seeing x 0, the player at $80, $5D set; dropped past M + 16 or when freed, given back if it comes back past 8. Drawn by the builder after the objects ($8B8D), sprites' high bytes at $8AE6, cleared at $8B10. No early sends at the right (0.5 px/frame scroll: M pixels = 4 s ahead of formations). Checks: off = previous pack's RAM at M 0 and 120 (3000 frames); on = off but the draw's bytes ($9E, $9F, OAM): the game plays the same. Ceiling turrets seen in the left margin.
City Connection, second pass (packs e39fc14, Zaxnes f09a256d): cars, cats, the heavies and the
balloons keep a high byte in two passes around the object update ($83F2 before, $8423 after:
the objects are shown at x $01/$EF, their move is added to the 16-bit x, removal at M + 16
pixels, then the sprites are moved into the margins in OAM before the game's shuffle). The
game sends an object only into a free slot: at the 8 send sites ($0601 tests) an object past
the edge becomes a stand-in (picture with its last move, drawn into free OAM entries) and its
slot is freed, so the sends stay the game's (cats 22/22, heavies 10/10 against the game). No
edge spawns: early sends lost objects. Option off equals the old pack at M 0 and 128.
This replaces the earlier note (a084fd5d) that said the hack could not track the side.
The Legend of Kage, stand-ins (packs c15d271, Zaxnes 4b894936): a ninja past the game's
removal point (a margin, or x from $F8) has its slot shown empty to the game's send attempt
($AC69) every frame, its 8 fields kept; if the game sends, the old ninja goes on as a stand-in
(drawn by wide_kstand at $BF5A with its state's picture and facing, dropped at M + 16 pixels or
back on screen) and the new ninja takes the slot, else the fields are restored. So the game
sends as many ninjas as without the margins. Seen at M 128: a stand-in at x 367 after a send
into its slot. Option off: same timing-only $0E/$0F divergence as the first version.
