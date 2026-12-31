# R.C. Pro-Am: the widescreen hack

This document describes completely the modification of *R.C. Pro-Am* that Zaxnes ships as
built-in hack packs, one for each of its four builds (section 6). The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `rcproamwide/disasm/zaxnes-local` (`bank_00.asm` is the
file's bank 0, the game; `bank_boot.asm` its bank 1, the sprite builder and the boot), checked
against the ROM's bytes and the probes' traces where this document gives an address.

Every option of the list that the game has is here, in the four builds; four are not applicable
to this game (section 3, "Not here, for this game"). Sections 2 to 5 give the USA build's
addresses; section 6 the other builds'.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *R.C. Pro-Am (USA)*, AxROM (mapper 7), 64 KiB PRG in two 32 KiB banks, 8 KiB CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `DD062F9C` |
| Pack | `rcproam-widescreen.zxpk` (format 2, NTSC, mapper 7) |
| Other builds | *(Europe)* `E5A972BE` (AxROM, PAL), *(USA) (Rev 1)* `AAED295C` (MMC1, NTSC), *(Europe) (Rev 1)* `46931EA0` (MMC1, PAL): section 6 |
| Changes | new code in the zone fantome (`$2000`, 1.75 KiB; the extension's registers and RAM at `$3000`-`$3FFF`), in the core only the reset vector (both banks) and the byte checks; every per-frame hook is its option's component (`margin_enemies`: four hooks, the aids' own); nothing in the game's free space |

## 2. The game

- **AxROM.** Any write to `$8000`-`$FFFF` selects the 32 KiB bank (bits 0-2) and the
  single-screen nametable page (bit 4). In a race: `$00` (bank 0, page 0) from the NMI's start
  (`$A44C`), `$10` after the status bar's split (page 1), `$11` for the sprite builder (bank 1).
  A far call (`$FFDC`, in both banks, X the entry) reaches bank 1; the builder is entry 9
  (`$8009`, `JMP $8024`).
- **The picture.** The track is CIRAM page 0, one sub-palette (every attribute 0), its rows modulo
  240; the status bar is page 1, rows 0-7, shown after the sprite 0 hit at line 167 (from line
  168). The scroll: `$32` across (the camera's low byte), `$0401` = the camera's y modulo 240 down.
- **The frame.** A race's whole frame runs in the NMI (bank 0 `$9F6D`, mode `$0D` = 2, `$92AB`):
  `$A247` starts it; the cars' handlers (table `$B9AD`; the weapons are slots 4-7); `$B03A` tests
  the race's end; `$C219` runs the moving objects' list `$C4`; `$C23F` the track objects of the
  player's segment and the next one either way (handlers `$C1C5`, the objects sorted by their
  segment `$053C`, the first of each at `$D5`); `$977C`, then the sprite builder (far call 9);
  the split's wait (`$A2D7`: the hit, `$8000` = `$10`, a sprite DMA); after it `$AFFE`, `$9E24`
  (the track drawers), `INC $09`, the pad (`$A46B`), the attract demo's way out (`$A3D9`), the
  music (`$A3DC`), the cars' collisions (`$B52C`, at `$A3DF`), `$A3E2`, `$A3E5`; then the wait
  for the next NMI, `$A3E8: JMP $A3E8`.
- **Its time.** Measured over the attract demo: the work before the split ends at lines 44 to
  117 (the split is at 167); the work after it ends at lines 228 to 240.5. About 30 of 1671
  frames run past line 241 and the next NMI starts the next frame over them: the original's
  slowdown (the rest of that frame's logic is lost, not delayed).
- **The camera.** `$33:$32` = floor(X - Y) - `$80` + `$400` (high byte), its fraction from the
  cars' sub-pixels (`$05BC` - `$05C4`); `$37:$36` = floor((X + Y) / 2) - `$5C` (`$AE56`, from
  the player's car). `$34/$35`, `$38/$39`: the camera plus 4, the drawing records' origin.
- **The track's map.** A cell is the RAM byte `$064C + $9BC8[py >> 7] + (px >> 8)` (13 x 14 cells
  of 256 x 128 pixels), its halves from `$E6FA`/`$E729`, their 4 x 4 blocks of 32 pixels from
  `$E7B6`/`$E7F8`, the tiles from `$9B1D`. The map is copied once per race (`$852B`) and never
  written in a race.
- **The drawing records** (`$0300`, 9 bytes: frame, flag, x low, x high, y low, y high,
  attributes, slot, order), made by `$AED7` (entries `$AECF`, `$AEC1`, `$AEC8`) and kept only
  within 32 pixels of the screen across (`$AF5A`) and for y in `[-16, 240)`. The builder reads a
  record's sprites from bank 1's tables `$89DA`/`$8AB4` at frame x 2 + (`$09` & 1), 4 bytes each:
  tile (0 ends the list), x and y offsets, attributes (EOR the record's); bit 6 flips (the x offset
  negated); a sprite from y `$B0` down is left out. `$0564` bit 7 (on the screen) is set only for
  an x high byte of 0; the rivals' rubber band (`$B742`, `$B794`) reads it.
- **The objects.** The cars (slot 0 the player, 1-3 the rivals): state low bits 4 finished, 5
  racing, 6 spinning, 7 crashed. The track objects (states 1 to 20), all placed at the race's
  start, effects in table `$C5FA` (1, 10, 11 the puddles `$C712`, 2 the oil `$C732`, 13 and 14
  the barriers `$C692`, the rest pickups and jumps); a car touches them in its own segment
  (`$C530`/`$C575`). The weapons are removed by a timer (`$AD2E`, `$ADE0`) and hit by world
  distance (`$AC94`, `$AC58`).
- **The race.** Laps `$05FC`, laps to run `$044E`, race over `$0450`, race on `$03F6` (0 in the
  attract demo), the player's rank `$5C`, the track `$044B`/`$044C`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/rcproam.rs`): each margin tile read from the race's map
  (cell, half, block, tile, as the game's track drawers), the track's rows modulo 240 as the
  game scrolls them. A row is kept only when 28 of its 32 visible columns are the map's tiles
  in CIRAM page 0 and, out of a race and its pause (`$0D` 2, `$12`-`$1C`), 4 of them
  other tiles than `$00` (the grass and every menu's blank alike): the title, the menus and the results keep empty
  margins; the status bar (from line 168) has none. The screen's first, partial row, which the
  PPU keeps none of, is drawn from the map without that test; the masked left column is decoded
  too.
- **The core** holds nothing that runs each frame: the reset vector (`$FFFC` of both banks,
  `wide_boot`) asks for the margin, 248, and goes on to the game's second instruction 14 cycles
  later, two polls of its wait for the vblank (`$8030`, 7 cycles): the boot ends on its own
  cycle. The margins' background is the decoder's, whatever the options. With every option off
  the game runs its own code alone.
- **The component `margin_enemies`** holds the four hooks of each race frame: its start
  (`$A247`), the records' cull (`$AF5A`), the sprite builder's entry (bank 1 `$8009`) and the
  wait for the NMI (`$A3E8`), with the second page's layout (`$5007`), its hiding and the
  settings. At the wait (`wide_settings`) the margin is asked for again and the objects' margin
  OM worked out (the host's margin, at most 224), for that frame's drawing and the next frame's
  records. The game's scratch bytes `$10`-`$25`, which the handlers run there and the drawing
  use, are kept over the hack's work and put back (Rev 1's speed display, `$9479`, reads `$20`
  before it writes it).
- **The cars and track objects in the margins** (`margin_enemies`).
  - The records' cull (`$AF5A`, `wide_cull`): with OM 0 the game's test. With OM, a record more
    than 32 pixels past the screen but within OM + 32 goes to the hack's own list (16 at most),
    never to the game's table: the game's records, its `$0564` flags (the rubber band) and its
    sprite page are the original's.
  - At the game's wait for the NMI (`$A3E8` made `JMP idle_work`): the second sprite page
    (`$5007` bits 1 and 2: 64 sprites with a 16-bit x, free of the nametables' extents, latched at
    each sprite DMA) is drawn anew from the game's records that reach past the screen (x high
    `$01`/`$FF`, or within 32 pixels of an edge) and from the hack's list, each by its sprite list
    in bank 1 as the builder does, only the sprites in a margin (from -(OM + 8) to 256 + OM,
    their top above the split). Then the spin at `$2000`. The page is hidden at each race frame's
    start (`$A247`, `wide_frame`), after the DMA took it: a race left before the frame's end
    leaves none behind.
  - The objects of the other segments (`wide_segments`): the game runs a track object only near
    the player's segment, but the track turns back on itself, so others stand in the margins
    (a lap's other side). With OM over 32 the hack runs the handler of each object of another
    segment that stands in a margin (16 pixels of slack, y within the playfield), with the
    records made past the game's count (`$26`, put back after), which the cull sends to the list.
  The cars all run in the original in every frame wherever they are: in the margins they are
  drawn, nothing else changes.
- **Asleep objects** (`margin_freeze`, tint `margin_freeze_tint`). An object of another segment
  in a margin is run for its record only: its state, timer, flags and place (7 bytes) are put back
  after its handler, as the game left them. It wakes when the game's own segments reach it, the
  game then running it. Greyed with the tint (the page's flag bit 0); the game's own records are
  never grey (the game sets attribute bit 3 on some of its own: cleared).
- **The NMI in the hack's work.** The objects' part (bank 0) runs with the NMI on: if the work
  begun at line 240 or later (no overclock that frame) is still going at the vblank, the next
  frame starts on time, as the original's would, and its start (`wide_frame`) puts back an
  asleep object's bytes and hides the whole page. The drawing in bank 1 (AxROM: its sprite lists)
  holds the NMI off (bank 1's own NMI handler would take it); in the Rev 1 builds (one 32 KiB
  view) the NMI stays on throughout.
- **CPU time.** The work before the split stays the game's (moving the hack's drawing there made
  the split come late and lost frames); the hack's own drawing runs at the wait, in the
  overclock's time, which Zaxnes ends when the PC reaches the spin at `$2000` (the catalogue's
  idle loop, `$2000`-`$2002`). With `no_slowdown` off the frame's start asks for none: the game's
  frame is its own, the one the NMI cuts short still cut there. The hack's 200 lines are asked at
  the wait (`idle_work`), for its drawing alone (it takes up to about 115 lines), and the register
  is cleared at the drawing's end: no frame out of a race keeps any. Measured with the margins
  at 248: the work before the split ends at line 120.7 at most (116.9 in the original).
- **Cycle balance.** The split under the track is waited for by a 7-cycle poll (`$A2D7`: `BIT
  $2002 / BEQ`), and the sprite DMA after it takes a cycle more on an odd cycle: the hack's code
  before the split adds a multiple of 14 cycles to every way the game's frame goes through it, so
  that the split is found at the original's cycle and the game's timing after it is the
  original's. `wide_frame` adds 84 cycles (14 x 6) with no margin sprite drawn the frame before
  and 28 more for each one hidden; every way through `wide_cull` adds 0 (mod 14) to the game's
  test; `wide_spr_start` adds 14; no timed branch crosses a page (`CULL_PAD`); with
  `margin_enemies` on but no margin the spin is entered at the original's cycle (mod 3), so the
  NMI's latency is the original's. The counts are in `src/wide.s`; checked by the split's poll
  found at the original's cycle (mod 14) in the attract demo's race frames. What stays: the
  hack's cycles before the split are not taken back before it, so a call the game makes there
  (its switch to the results, `$A806`, from the race's end test) comes 84 cycles or more late;
  and with the margins' 200 lines the PPU is held until the hack's spin, so the next NMI comes at
  the spin's cycle and not at the original's (up to 2 cycles apart).
- **No slowdown** (component `no_slowdown`, on): 255 lines asked at the cars' collisions' call
  (and at the race frame's start with the margins on, `wide_frame`) (`$A3DF`, `JSR $B52C` made `JSR
  wide_clock`). A frame that ran past the next NMI now ends: its logic is done instead of cut. The
  game's switch to its mode without picture (`$A806`, called for each load, the results and the
  attract demo's way out) clears the register first (`wide_leave`): the title, the results and
  the loads keep no overclock.
- **Smooth scrolling** (component `smooth_scroll`): the track drawers' call (`$A3BE`, `JSR
  $9E24`) becomes `JSR wide_smooth`: the camera the next frame scrolls to, across `$33:$32` and
  its fraction (the cars' sub-pixels' difference), down `$37:$36` and its fraction (the half of
  their sum, the pixels' low bit rotated in), the playfield's bottom 168 (the status bar stays
  still).
- **Invincible** (component `invincible`): the player's car is never spun nor crashed, and no
  puddle nor oil slick slows or spins it.
  - The touch test (`$C575`, `JSR $8087` made `JSR wide_touch`): for car 0, the puddles (states
    1, 10, 11) and the oil (2) are not touched. The pickups, the jumps and the barriers (which
    bounce the car) are.
  - A bump between two cars spins the slower one (`$B5A7`, `$B5C2`, `LDA $0474,Y/X`): the
    player's state reads 0.
  - A barrier hit at speed `$2F` or more crashes the car (`$A97E`, `LDA $05DC,X`): the player's
    speed reads 0, he bounces off as at a lower speed.
  - The crash itself (`$AA32`, `LDA $0474,X`): for the player, back to its caller.
  The rivals' weapons and bombs still hit the rivals.
- **Level select** (component `level_select`): the race's end test (`$A2BF`, `JSR $B03A`) becomes
  `JSR wide_level`: Select newly pressed in a race the player still runs (`$03F6` on, `$0450` 0)
  gives him the race's laps (`$05FC` = `$044E`); the test then finds him first over the line, the
  game's own win: its tune, the results, the points and the next track. The game uses Select
  nowhere in a race. The game has no stage menu.

Not here, for this game:

- `rcproam_attacks_4_3` (bit 7): the weapons (slots 4-7, missiles and bombs) are removed by a
  timer (`$AD2E`, `$ADE0`), never by the screen's edge, and hit by world distance (`$AC94`,
  `$AC58`): in the original they already fly and hit past the screen. There is no 4:3 limit to
  keep or to lift; in the margins they are drawn.
- `margin_edge_spawns` (bit 8): the game has no generator. Every track object is placed at the
  race's start (`$852B` and the object tables), the three rivals and the four weapon slots are
  fixed: nothing is made at a screen's edge.
- `margin_reserve` (bit 9) and `margin_freeze_slotless` (bit 10): every object has its own slot
  from the race's start (the track objects up to `$28`, three rivals, four weapon slots), never
  shared nor freed. The margins add only drawing records, which go to the hack's own list, never
  to the game's table: no slot is ever taken from the game, so there is nothing to reserve nor to
  free.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the cars and track objects drawn in the margins (up to 224 pixels), the other segments' objects too |
| `invincible` | 1 | off | the player's car never spun nor crashed, no puddle nor oil slows or spins it |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no frame cut by the next NMI |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in a race wins it: the results, then the next track |
| `margin_freeze` | 5 | off | the other segments' objects in the margins asleep (run for their picture only) |
| `margin_freeze_tint` | 6 | off | the asleep objects in grey |

With the widescreen off, the game is the original. With every option off, or with the margins'
options on and `no_slowdown` off, the game's logic is the original's frame for frame over the
attract demo but for the USA build's margins (section 5). With `no_slowdown` on, the frames the
original's NMI cut short end: the game is the same but no longer loses them, so a movie recorded
without the pack loses sync at the first such frame.

## 5. Checks

- The decoder: in a race frame 941 of 960 tiles of CIRAM page 0 are the map's (the 19 others the
  track drawers' row not yet written); the first row 31 of 32. Pictures at margins 128 and 248:
  the track, the grass and the trees continuous across both margins.
- The cars and objects: in the attract demo at margin 248, puddles and pickups drawn in both
  margins (one at x -231), the rivals' cars past the screen's edges.
- Asleep and grey: other segments' objects drawn with the page's grey flag in 389 of 6000 demo
  frames; their state and place unchanged after their handler; the picture's pixels of the tinted
  sprites `$22` with the tint off, `$20` (grey) with it, the black kept (frame 2793). The game's
  own records never flagged.
- Parity, from power-on, 6000 frames, every RAM byte of every frame, the judge's played input
  (`press2.txt`: a race from frame 269 to 2538, the game over, the title, the attract demo),
  against the original (`PATCH=0 OPTS=0`):
  - every option off: equal in all 6000 frames, in the four builds;
  - `margin_enemies` on, `no_slowdown` off, at margin 248: in the race the game is the
    original's (the race frames done, `$09`'s steps, 2270 in both, in the four builds: no frame
    lost nor gained); the differences in the race are the NMI's copy of A (`$02`), the stack and
    the hack's records past the game's count, and in USA Rev 1 a few scratch frames (`$7E`,
    `$16`, `$22`, when the NMI met the hack's work); Europe Rev 1 has nothing else in 6000
    frames;
  - the one drift left, with the margins on: in USA the frame that leaves the race reaches its
    switch to the results late (the cycles above), and the title starts one frame later (the
    game then one frame apart to the end, frame 2771 on); in Europe the same at the game over
    (frame 2898); USA Rev 1 and Europe Rev 1 do not drift over these 6000 frames;
  - with `no_slowdown` on, the game leaves the original at the first frame the original's NMI
    cut that now ends (frame 2747 of the attract demo in the USA build).
- The overclock: from a race with `no_slowdown` and `level_select` on, Select pressed: `$5006`
  reads `$FF` only in race frames (the win's run-out, which ends elsewhere than at the wait), 0
  from the switch to the results (frame 350) on, through the trophy and the title.
- Smooth scrolling (`SMOOTHLOG`, 800 frames, margins 128 and 0): on all 783 moving frames the
  camera less the picture's offset is 0 or 256 (the nametable bit, constant): neither late nor
  early.
- Invincible: oil put under the player's car: without the aid it spins (state 6, then 7, speed
  0), with it nothing; a puddle: the speed drops without the aid, not with it.
- Level select: Select at frame 50 of the first race: `$0450` = 1, rank `$5C` = 0 (first), the
  results (modes 6 and 4), the track `$044B` 0 to 1, the next race from about frame 600. Without
  the aid nothing changes. The same in the three other builds (Select at frame 900 of the first
  race: `$0450` = 1, rank first, `$044B` 1 at frame 1700, the second race running).
- Not checked in play: the rivals' bumps (`$B5A7`/`$B5C2`), the barrier at speed (`$A97E`) and the
  weapons' explosions (`$AA32`) on the player with Invincible (read in the code only: each reads
  the player's state or speed the game tests); the later tracks' margins (the probe ran the first
  tracks and the attract demo).
- Other builds: each played from power-on into the first race at margin 128 (Start, Start,
  Start, B held): the track continuous in both margins, the rivals' cars drawn in the right
  margin; their status bar's first line measured from the picture (168, 179, 182).
- Not checked in play in the other builds: Invincible (its five hooks sit in code identical to the
  USA's, found by its bytes with the absolute operands masked), the asleep objects and the
  smooth scrolling (the same code, the same RAM).

## 6. The builds

The pack is built for each build by the same `src/wide.s` and `tools/build.py` (`BUILDS`: the
places moved from the USA's, the game's addresses as ca65 defines, the mapper and the PRG size);
each place was found by the USA's code with its absolute operands masked, unique in the build,
and every hook's bytes are checked by the build script and by Zaxnes.

| Build | Data CRC | Board | Pack | Decoder |
|---|---|---|---|---|
| *R.C. Pro-Am (USA)* | `DD062F9C` | AxROM, NTSC | `rcproam-widescreen.zxpk` | `USA` |
| *R.C. Pro-Am (Europe)* | `E5A972BE` | AxROM, PAL | `rcproam-europe-widescreen.zxpk` | `EUROPE` |
| *R.C. Pro-Am (USA) (Rev 1)* | `AAED295C` | MMC1, 32 KiB PRG, CHR-ROM, NTSC | `rcproam-rev1-widescreen.zxpk` | `REV1` |
| *R.C. Pro-Am (Europe) (Rev 1)* | `46931EA0` | MMC1, 32 KiB PRG, CHR-ROM, PAL | `rcproam-europe-rev1-widescreen.zxpk` | `EUROPE_REV1` |

- **Europe** (AxROM): the USA's code, bank 0 from `$A2xx` on 3 to 8 bytes further (the cull
  `$AF5F`, the wait for the NMI `$A3ED`, `$A806` at `$A80B`, the aids' places 5 bytes further,
  the race's end test `$B03F`, the handlers `$C1CA`, the segments `$C244`); bank 1 unchanged. The
  race frame's tail calls no bumps after the music (they run elsewhere): `no_slowdown` takes the
  music's call (`$A3E4`, `JSR $CBD5`). The decoder's cells' tables are 5 bytes further
  (`$E6FF`, `$E72E`, `$E7BB`, `$E7FD`).
- **USA Rev 1** (MMC1, one 32 KiB view, the status bar's page switched by MMC1 writes, `$F8C9`):
  the race frame rewritten (`$9B74` its start; the sprite builder called directly, `JSR $EC6A`
  at `$9BF8`; the split's wait `$9BFD`; the wait for the NMI `$9C60`). Its builder draws only
  the records whose x high byte is 0, from lists by frame alone (`$EE00`/`$EE6D`): a first byte
  saying whether each sprite carries its attribute byte, then from byte 2 tile, x and y
  offsets, [attribute]; the game walks a list either way by the frame's parity (the same
  sprites). The hack reads that form (`REV1_LISTS`), with the lists in the one view
  (`SPRITES_DIRECT`: no bank switch, the NMI on throughout); a sprite is drawn above y `$B0`, the
  builder's own limit, the status bar starting at line 179. The hooks: the builder's call
  (`$9BF8`, `JSR wide_spr_start`), the cull `$A84C`, the bumps' call `$9C54` (`JSR $AECF`), the
  track drawers' call `$9C36`, `$A806` at `$A0F8`, the aids at `$BF14`, `$AF4A`, `$AF65`, `$A270`,
  `$A324`, the race's end test's call `$9BEC`; the handlers `$BB5F`, the segments `$BBD9`,
  `JMP ($1E)` at `$8068`. The decoder: the map's rows `$9717`, the cells' halves two bytes a cell
  from `$DC7D` (its index the map's byte x 2, its high bit lost as the game's `ASL` / `CLC`
  loses it), the blocks `$DCDB`/`$DD1D`, the tiles `$966B`, the playfield to line 178.
- **Europe Rev 1**: the USA Rev 1's code, 5 bytes further from `$A0xx` on (the cull `$A851`, the
  builder `$EC6F`, its lists `$EE05`/`$EE72`, the wait `$9C65`, the handlers `$BB64`, the
  segments `$BBDE`, the race's end test `$A9E2`); the bumps run before the split, so
  `no_slowdown` takes the music's call (`$9C59`, `JSR $C569`); the decoder's halves from `$DC82`,
  blocks `$DCE0`/`$DD22`, the playfield to line 181.

### A. `src/wide.s`

```asm
; R.C. Pro-Am (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/rcproam.rs): the track, from
; its own map.
;
; AxROM: bank 0 holds the game, bank 1 the sprite builder (reached by the far call 9, $FFDC), the
; register at $8000-$FFFF switching the bank (bits 0-2) and the nametable page (bit 4). A race's
; whole frame runs in the NMI (bank 0, $9F6D, mode 2): the PPU buffers copied, the cars' and the
; objects' handlers and their drawing records, the sprite builder (bank 1), the wait for the
; sprite 0 hit under the track ($A2D7, line 167), the status bar's page ($8000 = $10), the rest of
; the logic, then the wait for the next NMI at $A3E8 (reached at lines 232-239). The time before
; the split is the game's to keep (its split would come late), so the hack's own drawing runs
; after the game's logic, at its wait for the NMI, in the overclock's time (lines past 240, the
; PPU still).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 1: sprites past the extents, bit 2: the second page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
EXTRA_OAM       = EXT + $300    ; the second sprite page (64 sprites, OAM format)
EXTRA_HIGH      = EXT + $400    ; its sprites' x high bytes at +4n, flags at +4n+1 (bit 0: grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 224           ; the objects' margin: a record's x stays within [-256, 512), the
                                ; high bytes $FF, 0 and 1 the sprite builder takes
.ifndef HACK_LINES
HACK_LINES      = 200           ; overclock without no_slowdown, with the objects' margin: the
                                ; hack's drawing after the game's logic (measured, see the doc)
.endif
LIST_MAX        = 16 * 6        ; the margins' records: 16 at most

; The game.
NMI_A           = $02           ; the NMI's copy of A
PPU_CTRL        = $00           ; the game's copy of $2000 (bit 7: NMI on)
FRAMES          = $09           ; the frame counter (+1 after the split)
GAME_MODE       = $0D
MODE_RACE       = $02           ; the race (the NMI's mode handler $92AB)
PAD_PRESSED     = $28           ; the buttons pressed this frame (bit 5 Select)
PAD_SELECT      = $20
CAR             = $2C           ; the car or object the handlers run for
RECORDS         = $26           ; the drawing records made this frame, x 9
CAMERA_X        = $32           ; the camera across (the PPU's scroll) and down
CAMERA_X_HIGH   = $33
CAMERA_Y        = $36
CAMERA_Y_HIGH   = $37
VIEW_X          = $34           ; the camera + 4, the records' origin
VIEW_X_HIGH     = $35
VIEW_Y          = $38
VIEW_Y_HIGH     = $39
OFFSET_A        = $60           ; the records' sub-pixel offsets (their borrow, $AEEA)
OFFSET_B        = $61
SEGMENT_FIRST   = $D5           ; the first object slot of each track segment
RECORD          = $0300         ; the drawing records, 9 bytes: frame, flag, x, x high, y, y high,
                                ; attributes, slot, the draw order
OBJ_STATE       = $0474         ; a slot's state (0: none; cars 0-3, weapons 4-7, the track's objects)
OBJ_X           = $049C
OBJ_XHI         = $04EC
OBJ_Y           = $04C4
OBJ_YHI         = $0514
OBJ_SEGMENT     = $053C         ; the track segment of a slot ($80+: past the last object)
OBJ_FLAGS       = $0564
OBJ_TIMER       = $058C
X_FRACTION      = $05BC         ; the player's sub-pixels across and down
Y_FRACTION      = $05C4
SPEED           = $05DC
LAPS            = $05FC         ; the player's laps done
LAPS_TO_RUN     = $044E
RACE_ON         = $03F6
RACE_OVER       = $0450
LAST_SEGMENT    = $044F
BANK_SWITCH     = $8000         ; AxROM's register (any address of the cartridge)
.ifndef NMI_BANK0
NMI_BANK0       = $9F6D         ; the game's NMI (bank 0's vector)
.endif
.ifndef NMI_BANK1
NMI_BANK1       = $8519         ; bank 1's own NMI handler (bank 1's vector)
.endif
BANK_RACE       = $10           ; bank 0, the status bar's page (the game's after the split)
BANK_SPRITES    = $11           ; bank 1, the same page
.ifndef SPRITES_LOW
SPRITES_LOW     = $89DA         ; bank 1: a frame's sprite list (frame x 2 + the frame parity)
.endif
.ifndef SPRITES_HIGH
SPRITES_HIGH    = $8AB4
.endif
.ifndef HANDLERS
HANDLERS        = $C1C5         ; the track objects' handlers, by state (draw and animation)
.endif
.ifndef CALL_1E
CALL_1E         = $8087         ; JMP ($001E)
.endif
.ifndef GAME_SEGMENTS
GAME_SEGMENTS   = $C23F         ; the objects of the player's segment and its two neighbours
.endif
.ifndef RACE_END_TEST
RACE_END_TEST   = $B03A         ; the cars' tiles, places, and the race's end
.endif
.ifndef MUSIC
MUSIC           = $CBD0         ; the music, each frame
.endif
.ifndef COLLISIONS
COLLISIONS      = $B52C         ; the cars' bumps
.endif
.ifndef TRACK_DRAW
TRACK_DRAW      = $9E24         ; the track's row and column drawers
.endif
.ifndef MISSILE_DOTS
MISSILE_DOTS    = $9715         ; the race frame's last call before the wait for the NMI
.endif
.ifndef RESET_NEXT
RESET_NEXT      = $FFF1         ; the reset's second instruction (LDA #$00, both banks)
.endif
.ifndef BUILDER
BUILDER         = $8024         ; bank 1: the sprite builder's loop
.endif
.ifndef PLAY_BOTTOM
PLAY_BOTTOM     = 168           ; the first line of the status bar (the split, sprite 0; Rev 1 179,
.endif                          ; its European build 182)
.ifndef SPRITE_BOTTOM
SPRITE_BOTTOM   = $A7           ; a margin sprite drawn above it (Rev 1: the builder's $B0)
.endif

; The hack's RAM.
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the game's)
WV_P2N          = EXT + $201    ; the second page's sprites drawn, x 4
WV_INIT         = EXT + $202    ; $5A once the second page is hidden after power-on
WV_EXTRA        = EXT + $203    ; a record of another segment's object: 1 awake, 3 asleep
WV_LO           = EXT + $204    ; scratch
WV_HI           = EXT + $205
WV_RECN         = EXT + $206    ; the game's records of this frame, x 9 (the sprite build's start)
WV_LISTN        = EXT + $207    ; the margins' records, x 6
WV_K            = EXT + $208    ; a record's sprite entry
WV_Y            = EXT + $209    ; the record drawn: y, attributes, x, x high
WV_AT           = EXT + $20A
WV_X0           = EXT + $20B
WV_H0           = EXT + $20C
WV_SA           = EXT + $20D    ; the game's three segments of this frame
WV_SB           = EXT + $20E
WV_SC           = EXT + $20F
WV_2C           = EXT + $210
WV_X            = EXT + $211
WV_OMB          = EXT + $212    ; OM + 32 (0: 256)
WV_OML          = EXT + $213    ; 256 - (OM + 32)
WV_SPL          = EXT + $214    ; 248 - OM
WV_LIM          = EXT + $215    ; OM - 32 (0 below)
WV_R            = EXT + $216    ; the record read
WV_DRAW         = EXT + $217    ; bit 7: the hack's drawing at the wait under way (an NMI in it)
WV_AF           = EXT + $220    ; Rev 1: the list's sprites carry their attribute byte
WV_ZP           = EXT + $222    ; the game's scratch $10-$25, kept over the hack's work (22)
ZP_FIRST        = $10
ZP_COUNT        = $16
WV_SAVE         = EXT + $218    ; an asleep object's bytes, put back after its draw (7)
WV_LIST         = EXT + $240    ; the margins' records: x, x high, y, attributes, frame, unused

.segment "CODE"
.org $2000

; The game's wait for the NMI ($A3E8, JMP $A3E8, made JMP idle_work): the hack's drawing once a
; frame, then here, the idle loop the catalogue names ($2000-$2002: Zaxnes ends the overclock
; there; the drawing itself is never there). The game's own logic is done before it: the hack adds
; no cycle to it, and the spin is the game's own (3 cycles: the NMI comes at the same point).
wide_idle:
    JMP      wide_idle

; The reset (the vector, in place of $FFF0, the game's SEI; Rev 1 $FFE9): the margin asked for,
; the decoder's, whatever the options; then the game's next instruction 14 cycles later than
; without the hack, two polls of its wait for the vblank: its boot ends on its own cycle.
wide_boot:                          ; [16] for the game's SEI [2]
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_NEXT

; ---------------------------------------------------------------------------------------------
; The race frame's start ($A247, in place of LDA #$00 / STA $2C, its STA $26 kept), after the
; NMI's sprite DMA: the second page's sprites hidden (the DMA just took them: a race left before
; the frame's end leaves none behind), the overclock for the game's frame (255 with no_slowdown,
; else none). The margin, the objects' margin and its bounds are worked out at the wait for the
; NMI (wide_settings), for that frame's drawing and the next frame's records: nothing here
; depends on them. X and Y are kept; A is 0, for the game's STA $26.
;
; Cycle-balanced: one way through but for the power-on and an NMI come in the hack's work, and
; 84 cycles (14 x 6) more than the game's 5 with no sprite drawn last frame (14 x 2 more for
; each), so that the split under the track ($A2D7, a
; 7-cycle poll, then a sprite DMA one cycle longer on an odd cycle) is found at the original's
; cycle (see wide_cull). Counts in [].
wide_frame:                         ; [6] the JSR
    TXA                             ; [2]
    PHA                             ; [3]
    BIT      WV_DRAW                ; [4] the NMI came in the hack's work at the wait (begun at
    BPL      @ok                    ; [3] line 240 or later, no overclock): an asleep object's
    LDA      WV_EXTRA               ; bytes put back
    AND      #$02
    BEQ      :+
    JSR      object_back
:   LDA      #$00
    STA      WV_EXTRA
    STA      WV_DRAW
    JSR      zp_back
@ok:
    LDA      WV_INIT                ; [4] power-on: the settings of no margin
    CMP      #$5A                   ; [2]
    BNE      @power_on              ; [2]
@hide:
    JSR      hide_extra             ; [19; 33 + 28 n for n sprites drawn last frame]
    LDA      #$00                   ; [2]
    STA      WV_LISTN               ; [4]
    LDA      WIDE_OPTIONS           ; [4] the overclock: $FF with no_slowdown, else 0
    AND      #OPT_NO_SLOWDOWN       ; [2]
    CMP      #$01                   ; [2]
    LDA      #$00                   ; [2]
    SBC      #$00                   ; [2]
    EOR      #$FF                   ; [2]
    STA      WIDE_OVERCLOCK         ; [4]
    BIT      $00                    ; [3]
    PLA                             ; [4]
    TAX                             ; [2]
    LDA      #$00                   ; [2]
    STA      CAR                    ; [3]
    RTS                             ; [6] 89 with none drawn
@power_on:
    LDA      #$00
    STA      WV_OM
    STA      WV_LIM
    LDA      #$5A
    STA      WV_INIT
    JMP      @hide

; The game's scratch $10-$25 put back as the hack's work found it.
zp_back:
    LDX      #ZP_COUNT - 1
:   LDA      WV_ZP,X
    STA      ZP_FIRST,X
    DEX
    BPL      :-
    RTS

; The settings, at the wait for the NMI each race frame (idle_work): the margin asked for, the
; objects' margin OM (the host's margin, at most OM_MAX; 0 with margin_enemies off or no margin:
; the game's results) and its bounds, the second page's layout. Used by this frame's drawing
; and the next frame's records (wide_cull): a change of the options takes one frame.
wide_settings:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BNE      @enemies               ; [3] off: as long as on with a margin below OM_MAX, so that
    NOP                             ; [7] the game's spin is entered at the original's cycle
    NOP                             ; mod 3 with margin_enemies off (the NMI's latency the same)
    BIT      $00
    BEQ      :+                     ; [3]
@enemies:
    LDA      WIDE_HOST              ; [4]
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   STA      WV_OM
    LDX      #$04                   ; the second page; with an objects' margin also sprites free
    CMP      #$00                   ; of the nametables' extents (bit 1: the decoder draws the
    BEQ      :+                     ; track in the margins)
    LDX      #$06
:   STX      WIDE_LAYOUT
    CLC                             ; the bounds the tests take
    ADC      #$20
    STA      WV_OMB
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_OML
    LDA      #$F8
    SEC
    SBC      WV_OM
    STA      WV_SPL
    LDA      WV_OM
    SEC
    SBC      #$20
    BCS      :+
    LDA      #$00
:   STA      WV_LIM
    RTS

; ---------------------------------------------------------------------------------------------
; Objects in the margins (the component margin_enemies).
;
; Every car, weapon and track object has a slot with a 16-bit world position ($049C/$04EC
; across, $04C4/$0514 down). Its handler makes a drawing record ($AED7) of its screen place: x =
; X - Y + $400 less the camera's $35:$34, y = (X + Y) / 2 less $39:$38; a record is made only
; within 32 pixels of the screen across ($AF5A) and [-16, 240) down. The sprite builder (bank 1,
; $8024) draws a record's sprites that fall on the screen, its x high byte 0, $FF or 1; a record
; whose x high byte is 0 sets bit 7 of the slot's $0564 ("seen"), which the rival cars' speed
; rules read ($B742, $B794: the rubber band works on the cars off the screen). The cars and the
; weapons run every frame wherever they are, their hits world distances ($B4B5, $AC94); the track
; objects run when they are in the player's track segment or the two next to it ($C23F), their
; touches tested per car in the car's own segment ($C530).
;
; The hack keeps the game's records as they are: a record past the game's 32 pixels and within
; the objects' margin OM (plus 32) goes to the hack's own list instead (the game drops it). After
; the game's logic ($A3E5), the hack draws on the extension's second sprite page the sprites the
; game's records put past the screen and those of its own list, their high bytes at EXTRA_HIGH.
; The console's page, its sprite order and the "seen" bit stay the game's.

; The record's test across ($AF5A, after the record's x high byte is found not 0; A that byte, Y
; the record, X the slot): carry clear to take it (on to the game's test down, $AF2D). A record
; of the margins goes to the list, the carry set.
;
; Cycle-balanced: the split under the track is waited for by a 7-cycle poll ($A2D7) and the sprite
; DMA after it takes one more cycle on an odd one, so every path the game's own frame takes here
; (WV_EXTRA 0) costs the original's test plus a multiple of 14 cycles: from the entry to the RTS,
; 2 (mod 14) for a high byte $01-$7F, 3 for $80-$FF (with the JSR and the BCC/RTS after it). The
; split's line, and with it the game's timing, stay the original's to the cycle. Counts in [].
.ifndef CULL_PAD
CULL_PAD = 137                  ; no timed branch of wide_cull across a page (see its comment)
.endif
    .res CULL_PAD, $EA
wide_cull:
    STA      WV_HI                  ; [4]
    LDA      WV_OM                  ; [4]
    BNE      @wide                  ; [2/3]
    LDA      WV_EXTRA               ; [4] the game's test: [256, 288) or [-32, 0)
    BNE      @x_drop                ; [2]
    LDA      WV_HI                  ; [4]
    BMI      @g_left                ; [2/3]
    LDA      RECORD + 2,Y           ; [4]
    CMP      #$20                   ; [2]
    NOP                             ; [10]
    NOP
    NOP
    NOP
    NOP
    RTS                             ; [6] 44
@g_left:
    LDA      RECORD + 2,Y           ; [4] 27
    CMP      #$E0                   ; [2]
    BCS      @g_left_take           ; [2/3]
    NOP                             ; [6]
    NOP
    NOP
    SEC                             ; [2]
    RTS                             ; [6] 45
@g_left_take:
    BIT      $00                    ; [5]
    NOP
    CLC                             ; [2]
    RTS                             ; [6] 45
@x_drop:                            ; the hack's own records (at the wait): never the game's
    SEC
    RTS

@wide:                              ; [11]
    LDA      WV_HI                  ; [4]
    BMI      @w_left                ; [2/3]
    CMP      #$01                   ; [2] 19
    BNE      @w_game_r              ; [2/3]
    LDA      RECORD + 2,Y           ; [4] 25
    CMP      #$20                   ; [2]
    BCS      @w_beyond_r            ; [2/3]
    LDA      WV_EXTRA               ; [4] 33: [256, 288), the game's
    BNE      @x_drop                ; [2]
    BIT      $00                    ; [15]
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    CLC                             ; [2]
    RTS                             ; [6] 58
@w_beyond_r:                        ; 34
    LDA      WV_OMB                 ; [4]
    BNE      @w_bound_r             ; [2/3]
    BIT      $00                    ; [9] OMB 0: the whole high page
    NOP
    NOP
    NOP
    JMP      @list_r                ; [3] 52
@w_bound_r:                         ; 41
    LDA      RECORD + 2,Y           ; [4]
    CMP      WV_OMB                 ; [4]
    BCC      @list_r                ; [2/3] 52
    SEC                             ; [2] 51
    BIT      $00                    ; [3]
    RTS                             ; [6] 62
@w_game_r:                          ; 20: past 512, the game's test
    LDA      WV_EXTRA               ; [4]
    BNE      @x_drop                ; [2]
    LDA      RECORD + 2,Y           ; [4]
    CMP      #$20                   ; [2]
    NOP                             ; [4]
    NOP
    RTS                             ; [6] 42
@list_r:                            ; 52
    BIT      $00                    ; [5]
    NOP
    JMP      @list                  ; [3] 60

@w_left:                            ; 18
    CMP      #$FF                   ; [2]
    BNE      @w_game_l              ; [2/3]
    LDA      RECORD + 2,Y           ; [4] 22
    CMP      #$E0                   ; [2]
    BCC      @w_beyond_l            ; [2/3]
    LDA      WV_EXTRA               ; [4] 30: [-32, 0), the game's
    BNE      @x_drop                ; [2]
    BIT      $00                    ; [15]
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    CLC                             ; [2]
    RTS                             ; [6] 59
@w_beyond_l:                        ; 31
    CMP      WV_OML                 ; [4]
    BCC      @w_drop_l              ; [2/3]
    BIT      $00                    ; [3]
    JMP      @list                  ; [3] 43
@w_drop_l:                          ; 38
    SEC                             ; [2]
    BIT      $00                    ; [13]
    NOP
    NOP
    NOP
    NOP
    NOP
    RTS                             ; [6] 59
@w_game_l:                          ; 23: below -256, the game's test
    LDA      WV_EXTRA               ; [4]
    BNE      @x_drop                ; [2]
    LDA      RECORD + 2,Y           ; [4]
    CMP      #$E0                   ; [2] 35
    BCS      @w_game_l_take         ; [2/3]
    SEC                             ; [2] 37
    RTS                             ; [6] 45
@w_game_l_take:                     ; 38
    BIT      $00                    ; [13]
    NOP
    NOP
    NOP
    NOP
    NOP
    CLC                             ; [2]
    RTS                             ; [6] 59

; The list (from 56 right, 43 left): every way out 2 (mod 14) from its entry. Its two short
; ways out first, so that its branches go back and its long body has none: the page boundary of
; the code falls in that body (a branch across one takes a cycle more; see the .res before
; wide_cull).
@l_drop:                            ; 39
    SEC                             ; [2]
    BIT      $00                    ; [11]
    NOP
    NOP
    NOP
    NOP
    RTS                             ; [6] 58
@full:                              ; 47
    LDX      CAR                    ; [3]
    SEC                             ; [2]
    RTS                             ; [6] 58
@list:                              ; its y as $AF2D takes it, [-16, 240)
    LDA      $12                    ; [36]
    SEC
    SBC      VIEW_Y
    STA      WV_LO
    LDA      $13
    SBC      VIEW_Y_HIGH
    STA      WV_K
    LDA      WV_LO
    CLC
    ADC      #$10
    LDA      WV_K
    ADC      #$00
    BNE      @l_drop                ; [2/3]
    LDX      WV_LISTN               ; [4] X: the game's slot, put back
    CPX      #LIST_MAX              ; [2]
    BCS      @full                  ; [2/3]
wide_cull_body:
    LDA      RECORD + 2,Y           ; [74]
    STA      WV_LIST,X
    LDA      WV_HI
    STA      WV_LIST + 1,X
    LDA      WV_LO
    STA      WV_LIST + 2,X
    LDA      WV_EXTRA               ; asleep: bit 3 of the attributes (unused by the PPU, set
    AND      #$02                   ; by the game on some records: cleared from its own)
    ASL      A
    ASL      A
    STA      WV_LIST + 3,X
    LDA      $14
    AND      #$F7
    ORA      WV_LIST + 3,X
    STA      WV_LIST + 3,X
    LDA      $15
    STA      WV_LIST + 4,X
    TXA
    CLC
    ADC      #$06
    STA      WV_LISTN
    BIT      $00                    ; [11]
    NOP
    NOP
    NOP
    NOP
    LDX      CAR                    ; [3]
    SEC                             ; [2]
    RTS                             ; [6] 142
wide_cull_end:

; The sprite builder's start (bank 1, $8009, in place of its JMP $8024): the game's records of
; this frame counted.
wide_spr_start:                     ; 14 cycles more than the game's JMP (see wide_cull)
    LDA      RECORDS
    STA      WV_RECN
    NOP
    NOP
    JMP      BUILDER

; The second page's sprites drawn hidden (y $F8). X is lost.
hide_extra:                         ; cycles: 13 for none, 27 + 28 n for n sprites (14 x (2 n + 1) more)
    LDX      WV_P2N                 ; [4]
    BEQ      @rts                   ; [2/3]
    LDA      #$F8                   ; [2]
    NOP                             ; [10]
    NOP
    NOP
    NOP
    NOP
:   DEX                             ; [28 a sprite, the last 27]
    DEX
    DEX
    DEX
    STA      EXTRA_OAM,X
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    BNE      :-
    STX      WV_P2N                 ; [4]
@rts:
    RTS                             ; [6]

; Once a frame, at the game's wait for the NMI (wide_idle, its logic done): the margins' objects
; of the other segments (wide_segments), then the second page drawn anew, bank 1 shown for the
; sprite lists, the game's bank put back; the NMI held off meanwhile (it would find bank 1, or
; start the next frame over an asleep object's draw), on again at the end (a vblank begun
; meanwhile then starts the frame at once). The page is latched by the next NMI's sprite DMA,
; with the console's page built this frame.
idle_work:
    JSR      wide_settings
    LDA      WV_OM
    BNE      :+
    JMP      wide_idle
:   LDA      WIDE_OVERCLOCK         ; the hack's lines, for its drawing only (no_slowdown's 255
    BNE      :+                     ; kept): the game's logic is done
    LDA      #HACK_LINES
    STA      WIDE_OVERCLOCK
:   LDX      #ZP_COUNT - 1          ; the game's scratch kept: the handlers run here and the
:   LDA      ZP_FIRST,X             ; drawing use it, and the game reads some of it before it
    STA      WV_ZP,X                ; writes it (Rev 1's speed display, $9479)
    DEX
    BPL      :-
    LDA      #$80                   ; the NMI left on for the objects' part (bank 0): the next
    STA      WV_DRAW                ; frame starts on time if the work begun past line 240 has
    JSR      wide_segments          ; no overclock
.ifndef SPRITES_DIRECT
    LDA      PPU_CTRL               ; the drawing in bank 1 (its sprite lists), the NMI held off
    AND      #$7F                   ; meanwhile (bank 1's own NMI handler would take it): a
    STA      $2000                  ; vblank begun meanwhile starts the frame once it is on again
    LDA      #BANK_SPRITES
    STA      BANK_SWITCH
.endif
    JSR      hide_extra
    LDA      #$00                   ; the game's records with sprites past the screen
    STA      WV_R
@record:
    LDY      WV_R
    CPY      WV_RECN
    BCS      @list
    LDA      RECORD + 3,Y
    BEQ      @edge
    CMP      #$01
    BEQ      @take
    CMP      #$FF
    BNE      @next
    BEQ      @take
@edge:
    LDA      RECORD + 2,Y           ; within 32 pixels of an edge only
    CMP      #$20
    BCC      @take
    CMP      #$E0
    BCC      @next
@take:
    LDA      RECORD + 4,Y
    STA      WV_Y
    LDA      RECORD + 6,Y           ; never grey: bit 3 is the game's own on some records
    AND      #$F7
    STA      WV_AT
    LDA      RECORD + 2,Y
    STA      WV_X0
    LDA      RECORD + 3,Y
    STA      WV_H0
    LDA      RECORD,Y
    JSR      draw_record
@next:
    LDA      WV_R
    CLC
    ADC      #$09
    STA      WV_R
    BCC      @record
@list:
    LDA      #$00                   ; the hack's own list
    STA      WV_R
:   LDY      WV_R
    CPY      WV_LISTN
    BCS      @done
    LDA      WV_LIST,Y
    STA      WV_X0
    LDA      WV_LIST + 1,Y
    STA      WV_H0
    LDA      WV_LIST + 2,Y
    STA      WV_Y
    LDA      WV_LIST + 3,Y
    STA      WV_AT
    LDA      WV_LIST + 4,Y
    JSR      draw_record
    LDA      WV_R
    CLC
    ADC      #$06
    STA      WV_R
    BNE      :-
@done:
    LDA      #$00
    STA      WV_LISTN
    STA      WIDE_OVERCLOCK         ; the work done: no lines kept for a frame out of the race
    STA      WV_DRAW                ; (reached before line 240, none was needed; past it, the
    JSR      zp_back
.ifndef SPRITES_DIRECT              ; lines armed run until the spin)
    LDA      #BANK_RACE
    STA      BANK_SWITCH
    LDA      PPU_CTRL
    STA      $2000
.endif
    JMP      wide_idle

; A record's sprites past the screen on the second page (A its frame; WV_X0/WV_H0 its x, WV_Y its
; y, WV_AT its attributes), as the sprite builder places them ($8024): its list (bank 1) by the
; frame and the frame's parity the builder had (before the split's INC $09), 4 bytes a sprite:
; tile (0: the end), x and y offsets, attributes (EOR the record's); the x offset mirrored when
; the record is flipped (bit 6); a sprite left out from y $B0 (here from $A7: its top under the
; status bar's split).
draw_record:
.ifdef REV1_LISTS
    TAX                             ; Rev 1 (MMC1): a list per frame, its first byte whether each
    LDA      SPRITES_LOW,X          ; sprite has its attribute byte (else 0, EOR the record's),
    STA      $16                    ; its sprites from byte 2: tile, x and y offsets, [attribute]
    LDA      SPRITES_HIGH,X         ; (the game's builder walks it either way, by the frame's
    STA      $17                    ; parity: the same sprites)
    LDY      #$00
    LDA      ($16),Y
    STA      WV_AF
    LDY      #$02
.else
    STA      WV_K
    LDA      FRAMES
    LSR      A
    LDA      WV_K
    ROL      A
    EOR      #$01                   ; the builder's parity, one frame before
    TAX
    LDA      SPRITES_LOW,X          ; bank 1
    STA      $16
    LDA      SPRITES_HIGH,X
    STA      $17
    LDY      #$00
.endif
@next:
    LDA      ($16),Y
    BNE      :+
    RTS
:   STA      WV_K
    INY
    LDA      WV_AT
    AND      #$40
    BEQ      @no_flip
    LDA      #$00
    SEC
    SBC      ($16),Y
    JMP      @offset
@no_flip:
    LDA      ($16),Y
@offset:
    LDX      #$00
    CMP      #$80
    BCC      :+
    DEX
:   CLC
    ADC      WV_X0
    STA      WV_LO
    TXA
    ADC      WV_H0
    BEQ      @skip2                 ; on the screen: the game's
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @skip2
    LDA      WV_LO                  ; left: x from -(OM + 8)
    CMP      WV_SPL
    BCC      @skip2
    LDA      #$FF
    BNE      @in
@right:
    LDA      WV_LO                  ; right: x below 256 + OM
    CMP      WV_OM
    BCS      @skip2
    LDA      #$01
@in:
    STA      WV_HI
    INY
    LDA      ($16),Y
    CLC
    ADC      WV_Y
    CMP      #SPRITE_BOTTOM
    BCS      @skip1
    LDX      WV_P2N
    CPX      #$FC
    BCS      @full
    STA      EXTRA_OAM,X
    LDA      WV_K
    STA      EXTRA_OAM + 1,X
.ifdef REV1_LISTS
    LDA      WV_AF
    BEQ      :+
    INY
    LDA      ($16),Y
:
.else
    INY
    LDA      ($16),Y
.endif
    EOR      WV_AT
    AND      #$E3
    STA      EXTRA_OAM + 2,X
    INY
    LDA      WV_LO
    STA      EXTRA_OAM + 3,X
    LDA      WV_HI
    STA      EXTRA_HIGH,X
    LDA      WV_AT                  ; an asleep object's sprites greyed (margin_freeze_tint)
    AND      #$08
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      EXTRA_HIGH + 1,X
    TXA
    CLC
    ADC      #$04
    STA      WV_P2N
    JMP      @next
@skip2:
    INY
@skip1:
.ifdef REV1_LISTS
    LDA      WV_AF
    BEQ      :+
    INY
:
.else
    INY
.endif
    INY
    BEQ      @full
    JMP      @next
@full:
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep objects (the components margin_freeze and margin_freeze_tint).
;
; The game runs a track object only while it is in the player's segment or the next one either
; way ($C23F); the track turns back on itself, so the objects of farther segments stand in the
; margins at times (a lap's other side). After the game's logic the hack runs their handler for
; their record, only for those in a margin, 32 pixels past the screen at least: their record goes
; to the list (wide_cull), never to the game's table (its records then made at the table's end,
; past the game's, and dropped). Asleep (margin_freeze): the object's bytes put back after its
; handler (its timer, animation, state, flags and place: as the game left them), drawn grey with
; margin_freeze_tint. Awake: its handler runs as the game runs it, ahead of the game. It wakes
; when the game's own segments reach it.
wide_segments:
    LDA      WV_LIM
    BNE      :+
    RTS                             ; OM 32 or less: no margin-only band
:   LDA      RECORDS
    PHA
    LDA      CAR
    STA      WV_2C
    LDA      OBJ_SEGMENT            ; the game's three: the player's, less 1 ($044F below 0),
    STA      WV_SB                  ; plus 1 (0 past $044F)
    SEC
    SBC      #$01
    BPL      :+
    LDA      LAST_SEGMENT
:   STA      WV_SA
    LDA      OBJ_SEGMENT
    CLC
    ADC      #$01
    CMP      LAST_SEGMENT
    BEQ      :+
    BCC      :+
    LDA      #$00
:   STA      WV_SC
    LDA      WV_RECN                ; the records made past the game's
    CMP      #$E1
    BCS      @done
    STA      RECORDS
    LDX      SEGMENT_FIRST          ; the objects, from segment 0's first, in segment order
@loop:
    CPX      #$28
    BCS      @done
    LDA      OBJ_SEGMENT,X
    BMI      @done
    CMP      WV_SA
    BEQ      @next
    CMP      WV_SB
    BEQ      @next
    CMP      WV_SC
    BEQ      @next
    LDA      OBJ_STATE,X
    BEQ      @next
    CMP      #$15
    BCS      @next
    LDA      WV_LISTN
    CMP      #LIST_MAX
    BCS      @done
    JSR      in_band
    BCS      @next
    STX      WV_X
    STX      CAR
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @awake
    JSR      object_keep
    LDA      #$03
    BNE      @run
@awake:
    LDA      #$01
@run:
    STA      WV_EXTRA
    LDX      WV_X
    LDA      OBJ_STATE,X
    ASL      A
    TAY
    LDA      HANDLERS,Y
    STA      $1E
    LDA      HANDLERS + 1,Y
    STA      $1F
    JSR      CALL_1E
    LDA      WV_EXTRA
    AND      #$02
    BEQ      :+
    JSR      object_back
:   LDA      #$00
    STA      WV_EXTRA
    LDX      WV_X
@next:
    INX
    JMP      @loop
@done:
    PLA                             ; the game's count back, as it left it
    STA      RECORDS
    LDA      WV_2C
    STA      CAR
    RTS

; Whether slot X stands in a margin's band, 32 pixels past the screen plus 16 of slack (its
; handler may move it a little): carry clear when it does. Its screen place as $AEEA works it
; out; the high bytes alone first (most objects are far).
in_band:
    LDA      OBJ_XHI,X
    SEC
    SBC      OBJ_YHI,X
    CLC
    ADC      #$04
    SEC
    SBC      VIEW_X_HIGH
    CLC
    ADC      #$01                   ; -1..2 close enough: 0..3
    CMP      #$04
    BCC      :+
    RTS                             ; carry set: out
:   LDA      OFFSET_A
    SEC
    SBC      OFFSET_B
    LDA      OBJ_X,X
    SBC      OBJ_Y,X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      OBJ_YHI,X
    CLC
    ADC      #$04
    STA      WV_HI
    LDA      WV_LO
    SEC
    SBC      VIEW_X
    STA      WV_LO
    LDA      WV_HI
    SBC      VIEW_X_HIGH
    STA      WV_HI
    LDA      WV_LO                  ; left: x + OM + 16 in [0, OM - 32)
    CLC
    ADC      WV_OM
    STA      WV_Y
    LDA      WV_HI
    ADC      #$00
    STA      WV_AT
    LDA      WV_Y
    CLC
    ADC      #$10
    STA      WV_Y
    LDA      WV_AT
    ADC      #$00
    BNE      @right
    LDA      WV_Y
    CMP      WV_LIM
    BCC      @down
@right:                             ; right: x - 304 in [0, OM - 32)
    LDA      WV_LO
    SEC
    SBC      #$30
    STA      WV_Y
    LDA      WV_HI
    SBC      #$01
    BNE      @out
    LDA      WV_Y
    CMP      WV_LIM
    BCS      @out
@down:                              ; down: [-32, $B0) on the record's y ($AF02)
    LDA      OFFSET_A
    CLC
    ADC      OFFSET_B
    LDA      OBJ_X,X
    ADC      OBJ_Y,X
    STA      WV_LO
    LDA      OBJ_XHI,X
    ADC      OBJ_YHI,X
    STA      WV_HI
    ROL      A
    ROR      WV_HI
    ROR      WV_LO
    LDA      WV_LO
    SEC
    SBC      VIEW_Y
    STA      WV_LO
    LDA      WV_HI
    SBC      VIEW_Y_HIGH
    BEQ      @low
    CMP      #$FF
    BNE      @out
    LDA      WV_LO
    CMP      #$E0
    BCS      @in
@out:
    SEC
    RTS
@low:
    LDA      WV_LO
    CMP      #$B0
    BCS      @out
@in:
    CLC
    RTS

; An asleep object's bytes kept (X its slot) and put back after its handler.
object_keep:
    LDA      OBJ_STATE,X
    STA      WV_SAVE
    LDA      OBJ_TIMER,X
    STA      WV_SAVE + 1
    LDA      OBJ_FLAGS,X
    STA      WV_SAVE + 2
    LDA      OBJ_X,X
    STA      WV_SAVE + 3
    LDA      OBJ_XHI,X
    STA      WV_SAVE + 4
    LDA      OBJ_Y,X
    STA      WV_SAVE + 5
    LDA      OBJ_YHI,X
    STA      WV_SAVE + 6
    RTS

object_back:
    LDX      WV_X
    LDA      WV_SAVE
    STA      OBJ_STATE,X
    LDA      WV_SAVE + 1
    STA      OBJ_TIMER,X
    LDA      WV_SAVE + 2
    STA      OBJ_FLAGS,X
    LDA      WV_SAVE + 3
    STA      OBJ_X,X
    LDA      WV_SAVE + 4
    STA      OBJ_XHI,X
    LDA      WV_SAVE + 5
    STA      OBJ_Y,X
    LDA      WV_SAVE + 6
    STA      OBJ_YHI,X
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components). Each finds its own bytes; none needs the widescreen.

; No slowdown (the component no_slowdown): the race frame's call of the cars' collisions ($A3DF,
; in place of JSR $B52C), after the status bar's split and the attract demo's way out: nearly a
; frame more of CPU time (overclock 255) for the logic still to run when the frame ends (the
; game's frame ends close to line 240: a busy one runs into the next NMI, which starts the next
; frame over it), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      COLLISIONS

; Leaving the race (no_slowdown's second hook): the game's switch to its mode without picture
; ($A806, LDA #$FF / STA $0D, called for every load, the results and the attract demo's way out):
; the race's 255 lines cleared first, then the game's switch. A race frame that ends at the wait
; for the NMI clears them itself (wide_idle); this one ends elsewhere.
wide_leave:
    LDA      #$00
    STA      WIDE_OVERCLOCK
    LDA      #$FF
    STA      GAME_MODE
    RTS

; Smooth scrolling (the component smooth_scroll): the race frame's call of the track drawers
; ($A3BE, in place of JSR $9E24), after the split: the camera the next frame is scrolled to, as
; $AE56 works it out from the player's car. Across $33:$32 = floor(X - Y) (less $80, plus $400),
; its fraction the cars' sub-pixels' difference; down $37:$36 = floor((X + Y) / 2) (less $5C),
; its fraction the half of their sum with the low bit of the pixels'; the status bar below line
; 168 stays still.
wide_smooth:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      X_FRACTION
    SEC
    SBC      Y_FRACTION
    STA      REPORT + 3
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    STA      REPORT + 5
    LDA      X_FRACTION
    CLC
    ADC      Y_FRACTION
    STA      REPORT + 6
    LDA      OBJ_X
    ADC      OBJ_Y
    LSR      A
    ROR      REPORT + 6
    LDA      #PLAY_BOTTOM
    STA      REPORT + 7
    LDA      #$1F                   ; x, its fraction, y, its fraction, the playfield's bottom
    STA      REPORT
    JMP      TRACK_DRAW

; Invincible (the component invincible): the player's car (slot 0) is never spun nor crashed, and
; no puddle nor oil slick slows or spins it.
;
; The touch test of an object of the car's segment ($C575, in place of JSR $8087; X the car, Y
; the object): for the player, the puddles (states 1, 10, 11) and the oil slicks (2) are not
; touched. The other objects (the pickups, the jumps, the barriers, which bounce the car) are.
wide_touch:
    JSR      CALL_1E
    BCC      @rts
    PHA
    TXA
    BNE      @touched
    LDA      OBJ_STATE,Y
    CMP      #$01
    BEQ      @missed
    CMP      #$02
    BEQ      @missed
    CMP      #$0A
    BEQ      @missed
    CMP      #$0B
    BEQ      @missed
@touched:
    PLA
    SEC
    RTS
@missed:
    PLA
    CLC
@rts:
    RTS

; A bump between two cars spins the slower one ($B5A7 for the car in Y, $B5C2 for the one in X,
; in place of LDA $0474,Y / LDA $0474,X; the game spins a car whose state's low bits are 1,
; racing): the player's reads as 0.
wide_spin_y:
    CPY      #$00
    BEQ      :+
    LDA      OBJ_STATE,Y
    RTS
:   LDA      #$00
    RTS

wide_spin_x:
    CPX      #$00
    BEQ      :+
    LDA      OBJ_STATE,X
    RTS
:   LDA      #$00
    RTS

; A barrier hit at speed $2F or more crashes the car ($A97E, in place of LDA $05DC,X): the
; player's speed reads as 0, so his car bounces off as it does slower.
wide_barrier:
    CPX      #$00
    BEQ      :+
    LDA      SPEED,X
    RTS
:   LDA      #$00
    RTS

; The crash ($AA32, in place of LDA $0474,X, the ORA #$03 kept): not for the player; back to the
; crash's caller, as its end ($AC57, RTS) returns.
wide_crash:
    CPX      #$00
    BEQ      :+
    LDA      OBJ_STATE,X
    RTS
:   PLA
    PLA
    RTS

; Level select (the component level_select): the race frame's call of the race's end test ($A2BF,
; in place of JSR $B03A). Select pressed in a race the player still runs ($03F6 on, $0450 0: not
; the attract demo, not after the finish) gives him the race's laps ($05FC = $044E): the test
; ($B08E) then finds him first over the line, the game's own win: its tune, the results, the
; points and the next track. The game uses Select nowhere in a race.
wide_level:
    LDA      RACE_ON
    BEQ      @go
    LDA      RACE_OVER
    BNE      @go
    LDA      PAD_PRESSED
    AND      #PAD_SELECT
    BEQ      @go
    LDA      LAPS_TO_RUN
    STA      LAPS
@go:
    JMP      RACE_END_TEST

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the R.C. Pro-Am (USA) widescreen hack pack.

Usage: python -I tools/build.py <R.C. Pro-Am (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, AxROM (mapper 7: 64 KiB of PRG in two
32 KiB banks, the whole of $8000-$FFFF switched at once; bank 0 holds the game, bank 1 the sprite
builder and the title's code). A hook's place is written here as a 32 KiB bank of the file and a
CPU address; the pack counts in 16 KiB banks (bank x 2, plus 1 for $C000-$FFFF). Each hook carries
the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/rcproam.rs).
"""

NAME = 'R.C. Pro-Am (USA) widescreen'
SOURCE_CRC = 0xDD062F9C         # R.C. Pro-Am (USA), data without the header
# The builds: (name, region, places moved from the USA's, ca65 defines of the game's addresses
# wide.s calls, mappers, PRG size in 16 KiB banks). A moved place is the build's (bank, address),
# or (that place, the build's own bytes there) when they differ from the USA's (an operand that
# moved, another call), or (place, bytes, new bytes) when the hook itself differs.
# Rev 1 (MMC1, 32 KiB of PRG: bank 0 here is the whole of it; CHR-ROM): the race frame
# rewritten (the sprite builder called directly, $EC6A, its lists by frame alone with an
# attribute flag), the same RAM and track code a few hundred bytes lower.
REV1_USA = {
    (0, 0xFFFC): ((0, 0xFFFC), 'e9 ff'),
    (1, 0xFFFC): None,
    (0, 0xA247): (0, 0x9B74),
    (0, 0xAF5A): (0, 0xA84C),
    (1, 0x8009): ((0, 0x9BF8), '20 6a ec', lambda s: jsr(s['wide_spr_start'])),
    (0, 0xA3E8): ((0, 0x9C60), '4c 60 9c'),
    (0, 0xA3DF): ((0, 0x9C54), '20 cf ae'),
    (0, 0xA806): (0, 0xA0F8),
    (0, 0xA3BE): ((0, 0x9C36), '20 77 99'),
    (0, 0xC575): ((0, 0xBF14), '20 68 80'),
    (0, 0xB5A7): (0, 0xAF4A),
    (0, 0xB5C2): (0, 0xAF65),
    (0, 0xA97E): (0, 0xA270),
    (0, 0xAA32): (0, 0xA324),
    (0, 0xA2BF): ((0, 0x9BEC), '20 dd a9'),
    (0, 0x8087): (0, 0x8068),
    (0, 0xC23F): (0, 0xBBD9),
    (0, 0xC1C5): (0, 0xBB5F),
    (1, 0x8024): (0, 0xEC6A),
    (0, 0xAF1C): (0, 0xA80E),
    (0, 0xA2C8): (0, 0x9BF5),
    (0, 0xA3B5): (0, 0x9C31),
    (0, 0xA3C1): (0, 0x9C39),
    (0, 0xAE56): (0, 0xA748),
}
REV1_EUROPE = {
    (0, 0xFFFC): ((0, 0xFFFC), 'e9 ff'),
    (1, 0xFFFC): None,
    (0, 0xA247): (0, 0x9B74),
    (0, 0xAF5A): (0, 0xA851),
    (1, 0x8009): ((0, 0x9BF8), '20 6f ec', lambda s: jsr(s['wide_spr_start'])),
    (0, 0xA3E8): ((0, 0x9C65), '4c 65 9c'),
    (0, 0xA3DF): ((0, 0x9C59), '20 69 c5'),
    (0, 0xA806): (0, 0xA0FD),
    (0, 0xA3BE): ((0, 0x9C3E), '20 77 99'),
    (0, 0xC575): ((0, 0xBF19), '20 68 80'),
    (0, 0xB5A7): (0, 0xAF4F),
    (0, 0xB5C2): (0, 0xAF6A),
    (0, 0xA97E): (0, 0xA275),
    (0, 0xAA32): (0, 0xA329),
    (0, 0xA2BF): ((0, 0x9BEC), '20 e2 a9'),
    (0, 0x8087): (0, 0x8068),
    (0, 0xC23F): (0, 0xBBDE),
    (0, 0xC1C5): (0, 0xBB64),
    (1, 0x8024): (0, 0xEC6F),
    (0, 0xAF1C): (0, 0xA813),
    (0, 0xA2C8): (0, 0x9BF5),
    (0, 0xA3B5): (0, 0x9C39),
    (0, 0xA3C1): (0, 0x9C41),
    (0, 0xAE56): (0, 0xA74D),
}
REV1_DEFINES = ('RESET_NEXT=$FFEA', 'REV1_LISTS=1', 'SPRITES_DIRECT=1', 'CALL_1E=$8068', 'TRACK_DRAW=$9977',
                'SPRITE_BOTTOM=$B0')
BUILDS = {
    0xDD062F9C: (NAME, 'ntsc', {}, (), (7,), 4),
    # Europe (PAL, AxROM): the same game, bank 0's code from $A2xx on 3 to 8 bytes further; the
    # race frame's tail has no call of the cars' bumps after the music (it runs elsewhere), so
    # no_slowdown takes the music's call ($A3E4).
    0xE5A972BE: ('R.C. Pro-Am (Europe) widescreen', 'pal', {
        (0, 0xAF5A): (0, 0xAF5F),
        (0, 0xA3E8): ((0, 0xA3ED), '4c ed a3'),
        (0, 0xA3DF): ((0, 0xA3E4), '20 d5 cb'),
        (0, 0xA806): (0, 0xA80B),
        (0, 0xA3BE): (0, 0xA3C6),
        (0, 0xC575): (0, 0xC57A),
        (0, 0xB5A7): (0, 0xB5AC),
        (0, 0xB5C2): (0, 0xB5C7),
        (0, 0xA97E): (0, 0xA983),
        (0, 0xAA32): (0, 0xAA37),
        (0, 0xA2BF): ((0, 0xA2BF), '20 3f b0'),
        (0, 0xC23F): (0, 0xC244),
        (0, 0xC1C5): (0, 0xC1CA),
        (0, 0xAF1C): (0, 0xAF21),
        (0, 0xA3B5): (0, 0xA3BD),
        (0, 0xA3C1): (0, 0xA3C9),
        (0, 0xAE56): (0, 0xAE5B),
    }, ('HANDLERS=$C1CA', 'GAME_SEGMENTS=$C244', 'RACE_END_TEST=$B03F', 'MUSIC=$CBD5',
        'COLLISIONS=$CBD5'), (7,), 4),
    0xAAED295C: ('R.C. Pro-Am (USA) (Rev 1) widescreen', 'ntsc', REV1_USA, REV1_DEFINES + (
        'SPRITES_LOW=$EE00', 'SPRITES_HIGH=$EE6D', 'HANDLERS=$BB5F', 'GAME_SEGMENTS=$BBD9',
        'RACE_END_TEST=$A9DD', 'COLLISIONS=$AECF', 'BUILDER=$EC6A', 'PLAY_BOTTOM=179'), (1,), 2),
    # Europe Rev 1 (PAL, MMC1): as the USA's Rev 1, 5 bytes further from $A0xx on; the bumps run
    # before the split, so no_slowdown takes the music's call ($9C59).
    0x46931EA0: ('R.C. Pro-Am (Europe) (Rev 1) widescreen', 'pal', REV1_EUROPE, REV1_DEFINES + (
        'SPRITES_LOW=$EE05', 'SPRITES_HIGH=$EE72', 'HANDLERS=$BB64', 'GAME_SEGMENTS=$BBDE',
        'RACE_END_TEST=$A9E2', 'COLLISIONS=$C569', 'BUILDER=$EC6F', 'PLAY_BOTTOM=182'), (1,), 2),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (7,)
PRG_BANKS = 4                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (32 KiB bank,
# CPU address). Bank 0: the game; bank 1: the sprite builder.
HOOKS = [
    # The reset (both banks' vector, $FFF0: SEI): the margin asked for (the decoder's), on to the
    # game's LDA #$00 at $FFF1 14 cycles later, two polls of its wait for the vblank ($8030, 7
    # cycles each): the game's boot ends on its own cycle. Nothing else of the hack in the core:
    # each per-frame hook is its option's (margin_enemies below, the aids').
    ((0, 0xFFFC), 'f0 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    ((1, 0xFFFC), 'f0 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The objects in the margins (the component margin_enemies): every hook that runs each race frame.
MARGIN_HOOKS = [
    # The frame's settings: the race frame's start (LDA #$00 / STA $2C, its STA $26 kept), after
    # the NMI's sprite DMA; nothing of the hack runs out of a race.
    ((0, 0xA247), 'a9 00 85 2c', lambda s: jsr(s['wide_frame'])),
    # The objects in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the drawing record's test across (bank 0, $AF5A-$AF6B: a record is made
    # within 32 pixels of the screen), on to the game's test down ($AF2D) when it takes it. Its
    # RTS at $AF63 (the test down's way out, $AF47) and $AF6B stay where they are.
    ((0, 0xAF5A), '30 08 b9 02 03 c9 20 90 ca 60 b9 02 03 c9 e0 b0 c2 60',
     lambda s: jsr(s['wide_cull']) + bytes.fromhex('90 ce 60 ea ea ea 60 ea ea ea ea ea ea ea 60')),
    # The sprite builder's entry (bank 1, the far call 9's JMP $8024): the game's records counted.
    ((1, 0x8009), '4c 24 80', lambda s: jmp(s['wide_spr_start'])),
    # The race frame's wait for the NMI (JMP $A3E8), the game's logic done: the margins' sprites
    # drawn on the extension's second sprite page, in the overclock's time; first, for the asleep
    # objects (margin_freeze and its tint, their bits read by the code), the objects of the track's
    # other segments that stand in a margin, drawn by their own handlers, their state put back.
    # The hack's spin at $2000 (JMP $2000) is then the game's wait (the catalogue's idle loop).
    ((0, 0xA3E8), '4c e8 a3', lambda s: jmp(s['idle_work'])),
]
# The game's code the hack relies on: (place, length): the handlers' call and tables, the sprite
# builder's loop, the record's end, the race frame's calls around the aids' hooks.
CHECKS = [((0, 0x8087), 0x03), ((0, 0xC23F), 0x4E), ((0, 0xC1C5), 0x2A), ((1, 0x8024), 0x41),
          ((0, 0xAF1C), 0x3E), ((0, 0xA2C8), 0x08), ((0, 0xA3B5), 0x09), ((0, 0xA3C1), 0x1B), ((0, 0xAE56), 0x6B)]
# The components: (component, label, label_fr, hooks).
AIDS = [
    ('margin_enemies', 'Cars and track objects in the margins',
     'Voitures et objets de la piste dans les marges', MARGIN_HOOKS),
    # No slowdown: the race frame's call of the cars' bumps (JSR $B52C), after the split.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((0, 0xA3DF), '20 2c b5', lambda s: jsr(s['wide_clock'])),
        # Leaving the race: the switch to the mode without picture ($A806, LDA #$FF / STA $0D).
        ((0, 0xA806), 'a9 ff 85 0d', lambda s: jsr(s['wide_leave'])),
    ]),
    # Smooth scrolling: the race frame's call of the track drawers (JSR $9E24), the camera of the
    # next picture final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((0, 0xA3BE), '20 24 9e', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the player's car is never spun nor crashed, and no puddle nor oil slick slows or
    # spins it: the touch test of the car's segment's objects (JSR $8087 at $C575), the two
    # rival-bump spins ($B5A7, $B5C2), a barrier hit at speed ($A97E) and the crash itself ($AA32).
    ('invincible', 'Invincible (no spin, crash nor stall)',
     'Invincible (ni tête-à-queue, ni crash, ni panne)', [
        ((0, 0xC575), '20 87 80', lambda s: jsr(s['wide_touch'])),
        ((0, 0xB5A7), 'b9 74 04', lambda s: jsr(s['wide_spin_y'])),
        ((0, 0xB5C2), 'bd 74 04', lambda s: jsr(s['wide_spin_x'])),
        ((0, 0xA97E), 'bd dc 05', lambda s: jsr(s['wide_barrier'])),
        ((0, 0xAA32), 'bd 74 04', lambda s: jsr(s['wide_crash'])),
    ]),
    # Level select: Select in a race wins it the game's own way (src/wide.s wide_level).
    ('level_select', 'Level select (Select in a race: win it, next track)',
     'Choix du niveau (Select en course : victoire, circuit suivant)', [
        ((0, 0xA2BF), '20 3a b0', lambda s: jsr(s['wide_level'])),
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
    name, region, moved, defines, mappers, prg_banks = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    assert used <= 0x800, f'the code ({used} bytes) is past the resident 2 KiB'
    result = hackpack.Pack(name, code[:used], region=region, mappers=mappers)

    def where(place, original):
        """The build's place and bytes for the USA's place and bytes."""
        to = moved.get(place, place)
        if isinstance(to[1], str):
            return to[0], bytes.fromhex(to[1])
        return to, original

    def replacement(place, new):
        """The build's own new bytes for a hook, when they differ."""
        to = moved.get(place)
        return to[2] if to is not None and len(to) == 3 else new

    def hook(group, place, original, new):
        if place in moved and moved[place] is None:
            return                          # not in this build (Rev 1: one 32 KiB bank)
        original = bytes.fromhex(original)
        new = new_bytes(replacement(place, new), sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place, original = where(place, original)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(where(place, b'')[0]), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack keeps nothing of the game's between frames (its second sprite page is drawn
    # again each frame).
    result.states(to_off=True, to_on=True)
    built = result.build(data, prg_banks * 0x4000)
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
