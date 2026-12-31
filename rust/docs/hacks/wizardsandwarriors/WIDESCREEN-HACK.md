# Wizards & Warriors: the widescreen hack

This document describes completely the modification of *Wizards & Warriors* that Zaxnes ships as
a built-in hack pack, for the USA build, its Rev 1, the European (PAL) build, the Japanese
*Densetsu no Kishi Elrond* and the beta *Tale-EnE*. The appendices
hold the new code and the build script, which writes every hook after checking the bytes it
replaces.

Studied from the local disassembly in `wizardsandwarriorswide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: the
handoff swaps the x and y fields of the objects, the facts below are the checked ones). The other
builds were compared with the USA one byte for byte, and aligned with it routine by routine by
their instruction sequences where their code is laid out otherwise (section 6).

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *Wizards & Warriors (USA)*, Rev 0 and Rev 1; *Wizards & Warriors (Europe)*; *Densetsu no Kishi Elrond* (Japan); *Tale-EnE* (Japan, beta); AxROM (mapper 7), 128 KiB PRG in four 32 KiB banks, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `505F9715` (USA), `26535EF5` (USA Rev 1), `5E6D9975` (Europe), `A72FDE03` (Japan), `A8B1D1D1` (beta) |
| Packs | `wizardsandwarriors-widescreen.zxpk`, `wizardsandwarriors-rev1-widescreen.zxpk` (NTSC), `wizardsandwarriors-europe-widescreen.zxpk` (PAL), `wizardsandwarriors-japan-widescreen.zxpk`, `wizardsandwarriors-beta-widescreen.zxpk`, format 2, mapper 7 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in all four banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- AxROM: the whole of `$8000`-`$FFFF` is one 32 KiB bank, chosen with the nametable page by a
  write of `bank | $10` (mirrored in `$00`). Bank 0 holds the frame, bank 1 the shops and the
  bosses' extra code, bank 2 the level's map and the enemy list's spawner, bank 3 the start and
  the sprite builder. The game calls the others through `$BBFF`/`$BC02`/`$BC05`/`$BC08` (bank 0
  to 3, Y the offset of the entry in the bank's table at `$80xx`).
- **The frame.** The NMI (bank 0 `$B178`) does the sprites' DMA from `$0200`, then runs the
  handler of the game's state `$03` (table `$B19B`): play is `$880C` (states 2, `$0A`, `$0C`,
  `$12`), the pause `$B1C1` (`$1E`), the title, the treasure and inventory screens and the ending
  have their own. Play's frame: the music (`$8830`, `JSR $B700`), the objects (`$884A`), bank 2's
  frame (`$8852`: the map's columns and rows, the spawner), bank 3's sprite build (`$8857`), the
  unused sprites hidden (`$885C`, `JSR $CED4`), then `JMP $8046`: the wait for the status bar's
  sprite-0 split (`$8048`, `BIT $2002 / BEQ`), the status bar (the nametable page 1, its
  palette `$3F01`-`$3F0B`), the pad (`$81B6`, `JSR $8300`).
- **The camera** is `$4A:$49` across and `$4C:$4B` down (world pixels); `$60` is the scroll x,
  `$61` the y modulo 240. A level is `$3E` + 1 screens across and `$3F` + 1 down; `$42` is 0
  scrolling right and 8 left, `$43` 0 up and `$B9` down.
- **The map** (bank 2, read by the drawers at `$80D7` through `$8587`): a screen id
  `($9D)[$05C6[y >> 8] + (x >> 8)]`, a screen of 4 x 4 blocks of 64 pixels (`($22)`/`($24)`),
  a block of 2 x 2 of 32 (`$AAA9`/`$ABA9`), one of those 4 x 4 tiles (`$8F69`/`$9011`). The
  level's palette is `$05B7`-`$05C5` in RAM, written reversed to `$3F0F`-`$3F01` (`$8626`).
- **The objects.** An object's x is world pixels on 16 bits (`$048C` high, `$03BA` low), its y
  too (`$04AA`, `$03D8`). Slot 0 is Kuros, slot 1 his item shot (the dagger or the axe thrown,
  `$E6E7`-`$E74D`), slots `$13`-`$1A` the list's enemies; the generator (below) uses slots 6
  and up. The collisions compare 16-bit world places (`$CD0C`).
- **The enemy list.** One entry per cell of 128 x 128 pixels: its x and y in the cell
  (`($A1)`, `($A3)`), its kind (`($A9)`), a parameter (`($AB)`); `$0700` holds the made flags
  (`& $AE` made, `|= $AD` at the make). The spawner (bank 2 `$ED93`, each frame) removes the
  enemies the sprite builder found off the screen (`$057C` not 0), then tests the cells at one
  edge: on even frames across, the column at camera - 16 scrolling left (`$F024`) or camera +
  272 scrolling right (`$F12A`); on odd frames the row at the top or the bottom, from camera - 16
  to camera + 271 (`$EDEF`, `$EF0C`). An entry is made at `$F23E` (the slot search `$F240`, the
  fields from `$F24B`).
- **The sprite builder** (bank 3 `$F9CB`, each object at `$FA77`): the distance x - (camera +
  4, `$98:$99`) is visible with a high byte 0, or 1 and a low byte below `$10`, or `$FF` and one of
  `$F0` and up; else the object is marked off the screen (`$057C` = 1) and removed next frame.
  Each sprite is placed by an emitter (normal `$FB39`, flipped `$FC27`), by the edge the object
  is across (`$5B`: 0 on the screen, `$FF` or 1 across the left or right edge: `$FB3F`/`$FB87`/
  `$FBCB`, flipped `$FC2D`/`$FC78`/`$FCBF`); a sprite of the 0 path whose x wraps is hidden
  (`$FB7B`, `$FC6C`). The objects the game makes itself (shots, bits, the generator's) are kept
  within `[-128, 384)` of the camera across and down (bank 0 `$CFCF`), removed past it (`$A3DC`).
- **The generator** (bank 0 `$A5E1`, called by the handlers of some levels' flying things,
  `$A410`-`$A41D` by `$0629`, `$8F40`, `$AB04`) makes an object at the screen's edge rather than
  from the list: x camera + 280 (`$A667`) or camera - 24 (`$A67A`), or at the top or the bottom
  at the camera's x plus a random `$04` (`$A60D`).
- **Kuros.** The life `$76` (12 at the start); every hurt goes through `$E328` (A the damage),
  skipped while `$FC`, the blinking after a hit, runs (`LDA $FC / BNE`); bank 1 `$B553` drains the
  life every 64 or 128 frames in some places (`$B445`, `SBC $5B`). The pad: held `$16`, pressed
  `$17` (A `$80`, B `$40`, Select `$20`, Start `$10`).
- **The levels.** An area is loaded at `$B843` (`$065C` the area, bit 7 of `$065E` a new level:
  the list's made flags cleared at `$B8B1`); `$065D` the area loaded. A boss's area (`$EB2E`:
  `$27`, `$28`, `$29`, `$2A`, `$2B`, `$08`, `$2C`, `$1D`) holds the door whose exit (bank 2
  `$ECE1`/`$ED3A`) leads to the next level's first area: `$00`, `$06`, `$07`, `$0D`, `$26`,
  `$08`, `$09`, `$0C`. The pause (`$1E`, handler `$B1C1`) writes its letters straight into the
  sprite page (`$B1EE`) and tests Start at `$B21C`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/wizardsandwarriors.rs`): each margin column composed
  from the level's map as the game's drawers read it (screen ids, blocks, tiles), its palette from
  the level's palette RAM (`$05B7`-`$05C5`, the extension's palettes 4-7, since the frame's own
  are the status bar's at the end of the frame). A row is kept only when, of its 10 edge columns
  (1-5 and 26-30) holding a drawn tile (the blank tile 0 on both the nametable and the map is left
  out of the count), at least 4 are there and at most one differs: the title, the screens and the
  status bar keep empty margins. The game masks the left 8 pixels: that column and the next are
  composed too (`redrawn_left_columns` 2): from the map on a kept row, from the nametable's own
  tiles and colours on a rejected one (the status bar's life gauge and lives, a screen's border),
  and the row above the first visible one is filled when the map's row decodes (with a fine y
  scroll that row's lines above the first captured row; a row at the top of a screen whose edge
  columns are blank on the map, as the forest's canopy at camera y 588, stays backdrop there).
  The margins are composed by whole tile rows: where the status bar's sprite-0 split falls inside
  a row (fine y not 0) the margins go on down to that row's end, up to 7 lines past the split
  (level 3: the centre turns at line 185, the margins at 189). A limit of the margin composer,
  which draws a decoded row's eight lines from its records.
- **The reset** (`wide_boot`, bank 0's vector `$FFFC`; the other banks' reset stubs at `$FFAF`
  map bank 0 and jump through it): the game's `SEI`, its stores to `$2000`/`$2001`, `CLD`,
  `LDX #$FF / TXS`, then the margin asked for (248, the most the decoder fills), the hack's code
  made timeless (`$5007` bit 6, below) and the game's first wait for the vertical blank
  (`$891A`). The wait polls `$2002` every 7 cycles; the path takes 14 cycles more than the game's
  (the two stores 8, two `LDA #` 4, `NOP` 2; the `JMP` after the layout's store is held), two
  polls exactly, so the wait ends on the game's own cycle.
  It is the base's only hook: every other is in its option's component (`margin_enemies` holds
  the frame's settings, the builder's and the spawner's hooks, the make, the per-object loops'
  slots, the reserve's and the slotless records' hooks, the pause's and the other screens', the
  handlers' call; `margin_edge_spawns` the generator's and its band), so with every option off
  no code of the hack runs after the reset. An NMI taken while the zone's code runs has its entry
  counted as the game's time by the core.
- **The hack's time.** The hack's code runs from the execution zone with the machine held
  (`$5007` bit 6: no PPU or APU time while the CPU fetches from the zone): none of it takes the
  game's frame time. Each hook gives back the cycles of the game's code it stands in for,
  instruction by instruction with their read and write cycles, on the path the game would take
  (Zaxnes' extension, "how to charge per instruction"): the patch's `JMP` (3 cycles) or `JSR` (6)
  stands for the first cycles of the first instruction it replaces, which is never shorter; then
  `CR n` (`$501E`) charges an instruction whose cycles are all reads, `CP n` (`$5024`) the reads of
  one that goes on and `CW n` (`$5023`) its writes (`CST n`, a store of n cycles: its reads, then
  its write), and `CR 0` marks the end of an instruction the patch stood for whole. An interrupt
  or a DMA thus falls on the original's game cycle, at the original's instruction boundary (an
  NMI taken in the title's frames at margin 0, `$A9DA` in the original, is taken in the hook
  standing for it, on the same dot). Each hook replaces whole instructions, none of them the
  target of a branch but the first (`WIDE_AUDIT=1` in `tools/build.py` lists every first
  instruction shorter than the patch and every branch, `JMP` or `JSR` that lands inside one; the
  lines it prints for these builds are operand bytes or data, checked by hand, and the emitters'
  `JMP` pairs, each `JMP` replaced whole). To keep to that, some hooks start before or after the
  instruction they are about: the band's test at its `STA $5B` (`$FA83`, the `BMI` after it takes
  2 cycles), the crossing sprite's hide at its store (`$FB7D`, `$FC6E`, after the game's
  `LDA #$F8`), the first loop's end at its last store (`$FB61`), the pause's letters at the
  `JSR $CED4` (`$B219`), CFCF's band at its `LDA $048C,X` (`$CFF8`), Kuros' collision loop at its
  `JMP` back and its end (`$D7FE`, `$D801`). A hook that replaced a 3- or 4-cycle first
  instruction with a `JSR` is a `JMP` with its own return (each build's places given to the
  assembler, `S_`/`T_` in `tools/build.py`, and the cycles of each branch it stands for, taken,
  computed from each build's bytes, `TK_`: 3, or 4 across a page). The hooks that replace a `JSR`
  by a `JSR` (`$8830`, `$8852`, `$885C`, `$81B6`, `$8A20`, `$B219`, `$B848`) cost what the game's
  did: their `JMP` to the game's routine is held. Each hook starts with `hold_in`: a state made
  without the pack and loaded with it has the timeless bit off (the reset that sets it never
  ran), so the first hook sets it and gives back the 26 cycles it ran before (debt). The game's
  routines the hack runs for what the original does not have run held too (`$501F`, the hold kept
  through the game's code; a charge inside it is not taken; the holds nest, counted in `WV_HD`):
  the spawner's margin passes, the handlers of the objects the original does not have, the edge
  objects' second loop, the late pass and the reserve's makes; the game's random numbers
  (`$04`-`$06`, `$CEE4`) are kept at a hold's start and put back at its end, so a margin
  enemy's draw of one leaves the original's sequence. So with an objects' margin of 0 every frame
  runs cycle for cycle as the original's, and with one the margins' work takes no time.
- **The code's room.** The zone shows 4 KiB at once (widescreen MMC5, `$500B` = `$C0`: the
  resident 2 KiB at `$2000` and page 0's at `$2800`); the cold code (the records, the moves, the
  reserve's records, the pure helpers) is in page 1, shown at `$2800` for its calls (`$500B` =
  `$C1`, the `p1_*` stubs of the resident part switch it and back). Page 1's code calls only
  itself and the resident part (`RESIDENT` in `tools/build.py` checks those routines' places),
  charges nothing and runs none of the game's code, so no interrupt can be taken while it is
  shown. No data is read from the zone (its data reads reach the PPU): the level select's areas
  are immediates.
- **The margin** is asked for again each playing frame (`wide_frame`, at the music's call
  `$8830`, component `margin_enemies`), which also sets the objects' margin.
- **The enemies in the margins** (`margin_enemies`). The objects' margin OM is the host's margin,
  at most 128 (a multiple of 8; the band of the objects the game makes itself, below): the game's
  tests take high bytes `$FF`, 0 and 1 only. With OM:
  - the spawner's passes (`$EDC6` across, `$EDCD` down) run as the game's first, then, held,
    with the camera moved by OM (`wide_hspawn`, `wide_vspawn`): across, the column at camera +
    272 + OM (or - 16 - OM); down, the rows from camera - 16 - OM to camera + 271 - OM and from
    camera - 16 + OM to camera + 271 + OM; an entry of a margin pass's cells past the wide view
    (`[-16 - OM, 272 + OM)` of the true camera, a cell being 128 pixels) is not made there
    (`wide_made`);
  - the sprite builder's band becomes `[-OM - 16, 256 + 16 + OM)` (`$FA83`, `wide_band`, its
    limits worked out once a frame in `wide_frame`); an object in the game's own band is drawn at
    once, one in a margin is deferred and drawn after the screen's objects, in a second pass
    through the game's `$FA77` run held after the status bar's split (`wide_late`, at the pad's
    call `$81B6`; the page is sent at the next NMI), so
    the margins' objects never push the screen's out of the 64-sprite page (the game alternates
    its slot order, `$F9CB`);
  - an object the original does not have (below) is not drawn in the game's timed build at all,
    wherever it is: the build's reads of an object's state (`$F9D3`, `$F9E9`, `$F9F7`, `$FA0D`,
    `wide_sd*`) read its slot as the original's empty one and defer it to the late pass, where it
    is drawn whole (`$FA56`). Drawn in the build, held, it took the page's places before the
    screen's later objects: their sprites went further on in the page, their `($64),Y` reads
    crossed pages where the original's did not and the hide loop (`$CED4`) ran fewer sprites (USA
    frames 744-747, 771-773, 793-795, 825-826: 48 to 160 cycles off before the fix);
  - an object across an edge is drawn by the game's own edge path first (`$FB87`, `$FBCB`,
    `$FC78`, `$FCBF`, timed: the game's cost, its sprites past the edge hidden), then, held, by
    the game's own loop for an object on the screen (`$FB3F`, flipped `$FC2D`; `wide_emit_*` at
    `$FB23`, `$FC0F`) over the same sprites, its high byte kept aside: at the loop's
    end (`wide_oend`, at its `STY $68 / RTS`, `$FB74`, `$FB84`, `$FC58`, `$FC65`, `$FC75`; the
    first loop's page-full end `$FB67` at the loop's last store `$FB61`, `wide_ostore`, since its
    `RTS` is a branch target, `$FB17`) its sprites' high bytes and tint go into `WIDE_SPRHI` (the
    page `$02`, `$5007` bit 5), the ones whose x crosses into the next 256 (`$FB7D`, `$FC6E`,
    `wide_wrap_*`, the x worked out again from the sprite's offset and `$44`) one on or one back,
    or hidden past the margin; a 0-path sprite that wraps is drawn in the margin instead of
    hidden, written by the hook on the hide's own cycles;
  - an object in a margin that the original has (a generator's flyer) is flagged off the screen
    as the original flags it (`$057C`, the band's `$FA9B`; the second pass's draw, which writes
    it, gives it back), so its handler and Kuros' collision loop see what they see in the
    original;
  - the band of the objects the game makes itself (`$CFCF`, `[-128, 384)` of the camera) stays
    the game's without edge spawns; with them it is widened by OM (`$CFF8`, `wide_cfcf`, below);
  - the objects the original does not have: the list's enemies in the margins (slots
    `$13`-`$1A` outside `[-16, 272)`), Kuros' item shot past the screen's edge with
    `kuros_attacks_4_3` off, and what a held handler makes (an enemy's shot, a drop: marked
    `WV_XTRA` while they live). An object the original does not have stays the hack's even when
    it walks back onto the 4:3 screen; it is the game's only when the original makes its entry,
    in the original's slot (the handover, below). Their iterations of the game's per-object loops
    run held, each charged as the original's empty slot there: the object loop's slot (`$8A00`,
    `wide_slot`, on to the handler held: `wide_ai` at `$8A20` swaps the handler's return address
    on the stack for `ai_back`, which ends the hold, marks what it made and goes on to `$8A23`,
    the stack as deep as the game's), Kuros' collision loop (`$D71C`, `wide_coll`; its next slot
    `$D7FE` and its end `$D801`, `wide_cnext`, `wide_cend`, charge the `INX`, `CPX`, `BEQ` and
    `JMP` a held slot ran held), the sprite build (above), the spawner's removal loop (bank 2
    `$ED9B`, `wide_rm`). Every other loop of the game over the slots reads the original's empty
    slot there: the searches for a kind among the enemies (`$8D07`, `$CD21`, `$E05C`: state 0),
    for an entry's slot (`$B7E3`, `$BB72`) and the made flags' clear of the slots' entries
    (`$EB3E`), which read the entry `$0522` of every slot, live or not: the entry the original's
    empty slot still holds is kept when a margin's object takes the slot (`WV_OENT`) and put back
    when it goes; the searches for a free slot among the game's own objects (`$8CB0`, `$8CBC`,
    `$8E38`, `$8EAC`, `$A9D7`, `$E135`: a held handler's shot there reads free and goes when the
    game makes its object in that slot, as the original does in its empty one) and the scans for
    a kind there (`$8DD6`, `$AAF0`, `$CC5D`, `$E145`). (Not loops over the slots: bank 0 `$BD7B`,
    a text index for `$D014`; bank 3 `$B27D` and `$B3B3`, data. `$E5C3`/`$E5D5` test Kuros' item
    slots 2 and 1: his shot past the edge with `kuros_attacks_4_3` off takes slot 1, the option's
    design.) No object waits: every handler runs each frame, as in the game.
  - the handover: when the game's own pass makes an entry the margins already made, on the frame
    the original makes it, an asleep margin's object (it never ran) is dropped for the game's
    make; an awake one is moved, its fields whole, into the slot the game made it in (record 7,
    once the pass is done), so it does not jump back to its spawn place. That object then differs
    from the original's fresh one (its place, its facing, its frame of animation): the game's
    state differs from that frame on, by design of the option. The late pass (the second pass and the slotless records'
    draw, after the status bar's split, where the NMI is enabled again at `$819D`) is held too,
    so the frame's work after the split (the pad, the sound queue, the logic `$81E0`-`$82F2`,
    `$B781`) ends before the next NMI as in the game, with no overclock asked.
  Off, or with no margin, every path is the game's (OM = 0), on the game's cycles.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry of the list made
  outside the game's band (`[-16, 272)` of the true camera; `wide_made` at the make `$F24B`)
  waits: the object loop's call of its handler (`$8A20`, `wide_ai`) is skipped until it is inside
  the band or the game changes its state. It moves with the camera. Greyed with the tint (the
  extension's sprite flag).
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: its 16
  fields the make writes (`$0522` to `$04C8`) are kept in a record (8 at most) and the slot freed;
  after the status bar's split (`wide_late`, `$81B6`, only on a frame whose sprite build ran:
  not in the pause, whose letters and hidden sprites stay the game's) each record is drawn by
  the game's own
  object draw (bank 3 `$FA56`) in a free slot lent for the draw alone; at the spawner's start
  (`$ED93`, `wide_spawner`) a record inside the band is put back in a free slot, its fields as
  they were, and woken; a record past the far band is dropped, its made flag cleared, as the
  spawner removes one.
- **The reserve** (`margin_reserve`). A spawn of a margin leaves two enemy slots free for the
  game's own (`reserve_gate` in `wide_made`); when it cannot, it waits in the reserve (8 records:
  the entry and the high bytes of its place) and is tried again at each spawner's start, made at
  the latest in the game's own band. The records are dropped when the state leaves play, the level
  changes or the camera jumps by 32 or more (and at once with no objects' margin; `records_drop`
  works only while records are held, `WV_HASREC`). Checked by a build where every margin spawn waits
  (`RES_KEEP` 8): the forest's entries made as without the pack (9 of 9, none late).
- **Edge spawns** (`margin_edge_spawns`). The generator's objects are made OM further out:
  camera + 280 + OM (`$A667`, `wide_gen_r`), camera - 24 - OM (`$A67A`, `wide_gen_l`), and across
  the top or the bottom over the wide view's width (`$A60D`, `wide_gen_v`). The band of the
  objects the game makes itself (`$CFCF`, its caller removing one out of it: `$ABD8`, `$A3DC`) is
  widened by OM on each side (`$CFF8`, `wide_cfcf`, the game's tests charged one by one), so they
  keep the game's 104 pixels of slack: without it a flyer made at camera + 408 was removed at
  once and made again every 8 frames. The generator's flyers then come from further out, so what
  they meet changes, and the game may go on otherwise: in the forest walk of 3400 frames the
  original's all-enemies-destroyed routine (`$E03E`, every object to state `$25`) runs at about
  frame 2230 with a flyer near Kuros; with the option the flyers are still in the margins then, it does
  not run, and the objects it would have removed live on (more births of their kind `$13`). The
  same with Kuros invincible: a change of the play by design, not of the game's rules.
- **Kuros' shots** (`kuros_attacks_4_3`, off by default). On: the item shot (slot 1) keeps the game's band,
  unseen past the screen's edge (`slot_margin` gives it OM 0). Off: drawn in the margins and kept
  to the wide band. The dagger and the second item (`$78` = 5 or `$0C`, states `$3E`/`$3F`) fly
  on at about 2.5 pixels a frame and reach the margins: with the option on they vanish at the
  screen's edge as in the original.
- **Kuros' nearness** (`$9EEC`, `wide_near`, handlers `$8B36`/`$8B3E`): the game tests an
  object's x less Kuros' on 8 bits within 16; an object in a margin, 256 pixels off, passed it.
  The difference is taken on 16 bits: more than one screen apart is far.
- **CPU time.** The game runs its whole frame in the NMI and must reach the status bar's
  sprite-0 wait (`$8048`) before the split at line 183 (204 lines after the NMI's line 241), or
  the status bar starts shifted; after the split the NMI is enabled again (`$819D`) and the rest
  of the frame must reach the main loop's wait (`$82F5`) before the next one. The hack's own code
  is held and charges back the game's cycles it replaces (above); the game's code it runs for what
  the original does not have is held too, each per-object loop charged as the original's empty
  slot; an object in a margin the original has is flagged off the screen as the original flags
  it, so its handler and the collision loop cost what they cost there. A taken branch across a
  page costs a cycle more: the hooks' charges follow each build's (Europe's and Japan's
  collision slot, the USA builds' collision loop's end, Japan's removal loop, the beta's band
  test). What the margins do change is the game: their enemies walk in, fire, are hit, and that
  is the game's own time. Measured with the judge's line probe (lines from 241 to the split's
  wait, frame by frame against the original on the same inputs, a frame "matched" when the
  game's state driving it is the same in both: the state, the camera, Kuros' fields and the
  objects in the game's band), margin 128, 6000 frames from power-on, the defaults (`$7E1`) and
  `$001` (margin_freeze and the slotless records off: the margins' enemies keep their slots and
  run): the matched frames' mean within half a line of the original's in every run (USA seeds 1,
  3, 11, 12: -0.38 to +0.50; Rev 1 +0.50 and -0.14; Europe seeds 1 and 11: -0.13 to +0.47; Japan
  -0.05 and -0.04; the beta -0.08), no lag frame the original does not have but one diverged
  frame (USA seed 11), and no split later than the original's worst on a matched frame but one
  (Japan `$001`, 135.5 against 135.4); later splits on diverged frames only (USA and Rev 1 seed 1
  with the defaults, up to 174.7 against 171.8; Europe seed 1, up to 250.0 against 243.1, with
  more enemies on the screen than the original has). At margin 0 the split is the original's on
  every frame, to the cycle (all five builds, `$7E9`; USA each option alone), and from a state
  made without the pack (`hold_in`; `$001`, `$008`, `$5E1`, `$7E9`, 3000 frames) too, the RAM
  equal every frame.
- **No slowdown** (component `no_slowdown`, on): bank 2's frame call (`$8852`, `JSR $BC05`)
  becomes `JSR wide_clock`: overclock 255 first.
- **The pause's letters** (`$B219`, `wide_pause`, the game's `JSR $CED4` after its `LDY #$44`): the game writes them into sprites 1-16 itself,
  past the builder, and hides every other sprite: the whole page's high bytes and flags are
  cleared each frame of the pause (`WIDE_PAGE`; the letters kept the last frame's, some drawn 256
  pixels away).
- **The other screens** (`$B18C`, `wide_state`, at the NMI's dispatch): the states other than
  play and the pause write their sprites straight into the page (`$B28C`, `$BE5D`, `$C71D`,
  `$E9A3`, `$EB59`...): the page's high bytes are cleared there.
- **The pad** is the game's. A frame whose logic ends late read the pad inside the next frame's
  overclock (armed at line 240), where the controller ports saw no time pass: 8 ones, Start
  pressed, the game paused (margin 128, edge spawns and asleep enemies on, 1181 frames from a
  forest state). Zaxnes' core now lets the ports see the overclock's cycles; the pack's earlier
  workaround is gone, and the same run no longer pauses.
- **Bank writes** (`wide_late`, the second pass and the slotless records' draw in bank 3): written where the ROM
  holds the value (`STA $8000,X`, X the value): *Densetsu no Kishi Elrond*'s board has bus
  conflicts, its banks carry `$00`-`$1F` at `$8000`, as its own writes (`STA $8010`) use.
- **Smooth scrolling** (component `smooth_scroll`): the playing frame's last call (`$885C`,
  `JSR $CED4`), the frame's logic done: in play only (`$03` = 2), the camera `$4A:$49` across and
  `$4C:$4B` down reported (`REPORT`, the playfield's 184 lines).
- **Invincible** (component `invincible`), bytes only: the hurt routine's test of the blinking
  (`$E32A`, `LDA $FC`) made `LDA #$01`: every enemy, shot and hurting place goes through `$E328`
  and is skipped as during the game's own blinking; the drain (bank 1 `$B448`, `SBC $5B`) made
  `SBC #$00`.
- **Level select** (component `level_select`): Select while paused (`$B21C`, `wide_level`) starts
  the next level's first area the way a boss's door does: `$065C` the area, bit 7 of `$065E`, the
  screen cut (`$CF81`), `$D9` bit 3 cleared, the area's load (`$B843`). The level the player is in
  is followed at the area's load (`$B843`, `wide_area`: a new level's first area), so the chain
  runs `$00`, `$06`, `$07`, `$0D`, `$26`, `$08`, `$09`, `$0C` and back to the first. As with a
  boss's door, the next level's start awards the rescue's 5000 points.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 128 pixels) |
| `invincible` | 1 | off | nothing hurts Kuros, no drain of the life |
| `no_slowdown` | 2 | on | extra CPU time each frame after the NMI's work (overclock 255, ended at the main loop's wait) |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select while paused: the next level |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until the game's own band |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `kuros_attacks_4_3` | 7 | off | Kuros' item shots unseen past the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the generator's objects made at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave two slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original. With it on and every option off, only the
reset's path runs, ending on the game's own cycle: the game is the original byte for byte
(section 5), and a movie recorded without the pack keeps its sync.

## 5. Checks

- The margins at margin 128 in the first forest and in all eight levels' first areas (through the
  level select): the trees, caves and walls continuous in both margins; the title and the status
  bar with empty margins.
- Parity from power-on: without the pack (every option off) and with it at margin 0 and every
  option off, the same inputs reaching play (start, walking, jumping, attacking, hit by enemies),
  6000 frames: the whole RAM equal at every frame, byte for byte, stack included, at margins 0
  and 128. The same for Rev 1, Europe, *Densetsu no Kishi Elrond* and *Tale-EnE*. With options
  on at margin 0 (USA seeds 1 and 4: each option alone, the defaults without `no_slowdown`; the
  other builds seed 1, the defaults without it): the RAM equal at every frame but the stack page
  below the stack pointer (the hack's pushes); `no_slowdown`, `invincible` and `level_select`
  change the game by design (a lag frame removed, no hurt, a level skipped).
- The time: see "CPU time" above (split, main loop's wait, NMIs).
- The pause: the game hides every sprite from 17 on (`$B217`, `LDY #$44 / JSR $CED4`), the
  margins' ones with the screen's (OAM logged 60 frames into a pause at margin 128, defaults:
  the 16 letters and sprite 0 alone shown, as in the original).
- The enemies (margin 128, forest): the list's enemies made at a distance of 397 to 399 instead
  of 271, removed at -143 (flagged off the screen past the wide view in both sprite passes, its
  slot freed at the spawner's removal loop: before the judge's round 5 a margin's own object kept
  in the late pass was never flagged and could hold its slot, 1080 frames at a distance of -172 in
  the forest walk; after the fix one frame at 424, no slot held past the wide view over 3000 and
  6000-frame walks, the made flags the original's: 15 of 15); over 1500 frames the original's 9 entries all made, 2 more in the
  margins, none more than 30 frames late. In level 2, the same entries (one made and collected
  between two samples in both). The reserve build with every margin spawn waiting: 9 of 9 as the
  original.
- Asleep and slotless: the records taken at the make and woken at the band (logged); the tint
  differs from the untinted picture at the margin's gem.
- Edge spawns: the generator's kind `$54` made at a distance of 408 and -150 with the option, 280
  and -22 without. With the band widened (`$CFF8`), from the eight level starts (2000 frames
  walking, margin 128, defaults, against the original): the generators' objects made as often
  as in the original (level 1 `$54` 6 and 6, level 3 `$34` 6 and 8, level 4 `$21` 9 and 9,
  level 6 `$56` 5 and 4), none made again and again (before: 24, 114 and 22, each living a few
  frames).
- Kuros' shots: the dagger and the second item fly on at about 2.5 pixels a frame; with the
  option on they vanish at the screen's edge, off they go on into the margin (`slot_margin`).
- Invincible: 3000 frames walking into the forest's enemies: the life kept at 12 (without it: 12,
  10, then dead).
- Smooth scrolling: 221 moving frames, the camera less the playfield's scroll 0 or 256 only.
- Level select: Select while paused from the forest loads `$06`, then `$07`, and on through `$0C`
  (`$065D`). In Europe too (`$065C` = `$06`).
- The pause: the letters where the original draws them (they were scattered and repeated in the
  right margin before `wide_pause`). The pad: the run of 1300 frames (margin 128, default options)
  no longer pauses, without the workaround, on the core's fix.
- The other screens, entered by setting the state (`$03`) from the forest at margin 128 with the
  default options: the treasure screen (`$04`, "dagger of throwing") drawn as the original, no
  sprite out of place; the initials' screen (`$1A`): drawn as the original, its border's left 16
  pixels included (before the fix the decoder's redrawn columns blanked them, as the status bar's
  first life segment and lives icon at margin 128 with every option off: now the nametable's own
  tiles).
- The sprite page (level 3 start state, margin 128, 2000 frames walking): the page is full in 52
  frames, as before, but the margins' objects are deferred to the second pass (3 deferred at
  frame 260, drawn after the screen's), so the screen's objects keep their sprites.
- Rev 1, Europe, Japan and the beta: in play at margin 128 with the default options, the margins
  and the margins' gems and enemies drawn as in the USA build; Rev 1's pause frame identical to
  the USA one's; the level select in Europe (`$065C` = `$06`) and in Japan (level 2's first
  area, `$0670` = `$06`, its mountain in both margins).

Not checked: the ending; the bosses' rooms with the margins' enemies; a long PAL play.

## 6. Other builds (A12)

- **Rev 1** (`26535EF5`): differs from the USA build in bank 3 alone, the sprite builder 12 bytes
  on (`B3` = 12 in `src/wide.s`; the emitters' `JMP`s at `$FB2F`/`$FC1B` with their operands);
  banks 0-2 and the map the same: the same decoder, the same hooks elsewhere.
- **Europe** (`5E6D9975`, PAL): bank 2 and bank 1's drain the same, so the same decoder; bank 3
  3 bytes back (`B3` = -3), bank 0 38 bytes back below `$C000` and 64 past it (its frame waits
  longer before the split, `$8026`), each call's operand changed with it. The routines the code
  calls are given by their places (`G_xxxx` in `src/wide.s`, `EUROPE_GAME` in `tools/build.py`)
  and each moved hook carries the game's bytes at its place, checked by the build.
- **Densetsu no Kishi Elrond** (`A72FDE03`): about 125 000 bytes differ, every routine moved.
  Each bank was aligned with the USA one by a diff of their disassemblies (opcodes and
  immediates, operands left out), then every place the hack uses was confirmed where 8
  instructions around match: the same engine, the hooks' instruction shapes the same. Its RAM is
  moved: most of the zero page from `$3E` one byte on (the camera `$4B:$4A` and `$4D:$4C`, `$5C`,
  the life `$77`, the blinking `$FD`), the objects' fields and the level's RAM `$037E`-`$065E`
  `$14` on; `$0700`, the page `$0200`, `$00`-`$17` the same. The code reads all of them through
  symbols (`R_xxxx`, `G_xxxx` in `src/wide.s`; `ELROND_RAM`, `ELROND_GAME`, `ELROND_MOVED` in
  `tools/build.py`); the decoder has its own layout (`ELROND`: the map's RAM one on, the block
  tables at bank 2 `$AB83`/`$AC83`, `$9043`/`$90EB`). Its pause handler `$B374` shares its page
  with another state's (`$B3F0`): `wide_state` tells the pause by its whole address.
- **Tale-EnE** (`A8B1D1D1`, the beta): the USA build's RAM, its routines moved (aligned the same
  way); its own block tables in the decoder (`TALE_ENE`: `$AB63`/`$AC63`, `$9023`/`$90CB`). Its
  hurt routine and its drain go on otherwise past the two bytes the invincible aid changes.
- The fan translations (Russian on the USA build, Spanish on Rev 1) are hacks, not builds.

### A. `src/wide.s`

```asm
; Wizards & Warriors (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; AxROM: the whole of $8000-$FFFF is one of four 32 KiB banks. Bank 0 holds the game's frame
; (its NMI, $B178, runs it all), bank 2 the level's map and the enemy list's spawner, bank 3 the
; sprite builder; the game calls the others through $BBFF-$BC08 (bank 0-3, the entry at $80xx).
; Each hook below is in the bank its code runs in.
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/wizardsandwarriors.rs): the
; level's map, read as the game's drawers read it.
;
; Coordinates: an object's x is world pixels on 16 bits ($048C high, $03BA low), its y too
; ($04AA, $03D8); the camera is $4A:$49 across, $4C:$4B down. Everything the game tests with them
; (collisions, distances) is on 16 bits; only the sprite builder and the spawner use the screen.

EXT             = $3000
; Bank 0's routines the hack calls, at their USA places; a build whose bank 0 is laid out
; otherwise (Europe) gives their places (tools/build.py, its BUILDS).
.macro game_at name, value
.ifndef name
name = value
.endif
.endmacro
game_at G_880C, $880C           ; the playing frame (the NMI's handler of play)
game_at G_8300, $8300           ; the pad's read
game_at G_891A, $891A           ; the reset's first wait for the vertical blank
game_at G_8A23, $8A23           ; the object loop's next slot
game_at G_8A40, $8A40           ; the object loop's call of a handler
game_at G_8A73, $8A73           ; the handlers' table, high bytes
game_at G_D7F9, $D7F9           ; Kuros' collision loop's next slot
game_at G_D801, $D801           ; its end
game_at G_B19B, $B19B           ; the NMI's table of the states' handlers
game_at G_B1C1, $B1C1           ; the pause's handler
game_at G_B700, $B700           ; the music
game_at G_B843, $B843           ; an area's load
game_at G_BC05, $BC05           ; the call of bank 2
game_at G_BC08, $BC08           ; the call of bank 3
game_at G_C8BD, $C8BD           ; the area's load
game_at G_CED4, $CED4           ; the sprites hidden from Y on
game_at G_CF81, $CF81           ; the screen cut
game_at G_D011, $D011           ; CFCF's band: kept
game_at G_D014, $D014           ; CFCF's band: far
; The game's RAM the hack reads and writes, at the USA build's places; a build whose RAM is laid
; out otherwise (Japan) gives its places (tools/build.py, its BUILDS).
game_at R_0000, $0000
game_at R_0003, $0003
game_at R_0004, $0004
game_at R_0005, $0005
game_at R_000A, $000A
game_at R_0017, $0017
game_at R_003E, $003E
game_at R_0042, $0042
game_at R_0043, $0043
game_at R_0044, $0044
game_at R_0046, $0046
game_at R_0049, $0049
game_at R_004A, $004A
game_at R_004B, $004B
game_at R_004C, $004C
game_at R_005B, $005B
game_at R_0064, $0064
game_at R_0068, $0068
game_at R_007B, $007B
game_at R_0092, $0092
game_at R_00A1, $00A1
game_at R_00AD, $00AD
game_at R_00AE, $00AE
game_at R_00CB, $00CB
game_at R_00CD, $00CD
game_at R_00D9, $00D9
game_at R_0105, $0105
game_at R_01FE, $01FE
game_at R_01FF, $01FF
game_at R_0201, $0201
game_at R_037E, $037E
game_at R_03BA, $03BA
game_at R_03D8, $03D8
game_at R_03F6, $03F6
game_at R_0414, $0414
game_at R_0432, $0432
game_at R_0450, $0450
game_at R_048C, $048C
game_at R_04AA, $04AA
game_at R_04C8, $04C8
game_at R_04E6, $04E6
game_at R_0504, $0504
game_at R_0522, $0522
game_at R_0540, $0540
game_at R_055E, $055E
game_at R_057C, $057C
game_at R_065C, $065C
game_at R_065D, $065D
game_at R_065E, $065E
game_at R_0700, $0700
.ifndef B3
B3              = 0             ; bank 3's code moved by the build (Rev 1: 12)
.endif
; Bank 3's and bank 2's routines the hack goes on to (bank 3 moved by B3 in Rev 1 and Europe).
game_at G_FA9B, $FA9B + B3
game_at G_FAA9, $FAA9 + B3
game_at G_FB87, $FB87 + B3
game_at G_FBCB, $FBCB + B3
game_at G_FC78, $FC78 + B3
game_at G_FCBF, $FCBF + B3
game_at G_FB59, $FB59 + B3
game_at G_FC4A, $FC4A + B3
game_at G_FA56, $FA56 + B3
game_at G_FA77, $FA77 + B3
game_at G_FB3F, $FB3F + B3
game_at G_FC2D, $FC2D + B3
game_at G_EF0C, $EF0C
game_at G_F024, $F024
game_at G_F23E, $F23E
game_at G_EDEF, $EDEF
game_at G_F12A, $F12A
game_at G_EDB7, $EDB7           ; the spawner's removal loop's next slot
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_CHARGE     = EXT + $01E    ; W: with the zone's hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
LAYOUT          = $60           ; WIDE_LAYOUT: bit 6 the zone's code timeless, bit 5 the sprites'
                                ; high bytes kept per sprite page
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: kuros_attacks_4_3
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 128           ; the objects' margin at most: the band of the objects the game
                                ; makes itself (CFCF, [-128, 384) of the camera); the spawner's rows
                                ; of cells, run with the camera moved by -OM and +OM, cover the wide
                                ; view while OM <= 143 (each covers [-16, 272) of its camera)

; The game.
CAMERA_X        = R_0049 
CAMERA_X_HIGH   = R_004A 
CAMERA_Y        = R_004B 
CAMERA_Y_HIGH   = R_004C 
WIDTH           = R_003E            ; the level's screens across, less 1
OBJ_STATE       = R_04C8          ; per slot: the object's kind and state (0: free)
OBJ_X           = R_03BA 
OBJ_XHI         = R_048C 
OBJ_ENTRY       = R_0522          ; per slot: the enemy list's entry it was made from
MUSIC           = G_B700        ; bank 0: the NMI's music call (the C1 hook goes on to it)
BANK2_CALL      = G_BC05        ; bank 0: calls bank 2's entry Y
ENEMY_FIRST     = $13           ; the enemy slots $13-$1A
ENEMY_END       = $1B
WIDE_ZONE       = EXT + $00B    ; the execution zone: $C0 page 0, $C1 page 1 (the extension's data kept)
WIDE_CHARGEW    = EXT + $023    ; W: cycles of the game's code that end in writes (ends an instruction)
WIDE_PART       = EXT + $024    ; W: cycles of a game instruction that goes on after them
ZONE_PAGE0      = $C0
ZONE_PAGE1      = $C1
RNG             = R_0004        ; the game's random numbers ($CEE4: $04-$06)

; The hack's RAM past what the code above uses ($3700-$37EF).
WV_OENT         = EXT + $700    ; per slot: the entry the original's empty slot still holds ($0522)
WV_RA           = EXT + $780    ; the state reads' scratch
WV_RB           = EXT + $781
WV_RX           = EXT + $782
WV_RY           = EXT + $783
WV_RNG          = EXT + $784    ; the game's random numbers kept through a hold ($3784-$3786)
WV_SY3          = EXT + $787
WV_SY4          = EXT + $788
WV_SX4          = EXT + $789
WV_ORIG         = EXT + $78A    ; CFCF's band test: the original's way (0 kept, 1 far)
WV_SAVE0522     = EXT + $78B    ; the late pass: a lent slot's entry

.segment "CODE"

; ---------------------------------------------------------------------------------------------
; The reset (bank 0's vector at $FFFC points here instead of $890D; the other banks' reset
; stubs, $FFAF, map bank 0 and jump through it): the game's SEI, its two stores of 0 to the PPU,
; CLD, LDX #$FF / TXS, the margin asked for (the most the decoder fills; the extension gives the
; host's when it is less), the hack's code made timeless ($5007 bit 6: from the store on, the
; zone's code runs with the machine held, see "The hack's time" below), then the game's first
; wait for the vertical blank ($891A). The wait polls $2002 every 7 cycles (LDA 4, BPL 3); this
; path takes 14 cycles more than the game's (the two stores 8, LDA 2 twice, NOP 2; the JMP
; held), two polls exactly: the wait ends on the same cycle and the game runs as without the
; hack from there. No other code of the hack runs with every option off: each hook is in its
; option's component.
wide_boot:
    SEI
    LDA      #$00
    STA      $2000
    STA      $2001
    CLD
    LDX      #$FF
    TXS
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    JMP      G_891A

; ---------------------------------------------------------------------------------------------
; The hack's time. Its code runs from the execution zone with the machine held (no PPU or APU
; time): it takes none of the game's frame time. Each hook gives back the cycles of the game's
; code it stands in for, instruction by instruction with its read and write cycles, on the path
; the game would have taken (WIDESCREEN-EXTENSION.md, "how to charge per instruction"): the
; patch's JMP (3) or JSR (6) stands for the first cycles of the first instruction it replaced,
; at least as long; CR n charges an instruction whose cycles are all reads ($501E: it ends
; there), CP n the reads of one that goes on ($5024), CW n its writes ($5023), CST n a store of
; n cycles (its reads, then its write); CR 0 marks the end of an instruction the patch's own
; JMP or JSR stood for whole. An interrupt or a DMA so falls on the original's game cycle. The
; game's routines the hack runs for what the original does not have run held (HOLD_ON ..
; HOLD_OFF; a charge inside such a hold is not taken), the game's random numbers kept through
; them. The helpers keep A and the flags.
.macro CHELPER prefix, n
.ident(.sprintf("%s_%d", prefix, n)):
    PHP
    PHA
    LDA      #n
    JMP      .ident(.sprintf("%s_go", prefix))
.endmacro
.macro CR n
    JSR      .ident(.sprintf("cr_%d", n))
.endmacro
.macro CP n
    JSR      .ident(.sprintf("cp_%d", n))
.endmacro
.macro CW n
    JSR      .ident(.sprintf("cw_%d", n))
.endmacro
.macro CST n
    JSR      .ident(.sprintf("cst_%d", n))
.endmacro
.repeat 9, I
    CHELPER "cr", I
.endrepeat
cr_go:
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
.repeat 4, I
    CHELPER "cp", I + 1
.endrepeat
cp_go:
    STA      WIDE_PART
    PLA
    PLP
    RTS
.repeat 2, I
    CHELPER "cw", I + 1
.endrepeat
cw_go:
    STA      WIDE_CHARGEW
    PLA
    PLP
    RTS
.repeat 3, I
    CHELPER "cst", I + 3
.endrepeat
cst_go:                             ; a store: its reads (n - 1) go on, its write ends it
    SEC
    SBC      #$01
    STA      WIDE_PART
    LDA      #$01
    STA      WIDE_CHARGEW
    PLA
    PLP
    RTS

; The holds nest (a held pass draws an object whose draw holds again): WV_HD counts them, the
; hold ends with the outermost (HOLD_OFF), the game's random numbers ($04-$06) kept from its
; start and put back at its end (the original never drew them); HOLD_RESET ends any (the
; frame's start, a held handler that left its own way).
WV_HD           = EXT + $2F8
.macro HOLD_IN
    JSR      hold_in
.endmacro
.macro HOLD_ON
    JSR      hold_on
.endmacro
.macro HOLD_OFF
    JSR      hold_off
.endmacro
.macro HOLD_RESET
    JSR      hold_reset
.endmacro
; A hook's entry (JSR hold_in): the zone's timeless bit ($5007 bit 6) set when it is not yet (a
; state made without the pack: the reset that sets it never ran), the cycles run before it (JSR
; 6, PHP 3, PHA 3, LDA abs 4, AND # 2, BNE 2, LDA # 2, STA abs 4: 26) given back with a debt.
; Timeless, all of it is free. A and the flags kept.
hold_in:
    PHP
    PHA
    LDA      WIDE_LAYOUT
    AND      #$40
    BNE      :+
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #26
    STA      WIDE_DEBT
:   PLA
    PLP
    RTS
hold_on:
    PHP
    PHA
    LDA      WV_HD
    BNE      :+
    LDA      RNG
    STA      WV_RNG
    LDA      RNG + 1
    STA      WV_RNG + 1
    LDA      RNG + 2
    STA      WV_RNG + 2
:   INC      WV_HD
    LDA      #$01
    STA      WIDE_HOLD
    PLA
    PLP
    RTS
hold_off:
    PHP
    PHA
    DEC      WV_HD
    BNE      :+
    LDA      #$00
    STA      WIDE_HOLD
    JSR      rng_back
:   PLA
    PLP
    RTS
hold_reset:
    PHP
    PHA
    LDA      WV_HD
    BEQ      :+
    JSR      rng_back
:   LDA      #$00
    STA      WV_HD
    STA      WIDE_HOLD
    PLA
    PLP
    RTS
rng_back:
    LDA      WV_RNG
    STA      RNG
    LDA      WV_RNG + 1
    STA      RNG + 1
    LDA      WV_RNG + 2
    STA      RNG + 2
    RTS

; The calls into the code's page 1 (cold code: the records, the moves, the reserve's records):
; the zone shows page 1 at $2800-$2FFF for the call ($500B = $C1, the extension's data kept),
; then page 0 again. Page 1's code calls only itself and the resident 2 KiB, charges nothing
; and runs none of the game's code (no interrupt can be taken there). A, X, Y and the flags as
; the callee leaves them.
p1_in:
    PHA
    LDA      #ZONE_PAGE1
    STA      WIDE_ZONE
    PLA
    RTS
p1_out:
    PHP
    PHA
    LDA      #ZONE_PAGE0
    STA      WIDE_ZONE
    PLA
    PLP
    RTS
.macro P1_STUB name, target
name:
    JSR      p1_in
    JSR      target
    JMP      p1_out
.endmacro
    P1_STUB  p1_handover, handover
    P1_STUB  p1_move_put, move_put
    P1_STUB  p1_evict, evict
    P1_STUB  p1_records_drop, records_drop
    P1_STUB  p1_slotless_capture, slotless_capture
    P1_STUB  p1_slotless_wake, slotless_wake
    P1_STUB  p1_reserve_store, reserve_store
    P1_STUB  p1_record_put, record_put
    P1_STUB  p1_record_keep, record_keep
    P1_STUB  p1_band_limits, band_limits
    P1_STUB  p1_obj_start, obj_start
    P1_STUB  p1_oend_work, oend_work
    P1_STUB  p1_wrap_test, wrap_test
    P1_STUB  p1_camera_keep, camera_keep
    P1_STUB  p1_camera_back, camera_back
    P1_STUB  p1_wide_flip, wide_flip
    P1_STUB  p1_take_pending, take_pending
    P1_STUB  p1_edge_margin, edge_margin
    P1_STUB  p1_free_slots, free_slots

; Is slot X a margin's object? Z clear (A 1) when it is; X and Y kept.
is_mown:
    LDA      WV_MOWN,X
    BEQ      zero_a
    LDA      OBJ_STATE,X
    BEQ      zero_a
    LDA      OBJ_ENTRY,X
    CMP      WV_SENTRY,X
    BNE      zero_a
    LDA      #$01
    RTS
zero_a:                             ; (A 0, Z set)
    LDA      #$00
    RTS

; Is slot X asleep? Z clear when it is.
is_asleep:
    CPX      #ENEMY_FIRST
    BCC      @no
    CPX      #ENEMY_END
    BCS      @no
    LDA      WV_SLEEP,X
    BEQ      @no
    LDA      OBJ_ENTRY,X
    CMP      WV_SENTRY,X
    BNE      @no
    LDA      #$01
    RTS
@no:
    LDA      #$00
    RTS

; The first free enemy slot in X, Z set (Z clear: none).
free_slot:
    LDX      #ENEMY_FIRST
:   LDA      OBJ_STATE,X
    BEQ      @done
    INX
    CPX      #ENEMY_END
    BNE      :-
    TXA                             ; (none: Z clear)
@done:
    RTS

; Carry set when the distance A:WV_LO to the camera is out of [-16, 272).
outside_band:
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO                  ; -16 and up: in
    CMP      #$F0
    BCS      @in
@out:
    SEC
    RTS
@right:
    LDA      WV_LO                  ; below 272: in
    CMP      #$10
    BCS      @out
@in:
    CLC
    RTS

; Carry clear when the distance WV_HI:WV_LO is within the wide view's band (the sprite
; builder's, [-16 - OM, 272 + OM)).
in_wide_view:
    LDA      WV_HI
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      #$F0                   ; left: lo >= $F0 - OM
    SEC
    SBC      WV_OM
    CMP      WV_LO
    BEQ      @in
    BCC      @in
@out:
    SEC
    RTS
@right:
    LDA      WV_OM                  ; right: lo < $10 + OM
    CLC
    ADC      #$10
    CMP      WV_LO
    BEQ      @out
    BCC      @out
@in:
    CLC
    RTS
; Slot X is made a margin's object's: the entry its empty slot holds kept for the original's view.
own_slot:
    LDA      OBJ_ENTRY,X
    STA      WV_OENT,X
    LDA      #$01
    STA      WV_MOWN,X
    RTS

; Slot X of a margin's object freed: the entry the original's empty slot holds put back (while
; the slot still holds the margin's entry), its marks gone. A and the flags kept.
free_own:
    PHP
    PHA
    LDA      WV_MOWN,X
    BEQ      :+
    LDA      OBJ_ENTRY,X
    CMP      WV_SENTRY,X
    BNE      :+
    LDA      WV_OENT,X
    STA      OBJ_ENTRY,X
:   LDA      #$00
    STA      WV_MOWN,X
    PLA
    PLP
    RTS

; OM for object X: 0 for Kuros' item shots (slot 1: $E6E7-$E74D) with kuros_attacks_4_3.
slot_margin:
    LDA      WV_OM
    CPX      #$01
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      WV_OM
    RTS

p1_end_of_resident:

; ---------------------------------------------------------------------------------------------
; The frame's settings (the component margin_enemies; bank 0 $8830, in place of JSR $B700, each
; NMI of a playing frame and of the frames of the level's end and the shops; the JSR stands for
; the game's): the margin asked for again, the objects' margin of this frame, no overclock
; (no_slowdown's hook, later in the frame, asks for its own); then the game's music.

WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_SLOT         = EXT + $203    ; the object the sprite builder draws
WV_OMS          = EXT + $204    ; its margin (0 for Kuros' attacks with kuros_attacks_4_3)
WV_TINT         = EXT + $205    ; its sprites greyed
WV_SAVEX        = EXT + $206    ; the camera across, kept while the spawner runs moved
WV_SAVEXH       = EXT + $207
WV_WIDE         = EXT + $208    ; the spawner's pass: 0 the game's, 1 a margin's
WV_SPRITE       = EXT + $209    ; the emitter's sprite start in the page
WV_LIML         = EXT + $2E0    ; the sprite builder's limits of the band (see wide_band)
WV_LIMR         = EXT + $2E1
WV_LIML1        = EXT + $2E2
WV_LIMR1        = EXT + $2E3
WV_BUILT        = EXT + $2E6    ; the sprite build ran this frame (the late pass follows it)
WV_HASREC       = EXT + $2E7    ; records (reserve, slotless) held: records_drop has work
WV_SA           = EXT + $2E4    ; a hook's A and Y kept
WV_SY           = EXT + $2E5
WV_SX           = EXT + $2E8
WV_PASS2        = EXT + $20B    ; the sprite build's second pass (the margins' objects)
WV_NDEF         = EXT + $20C    ; the margins' objects deferred to it, and their slots (bit 7: an
WV_DEFER        = EXT + $2C0    ; object the original does not have, drawn whole; 30 at most)

wide_frame:
    HOLD_IN
    CR       0
    PHP                             ; the music's registers and flags kept
    STA      WV_SA
    STX      WV_SX
    STY      WV_SY
    HOLD_RESET
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
@om:
    STA      WV_OM
    TAY                             ; the band's limits: the margin's ($F0 - OM, $10 + OM),
    JSR      p1_band_limits            ; then Kuros' item shot's (slot 1, its own margin)
    STA      WV_LIMR
    STY      WV_LIML
    LDX      #$01
    JSR      slot_margin
    TAY
    JSR      p1_band_limits
    STA      WV_LIMR1
    STY      WV_LIML1
    LDA      #$00                   ; no overclock (the hack's time is held, no_slowdown's
    STA      WIDE_OVERCLOCK         ; hook, later in the frame, asks for its own)
    LDA      WV_SA
    LDX      WV_SX
    LDY      WV_SY
    PLP
    JMP      MUSIC

; No slowdown (the component no_slowdown): the NMI's call of bank 2's frame ($8852, in place of
; JSR $BC05, Y = $0F kept; the JSR the game's): nearly a frame more of CPU time (overclock 255).
wide_clock:
    HOLD_IN
    CR       0
    PHA
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    PLA
    JMP      BANK2_CALL

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; The enemy list is one entry at most per cell of 128 x 128 pixels (bank 2: ($9F) the cells,
; ($A1)/($A3) an entry's x and y in its screen, ($A9) its kind, $0700 its made flags). The
; spawner (bank 2 $ED93, each frame) removes the enemies the sprite builder found off the screen
; ($057C), then tests the cells at one edge: on even frames across, the column of cells at
; x = camera - 16 scrolling left ($F024) or camera + 272 scrolling right ($F12A), on odd frames
; the row of cells at the top or the bottom, from camera - 16 to camera + 271 ($EDEF, $EF0C). An
; entry not yet made whose x is past the edge (in its cell) is made in a free slot $13-$1A
; ($F23E). The sprite builder (bank 3 $FA77) keeps an object while its x less the camera's less
; 4 is within [-16, 272), else flags it off the screen.
;
; The hack runs each of the spawner's passes again with the camera moved out by OM (the objects'
; margin) after the game's own, held, and widens the sprite builder's band by OM, the sprites of
; an object in a margin drawn there with their high bytes, after the screen's.

; The sprite builder's band past the screen (bank 3 $FA83, in place of STA $5B and its tests of
; the distance, A its high byte, Y its low byte; the JMP stands for the STA): the game's tests
; charged one by one on the way they take (to $FAA9, drawn, or $FA9B, off the screen, its own
; code then); an object off the original's band but within the margin's (WV_LIML, WV_LIMR,
; worked out once a frame; Kuros' item shot its own) deferred to the late pass, the original's
; off-screen way ($FA9B: LDA #, STA abs,X, RTS) charged.
wide_band:
    HOLD_IN
    CR       0
    STA      R_005B
    STA      WV_SA
    CMP      #$00
    BNE      @nz
    CR       TK_3_FA83_02           ; BEQ $FAA9
    JMP      G_FAA9
@nz:
    CR       2                      ; BEQ
    LDA      WV_SA
    BMI      @neg
    CR       2                      ; BMI
    CR       2                      ; CMP #$01
    CMP      #$01
    BEQ      @one
    CR       TK_3_FA83_08           ; BNE $FA9B
    JMP      G_FA9B
@one:
    CR       2                      ; BNE
    CR       2                      ; CPY #$10
    CPY      #$10
    BCS      :+
    CR       TK_3_FA83_0C           ; BCC $FAA9
    JMP      G_FAA9
:   CR       2                      ; BCC
    CR       TK_3_FA83_0E           ; BCS $FA9B
    CPX      #$01
    BEQ      :+
    CPY      WV_LIMR
    BCC      @margin
    JMP      G_FA9B
:   CPY      WV_LIMR1
    BCC      @margin
    JMP      G_FA9B
@neg:
    CR       TK_3_FA83_04           ; BMI $FAA1
    CR       2                      ; CMP #$FF
    CMP      #$FF
    BEQ      @ff
    CR       TK_3_FA83_20           ; BNE $FA9B
    JMP      G_FA9B
@ff:
    CR       2                      ; BNE
    CR       2                      ; CPY #$F0
    CPY      #$F0
    BCC      :+
    CR       2                      ; BCC, on to $FAA9
@draw:
    JMP      G_FAA9
:   CR       TK_3_FA83_24           ; BCC $FA9B
    CPX      #$01
    BEQ      :+
    CPY      WV_LIML
    BCS      @margin
    JMP      G_FA9B
:   CPY      WV_LIML1
    BCS      @margin
    JMP      G_FA9B
@margin:                            ; in the late pass: drawn (past the wide view, above, it is
    LDA      WV_PASS2               ; flagged off the screen in both passes: an object the original
    BEQ      :+                     ; does not have then goes at the spawner's removal loop)
    JMP      @draw
:                                   ; flagged off the screen as the original flags it ($FA9B),
    JSR      is_extra               ; but for an object the original does not have (kept there:
    BCS      :+                     ; the spawner would remove an enemy of the list)
    LDA      #$01
    STA      R_057C,X
:   TXA
    LDY      WV_NDEF
    STA      WV_DEFER,Y
    INC      WV_NDEF
    CR       2                      ; LDA #
    CST      5                      ; STA abs,X
    CR       6                      ; RTS
    RTS

; The sprite build's start (bank 3 $F9CB, in place of LDA $0A / AND #$01, its BEQ kept; the JMP
; stands for the LDA): the high bytes kept per sprite page, the page's cleared.
wide_spr_start:
    HOLD_IN
    CR       0
    LDA      #1
    STA      WV_BUILT
    LDA      #0
    STA      WV_NDEF
    STA      WV_PASS2
    STA      WV_BASEHI
    STA      WV_NWRAP
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    CR       2                      ; AND #
    LDA      R_000A
    AND      #$01
    JMP      S_3_F9CB + 4

; The sprite build's reads of an object's state (bank 3 $F9D3, $F9E9, $F9F7, $FA0D, in place of
; LDA $04C8,X, its BEQ past the draw kept; the JMP stands for its first 3 cycles): an object the
; original does not have reads as its empty slot (not drawn now) and is drawn after the screen's
; objects, in the late pass, so the screen's take the page's sprites in the original's places.
wide_sd1:
    HOLD_IN
    CR       1
    JSR      sd_read
    JMP      S_3_F9D3 + 3
wide_sd2:
    HOLD_IN
    CR       1
    JSR      sd_read
    JMP      S_3_F9E9 + 3
wide_sd3:
    HOLD_IN
    CR       1
    JSR      sd_read
    JMP      S_3_F9F7 + 3
wide_sd4:
    HOLD_IN
    CR       1
    JSR      sd_read
    JMP      S_3_FA0D + 3
sd_read:
    PHP
    LDA      OBJ_STATE,X
    BEQ      @set
    JSR      is_extra
    BCC      @live
    STY      WV_SY3
    LDY      WV_NDEF
    TXA
    ORA      #$80
    STA      WV_DEFER,Y
    INC      WV_NDEF
    LDY      WV_SY3
    LDA      #$00
    BEQ      @set
@live:
    LDA      OBJ_STATE,X
@set:
    STA      WV_RA
    PLP
    LDA      WV_RA
    RTS

; An object's sprites. The game has three paths by the high byte of the object's x on the screen
; ($5B: 0 on it, $FF or 1 across an edge), each twice (flipped: $FC27). X is the object, Y its
; first sprite's place in the page, ($64),Y its sprites (tile, y, x, attributes), $46 its y on
; the screen, $5B:$44 its x, $92 the attributes' bits.
;
; An object across an edge (bank 3 $FB23, $FB26, $FC0F, $FC12, in place of the JMPs to the
; game's paths, each JMP the game's): with no objects' margin, those paths. With one, the game's
; own path first, timed (its RTS back here), then the game's own path for an object on the
; screen ($FB3F, flipped $FC2D) held, from the same first sprite, with the object's high byte
; kept aside (WV_BASEHI): the sprites take it, written at the object's end (`wide_oend`, at the
; paths' STY $68 / RTS), but for the ones whose x crosses into the next 256 ($FB7D, $FC6E: the
; high byte one on or one back, kept in WV_WRAPI/WV_WRAPH). A sprite past the wide view keeps
; its place (off the picture).
WV_BASEHI       = EXT + $20D    ; the object's high byte (0: an object on the screen)
WV_NWRAP        = EXT + $20E    ; the sprites crossing a 256 boundary, and their high bytes
WV_END          = EXT + $20F
WRAP_MAX        = 16
WV_WRAPI        = EXT + $2A0    ; ($32A0-$32AF)
WV_WRAPH        = EXT + $2B0    ; ($32B0-$32BF)
WV_SPR0         = EXT + $2EF    ; the object's first sprite, for the held pass
wide_emit_nl:
    HOLD_IN
    CR       0
    LDA      WV_OM
    BNE      :+
    JMP      G_FB87
:   STY      WV_SPR0
    JSR      G_FB87
    JMP      emit_n
wide_emit_nr:
    HOLD_IN
    CR       0
    LDA      WV_OM
    BNE      :+
    JMP      G_FBCB
:   STY      WV_SPR0
    JSR      G_FBCB
emit_n:
    LDY      WV_SPR0
    HOLD_ON
    JSR      p1_obj_start
    JSR      G_FB3F
    HOLD_OFF
    RTS
wide_emit_fl:
    HOLD_IN
    CR       0
    LDA      WV_OM
    BNE      :+
    JMP      G_FC78
:   STY      WV_SPR0
    JSR      G_FC78
    JMP      emit_f
wide_emit_fr:
    HOLD_IN
    CR       0
    LDA      WV_OM
    BNE      :+
    JMP      G_FCBF
:   STY      WV_SPR0
    JSR      G_FCBF
emit_f:
    LDY      WV_SPR0
    HOLD_ON
    JSR      p1_obj_start
    JSR      G_FC2D
    HOLD_OFF
    RTS

; The first loop's last store of a sprite (bank 3 $FB61, in place of STA $01FF,Y; the JMP stands
; for its first 3 cycles): the store, and the page's last sprite (INY wraps, the loop ends at
; $FB67 STY $68 / RTS, the game's) ends the object here: its sprites' high bytes.
wide_ostore:
    HOLD_IN
    CP       1
    CW       1
    STA      R_01FF,Y
    CPY      #$FF
    BNE      :+
    STY      WV_SY4
    LDA      #$00
    STA      WV_END
    JSR      p1_oend_work
    LDY      WV_SY4
:   JMP      S_3_FB61 + 3

; The end of an object's sprites (bank 3 $FB74, $FB84, flipped $FC58, $FC65, $FC75, in place of
; STY $68 / RTS; the JMP stands for the STY): for an object across an edge, its sprites' high
; bytes (and the tint), then the crossing ones'. The RTS charged.
wide_oend:
    HOLD_IN
    CR       0
    CR       6                      ; RTS
    STY      R_0068
    STY      WV_END
    JSR      p1_oend_work
    LDY      R_0068
    RTS
; A sprite whose x crosses into the next 256 (bank 3 $FB7D normal, $FC6E flipped, in place of
; STA $01FE,Y after the game's LDA #$F8; the JMP stands for its first 3 cycles; Y at its x
; offset): its x again (the offset and $44), its high byte the object's one on or one back (by
; the offset's sign); drawn when it is on the screen or within the margin, else hidden as the
; game hides it. The store's last cycles charged.
wide_wrap_n:
    HOLD_IN
    CP       1
    CW       1
    STX      WV_SLOT
    LDX      WV_OM
    BEQ      @hide
    LDA      (R_0064),Y
    CLC
    ADC      R_0044
    STA      WV_LO
    LDX      #$01                   ; the side: the offset's sign (positive: right)
    LDA      (R_0064),Y
    BPL      :+
    LDX      #$FF
:   TXA
    CLC
    ADC      WV_BASEHI
    STA      WV_HI
    JSR      p1_wrap_test
    BCS      @hide
    LDX      WV_SLOT
    LDA      WV_LO
    STA      R_0201,Y
    INY
    LDA      (R_0064),Y
    ORA      R_0092
    STA      R_01FF,Y
    DEY
    JMP      S_3_FB7D + 3
@hide:
    JSR      wrap_hide
    JMP      S_3_FB7D + 3

wide_wrap_f:
    HOLD_IN
    CP       1
    CW       1
    STX      WV_SLOT
    LDX      WV_OM
    BEQ      @hide
    LDA      #$00                   ; (flipped: the offset less)
    SEC
    SBC      (R_0064),Y
    CLC
    ADC      R_0044
    STA      WV_LO
    LDX      #$01                   ; the side: the offset's sign less (positive: left)
    LDA      (R_0064),Y
    BMI      :+
    LDX      #$FF
:   TXA
    CLC
    ADC      WV_BASEHI
    STA      WV_HI
    JSR      p1_wrap_test
    BCS      @hide
    LDX      WV_SLOT
    LDA      WV_LO
    STA      R_0201,Y
    INY
    LDA      (R_0064),Y
    EOR      R_0092
    STA      R_01FF,Y
    DEY
    JMP      S_3_FC6E + 3
@hide:
    JSR      wrap_hide
    JMP      S_3_FC6E + 3

wrap_hide:                          ; the game's store
    LDX      WV_SLOT
    LDA      #$F8
    STA      R_01FE,Y
    RTS

; The spawner's pass across (bank 2 $EDC6, in place of LDA $42 / BEQ $EDD4 / JMP $F024, $EDD4
; JMP $F12A; the JMP stands for the LDA): the game's pass, its dispatch charged (BEQ and JMP: the
; pass's own RTS returns here as it returned to the spawner's caller); then, with an objects'
; margin, the edge's column with the camera moved out by OM (right: +OM; left: -OM), held: the
; game's own pass first, as in the original, the margin's after it.
wide_hspawn:
    HOLD_IN
    CR       0
    JSR      p1_take_pending
    LDA      R_0042
    BEQ      @right
    CR       2                      ; BEQ
    CR       3                      ; JMP $F024
    JSR      G_F024
    JMP      @margin
@right:
    CR       TK_2_EDC6_02           ; BEQ $EDD4
    CR       3                      ; JMP $F12A
    JSR      G_F12A
@margin:
    JSR      p1_move_put
    LDA      WV_OM
    BEQ      @done
    HOLD_ON
    JSR      p1_wide_flip
    JSR      p1_camera_keep
    LDA      R_0042
    BNE      @left
    LDA      CAMERA_X
    CLC
    ADC      WV_OM
    STA      CAMERA_X
    BCC      :+
    INC      CAMERA_X_HIGH
:   JSR      G_F12A
    JMP      @back
@left:
    LDA      CAMERA_X
    SEC
    SBC      WV_OM
    STA      CAMERA_X
    BCS      :+
    DEC      CAMERA_X_HIGH
:   JSR      G_F024
@back:
    JSR      p1_camera_back
    JSR      p1_wide_flip
    HOLD_OFF
@done:
    RTS

; The spawner's pass down or up (bank 2 $EDCD, in place of LDA $43 / BEQ $EDEF / JMP $EF0C; the
; JMP stands for the LDA): the game's pass, its dispatch charged; then, with an objects' margin,
; held, the edge's row with the camera moved by -OM (at 0 at least) and by +OM (at the level's
; last camera, its width less a screen, at most), which together cover the wide view.
wide_vspawn:
    HOLD_IN
    CR       0
    JSR      p1_take_pending
    LDA      R_0043
    BEQ      @up
    CR       2                      ; BEQ
    CR       3                      ; JMP $EF0C
    JSR      G_EF0C
    JMP      @margin
@up:
    CR       TK_2_EDCD_02           ; BEQ $EDEF
    JSR      G_EDEF
@margin:
    JSR      p1_move_put
    LDA      WV_OM
    BEQ      @done
    HOLD_ON
    JSR      p1_wide_flip
    JSR      p1_camera_keep
    LDA      CAMERA_X               ; -OM, not below 0
    SEC
    SBC      WV_OM
    STA      CAMERA_X
    LDA      CAMERA_X_HIGH
    SBC      #$00
    STA      CAMERA_X_HIGH
    BCS      :+
    LDA      #$00
    STA      CAMERA_X
    STA      CAMERA_X_HIGH
:   JSR      vspawn_game
    JSR      p1_camera_back
    LDA      #$01
    STA      WV_WIDE
    LDA      CAMERA_X               ; +OM, not past the last camera ($3E screens)
    CLC
    ADC      WV_OM
    STA      CAMERA_X
    LDA      CAMERA_X_HIGH
    ADC      #$00
    STA      CAMERA_X_HIGH
    CMP      WIDTH
    BCC      :+
    LDA      WIDTH
    STA      CAMERA_X_HIGH
    LDA      #$00
    STA      CAMERA_X
:   JSR      vspawn_game
    JSR      p1_camera_back
    JSR      p1_wide_flip
    HOLD_OFF
@done:
    RTS
vspawn_game:
    LDA      R_0043
    BEQ      :+
    JMP      G_EF0C
:   JMP      G_EDEF

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An enemy of the list made out of
; the game's band ([-16, 272) of the camera, where the original makes them) waits, its handler
; not run, until it reaches that band; its sprites greyed with the tint. It is kept by its list
; entry: a slot the game reuses for something else is never asleep.

WV_SLEEP        = EXT + $210    ; per slot ($13-$1A at $3223-$322A): 1 asleep
WV_SENTRY       = EXT + $230    ; per slot: its list entry
WV_SSTATE       = EXT + $250    ; per slot: its state while asleep (0: not seen yet)

; The margins' own objects. A margin's pass makes its entries into the slots the game leaves
; free, and the game never sees them: their made flags are kept apart (WV_MFLAG, shown in $0700
; for the margins' passes alone), their slots read free to the game's search for a free slot
; (wide_free) and as the original's empty slot in its per-object loops (is_extra), the entry
; the original's empty slot still holds kept (WV_OENT) for the loops that read it. When the
; game's own pass makes such an entry, on the frame the original makes it, it is the game's: an
; asleep one (it never ran) is dropped for the game's own make, an awake one is moved into the
; slot the game made it in once the pass is done (WV_MVD, record 7). A margin's object in the
; slot the game's make takes moves to a free one (record 6), or goes when none is free.
MADE            = R_0700
MADE_BIT        = R_00AD
WV_MOWN         = EXT + $5C0    ; per slot: 1 a margin's object ($35D3-$35DA)
WV_MFLAG        = EXT + $600    ; per entry: the margins' made flag ($AD's bit), $3600-$36FF
WV_MVD          = EXT + $2F9    ; the slot + 1 an awake margin's object goes into (0: none)
WV_HX           = EXT + $2FA
WV_HY           = EXT + $2FB

; The search for a free enemy slot (bank 2 $F240, in place of LDA $04C8,X, its BEQ kept; the JMP
; stands for its first 3 cycles): a margin's object reads free to the game's passes; the
; margins' passes see it.
wide_free:
    HOLD_IN
    CR       1
    PHP
    LDA      WV_WIDE
    BNE      @raw
    JSR      is_mown
    BEQ      @raw
    LDA      #$00
    BEQ      @set
@raw:
    LDA      OBJ_STATE,X
@set:
    STA      WV_RA
    PLP
    LDA      WV_RA
    JMP      S_2_F240 + 3

; The make of an entry (bank 2 $F24B, in place of LDA $0700,Y / ORA $AD; the JMP stands for the
; LDA's first 3 cycles; X the slot, Y the entry, $CB the x's high byte, ($A1),Y its low byte). A
; margin's pass: an entry past the wide view is not made (a cell is 128 pixels), the reserve may
; keep it waiting; its made flag the margins' (wide_flip takes it out of $0700 after their
; passes), asleep out of the game's band with margin_freeze on. The game's pass: the entry and
; the slot the game's. An entry not made returns from the make ($F23E) at once.
wide_made:
    HOLD_IN
    LDA      WV_OM                  ; the fast way: no objects' margin
    BEQ      @done
    LDA      WV_WIDE
    BEQ      @game
    LDA      (R_00A1),Y             ; its x less the camera's (a margin's pass moves it)
    SEC
    SBC      WV_SAVEX
    STA      WV_LO
    LDA      R_00CB
    SBC      WV_SAVEXH
    STA      WV_HI
    JSR      in_wide_view
    BCC      :+
    RTS
:   JSR      reserve_gate           ; a margin's spawn may wait (the make left)
    BCC      :+
    RTS
:   JSR      own_slot
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_SSTATE,X
    TYA
    STA      WV_SENTRY,X
    LDA      MADE_BIT
    STA      WV_MFLAG,Y
    STA      WV_HASREC
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_HI
    JSR      outside_band
    BCC      @done
    LDA      #$01
    STA      WV_SLEEP,X
    BNE      @done
@game:
    JSR      p1_handover
    JSR      is_mown
    BEQ      :+
    JSR      p1_evict
:   LDA      #$00
    STA      WV_MOWN,X
    STA      WV_SLEEP,X
@done:
    CR       1                      ; LDA abs,Y
    CR       3                      ; ORA zp
    LDA      R_0700,Y
    ORA      R_00AD
    JMP      S_2_F24B + 5

; The objects the original does not have: the margins' own objects (is_mown: slots $13-$1A, made
; by a margin's pass, or an enemy the game removed in a margin and the margin kept), Kuros'
; item shot past the screen's edge (slot 1, with kuros_attacks_4_3 off), and the objects those
; make (an enemy's shot, its drop: marked WV_XTRA when a held handler makes them, as long as
; they live). Their iterations of the game's per-object loops run held, and each loop charges
; what the original's empty slot costs there. With an objects' margin of 0 there are none. C set
; for slot X; X and Y kept.
WV_XTRA         = EXT + $580    ; per slot: made by a held handler ($3580-$359D)
WV_OCC          = EXT + $5A0    ; per slot: alive before a handler ran ($35A0-$35BD)
WV_HELDX        = EXT + $2F2    ; the object loop's held slot + 1 (0: none)
WV_CHELD        = EXT + $2F3    ; Kuros' collision loop's slot is held
WV_SA2          = EXT + $2F4
WV_SX2          = EXT + $2F5
is_extra:
    LDA      WV_OM
    BEQ      @no
    LDA      OBJ_STATE,X
    BEQ      @no
    CPX      #$01
    BEQ      @band
    CPX      #ENEMY_FIRST
    BCC      @made
    CPX      #ENEMY_END
    BCS      @made
    JSR      is_mown
    BEQ      @no
    SEC
    RTS
@band:
    JSR      slot_margin            ; slot 1 with kuros_attacks_4_3: the game's band, none
    BEQ      @no
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    JMP      outside_band
@made:
    LDA      WV_XTRA,X
    BEQ      @no
    SEC
    RTS
@no:
    CLC
    RTS

; The original's view of slot X's state (A, N and Z as a load's, C and V kept): 0 for an object
; it does not have. sread_y: slot Y.
sread_x:
    PHP
    LDA      OBJ_STATE,X
    BEQ      :+
    JSR      is_extra
    LDA      OBJ_STATE,X
    BCC      :+
    LDA      #$00
:   STA      WV_RA
    PLP
    LDA      WV_RA
    RTS
sread_y:
    STX      WV_RX
    PHP
    TYA
    TAX
    LDA      OBJ_STATE,X
    BEQ      :+
    JSR      is_extra
    LDA      OBJ_STATE,X
    BCC      :+
    LDA      #$00
:   STA      WV_RA
    LDX      WV_RX
    PLP
    LDA      WV_RA
    RTS
; The original's view of slot X's entry (A): the one its empty slot still holds for a margin's
; object. X and Y kept.
entry_x:
    JSR      is_mown
    BEQ      :+
    LDA      WV_OENT,X
    RTS
:   LDA      OBJ_ENTRY,X
    RTS

; The game's loops over the enemy slots (each in place of the slot's read; the JMP stands for its
; first 3 cycles, the rest charged): a search for a kind (bank 0 $8D07 LDA $04C8,Y, $CD21
; LDA $04C8,Y, $E05C LDA $04C8,X), a search for an entry's slot ($B7E3 CMP $0522,X, $BB72
; CMP $0522,Y), the made flags' clear of the slots' entries ($EB3E LDX $0522,Y): the original's
; slot.
wide_l8d07:
    HOLD_IN
    CR       1
    JSR      sread_y
    JMP      S_0_8D07 + 3
wide_lcd21:
    HOLD_IN
    CR       1
    JSR      sread_y
    JMP      S_0_CD21 + 3
wide_le05c:
    HOLD_IN
    CR       1
    JSR      sread_x
    JMP      S_0_E05C + 3
wide_lb7e3:
    HOLD_IN
    CR       1
    STA      WV_SA2
    JSR      entry_x
    STA      WV_RB
    LDA      WV_SA2
    CMP      WV_RB
    JMP      S_0_B7E3 + 3
wide_lbb72:
    HOLD_IN
    CR       1
    STA      WV_SA2
    STX      WV_RX
    TYA
    TAX
    JSR      entry_x
    STA      WV_RB
    LDX      WV_RX
    LDA      WV_SA2
    CMP      WV_RB
    JMP      S_0_BB72 + 3
wide_leb3e:
    HOLD_IN
    CR       1
    TYA
    TAX
    JSR      entry_x
    TAX
    JMP      S_0_EB3E + 3

; The searches for a free slot among the game's own objects' (bank 0 $8CB0 LDA $04C8,Y slots
; 6-8, $8CBC Y $0D-$12, $8E38 LDA $04C8,X 6-8, $8EAC X 3-5, $A9D7 Y 9-$0B, $E135 X 9-$0B): an
; object the original does not have (a held handler's shot, WV_XTRA) reads free there, and goes
; (its slot the game's make's, as in the original); the scans for a kind ($8DD6 Y, $AAF0 X, $CC5D
; Y, $E145 X) read it as the original's empty slot. Each in place of the read; the JMP stands for
; its first 3 cycles.
stake_x:
    PHP
    LDA      OBJ_STATE,X
    BEQ      :+
    JSR      is_extra
    LDA      OBJ_STATE,X
    BCC      :+
    LDA      #$00
    STA      OBJ_STATE,X
    STA      WV_XTRA,X
:   STA      WV_RA
    PLP
    LDA      WV_RA
    RTS
stake_y:
    STX      WV_RX
    PHP
    TYA
    TAX
    LDA      OBJ_STATE,X
    BEQ      :+
    JSR      is_extra
    LDA      OBJ_STATE,X
    BCC      :+
    LDA      #$00
    STA      OBJ_STATE,X
    STA      WV_XTRA,X
:   STA      WV_RA
    LDX      WV_RX
    PLP
    LDA      WV_RA
    RTS
.macro LOW_READ name, helper, site
name:
    HOLD_IN
    CR       1
    JSR      helper
    JMP      site + 3
.endmacro
    LOW_READ wide_l8cb0, stake_y, S_0_8CB0
    LOW_READ wide_l8cbc, stake_y, S_0_8CBC
    LOW_READ wide_l8e38, stake_x, S_0_8E38
    LOW_READ wide_l8eac, stake_x, S_0_8EAC
    LOW_READ wide_la9d7, stake_y, S_0_A9D7
    LOW_READ wide_le135, stake_x, S_0_E135
    LOW_READ wide_l8dd6, sread_y, S_0_8DD6
    LOW_READ wide_laaf0, sread_x, S_0_AAF0
    LOW_READ wide_lcc5d, sread_y, S_0_CC5D
    LOW_READ wide_le145, sread_x, S_0_E145

; The object loop's slot (bank 0 $8A00, in place of LDA $04C8,X / BEQ $8A23; the JMP stands for
; the LDA's first 3 cycles): an empty slot and a live one as the game's; an object the original
; does not have, with the loop's way to its handler (no $7B freeze, $0450 not negative), charged
; as the original's empty slot and held from here to its handler's end (wide_ai, ai_back).
WV_SY0          = EXT + $2F7
wide_slot:
    HOLD_IN
    STY      WV_SY0
    CR       1                      ; LDA abs,X
    LDA      OBJ_STATE,X
    BNE      @live
    STA      WV_XTRA,X              ; the slot freed: its marks gone
    JSR      free_own
    CR       TK_0_8A00_03           ; BEQ $8A23
    LDY      WV_SY0
    LDA      #$00
    JMP      G_8A23
@live:
    JSR      is_extra
    BCC      @game
    LDA      OBJ_STATE,X            ; the loop's way to the handler: its table's high byte
    ASL      A                      ; negative ($8A11), or no $7B freeze and $0450 not negative
    TAY
    LDA      G_8A73,Y
    BMI      @held
    LDA      R_007B
    BNE      @skip
    LDA      R_0450,X
    BMI      @game                  ; ($8A29, the handler's delay: the game's way)
@held:
    CR       TK_0_8A00_03           ; the original's empty slot: BEQ $8A23
    LDY      WV_SY0
    TXA
    CLC
    ADC      #$01
    STA      WV_HELDX
    HOLD_ON
    LDA      OBJ_STATE,X
    JMP      S_0_8A00 + 5
@skip:                              ; $7B: no handler this frame, as the original's empty slot
    CR       TK_0_8A00_03
    LDY      WV_SY0
    LDA      #$00
    JMP      G_8A23
@game:
    CR       2                      ; BEQ
    LDY      WV_SY0
    LDA      OBJ_STATE,X
    JMP      S_0_8A00 + 5

; The object loop's call of a handler (bank 0 $8A20, in place of JSR $8A40, X the slot; A, Y and
; the flags kept for the handler; the JSR stands for the game's): not run while asleep (it never
; wakes by itself: the game's make of its entry takes its place, handover; a hit or a take
; changes its state and wakes it). With an objects' margin the handler's RTS comes back here (its
; return address on the stack swapped, the stack as deep as the game's, the RTS timed as the
; game's), the objects it made marked (WV_XTRA) when it ran held, and on to the loop ($8A23). A
; held slot (wide_slot) runs all of it held.
WV_SLOT2        = EXT + $2E9
WV_RETL         = EXT + $2EA    ; the loop's return address (less 1), while a handler runs
WV_RETH         = EXT + $2EB
WV_SP           = EXT + $2EC    ; ai_back's flags
wide_ai:
    HOLD_IN
    CR       0
    PHP
    STA      WV_SA
    STY      WV_SY
    TXA
    CLC
    ADC      #$01
    CMP      WV_HELDX
    BEQ      :+
    HOLD_RESET                      ; not a held slot: no hold
    LDA      #$00
    STA      WV_HELDX
:   LDA      WV_SLEEP,X             ; the fast way: not marked
    BNE      @marked
@go:
    LDA      WV_OM
    BEQ      @run
    LDY      #$1D                   ; the slots alive before the handler
:   LDA      OBJ_STATE,Y
    STA      WV_OCC,Y
    DEY
    BNE      :-
    STX      WV_SLOT2               ; the handler's RTS back to ai_back
    TSX
    LDA      $0102,X                ; (PHP's byte at $0101,X, the return address above it)
    STA      WV_RETL
    LDA      $0103,X
    STA      WV_RETH
    LDA      #<(ai_back - 1)
    STA      $0102,X
    LDA      #>(ai_back - 1)
    STA      $0103,X
    LDX      WV_SLOT2
@run:
    LDA      WV_SA
    LDY      WV_SY
    PLP
    JMP      G_8A40
@marked:
    LDA      WIDE_OPTIONS           ; margin_enemies off (its hooks gone): nothing asleep
    AND      #OPT_ENEMIES
    BEQ      @wake
    LDA      WV_OM                  ; no objects' margin: nothing asleep
    BEQ      @wake
    JSR      is_asleep
    BEQ      @go
    LDA      WV_SSTATE,X            ; its state when it fell asleep: another (hit, taken) wakes it
    BNE      :+
    LDA      OBJ_STATE,X
    STA      WV_SSTATE,X
:   CMP      OBJ_STATE,X
    BEQ      @sleep
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      @go
@sleep:
    JSR      p1_slotless_capture    ; a slotless sleeper: kept as a picture, its slot freed
    LDA      WV_HELDX               ; (held: back to $8A23 on the original's empty slot's time)
    BEQ      :+
    HOLD_OFF
    LDA      #$00
    STA      WV_HELDX
:   PLP
    RTS
ai_back:                            ; the handler done: A and the flags as it left them
    STA      WV_SA
    PHP
    PLA
    STA      WV_SP
    LDA      WV_HELDX
    BEQ      :+
    HOLD_OFF
:   STX      WV_SLOT2
    LDX      #$1D                   ; the objects it made (not the list's slots): marked when it
@new:                               ; ran held, unmarked else; a freed slot unmarked
    CPX      #ENEMY_FIRST
    BCC      :+
    CPX      #ENEMY_END
    BCC      @next
:   LDA      OBJ_STATE,X
    BEQ      @clear
    LDA      WV_OCC,X
    BNE      @next
    LDA      WV_HELDX
    BEQ      @clear
    LDA      #$01
    STA      WV_XTRA,X
    BNE      @next
@clear:
    LDA      #$00
    STA      WV_XTRA,X
@next:
    DEX
    BNE      @new
    LDX      WV_SLOT2
    LDA      #$00
    STA      WV_HELDX
    LDA      WV_RETH
    PHA
    LDA      WV_RETL
    PHA
    LDA      WV_SP
    PHA
    LDA      WV_SA
    PLP
    RTS

; Kuros' collision loop's slot (bank 0 $D71C, in place of LDY $04C8,X / BEQ $D758, which goes on
; with JMP $D7F9; the JMP stands for the LDY's first 3 cycles): an empty slot and a live one as
; the game's; an object the original does not have tested held, charged as an empty slot, to the
; loop's next slot (wide_cnext) or its end (wide_cend).
wide_coll:
    HOLD_IN
    CR       1                      ; LDY abs,X
    LDY      OBJ_STATE,X
    BNE      @live
    CR       TK_0_D71C_03           ; BEQ $D758
    CR       3                      ; JMP $D7F9
    JMP      G_D7F9
@live:
    JSR      is_extra
    BCC      @game
    CR       TK_0_D71C_03           ; the original's empty slot
    CR       3
    LDA      #$01
    STA      WV_CHELD
    HOLD_ON
    LDY      OBJ_STATE,X
    JMP      S_0_D71C + 5
@game:
    CR       2                      ; BEQ
    LDY      OBJ_STATE,X
    JMP      S_0_D71C + 5

; Its next slot (bank 0 $D7FE, in place of JMP $D71C, after INX / CPX #$1E / BEQ $D801; the JMP
; the game's) and its end ($D801, in place of JMP $CA58): a held slot's hold ended, the INX, the
; CPX, the BEQ and the JMP it ran held charged. A and the flags kept.
wide_cnext:
    HOLD_IN
    PHP
    STA      WV_SA2
    LDA      WV_CHELD
    BEQ      :+
    LDA      #$00
    STA      WV_CHELD
    HOLD_OFF
    CR       2                      ; INX
    CR       2                      ; CPX #
    CR       2                      ; BEQ
    CR       3                      ; JMP
    JMP      :++
:   CR       0
:   LDA      WV_SA2
    PLP
    JMP      T_0_D7FE
wide_cend:
    HOLD_IN
    PHP
    STA      WV_SA2
    LDA      WV_CHELD
    BEQ      :+
    LDA      #$00
    STA      WV_CHELD
    HOLD_OFF
    CR       2                      ; INX
    CR       2                      ; CPX #
    CR       TK_0_D7FE_FE           ; BEQ $D801
    CR       3                      ; JMP
    JMP      :++
:   CR       0
:   LDA      WV_SA2
    PLP
    JMP      T_0_D801

; The spawner's removal loop (bank 2 $ED9B, in place of LDA $04C8,Y / BEQ $EDB7, Y the slot; the
; JMP stands for the LDA's first 3 cycles): an empty slot and a live one as the game's. A
; margin's object is the original's empty slot; one flagged off the screen (past the wide view)
; goes, in the zone, its entry the margins' no more. An enemy of the game's flagged in a margin
; goes as the original's (its made flag cleared), and then stays there as a margin's object
; (take_pending, at the next slot or the pass across or down), awake.
WV_TKY          = EXT + $2FC    ; the enemy kept in its margin: its slot + 1 (0: none)
WV_TKST         = EXT + $2FD    ; its state
wide_rm:
    HOLD_IN
    STX      WV_SX2
    JSR      p1_take_pending
    CR       1                      ; LDA abs,Y
    LDA      OBJ_STATE,Y
    BEQ      @empty
    TYA
    TAX
    JSR      is_extra
    BCC      @game
    LDA      R_057C,X
    BEQ      @empty
    JSR      free_own               ; past the wide view: gone
    LDA      #$00
    STA      OBJ_STATE,X
    LDY      WV_SENTRY,X
    STA      WV_MFLAG,Y
    TXA
    TAY
@empty:
    LDX      WV_SX2
    CR       TK_2_ED9B_03           ; BEQ $EDB7
    LDA      #$00
    JMP      G_EDB7
@game:
    LDA      WV_OM                  ; the game's, going in a margin: kept there
    BEQ      :+
    LDA      R_057C,X
    BEQ      :+
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    JSR      outside_band
    BCC      :+
    JSR      in_wide_view
    BCS      :+
    INX
    STX      WV_TKY
    LDA      OBJ_STATE,Y
    STA      WV_TKST
:   LDX      WV_SX2
    CR       2                      ; BEQ
    LDA      OBJ_STATE,Y
    JMP      S_2_ED9B + 5

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The game's generator (bank 0 $A5E1, from the handlers of a
; level's flying things: $A410-$A41D by $0629, $8F40, $AB04) makes an object at the screen's
; edge rather than from the list: 24 pixels past the right edge (camera + 280, $A667) or the left
; one (camera - 24, $A67A), or at the top or the bottom edge at a random x across the screen
; (camera + $04, $A60D). With the option, those are made OM further out (16-bit), at the wide
; view's edge: across, the right edge + OM or the left one - OM; at the top or the bottom, the x
; across the wide view; their slots are the generators' own, as many as in the original.

; The right edge (bank 0 $A667, in place of LDA $49 / CLC / ADC #$18; the JMP stands for the
; LDA): A the low byte of camera + 280 + E, the carry for the game's LDA $4A / ADC #$01.
wide_gen_r:
    HOLD_IN
    CR       0
    CR       2                      ; CLC
    CR       2                      ; ADC #
    JSR      p1_edge_margin
    CLC
    ADC      #$18
    CLC
    ADC      CAMERA_X
    JMP      S_0_A667 + 5

; The left edge (bank 0 $A67A, in place of LDA $49 / SEC / SBC #$18): camera - 24 - E, the
; carry for the game's LDA $4A / SBC #$00 (below 0: nothing, as the game's BMI).
wide_gen_l:
    HOLD_IN
    CR       0
    CR       2                      ; SEC
    CR       2                      ; SBC #
    JSR      p1_edge_margin
    CLC
    ADC      #$18
    STA      WV_LO
    LDA      CAMERA_X
    SEC
    SBC      WV_LO
    JMP      S_0_A67A + 5

; The top or bottom edge's x (bank 0 $A60D, in place of LDA $49 / CLC / ADC $04 /
; STA $03BA,X / LDA $4A / ADC #$00 / STA $048C,X): camera + $04, with E camera - E + $04, and
; + 2E more for half the draws ($05 bit 7): the wide view across. The game's instructions
; charged one by one.
wide_gen_v:
    HOLD_IN
    CR       0
    CR       2                      ; CLC
    CR       3                      ; ADC zp
    CST      5                      ; STA abs,X
    CR       3                      ; LDA zp
    CR       2                      ; ADC #
    CST      5                      ; STA abs,X
    JSR      p1_edge_margin
    STA      WV_LO
    LDA      #$00
    STA      WV_HI
    LDA      WV_LO
    BEQ      @add
    BIT      R_0005
    BMI      @add                   ; + E
    LDA      #$00                   ; - E
    SEC
    SBC      WV_LO
    STA      WV_LO
    LDA      #$FF
    STA      WV_HI
@add:
    LDA      CAMERA_X
    CLC
    ADC      R_0004
    STA      OBJ_X,X
    LDA      CAMERA_X_HIGH
    ADC      #$00
    STA      OBJ_XHI,X
    LDA      OBJ_X,X
    CLC
    ADC      WV_LO
    STA      OBJ_X,X
    LDA      OBJ_XHI,X
    ADC      WV_HI
    STA      OBJ_XHI,X
    JMP      S_0_A60D + 15

; The band of the objects the game makes itself, across (bank 0 $CFF8, in place of
; LDA $048C,X / SBC $4A and its tests of the distance, $5B its low byte; the JMP stands for the
; LDA's first 3 cycles; CFCF's caller removes an object out of it, $ABD8/$A3DC): [-128, 384) of
; the camera, widened by E on each side with margin_edge_spawns, so a generator's object made E
; further out keeps the game's 104 pixels of slack. The game's tests charged one by one on the
; way they take; on to $D011 (kept) or $D014 (far).
wide_cfcf:
    HOLD_IN
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_SA
    CR       1                      ; LDA abs,X
    CR       3                      ; SBC zp
    BNE      @nz
    CR       TK_0_CFF8_05           ; BEQ $D011
    JMP      G_D011
@nz:
    CR       2                      ; BEQ
    CR       2                      ; CMP #$01
    CMP      #$01
    BNE      @n1
    CR       TK_0_CFF8_09           ; BEQ $D00D
    CR       3                      ; LDA zp
    LDA      R_005B
    BMI      :+
    CR       2                      ; BMI, on to $D011: kept
    JMP      G_D011
:   CR       TK_0_CFF8_17           ; BMI $D014: far, the right one widened
    JSR      p1_edge_margin
    BMI      @keep
    CLC
    ADC      #$80
    STA      WV_HI
    LDA      R_005B
    CMP      WV_HI
    BCC      @keep
    JMP      G_D014
@n1:
    CR       2                      ; BEQ
    CR       2                      ; CMP #$FF
    CMP      #$FF
    BEQ      :+
    CR       TK_0_CFF8_0D           ; BNE $D014
    JMP      G_D014
:   CR       2                      ; BNE
    CR       3                      ; LDA zp
    LDA      R_005B
    BPL      :+
    CR       2                      ; BPL
    CR       TK_0_CFF8_13           ; BMI $D011: kept
    JMP      G_D011
:   CR       TK_0_CFF8_11           ; BPL $D014: far, the left one widened
    JSR      p1_edge_margin
    BMI      @keep
    STA      WV_LO
    LDA      #$80
    SEC
    SBC      WV_LO
    STA      WV_HI
    LDA      R_005B
    CMP      WV_HI
    BCS      @keep
    JMP      G_D014
@keep:
    JMP      G_D011

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve) and the slotless sleepers (margin_freeze_slotless).
;
; The reserve: a spawn of a margin's pass leaves RES_KEEP of the eight enemy slots free for the
; game's own spawns; when it cannot, its entry waits as a record (the entry, its x's and y's
; high bytes), tried again each frame while it stays in a margin, made as soon as the slots
; allow it. An entry that reaches the game's band is the game's: it makes it when its edge
; crosses it, as in the original.
;
; The slotless sleepers: an asleep enemy gives its slot back. At its first asleep frame the
; bytes the make wrote are kept in a record and the slot freed; each frame the sprite build draws
; the records through the game's own draw ($FA56) in a free slot lent for the draw alone; one
; past the wide view is dropped as the game drops an enemy (its made flag cleared); one the game
; makes is the game's (handover). Records are dropped the same way when play stops (a death, a
; door, the level's end) or the camera jumps.

.ifndef RES_KEEP
RES_KEEP        = 2             ; (a test build sets 8: every margin spawn waits)
.endif
RES_SIZE        = 8
WV_REID         = EXT + $270    ; the reserve's records: the entry + 1 (0: free),
WV_REXH         = EXT + $278    ; the x's and y's high bytes
WV_REYH         = EXT + $280
WV_LASTX        = EXT + $288    ; the camera of the last frame (a jump drops the records)
WV_LASTXH       = EXT + $289
WV_LEVEL        = EXT + $28A    ; the level of the records
WV_RIX          = EXT + $28B    ; the record being handled
WV_SAVEY        = EXT + $28C
SL_SIZE         = 8
SL_FIELDS       = 16
WV_SLID         = EXT + $290    ; the slotless records: the entry + 1 (0: free)
WV_SLF          = EXT + $500    ; their fields (past the second sprite page, unused): SL_FIELDS x SL_SIZE, field-major
LEVEL           = R_065D

; The reserve's gate, at the make (wide_made, the free slot X found, Y the entry): a margin's
; spawn with margin_reserve on and RES_KEEP slots or fewer free besides X waits as a record: C
; set, the make left.
reserve_gate:
    LDA      WV_WIDE
    BEQ      @make
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @make
    JSR      p1_free_slots
    CMP      #RES_KEEP + 1
    BCS      @make
    JSR      p1_reserve_store
    SEC
    RTS
@make:
    CLC
    RTS

; The spawner's start (bank 2 $ED93, in place of LDA $AD / EOR #$FF / STA $5B; the JMP stands for
; the LDA): the records dropped when play stopped, the level changed or the camera jumped; the
; reserve's waiting entries made when the slots allow it; the slotless sleepers dropped past the
; wide view. Then the game's EOR and STA, charged.
wide_spawner:
    HOLD_IN
    CR       0
    LDA      WV_OM                  ; no objects' margin: the game's start, the records dropped
    BNE      :+                     ; once (records_drop returns at once when none is held)
    JSR      p1_records_drop
    JMP      @game0
:   LDA      R_0003
    CMP      #$02
    BNE      @drop
    LDA      LEVEL
    CMP      WV_LEVEL
    BNE      @drop
    LDA      CAMERA_X               ; |camera - last| < 32
    SEC
    SBC      WV_LASTX
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    SBC      WV_LASTXH
    BEQ      :+
    CMP      #$FF
    BNE      @drop
    LDA      WV_LO
    CMP      #$E0
    BCC      @drop
    BCS      @keep
:   LDA      WV_LO
    CMP      #$20
    BCS      @drop
@keep:
    LDA      WIDE_OPTIONS_HI        ; their loops only with their options
    AND      #OPT_RESERVE
    BEQ      :+
    JSR      p1_wide_flip
    JSR      reserve_retry
    JSR      p1_wide_flip
:   LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @game
    JSR      p1_slotless_wake
    JMP      @game
@drop:
    JSR      p1_records_drop
@game:
    LDA      LEVEL
    STA      WV_LEVEL
    LDA      CAMERA_X
    STA      WV_LASTX
    LDA      CAMERA_X_HIGH
    STA      WV_LASTXH
@game0:
    CR       2                      ; EOR #
    CST      3                      ; STA zp
    LDA      MADE_BIT
    EOR      #$FF
    STA      R_005B
    JMP      S_2_ED93 + 6

; The reserve's entries tried again: made when more than RES_KEEP slots are free and still in a
; margin (its x past the game's band and within OM of it); dropped otherwise. The make held.
reserve_retry:
    LDA      WV_OM
    BNE      :+
    JMP      p1_records_drop
:   LDX      #RES_SIZE - 1
@next:
    STX      WV_RIX
    LDA      WV_REID,X
    BEQ      @skip
    TAY
    DEY
    LDA      MADE,Y                 ; made meanwhile (the game's pass): dropped
    AND      R_00AE
    BNE      @drop
    LDA      (R_00A1),Y             ; its x less the camera's
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_REXH,X
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    JSR      outside_band
    BCC      @drop                  ; the game's band: the game's
    JSR      in_wide_view
    BCS      @drop
    JSR      p1_free_slots
    CMP      #RES_KEEP + 1
    BCC      @skip
    LDX      WV_RIX                 ; made: its high bytes as the spawner's
    LDA      WV_REXH,X
    STA      R_00CB
    LDA      WV_REYH,X
    STA      R_00CD
    LDA      #$00
    STA      WV_REID,X
    LDA      #$01                   ; a margin's make (asleep there)
    STA      WV_WIDE
    LDA      CAMERA_X
    STA      WV_SAVEX
    LDA      CAMERA_X_HIGH
    STA      WV_SAVEXH
    HOLD_ON
    JSR      G_F23E                 ; the make ($F23E), Y the entry, held
    HOLD_OFF
    LDA      #$00
    STA      WV_WIDE
    JMP      @skip
@drop:
    LDX      WV_RIX
    LDA      #$00
    STA      WV_REID,X
@skip:
    LDX      WV_RIX
    DEX
    BMI      :+
    JMP      @next
:   RTS

; The margins' late sprites (bank 0 $81B6, in place of JSR $8300, the pad's read, after the
; status bar's split; the JSR the game's): the frame's logic and the screen's sprites are done
; and the status bar is under way, so the margins' own drawing waits until here, out of the time
; the frame has before the split (line 183): the second pass of the objects deferred by the band
; and the state reads (WV_DEFER), then the slotless records, each drawn by the game's draw
; ($FA56, bank 3 mapped for it) in a free slot lent for the draw. The page is DMA'd at the next
; NMI. All of it held (the original has none of it); then the game's pad read.
wide_late:
    HOLD_IN
    CR       0
    HOLD_ON
    JSR      late_sprites
    HOLD_OFF
    JMP      G_8300

late_sprites:
    LDA      WV_BUILT               ; only after a sprite build (not in the pause, the screens)
    BNE      :+
    RTS
:   LDA      #0
    STA      WV_BUILT
    LDA      WV_OM
    BNE      :+
    RTS
:   LDA      WV_NDEF                ; the second pass: the objects in the margins, after the
    BEQ      @records               ; screen's took their sprites (the page holds 64)
    LDA      R_0000                 ; bank 3 (see @draw)
    AND      #$18
    ORA      #$03
    TAX
    STA      $8000,X
    LDA      #1
    STA      WV_PASS2
    LDY      #0
@pass2:
    STY      WV_RIX
    LDA      R_0068                 ; the page full: nothing more
    BEQ      @end2
    LDA      WV_DEFER,Y
    BPL      @band
    AND      #$7F                   ; an object the original does not have: its whole draw
    TAX
    LDA      OBJ_STATE,X
    BEQ      @nx
    JSR      G_FA56
    JMP      @nx
@band:
    TAX
    LDA      R_057C,X               ; its off-screen flag kept (the first pass's: the draw's
    PHA                             ; on-screen path writes it)
    JSR      G_FA77
    PLA
    STA      R_057C,X
@nx:
    LDY      WV_RIX
    INY
    CPY      WV_NDEF
    BCC      @pass2
@end2:
    LDA      #0
    STA      WV_PASS2
    STA      WV_NDEF
    LDA      R_0000                 ; the game's bank back
    TAX
    STA      $8000,X
@records:
    LDY      #SL_SIZE - 1
:   LDA      WV_SLID,Y
    BNE      @draw
    DEY
    BPL      :-
    RTS
@draw:
    LDA      R_0000                 ; bank 3, the nametable bit kept, written where the
    AND      #$18                   ; ROM holds the same value (Elrond's board has bus
    ORA      #$03                   ; conflicts: its banks carry $00-$1F at $8000)
    TAX
    STA      $8000,X
    LDY      #SL_SIZE - 1
@next:
    STY      WV_RIX
    LDA      WV_SLID,Y
    BEQ      @skip
    LDA      R_0068                 ; the page full: nothing more
    BEQ      @done
    JSR      free_slot
    BNE      @done                  ; no free slot: not drawn this frame
    LDA      OBJ_ENTRY,X            ; (the lent slot's entry kept for the original's view)
    STA      WV_SAVE0522
    JSR      p1_record_put
    LDA      #$01                   ; drawn asleep (the tint)
    STA      WV_SLEEP,X
    LDA      OBJ_ENTRY,X
    STA      WV_SENTRY,X
    LDA      OBJ_STATE,X
    JSR      G_FA56
    LDA      #$00
    STA      OBJ_STATE,X
    STA      WV_SLEEP,X
    LDA      WV_SAVE0522
    STA      OBJ_ENTRY,X
@skip:
    LDY      WV_RIX
    DEY
    BPL      @next
@done:
    LDA      R_0000                 ; the game's bank back
    TAX
    STA      $8000,X
    RTS

; ---------------------------------------------------------------------------------------------
; A handler's test of Kuros' nearness across (bank 0 $9EEC, handlers $8B36/$8B3E, in place of
; LDA $03BA,X / SEC / SBC $03BA, its tests of +-16 kept; the JMP stands for the LDA's first 3
; cycles, the rest charged): the game takes the low bytes alone, so an object 256 pixels off (in
; a margin) was seen within 16 of Kuros. The difference on 16 bits: its low byte with the carry
; set (0 to 255 on) or clear (-256 to -1), or $80 and the carry set (far) when the high bytes are
; more than one apart.
wide_near:
    HOLD_IN
    CR       1                      ; LDA abs,X
    CR       2                      ; SEC
    CR       4                      ; SBC abs
    LDA      WV_OM                  ; no objects' margin: the game's own test (low bytes)
    BNE      :+
    LDA      R_03BA,X
    SEC
    SBC      R_03BA
    JMP      @back
:   LDA      R_03BA,X
    SEC
    SBC      R_03BA
    STA      WV_LO
    LDA      R_048C,X
    SBC      R_048C
    BEQ      @on                    ; 0 to 255
    CMP      #$FF
    BNE      @far
    LDA      WV_LO                  ; -256 to -1: the carry clear
    CLC
    JMP      @back
@on:
    LDA      WV_LO
    SEC
    JMP      @back
@far:
    LDA      #$80
    SEC
@back:
    JMP      S_0_9EEC + 7

; ---------------------------------------------------------------------------------------------
; The NMI's dispatch by the game's state (bank 0 $B18C, in place of LDX $03 / LDA $B19B,X; the
; JMP stands for the LDX): the screens other than play ($880C) and the pause ($B1C1) write their
; sprites straight into the sprite page (the treasure and inventory screens, the ending: $B28C,
; $BE5D, $C71D, $E9A3, $EB59...), so the sprites' high bytes are all made 0 there (the page
; cleared, WIDE_PAGE): none is left from the last frame of play, 256 pixels away.
wide_state:
    HOLD_IN
    CR       0
    LDX      R_0003
    LDA      G_B19B + 1,X           ; the state's handler, its high byte
    CMP      #>G_880C               ; play ($880C)
    BEQ      :+
    CMP      #>G_B1C1               ; the pause ($B1C1; whole, Elrond's $B3F0 shares its page)
    BNE      @clear
    LDA      G_B19B,X
    CMP      #<G_B1C1
    BEQ      :+
@clear:
    LDA      #2
    STA      WIDE_PAGE
:   CR       4                      ; LDA abs,X
    LDA      G_B19B,X
    JMP      S_0_B18C + 5

; ---------------------------------------------------------------------------------------------
; The pause's letters (bank 0 $B219, in place of JSR $CED4 after LDY #$44, each frame of the
; pause; the JSR the game's): the game writes them straight into the sprite page ($B1EE: sprites
; 1-16, at screen x $60-$98), past the sprite builder, and hides every other sprite (from 17 on,
; $CED4): the page's high bytes and flags are all cleared here (WIDE_PAGE), so no letter keeps
; those of the last frame's objects (drawn 256 pixels away) and no sprite keeps a tint.
wide_pause:
    HOLD_IN
    CR       0
    PHA
    LDA      #$02
    STA      WIDE_PAGE
    PLA
    JMP      G_CED4

; ---------------------------------------------------------------------------------------------
; Level select (the component level_select): the pause's test of Start (bank 0 $B21C, in place
; of LDA $17 / AND #$10, its BEQ kept; the JMP stands for the LDA). Select pressed while paused
; starts the next level the way the game starts a level after its boss's door: the next level's
; first area in $065C, bit 7 of $065E (a new level: the list's made flags cleared, $B8B1), the
; screen cut ($CF81) and the area's load ($B843), as the game's door ($E9F2) does.
WV_LSEL         = EXT + $2F0    ; (test builds: the area to go to)
wide_level:
    HOLD_IN
    CR       0
    LDA      R_0017
    AND      #$20
    BEQ      @start
.ifdef LSELTEST
    LDA      R_0105
.else
    JSR      next_level
.endif
    STA      R_065C
    JSR      G_CF81
    LDA      R_065E
    ORA      #$80
    STA      R_065E
    LDA      R_00D9                 ; as the game's door ($E9FD)
    AND      #$F7
    STA      R_00D9
    JMP      G_B843
@start:
    CR       2                      ; AND #
    LDA      R_0017
    AND      #$10
    JMP      S_0_B21C + 4

; The levels start at areas $00, $06, $07, $0D, $26, $08, $09, $0C: each boss's area ($EB2E: $27,
; $28, $29, $2A, $2B, $08, $2C, $1D) holds the door whose exit (bank 2 $ECE1/$ED3A, bit 7 of $065E
; set: a new level) leads to the next one's (the doors' exits $10, $11, $20, $45, $13, $14, $1C,
; read in the areas' lists). level_area: level X's first area in A (immediates: no data is read
; from the zone). next_level: the next level's, after the last the first.
level_area:
    LDA      #$00
    CPX      #$00
    BEQ      @done
    LDA      #$06
    CPX      #$01
    BEQ      @done
    LDA      #$07
    CPX      #$02
    BEQ      @done
    LDA      #$0D
    CPX      #$03
    BEQ      @done
    LDA      #$26
    CPX      #$04
    BEQ      @done
    LDA      #$08
    CPX      #$05
    BEQ      @done
    LDA      #$09
    CPX      #$06
    BEQ      @done
    LDA      #$0C
@done:
    RTS
.ifndef LSELTEST
next_level:
    LDX      WV_LNO
    INX
    CPX      #$08
    BCC      :+
    LDX      #$00
:   JMP      level_area
.endif

; The area's load (bank 0 $B848, in place of JSR $C8BD, which is called from here with A and X
; as the game set them; the JSR the game's; the level select's JMP $B845 lands on the PHA before
; it): a new level's ($065E bit 7) first area ($065C) gives the level the player is in, for the
; level select. A death's reload of an area within the level ($E9F2) leaves it.
WV_LNO          = EXT + $2F1    ; the level the player is in (0-7)
WV_AREAA        = EXT + $2F6    ; the game's A at the call ($FF, or 0 from the level select)
wide_area:
    HOLD_IN
    CR       0
    STA      WV_AREAA
    LDA      R_065E
    BPL      @done
    LDX      #$07
:   JSR      level_area
    CMP      R_065C
    BEQ      @set
    DEX
    BPL      :-
    BMI      @done
@set:
    STX      WV_LNO
@done:
    LDA      WV_AREAA               ; the JSR the game's own, its return the game's
    LDX      #$01
    JMP      G_C8BD

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the playing frame's last call (bank 0 $885C,
; in place of JSR $CED4, Y kept; the JSR the game's), the frame's logic done: the camera the next
; picture is scrolled to (the NMI writes $60/$61, worked out from it at $D423, at its start), in
; play only ($03 = 2). Across $4A:$49, down $4C:$4B (world pixels; the ring holds y modulo 240),
; the playfield's bottom at the status bar's split (sprite 0 at line 183). The camera has no
; fraction.
PLAYFIELD_END   = 184
wide_smooth:
    HOLD_IN
    CR       0
    PHA
    LDA      R_0003
    CMP      #$02
    BNE      @done
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    STA      REPORT + 5
    LDA      #PLAYFIELD_END
    STA      REPORT + 7
    LDA      #$15                   ; x, y, the playfield's bottom
    STA      REPORT
@done:
    PLA
    JMP      G_CED4

wide_end:

; ---------------------------------------------------------------------------------------------
; Page 1 ($2800-$2FFF while its calls run, the p1_* stubs): the records, the moves, the reserve's
; records. It calls only itself and the resident 2 KiB (tools/build.py checks those).
.segment "PAGE1"

; The game makes entry Y in slot X: a margin's record or object of it the game's.
handover:
    LDA      WV_MFLAG,Y
    BEQ      @done
    STX      WV_HX
    STY      WV_HY
    LDA      #$00
    STA      WV_MFLAG,Y
    INY                             ; a slotless record of it dropped
    TYA
    LDX      #SL_SIZE - 1
:   CMP      WV_SLID,X
    BNE      :+
    LDA      #$00
    STA      WV_SLID,X
    TYA
:   DEX
    BPL      :--
    DEY
    LDX      #ENEMY_FIRST
@slot:
    JSR      is_mown
    BEQ      @next
    TYA
    CMP      WV_SENTRY,X
    BNE      @next
    JSR      is_asleep              ; asleep: the game's make is it
    BNE      @free
    LDA      WV_HX                  ; awake: into the game's slot after the pass
    CLC
    ADC      #$01
    STA      WV_MVD
    LDY      #SL_SIZE - 1
    JSR      record_keep
    LDY      WV_HY
@free:
    JSR      free_own
    LDA      #$00
    STA      OBJ_STATE,X
    STA      WV_SLEEP,X
@next:
    INX
    CPX      #ENEMY_END
    BNE      @slot
    LDX      WV_HX
@done:
    RTS

; The awake margin's object the game's pass made (WV_MVD) put in the game's slot, the pass done.
move_put:
    LDX      WV_MVD
    BEQ      @done
    DEX
    LDY      #SL_SIZE - 1
    JSR      record_put
    LDA      #$00
    STA      WV_MVD
@done:
    RTS

; The game's make takes slot X, a margin's object: it moves to a free slot, or goes (its entry
; made again by a margin's pass).
evict:
    STY      WV_HY
    STX      WV_HX
    LDY      #SL_SIZE - 2
    JSR      record_keep
    JSR      free_slot
    BEQ      @move
    LDX      WV_HX
    LDY      WV_SENTRY,X
    LDA      #$00
    STA      WV_MFLAG,Y
    BEQ      @done
@move:
    JSR      own_slot               ; (its empty slot's entry kept)
    LDY      #SL_SIZE - 2
    JSR      record_put
    LDY      WV_HX
    LDA      WV_SLEEP,Y
    STA      WV_SLEEP,X
    LDA      WV_SSTATE,Y
    STA      WV_SSTATE,X
    LDA      WV_SENTRY,Y
    STA      WV_SENTRY,X
    LDX      WV_HX
@done:
    LDY      WV_HY
    RTS

; Every record dropped, its entry's made flag cleared as the game clears a removed enemy's.
records_drop:
    LDA      WV_HASREC              ; nothing held: nothing to do
    BNE      :+
    RTS
:   LDA      #0
    STA      WV_HASREC
    LDX      #RES_SIZE - 1
:   LDA      #$00
    STA      WV_REID,X
    DEX
    BPL      :-
    LDX      #SL_SIZE - 1
:   STA      WV_SLID,X
    DEX
    BPL      :-
    TAY                             ; the margins' made flags
:   STA      WV_MFLAG,Y
    INY
    BNE      :-
    LDX      #ENEMY_FIRST           ; the margins' objects
:   JSR      is_mown
    BEQ      :+
    JSR      free_own
    LDA      #$00
    STA      OBJ_STATE,X
:   INX
    CPX      #ENEMY_END
    BNE      :--
    RTS

; Keeps entry Y ($CB, $CD its high bytes) in the reserve, once.
reserve_store:
    STY      WV_SAVEY
    INY
    TYA
    LDX      #RES_SIZE - 1
:   CMP      WV_REID,X
    BEQ      @done
    DEX
    BPL      :-
    LDX      #RES_SIZE - 1
:   LDA      WV_REID,X
    BEQ      @store
    DEX
    BPL      :-
    BMI      @done                  ; full: not kept (the game's pass makes it at its edge)
@store:
    LDA      #1
    STA      WV_HASREC
    TYA
    STA      WV_REID,X
    LDA      R_00CB
    STA      WV_REXH,X
    LDA      R_00CD
    STA      WV_REYH,X
@done:
    LDY      WV_SAVEY
    RTS

; Slotless record X dropped: its entry's margin made flag cleared ($ED93's way).
slotless_unmade:
    LDA      WV_SLID,X
    TAY
    DEY
    LDA      #$00
    STA      WV_SLID,X
    STA      WV_MFLAG,Y
    RTS

; An asleep enemy (slot X, at its first asleep frame: wide_ai) kept as a slotless record, its slot
; freed; Z set when it was (no record free: Z clear, it stays asleep in its slot).
slotless_capture:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @no
    LDY      #SL_SIZE - 3           ; (records 6 and 7 the moves')
:   LDA      WV_SLID,Y
    BEQ      @keep
    DEY
    BPL      :-
@no:
    LDA      #$01
    RTS
@keep:
    LDA      #1
    STA      WV_HASREC
    JSR      record_keep
    LDA      OBJ_ENTRY,X
    CLC
    ADC      #$01
    STA      WV_SLID,Y
    JSR      free_own               ; the slot freed
    LDA      #$00
    STA      OBJ_STATE,X
    STA      WV_SLEEP,X
    RTS

; The records past the wide view dropped (one the game makes is the game's: handover).
slotless_wake:
    LDY      #SL_SIZE - 1
@next:
    STY      WV_RIX
    LDA      WV_SLID,Y
    BEQ      @skip
    LDA      WV_SLF + (7 * SL_SIZE),Y   ; its x ($03BA, $048C) less the camera's
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_SLF + (10 * SL_SIZE),Y
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    JSR      in_wide_view
    BCC      @skip
    LDX      WV_RIX                 ; past the wide view: dropped
    JSR      slotless_unmade
@skip:
    LDY      WV_RIX
    DEY
    BPL      @next
    RTS

; The per-slot fields the make writes ($F24B-$F2E7), a record's in that order.
.macro SLOT_FIELDS op
    op R_0522
    op R_04E6
    op R_0504
    op R_057C
    op R_037E
    op R_0450
    op R_03F6
    op R_03BA
    op R_03D8
    op R_04AA
    op R_048C
    op R_0432
    op R_0540
    op R_055E
    op R_0414
    op R_04C8
.endmacro

; Slot X's fields into record Y.
.macro KEEP_FIELD base
    LDA      base,X
    STA      WV_SLF + (::FIELD_N * SL_SIZE),Y
    ::FIELD_N .set ::FIELD_N + 1
.endmacro
; Record Y's fields into slot X.
.macro PUT_FIELD base
    LDA      WV_SLF + (::FIELD_N * SL_SIZE),Y
    STA      base,X
    ::FIELD_N .set ::FIELD_N + 1
.endmacro

record_keep:
    FIELD_N .set 0
    SLOT_FIELDS KEEP_FIELD
    RTS

record_put:
    FIELD_N .set 0
    SLOT_FIELDS PUT_FIELD
    RTS

; Y the margin: A $10 + it, Y $F0 less it.
band_limits:
    STY      WV_LO
    LDA      #$F0
    SEC
    SBC      WV_LO
    TAY
    LDA      WV_LO
    CLC
    ADC      #$10
    RTS

; The object's start: its high byte, its first sprite, its tint (asleep, with the option).
obj_start:
    STX      WV_SLOT
    STY      WV_SPRITE
    LDA      R_005B
    STA      WV_BASEHI
    LDA      #$00
    STA      WV_NWRAP
    STA      WV_TINT
    JSR      is_asleep
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   RTS

oend_work:                          ; the sprites from WV_SPRITE to WV_END (0: the page's end)
    LDA      WV_BASEHI
    BNE      :+
    STA      WV_NWRAP
    RTS
:   LDX      WV_SPRITE
    CPX      WV_END
    BEQ      @wraps
    LDY      WV_TINT
    BNE      @tint
:   STA      WIDE_SPRHI,X
    INX
    INX
    INX
    INX
    CPX      WV_END
    BNE      :-
    BEQ      @wraps
@tint:
    TAY                             ; Y the high byte, A the tint
:   TYA
    STA      WIDE_SPRHI,X
    LDA      #$01
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    CPX      WV_END
    BNE      :-
@wraps:
    LDY      WV_NWRAP
    BEQ      @done
:   DEY
    LDX      WV_WRAPI,Y
    LDA      WV_WRAPH,Y
    STA      WIDE_SPRHI - 2,X
    TYA
    BNE      :-
@done:
    LDA      #$00
    STA      WV_BASEHI
    STA      WV_NWRAP
    LDX      WV_SLOT
    RTS

; Carry clear when the sprite WV_HI:WV_LO (Y at its x offset) of object WV_SLOT is on the screen
; or within the object's margin: its high byte written and kept for the object's end.
wrap_test:
    LDX      WV_SLOT
    JSR      slot_margin
    STA      WV_OMS
    LDA      WV_HI
    BEQ      @in
    BMI      @left
    CMP      #$01
    BNE      @out
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OMS
    BCS      @out
    BCC      @in
@left:
    CMP      #$FF
    BNE      @out
    LDA      WV_LO                  ; left: x + OM >= 256
    CLC
    ADC      WV_OMS
    BCC      @out
@in:
    TYA
    TAX
    LDA      WV_HI
    STA      WIDE_SPRHI - 2,X       ; the sprite's place: Y less 2
    LDX      WV_NWRAP
    CPX      #WRAP_MAX
    BCS      :+
    TYA
    STA      WV_WRAPI,X
    LDA      WV_HI
    STA      WV_WRAPH,X
    INC      WV_NWRAP
:   LDX      WV_SLOT
    CLC
    RTS
@out:
    SEC
    RTS

; The camera kept, the spawn of a margin's pass marked.
camera_keep:
    LDA      CAMERA_X
    STA      WV_SAVEX
    LDA      CAMERA_X_HIGH
    STA      WV_SAVEXH
    LDA      #$01
    STA      WV_WIDE
    RTS

camera_back:
    LDA      WV_SAVEX
    STA      CAMERA_X
    LDA      WV_SAVEXH
    STA      CAMERA_X_HIGH
    LDA      #$00
    STA      WV_WIDE
    RTS

; The margins' made flags into $0700 for their passes, and out of it after: never set there
; otherwise (the game's make of an entry takes its margin flag, handover), so each turns them over.
wide_flip:
    LDY      #$00
:   LDA      WV_MFLAG,Y
    EOR      MADE,Y
    STA      MADE,Y
    INY
    BNE      :-
    RTS

; The enemy the game removed in a margin back as a margin's object (X and Y kept). The original's
; empty slot keeps its entry ($0522 is not cleared at a removal).
take_pending:
    LDX      WV_TKY
    BEQ      @done
    STY      WV_HY
    DEX
    LDA      WV_TKST
    STA      OBJ_STATE,X
    LDA      #$00
    STA      WV_TKY
    STA      R_057C,X
    STA      WV_SLEEP,X
    LDA      OBJ_ENTRY,X
    STA      WV_OENT,X
    LDA      #$01
    STA      WV_MOWN,X
    LDY      OBJ_ENTRY,X
    TYA
    STA      WV_SENTRY,X
    LDA      MADE_BIT
    STA      WV_MFLAG,Y
    STA      WV_HASREC
    LDY      WV_HY
@done:
    RTS

; E: OM with margin_edge_spawns on, 0 otherwise.
edge_margin:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    LDA      WIDE_OPTIONS           ; margin_enemies off: its band hooks gone, no margin
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WV_OM
:   RTS

; The free enemy slots, in A (X kept).
free_slots:
    STX      WV_SAVEY
    LDX      #ENEMY_FIRST
    LDA      #$00
    STA      WV_HI
:   LDA      OBJ_STATE,X
    BNE      :+
    INC      WV_HI
:   INX
    CPX      #ENEMY_END
    BNE      :--
    LDX      WV_SAVEY
    LDA      WV_HI
    RTS

p1_end:
```

### B. `tools/build.py`

```python
"""Builds the Wizards & Warriors (USA) widescreen hack pack.

Usage: python -I tools/build.py <Wizards & Warriors (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, AxROM (mapper 7: 128 KiB of PRG in four
32 KiB banks, the whole of $8000-$FFFF switched at once; bank 0 holds the game's frame, bank 1
the shops and the bosses' extra code, bank 2 the level's map and the enemy list's spawner, bank 3
the start and the sprite builder). A hook's place is written here as a 32 KiB bank of the file and
a CPU address; the pack counts in 16 KiB banks (bank x 2, plus 1 for $C000-$FFFF). Each hook
carries the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the
game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on
the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on,
the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free
space and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/wizardsandwarriors.rs).
"""

NAME = 'Wizards & Warriors (USA) widescreen'
SOURCE_CRC = 0x505F9715         # Wizards & Warriors (USA), data without the header
# The builds: (name, region, places moved from the USA's, the assembler's defines). A moved place
# is the new place, or (the new place, the game's bytes there) when they differ too.
# Rev 1 differs from the first USA build in bank 3 alone, its sprite builder 12 bytes on (B3 in
# src/wide.s); banks 0-2, the map and its tables, are the same.
B3_REV1 = 12
REV1_MOVED = {
    (3, 0xFA83): (3, 0xFA83 + B3_REV1),
    (3, 0xF9CB): (3, 0xF9CB + B3_REV1),
    (3, 0xFB23): ((3, 0xFB23 + B3_REV1), '4c 93 fb 4c d7 fb'),
    (3, 0xFC0F): ((3, 0xFC0F + B3_REV1), '4c 84 fc 4c cb fc'),
    (3, 0xFB7D): (3, 0xFB7D + B3_REV1),
    (3, 0xFC6E): (3, 0xFC6E + B3_REV1),
    (3, 0xFA9B): (3, 0xFA9B + B3_REV1),
    (3, 0xFB87): (3, 0xFB87 + B3_REV1),
    (3, 0xFBCB): (3, 0xFBCB + B3_REV1),
    (3, 0xFC78): (3, 0xFC78 + B3_REV1),
    (3, 0xFCBF): (3, 0xFCBF + B3_REV1),
    (3, 0xFB59): (3, 0xFB59 + B3_REV1),
    (3, 0xFC4A): (3, 0xFC4A + B3_REV1),
    (3, 0xFA56): (3, 0xFA56 + B3_REV1),
    (3, 0xFB61): (3, 0xFB61 + B3_REV1),
    (3, 0xFB74): (3, 0xFB74 + B3_REV1),
    (3, 0xFB84): (3, 0xFB84 + B3_REV1),
    (3, 0xFC58): (3, 0xFC58 + B3_REV1),
    (3, 0xFC65): (3, 0xFC65 + B3_REV1),
    (3, 0xFC75): (3, 0xFC75 + B3_REV1),
    (3, 0xF9D3): (3, 0xF9D3 + B3_REV1), (3, 0xF9E9): (3, 0xF9E9 + B3_REV1),
    (3, 0xF9F7): (3, 0xF9F7 + B3_REV1), (3, 0xFA0D): (3, 0xFA0D + B3_REV1),
}
# Europe (PAL): bank 2 (the map, the spawner) and bank 1's drain the same; bank 3's code 3 bytes
# back; bank 0's 38 bytes back to $C000 and 64 past it (its frame's end waits longer, $8026), the
# calls' operands changed with it. The routines src/wide.s calls are given by their places.
B3_EUROPE = -3
EUROPE_GAME = {0x8300: 0x82DA, 0x891A: 0x88F4, 0x880C: 0x87E6, 0x8A40: 0x8A1A, 0xB19B: 0xB175, 0xB1C1: 0xB19B, 0xB700: 0xB6DA,
               0xB843: 0xB81D, 0xBC05: 0xBBDF, 0xBC08: 0xBBE2, 0xCED4: 0xCE94, 0xCF81: 0xCF41,
               0xD011: 0xCFD1, 0xD014: 0xCFD4, 0xA61C: 0xA5F6, 0xC8BD: 0xC87D,
               0x8A23: 0x89FD, 0xD7F9: 0xD7B9, 0xD801: 0xD7C1, 0x8A73: 0x8A4D}
EUROPE_MOVED = {place: (3, place[1] + B3_EUROPE) for place in REV1_MOVED}
EUROPE_MOVED.update({
    (0, 0x81B6): ((0, 0x8190), '20 da 82'),
    (0, 0x9EEC): (0, 0x9EC6),
    (3, 0xFB23): ((3, 0xFB23 + B3_EUROPE), '4c 84 fb 4c c8 fb'),
    (3, 0xFC0F): ((3, 0xFC0F + B3_EUROPE), '4c 75 fc 4c bc fc'),
    (0, 0x8830): ((0, 0x880A), '20 da b6'),
    (0, 0xFFFC): ((0, 0xFFFC), 'e7 88'),
    (0, 0x8852): ((0, 0x882C), '20 df bb'),
    (0, 0x8857): ((0, 0x8831), '20 e2 bb'),
    (0, 0x885C): ((0, 0x8836), '20 94 ce'),
    (0, 0x8A20): ((0, 0x89FA), '20 1a 8a'),
    (0, 0xA60D): (0, 0xA5E7),
    (0, 0xA667): (0, 0xA641),
    (0, 0xA67A): (0, 0xA654),
    (0, 0xB18C): ((0, 0xB166), 'a6 03 bd 75 b1'),
    (0, 0xB21C): (0, 0xB1F6),
    (0, 0xB848): ((0, 0xB822), '20 7d c8'),
    (0, 0xE32A): (0, 0xE2EA),
    (0, 0xD011): (0, 0xCFD1),
    (0, 0x8A40): (0, 0x8A1A),
    (0, 0xB700): (0, 0xB6DA),
    (0, 0xA61C): (0, 0xA5F6),
    (0, 0xBC08): (0, 0xBBE2),
    (0, 0xBC05): (0, 0xBBDF),
    (0, 0x8A00): (0, 0x89DA), (0, 0xD71C): (0, 0xD6DC),
    (0, 0xB219): ((0, 0xB1F3), '20 94 ce'), (0, 0xCFF8): (0, 0xCFB8),
    (0, 0xD7FE): ((0, 0xD7BE), '4c dc d6'), (0, 0xD801): ((0, 0xD7C1), '4c 18 ca'),
    (0, 0x8D07): (0, 0x8CE1), (0, 0xCD21): (0, 0xCCE1), (0, 0xE05C): (0, 0xE01C),
    (0, 0xB7E3): (0, 0xB7BD), (0, 0xBB72): (0, 0xBB4C), (0, 0xEB3E): (0, 0xEB01),
    (0, 0x8CB0): (0, 0x8C8A),
    (0, 0x8CBC): (0, 0x8C96),
    (0, 0x8E38): (0, 0x8E12),
    (0, 0x8EAC): (0, 0x8E86),
    (0, 0xA9D7): (0, 0xA9B1),
    (0, 0xE135): (0, 0xE0F5),
    (0, 0x8DD6): (0, 0x8DB0),
    (0, 0xAAF0): (0, 0xAACA),
    (0, 0xCC5D): (0, 0xCC1D),
    (0, 0xE145): (0, 0xE105),
})
# Densetsu no Kishi Elrond (Japan): the same engine, aligned with the USA build routine by
# routine by its instruction sequences (the hooks' shapes checked the same): most of the zero page
# from $3E on one byte on, the objects' fields and the level's RAM ($037E-$065E) $14 on, every
# routine moved. The places below were found that way; each moved hook carries the game's bytes.
ELROND_RAM = {0x003E: 0x003F, 0x0042: 0x0043, 0x0043: 0x0044, 0x0044: 0x0045, 0x0046: 0x0047,
              0x0049: 0x004A, 0x004A: 0x004B, 0x004B: 0x004C, 0x004C: 0x004D, 0x005B: 0x005C,
              0x0064: 0x0065, 0x0068: 0x0069, 0x0092: 0x0093, 0x00A1: 0x00A2, 0x00AD: 0x00AE,
              0x00AE: 0x00AF, 0x00CB: 0x00CC, 0x00CD: 0x00CE, 0x00D9: 0x00DA,
              0x065C: 0x0670, 0x065D: 0x0671, 0x065E: 0x0672, 0x007B: 0x007C}
ELROND_RAM.update({a: a + 0x14 for a in (0x037E, 0x03BA, 0x03D8, 0x03F6, 0x0414, 0x0432, 0x0450,
                                         0x048C, 0x04AA, 0x04C8, 0x04E6, 0x0504, 0x0522, 0x0540,
                                         0x055E, 0x057C)})
ELROND_GAME = {0x8300: 0x8324, 0x880C: 0x888E, 0x891A: 0x89C4, 0x8A40: 0x8B3D, 0xB19B: 0xB34E, 0xB1C1: 0xB374,
               0xB700: 0xB804, 0xB843: 0xB944, 0xBC05: 0xBD14, 0xBC08: 0xBD17, 0xCED4: 0xCE45,
               0xCF81: 0xCEEF, 0xD011: 0xCF85, 0xD014: 0xCF88, 0xA61C: 0xA806, 0xC8BD: 0xC8DC,
               0xFA9B: 0xF75D, 0xFAA9: 0xF76B, 0xFB87: 0xF849, 0xFBCB: 0xF88D, 0xFC78: 0xF93A,
               0xFCBF: 0xF981, 0xFB59: 0xF81B, 0xFC4A: 0xF90C, 0xFA56: 0xF718, 0xFA77: 0xF739, 0xFB3F: 0xF801, 0xFC2D: 0xF8EF,
               0xEF0C: 0xF162, 0xF024: 0xF27A, 0xF23E: 0xF494, 0xEDEF: 0xF045, 0xF12A: 0xF380,
               0x8A23: 0x8B20, 0xD7F9: 0xD7D0, 0xD801: 0xD7D8, 0xEDB7: 0xF00D, 0x8A73: 0x8B76}
ELROND_MOVED = {
    (0, 0x81B6): ((0, 0x81D7), '20 24 83'),
    (0, 0x9EEC): ((0, 0xA040), 'bd ce 03 38 ed ce 03'),
    (0, 0xFFFC): ((0, 0xFFFC), 'b7 89'),
    (0, 0x8830): ((0, 0x88B2), '20 04 b8'),
    (3, 0xFA83): ((3, 0xF745), '85 5c f0 22 30 18 c9 01 d0 0e c0 10 90 18'),
    (3, 0xF9CB): (3, 0xF68D),
    (3, 0xFB23): ((3, 0xF7E5), '4c 49 f8 4c 8d f8'),
    (3, 0xFC0F): ((3, 0xF8D1), '4c 3a f9 4c 81 f9'),
    (3, 0xFB7D): (3, 0xF83F),
    (3, 0xFC6E): (3, 0xF930),
    (0, 0xCFF8): ((0, 0xCF6C), 'bd a0 04 e5 4b f0 12 c9 01 f0 0a c9 ff d0 0d a5 5c 10 09 30 04 a5 5c 30 03'),
    (2, 0xEDC6): ((2, 0xF01C), 'a5 43 f0 0a 4c 7a f2'),
    (2, 0xEDCD): ((2, 0xF023), 'a5 44 f0 1e 4c 62 f1'),
    (2, 0xF24B): ((2, 0xF4A1), 'b9 00 07 05 ae'), (2, 0xF240): ((2, 0xF496), 'bd dc 04'),
    (2, 0xED93): ((2, 0xEFE9), 'a5 ae 49 ff 85 5c'),
    (0, 0x8857): ((0, 0x88D9), '20 17 bd'),
    (0, 0xB18C): ((0, 0xB33F), 'a6 03 bd 4e b3'),
    (0, 0xB219): ((0, 0xB3D9), '20 45 ce'),
    (0, 0x8A20): ((0, 0x8B1D), '20 3d 8b'),
    (0, 0xA667): ((0, 0xA851), 'a5 4a 18 69 18'),
    (0, 0xA67A): ((0, 0xA864), 'a5 4a 38 e9 18'),
    (0, 0xA60D): ((0, 0xA7F7), 'a5 4a 18 65 04 9d ce 03 a5 4b 69 00 9d a0 04'),
    (0, 0x8852): ((0, 0x88D4), '20 14 bd'),
    (0, 0x885C): ((0, 0x88DE), '20 45 ce'),
    (0, 0xE32A): ((0, 0xE39B), 'a5 fd'),
    (1, 0xB448): ((1, 0xBA26), 'e5 5c'),
    (0, 0xB21C): (0, 0xB3DC),
    (0, 0xB848): ((0, 0xB949), '20 dc c8'),
    (3, 0xFA9B): (3, 0xF75D), (3, 0xFB87): (3, 0xF849), (3, 0xFBCB): (3, 0xF88D),
    (3, 0xFC78): (3, 0xF93A), (3, 0xFCBF): (3, 0xF981), (3, 0xFB59): (3, 0xF81B),
    (3, 0xFC4A): (3, 0xF90C), (0, 0xD011): (0, 0xCF85), (2, 0xF024): (2, 0xF27A),
    (2, 0xF12A): (2, 0xF380), (2, 0xEDEF): (2, 0xF045), (2, 0xEF0C): (2, 0xF162),
    (2, 0xF23E): (2, 0xF494), (0, 0x8A40): (0, 0x8B3D), (0, 0xB700): (0, 0xB804),
    (0, 0xA61C): (0, 0xA806), (3, 0xFA56): (3, 0xF718), (2, 0xF243): (2, 0xF499),
    (0, 0xBC08): (0, 0xBD17), (0, 0xBC05): (0, 0xBD14),
    (3, 0xFB61): (3, 0xF823),
    (3, 0xFB74): ((3, 0xF836), '84 69 60'),
    (3, 0xFB84): ((3, 0xF846), '84 69 60'),
    (3, 0xFC58): ((3, 0xF91A), '84 69 60'),
    (3, 0xFC65): ((3, 0xF927), '84 69 60'),
    (3, 0xFC75): ((3, 0xF937), '84 69 60'),
    (0, 0x8A00): ((0, 0x8AFD), 'bd dc 04 f0 1e'), (0, 0xD71C): ((0, 0xD6F3), 'bc dc 04 f0 37'),
    (2, 0xED9B): ((2, 0xEFF1), 'b9 dc 04 f0 17'),
    (3, 0xF9D3): ((3, 0xF695), 'bd dc 04'), (3, 0xF9E9): ((3, 0xF6AB), 'bd dc 04'),
    (3, 0xF9F7): ((3, 0xF6B9), 'bd dc 04'), (3, 0xFA0D): ((3, 0xF6CF), 'bd dc 04'),
    (0, 0xD7FE): ((0, 0xD7D5), '4c f3 d6'), (0, 0xD801): ((0, 0xD7D8), '4c b4 c9'),
    (0, 0x8D07): ((0, 0x8E12), 'b9 dc 04'), (0, 0xCD21): ((0, 0xCC85), 'b9 dc 04'),
    (0, 0xE05C): ((0, 0xE0E2), 'bd dc 04'), (0, 0xB7E3): ((0, 0xB8E7), 'dd 36 05'),
    (0, 0xBB72): ((0, 0xBC69), 'd9 36 05'), (0, 0xEB3E): ((0, 0xEBC8), 'be 36 05'),
    (0, 0x8CB0): ((0, 0x8DBB), 'b9 dc 04'),
    (0, 0x8CBC): ((0, 0x8DC7), 'b9 dc 04'),
    (0, 0x8E38): ((0, 0x8F84), 'bd dc 04'),
    (0, 0x8EAC): ((0, 0x8FF8), 'bd dc 04'),
    (0, 0xA9D7): ((0, 0xABCA), 'b9 dc 04'),
    (0, 0xE135): ((0, 0xE1B9), 'bd dc 04'),
    (0, 0x8DD6): ((0, 0x8EE1), 'b9 dc 04'),
    (0, 0xAAF0): ((0, 0xACE3), 'bd dc 04'),
    (0, 0xCC5D): ((0, 0xCBBF), 'b9 dc 04'),
    (0, 0xE145): ((0, 0xE1C9), 'bd dc 04'),
}
ELROND_DEFINES = (tuple(f'G_{usa:04X}={new}' for usa, new in ELROND_GAME.items())
                  + tuple(f'R_{usa:04X}={new}' for usa, new in ELROND_RAM.items())
                  + ('RM_EMPTY=2', 'COLL_EMPTY=5', 'CN_END=1'))  # branches across pages (src/wide.s)
# Tale-EnE (Japan, beta): the USA build's RAM, its code moved (aligned the same way; the hurt
# routine and the drain go on otherwise past the bytes the aids change).
BETA_GAME = {0x8300: 0x8303, 0x880C: 0x881E, 0x891A: 0x8954, 0x8A40: 0x8ACD, 0xB19B: 0xB2CB, 0xB1C1: 0xB2F1,
             0xB700: 0xB797, 0xB843: 0xB8D7, 0xBC05: 0xBCD9, 0xBC08: 0xBCDC, 0xCED4: 0xCDC4,
             0xCF81: 0xCE71, 0xD011: 0xCF01, 0xD014: 0xCF04, 0xA61C: 0xA78C, 0xC8BD: 0xC86D,
             0xFA9B: 0xF6EE, 0xFAA9: 0xF6FC, 0xFB87: 0xF7DA, 0xFBCB: 0xF81E, 0xFC78: 0xF8CB,
             0xFCBF: 0xF912, 0xFB59: 0xF7AC, 0xFC4A: 0xF89D, 0xFA56: 0xF6A9, 0xFA77: 0xF6CA, 0xFB3F: 0xF792, 0xFC2D: 0xF880,
             0xEF0C: 0xF091, 0xF024: 0xF1A9, 0xF23E: 0xF3C3, 0xEDEF: 0xEF74, 0xF12A: 0xF2AF,
             0x8A23: 0x8AB0, 0xD7F9: 0xD753, 0xD801: 0xD75B, 0xEDB7: 0xEF3C, 0x8A73: 0x8B06}
BETA_MOVED = {
    (0, 0x81B6): ((0, 0x81B6), '20 03 83'),
    (0, 0x9EEC): (0, 0x9FC6),
    (0, 0xFFFC): ((0, 0xFFFC), '47 89'),
    (0, 0x8830): ((0, 0x8842), '20 97 b7'),
    (3, 0xFA83): (3, 0xF6D6),
    (3, 0xF9CB): (3, 0xF61E),
    (3, 0xFB23): ((3, 0xF776), '4c da f7 4c 1e f8'),
    (3, 0xFC0F): ((3, 0xF862), '4c cb f8 4c 12 f9'),
    (3, 0xFB7D): (3, 0xF7D0),
    (3, 0xFC6E): (3, 0xF8C1),
    (0, 0xCFF8): (0, 0xCEE8),
    (2, 0xEDC6): ((2, 0xEF4B), 'a5 42 f0 0a 4c a9 f1'),
    (2, 0xEDCD): ((2, 0xEF52), 'a5 43 f0 1e 4c 91 f0'),
    (2, 0xF24B): (2, 0xF3D0), (2, 0xF240): (2, 0xF3C5),
    (2, 0xED93): (2, 0xEF18),
    (0, 0x8857): ((0, 0x8869), '20 dc bc'),
    (0, 0xB18C): ((0, 0xB2BC), 'a6 03 bd cb b2'),
    (0, 0xB219): ((0, 0xB349), '20 c4 cd'),
    (0, 0x8A20): ((0, 0x8AAD), '20 cd 8a'),
    (0, 0xA667): (0, 0xA7D7),
    (0, 0xA67A): (0, 0xA7EA),
    (0, 0xA60D): (0, 0xA77D),
    (0, 0x8852): ((0, 0x8864), '20 d9 bc'),
    (0, 0x885C): ((0, 0x886E), '20 c4 cd'),
    (0, 0xE32A): (0, 0xE30D),
    (1, 0xB448): (1, 0xB57B),
    (0, 0xB21C): (0, 0xB34C),
    (0, 0xB848): ((0, 0xB8DC), '20 6d c8'),
    (3, 0xFA9B): (3, 0xF6EE), (3, 0xFB87): (3, 0xF7DA), (3, 0xFBCB): (3, 0xF81E),
    (3, 0xFC78): (3, 0xF8CB), (3, 0xFCBF): (3, 0xF912), (3, 0xFB59): (3, 0xF7AC),
    (3, 0xFC4A): (3, 0xF89D), (0, 0xD011): (0, 0xCF01), (2, 0xF024): (2, 0xF1A9),
    (2, 0xF12A): (2, 0xF2AF), (2, 0xEDEF): (2, 0xEF74), (2, 0xEF0C): (2, 0xF091),
    (2, 0xF23E): (2, 0xF3C3), (0, 0x8A40): (0, 0x8ACD), (0, 0xB700): (0, 0xB797),
    (0, 0xA61C): (0, 0xA78C), (3, 0xFA56): (3, 0xF6A9), (2, 0xF243): (2, 0xF3C8),
    (0, 0xBC08): (0, 0xBCDC), (0, 0xBC05): (0, 0xBCD9),
    (3, 0xFB61): (3, 0xF7B4),
    (3, 0xFB74): (3, 0xF7C7),
    (3, 0xFB84): (3, 0xF7D7),
    (3, 0xFC58): (3, 0xF8AB),
    (3, 0xFC65): (3, 0xF8B8),
    (3, 0xFC75): (3, 0xF8C8),
    (0, 0x8A00): (0, 0x8A8D), (0, 0xD71C): (0, 0xD676),
    (2, 0xED9B): (2, 0xEF20),
    (3, 0xF9D3): (3, 0xF626), (3, 0xF9E9): (3, 0xF63C), (3, 0xF9F7): (3, 0xF64A),
    (3, 0xFA0D): (3, 0xF660),
    (0, 0xD7FE): ((0, 0xD758), '4c 76 d6'), (0, 0xD801): ((0, 0xD75B), '4c 45 c9'),
    (0, 0x8D07): (0, 0x8D98), (0, 0xCD21): (0, 0xCC11), (0, 0xE05C): (0, 0xE03F),
    (0, 0xB7E3): (0, 0xB87A), (0, 0xBB72): (0, 0xBC41), (0, 0xEB3E): (0, 0xEB57),
    (0, 0x8CB0): (0, 0x8D41),
    (0, 0x8CBC): (0, 0x8D4D),
    (0, 0x8E38): (0, 0x8F0A),
    (0, 0x8EAC): (0, 0x8F7E),
    (0, 0xA9D7): (0, 0xAB47),
    (0, 0xE135): (0, 0xE118),
    (0, 0x8DD6): (0, 0x8E67),
    (0, 0xAAF0): (0, 0xAC60),
    (0, 0xCC5D): (0, 0xCB4B),
    (0, 0xE145): (0, 0xE128),
}
BETA_DEFINES = (tuple(f'G_{usa:04X}={new}' for usa, new in BETA_GAME.items())
                + ('CN_END=1', 'CF_OTHER=7', 'CF_FFLO=12', 'CF_FFHI=14'))  # branches across pages
BUILDS = {
    0x505F9715: (NAME, 'ntsc', {}, (), {}),
    0x26535EF5: ('Wizards & Warriors (USA, Rev 1) widescreen', 'ntsc', REV1_MOVED,
                 (f'B3={B3_REV1}',), {}),
    0x5E6D9975: ('Wizards & Warriors (Europe) widescreen', 'pal', EUROPE_MOVED,
                 (f'B3={B3_EUROPE}', 'COLL_EMPTY=5', 'CN_END=1')
                 + tuple(f'G_{usa:04X}={eu}' for usa, eu in EUROPE_GAME.items()),
                 EUROPE_GAME),
    0xA72FDE03: ('Densetsu no Kishi Elrond (Japan) widescreen', 'ntsc', ELROND_MOVED,
                 ELROND_DEFINES, ELROND_GAME),
    0xA8B1D1D1: ('Tale-EnE (Japan, beta) widescreen', 'ntsc', BETA_MOVED, BETA_DEFINES,
                 BETA_GAME),
}


def game(address):
    """A routine of bank 0 at its place in the build being made."""
    return BUILD[4].get(address, address)
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (7,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (32 KiB bank,
# CPU address).
HOOKS = [
    # The reset: bank 0's vector (the other banks' stubs, $FFAF, map bank 0 and jump through it)
    # to the hack's, which asks for the margin and ends the game's first wait on its own cycle.
    # Every other hook is in its option's component: with every option off, no code of the hack
    # runs after the reset.
    ((0, 0xFFFC), '0d 89', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The options' components: (component, label, label_fr, hooks), applied when the option is on.
OPTIONS = [
    # The objects in the margins: the frame's settings (the music's call, JSR $B700, of the
    # playing frames: the objects' margin, no overclock); the sprite builder's band (bank 3
    # $FA85-$FA92, on to $FAA9 or $FA9B), its start, an object's sprites (normal and flipped),
    # the band of the objects the game makes itself (bank 0 CFCF's test across, on to $D011 or
    # $D014), the enemy spawner's passes across and down (bank 2), each run for the margins
    # first; the make of a list entry (LDA $0700,Y / ORA $AD: the sleep's mark, the reserve's
    # gate); the spawner's start (bank 2 $ED93) and the sprite build's call (bank 0 $8857,
    # JSR $BC08) for the reserve and the slotless sleepers (their bits read by the code); the
    # pause's letters and the other screens' sprites, their high bytes cleared (the high bytes
    # are the margins' objects' only).
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
        ((0, 0x8830), '20 00 b7', lambda s: jsr(s['wide_frame'])),
        # (the band's test from its STA $5B: a hook's JMP stands for an instruction of 3 cycles
        # at least, the BMI at $FA87 takes 2)
        ((3, 0xFA83), '85 5b f0 22 30 18 c9 01 d0 0e c0 10 90 18', lambda s: jmp(s['wide_band'])),
        ((3, 0xF9CB), 'a5 0a 29 01', lambda s: jmp(s['wide_spr_start'])),
        ((3, 0xFB23), '4c 87 fb 4c cb fb', lambda s: jmp(s['wide_emit_nl']) + jmp(s['wide_emit_nr'])),
        ((3, 0xFC0F), '4c 78 fc 4c bf fc', lambda s: jmp(s['wide_emit_fl']) + jmp(s['wide_emit_fr'])),
        # (a crossing sprite's hide from its STA $01FE,Y: the LDA #$F8 before it takes 2 cycles)
        ((3, 0xFB7D), '99 fe 01', lambda s: jmp(s['wide_wrap_n'])),
        ((3, 0xFC6E), '99 fe 01', lambda s: jmp(s['wide_wrap_f'])),
        ((2, 0xEDC6), 'a5 42 f0 0a 4c 24 f0', lambda s: jmp(s['wide_hspawn'])),
        ((2, 0xEDCD), 'a5 43 f0 1e 4c 0c ef', lambda s: jmp(s['wide_vspawn'])),
        ((2, 0xF24B), 'b9 00 07 05 ad', lambda s: jmp(s['wide_made'])),
        ((2, 0xED93), 'a5 ad 49 ff 85 5b', lambda s: jmp(s['wide_spawner'])),
        ((0, 0x81B6), '20 00 83', lambda s: jsr(s['wide_late'])),
        ((0, 0xB18C), 'a6 03 bd 9b b1', lambda s: jmp(s['wide_state'])),
        ((0, 0xB219), '20 d4 ce', lambda s: jsr(s['wide_pause'])),
        # The object loop's call of a handler (JSR $8A40): asleep enemies (margin_freeze, its
        # bit read by the code) wait; the list's enemies in the margins run held.
        ((0, 0x8A20), '20 40 8a', lambda s: jsr(s['wide_ai'])),
        # A handler's test of Kuros' nearness across (bank 0 $9EEC), on 16 bits.
        ((0, 0x9EEC), 'bd ba 03 38 ed ba 03', lambda s: jmp(s['wide_near'])),
        # The ends of an object's sprites (STY $68 / RTS, normal and flipped): an object across an
        # edge drawn by the game's own loop, its sprites' high bytes written there. The first
        # loop's page-full end, $FB67, is a branch target's neighbour ($FB17 BEQ $FB69 lands on
        # its RTS) and its step INY / BNE takes 2 cycles: its last store ($FB61, STA $01FF,Y)
        # is hooked, the page-full end seen there.
        ((3, 0xFB61), '99 ff 01', lambda s: jmp(s['wide_ostore'])),
        ((3, 0xFB74), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFB84), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFC58), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFC65), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFC75), '84 68 60', lambda s: jmp(s['wide_oend'])),
        # The objects the original does not have (the list's enemies in the margins, Kuros' shot
        # past the edge, what they make): their iterations of the game's per-object loops held,
        # each charged as the original's empty slot: the object loop's slot ($8A00), Kuros'
        # collisions' slot, its next slot and the loop's end ($D71C, $D7FE, $D801), the spawner's
        # removal loop (bank 2 $ED9B), the free slot search ($F240).
        ((0, 0x8A00), 'bd c8 04 f0 1e', lambda s: jmp(s['wide_slot'])),
        ((0, 0xD71C), 'bc c8 04 f0 37', lambda s: jmp(s['wide_coll'])),
        ((0, 0xD7FE), '4c 1c d7', lambda s: jmp(s['wide_cnext'])),
        ((0, 0xD801), '4c 58 ca', lambda s: jmp(s['wide_cend'])),
        ((2, 0xED9B), 'b9 c8 04 f0 17', lambda s: jmp(s['wide_rm'])),
        ((2, 0xF240), 'bd c8 04', lambda s: jmp(s['wide_free'])),
        # The game's other loops over the enemy slots read the original's empty slot there: the
        # sprite build's reads of an object's state (bank 3 $F9D3, $F9E9, $F9F7, $FA0D: the
        # margins' objects drawn after the screen's, in the late pass), the searches for a kind
        # (bank 0 $8D07, $CD21, $E05C) and for an entry's slot ($B7E3, $BB72), the made flags'
        # clear of the slots' entries ($EB3E).
        ((3, 0xF9D3), 'bd c8 04', lambda s: jmp(s['wide_sd1'])),
        ((3, 0xF9E9), 'bd c8 04', lambda s: jmp(s['wide_sd2'])),
        ((3, 0xF9F7), 'bd c8 04', lambda s: jmp(s['wide_sd3'])),
        ((3, 0xFA0D), 'bd c8 04', lambda s: jmp(s['wide_sd4'])),
        ((0, 0x8D07), 'b9 c8 04', lambda s: jmp(s['wide_l8d07'])),
        ((0, 0xCD21), 'b9 c8 04', lambda s: jmp(s['wide_lcd21'])),
        ((0, 0xE05C), 'bd c8 04', lambda s: jmp(s['wide_le05c'])),
        ((0, 0xB7E3), 'dd 22 05', lambda s: jmp(s['wide_lb7e3'])),
        ((0, 0xBB72), 'd9 22 05', lambda s: jmp(s['wide_lbb72'])),
        ((0, 0xEB3E), 'be 22 05', lambda s: jmp(s['wide_leb3e'])),
        # The game's searches for a free slot among its own objects' (a held handler's shot takes
        # one the original leaves free: it goes when the game's make wants the slot) and its scans
        # for a kind there.
        ((0, 0x8CB0), 'b9 c8 04', lambda s: jmp(s['wide_l8cb0'])),
        ((0, 0x8CBC), 'b9 c8 04', lambda s: jmp(s['wide_l8cbc'])),
        ((0, 0x8E38), 'bd c8 04', lambda s: jmp(s['wide_l8e38'])),
        ((0, 0x8EAC), 'bd c8 04', lambda s: jmp(s['wide_l8eac'])),
        ((0, 0xA9D7), 'b9 c8 04', lambda s: jmp(s['wide_la9d7'])),
        ((0, 0xE135), 'bd c8 04', lambda s: jmp(s['wide_le135'])),
        ((0, 0x8DD6), 'b9 c8 04', lambda s: jmp(s['wide_l8dd6'])),
        ((0, 0xAAF0), 'bd c8 04', lambda s: jmp(s['wide_laaf0'])),
        ((0, 0xCC5D), 'b9 c8 04', lambda s: jmp(s['wide_lcc5d'])),
        ((0, 0xE145), 'bd c8 04', lambda s: jmp(s['wide_le145'])),
    ]),
    # Asleep enemies (the tint's and the slotless sleepers' bits read by the code): the object
    # loop's call of a handler (JSR $8A40).
    # Edge spawns: the generator's x at the right edge, the left one, and across the top or
    # bottom edge (bank 0 $A5E1's paths).
    ('margin_edge_spawns', 'Edge enemies come in at the widescreen edge',
     'Ennemis des bords n\u00e9s au bord du widescreen', [
        ((0, 0xA667), 'a5 49 18 69 18', lambda s: jmp(s['wide_gen_r'])),
        ((0, 0xA67A), 'a5 49 38 e9 18', lambda s: jmp(s['wide_gen_l'])),
        ((0, 0xA60D), 'a5 49 18 65 04 9d ba 03 a5 4a 69 00 9d 8c 04',
         lambda s: jmp(s['wide_gen_v'])),
        # The band of the objects the game makes itself (CFCF's test across, from its LDA $048C,X:
        # the CMP # at $CFFF takes 2 cycles), widened by OM so the generator's objects keep the
        # game's slack.
        ((0, 0xCFF8), 'bd 8c 04 e5 4a f0 12 c9 01 f0 0a c9 ff d0 0d a5 5b 10 09 30 04 a5 5b 30 03',
         lambda s: jmp(s['wide_cfcf'])),
    ]),
]
# The game's code the hack relies on: (place, length): the band's ways out, the emitters' paths,
# the spawner's passes and its make, the handlers' call, the music.
CHECKS = [((3, 0xFA9B), 0x0E), ((3, 0xFB87), 0x03), ((3, 0xFBCB), 0x03), ((3, 0xFC78), 0x03),
          ((3, 0xFCBF), 0x03), ((3, 0xFB59), 0x08), ((3, 0xFC4A), 0x0E),
          ((0, 0xD011), 0x06), ((2, 0xF024), 0x03), ((2, 0xF12A), 0x03), ((2, 0xEDEF), 0x03),
          ((2, 0xEF0C), 0x03), ((2, 0xF23E), 0x0D), ((0, 0x8A40), 0x03), ((0, 0xB700), 0x03), ((0, 0xA61C), 0x03), ((3, 0xFA56), 0x05),
          ((2, 0xF243), 0x08), ((0, 0xBC08), 0x05),
          ((0, 0xBC05), 0x06)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's call of bank 2's frame (JSR $BC05, Y = $0F).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((0, 0x8852), '20 05 bc', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the playing frame's last call (JSR $CED4), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        ((0, 0x885C), '20 d4 ce', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the hurt routine's test of the blinking after a hit (bank 0 $E32A,
    # LDA $FC / BNE: every enemy, shot and hurting place goes through $E328) made a constant, as
    # during the game's own blinking; the drain of the life that bank 1 $B553 takes every 64 or
    # 128 frames ($B445, SBC $5B made SBC #$00).
    ('invincible', 'Invincible', 'Invincible', [
        ((0, 0xE32A), 'a5 fc', 'a9 01'),
        ((1, 0xB448), 'e5 5b', 'e9 00'),
    ]),
    # Level select: Select while paused starts the next level (src/wide.s wide_level).
    ('level_select', 'Level select (pause, then Select: next level)',
     'Choix du niveau (pause, puis Select : niveau suivant)', [
        ((0, 0xB21C), 'a5 17 29 10', lambda s: jmp(s['wide_level'])),
        ((0, 0xB848), '20 bd c8', lambda s: jsr(s['wide_area'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (AxROM: places in 32 KiB banks, the pack's in 16 KiB ones).

import os
import shutil
import subprocess
import sys
import zlib


PACK_START = 0x2000
PACK_SIZE = 0x1000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def pack_place(place):
    """The pack's place: the 16 KiB bank and the CPU address (its low 14 bits the offset)."""
    bank, address = place
    assert address >= 0x8000, hex(address)
    return bank * 2 + (address >> 14 & 1), address


def offset_of(place):
    bank, address = place
    return bank * 0x8000 + (address - 0x8000)


def new_bytes(value, sym):
    """A hook's new bytes: bytes, a hex string, or a function of the symbols."""
    if callable(value):
        value = value(sym)
    if isinstance(value, str):
        value = bytes.fromhex(value)
    return bytes(value)


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    # The zone's code: the resident 2 KiB and page 0's 2 KiB (file $0000-$0FFF), the unshown rest
    # of page 0 ($1000-$1FFF), page 1 (file $2000, shown at $2800-$2FFF while its calls run).
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        '         GAP: start = $0000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE1: start = $2800, size = $0800, fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; PAGE1: load = PAGE1, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + [a for d in defines for a in ('-D', d)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    name, region, moved, defines, _ = BUILD
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(list(defines) + extra + site_defines(data, moved))
    assert sym['wide_end'] <= 0x3000, f'page 0 ends at {sym["wide_end"]:04X}'
    page1 = sym['p1_end'] - 0x2800
    assert page1 <= 0x800, f'page 1 takes {page1} bytes'
    for label in RESIDENT:
        assert sym[label] < 0x2800, f'{label} at {sym[label]:04X}: page 1 calls it, it must be resident'
    used = 0x2000 + ((page1 + 0xFF) & ~0xFF)
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        if isinstance(place[1], str):
            place, original = place[0], bytes.fromhex(place[1])
            new = new + bytes([NOP]) * (len(original) - len(new))
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        AUDIT.append((place, len(original), new[0]))
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        at = moved.get(place, place)
        core.check(*pack_place(at if isinstance(at[1], int) else at[0]), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in OPTIONS + AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Savestates: a state made without the hack goes on with it. One made with it is not offered
    # without it: the slotless records and the reserve hold list entries whose made flags are
    # set ($0700) with no object in a slot, so the original would never make them again (items
    # lost), and the margins' asleep enemies would act at once, as TMNT II and III.
    result.states(to_off=False, to_on=True)
    if os.environ.get('WIDE_AUDIT'):
        audit(data)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code), page 0 to {sym["wide_end"]:04X}, '
          f'page 1 {page1}, pack CRC {zlib.crc32(built):08X}')


# The routines page 1's code calls: in the resident 2 KiB ($2000-$27FF), shown with any page.
RESIDENT = ('slot_margin', 'is_mown', 'is_asleep', 'free_slot', 'in_wide_view', 'outside_band', 'zero_a', 'own_slot', 'free_own',
            'p1_end_of_resident')
# The game's branches a hook's code stands in for, each charged with its own cycles taken (3, or
# 4 across a page): (hook place, the branch's offset from it).
BRANCHES = [((3, 0xFA83), 0x02), ((3, 0xFA83), 0x04), ((3, 0xFA83), 0x08), ((3, 0xFA83), 0x0C),
            ((3, 0xFA83), 0x0E), ((3, 0xFA83), 0x20), ((3, 0xFA83), 0x24),
            ((2, 0xEDC6), 0x02), ((2, 0xEDCD), 0x02), ((0, 0x8A00), 0x03), ((0, 0xD71C), 0x03),
            ((0, 0xD7FE), -0x02), ((2, 0xED9B), 0x03),
            ((0, 0xCFF8), 0x05), ((0, 0xCFF8), 0x09), ((0, 0xCFF8), 0x0D), ((0, 0xCFF8), 0x11),
            ((0, 0xCFF8), 0x13), ((0, 0xCFF8), 0x17)]


def site_defines(data, moved):
    """Each hook's place in this build (S_<bank>_<USA address>, its return after the replaced
    bytes being the hook's own), the target of a replaced JMP or JSR (T_..), and the cycles of the
    game's branches the hooks stand in for, taken (TK_<bank>_<USA address>_<offset>)."""
    out = []
    def at(place):
        m = moved.get(place, place)
        return m[0] if isinstance(m[1], str) else m
    for _, _, _, places in OPTIONS + AIDS:
        for place, original, _ in places:
            bank, address = at(place)
            key = f'{place[0]}_{place[1]:04X}'
            out.append(f'S_{key}={address}')
            op = data[offset_of((bank, address))]
            if op in (0x4C, 0x20):
                o = offset_of((bank, address))
                out.append(f'T_{key}={data[o + 1] | data[o + 2] << 8}')
    for place, off in BRANCHES:
        bank, address = at(place)
        a = address + off
        b = data[offset_of((bank, a)) + 1]
        target = a + 2 + (b - 256 if b > 127 else b)
        assert data[offset_of((bank, a))] in (0x10, 0x30, 0x50, 0x70, 0x90, 0xB0, 0xD0, 0xF0), (place, off)
        cost = 3 + ((target >> 8) != ((a + 2) >> 8))
        out.append(f'TK_{place[0]}_{place[1]:04X}_{off & 0xFF:02X}={cost}')
    return out


AUDIT = []


def first_cycles(op):
    """An instruction's fewest cycles (no page crossed, a branch not taken)."""
    if op in (0x20, 0x60, 0x40):
        return 6
    if op in (0x4C,):
        return 3
    if op in (0x6C,):
        return 5
    if op in (0x08, 0x48):
        return 3
    if op in (0x28, 0x68):
        return 4
    lo, hi = op & 0x1F, op >> 5
    rmw = (op & 3) == 2 and hi in (0, 1, 2, 3, 6, 7) and lo in (0x06, 0x0E, 0x16, 0x1E)
    store = hi == 4 and lo not in (0x00, 0x08, 0x0A, 0x10, 0x18, 0x1A)
    base = {0x01: 6, 0x05: 3, 0x09: 2, 0x0D: 4, 0x11: 5, 0x15: 4, 0x19: 4, 0x1D: 4,
            0x04: 3, 0x0C: 4, 0x14: 4, 0x1C: 4, 0x06: 3, 0x0E: 4, 0x16: 4, 0x1E: 4,
            0x00: 2, 0x02: 2, 0x10: 2, 0x08: 2, 0x18: 2, 0x0A: 2, 0x1A: 2}.get(lo, 2)
    if rmw:
        return base + 2 + (1 if lo == 0x1E else 0)
    if store and lo in (0x11, 0x19, 0x1D):
        return base + 1
    return base


def audit(data):
    """Every byte that a branch, JMP or JSR in the hooked banks could land on inside a hook's
    patched bytes but its first: printed for a look in the disassembly (WIDE_AUDIT=1)."""
    branches = {0x10, 0x30, 0x50, 0x70, 0x90, 0xB0, 0xD0, 0xF0}
    for (bank, address), length, patch in AUDIT:
        inside = range(address + 1, address + length)
        b = data[bank * 0x8000:(bank + 1) * 0x8000]
        first = first_cycles(b[address - 0x8000])
        need = {0x20: 6, 0x4C: 3}.get(patch)
        if need and first < need:
            print(f'audit: bank {bank} ${address:04X} first instruction {b[address - 0x8000]:02X} '
                  f'{first} cycles, shorter than the patch\'s {need}')
        for i in range(len(b) - 2):
            src = 0x8000 + i
            if address <= src < address + length:
                continue
            op = b[i]
            if op in branches:
                tgt = src + 2 + (b[i + 1] - 256 if b[i + 1] > 127 else b[i + 1])
            elif op in (0x4C, 0x20):
                tgt = b[i + 1] | b[i + 2] << 8
            else:
                continue
            if tgt in inside:
                print(f'audit: bank {bank} ${src:04X} {op:02X} -> ${tgt:04X} inside the hook '
                      f'${address:04X}+{length}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
