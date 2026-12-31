# IronSword: Wizards & Warriors II (USA): the widescreen hack

This document describes completely the modification of *IronSword: Wizards & Warriors II* that
Zaxnes ships as a built-in hack pack, for the USA build and the European (PAL) one. The appendices hold the new code and the
build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `ironswordwide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, wrong in places: the facts below
are the ones checked at run time with the probe and the code coverage of a played run).

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *IronSword - Wizards & Warriors II (USA)* and *(Europe)*, AxROM (mapper 7), 256 KiB PRG in eight 32 KiB banks, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `2328046E` (USA), `694C801F` (Europe) |
| Packs | `ironsword-widescreen.zxpk` (NTSC), `ironsword-europe-widescreen.zxpk` (PAL), format 2, mapper 7 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in banks 0, 1 (none), 4 and 7; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **AxROM**: the whole of `$8000`-`$FFFF` is one 32 KiB bank, written with the nametable page
  (bit 4) to `$8000` and mirrored in `$C5`. Every bank's reset vector (`$FF91`) maps bank 0 and
  jumps to `$8000` (`SEI / JMP $8013`). The game calls another bank through `$FFC0` (A the bank, Y
  the entry's offset in that bank's table at `$80xx`).
- **The frame** runs from the NMI (`$FFDD`: bank 0, `JMP ($0452)`; in play `$BA66`): the sprite DMA
  from page `$07`, the status bar's updates (nametable page 1), the playfield's row (`$0124`, when
  `$58`) and column (`$0166`, when `$57`) into page 0, the pad (`$A021`: held `$19`, newly pressed
  `$1A`; A `$80`, B `$40`, Select `$20`, Start `$10`), the scroll (`$02`, `$03`), the music (bank
  7), then `PLP / LDX #$FF / TXS / JMP $87B5`: the playing frame, outside the NMI's return. It
  calls the Start test (the pause `$87F4`), `$CA8E` (the room's list, the doors, the
  generators), bank 7 `$A9AA` (the objects' handlers), `$EEEF` (the camera), bank 1 `$835E` (the
  sprite builder), bank 1 `$8BFF` (the status bar's split), `$A0A1`, `$8E2A` (the hits), bank 1
  `$8174` and `$8AD0` (Kuros' next picture), then waits at `$87F1` (`JMP $87F1`). A frame not
  done at the next NMI is cut (the stack reset): the game's lag.
- **The split**: bank 1 `$8BFF` waits for the sprite-0 hit (the NMI puts tile `$B8` under the
  sprite at the playfield's row 22, `$8C8C`), turns the picture off, streams Kuros' picture into
  CHR-RAM (`$039B` in RAM), maps nametable page 1 (the status bar, scroll `$FC`, `$2060`) with the
  sprites off (`$2001 = $0A`). It happens at line 176; in play the frame reaches the wait between
  lines 40 and 131 (2000 frames of the first room).
- **The camera**: `$54:$53` across and `$56:$55` down, world pixels; the scroll `$02` (moved with
  `$53`) and `$03` (moved with `$55`, modulo 240). A room is `$40 + 1` screens across and
  `$41 + 1` down (header bank 2 `$993B`/`$997A`, by the room `$42`); the camera follows Kuros
  within `[$60, $A0)` across.
- **The map** (the level's bank `$C4`, 5 for every room): a screen id `($31)[$038B[y >> 8] +
  (x >> 8)]`, a screen of 8 x 8 blocks of 32 pixels (`($33)`), a block of 4 x 4 tiles (`($35)`),
  read by the drawers of that bank (`$85D8` a row, `$868C` a column, `$8750` a room's first
  screen). The playfield's attributes are all 0. The ring is not aligned on the world: a room's
  first screen is drawn from the camera with the scroll at 0.
- **The objects**: 19 slots, the kind `$02BE` (0 free, 1 Kuros), x `$0226:$0213` and y
  `$025F:$024C` in world pixels, the sprite `$030A`, the facing `$02D1`. Slot 0 is Kuros, slots
  1-2 his spells (`$EDD0`: B with a spell chosen, they end on a timer, `$CA33`), slots 3-10 the
  room list's objects, slots 11-18 the enemies. The handlers (bank 7, table `$A8AD`/`$A92B`) run
  for every object, wherever it is; the collisions (`$8E2A` the spells', `$8F66` the pick-ups,
  `$8FDE` Kuros' contacts) compare 16-bit world places.
- **The sprite builder** (bank 1 `$83E3`, the slot order alternating with `$BB`): an object whose
  x less the camera's has a high byte other than 0, 1 or `$FF`, or whose y does, is removed
  (`$8427`, `$8493`): objects live within `[-256, 512)` of the camera. It is drawn while within
  `[-64, 320)` across (`$842D`, `$8435`) and `[-64, 256)` down; each sprite whose x or y is past
  the screen is left out (`$853A`, `$8559`). The page is filled with `$F8` from the last sprite on
  (`$85A4`). Room `$10` has a builder of its own (`$88A8`), with the same sprite tables.
- **The room's list** (bank 2 `$8C0A`: its count `$52`, the entries' x `$04B4:$046B`, y
  `$0546:$04FD`, kind `$058F`). Bank 0 `$EAC2` looks at four entries a frame (`$51`): a positive
  kind is an object (treasures, keys, gems, food, the shops' items: the kind `$5A`, its sprite
  `$ECB7`), made in a free slot 3-10 (`$EC21`) while within `[-48, 304)` of the camera across and
  down, unless an object of the same entry is already there (`$EBE4`, the entry in `$0330`); a
  negative kind is a spawn point, registered in one of twelve records `$034F` while it is on the
  screen (`$EB7B`), dropped off the screen in rooms `$1C`, `$20`, `$2A` and `$39` (`$EAD4`), used
  by the levels' code to make enemies at that place (bank 0 `$A1C8`, bank 4 `$F510`, ...).
- **The generators**: `$F3E1` (bank 0) and its copy bank 4 `$F9DD` make the flying enemies at the
  screen's edge: camera - 32 or camera + 288 across (the other side tried when past the room), or
  above or under Kuros. Bank 4 `$FAB7` makes others where the ground is.
- **Kuros' life** `$6A`: every hurt is a `SEC / SBC` then `STA $6A` in bank 0 (eleven of them, the
  enemies' contacts and shots, the hurting places), skipped while `$F4`, the blinking after a hit,
  runs.
- **The pause** (`$87F4`, Start; its frame `$8466`) ends on Start (`$84B3`). The doors (records
  `$0415`, bank 0 `$9A43`) end at `$9CDA`: the room `$42`, the door's record `$9DD2 + 5 t` (Kuros'
  place, `$9D82`), the change started (`$70`, `$47`). The domains: Wind (rooms `$00`-`$0E`),
  `$0F`-`$1B`, `$1C`-`$27`, `$28`-`$38`, Icefire mountain `$39`-`$3E`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/ironsword.rs`): each margin tile composed from the room's
  map as the drawers read it, in sub-palette 0. A ring column `c` holds the map at
  `x = 8c + (camera - $02)` modulo 256, a ring row `r` at `y = 8r + (camera - $03)` modulo 240,
  the instance nearest the camera. A row is kept only when, of its 10 edge columns (1-5 and 26-30)
  holding a drawn tile (the blank tile 0 on both the nametable and the map left out), at least 4
  are there and at most one differs: the title, the map, the shops, the spell screen and the
  status bar keep empty margins. The game masks the left 8 pixels: that column and the next are
  redrawn. Past a room's sides nothing is drawn.
- **The reset** (`wide_boot`, bank 0 `$8001`, the `JMP $8013` after the vector's `SEI`): the
  game's `SEI`, `CLD`, `LDX #$FF / TXS`, `INX / STX $2000`, then the margin asked for (248, the
  most the decoder fills), the hack's code made timeless (`$5007` = `$60`: bit 6, the execution
  zone's hold; bit 5, the sprites' high bytes per page) and the game's first wait for the
  vertical blank (`$801C`). The wait polls `$2002` every 7 cycles; the path takes 14 cycles more
  than the game's (the stores 8, the loads 4, `NOP` 2; the `JMP` held), two polls exactly, so the
  wait ends on the game's own cycle. It is the
  base's only hook: every other one is in its option's component, so with every option off no code
  of the hack runs after the reset.
- **The objects in the margins** (`margin_enemies`). The objects' margin OM is the host's margin,
  at most 160 (the room list's band widened by OM stays within the builder's `[-256, 512)`):
  - the room's list's band across (`$EB19`, `wide_listx`) becomes `[-48 - OM, 304 + OM)`: the
    treasures and items are made in the margins (the game's test down unchanged). The game's
    work on a margin's entry (its test down `$EB38`, its make `$EBE2` or registration `$EB87`)
    runs held (`list_hold`); an accepted entry ends the game's scan (4 entries a frame), which
    the original, rejecting it, does not: the scan's return is replaced (`list_back`), the
    game's scratch `$00`-`$19`, its `$5E` and the entry's index given back, and the scan goes on
    at its next entry (`$EB5F`, `wide_next`) as the original's;
  - spawn points are the game's alone: a point is registered only on the screen (the game's own
    `$EB87`), and the spawners make their enemies there. A point registered from a margin took
    the spawners' turns (they pick a record by the frame counter and `$5E`) and the enemy slots
    11-18, and the game's own enemies were not made (room `$1C`: 91 of 133 births missing);
  - the second sprite pass (`wide_tail`, at the frame's last call, its `JSR` at `$87EE`, after the split): the
    sprites of every object within reach of a margin whose x falls in a margin of OM (and whose y
    is above the split, line 176) are written into the page's free entries, after the last one
    the game drew, with the game's own sprite tables (bank 1 `$84A9`-`$8508`: Kuros' slots,
    the list's, the enemies' by the room's table `$8A8C`) and its emitter's rules (x negated and
    the attributes flipped by the facing), their high bytes in `WIDE_SPRHI` (page `$07`, kept per
    page). The screen's sprites are never pushed out; a full page leaves the margins' sprites and
    the pictures out, in the game's alternating order. The page's first free entry is the one the
    game's builders leave (bank 1 `$85A4`, and room `$10`'s `$8A80`: their clearing loop, the
    same in `wide_free`, keeps X); a page the builder filled gets no pass. The pass runs held (no
    frame time, below);
  - a new room (`$42` changed, seen at the next playing frame's start, `wide_start`, before the
    game's work on it) removes the margins' objects still marked and the pictures (asleep ones
    never run the handler that would end them there, and their sprite ids belong to the last
    room's tables: a tornado of room `$04` carried into room `$02` drew 64 garbage sprites over
    the status bar's sprite 0, and the split was missed);
  - the page's high bytes are cleared at each playing frame's start (`$87B8`, `wide_start`, in
    place of `LDA $1A / AND #$10` after the game's `LDA $2002`, after the DMA has taken them),
    so that the pause, the spell screen, the map, a room's change or a frame cut by the next NMI
    show no sprite in a margin;
  - the sprite builders' slot tests (bank 1 `$83F2`, `$85BA`, `$8680`, room `$10`'s `$88F9`,
    `wide_bkind`) read a marked slot as empty, as the original's: the second pass draws it;
  - Kuros' nearness tested on 8 bits by two handlers (bank 4 `$F5CF`, bank 7 `$B606`, within 16 and
    12 pixels) is taken on 16 bits (`wide_near`; on 8 bits as the original's at OM 0): an object
  256 pixels off in a margin passed it.
  The other distances the handlers take (bank 7 `$C67B`, `$C2E6`, `$C8F8`, `$CCC8`, `$CD89`,
  `$BE4E`, `$C057`, bank 0 `$8E6D`, `$8F74`, `$8FEC`, bank 4 `$F6F2`) are on 16 bits already.
  Off, or with no margin, every path is the game's (OM = 0).
- **The margins' objects** (marked `WV_SLEEP` whatever `margin_freeze`): a list object made in a
  margin (outside the game's band, `wide_made` at `$EC39`). Only a make marks a slot: a kind
  changed in a slot (a game enemy turning into another) is the game's and never marked. The
  objects' loop (bank 7's table entry `$8012`, `JMP $A9AA`, now `wide_loop`, the game's loop over
  the slots 1-18 run from the zone) hands a marked object to the game once it is within
  `[-48, 304)` across and down, where the game makes its objects: it is removed, drawn as a
  picture of its list entry until the game's own scan makes it there as the original does
  (`wide_made` drops the picture), so the game's objects are the original's from their make on;
  past the objects' band it is removed. To every loop of the game over the item slots a marked
  slot is an empty one, as in the original: the sprite builders' tests (bank 1 `$83F2`,
  `$85BA`, `$8680`, `$88F9`, `wide_bkind`), Kuros' touch of the items (bank 0 `$8F66`-`$8FCD`,
  `$8F68`, `wide_ckind`), the list's make, its search for the entry's object and a free slot
  (`$EBE4`, `$EC05`, `wide_lkind`: the game's own make may take that slot; a margin's entry, held,
  sees the slots as they are), and the spells' hits (`$8E3F`, below). Found by comparing, frame
  range by frame range, the count of every instruction run in game time (not held, not the zone)
  with the original's, margin objects in slots (`margin_freeze` and the pictures off): the
  remaining differences are the hook sites and the cycles of their debts.
- **Asleep** (`margin_freeze`, tint `margin_freeze_tint`). A marked object's handler (`$A9CB`) is
  not called; the spells pass it (`$8E3F`, `wide_hit`); the second pass draws it, greyed with the
  tint (the pictures too, with `margin_freeze` only). Off, a marked object is awake: its handler (`$A9CB`) and the spells' test on it (`$8E3F`
  to the next slot `$8ECA`, `wide_hnext`, or a hit to the loop's return, `hit_back`) run held (no
  frame time), its slot charged as an empty slot's, until it wakes.
- **Slotless** (`margin_freeze_slotless`, with `margin_freeze`). A list object of a margin is not
  made: it is a picture (8 at most, the entry and its kind's sprite, `pic_take` at `$EB75`) that
  the second pass draws where the list places it; the game makes it in a slot once its own band
  reaches it (`wide_made` drops the picture), a picture past the objects' band or taken is dropped,
  and a new room drops them all.
- **The reserve** (`margin_reserve`). A list object of a margin is made only when two item slots
  stay free for the game's own (`wide_kind`, `KEEP_FREE`); else it waits, never lost: the list is
  read again, and the game makes it at the latest in its own band. Checked by a build where every
  margin spawn waits (`KEEP_FREE` 9): the first room's 8 objects made as without the pack (same
  entries, within 4 frames), none in a margin.
- **Edge spawns** (`margin_edge_spawns`). The generators' x (`$F3EF`/`$F400`, bank 4 `$F9EB`/`$F9FC`,
  `wide_genl`, `wide_genr`) camera - 32 - OM and camera + 288 + OM; past the room, the other side
  is tried as the game does. The generators above and under Kuros take his x, unchanged.
- **Kuros' spells** (`kuros_attacks_4_3`, off by default). The spells (slots 1-2) end on a timer (bank 7
  `$CA33`); the original draws them on the screen only, they fly on unseen and hit what is there.
  On: the second pass leaves them out and they pass every margin's object (`wide_hit`), as the
  original's, unseen there, find nothing. Off: drawn in the margins, and they hit there (16-bit,
  `$8E2A`).
- **Two-screen rooms** (the generators above and under): the generators' place is the original's
  choice: if the unpushed place fails, the generator fails as the original; if the pushed one
  fails, the unpushed is used (`gen_place`). With `margin_enemies` off the edge spawns are not
  pushed (`gen_om`: OM 0), the game the original.
- **CPU time** (lag rule, brief items 23 and 25). The hack's code runs from the execution zone
  with the machine held (`$5007` bit 6): the PPU and the APU stand still while it runs, so it
  takes none of the game's frame time, the second pass included. Each hook gives back the game's
  instructions it stands in for one by one, with their read/write pattern, as the original
  would have run them on the same data (lot WAG-CORE2): `$501E n` for an instruction ending in
  reads, `$5024 n` then `$5023 n` for one ending in writes (`STA abs` 3 + 1, `STA abs,X` 4 + 1,
  `PHA` 2 + 1, a `JSR` 3, $82 and 1), so that an interrupt or a DMA falls on the original's own
  instruction boundary and cycle. Every hook's `JMP` or `JSR` stands for the first cycles of the
  first instruction it replaced, which is never shorter: `JMP` for the loads (`LDA zp` at
  `$87B8`, `$84B3`, `$EC39` and the generators, `LDA abs,X/Y` at `$EB19`, `$EB75`, `$8E3F`,
  `$8F68`, `$EBE4`, `$EC05`, the builders' tests, the nearness tests), for `STA abs,X` at the
  builders' clearing loops (`$85A6`, `$8A82`), for the table's `JMP` (`$8012`) and the NMI's
  `PHA`; `JSR` for the game's own `JSR` (`$87BE`, `$87C8`, `$87DC`, `$87EE`). The hooks go back
  to the game's next instruction with a `JMP` from the zone. Per hook: the list's band test
  `$EB19` the original's path across, instruction by instruction (10, 21/23, 26/28 or 19
  cycles); the entry's kind `$EB75` LDA's rest, `PHA`, `BPL` (Europe's taken `BPL` 4, a page
  crossed); the make's `$EC39` `TAX`, `STA abs,Y`; the objects' loop the table's `JMP`, `LDX`,
  then per slot `TXA`, `PHA`, `JSR` before the handler and `PLA`, `TAX`, `INX`, `CPX`, `BNE`
  after it, an asleep or held object's slot the original's empty slot's handler call
  instruction by instruction (`$A9CB` with kind 0 to its `RTS`, 42 cycles); the spells' test,
  Kuros' touch, the list's make and the builders' tests the load's last cycle (an empty slot's
  `BEQ` and `JMP` for a margin's object in the spells' test); the nearness tests the original's
  path; the generators `SEC`/`CLC`, `SBC`/`ADC #`, `STA abs,X`, `LDA zp`, `SBC`/`ADC #`; the
  frame's start and the pause's Select test `AND #`; the builders' clearing loop each entry's
  `STA abs,X`, the four `INX`, `BNE`, then its `RTS`; the NMI `LDA #`, `STA abs`, `JMP ()` (an
  NMI entering in the zone's code is game time in the core, so it is not charged again). Every
  hook's entry takes the zone's timeless bit when it is off (`HOLD_IN`: a state made without
  the pack, whose reset never ran), the 20 cycles run before it given back by a debt, and the
  frame's start sets the objects' margin before any other hook reads it (a state of another
  session). Anything done for an object the original does not have is held (`$501F`, bit 0):
  the awake margin objects' handlers, a spell's hit on them, the list's work on a margin's
  entry (its test down made in the zone, `list_down`); what the original itself does is charged
  exactly. So the game keeps its own frame timing at any margin: the split's wait is reached
  where the original reaches it, its lag frames are the original's (section 5). The overclock
  is `no_slowdown`'s alone (255, ended at the game's wait `$87F1`; `om_set` clears it when the
  aid is off).
- **No slowdown** (component `no_slowdown`, on): the playing frame's first call (`$87BE`,
  `JSR $CA8E`) becomes `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the camera's move (`$87C8`, `JSR $EEEF`): the
  camera `$54:$53` across and `$56:$55` down the next picture is scrolled to, and the playfield's
  bottom, line 176 (`REPORT`, status `$15`).
- **Invincible** (component `invincible`), bytes only: the eleven hurts of the life (bank 0
  `$9119`, `$915B`, `$917F`, `$91BE`, `$9247`, `$92B6`, `$930B`, `$9332`, `$94C6`, `$98AD`,
  `$D002`) made `SBC #$00`. The knock-back and the blinking after a hit stay.
- **Level select** (component `level_select`): Select while paused (`$84B3`, `wide_level`, the
  press edge-detected from the held pad) ends the pause as Start does and asks for the next
  domain; the first playing frame (`$87DC`, `wide_warp`) takes Kuros to that domain's main room
  the doors' way (`$9D61`, `$9D82`, `$9CDA`): `$00` by door `$62`, `$0F` by `$2F`, `$1C` by `$20`,
  `$28` by `$26`, `$39` by `$47`, then back to the first. The story's flags are not changed.

Not here, for this game: nothing of the options; the other files of the Hackset set are a Spanish
translation (a hack) and an overdump, not builds.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the list's treasures and items made for the margins (up to 160 pixels); every object drawn there |
| `invincible` | 1 | off | nothing hurts Kuros' life; the knock-back stays |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255, ended at the game's wait) |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select while paused: the next domain's main room |
| `margin_freeze` | 5 | off | the margins' treasures and enemies asleep until the game's own band |
| `margin_freeze_tint` | 6 | off | the asleep ones in grey |
| `kuros_attacks_4_3` | 7 | off | Kuros' spells unseen past the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the generators' flying enemies made at the wide view's edge |
| `margin_reserve` | 9 | on | margin objects leave two item slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | off | asleep list objects are pictures and take no slot |

With the widescreen off, the game is the original. With it on and every option off, only the
reset's path runs, ending on the game's own cycle: the game is the original byte for byte
(section 5), and a movie recorded without the pack keeps its sync.

## 5. Checks

- **Margins**: at margin 128 in the first room and in the five domains' main rooms (through the
  level select): the mountains, caves, rocks and the sea continuous in both margins, the room's
  sides empty past its edge, the title, the map and the status bar with empty margins. The model
  of the map against the nametable of the first room: 31 or 32 of 32 columns on each of the 24
  playfield rows (the one off is the incoming column under the masked left 8 pixels).
- **Parity** from power-on (start, the map, the first room walking, jumping, attacking, hit,
  dying and starting again), 6000 frames, the whole RAM at every 500th frame: without the pack
  (every option off) and with it at margin 0 and every option off, byte for byte, stack included;
  the same at margin 128 with every option off; with the margins' options on (7E1) at margin 0,
  the stack alone differs (10 bytes, the hooks' return addresses); at margin 128 with them on and
  the edge spawns off (6E1), the sprite page `$07` alone (the margins' sprites).
- **Lag** (a frame whose playing work does not reach `$87EA` before the next NMI; the probe
  `probes/zz_new.rs`, `CDL` with `LINES`, its machine cycles from the frame's start to `$87EA`;
  the same inputs for each run: walking, jumping, attacking, `no_slowdown` off, the margins'
  options on, 7E1):
  - margin 0, frame for frame against the original: the first room 2000 frames, the same 10 lag
    frames (661-670, the door's change) and `$87EA` reached on the same machine cycle on every
    frame (1990 of 1990); the Europe build the same (1990 of 1990, 10 lag frames);
  - margin 128 with the edge spawns off (6E1, the game the original's but for the margins'
    objects): the same 10 lag frames, `$87EA` on the same cycle on 1987 of 1990 (the other 3 the
    first frames after the state's load, 1-3 cycles off); Europe 1988 of 1990;
  - margin 128 against the original on the same inputs with every margin option on (the games
    then part, the edge spawns' enemies born further out): the first room 10 and 10 (the same
    frames), the split's wait at line 129 at most in both; Europe 10 and 10; earlier runs (before
    the judge's changes): `margin_freeze` off, 10 and 10; room `$28` 0 and 0;
    room `$39` 6000 frames 9 and 9 (`margin_freeze` off the same frames, on the room's change at
    1599 instead of 559); room `$04` (the whirlwinds) 1500 frames 10 and 10, then one more room
    change at 1487 on the pack's path (9 frames, no play frame late); room `$21` (the dragon)
    0 and 0, `margin_freeze` off too. No frame with the second pass cut.
- **Objects**: an enemy put at x - 58 of the camera drawn in the left margin; the list's objects
  of the first room made at 425-431 pixels instead of 294-302 (8 of 8 made in both runs); the
  reserve's test build (every margin spawn waits): the same 8 objects at 294-302, within 4 frames
  of the original's.
- **Asleep and slotless**: the margin objects of the first room asleep (`WV_SLEEP` 1) from their
  make at 348-380 pixels until they reach 304, then awake; greyed with the tint, red without; the
  pictures (`margin_freeze_slotless`) drawn grey at the same place and dropped at the make.
- **Edge spawns**: the generator's flying enemy (kind `$27`) of the first room made 128 pixels
  further out with the option at margin 128 (-192 against -64 once it has flown its first frame).
- **Kuros' spells** (the spell `$12` given by setting `$F3`, `$EF` and `$6B`): with the option off
  the spell is drawn at 288 pixels in the right margin; with it on, it is not.
- **Invincible**: the parity run's 6000 frames, the life `$6A` kept at 255 (without the option:
  255, 231, 207, 159, 111, 39, 15, dead, 255 again).
- **Smooth scrolling**: 445 moving frames of 600, the camera less the playfield's scroll 0 or 256
  only.
- **Level select**: Select while paused from the first room loads room `$0F`, then `$1C`, `$28`,
  `$39` and `$00` again (`$42`), Kuros standing at the door's place in each.

- **The game's own enemies** (births: an enemy slot 11-18 going from kind 0 to a kind, matched
  by kind and x within 24 pixels, or 24 of x pushed by OM for an edge spawn, within 30 frames):
  rooms `$1C`, `$39` and `$28` (states made without the pack at margin 0), 3000 frames each
  walking, jumping and attacking, margin 128, the margins' options on (7E1), against the
  original: room `$1C` 133 of 133, room `$39` 3 of 3, none missing, none late, the RAM the
  same frame for frame but the sprite page; room `$28` with the edge spawns off 64 of 64, the
  RAM the same frame for frame; with them on, its generators' enemies born 128 pixels further
  out (the option), and the games part from there.
- **Room `$10`** (its own builder, bank 1 `$88A8`, reached by a test build's level select, room
  `$10` by its door 9): its items and an enemy in the right margin drawn (the builder's end
  `$8A80` giving the pass its first free entry).
- **Bosses**: room `$04` (the two whirlwinds, kind `$30`, one born 304 pixels right in the
  margin) and room `$21` (the dragon, kinds `$6F`-`$72`), at margin 128 with `margin_freeze` on
  and off, 1500 frames each: the lag as above, the margin's whirlwind drawn; the bug of a marked
  object carried into the next room found there and fixed (section 3).
- **A later domain at length**: room `$39` (Icefire), 6000 frames at margin 128 with
  `margin_freeze` on and off, and at margin 0 (section 5's lag).

Not checked in play: the ending; the bosses beaten (the runs walk, jump and attack, they do not
play the fights through).

## 6. Other builds (A12)

- **Europe** (`694C801F`, PAL): 58 733 bytes differ, but banks 2-6 are the same (the map, its
  tables and bank 4's generators: the same decoder) and bank 7 differs only in its table at
  `$8024`; the RAM is the same. Banks 0 and 1 are rebuilt: bank 0's code 11-12 bytes on at the
  frame's start and the pause (`$87C0`, `$84BF`), 22 bytes on from `$8E2A` to `$9DD2`, 56 from
  `$CA8E` on; bank 1's entries, sprite builder and Kuros' picture in place, its split rewritten
  for the PAL timing (`$8C04`), its sprite tables 39 bytes back (`$B0EC`, `$AEC6`,
  `$AB14`, `$ACCC`, `$A916` ...). Every place was found by its bytes (`probes/eumap.py`, then
  checked by hand), the routines and tables the code uses given by their places (`G_xxxx` in
  `src/wide.s`, `EUROPE_GAME` in `tools/build.py`); each moved hook carries the game's bytes at
  its place, checked by the build. The game waits at `$87FC`.

### A. `src/wide.s`

```asm
; IronSword: Wizards & Warriors II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's RAM and ROM). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; AxROM: the whole of $8000-$FFFF is one of eight 32 KiB banks, written with the nametable page
; (bit 4) to $8000, mirrored in $C5. Bank 0 holds the frame and the reset; bank 1 the sprite
; builder and the status bar's split; bank 7 the objects' handlers and the music; the level's
; bank ($C4) its map and its generators. The game calls the others through $FFC0 (A the bank,
; Y the entry's offset in the bank's table at $80xx). Each hook below runs in the bank its
; place is in.
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/ironsword.rs): the room's
; map, read as the game's drawers read it.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
WIDE_CHARGE     = EXT + $01E    ; W: with the zone's hold, the machine runs that many cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code (until cleared)
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
WIDE_WRITE      = EXT + $023    ; W: as $501E, write cycles ending a game instruction
WIDE_GOON       = EXT + $024    ; W: cycles of a game instruction that goes on (bit 7: writes)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
LAYOUT          = $60           ; $5007: bit 6 the zone's code timeless, bit 5 the sprites' high
                                ; bytes kept per sprite page

; The game's routines and tables the hack uses, at their USA places; a build whose code is laid
; out otherwise (Europe) gives their places (tools/build.py, its BUILDS).
.macro game_at name, value
.ifndef name
name = value
.endif
.endmacro
game_at G_801C, $801C
game_at G_EB38, $EB38
game_at G_EB5F, $EB5F
game_at G_EB87, $EB87
game_at G_EBA9, $EBA9
game_at G_EB01, $EB01
game_at G_EB06, $EB06
game_at G_EB7B, $EB7B
game_at G_EBE2, $EBE2
game_at G_EC16, $EC16
game_at G_EC3F, $EC3F
game_at G_8E42, $8E42
game_at G_8EC3, $8EC3
game_at G_8ECA, $8ECA
game_at G_8F6B, $8F6B
game_at G_EBE7, $EBE7
game_at G_EC08, $EC08
game_at G_87BC, $87BC
game_at G_84B7, $84B7
game_at G_F3FB, $F3FB
game_at G_F40C, $F40C
G_83F5          = $83F5         ; bank 1 (the same in every build)
G_85BD          = $85BD
G_8683          = $8683
G_88FC          = $88FC
game_at G_ECB7, $ECB7
game_at G_CA8E, $CA8E
game_at G_EEEF, $EEEF
game_at G_8E2A, $8E2A
game_at G_9D61, $9D61
game_at G_9D82, $9D82
game_at G_9CDA, $9CDA
game_at G_B113, $B113
game_at G_B142, $B142
game_at G_AEED, $AEED
game_at G_AFBF, $AFBF
game_at G_ACF3, $ACF3
game_at G_ADF0, $ADF0
game_at G_AB3B, $AB3B
game_at G_AC17, $AC17
game_at G_A93D, $A93D
game_at G_AA3C, $AA3C
game_at G_A9AA, $A9AA
game_at G_A9B8, $A9B8
game_at G_A9CB, $A9CB
game_at G_8842, $8842
game_at G_EB64, $EB64
game_at G_EB69, $EB69

; The cycles of the game's code that differ between the builds by a branch's page crossing:
; the entry's BPL $EC1A at Europe's $EBB1 crosses a page (not the USA's $EB79). Europe's are given
; by tools/build.py.
.ifndef KIND_OBJ
KIND_OBJ        = 10            ; an entry's object: LDA 4 PHA 3 BPL 3
.endif
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: kuros_attacks_4_3
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
OPT_LEVEL       = $10           ; bit 4: level_select

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset (bank 0 $8001, JMP $8013, now JMP wide_boot; every bank's reset vector, $FF91, maps
; bank 0 and jumps to $8000): the game's CLD, LDX #$FF / TXS, INX / STX $2000, the margin asked
; for (the most the decoder fills; the extension gives the host's when it is less), the hack's
; code made timeless ($5007 bit 6: from that store on, the zone's code runs with the machine
; held, the PPU and the APU still), then the game's first wait for the vertical blank ($801C,
; BIT $2002 / BPL: a poll every 7 cycles). This path takes 14 cycles more than the game's (the
; stores 8, the loads 4, NOP 2; the JMP held), two polls exactly: the wait ends on the same
; cycle and the game runs as without the hack from there. No other code of the hack runs with
; every option off: each hook is in its option's component.
wide_boot:
    SEI
    CLD
    LDX      #$FF
    TXS
    INX
    STX      $2000
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    JMP      G_801C

; The hack's time. Its code runs from the execution zone with the machine held: it takes none of
; the game's frame time, and each hook gives back the cycles of the game's code it stands in for,
; as the original game would have spent them on the same data (CHARGE: the machine runs them
; now), less the hook's own instructions in the game's code (its JSR or JMP and the NOPs after
; it; DEBT when they are the more: the machine stays held as long once the zone is left). The
; game's routines run for the objects of the margins, which the original game does not have yet,
; run held too (HOLD_ON .. HOLD_OFF). The game keeps its own frame timing: its split under the
; status bar, its lag frames are the original's, at any margin; the overclock ($5006) is
; no_slowdown's alone.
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
; The game's instructions a hook stands in for are charged one by one with their read/write
; pattern (WIDESCREEN-EXTENSION.md, lot WAG-CORE2), so that an interrupt or a DMA falls on the
; original's own instruction boundary and cycle: CHARGE n, an instruction whose last cycles are
; reads ($501E: it ends there); GOON n, the first cycles of one that goes on ($5024, bit 7 for
; writes); WRITE n, the write cycles ending one ($5023). STA abs: GOON 3 / WRITE 1; STA abs,X:
; GOON 4 / WRITE 1; STA zp and PHA: GOON 2 / WRITE 1; JSR: GOON 3 / GOON $82 / CHARGE 1. The
; patch's own JMP (3) or JSR (6) stands for the first cycles of the first instruction replaced.
.macro GOON n
    PHP
    PHA
    LDA      #n
    STA      WIDE_GOON
    PLA
    PLP
.endmacro
.macro WRITE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_WRITE
    PLA
    PLP
.endmacro
; A hook's entry: the zone's timeless bit ($5007 bit 6) set when it is not yet (a state made
; without the pack: the reset that sets it never ran), the cycles run before it (PHP 3, PHA 3,
; LDA abs 4, AND # 2, BNE 2, LDA # 2, STA abs 4: 20) given back with a debt. Timeless, all of
; it is free. A and the flags kept.
.macro HOLD_IN
    PHP
    PHA
    LDA      WIDE_LAYOUT
    AND      #$40
    BNE      :+
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #20
    STA      WIDE_DEBT
:   PLA
    PLP
.endmacro
.macro HOLD_ON
    PHP
    PHA
    LDA      #$01
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro
.macro HOLD_OFF
    PHP
    PHA
    LDA      #$00
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro

; ---------------------------------------------------------------------------------------------
; The hack's RAM (EXT + $200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_ORIG         = EXT + $203    ; the list entry tested is in the game's own band (1) or a margin's (0)
WV_DXLO         = EXT + $204    ; the list entry's x less the camera's, low byte
WV_X            = EXT + $206    ; the second pass: the page's next sprite
WV_SLOT         = EXT + $207    ; the second pass: the object drawn
WV_FLIP         = EXT + $208    ; its flip ($40) as the game's $18
WV_DXL          = EXT + $209    ; its x less the camera's, 16 bits
WV_DXH          = EXT + $20A
WV_DYL          = EXT + $20B    ; its y less the camera's, 16 bits
WV_DYH          = EXT + $20C
WV_N            = EXT + $20D    ; its sprites left
WV_TINT         = EXT + $20E    ; its sprites greyed (1)
WV_S13          = EXT + $20F    ; the game's $13/$14, kept across the pass
WV_S14          = EXT + $210
WV_LIM          = EXT + $211    ; 256 - OM
WV_ROOM         = EXT + $212    ; the room the pictures were taken in
WV_NPIC         = EXT + $213    ; the slotless pictures held
WV_FREE         = EXT + $214    ; scratch: free item slots
WV_SLEEP        = EXT + $220    ; per slot (19): 0 awake, 1 an asleep list entry, $80 + r asleep at spawn point r
WV_SEEN         = EXT + $240    ; per slot (19): the kind seen at its last handler's call
WV_PICI         = EXT + $270    ; the slotless pictures (8): the list entry
WV_PICS         = EXT + $278    ; and its sprite

OM_MAX          = 160           ; the objects' margin at most: the game keeps an object within
                                ; [-256, 512) of the camera (bank 1 $8407), the list's band
                                ; widened by OM must stay inside it
NPIC            = 8             ; the slotless pictures at most
ITEM_FIRST      = 3             ; the list's objects are made in slots 3-10
ITEM_END        = 11
.ifndef KEEP_FREE
KEEP_FREE       = 2             ; margin_reserve: item slots a margin's spawn leaves free
.endif

WV_FREE0        = EXT + $290    ; the page's first entry the game's builder left free (0: full)
WV_SY           = EXT + $291    ; wide_start's Y
WV_SX           = EXT + $2EF    ; wide_start's X
WV_GOM          = EXT + $292    ; gen_om: the edge spawns' margin
WV_LHOLD        = EXT + $294    ; a margin's list entry held: the scan's return replaced (1)
WV_LRL          = EXT + $295    ; the scan's own return
WV_LRH          = EXT + $296
WV_LA           = EXT + $299    ; list_back's A and flags
WV_LP           = EXT + $29A
WV_LY           = EXT + $29F    ; wide_listx's Y
WV_LX           = EXT + $29B    ; the margin's entry held: its index
WV_LRNG         = EXT + $29C    ; and the game's $5E
WV_LZP          = EXT + $2A0    ; and the game's scratch $00-$19 (26)
LZP_N           = $1A
WV_HHOLD        = EXT + $297    ; a margin's object in the spells' test: 2 held, 1 the return replaced
WV_HX           = EXT + $298    ; wide_hit's X
WV_HRL          = EXT + $29D    ; the spells' loop's own return
WV_HRH          = EXT + $29E

; The game.
CAMERA_X        = $53
CAMERA_XH       = $54
CAMERA_Y        = $55
CAMERA_YH       = $56
WIDTH           = $40           ; the room's last screen across
ROOM            = $42
OBJ_KIND        = $02BE         ; per slot (19): the object's kind (0 free, 1 Kuros)
OBJ_X           = $0213
OBJ_XH          = $0226
OBJ_Y           = $024C
OBJ_YH          = $025F
OBJ_DIR         = $02D1
OBJ_SPRITE      = $030A
OBJ_ENTRY       = $0330         ; the list entry an item was made from
OBJ_STATE       = $02F7
LIST_KIND       = $058F         ; the room's list: kind, x, y
LIST_X          = $046B
LIST_XH         = $04B4
LIST_Y          = $04FD
LIST_YH         = $0546
REC_KIND        = $034F         ; the spawn points (12): kind (0 free), x, y
REC_X           = $035B
REC_XH          = $0367
REC_Y           = $0373
REC_YH          = $037F
OAM             = $0700
FARCALL         = $FFC0

; ---------------------------------------------------------------------------------------------
; The NMI (component margin_enemies; every bank's $FFDD, in place of PHA / LDA #$00, then the
; game's STA $8000 (bank 0) and JMP ($0452)): the same, from the zone, its time given back
; instruction by instruction: PHA 3 the hook's JMP, LDA # 2, STA abs 4, JMP () 5 (an NMI's entry
; in the zone's code is the game's time in the core: not charged here).
wide_nmi:
    HOLD_IN
    PHA
    CHARGE   2
    GOON     3
    WRITE    1
    CHARGE   5
    LDA      #$00
    STA      $8000
    JMP      ($0452)

; ---------------------------------------------------------------------------------------------
; The frame's end (component margin_enemies; bank 0 $87EE, in place of the JSR $FFC0 of LDA #$01
; / LDY #$0C / JSR $FFC0, the last call of the playing frame, after the status bar's split): the
; game's call (bank 1 $8AD0, Kuros' next picture, its loads the game's own), the objects' margin
; of the next frame, then the second sprite pass: the margins' objects, drawn after the game's
; sprites into the page's free entries, held (no frame time); back to the game's wait (JMP
; $87F1). Even: the hook's JSR 6 is the game's, the call's own code runs in the game's time, and
; an NMI meets the same instructions as in the original.
wide_tail:
    HOLD_IN
    CHARGE   0                      ; the game's JSR ended: its boundary
    JSR      FARCALL
    JSR      om_set
    LDA      WV_OM
    BEQ      :+
    JSR      wide_pass
:   RTS

; The objects' margin of this frame (WV_OM: the host's, at most OM_MAX, 0 with margin_enemies
; off) and the second pass (OM > 0); from the frame's end and, so that no hook reads a margin of
; another session (a state), from the frame's start too (om_set only there).
om_set:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    LDY      WIDE_OPTIONS
    TYA
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
@om:
    STA      WV_OM
    EOR      #$FF                   ; 256 - OM (0 with OM 0: no margin)
    CLC
    ADC      #$01
    STA      WV_LIM
    TYA                             ; no_slowdown off: no overclock (its own, if it was on)
    AND      #OPT_NO_SLOWDOWN
    BNE      :+
    STA      WIDE_OVERCLOCK
:   RTS

; ---------------------------------------------------------------------------------------------
; The room's list (bank 0 $EAC2, each frame 4 of its entries: kind, x, y; positive kinds are
; objects, made in slots 3-10 at $EBE2 while within [-48, 304) of the camera across and down;
; negative kinds are spawn points, kept as records $034F while on the screen, $EB7B).

; The list's band across (bank 0 $EB19, in place of the game's test of the x's high byte, A the
; low byte's difference, the carry its borrow): within [-48 - OM, 304 + OM) the entry goes on to
; the game's test across ($EB38, STA $05 of the high byte), else to the next entry ($EB5F).
; WV_ORIG tells whether it is in the game's own band.
wide_listx:
    HOLD_IN
    STA      WV_DXLO
    STY      WV_LY
    LDA      LIST_XH,X
    SBC      CAMERA_XH
    STA      WV_HI
    JSR      listx_charge
    LDA      WV_HI
    LDY      #$00
    STY      WV_ORIG
    CMP      #$00
    BEQ      @orig
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @far
    LDA      WV_DXLO                ; left: x >= -48 is the game's, x >= -48 - OM a margin's
    CMP      #$D0
    BCS      @orig
    LDA      #$D0
    SEC
    SBC      WV_OM
    BCC      @keep                  ; OM past 208: no limit within the page
    CMP      WV_DXLO
    BCC      @keep
    BEQ      @keep
    BCS      @far
@right:
    LDA      WV_DXLO                ; right: x < 304 the game's, x < 304 + OM a margin's
    CMP      #$30
    BCC      @orig
    LDA      #$30
    CLC
    ADC      WV_OM
    BCS      @keep
    CMP      WV_DXLO
    BCC      @far
    BEQ      @far
    BCS      @keep
@orig:
    INC      WV_ORIG
    JSR      listx_y
    LDA      WV_HI
    JMP      G_EB38
@keep:
    JSR      list_down              ; a margin's: its test down, the game's, here
    BCC      @far                   ; out: the original's next entry
    JSR      listx_y
    JSR      list_hold              ; in: the game's work on it held
    LDA      WV_HI
    JMP      G_EB38
@far:
    JSR      listx_y
    JMP      G_EB5F

; Y as the original's test across leaves it: $05 (the low byte's difference) once the high byte
; is 1 or $FF, else the game's.
listx_y:
    LDY      WV_LY
    LDA      WV_HI
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      :++
:   LDY      WV_DXLO
:   RTS

; A margin's entry X: the carry set when it is within the game's band down ($EB38-$EB5D: the y's
; high byte 0, 1 under 48 or $FF from -48 on), its own data untouched.
list_down:
    LDA      LIST_Y,X
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    LDA      LIST_YH,X
    SBC      CAMERA_YH
    BEQ      @in
    CMP      #$01
    BNE      :+
    LDA      WV_LO
    CMP      #$30
    BCC      @in
    BCS      @out
:   CMP      #$FF
    BNE      @out
    LDA      WV_LO
    CMP      #$D0
    BCS      @in
@out:
    CLC
    RTS
@in:
    SEC
    RTS

; A margin's list entry (from wide_listx): the game's work on it from here, which the original
; does not do (its test down $EB38, its make $EBE2 or registration $EB87), runs held, until the
; scan returns (its return replaced by list_back; its test down was passed here, list_down,
; so it never goes on to its next entry held). WV_LHOLD: 2 held. The entry's index, the game's
; scratch and its $5E are kept: an accepted entry ends the scan, which the original, rejecting
; it, does not; list_back gives them back and goes on with the scan as the original ($EB5F).
list_hold:
    STX      WV_LX
    LDY      #LZP_N - 1
:   LDA      $0000,Y
    STA      WV_LZP,Y
    DEY
    BPL      :-
    LDA      $5E
    STA      WV_LRNG
    LDA      WV_LHOLD
    BNE      :+
    TSX                             ; the scan's return, under this JSR's
    LDA      $0103,X
    STA      WV_LRL
    LDA      $0104,X
    STA      WV_LRH
    LDA      #<(list_back - 1)
    STA      $0103,X
    LDA      #>(list_back - 1)
    STA      $0104,X
    LDX      WV_LX
:   LDA      #$02
    STA      WV_LHOLD
    LDA      #$01
    STA      WIDE_HOLD
    RTS

; The scan's return: the hold off, the scan's RTS (run held) given back when it was, A and the
; flags kept.
list_back:
    PHP
    STA      WV_LA
    PLA
    STA      WV_LP
    LDA      WV_LHOLD
    CMP      #$02
    LDA      #$00
    STA      WV_LHOLD
    STA      WIDE_HOLD
    BCC      @ret
    LDA      WV_LRH                 ; ended on a margin's entry: the scan goes on as the original
    PHA
    LDA      WV_LRL
    PHA
    LDY      #LZP_N - 1
:   LDA      WV_LZP,Y
    STA      $0000,Y
    DEY
    BPL      :-
    LDA      WV_LRNG
    STA      $5E
    LDX      WV_LX
    JMP      G_EB5F
@ret:
    LDA      WV_LRH
    PHA
    LDA      WV_LRL
    PHA
    LDA      WV_LP
    PHA
    LDA      WV_LA
    PLP
    RTS


; The time of the game's test across ($EB19-$EB37) on this entry, as the original takes its path,
; one instruction at a time (the hook's JMP 3 stands for LDA abs,X's first 3): LDA's rest 1,
; SBC zp 3, BEQ (3 taken: the high byte 0); then CMP # 2, BNE (2 at 1); LDY zp 3, CPY # 2, BCC
; (3 under 48) or BCC 2 / BCS 3; at $FF: BNE 3, CMP # 2, BNE 2, LDY 3, CPY 2, BCS (3 from -48 on)
; or BCS 2 / BCC 3; else BNE 3, CMP 2, BNE 3. A and Y changed.
listx_charge:
    CHARGE   1
    CHARGE   3
    LDA      WV_HI
    BNE      :+
    CHARGE   3
    RTS
:   CHARGE   2
    CHARGE   2
    CMP      #$01
    BNE      @n1
    CHARGE   2
    CHARGE   3
    CHARGE   2
    LDA      WV_DXLO
    CMP      #$30
    BCS      :+
    CHARGE   3
    RTS
:   CHARGE   2
    CHARGE   3
    RTS
@n1:
    CHARGE   3
    CHARGE   2
    CMP      #$FF
    BNE      @else
    CHARGE   2
    CHARGE   3
    CHARGE   2
    LDA      WV_DXLO
    CMP      #$D0
    BCC      :+
    CHARGE   3
    RTS
:   CHARGE   2
    CHARGE   3
    RTS
@else:
    CHARGE   3
    RTS

; An entry of the list taken (bank 0 $EB75, in place of LDA $058F,X / PHA / BPL $EBE2, X the
; entry): its kind pushed as the game's; a spawn point goes on to the game's registration
; ($EB7B), an object to its make ($EBE2). An object of a margin waits (the kind pulled and the
; next entry, the game's $EC16) when margin_reserve would leave fewer than KEEP_FREE item slots,
; or becomes a picture with margin_freeze_slotless (and margin_freeze); the game's own band always
; goes on.
wide_kind:
    HOLD_IN
    LDA      LIST_KIND,X
    PHA
    BPL      :+
    CHARGE   1
    GOON     2
    WRITE    1
    CHARGE   2
    JMP      G_EB7B
:   CHARGE   1                      ; LDA abs,X's rest, PHA 2 + 1, BPL taken (Europe 4)
    GOON     2
    WRITE    1
    CHARGE   KIND_OBJ - 7
    LDA      WV_ORIG
    BNE      @go
    LDY      #ITEM_FIRST            ; already made (the game's own test, $EBE4): the game's way
@made:
    LDA      OBJ_KIND,Y
    CMP      #$5A
    BCC      :+
    CMP      #$6E
    BCS      :+
    TXA
    CMP      OBJ_ENTRY,Y
    BEQ      @go
:   INY
    CPY      #ITEM_END
    BNE      @made
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @reserve
    JSR      pic_take
    BCS      @wait                  ; a picture now, or already one
@reserve:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @go
    LDA      #$00
    STA      WV_FREE
    LDY      #ITEM_FIRST
:   LDA      OBJ_KIND,Y
    BNE      :+
    INC      WV_FREE
:   INY
    CPY      #ITEM_END
    BNE      :--
    LDA      WV_FREE
    CMP      #KEEP_FREE + 1
    BCS      @go
@wait:
    JMP      G_EC16
@go:
    JMP      G_EBE2

; X the entry: the carry set when it is a picture (taken now or held), clear when none is free.
; The sprite is the game's for the kind (bank 0 $ECB7, the make's).
pic_take:
    LDY      WV_NPIC
:   DEY
    BMI      :+
    TXA
    CMP      WV_PICI,Y
    BNE      :-
    SEC
    RTS
:   LDY      WV_NPIC
    CPY      #NPIC
    BCS      @full
    TXA
    STA      WV_PICI,Y
    LDA      LIST_KIND,X
    STY      WV_LO
    TAY
    LDA      G_ECB7,Y
    LDY      WV_LO
    STA      WV_PICS,Y
    INC      WV_NPIC
    SEC
    RTS
@full:
    CLC
    RTS

; An object of the list made (bank 0 $EC39, in place of LDA $51 / TAX / STA $0330,Y; Y the
; slot): asleep when it is a margin's and margin_freeze is on; its picture, if it had one,
; dropped (the game's own band reached).
wide_made:
    HOLD_IN
    CHARGE   2                      ; the hook's JMP for LDA zp 3; TAX 2, STA abs,Y 4 + 1
    GOON     4
    WRITE    1
    LDA      OBJ_KIND,Y
    STA      WV_SEEN,Y
    LDA      #$00
    STA      WV_SLEEP,Y
    LDA      WV_ORIG
    BNE      @pic
    LDA      #$01                   ; a margin's: marked (asleep with margin_freeze)
    STA      WV_SLEEP,Y
@pic:
    LDX      WV_NPIC
:   DEX
    BMI      @done
    LDA      WV_PICI,X
    CMP      $51
    BNE      :-
    JSR      pic_drop
@done:
    LDA      $51
    TAX
    STA      OBJ_ENTRY,Y
    JMP      G_EC3F

; Drops picture X (the last one moved into its place).
pic_drop:
    DEC      WV_NPIC
    LDA      WV_NPIC
    STY      WV_HI
    TAY
    LDA      WV_PICI,Y
    STA      WV_PICI,X
    LDA      WV_PICS,Y
    STA      WV_PICS,X
    LDY      WV_HI
    RTS

; ---------------------------------------------------------------------------------------------
; The objects' loop (component margin_enemies; bank 7 $8012, the bank's table entry of the loop
; $A9AA, called once each playing frame, JMP $A9AA now JMP wide_loop): the game's loop over the
; slots 1-18, each object's handler called ($A9CB), here held, its time given back where the
; game spends it (LDX 2 once; TXA 2 / PHA 3 / JSR 6 before each handler, PLA 4 / TAX 2 / INX 2 /
; CPX 2 / BNE 3 after it, the last BNE 2; the table's JMP and the handlers' RTS are the game's
; own). A list object made in a margin (wide_made: WV_SLEEP), which the original game does not
; have yet, until it reaches the game's band (x and y within [-48, 304) of the camera): with
; margin_freeze asleep, its handler not called, without it run held (no frame time); either way
; its slot costs the original's empty slot (the dispatch to kind 0). In the game's band it is
; handed to the game: removed, drawn as a picture of its entry until the game's own scan makes it
; there as the original does (wide_made drops the picture), so the game's objects are the
; original's from their make on. Past the objects' band
; ([-256, 512), the builder's, which skips it) it is removed. The spawn points' enemies are the
; game's alone: a point is registered as in the original, on the screen (a point registered from
; a margin took the spawners' turns, which pick a record by the frame's count, and its enemies
; the game's slots: the game's own spawns were not made, REVIEW point 2).
wide_loop:
    HOLD_IN
    CHARGE   0                      ; the table's JMP, the hook's own
    CHARGE   2                      ; LDX #
    LDX      #$01
@slot:
    CHARGE   2                      ; TXA
    GOON     2                      ; PHA
    WRITE    1
    GOON     3                      ; JSR $A9CB
    GOON     $82
    CHARGE   1
    TXA
    PHA
    LDA      OBJ_KIND,X
    CMP      WV_SEEN,X
    BNE      @new
    LDA      WV_SLEEP,X
    BNE      @marked
@go:
    JSR      G_A9CB
@next:
    CHARGE   4                      ; PLA
    CHARGE   2                      ; TAX
    CHARGE   2                      ; INX
    CHARGE   2                      ; CPX #
    PLA
    TAX
    INX
    CPX      #$13
    BEQ      @end
    CHARGE   3                      ; BNE taken
    JMP      @slot
@end:
    CHARGE   2                      ; BNE
    JMP      G_A9B8                 ; the game's loop's end, its RTS the game's
@new:
    STA      WV_SEEN,X              ; a new object (wide_made marks a margin's when it makes it)
    LDA      #$00
    STA      WV_SLEEP,X
    BEQ      @go
@marked:
    JSR      obj_far
    BCS      @remove
    JSR      item_in_band           ; the game's band reached: awake
    BCS      @wake
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @held
@empty:
    JSR      empty_slot             ; asleep: the original's empty slot
    JMP      @next
@held:
    JSR      empty_slot             ; the original's empty slot, then the handler held
    HOLD_ON
    JSR      G_A9CB
    HOLD_OFF
    JMP      @next
@remove:
    LDA      #$00
    STA      OBJ_KIND,X
    STA      WV_SLEEP,X
    STA      WV_SEEN,X
    BEQ      @empty
@wake:
    LDA      OBJ_ENTRY,X            ; the game's band reached: handed to the game, which makes it
    TAX                             ; from its list as the original (a picture until then)
    JSR      pic_take
    PLA
    PHA
    TAX
    JMP      @remove

; The original's handler call on an empty slot ($A9CB, kind 0), instruction by instruction:
; LDA abs,X 4, SEC 2, SBC # 2, BCC 3, LDA abs,X 4, TAY 2, LDA abs,Y 4, STA zp 2 + 1, LDA abs,Y
; 4, STA zp 2 + 1, JMP () 5, the kind's handler RTS 6 ($A9A9). A, X and the flags kept.
empty_slot:
    CHARGE   4
    CHARGE   2
    CHARGE   2
    CHARGE   3
    CHARGE   4
    CHARGE   2
    CHARGE   4
    GOON     2
    WRITE    1
    CHARGE   4
    GOON     2
    WRITE    1
    CHARGE   5
    CHARGE   6
    RTS

; X the slot: the carry set when its object is past the objects' band, [-256, 512) across.
obj_far:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    CMP      #$FF
    BEQ      :+
    CMP      #$02
    RTS
:   CLC
    RTS

; X the slot: the carry set when its object is within [-48, 304) of the camera across and down.
item_in_band:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    JSR      band_304
    BCC      :+
    LDA      OBJ_Y,X
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    LDA      OBJ_YH,X
    SBC      CAMERA_YH
    JMP      band_304
:   RTS

; A the high byte, WV_LO the low one: the carry set within [-48, 304).
band_304:
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO
    CMP      #$D0
    RTS
@right:
    LDA      WV_LO
    CMP      #$30
    BCS      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; The spells' hits (component margin_enemies; bank 0 $8E3F, in place of LDA $02BE,X, the loop of
; Kuros' spells, Y, against the objects, X; the hook's JMP 3 for its first cycles): a margin's
; object is the original's empty slot (LDA's rest 1, BEQ taken 3, JMP $8ECA 3) with margin_freeze
; or kuros_attacks_4_3 (the original's spells, unseen past the screen's edge, find nothing there),
; and when the original's test, made here on it (spell_test, the game's $8E44-$8EC1, no game RAM
; written), finds no hit. A hit on it, which the original does not have, runs the game's way
; held ($8EC3: the item's or the enemy's), to the loop's return (replaced by hit_back).
wide_hit:
    HOLD_IN
    CHARGE   1
    LDA      WV_SLEEP,X
    BEQ      @game
    LDA      OBJ_KIND,X
    BEQ      @game
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE | OPT_ATTACKS_4_3
    BNE      @free
    JSR      spell_test
    BCS      @hit
@free:
    CHARGE   3
    CHARGE   3
    JMP      G_8ECA
@game:
    LDA      OBJ_KIND,X
    JMP      G_8E42
@hit:
    STX      WV_HX
    TSX                             ; the loop's return ($8E2A's caller)
    LDA      $0101,X
    STA      WV_HRL
    LDA      $0102,X
    STA      WV_HRH
    LDA      #<(hit_back - 1)
    STA      $0101,X
    LDA      #>(hit_back - 1)
    STA      $0102,X
    LDA      #$02
    STA      WV_HHOLD
    LDA      #$01                   ; $501F holds on its bit 0
    STA      WIDE_HOLD
    LDX      WV_HX
    JMP      G_8EC3

; The original's test of spell Y against object X ($8E44-$8EC1), the carry set on a hit: the
; enemies' kinds $18-$58 (slots 11-17), the items' $6B, $6C and $5A (not in states $0D, $0E);
; within 12 pixels across and down, as the game's 16-bit tests. Only WV_LO written.
spell_test:
    LDA      OBJ_KIND,X
    CPX      #$0B
    BCC      @item
    CMP      #$18
    BCC      @no1
    CMP      #$59
    BCS      @no1
    BCC      @dist
@no1:
    CLC
    RTS
@item:
    CMP      #$6C
    BEQ      @dist
    CMP      #$6B
    BEQ      @dist
    CMP      #$5A
    BNE      @no1
    LDA      OBJ_STATE,X
    CMP      #$0D
    BEQ      @no1
    CMP      #$0E
    BEQ      @no1
@dist:
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X,Y
    BCS      @xp
    STA      WV_LO
    LDA      OBJ_XH,X
    SBC      OBJ_XH,Y
    CMP      #$FF
    BNE      @no
    LDA      WV_LO
    CMP      #$F4
    BCC      @no
    BCS      @y
@xp:
    STA      WV_LO
    LDA      OBJ_XH,X
    SBC      OBJ_XH,Y
    BNE      @no
    LDA      WV_LO
    CMP      #$0C
    BCS      @no
@y:
    LDA      OBJ_Y,X
    SEC
    SBC      OBJ_Y,Y
    BCS      @yp
    STA      WV_LO
    LDA      OBJ_YH,X
    SBC      OBJ_YH,Y
    CMP      #$FF
    BNE      @no
    LDA      WV_LO
    CMP      #$F4
    BCC      @no
    BCS      @yes
@yp:
    STA      WV_LO
    LDA      OBJ_YH,X
    SBC      OBJ_YH,Y
    BNE      @no
    LDA      WV_LO
    CMP      #$0C
    BCS      @no
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; The spells' loop return, after a hit on a margin's object: the hold off, the return given
; back (the frame from then on is not the original's: a spell hit a margin's object).
hit_back:
    PHP
    PHA
    LDA      #$00
    STA      WV_HHOLD
    STA      WIDE_HOLD
    PLA
    PLP
    PHA
    PHA
    PHP
    PHA
    TSX
    LDA      WV_HRH
    STA      $0104,X
    LDA      WV_HRL
    STA      $0103,X
    PLA
    PLP
    RTS

; The game's loops over the item slots see a margin's object as the original's empty slot:
; X or Y the slot, A its kind or 0, the flags of the load (the hook's JMP 3 for LDA abs,X/Y's
; first cycles, its last one charged).
kind_x:
    LDA      WV_SLEEP,X
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      OBJ_KIND,X
    RTS
kind_y:
    LDA      WV_SLEEP,Y
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      OBJ_KIND,Y
    RTS

; The list's make (component margin_enemies; bank 0 $EBE4 and $EC05, LDA $02BE,Y, its search of
; the slots 3-10 for the entry's object and a free slot): for the game's own entry a margin's
; object is an empty slot, as in the original, which its make may take (wide_made then unmarks
; it; the list makes the margin's object again later); for a margin's entry (held) the slots as
; they are, its object found.
lkind:
    LDA      WV_LHOLD
    CMP      #$02
    BNE      kind_y
    LDA      OBJ_KIND,Y
    RTS
wide_lk_ebe4:
    HOLD_IN
    CHARGE   1
    JSR      lkind
    JMP      G_EBE7
wide_lk_ec05:
    HOLD_IN
    CHARGE   1
    JSR      lkind
    JMP      G_EC08

; Kuros' touch of the items (component margin_enemies; bank 0 $8F68, LDA $02BE,X, the loop over
; the slots 3-10 against Kuros): a margin's object is an empty slot, as in the original (it is
; never within Kuros' reach there).
wide_ckind:
    HOLD_IN
    CHARGE   1
    JSR      kind_x
    JMP      G_8F6B

; The sprite builders' slot tests (component margin_enemies; bank 1 $83F2, $85BA, $8680 and room
; $10's $88F9, LDA $02BE,Y): a margin's object is an empty slot to them, as in the original (the
; second pass draws it).
wide_bk_83f2:
    HOLD_IN
    CHARGE   1
    JSR      kind_y
    JMP      G_83F5
wide_bk_85ba:
    HOLD_IN
    CHARGE   1
    JSR      kind_y
    JMP      G_85BD
wide_bk_8680:
    HOLD_IN
    CHARGE   1
    JSR      kind_y
    JMP      G_8683
wide_bk_88f9:
    HOLD_IN
    CHARGE   1
    JSR      kind_y
    JMP      G_88FC

; ---------------------------------------------------------------------------------------------
; The second sprite pass (from wide_tail, OM > 0): the game's sprite builder (bank 1 $83E3,
; before the status bar's split) draws each sprite whose x is on the screen; here, after the
; split, the sprites of the objects in a margin of OM are added to the page's free entries
; (after the last one the game drew), their high bytes in WIDE_SPRHI (the page $07, high bytes
; kept per page). The screen's sprites are never pushed out; when the page is full the margins'
; sprites are left out, in the game's alternating slot order ($BB). Bank 1 is mapped for the
; game's sprite tables.
wide_pass:
    LDA      $C5
    PHA
    AND      #$18
    ORA      #$01
    STA      $C5
    STA      $8000
    LDA      $13
    STA      WV_S13
    LDA      $14
    STA      WV_S14
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #$07
    STA      WIDE_PAGE
    LDA      WV_FREE0               ; after the last sprite the game drew (wide_free), from
    BEQ      @end                   ; $48 on (the status bar's sprites before); 0: the page full
    CMP      #$48
    BCS      :+
    LDA      #$48
:   STA      WV_X
    LDA      #$01
    LDY      $BB
    CPY      #$01
    BEQ      @up
    LDY      #18
@down:
    JSR      pass_object
    BCS      @end                   ; the page full: no picture either
    DEY
    BNE      @down
    BEQ      @pics
@up:
    LDY      #1
:   JSR      pass_object
    BCS      @end
    INY
    CPY      #19
    BNE      :-
@pics:
    JSR      pass_pictures
@end:
    LDA      WV_S13
    STA      $13
    LDA      WV_S14
    STA      $14
    PLA
    STA      $C5
    STA      $8000
    RTS

; Y the slot: its sprites in the margins. The carry set when the page is full. Y kept.
pass_object:
    LDA      OBJ_KIND,Y
    BNE      :+
@none:
    CLC
    RTS
:    CPY      #$03                   ; Kuros' spells (slots 1-2) with kuros_attacks_4_3: unseen
    BCS      :+                     ; past the screen's edge, as the original's
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @none
:   STY      WV_SLOT
    LDA      OBJ_X,Y
    SEC
    SBC      CAMERA_X
    STA      WV_DXL
    LDA      OBJ_XH,Y
    SBC      CAMERA_XH
    STA      WV_DXH
    BEQ      @mid
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @none
:   JMP      @near
@mid:
    LDA      WV_DXL                 ; on the screen, 64 pixels from both edges: no margin sprite
    CMP      #$40
    BCC      @near
    CMP      #$C0
    BCC      @none
@near:
    LDA      OBJ_Y,Y
    SEC
    SBC      CAMERA_Y
    STA      WV_DYL
    LDA      OBJ_YH,Y
    SBC      CAMERA_YH
    STA      WV_DYH
    CMP      #$00
    BEQ      :+
    CMP      #$FF
    BNE      @none
:   LDA      #$00
    STA      WV_TINT
    LDA      WV_SLEEP,Y
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    INC      WV_TINT
:   LDA      OBJ_DIR,Y              ; the flip, as the game's (bank 1 $849F)
    LSR      A
    LDA      #$00
    BCC      :+
    LDA      #$40
:   STA      WV_FLIP
    LDA      OBJ_SPRITE,Y
    CMP      #$FF
    BNE      :+
    CLC
    RTS
:
    JSR      sprite_table
    JSR      emit
    LDY      WV_SLOT
    RTS

; A the sprite, Y the slot: ($13) the game's sprite (bank 1 $84A9-$8508).
sprite_table:
    TAX
    CPY      #$03
    BCS      :+
    LDA      G_B113,X
    STA      $13
    LDA      G_B142,X
    STA      $14
    RTS
:   CPY      #$0B
    BCS      :+
    LDA      G_AEED,X
    STA      $13
    LDA      G_AFBF,X
    STA      $14
    RTS
:   LDY      ROOM
    LDA      $8A8C,Y
    BEQ      @a93d
    BPL      @ab3b
    LDA      G_ACF3,X
    STA      $13
    LDA      G_ADF0,X
    STA      $14
    RTS
@ab3b:
    LDA      G_AB3B,X
    STA      $13
    LDA      G_AC17,X
    STA      $14
    RTS
@a93d:
    LDA      G_A93D,X
    STA      $13
    LDA      G_AA3C,X
    STA      $14
    RTS

; The sprites of ($13) at WV_DX/WV_DY, flipped by WV_FLIP (as the game's emitter, bank 1
; $8508-$8587: count, then x, y, tile, attributes per sprite; x negated when flipped, the
; attributes EOR the flip): those in a margin of OM written from WV_X on, the others left to the
; game's builder. The carry set when the page is full.
WV_OFF          = EXT + $215
WV_SXL          = EXT + $216
WV_SXH          = EXT + $217
WV_SYL          = EXT + $218
emit:
    LDA      WV_X                   ; the page full (never past its end, never over the status
    BNE      :+                     ; bar's sprite 0)
    SEC
    RTS
:   LDY      #$00
    LDA      ($13),Y
    STA      WV_N
    BNE      :+
    CLC
    RTS
:
    INY
@sprite:
    LDA      ($13),Y                ; x
    INY
    BIT      WV_FLIP
    BVC      :+
    EOR      #$FF
    CLC
    ADC      #$01
:   STA      WV_OFF
    CLC
    ADC      WV_DXL
    STA      WV_SXL
    LDA      #$00
    BIT      WV_OFF
    BPL      :+
    LDA      #$FF
:   ADC      WV_DXH
    STA      WV_SXH
    LDA      ($13),Y                ; y
    INY
    STA      WV_OFF
    CLC
    ADC      WV_DYL
    STA      WV_SYL
    LDA      #$00
    BIT      WV_OFF
    BPL      :+
    LDA      #$FF
:   ADC      WV_DYH
    BNE      @skip                  ; off the playfield down: the game's rule
    LDA      WV_SYL                 ; and above the status bar's split (line 176), under which
    CMP      #176                   ; the game turns the sprites off
    BCS      @skip
    LDA      WV_SXH                 ; across: in a margin of OM only
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @skip
    LDA      WV_SXL
    CMP      WV_LIM
    BCS      @put
    BCC      @skip
@right:
    LDA      WV_SXL
    CMP      WV_OM
    BCS      @skip
@put:
    LDX      WV_X
    LDA      WV_SYL
    STA      OAM,X
    LDA      ($13),Y
    INY
    STA      OAM + 1,X
    LDA      ($13),Y
    INY
    EOR      WV_FLIP
    STA      OAM + 2,X
    LDA      WV_SXL
    STA      OAM + 3,X
    LDA      WV_SXH
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    STX      WV_X
    BNE      @next
    SEC                             ; the page is full
    RTS
@skip:
    INY
    INY
@next:
    DEC      WV_N
    BEQ      :+
    JMP      @sprite
:
@done:
    CLC
    RTS

; The slotless pictures (margin_freeze_slotless): each list entry held is drawn where the list
; places it, with the sprite of its kind and the tint, the way a list object of slots 3-10 is
; drawn; one past the objects' band ([-256, 512) across, the game's), or taken (its kind 0), is
; dropped. The carry set when the page is full.
pass_pictures:
    LDX      WV_NPIC
@pic:
    DEX
    BPL      :+
    JMP      @done
:
    STX      WV_SLOT
    LDY      WV_PICI,X
    LDA      LIST_KIND,Y
    BEQ      @drop
    LDA      LIST_X,Y
    SEC
    SBC      CAMERA_X
    STA      WV_DXL
    LDA      LIST_XH,Y
    SBC      CAMERA_XH
    STA      WV_DXH
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @drop
:   LDA      LIST_Y,Y
    SEC
    SBC      CAMERA_Y
    STA      WV_DYL
    LDA      LIST_YH,Y
    SBC      CAMERA_YH
    STA      WV_DYH
    BEQ      :+
    CMP      #$FF
    BNE      @keep
:   LDA      #$00
    STA      WV_FLIP
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT | OPT_FREEZE
    CMP      #OPT_TINT | OPT_FREEZE
    BNE      :+
    INC      WV_TINT
:   LDA      WV_PICS,X
    TAX
    LDA      G_AEED,X
    STA      $13
    LDA      G_AFBF,X
    STA      $14
    JSR      emit
    BCS      @full
@keep:
    LDX      WV_SLOT
    JMP      @pic
@drop:
    LDY      #$00
    JSR      pic_drop
    LDX      WV_SLOT
    JMP      @pic
@full:
    RTS
@done:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (component margin_edge_spawns): the generators' x at the screen's edge (bank 0
; $F3E1 and its copy in bank 4 $F9DD, the flying enemies of the edges, in place of the game's
; camera - 32 and camera + 288) pushed out by OM: camera - 32 - OM ($F3EF / $F9EB, A the high
; byte for the game's BPL) and camera + 288 + OM ($F400 / $F9FC, A the high byte for the game's
; CMP $40, the room's last screen: past it the other side is tried, as the game does).
; Each site's hook JMP stands for its LDA zp 3; SEC/CLC 2, SBC/ADC # 2, STA abs,X 4 + 1, LDA zp 3,
; SBC/ADC # 2 charged; back to the game's next instruction.
wide_genl_0:
    HOLD_IN
    JSR      wide_genl
    JMP      G_F3FB
wide_genl_4:
    HOLD_IN
    JSR      wide_genl
    JMP      $F9F7
wide_genr_0:
    HOLD_IN
    JSR      wide_genr
    JMP      G_F40C
wide_genr_4:
    HOLD_IN
    JSR      wide_genr
    JMP      $FA08
gen_charge:
    CHARGE   2
    CHARGE   2
    GOON     4
    WRITE    1
    CHARGE   3
    CHARGE   2
    RTS

wide_genl:
    JSR      gen_charge
    LDA      CAMERA_X               ; the original's place, camera - 32
    SEC
    SBC      #$20
    STA      WV_LO
    LDA      CAMERA_XH
    SBC      #$00
    STA      WV_HI
    BMI      gen_place              ; out of the room: the original's other choice
    JSR      gen_om
    LDA      WV_LO
    SEC
    SBC      WV_GOM
    STA      WV_SXL
    LDA      WV_HI
    SBC      #$00
    BMI      gen_place              ; pushed out of the room: the original's place
    STA      WV_HI
    LDA      WV_SXL
    STA      WV_LO
gen_place:
    LDA      WV_LO
    STA      OBJ_X,X
    LDA      WV_HI
    RTS

wide_genr:
    JSR      gen_charge
    LDA      CAMERA_X               ; the original's place, camera + 288
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      CAMERA_XH
    ADC      #$01
    STA      WV_HI
    CMP      WIDTH                  ; past the room's last screen: the original's other choice
    BEQ      :+
    BCS      gen_place
:   JSR      gen_om
    LDA      WV_LO
    CLC
    ADC      WV_GOM
    STA      WV_SXL
    LDA      WV_HI
    ADC      #$00
    CMP      WIDTH
    BEQ      :+
    BCS      gen_place              ; pushed out of the room: the original's place
:   STA      WV_HI
    LDA      WV_SXL
    STA      WV_LO
    JMP      gen_place

; WV_GOM the objects' margin of the edge spawns: OM, 0 with margin_enemies off (the original).
gen_om:
    LDA      #$00
    STA      WV_GOM
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WV_OM
    STA      WV_GOM
:   RTS

; ---------------------------------------------------------------------------------------------
; No slowdown (component no_slowdown; bank 0 $87BE, in place of JSR $CA8E, the playing frame's
; first call): nearly a frame more of CPU time (overclock 255), ended at the game's wait.
wide_clock:
    HOLD_IN
    CHARGE   0                      ; the game's JSR ended: its boundary
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      G_CA8E

; Smooth scrolling (component smooth_scroll; bank 0 $87C8, in place of JSR $EEEF, the camera's
; move): the camera the next picture is scrolled to ($02/$03 the NMI writes, from $54:$53 and
; $56:$55 moved together), across and down, and the playfield's bottom (line 176, the status
; bar's split under it).
wide_smooth:
    HOLD_IN
    CHARGE   0
    JSR      G_EEEF
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_XH
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_YH
    STA      REPORT + 5
    LDA      #176
    STA      REPORT + 7
    LDA      #$15                   ; x, y and the bottom
    STA      REPORT
    RTS

; ---------------------------------------------------------------------------------------------
; The playing frame's start (component margin_enemies; bank 0 $87B8, in place of LDA $1A / AND
; #$10, the Start test, after the game's LDA $2002): the sprite page's high bytes cleared (the
; NMI's DMA has just taken those of the last pass), so that a frame or a screen without the
; second pass (a frame cut by the next NMI, the pause, the spell screen, the map, a room's change)
; shows no sprite in a margin; the high bytes kept per page. A new room ($42 changed, whatever
; the frame did before) drops the pictures and removes the margins' objects still marked: an
; asleep one never runs the handler that would end it there, and its sprite belongs to the last
; room's tables. The hook's JMP for LDA zp 3, AND # 2 charged; the objects' margin set (om_set)
; and the holds of a frame the next NMI cut dropped, before any other hook of the frame.
wide_start:
    HOLD_IN
    CHARGE   2
    STX      WV_SX
    STY      WV_SY
    LDA      #$00
    STA      WV_LHOLD
    STA      WV_HHOLD
    JSR      om_set
    LDA      #$00
    STA      WV_FREE0               ; (the builder's end, wide_free, sets it)
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #$07
    STA      WIDE_PAGE
    LDA      ROOM
    CMP      WV_ROOM
    BEQ      @same
    STA      WV_ROOM
    LDA      #$00
    STA      WV_NPIC
    LDX      #18
:   LDA      WV_SLEEP,X
    BEQ      :+
    LDA      #$00
    STA      WV_SLEEP,X
    STA      OBJ_KIND,X
    STA      WV_SEEN,X
:   DEX
    BNE      :--
@same:
    LDX      WV_SX
    LDY      WV_SY
    LDA      $1A
    AND      #$10
    JMP      G_87BC

; ---------------------------------------------------------------------------------------------
; The sprite builders' end (component margin_enemies; bank 1 $85A4, the playing frame's builder,
; and $8A80, room $10's: LDA #$F8 / STA $0700,X / INX x 4 / BNE, the page's rest cleared, then
; RTS): the same loop, X its first free entry kept for the second pass (WV_FREE0). A page the
; builder filled ends without it (WV_FREE0 0, wide_start's).

wide_free_1:
    HOLD_IN
    GOON     1                      ; STA abs,X: the hook's JMP for its first 3
    JSR      wide_free
    RTS
wide_free:
    STX      WV_FREE0
    LDA      #$F8
    BNE      @first
:   GOON     4                      ; STA abs,X
@first:
    WRITE    1
    STA      OAM,X
    CHARGE   2                      ; INX x 4
    CHARGE   2
    CHARGE   2
    CHARGE   2
    INX
    INX
    INX
    INX
    BEQ      :+
    CHARGE   3                      ; BNE taken
    JMP      :-
:   CHARGE   2                      ; BNE
    CHARGE   6                      ; RTS (the zone's RTS stands for the game's)
    RTS

; Kuros' nearness across (component margin_enemies; bank 4 $F5CF and bank 7 $B606, in place of
; LDA $0213,X / SEC / SBC $0213 / BCS / EOR #$FF / ADC #$01, the distance on 8 bits that a
; handler compares with 16 or 12): the distance on 16 bits, $FF past 255. An object in a margin,
; 256 pixels off, passed the game's test.
wide_near_4:
    HOLD_IN
    JSR      wide_near
    JMP      $F5DC
wide_near_7:
    HOLD_IN
    JSR      wide_near
    JMP      $B613
wide_near:
    CHARGE   1                      ; the game's path: LDA abs,X's rest, SEC 2, SBC abs 4, BCS
    CHARGE   2                      ; 3, or BCS 2, EOR # 2, ADC # 2
    CHARGE   4
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    BCC      :+
    CHARGE   3
    JMP      :++
:   CHARGE   2
    CHARGE   2
    CHARGE   2
:   LDA      WV_OM                  ; no objects' margin: the game's own 8 bits
    BNE      :+
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    BCS      @end
    EOR      #$FF
    ADC      #$01
@end:
    RTS
:   LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    STA      WV_LO
    LDA      OBJ_XH,X
    SBC      OBJ_XH
    BEQ      @pos
    CMP      #$FF
    BNE      @far
    LDA      WV_LO
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    RTS
@pos:
    LDA      WV_LO
    RTS
@far:
    LDA      #$FF
    RTS

; ---------------------------------------------------------------------------------------------
; Level select (component level_select). Select pressed while paused (bank 0 $84B3, in place of
; LDA $1A / AND #$10, the pause's test of Start; the press edge-detected from the held pad $19)
; asks for the next domain's main room and leaves the pause as Start does; the first playing
; frame (bank 0 $87DC, in place of JSR $8E2A) takes Kuros there through the game's way into a
; room (bank 0 $9CDA, the doors' end: the room $42, the door's record $9DD2 + 5 t, its place
; $9D82). The domains: Wind (rooms $00-$0E, main room $00), $0F-$1B ($0F), $1C-$27 ($1C),
; $28-$38 ($28), Icefire mountain $39-$3E ($39); the next after the last is the first.
WV_SELH         = EXT + $2F0    ; Select held on the last pause frame
WV_WARP         = EXT + $2F1    ; the domain asked for, plus 1 (0: none)

wide_level:
    HOLD_IN
    CHARGE   2                      ; the hook's JMP for LDA zp 3, AND # 2
    LDA      $19
    AND      #$20
    TAY
    EOR      WV_SELH
    AND      #$20
    STY      WV_SELH
    BEQ      @start
    TYA
    BEQ      @start                 ; released
    LDA      ROOM                   ; the next domain
    LDY      #$02
    CMP      #$0F
    BCC      @set
    INY
    CMP      #$1C
    BCC      @set
    INY
    CMP      #$28
    BCC      @set
    INY
    CMP      #$39
    BCC      @set
    LDY      #$01
@set:
    STY      WV_WARP
    LDA      #$10                   ; as Start: the pause ends
    JMP      G_84B7
@start:
    LDA      $1A
    AND      #$10
    JMP      G_84B7

wide_warp:
    HOLD_IN
    CHARGE   0
    LDY      WV_WARP
    BEQ      @none
    LDA      #$00
    STA      WV_WARP
    LDA      $70                    ; a room's change already under way: nothing
    ORA      $47
    BNE      @none
    DEY                             ; the domain's door t and room
    BNE      :+
    LDY      #$62
    LDA      #$00
    BEQ      @go
:   DEY
    BNE      :+
.ifdef WARPROOM
    LDY      #WARPT                 ; (a test build: a room and its door)
    LDA      #WARPROOM
.else
    LDY      #$2F
    LDA      #$0F
.endif
    BNE      @go
:   DEY
    BNE      :+
    LDY      #$20
    LDA      #$1C
    BNE      @go
:   DEY
    BNE      :+
    LDY      #$26
    LDA      #$28
    BNE      @go
:   LDY      #$47
    LDA      #$39
@go:
    PHA
    LDA      ROOM                   ; as a door (bank 0 $9A43): the room left
    STA      $43
    JSR      G_9D61                  ; ($05) the door's record
    JSR      G_9D82                  ; Kuros at its place
    PLA
    LDY      #$03
    JSR      G_9CDA                  ; the room, its way in, the change started
@none:
    JMP      G_8E2A

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the IronSword: Wizards & Warriors II (USA) widescreen hack pack.

Usage: python -I tools/build.py <IronSword - Wizards & Warriors II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, AxROM (mapper 7: 256 KiB of PRG in eight
32 KiB banks, the whole of $8000-$FFFF switched at once; bank 0 holds the game's frame and the
reset, bank 1 the sprite builder and the status bar's split, bank 7 the objects' handlers and the
music, the level's bank its map and its enemy generators). A hook's place is written here as a
32 KiB bank of the file and a CPU address; the pack counts in 16 KiB banks (bank x 2, plus 1 for
$C000-$FFFF). Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies
them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65,
run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are the
decoder's (Zaxnes, wide_decode/ironsword.rs).
"""

NAME = 'IronSword: Wizards & Warriors II (USA) widescreen'
SOURCE_CRC = 0x2328046E         # IronSword - Wizards & Warriors II (USA), data without the header
# The builds: (name, region, places moved from the USA's, the assembler's defines, routines moved).
# Europe (PAL, 694C801F): banks 2-6 the same (the map, the generators of bank 4), bank 7 but its
# table at $8024; banks 0 and 1 rebuilt: bank 0's code 11-12 bytes on at the frame's start and
# the pause, 22 bytes on from $8E2A to $9DD2, 56 from $CA8E on; bank 1's code the same but its
# sprite tables 39 bytes back. Each place was found by its bytes (probes/eumap.py), the same RAM.
EUROPE_GAME = {0x8E2A: 0x8E40, 0x9D61: 0x9D77, 0x9D82: 0x9D98, 0x9CDA: 0x9CF0,
               0xCA8E: 0xCAC6, 0xEEEF: 0xEF27, 0xEB38: 0xEB70, 0xEB5F: 0xEB97, 0xEB87: 0xEBBF,
               0xEBA9: 0xEBE1, 0xEB01: 0xEB39, 0xEB06: 0xEB3E, 0xEB7B: 0xEBB3, 0xEBE2: 0xEC1A,
               0xEC16: 0xEC4E, 0xECB7: 0xECEF, 0xF3FB: 0xF433, 0xF40C: 0xF444, 0x8E42: 0x8E58, 0x8EC3: 0x8ED9, 0x8ECA: 0x8EE0, 0x8F6B: 0x8F81, 0xEBE7: 0xEC1F, 0xEC08: 0xEC40, 0x87BC: 0x87C7, 0x84B7: 0x84C3, 0xEC3F: 0xEC77, 0x87F1: 0x87FC, 0x8842: 0x884D, 0xEB64: 0xEB9C, 0xEB69: 0xEBA1,
               0xB113: 0xB0EC, 0xB142: 0xB11B, 0xAEED: 0xAEC6, 0xAFBF: 0xAF98, 0xACF3: 0xACCC,
               0xADF0: 0xADC9, 0xAB3B: 0xAB14, 0xAC17: 0xABF0, 0xA93D: 0xA916, 0xAA3C: 0xAA15}
EUROPE_MOVED = {
    (0, 0x87EA): (0, 0x87F5), (0, 0x87EE): (0, 0x87F9), (0, 0x87B5): (0, 0x87C0), (0, 0x87B8): (0, 0x87C3),
    (0, 0x87BE): ((0, 0x87C9), '20 c6 ca'), (0, 0x87C8): ((0, 0x87D3), '20 27 ef'),
    (0, 0x87DC): ((0, 0x87E7), '20 40 8e'), (0, 0x87DF): (0, 0x87EA), (0, 0x84B3): (0, 0x84BF), (0, 0x8E3F): (0, 0x8E55), (0, 0x8ECA): (0, 0x8EE0), (0, 0x8F68): (0, 0x8F7E), (0, 0xEBE4): (0, 0xEC1C), (0, 0xEC05): (0, 0xEC3D),
    (0, 0x9119): (0, 0x912F), (0, 0x915B): (0, 0x9171), (0, 0x917F): (0, 0x9195),
    (0, 0x91BE): (0, 0x91D4), (0, 0x9247): (0, 0x925D), (0, 0x92B6): (0, 0x92CC),
    (0, 0x930B): (0, 0x9321), (0, 0x9332): (0, 0x9348), (0, 0x94C6): (0, 0x94DC),
    (0, 0x98AD): (0, 0x98C3), (0, 0xD002): (0, 0xD03A),
    (0, 0xEB19): (0, 0xEB51), (0, 0xEB7B): (0, 0xEBB3), (0, 0xEBB7): (0, 0xEBEF),
    (0, 0xEAE2): (0, 0xEB1A), (0, 0xEB75): (0, 0xEBAD), (0, 0xEC39): (0, 0xEC71),
    (0, 0xF3EF): (0, 0xF427), (0, 0xF400): (0, 0xF438),
}
EUROPE_MOVED.update({(0, usa): (0, eu) for usa, eu in EUROPE_GAME.items() if usa >= 0xC000 or usa < 0xA000})
BUILDS = {
    0x2328046E: (NAME, 'ntsc', {}, (), {}),
    0x694C801F: ('IronSword: Wizards & Warriors II (Europe) widescreen', 'pal', EUROPE_MOVED,
                 tuple(f'G_{usa:04X}={eu}' for usa, eu in EUROPE_GAME.items())
                 # its branches' page crossings (src/wide.s: KIND_OBJ)
                 + ('KIND_OBJ=11',), EUROPE_GAME),
}


def game(address):
    """A routine of bank 0 at its place in the build being made."""
    return BUILD[4].get(address, address)
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (7,)
PRG_BANKS = 16                  # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (32 KiB bank,
# CPU address).
HOOKS = [
    # The reset: bank 0's JMP $8013 after the vector's SEI (every bank's reset stub, $FF91, maps
    # bank 0 and jumps to $8000) to the hack's, which asks for the margin and ends the game's
    # first wait on its own cycle. Every other hook is in its option's component: with every
    # option off, no code of the hack runs after the reset.
    ((0, 0x8001), '4c 13 80', lambda s: jmp(s['wide_boot'])),
]
# The options' components: (component, label, label_fr, hooks), applied when the option is on.
OPTIONS = [
    # The objects in the margins: the frame's end (bank 0 $87EE, the last call's JSR, bank 1 $8AD0,
    # after the status bar's split): the objects' margin of the next frame and the second sprite
    # pass; the room's list (bank 0): its band across ($EB19, a margin's entry held and the scan
    # going on past it as the original's), an entry taken ($EB75: the reserve's and the pictures'
    # gate) and an object made ($EC39: the sleep's mark). Spawn points stay the game's (registered
    # on the screen only). Their bits (margin_freeze, its tint, margin_reserve, margin_freeze_slotless,
    # ironsword's attacks) are read by the code.
    ('margin_enemies', 'Treasures and enemies in the margins', 'Trésors et ennemis dans les marges', [
        ((0, 0x87EE), '20 c0 ff', lambda s: jsr(s['wide_tail'])),
        ((0, 0xEB19), 'bd b4 04 e5 54 f0 18 c9 01 d0 08 a4 05 c0 30 90 0e b0 33 c9 ff d0 2f a4 05 '
                      'c0 d0 b0 02 90 27', lambda s: jmp(s['wide_listx'])),
        ((0, 0xEB75), 'bd 8f 05 48 10 67', lambda s: jmp(s['wide_kind'])),
        ((0, 0xEC39), 'a5 51 aa 99 30 03', lambda s: jmp(s['wide_made'])),
        # The NMI (every bank's $FFDD, PHA / LDA #$00 before the game's STA $8000 and JMP
        # ($0452)): its time given back (an entry in the zone is game time in the core).
    ] + [((b, 0xFFDD), '48 a9 00', lambda s: jmp(s['wide_nmi'])) for b in range(8)] + [
        # The playing frame's start (LDA $1A / AND #$10 after the game's LDA $2002): the page's
        # high bytes cleared after the DMA, a new room's margin objects and pictures removed.
        ((0, 0x87B8), 'a5 1a 29 10', lambda s: jmp(s['wide_start'])),
        # The sprite builders' slot tests (bank 1, LDA $02BE,Y): a margin's object an empty slot.
    ] + [((1, a), 'b9 be 02', (lambda n: lambda s: jmp(s[n]))(f'wide_bk_{a:04x}')) for a in (0x83F2, 0x85BA, 0x8680, 0x88F9)] + [
        # Two handlers' tests of Kuros' nearness across on 8 bits (bank 4 $F5CF, bank 7 $B606),
        # on 16 bits.
        ((4, 0xF5CF), 'bd 13 02 38 ed 13 02 b0 04 49 ff 69 01', lambda s: jmp(s['wide_near_4'])),
        ((7, 0xB606), 'bd 13 02 38 ed 13 02 b0 04 49 ff 69 01', lambda s: jmp(s['wide_near_7'])),
        # The sprite builders' end (bank 1 $85A4, and room $10's $8A80: the page's rest cleared,
        # then RTS): the first free entry kept for the second pass.
        ((1, 0x85A6), '9d 00 07', lambda s: jmp(s['wide_free_1'])),
        ((1, 0x8A82), '9d 00 07', lambda s: jmp(s['wide_free_1'])),
        # The objects' loop (bank 7's table entry $8012, JMP $A9AA, called once each playing
        # frame): run from the zone, its time given back, margin_freeze's sleep (a bit the code
        # reads) and the margins' objects held; the spells' hits on the objects (bank 0 $8E3F) and
        # their next slot ($8ECA, INX / CPX #$12): a margin's object passed over with margin_freeze
        # or kuros_attacks_4_3, else its test held.
        ((7, 0x8012), '4c aa a9', lambda s: jmp(s['wide_loop'])),
        ((0, 0x8E3F), 'bd be 02', lambda s: jmp(s['wide_hit'])),
        # Kuros' touch of the items (bank 0 $8F68, LDA $02BE,X over the slots 3-10): a margin's
        # object an empty slot.
        ((0, 0x8F68), 'bd be 02', lambda s: jmp(s['wide_ckind'])),
        # The list's make, its search of the slots 3-10 for the entry and a free slot (bank 0 $EBE4,
        # $EC05, LDA $02BE,Y): a margin's object an empty slot, which the game's own make may take.
        ((0, 0xEBE4), 'b9 be 02', lambda s: jmp(s['wide_lk_ebe4'])),
        ((0, 0xEC05), 'b9 be 02', lambda s: jmp(s['wide_lk_ec05'])),
    ]),
    # Edge spawns: the generators' x at the left and the right edges (bank 0 $F3E1 and its copy,
    # bank 4 $F9DD).
    ('margin_edge_spawns', 'Edge enemies come in at the widescreen edge',
     'Ennemis des bords nés au bord du widescreen', [
        ((0, 0xF3EF), 'a5 53 38 e9 20 9d 13 02 a5 54 e9 00', lambda s: jmp(s['wide_genl_0'])),
        ((0, 0xF400), 'a5 53 18 69 20 9d 13 02 a5 54 69 01', lambda s: jmp(s['wide_genr_0'])),
        ((4, 0xF9EB), 'a5 53 38 e9 20 9d 13 02 a5 54 e9 00', lambda s: jmp(s['wide_genl_4'])),
        ((4, 0xF9FC), 'a5 53 18 69 20 9d 13 02 a5 54 69 01', lambda s: jmp(s['wide_genr_4'])),
    ]),
]
# The game's code the hack relies on: (place, length): the reset's wait, the list's ways on, the
# game's call of Kuros' picture, the sprite tables of bank 1, the generators' ways on.
CHECKS = [((0, 0x801C), 0x05), ((0, 0xEB38), 0x02), ((0, 0xEB64), 0x05), ((0, 0xEB69), 0x05), ((0, 0xEB87), 0x02),
          ((0, 0xEBE2), 0x05),
          ((0, 0xEC16), 0x05), ((0, 0xECB7), 0x40), ((0, 0x87F1), 0x03), ((1, 0x800C), 0x03),
          ((1, 0x84A9), 0x60), ((0, 0xF3FB), 0x02), ((0, 0xF40C), 0x02), ((4, 0xF9F7), 0x02),
          ((4, 0xFA08), 0x02), ((0, 0xCA8E), 0x03), ((0, 0xEEEF), 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the playing frame's first call (JSR $CA8E).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((0, 0x87BE), '20 8e ca', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the camera's move (JSR $EEEF), the next picture's scroll decided there.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((0, 0x87C8), '20 ef ee', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: every hurt of Kuros' life $6A (bank 0, the contact handlers of the
    # enemies, their shots and the hurting places, each a SEC / SBC then STA $6A) made a
    # subtraction of 0. The knock-back and the blinking after a hit stay.
    ('invincible', 'Invincible (hits still push Kuros back)', 'Invincible (les coups repoussent toujours Kuros)', [
        ((0, 0x9119), 'e9 10', 'e9 00'),
        ((0, 0x915B), 'e9 08', 'e9 00'),
        ((0, 0x917F), 'e9 14', 'e9 00'),
        ((0, 0x91BE), 'e9 06', 'e9 00'),
        ((0, 0x9247), 'e9 60', 'e9 00'),
        ((0, 0x92B6), 'e9 02', 'e9 00'),
        ((0, 0x930B), 'e9 10', 'e9 00'),
        ((0, 0x9332), 'e9 18', 'e9 00'),
        ((0, 0x94C6), 'e5 05', 'e9 00'),
        ((0, 0x98AD), 'e9 20', 'e9 00'),
        ((0, 0xD002), 'e9 02', 'e9 00'),
    ]),
    # Level select: Select while paused (the pause's test of Start, bank 0 $84B3) asks for the
    # next domain and ends the pause; the first playing frame (JSR $8E2A, $87DC) enters it the
    # doors' way.
    ('level_select', 'Level select (pause, then Select: next domain)',
     'Choix du niveau (pause, puis Select : domaine suivant)', [
        ((0, 0x84B3), 'a5 1a 29 10', lambda s: jmp(s['wide_level'])),
        ((0, 0x87DC), '20 2a 8e', lambda s: jsr(s['wide_warp'])),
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
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (the asleep marks) are lost going to the original, whose
    # enemies then wake at once; the margins' enemies made ahead stay where they were.
    result.states(to_off=True, to_on=True)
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
