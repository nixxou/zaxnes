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
  and the row above the first visible one is filled.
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
  game's frame time. Each hook gives back the cycles of the game's code it stands in for, on the
  path the game would take: `$501E` (CHARGE, the machine runs them at once) where the hook's own
  timed instructions (its `JSR` or `JMP` at the patched place, the `NOP`s after it) are shorter,
  `$5020` (DEBT, the machine stays held as long once the zone is left) where they are longer. The
  band test (`$FA87`) charges the game's path for the high byte and the low byte it is given
  (`band_cost`: 7 to 13 cycles less the `JMP`); the spawner's dispatches (`$EDC6`, `$EDCD`) the
  game's `LDA`/`BEQ`/`JMP` path; the sprites' ends (`STY $68 / RTS`) 6; the make's `LDA $0700,Y /
  ORA $AD` (debt 3), the spawner's start (debt 4), the wrap's hide (debt 3), the build's start
  (debt 3), the state's dispatch (debt 3), the pause's letters (debt 2), the nearness test (debt
  4), the generator's three places (debts 3 and 3, charge 14), the level select's test (debt 3)
  and the area's load (debt 4). The hooks that replace a `JSR` by a `JSR` (`$8830`, `$8852`,
  `$885C`, `$81B6`, `$8A20`) cost what the game's did: their `JMP` to the game's routine is held.
  Each hook starts with `hold_in`: a state made without the pack and loaded with it has the
  timeless bit off (the reset that sets it never ran), so the first hook sets it and gives back
  the 26 cycles it ran before (debt). The game's routines the hack runs for what the original
  does not have run held too (`$501F`, the hold kept through the game's code; a charge or a
  debt inside it is not taken; the holds nest, counted in `WV_HD`): the
  spawner's margin passes, the handlers of the list's enemies in the margins, the late pass and
  the reserve's makes. So with an objects' margin of 0 every frame runs cycle for cycle as the
  original's, and with one the margins' work takes no time before the status bar's split.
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
  - the sprite builder's band becomes `[-OM - 16, 256 + 16 + OM)` (`$FA87`, `wide_band`, its
    limits worked out once a frame in `wide_frame`); an object in the game's own band is drawn at
    once, one in a margin is deferred and drawn after the screen's objects, in a second pass
    through the game's `$FA77` run held after the status bar's split (`wide_late`, at the pad's
    call `$81B6`; the page is sent at the next NMI), so
    the margins' objects never push the screen's out of the 64-sprite page (the game alternates
    its slot order, `$F9CB`);
  - an object across an edge is drawn by the game's own edge path first (`$FB87`, `$FBCB`,
    `$FC78`, `$FCBF`, timed: the game's cost, its sprites past the edge hidden), then, held, by
    the game's own loop for an object on the screen (`$FB3F`, flipped `$FC2D`; `wide_emit_*` at
    `$FB23`, `$FC0F`) over the same sprites, its high byte kept aside: at the loop's
    end (`wide_oend`, at its `STY $68 / RTS`, `$FB67`, `$FB74`, `$FB84`, `$FC58`, `$FC65`,
    `$FC75`) its sprites' high bytes and tint go into `WIDE_SPRHI` (the page `$02`, `$5007` bit 5),
    the ones whose x crosses into the next 256 (`$FB7B`, `$FC6C`, `wide_wrap_*`) one on or one
    back, or hidden past the margin; a 0-path sprite that wraps is drawn in the margin instead of
    hidden, written by the hook on the hide's own cycles;
  - an object in a margin that the original has (a generator's flyer) is flagged off the screen
    as the original flags it (`$057C`, the band's `$FA9B`; the second pass's draw, which writes
    it, gives it back), so its handler and Kuros' collision loop see what they see in the
    original;
  - the band of the objects the game makes itself (`$CFCF`, `[-128, 384)` of the camera) stays
    the game's without edge spawns; with them it is widened by OM (`$CFFF`, `wide_cfcf`, below);
  - the objects the original does not have: the list's enemies in the margins (slots
    `$13`-`$1A` outside `[-16, 272)`), Kuros' item shot past the screen's edge with
    `kuros_attacks_4_3` off, and what a held handler makes (an enemy's shot, a drop: marked
    `WV_XTRA` while they live). Their iterations of the game's per-object loops run held, each
    charged as the original's empty slot there: the object loop's slot (`$8A00`, `wide_slot`, on
    to the handler held: `wide_ai` at `$8A20` swaps the handler's return address on the stack for
    `ai_back`, which ends the hold, marks what it made and goes on to `$8A23`, the stack as deep as
    the game's), Kuros' collision loop (`$D71C`, `$D7F9`, `wide_coll`, `wide_cnext`), the sprite
    build's calls of the object's draw (`$F9D8`, `$F9EE`, `$F9FC`, `$FA12`, `wide_sobj`), the
    spawner's removal loop (bank 2 `$ED9B`, `wide_rm`). No object waits: every handler runs each
    frame, as in the game. The late pass (the second pass and the slotless records'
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
  widened by OM on each side (`$CFFF`, `wide_cfcf`, the game's test's cycles charged), so they
  keep the game's 104 pixels of slack: without it a flyer made at camera + 408 was removed at
  once and made again every 8 frames.
- **Kuros' shots** (`kuros_attacks_4_3`, on). On: the item shot (slot 1) keeps the game's band,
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
- **The pause's letters** (`$B217`, `wide_pause`): the game writes them into sprites 1-16 itself,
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
| `margin_freeze` | 5 | on | enemies made in a margin asleep until the game's own band |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `kuros_attacks_4_3` | 7 | on | Kuros' item shots unseen past the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the generator's objects made at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave two slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | on | asleep enemies are pictures and take no slot |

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
  of 271, removed at -143; over 1500 frames the original's 9 entries all made, 2 more in the
  margins, none more than 30 frames late. In level 2, the same entries (one made and collected
  between two samples in both). The reserve build with every margin spawn waiting: 9 of 9 as the
  original.
- Asleep and slotless: the records taken at the make and woken at the band (logged); the tint
  differs from the untinted picture at the margin's gem.
- Edge spawns: the generator's kind `$54` made at a distance of 408 and -150 with the option, 280
  and -22 without. With the band widened (`$CFFF`), from the eight level starts (2000 frames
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

.segment "CODE"
.org $2000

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
; code it stands in for, on the path the game would have taken (CHARGE: the machine runs them
; now; DEBT: the machine stays held as long once the zone is left, for a hook whose own timed
; instructions, its JSR and the NOPs after it, are longer than the code it replaces). The game's
; routines the hack runs for what the original does not have (the margins' spawner passes, the
; handlers of the list's enemies in the margins, the margins' late sprites, the reserve's makes)
; run held too (HOLD_ON .. HOLD_OFF; a charge or a debt inside such a hold is not taken). The
; game keeps its own frame timing: at an objects' margin of 0 its frames run cycle for cycle as
; the original's, and the margins' work costs none of the frame's time before the status bar's
; split.
.macro CHARGE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
.macro DEBT n
    PHP
    PHA
    LDA      #n
    STA      WIDE_DEBT
    PLA
    PLP
.endmacro
; The holds nest (a held pass draws an object whose draw holds again): WV_HD counts them, the
; hold ends with the outermost (HOLD_OFF); HOLD_RESET ends any (the frame's start, a held
; handler that left its own way).
WV_HD           = EXT + $2F8
; A hook's entry (JSR hold_in): the zone's timeless bit ($5007 bit 6) set when it is not yet (a
; state made without the pack: the reset that sets it never ran), the cycles run before it (JSR
; 6, PHP 3, PHA 3, LDA abs 4, AND # 2, BNE 2, LDA # 2, STA abs 4: 26) given back with a debt.
; Timeless, all of it is free. A and the flags kept.
.macro HOLD_IN
    JSR      hold_in
.endmacro
.macro HOLD_ON
    PHP
    PHA
    INC      WV_HD
    LDA      #$01
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro
.macro HOLD_OFF
    PHP
    PHA
    DEC      WV_HD
    BNE      *+7                    ; (past the LDA and the STA: a hold around this one goes on)
    LDA      #$00
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro
.macro HOLD_RESET
    PHP
    PHA
    LDA      #$00
    STA      WV_HD
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro

; The frame's settings (the component margin_enemies; bank 0 $8830, in place of JSR $B700, each
; NMI of a playing frame and of the frames of the level's end and the shops): the margin asked
; for again, the objects' margin of this frame, no overclock (no_slowdown's hook, later in the
; frame, asks for its own); then the game's music.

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
WV_NDEF         = EXT + $20C    ; the margins' objects deferred to it, and their slots
WV_DEFER        = EXT + $2C0    ; (30 at most: $32C0-$32DD)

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

wide_frame:
    HOLD_IN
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
    JSR      band_limits            ; then Kuros' item shot's (slot 1, its own margin)
    STA      WV_LIMR
    STY      WV_LIML
    LDX      #$01
    JSR      slot_margin
    TAY
    JSR      band_limits
    STA      WV_LIMR1
    STY      WV_LIML1
    LDA      #$00                   ; no overclock (the hack's time is held, no_slowdown's
    STA      WIDE_OVERCLOCK         ; hook, later in the frame, asks for its own)
    LDA      WV_SA
    LDX      WV_SX
    LDY      WV_SY
    PLP
    JMP      MUSIC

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

; No slowdown (the component no_slowdown): the NMI's call of bank 2's frame ($8852, in place of
; JSR $BC05, Y = $0F kept): nearly a frame more of CPU time (overclock 255).
wide_clock:
    HOLD_IN
    LDA      #$FF
    STA      WIDE_OVERCLOCK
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
; margin) first, then the game's own (a margin's entry missed or refused there is made at the
; game's edge, as in the original), and widens the sprite builder's band by OM, the sprites of an
; object in a margin drawn there with their high bytes. CFCF, the band of the objects the game
; makes itself ([-128, 384) of the screen), stays the game's: it holds the wide view and more.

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

; The sprite builder's band past the screen (bank 3 $FA87, in place of its tests of a distance
; whose high byte is not 0, its BEQ $FAA9 kept; A the high byte, Y the low byte): on to $FAA9
; (drawn) or $FA9B (off the screen). The game's test's cycles charged (band_cost), on the path
; it takes for this distance.
wide_band:
    HOLD_IN
    STA      WV_SA
    JSR      band_cost
    STA      WIDE_CHARGE
    LDA      WV_SA
    CPX      #$01                   ; Kuros' item shot: its own limits (kuros_attacks_4_3)
    BEQ      @shot
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @off
    CPY      #$F0                   ; left: in the game's band from $F0, the margin's from
    BCS      @draw                  ; $F0 - OM (WV_LIML, worked out once a frame)
    CPY      WV_LIML
    BCS      @margin
@off:
    JMP      G_FA9B
@right:
    CPY      #$10                   ; right: in the game's band below $10, the margin's below
    BCC      @draw                  ; $10 + OM (WV_LIMR)
    CPY      WV_LIMR
    BCS      @off
@margin:
    LDA      WV_PASS2               ; the second pass: the margins' objects drawn now
    BNE      @draw
    JSR      is_extra               ; in a margin: drawn after the screen's objects (the late
    BCS      :+                     ; pass, held); flagged off the screen as the original flags
    LDA      #$01                   ; it ($FA9B), but for an object the original does not have
    STA      R_057C,X               ; (kept there: the spawner would remove an enemy of the
:   TXA                             ; list); the game's way charged (LDA # 2, STA abs,X 5, RTS 6)
    LDY      WV_NDEF
    STA      WV_DEFER,Y
    INC      WV_NDEF
    CHARGE   13
    RTS
@draw:
    JMP      G_FAA9
@shot:
    CMP      #$01
    BEQ      @shotr
    CMP      #$FF
    BNE      @off
    CPY      #$F0
    BCS      @draw
    CPY      WV_LIML1
    BCS      @margin
    BCC      @off
@shotr:
    CPY      #$10
    BCC      @draw
    CPY      WV_LIMR1
    BCS      @off
    BCC      @margin

; The cycles of the game's band test ($FA87-$FAA7, A the high byte in WV_SA, Y the low byte)
; less the hook's JMP (3): A = 1, 11 drawn (Y below $10) or 13 off; A = $FF, 11 drawn (Y $F0
; and up) or 12 off; any other high byte 7 (positive) or 8 (negative), off.
band_cost:
    LDA      WV_SA
    BMI      @neg
    CMP      #$01
    BEQ      @one
    LDA      #4
    RTS
@one:
    LDA      #8
    CPY      #$10
    BCC      :+
    LDA      #10
:   RTS
@neg:
    CMP      #$FF
    BEQ      @ff
    LDA      #5
    RTS
@ff:
    LDA      #8
    CPY      #$F0
    BCS      :+
    LDA      #9
:   RTS

; The sprite build's start (bank 3 $F9CB, in place of LDA $0A / AND #$01, its BEQ kept): the high
; bytes kept per sprite page, the page's cleared.
wide_spr_start:
    HOLD_IN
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
    DEBT     3                      ; LDA zp 3, AND # 2 against the JSR 6 and its NOP 2
    LDA      R_000A
    AND      #$01
    RTS

; An object's sprites. The game has three paths by the high byte of the object's x on the screen
; ($5B: 0 on it, $FF or 1 across an edge), each twice (flipped: $FC27). X is the object, Y its
; first sprite's place in the page, ($64),Y its sprites (tile, y, x, attributes), $46 its y on
; the screen, $5B:$44 its x, $92 the attributes' bits.
;
; An object across an edge (bank 3 $FB23, $FB26, $FC0F, $FC12, in place of the JMPs to the
; game's paths): with no objects' margin, those paths. With one, the game's own path for an object
; on the screen ($FB3F, flipped $FC2D), its fast loop, with the object's high byte kept aside
; (WV_BASEHI): the sprites take it, written at the object's end (`wide_oend`, at the paths'
; STY $68 / RTS), but for the ones whose x crosses into the next 256 ($FB7B, $FC6C: the high byte
; one on or one back, kept in WV_WRAPI/WV_WRAPH). A sprite past the wide view keeps its place
; (off the picture). The per-sprite work stays the game's.
WV_BASEHI       = EXT + $20D    ; the object's high byte (0: an object on the screen)
WV_NWRAP        = EXT + $20E    ; the sprites crossing a 256 boundary, and their high bytes
WV_END          = EXT + $20F
WRAP_MAX        = 16
WV_WRAPI        = EXT + $2A0    ; ($32A0-$32AF)
WV_WRAPH        = EXT + $2B0    ; ($32B0-$32BF)
WV_SPR0         = EXT + $2EF    ; the object's first sprite, for the held pass
wide_emit_nl:
    HOLD_IN
    LDA      WV_OM
    BNE      :+
    JMP      G_FB87
:   STY      WV_SPR0                ; the game's own path first, timed (its RTS back
    JSR      G_FB87                 ; here); then its on-screen loop held, the high bytes
    JMP      emit_n
wide_emit_nr:
    HOLD_IN
    LDA      WV_OM
    BNE      :+
    JMP      G_FBCB
:   STY      WV_SPR0                ; the game's own path first, timed (its RTS back
    JSR      G_FBCB                 ; here); then its on-screen loop held, the high bytes
emit_n:
    LDY      WV_SPR0
    HOLD_ON
    JSR      obj_start
    JSR      G_FB3F
    HOLD_OFF
    RTS
wide_emit_fl:
    HOLD_IN
    LDA      WV_OM
    BNE      :+
    JMP      G_FC78
:   STY      WV_SPR0                ; the game's own path first, timed (its RTS back
    JSR      G_FC78                 ; here); then its on-screen loop held, the high bytes
    JMP      emit_f
wide_emit_fr:
    HOLD_IN
    LDA      WV_OM
    BNE      :+
    JMP      G_FCBF
:   STY      WV_SPR0                ; the game's own path first, timed (its RTS back
    JSR      G_FCBF                 ; here); then its on-screen loop held, the high bytes
emit_f:
    LDY      WV_SPR0
    HOLD_ON
    JSR      obj_start
    JSR      G_FC2D
    HOLD_OFF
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

; The end of an object's sprites (bank 3 $FB67, $FB74, $FB84, flipped $FC58, $FC65, $FC75, in
; place of STY $68 / RTS): for an object across an edge, its sprites' high bytes (and the tint),
; then the crossing ones'. The STY 3 and RTS 6 charged against the hook's JMP 3.
wide_oend:
    HOLD_IN
    CHARGE   6
    STY      R_0068
    LDA      WV_BASEHI
    BNE      :+
    STA      WV_NWRAP
    RTS
:   STY      WV_END
    LDX      WV_SPRITE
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
    LDY      R_0068
    RTS

; A sprite whose x crosses into the next 256 (bank 3 $FB7B normal, $FC6C flipped, in place of
; LDA #$F8 / STA $01FE,Y; A its x's low byte, Y at its x offset): its high byte the object's one
; on or one back (by the offset's sign); drawn (on to the store at $FB59 or $FC4A) when it is on
; the screen or within the margin, else hidden as the game hides it.
wide_wrap_n:
    HOLD_IN
    STX      WV_SLOT
    LDX      WV_OM
    BNE      :+
    JMP      wrap_hide
:   STA      WV_LO
    LDX      #$01                   ; the side: the offset's sign (positive: right)
    LDA      (R_0064),Y
    BPL      :+
    LDX      #$FF
:   TXA
    CLC
    ADC      WV_BASEHI
    STA      WV_HI
    JSR      wrap_test
    BCC      :+
    JMP      wrap_hide
:
    DEBT     3                      ; the game's store ($FB59-$FB64, its INYs left to $FB80's)
    LDX      WV_SLOT                ; here, on the hide's cycles: LDA # 2, STA abs,Y 5 against
    LDA      WV_LO                  ; the JSR 6 and its two NOPs 4
    STA      R_0201,Y
    INY
    LDA      (R_0064),Y
    ORA      R_0092
    STA      R_01FF,Y
    DEY
    RTS

wide_wrap_f:
    HOLD_IN
    STX      WV_SLOT
    LDX      WV_OM
    BNE      :+
    JMP      wrap_hide
:   STA      WV_LO
    LDX      #$01                   ; the side: the offset's sign less (positive: left)
    LDA      (R_0064),Y
    BMI      :+
    LDX      #$FF
:   TXA
    CLC
    ADC      WV_BASEHI
    STA      WV_HI
    JSR      wrap_test
    BCC      :+
    JMP      wrap_hide
:
    DEBT     3                      ; the game's store ($FC4A-$FC55), as above
    LDX      WV_SLOT
    LDA      WV_LO
    STA      R_0201,Y
    INY
    LDA      (R_0064),Y
    EOR      R_0092
    STA      R_01FF,Y
    DEY
    RTS

wrap_hide:                          ; the game's hide (LDA # 2, STA abs,Y 5) against the
    DEBT     3                      ; JSR 6 and its two NOPs 4
    LDX      WV_SLOT
    LDA      #$F8
    STA      R_01FE,Y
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

; The spawner's pass across (bank 2 $EDC6, in place of LDA $42 / BEQ $EDD4 / JMP $F024, $EDD4
; JMP $F12A): the game's pass, its dispatch charged (LDA zp 3, then BEQ 2 and JMP 3 to $F024, or
; BEQ 3 and the JMP 3 at $EDD4 to $F12A, against the hook's JMP 3: the pass's own RTS returns here
; as it returned to the spawner's caller); then, with an objects' margin, the edge's column with
; the camera moved out by OM (right: +OM; left: -OM), held: the game's own pass first, as in the
; original, the margin's after it.
wide_hspawn:
    HOLD_IN
    LDA      R_0042
    BEQ      @right
    CHARGE   5
    JSR      G_F024
    JMP      @margin
@right:
    CHARGE   6
    JSR      G_F12A
@margin:
    LDA      WV_OM
    BEQ      @done
    HOLD_ON
    JSR      camera_keep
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
    JSR      camera_back
    HOLD_OFF
@done:
    RTS

; The spawner's pass down or up (bank 2 $EDCD, in place of LDA $43 / BEQ $EDEF / JMP $EF0C):
; the game's pass, its dispatch charged (LDA zp 3, then BEQ 2 and JMP 3 to $EF0C or BEQ 3 to
; $EDEF, against the hook's JMP 3); then, with an objects' margin, held, the edge's row with the
; camera moved by -OM (at 0 at least) and by +OM (at the level's last camera, its width less a
; screen, at most), which together cover the wide view.
wide_vspawn:
    HOLD_IN
    LDA      R_0043
    BEQ      @up
    CHARGE   5
    JSR      G_EF0C
    JMP      @margin
@up:
    CHARGE   3
    JSR      G_EDEF
@margin:
    LDA      WV_OM
    BEQ      @done
    HOLD_ON
    JSR      camera_keep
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
    JSR      camera_back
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
    JSR      camera_back
    HOLD_OFF
@done:
    RTS
vspawn_game:
    LDA      R_0043
    BEQ      :+
    JMP      G_EF0C
:   JMP      G_EDEF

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

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An enemy of the list made out of
; the game's band ([-16, 272) of the camera, where the original makes them) waits, its handler
; not run, until it reaches that band; its sprites greyed with the tint. It is kept by its list
; entry: a slot the game reuses for something else is never asleep.

WV_SLEEP        = EXT + $210    ; per slot ($13-$1A at $3223-$322A): 1 asleep
WV_SENTRY       = EXT + $230    ; per slot: its list entry
WV_SSTATE       = EXT + $250    ; per slot: its state while asleep (0: not seen yet)

; The make of an entry (bank 2 $F24B, in place of LDA $0700,Y / ORA $AD; X the slot, Y the
; entry, $CB the x's high byte, ($A1),Y its low byte): asleep when out of the game's band with
; margin_freeze on.
wide_made:
    HOLD_IN
    LDA      WV_OM                  ; the fast way: no objects' margin (nothing asleep)
    BEQ      @done
    LDA      WV_WIDE                ; a margin's pass: its cells' entries past the wide view
    BEQ      :+                     ; not made (the make left; a cell is 128 pixels)
    LDA      (R_00A1),Y
    SEC
    SBC      WV_SAVEX
    STA      WV_LO
    LDA      R_00CB
    SBC      WV_SAVEXH
    STA      WV_HI
    JSR      in_wide_view
    BCC      :+
    PLA
    PLA
    RTS
:   JSR      reserve_gate           ; a margin's spawn may wait (the make left)
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_SSTATE,X
    TYA
    STA      WV_SENTRY,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_WIDE                ; the camera itself (a margin's pass moves it)
    BEQ      :+
    LDA      (R_00A1),Y                 ; its x less the camera's
    SEC
    SBC      WV_SAVEX
    STA      WV_LO
    LDA      R_00CB
    SBC      WV_SAVEXH
    JMP      :++
:   LDA      (R_00A1),Y
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      R_00CB
    SBC      CAMERA_X_HIGH
:   JSR      outside_band
    BCC      @done
    LDA      #$01
    STA      WV_SLEEP,X
@done:
    DEBT     3                      ; LDA abs,Y 4, ORA zp 3 against the JSR 6 and its two NOPs 4
    LDA      R_0700,Y
    ORA      R_00AD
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

; The objects the original does not have: the list's enemies in the margins (slots $13-$1A
; outside [-16, 272) of the camera: the spawner makes them there and removes them past it), Kuros'
; item shot past the screen's edge (slot 1, with kuros_attacks_4_3 off), and the objects those
; make (an enemy's shot, its drop: marked WV_XTRA when a held handler makes them, as long as
; they live). Their iterations of the game's per-object loops run held, and each loop charges
; what the original's empty slot costs there: the object loop ($8A00), Kuros' collisions ($D71C,
; $D7F9), the sprite build's calls ($F9D8, $F9EE, $F9FC, $FA12), the spawner's removal ($ED9B).
; With an objects' margin of 0 there are none. C set for slot X; X and Y kept.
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

; The object loop's slot (bank 0 $8A00, in place of LDA $04C8,X / BEQ $8A23): an empty slot as
; the game's (back to $8A23, the LDA 4 and BEQ 3 against the JSR 6); a live one as the game's
; (the LDA 4 and BEQ 2 against the JSR 6 and the NOPs 4); an object the original does not have,
; with the loop's way to its handler (no $7B freeze, $0450 not negative), held from here to its
; handler's end (wide_ai, ai_back), charged as the original's empty slot.
WV_SY0          = EXT + $2F7
wide_slot:
    HOLD_IN
    STY      WV_SY0
    LDA      OBJ_STATE,X
    BNE      @live
    STA      WV_XTRA,X              ; the slot freed: its mark gone
    PLA
    PLA
    CHARGE   1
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
    LDY      WV_SY0
    TXA
    CLC
    ADC      #$01
    STA      WV_HELDX
    CHARGE   1
    HOLD_ON
    LDA      OBJ_STATE,X
    RTS
@skip:                              ; $7B: no handler this frame, as the original's empty slot
    LDY      WV_SY0
    PLA
    PLA
    CHARGE   1
    JMP      G_8A23
@game:
    LDY      WV_SY0
    DEBT     4
    LDA      OBJ_STATE,X
    RTS

; The object loop's call of a handler (bank 0 $8A20, in place of JSR $8A40, X the slot; A, Y and
; the flags kept for the handler): not run while asleep; it wakes in the game's band. With an
; objects' margin the handler's RTS comes back here (its return address on the stack swapped, the
; stack as deep as the game's, the RTS timed as the game's), the objects it made marked (WV_XTRA)
; when it ran held, and on to the loop ($8A23). A held slot (wide_slot) runs all of it held.
WV_SLOT2        = EXT + $2E9
WV_RETL         = EXT + $2EA    ; the loop's return address (less 1), while a handler runs
WV_RETH         = EXT + $2EB
WV_SP           = EXT + $2EC    ; ai_back's flags
wide_ai:
    HOLD_IN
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
    BNE      @wake
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    JSR      outside_band
    BCS      @sleep
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      @go
@sleep:
    JSR      slotless_capture       ; a slotless sleeper: kept as a picture, its slot freed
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
; with JMP $D7F9): an empty slot as the game's (LDY 4, BEQ 3, JMP 3 against the JSR 6); a live
; one as the game's (LDY 4, BEQ 2 against the JSR 6 and the NOPs 4); an object the original does
; not have tested held, to the loop's next slot (wide_cnext), charged as an empty slot.
; A taken branch across a page takes a cycle more: the empty slot's BEQ in Europe and Japan
; (COLL_EMPTY 5), the loop's end's BEQ in the USA builds (CN_END 2).
.ifndef COLL_EMPTY
COLL_EMPTY      = 4
.endif
.ifndef CN_END
CN_END          = 2
.endif
wide_coll:
    HOLD_IN
    LDY      OBJ_STATE,X
    BNE      @live
    PLA
    PLA
    CHARGE   COLL_EMPTY
    JMP      G_D7F9
@live:
    JSR      is_extra
    BCC      @game
    CHARGE   COLL_EMPTY
    LDA      #$01
    STA      WV_CHELD
    HOLD_ON
    LDY      OBJ_STATE,X
    RTS
@game:
    DEBT     4
    LDY      OBJ_STATE,X
    RTS

; Its next slot (bank 0 $D7F9, in place of INX / CPX #$1E / BEQ $D801, JMP $D71C after it): the
; game's INX 2, CPX 2, BEQ 2 or 3 against the JSR 6 and the NOPs 4, or (a held slot's, the JSR
; held) against the NOPs alone; A kept.
wide_cnext:
    HOLD_IN
    STA      WV_SA2
    LDA      WV_CHELD
    BEQ      @timed
    LDA      #$00
    STA      WV_CHELD
    HOLD_OFF
    INX
    CPX      #$1E
    BEQ      @endh
    CHARGE   2
    LDA      WV_SA2
    RTS
@endh:
    PLA
    PLA
    CHARGE   CN_END + 6
    LDA      WV_SA2
    JMP      G_D801
@timed:
    INX
    CPX      #$1E
    BEQ      @end
    DEBT     4
    LDA      WV_SA2
    RTS
@end:
    PLA
    PLA
    CHARGE   CN_END
    LDA      WV_SA2
    JMP      G_D801

; The sprite build's call of an object's draw (bank 3 $F9D8, $F9EE, $F9FC, $FA12, in place of
; JSR $FA56, A the object's state): the game's; for an object the original does not have, held,
; the LDA 4 and BEQ 3 of its empty slot against the LDA 4, BEQ 2 and JSR 6 (debt 5).
wide_sobj:
    HOLD_IN
    STA      WV_SA2
    JSR      is_extra
    BCS      :+
    LDA      WV_SA2
    JMP      G_FA56
:   HOLD_ON
    LDA      WV_SA2
    JSR      G_FA56
    HOLD_OFF
    DEBT     5
    RTS

; The spawner's removal loop (bank 2 $ED9B, in place of LDA $04C8,Y / BEQ $EDB7, Y the slot): an
; empty slot as the game's (LDA 4, BEQ 3 against the JSR 6), a live one as the game's (LDA 4,
; BEQ 2 against the JSR 6 and the NOPs 4); an enemy of a margin not flagged off the screen (the
; band keeps it there) skipped as the original's empty slot; one flagged goes, as the game's.
.ifndef RM_EMPTY
RM_EMPTY        = 1             ; the empty slot's BEQ 3 (Japan: 4, across a page) and LDA 4 less 6
.endif
wide_rm:
    HOLD_IN
    LDA      OBJ_STATE,Y
    BEQ      @empty
    LDA      R_057C,Y
    BNE      @game
    STX      WV_SX2
    TYA
    TAX
    JSR      is_extra
    LDX      WV_SX2
    BCC      @game
@empty:
    PLA
    PLA
    CHARGE   RM_EMPTY
    LDA      #$00
    JMP      G_EDB7
@game:
    DEBT     4
    LDA      OBJ_STATE,Y
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The game's generator (bank 0 $A5E1, from the handlers of a
; level's flying things: $A410-$A41D by $0629, $8F40, $AB04) makes an object at the screen's
; edge rather than from the list: 24 pixels past the right edge (camera + 280, $A667) or the left
; one (camera - 24, $A67A), or at the top or the bottom edge at a random x across the screen
; (camera + $04, $A60D). With the option, those are made OM further out (16-bit), at the wide
; view's edge: across, the right edge + OM or the left one - OM; at the top or the bottom, the x
; across the wide view; their slots are the generators' own, as many as in the original. The
; game's band for its objects (CFCF, [-128, 384) of the camera) stays the game's: a generator's
; object made past it (OM over 104) is kept by it only once it flies in.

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

; The right edge (bank 0 $A667, in place of LDA $49 / CLC / ADC #$18): A the low byte of
; camera + 280 + E, the carry for the game's LDA $4A / ADC #$01.
wide_gen_r:
    HOLD_IN
    DEBT     3                      ; LDA zp 3, CLC 2, ADC # 2 against the JSR 6 and two NOPs 4
    JSR      edge_margin
    CLC
    ADC      #$18
    CLC
    ADC      CAMERA_X
    RTS

; The left edge (bank 0 $A67A, in place of LDA $49 / SEC / SBC #$18): camera - 24 - E, the
; carry for the game's LDA $4A / SBC #$00 (below 0: nothing, as the game's BMI).
wide_gen_l:
    HOLD_IN
    DEBT     3                      ; LDA zp 3, SEC 2, SBC # 2 against the JSR 6 and two NOPs 4
    JSR      edge_margin
    CLC
    ADC      #$18
    STA      WV_LO
    LDA      CAMERA_X
    SEC
    SBC      WV_LO
    RTS

; The top or bottom edge's x (bank 0 $A60D, in place of LDA $49 / CLC / ADC $04 /
; STA $03BA,X / LDA $4A / ADC #$00 / STA $048C,X): camera + $04, with E camera - E + $04, and
; + 2E more for half the draws ($05 bit 7): the wide view across.
wide_gen_v:
    HOLD_IN
    CHARGE   14                     ; the game's 23 (LDA, ADC zp 3 each, CLC 2, the STA abs,X 5
    JSR      edge_margin            ; twice, LDA 3, ADC # 2) against the JSR 6 and the JMP 3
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
    RTS

; The band of the objects the game makes itself, across (bank 0 $CFFF, in place of its tests of
; a distance whose high byte is not 0, A that byte, $5B its low byte; CFCF's caller removes an
; object out of it, $ABD8/$A3DC): [-128, 384) of the camera, widened by E on each side with
; margin_edge_spawns, so a generator's object made E further out keeps the game's 104 pixels of
; slack. On to $D011 (kept) or $D014 (far), the game's test's cycles charged (cfcf_cost).
wide_cfcf:
    HOLD_IN
    STA      WV_SA
    JSR      cfcf_cost
    STA      WIDE_CHARGE
    JSR      edge_margin
    STA      WV_LO
    LDA      WV_SA
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @far
    LDA      WV_LO                  ; left: low byte $80 - E and up (E $80 and up: all)
    BMI      @keep
    LDA      #$80
    SEC
    SBC      WV_LO
    STA      WV_HI
    LDA      R_005B
    CMP      WV_HI
    BCS      @keep
@far:
    JMP      G_D014
@right:
    LDA      WV_LO                  ; right: low byte below $80 + E
    BMI      @keep
    CLC
    ADC      #$80
    STA      WV_HI
    LDA      R_005B
    CMP      WV_HI
    BCS      @far
@keep:
    JMP      G_D011

; The game's test's cycles ($CFFF-$D00F) less the hook's JMP 3: high byte 1, 10 kept (low byte
; below $80) or 11 far; $FF, 14 far (below $80) or 16 kept; any other, 9 far.
.ifndef CF_OTHER
CF_OTHER        = 6             ; (the beta's BNE, BPL and BMI here cross a page: 7, 12, 14)
CF_FFLO         = 11
CF_FFHI         = 13
.endif
cfcf_cost:
    LDA      WV_SA
    CMP      #$01
    BNE      @ff
    LDA      R_005B
    BMI      :+
    LDA      #7
    RTS
:   LDA      #8
    RTS
@ff:
    CMP      #$FF
    BNE      @other
    LDA      R_005B
    BMI      :+
    LDA      #CF_FFLO
    RTS
:   LDA      #CF_FFHI
    RTS
@other:
    LDA      #CF_OTHER
    RTS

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
; that reaches the game's band goes back into a free slot as it was made (it never ran), and wakes
; there; one past the wide view is dropped as the game drops an enemy (its made flag cleared).
; Records are dropped the same way when play stops (a death, a door, the level's end) or the
; camera jumps.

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
MADE            = R_0700 
MADE_BIT        = R_00AD 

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

; The reserve's gate, at the make (wide_made, the free slot X found, Y the entry): a margin's
; spawn with margin_reserve on and RES_KEEP slots or fewer free besides X waits as a record, the
; make left (back to the make's caller).
reserve_gate:
    LDA      WV_WIDE
    BEQ      @make
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @make
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCS      @make
    JSR      reserve_store
    PLA                             ; this call and wide_made's dropped: the make left
    PLA
    PLA
    PLA
    RTS
@make:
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

; The spawner's start (bank 2 $ED93, in place of LDA $AD / EOR #$FF / STA $5B): the records
; dropped when play stopped, the level changed or the camera jumped; the reserve's waiting
; entries made when the slots allow it; the slotless sleepers back in a slot in the game's band,
; dropped past the wide view. Then the game's.
wide_spawner:
    HOLD_IN
    LDA      WV_OM                  ; no objects' margin: the game's start, the records dropped
    BNE      :+                     ; once (records_drop returns at once when none is held)
    JSR      records_drop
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
    JSR      reserve_retry
:   LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @game
    JSR      slotless_wake
    JMP      @game
@drop:
    JSR      records_drop
@game:
    LDA      LEVEL
    STA      WV_LEVEL
    LDA      CAMERA_X
    STA      WV_LASTX
    LDA      CAMERA_X_HIGH
    STA      WV_LASTXH
@game0:
    DEBT     4                      ; LDA zp 3, EOR # 2, STA zp 3 against the JSR 6, 3 NOPs 6
    LDA      MADE_BIT
    EOR      #$FF
    STA      R_005B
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
:   LDA      WV_SLID,X
    BEQ      :+
    JSR      slotless_unmade
:   DEX
    BPL      :--
    RTS

; Slotless record X dropped: its entry's made flag cleared ($ED93's way).
slotless_unmade:
    LDA      WV_SLID,X
    TAY
    DEY
    LDA      #$00
    STA      WV_SLID,X
    LDA      MADE,Y
    BMI      :+
    LDA      MADE_BIT
    EOR      #$FF
    AND      MADE,Y
    STA      MADE,Y
:   RTS

; The reserve's entries tried again: made when more than RES_KEEP slots are free and still in a
; margin (its x past the game's band and within OM of it); dropped otherwise.
reserve_retry:
    LDA      WV_OM
    BNE      :+
    JMP      records_drop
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
    LDA      (R_00A1),Y                 ; its x less the camera's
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
    JSR      free_slots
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

; An asleep enemy (slot X, at its first asleep frame: wide_ai) kept as a slotless record, its slot
; freed; Z set when it was (no record free: Z clear, it stays asleep in its slot).
slotless_capture:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @no
    LDY      #SL_SIZE - 1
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
    LDA      #$00                   ; the slot freed
    STA      OBJ_STATE,X
    STA      WV_SLEEP,X
    RTS

; The records in the game's band back into a free slot (awake, as made); past the wide view
; dropped.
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
    BCC      :+
    LDX      WV_RIX                 ; past the wide view: dropped
    JSR      slotless_unmade
    JMP      @skip
:   LDA      WV_HI
    JSR      outside_band
    BCS      @skip                  ; still in a margin: a picture
    LDX      #ENEMY_FIRST           ; a free slot
:   LDA      OBJ_STATE,X
    BEQ      :+
    INX
    CPX      #ENEMY_END
    BNE      :-
    BEQ      @skip                  ; none: tried again next frame
:   LDY      WV_RIX
    JSR      record_put
    LDA      #$00
    STA      WV_SLID,Y
    STA      WV_SLEEP,X
@skip:
    LDY      WV_RIX
    DEY
    BPL      @next
    RTS

; The margins' late sprites (bank 0 $81B6, in place of JSR $8300, the pad's read, after the
; status bar's split): the frame's logic and the screen's sprites are done and the status bar is
; under way, so the margins' own drawing waits until here, out of the time the frame has before
; the split (line 183): the second pass of the objects deferred by the band (WV_DEFER), then the
; slotless records, each drawn by the game's draw ($FA56, bank 3 mapped for it) in a free slot
; lent for the draw. The page is DMA'd at the next NMI. All of it held (the original has none
; of it); then the game's pad read, on its cycles (the JSR's place, the JMP held).
wide_late:
    HOLD_IN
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
    BEQ      :+
    LDX      WV_DEFER,Y
    LDA      R_057C,X               ; its off-screen flag kept (the first pass's: the draw's
    PHA                             ; on-screen path writes it)
    JSR      G_FA77
    PLA
    STA      R_057C,X
    LDY      WV_RIX
    INY
    CPY      WV_NDEF
    BCC      @pass2
:   LDA      #0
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
    LDA      R_0000                     ; bank 3, the nametable bit kept, written where the
    AND      #$18                   ; ROM holds the same value (Elrond's board has bus
    ORA      #$03                   ; conflicts: its banks carry $00-$1F at $8000)
    TAX
    STA      $8000,X
    LDY      #SL_SIZE - 1
@next:
    STY      WV_RIX
    LDA      WV_SLID,Y
    BEQ      @skip
    LDA      R_0068                     ; the page full: nothing more
    BEQ      @done
    LDX      #ENEMY_FIRST
:   LDA      OBJ_STATE,X
    BEQ      :+
    INX
    CPX      #ENEMY_END
    BNE      :-
    BEQ      @done                  ; no free slot: not drawn this frame
:   JSR      record_put
    LDA      #$01                   ; drawn asleep (the tint)
    STA      WV_SLEEP,X
    LDA      OBJ_ENTRY,X
    STA      WV_SENTRY,X
    LDA      OBJ_STATE,X
    JSR      G_FA56
    LDA      #$00
    STA      OBJ_STATE,X
    STA      WV_SLEEP,X
@skip:
    LDY      WV_RIX
    DEY
    BPL      @next
@done:
    LDA      R_0000                     ; the game's bank back
    TAX
    STA      $8000,X
    RTS

; ---------------------------------------------------------------------------------------------
; A handler's test of Kuros' nearness across (bank 0 $9EEC, handlers $8B36/$8B3E, in place of
; LDA $03BA,X / SEC / SBC $03BA, its tests of +-16 kept): the game takes the low bytes alone, so
; an object 256 pixels off (in a margin) was seen within 16 of Kuros. The difference on 16 bits:
; its low byte with the carry set (0 to 255 on) or clear (-256 to -1), or $80 and the carry set
; (far) when the high bytes are more than one apart.
wide_near:
    HOLD_IN
    DEBT     4                      ; LDA abs,X 4, SEC 2, SBC abs 4 against the JSR 6, 4 NOPs 8
    LDA      WV_OM                  ; no objects' margin: the game's own test (low bytes)
    BNE      :+
    LDA      R_03BA,X
    SEC
    SBC      R_03BA
    RTS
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
    RTS
@on:
    LDA      WV_LO
    SEC
    RTS
@far:
    LDA      #$80
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The NMI's dispatch by the game's state (bank 0 $B18C, in place of LDX $03 / LDA $B19B,X): the
; screens other than play ($880C) and the pause ($B1C1) write their sprites straight into the
; sprite page (the treasure and inventory screens, the ending: $B28C, $BE5D, $C71D, $E9A3,
; $EB59...), so the sprites' high bytes are all made 0 there (the page cleared, WIDE_PAGE): none
; is left from the last frame of play, 256 pixels away.
wide_state:
    HOLD_IN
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
:   DEBT     3                      ; LDX zp 3, LDA abs,X 4 against the JSR 6 and two NOPs 4
    LDA      G_B19B,X
    RTS

; ---------------------------------------------------------------------------------------------
; The pause's letters (bank 0 $B217, in place of LDY #$44 / JSR $CED4, each frame of the pause):
; the game writes them straight into the sprite page ($B1EE: sprites 1-16, at screen x
; $60-$98), past the sprite builder, and hides every other sprite (from 17 on, $CED4): the
; page's high bytes and flags are all cleared here (WIDE_PAGE), so no letter keeps those of the
; last frame's objects (drawn 256 pixels away) and no sprite keeps a tint.
wide_pause:
    HOLD_IN
    PHA
    LDA      #$02
    STA      WIDE_PAGE
    PLA
    DEBT     2                      ; LDY # 2 and the JSR 6 against the JSR 6 and two NOPs 4 (the
    LDY      #$44                   ; routine's RTS comes back before the NOPs)
    JMP      G_CED4

; ---------------------------------------------------------------------------------------------
; Level select (the component level_select): the pause's test of Start (bank 0 $B21C, in place
; of LDA $17 / AND #$10, its BEQ kept). Select pressed while paused starts the next level the way
; the game starts a level after its boss's door: the next level's first area in $065C, bit 7 of
; $065E (a new level: the list's made flags cleared, $B8B1), the screen cut ($CF81) and the
; area's load ($B843), as the game's door ($E9F2) does.
WV_LSEL         = EXT + $2F0    ; (test builds: the area to go to)
wide_level:
    HOLD_IN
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
    LDA      R_00D9                     ; as the game's door ($E9FD)
    AND      #$F7
    STA      R_00D9
    JMP      G_B843
@start:
    DEBT     3                      ; LDA zp 3, AND # 2 against the JSR 6 and its NOP 2
    LDA      R_0017
    AND      #$10
    RTS

.ifndef LSELTEST
; The next level's first area. The levels start at areas $00, $06, $07, $0D, $26, $08, $09, $0C:
; each boss's area ($EB2E: $27, $28, $29, $2A, $2B, $08, $2C, $1D) holds the door whose exit
; (bank 2 $ECE1/$ED3A, bit 7 of $065E set: a new level) leads to the next one's (the doors' exits
; $10, $11, $20, $45, $13, $14, $1C, read in the areas' lists). After the last, the first.
next_level:
    LDX      WV_LNO
    INX
    CPX      #$08
    BCC      :+
    LDX      #$00
:   LDA      #$00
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
.endif

; The area's load (bank 0 $B843, in place of LDA #$FF / PHA / LDX #$01 / JSR $C8BD; here
; LDA #$FF / LDX #$01, the PHA and the JSR kept after the call): a new level's ($065E bit 7) first
; area ($065C) gives the level the player is in, for the level select. A death's reload of an area
; within the level ($E9F2) leaves it.
WV_LNO          = EXT + $2F1    ; the level the player is in (0-7)
wide_area:
    HOLD_IN
    LDA      R_065E
    BPL      @done
    LDA      R_065C
    LDX      #$07
    CMP      #$0C
    BEQ      @set
    DEX
    CMP      #$09
    BEQ      @set
    DEX
    CMP      #$08
    BEQ      @set
    DEX
    CMP      #$26
    BEQ      @set
    DEX
    CMP      #$0D
    BEQ      @set
    DEX
    CMP      #$07
    BEQ      @set
    DEX
    CMP      #$06
    BEQ      @set
    DEX
    CMP      #$00
    BNE      @done
@set:
    STX      WV_LNO
@done:
    DEBT     4                      ; LDA # 2, PHA 3, LDX # 2, JSR 6 against the JSR 6, PHA 3,
    LDA      #$FF                   ; JSR 6 and the NOP 2 after it
    LDX      #$01
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the playing frame's last call (bank 0 $885C,
; in place of JSR $CED4, Y kept), the frame's logic done: the camera the next picture is
; scrolled to (the NMI writes $60/$61, worked out from it at $D423, at its start), in play only
; ($03 = 2). Across $4A:$49, down $4C:$4B (world pixels; the ring holds y modulo 240), the
; playfield's bottom at the status bar's split (sprite 0 at line 183). The camera has no fraction.
PLAYFIELD_END   = 184
wide_smooth:
    HOLD_IN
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
    JMP      G_CED4

wide_end:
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
    (3, 0xFA87): (3, 0xFA87 + B3_REV1),
    (3, 0xF9CB): (3, 0xF9CB + B3_REV1),
    (3, 0xFB23): ((3, 0xFB23 + B3_REV1), '4c 93 fb 4c d7 fb'),
    (3, 0xFC0F): ((3, 0xFC0F + B3_REV1), '4c 84 fc 4c cb fc'),
    (3, 0xFB7B): (3, 0xFB7B + B3_REV1),
    (3, 0xFC6C): (3, 0xFC6C + B3_REV1),
    (3, 0xFA9B): (3, 0xFA9B + B3_REV1),
    (3, 0xFB87): (3, 0xFB87 + B3_REV1),
    (3, 0xFBCB): (3, 0xFBCB + B3_REV1),
    (3, 0xFC78): (3, 0xFC78 + B3_REV1),
    (3, 0xFCBF): (3, 0xFCBF + B3_REV1),
    (3, 0xFB59): (3, 0xFB59 + B3_REV1),
    (3, 0xFC4A): (3, 0xFC4A + B3_REV1),
    (3, 0xFA56): (3, 0xFA56 + B3_REV1),
    (3, 0xFB67): (3, 0xFB67 + B3_REV1),
    (3, 0xFB74): (3, 0xFB74 + B3_REV1),
    (3, 0xFB84): (3, 0xFB84 + B3_REV1),
    (3, 0xFC58): (3, 0xFC58 + B3_REV1),
    (3, 0xFC65): (3, 0xFC65 + B3_REV1),
    (3, 0xFC75): (3, 0xFC75 + B3_REV1),
    (3, 0xF9D8): ((3, 0xF9E4), '20 62 fa'), (3, 0xF9EE): ((3, 0xF9FA), '20 62 fa'),
    (3, 0xF9FC): ((3, 0xFA08), '20 62 fa'), (3, 0xFA12): ((3, 0xFA1E), '20 62 fa'),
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
    (0, 0xB217): ((0, 0xB1F1), 'a0 44 20 94 ce'),
    (0, 0xB21C): (0, 0xB1F6),
    (0, 0xB843): ((0, 0xB81D), 'a9 ff 48 a2 01 20 7d c8'),
    (0, 0xCFFF): (0, 0xCFBF),
    (0, 0xE32A): (0, 0xE2EA),
    (0, 0xD011): (0, 0xCFD1),
    (0, 0x8A40): (0, 0x8A1A),
    (0, 0xB700): (0, 0xB6DA),
    (0, 0xA61C): (0, 0xA5F6),
    (0, 0xBC08): (0, 0xBBE2),
    (0, 0xBC05): (0, 0xBBDF),
    (0, 0x8A00): (0, 0x89DA), (0, 0xD71C): (0, 0xD6DC), (0, 0xD7F9): (0, 0xD7B9),
    (3, 0xF9D8): ((3, 0xF9D5), '20 53 fa'), (3, 0xF9EE): ((3, 0xF9EB), '20 53 fa'),
    (3, 0xF9FC): ((3, 0xF9F9), '20 53 fa'), (3, 0xFA12): ((3, 0xFA0F), '20 53 fa'),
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
    (3, 0xFA87): (3, 0xF749),
    (3, 0xF9CB): (3, 0xF68D),
    (3, 0xFB23): ((3, 0xF7E5), '4c 49 f8 4c 8d f8'),
    (3, 0xFC0F): ((3, 0xF8D1), '4c 3a f9 4c 81 f9'),
    (3, 0xFB7B): (3, 0xF83D),
    (3, 0xFC6C): (3, 0xF92E),
    (0, 0xCFFF): ((0, 0xCF73), 'c9 01 f0 0a c9 ff d0 0d a5 5c 10 09 30 04 a5 5c 30 03'),
    (2, 0xEDC6): ((2, 0xF01C), 'a5 43 f0 0a 4c 7a f2'),
    (2, 0xEDCD): ((2, 0xF023), 'a5 44 f0 1e 4c 62 f1'),
    (2, 0xF24B): ((2, 0xF4A1), 'b9 00 07 05 ae'),
    (2, 0xED93): ((2, 0xEFE9), 'a5 ae 49 ff 85 5c'),
    (0, 0x8857): ((0, 0x88D9), '20 17 bd'),
    (0, 0xB18C): ((0, 0xB33F), 'a6 03 bd 4e b3'),
    (0, 0xB217): ((0, 0xB3D7), 'a0 44 20 45 ce'),
    (0, 0x8A20): ((0, 0x8B1D), '20 3d 8b'),
    (0, 0xA667): ((0, 0xA851), 'a5 4a 18 69 18'),
    (0, 0xA67A): ((0, 0xA864), 'a5 4a 38 e9 18'),
    (0, 0xA60D): ((0, 0xA7F7), 'a5 4a 18 65 04 9d ce 03 a5 4b 69 00 9d a0 04'),
    (0, 0x8852): ((0, 0x88D4), '20 14 bd'),
    (0, 0x885C): ((0, 0x88DE), '20 45 ce'),
    (0, 0xE32A): ((0, 0xE39B), 'a5 fd'),
    (1, 0xB448): ((1, 0xBA26), 'e5 5c'),
    (0, 0xB21C): (0, 0xB3DC),
    (0, 0xB843): ((0, 0xB944), 'a9 ff 48 a2 01 20 dc c8'),
    (3, 0xFA9B): (3, 0xF75D), (3, 0xFB87): (3, 0xF849), (3, 0xFBCB): (3, 0xF88D),
    (3, 0xFC78): (3, 0xF93A), (3, 0xFCBF): (3, 0xF981), (3, 0xFB59): (3, 0xF81B),
    (3, 0xFC4A): (3, 0xF90C), (0, 0xD011): (0, 0xCF85), (2, 0xF024): (2, 0xF27A),
    (2, 0xF12A): (2, 0xF380), (2, 0xEDEF): (2, 0xF045), (2, 0xEF0C): (2, 0xF162),
    (2, 0xF23E): (2, 0xF494), (0, 0x8A40): (0, 0x8B3D), (0, 0xB700): (0, 0xB804),
    (0, 0xA61C): (0, 0xA806), (3, 0xFA56): (3, 0xF718), (2, 0xF243): (2, 0xF499),
    (0, 0xBC08): (0, 0xBD17), (0, 0xBC05): (0, 0xBD14),
    (3, 0xFB67): ((3, 0xF829), '84 69 60'),
    (3, 0xFB74): ((3, 0xF836), '84 69 60'),
    (3, 0xFB84): ((3, 0xF846), '84 69 60'),
    (3, 0xFC58): ((3, 0xF91A), '84 69 60'),
    (3, 0xFC65): ((3, 0xF927), '84 69 60'),
    (3, 0xFC75): ((3, 0xF937), '84 69 60'),
    (0, 0x8A00): ((0, 0x8AFD), 'bd dc 04 f0 1e'), (0, 0xD71C): ((0, 0xD6F3), 'bc dc 04 f0 37'),
    (0, 0xD7F9): (0, 0xD7D0), (2, 0xED9B): ((2, 0xEFF1), 'b9 dc 04 f0 17'),
    (3, 0xF9D8): ((3, 0xF69A), '20 18 f7'), (3, 0xF9EE): ((3, 0xF6B0), '20 18 f7'),
    (3, 0xF9FC): ((3, 0xF6BE), '20 18 f7'), (3, 0xFA12): ((3, 0xF6D4), '20 18 f7'),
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
    (3, 0xFA87): (3, 0xF6DA),
    (3, 0xF9CB): (3, 0xF61E),
    (3, 0xFB23): ((3, 0xF776), '4c da f7 4c 1e f8'),
    (3, 0xFC0F): ((3, 0xF862), '4c cb f8 4c 12 f9'),
    (3, 0xFB7B): (3, 0xF7CE),
    (3, 0xFC6C): (3, 0xF8BF),
    (0, 0xCFFF): (0, 0xCEEF),
    (2, 0xEDC6): ((2, 0xEF4B), 'a5 42 f0 0a 4c a9 f1'),
    (2, 0xEDCD): ((2, 0xEF52), 'a5 43 f0 1e 4c 91 f0'),
    (2, 0xF24B): (2, 0xF3D0),
    (2, 0xED93): (2, 0xEF18),
    (0, 0x8857): ((0, 0x8869), '20 dc bc'),
    (0, 0xB18C): ((0, 0xB2BC), 'a6 03 bd cb b2'),
    (0, 0xB217): ((0, 0xB347), 'a0 44 20 c4 cd'),
    (0, 0x8A20): ((0, 0x8AAD), '20 cd 8a'),
    (0, 0xA667): (0, 0xA7D7),
    (0, 0xA67A): (0, 0xA7EA),
    (0, 0xA60D): (0, 0xA77D),
    (0, 0x8852): ((0, 0x8864), '20 d9 bc'),
    (0, 0x885C): ((0, 0x886E), '20 c4 cd'),
    (0, 0xE32A): (0, 0xE30D),
    (1, 0xB448): (1, 0xB57B),
    (0, 0xB21C): (0, 0xB34C),
    (0, 0xB843): ((0, 0xB8D7), 'a9 ff 48 a2 01 20 6d c8'),
    (3, 0xFA9B): (3, 0xF6EE), (3, 0xFB87): (3, 0xF7DA), (3, 0xFBCB): (3, 0xF81E),
    (3, 0xFC78): (3, 0xF8CB), (3, 0xFCBF): (3, 0xF912), (3, 0xFB59): (3, 0xF7AC),
    (3, 0xFC4A): (3, 0xF89D), (0, 0xD011): (0, 0xCF01), (2, 0xF024): (2, 0xF1A9),
    (2, 0xF12A): (2, 0xF2AF), (2, 0xEDEF): (2, 0xEF74), (2, 0xEF0C): (2, 0xF091),
    (2, 0xF23E): (2, 0xF3C3), (0, 0x8A40): (0, 0x8ACD), (0, 0xB700): (0, 0xB797),
    (0, 0xA61C): (0, 0xA78C), (3, 0xFA56): (3, 0xF6A9), (2, 0xF243): (2, 0xF3C8),
    (0, 0xBC08): (0, 0xBCDC), (0, 0xBC05): (0, 0xBCD9),
    (3, 0xFB67): (3, 0xF7BA),
    (3, 0xFB74): (3, 0xF7C7),
    (3, 0xFB84): (3, 0xF7D7),
    (3, 0xFC58): (3, 0xF8AB),
    (3, 0xFC65): (3, 0xF8B8),
    (3, 0xFC75): (3, 0xF8C8),
    (0, 0x8A00): (0, 0x8A8D), (0, 0xD71C): (0, 0xD676), (0, 0xD7F9): (0, 0xD753),
    (2, 0xED9B): (2, 0xEF20),
    (3, 0xF9D8): ((3, 0xF62B), '20 a9 f6'), (3, 0xF9EE): ((3, 0xF641), '20 a9 f6'),
    (3, 0xF9FC): ((3, 0xF64F), '20 a9 f6'), (3, 0xFA12): ((3, 0xF665), '20 a9 f6'),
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
        ((3, 0xFA87), '30 18 c9 01 d0 0e c0 10 90 18 b0 08', lambda s: jmp(s['wide_band'])),
        ((3, 0xF9CB), 'a5 0a 29 01', lambda s: jsr(s['wide_spr_start'])),
        ((3, 0xFB23), '4c 87 fb 4c cb fb', lambda s: jmp(s['wide_emit_nl']) + jmp(s['wide_emit_nr'])),
        ((3, 0xFC0F), '4c 78 fc 4c bf fc', lambda s: jmp(s['wide_emit_fl']) + jmp(s['wide_emit_fr'])),
        ((3, 0xFB7B), 'a9 f8 99 fe 01', lambda s: jsr(s['wide_wrap_n'])),
        ((3, 0xFC6C), 'a9 f8 99 fe 01', lambda s: jsr(s['wide_wrap_f'])),
        ((2, 0xEDC6), 'a5 42 f0 0a 4c 24 f0', lambda s: jmp(s['wide_hspawn'])),
        ((2, 0xEDCD), 'a5 43 f0 1e 4c 0c ef', lambda s: jmp(s['wide_vspawn'])),
        ((2, 0xF24B), 'b9 00 07 05 ad', lambda s: jsr(s['wide_made'])),
        ((2, 0xED93), 'a5 ad 49 ff 85 5b', lambda s: jsr(s['wide_spawner'])),
        ((0, 0x81B6), '20 00 83', lambda s: jsr(s['wide_late'])),
        ((0, 0xB18C), 'a6 03 bd 9b b1', lambda s: jsr(s['wide_state'])),
        ((0, 0xB217), 'a0 44 20 d4 ce', lambda s: jsr(s['wide_pause'])),
        # The object loop's call of a handler (JSR $8A40): asleep enemies (margin_freeze, its
        # bit read by the code) wait; the list's enemies in the margins run held.
        ((0, 0x8A20), '20 40 8a', lambda s: jsr(s['wide_ai'])),
        # A handler's test of Kuros' nearness across (bank 0 $9EEC), on 16 bits.
        ((0, 0x9EEC), 'bd ba 03 38 ed ba 03', lambda s: jsr(s['wide_near'])),
        # The ends of an object's sprites (STY $68 / RTS, normal and flipped): an object across an
        # edge drawn by the game's own loop, its sprites' high bytes written there.
        ((3, 0xFB67), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFB74), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFB84), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFC58), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFC65), '84 68 60', lambda s: jmp(s['wide_oend'])),
        ((3, 0xFC75), '84 68 60', lambda s: jmp(s['wide_oend'])),
        # The objects the original does not have (the list's enemies in the margins, Kuros' shot
        # past the edge, what they make): their iterations of the game's per-object loops held,
        # each charged as the original's empty slot: the object loop's slot ($8A00), Kuros'
        # collisions' slot and next slot ($D71C, $D7F9), the sprite build's calls of the draw,
        # the spawner's removal loop (bank 2 $ED9B).
        ((0, 0x8A00), 'bd c8 04 f0 1e', lambda s: jsr(s['wide_slot'])),
        ((0, 0xD71C), 'bc c8 04 f0 37', lambda s: jsr(s['wide_coll'])),
        ((0, 0xD7F9), 'e8 e0 1e f0 03', lambda s: jsr(s['wide_cnext'])),
        ((3, 0xF9D8), '20 56 fa', lambda s: jsr(s['wide_sobj'])),
        ((3, 0xF9EE), '20 56 fa', lambda s: jsr(s['wide_sobj'])),
        ((3, 0xF9FC), '20 56 fa', lambda s: jsr(s['wide_sobj'])),
        ((3, 0xFA12), '20 56 fa', lambda s: jsr(s['wide_sobj'])),
        ((2, 0xED9B), 'b9 c8 04 f0 17', lambda s: jsr(s['wide_rm'])),
    ]),
    # Asleep enemies (the tint's and the slotless sleepers' bits read by the code): the object
    # loop's call of a handler (JSR $8A40).
    # Edge spawns: the generator's x at the right edge, the left one, and across the top or
    # bottom edge (bank 0 $A5E1's paths).
    ('margin_edge_spawns', 'Edge enemies come in at the widescreen edge',
     'Ennemis des bords n\u00e9s au bord du widescreen', [
        ((0, 0xA667), 'a5 49 18 69 18', lambda s: jsr(s['wide_gen_r'])),
        ((0, 0xA67A), 'a5 49 38 e9 18', lambda s: jsr(s['wide_gen_l'])),
        ((0, 0xA60D), 'a5 49 18 65 04 9d ba 03 a5 4a 69 00 9d 8c 04',
         lambda s: jsr(s['wide_gen_v']) + jmp(game(0xA61C))),
        # The band of the objects the game makes itself (CFCF's test across), widened by OM so
        # the generator's objects keep the game's slack.
        ((0, 0xCFFF), 'c9 01 f0 0a c9 ff d0 0d a5 5b 10 09 30 04 a5 5b 30 03',
         lambda s: jmp(s['wide_cfcf'])),
    ]),
]
# The game's code the hack relies on: (place, length): the band's ways out, the emitters' paths,
# the spawner's passes and its make, the handlers' call, the music.
CHECKS = [((3, 0xFA9B), 0x0E), ((3, 0xFB87), 0x03), ((3, 0xFBCB), 0x03), ((3, 0xFC78), 0x03),
          ((3, 0xFCBF), 0x03), ((3, 0xFB59), 0x0E), ((3, 0xFC4A), 0x0E),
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
        ((0, 0xB21C), 'a5 17 29 10', lambda s: jsr(s['wide_level'])),
        ((0, 0xB843), 'a9 ff 48 a2 01 20 bd c8', lambda s: jsr(s['wide_area']) + b'\x48' + jsr(game(0xC8BD))),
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
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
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
    code, sym = assemble(list(defines) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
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
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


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
