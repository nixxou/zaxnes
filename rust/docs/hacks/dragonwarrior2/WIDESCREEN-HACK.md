# Dragon Warrior II (USA): the widescreen hack

This document describes completely the modification of *Dragon Warrior II (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `dragonwarrior2wide/disasm` (`SOURCE.txt`): Nathan-R-Og's ca65
sources, built on the Data Crystal ROM map's commented disassembly (the fixed bank's code is named
and commented, banks 2, 4 and 6 largely so). Every fact below was read in that code, checked
against the ROM's bytes (the probe kit's `dis6502.py`) and at run time with the probe (`probes/`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Dragon Warrior II (USA)*, MMC1, 256 KiB PRG, CHR-RAM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `8C5A784E` |
| Pack | `dragonwarrior2-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Japanese build | *Dragon Quest II - Akuryou no Kamigami (Japan)*, UNROM (mapper 2), 128 KiB PRG, CHR-RAM, no PRG-RAM, data CRC-32 `48349B0B`: `dragonquest2-japan-widescreen.zxpk` (format 2, NTSC, mapper 2), its own places (6. Other builds) |
| Changes | new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (15, at `$C000`) and in banks 4 and 6; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **MMC1**: 16 KiB banks at `$8000`, bank 15 fixed at `$C000`. The bank switch `$FFBB` keeps the
  bank in `$05F6`; the NMI's check (`$C0D4`) restarts a switch it interrupted.
- **The NMI** (`$C000`) does the PPU's work when the main loop waits for it (`$00` 1): the buffer
  of writes at `$0300`, the OAM DMA (`$C088`, when that buffer is short), the palette and scroll
  (`$C103`: `$2000` from `$61AE`/`$61AF`, `$2005` from `$05` and `$06`); then on every NMI the
  frame count `$03`, the MMC1 refresh (`$C0C3`: `JSR $C60B`) and the sound (bank 3 `$8000`). The
  main loop waits at `$C1E5` (`LDA $00 / BNE`, from `$C1DC`).
- **The field** (`$C700`): the buttons (`$C476`: `$2F` held, A bit 0 to Right bit 7; the only
  reader of `$4016`), A opens the command menu (bank 6 `$8048`), a direction walks a block
  (`$E5C2`, `$E636`, `$E6B4`, `$E797`: 16 frames, a pixel each, the new column or row drawn a
  block a frame), else the wait and the people pass (`$C747`, `$C758`). Select, Start and B do
  nothing in the field.
- **The camera.** The player is drawn at the screen's block 8 across and 7 down: the player's map
  block `$16`, `$17`, its place in pixels `$2A:$2B`, `$2C:$2D` (the screen's left edge 128 pixels
  before it, its top 112), its block on the plane of two nametables side by side `$14`, `$15`
  (vertical mirroring, 64 tiles across, 30 down). `$14` and `$16` move together at a step's end
  (`$E616`-`$E61E`), and the scroll `$05`, `$04` bit 0 with `$2A` each pixel.
- **The map** (`$DF89` gives a block's number, `$1F` the map type: 0 the overworld, 1 the towns
  and castles, 2 and 3 the caves and towers, `$FF` the menus' screen):
  - the overworld (`$DFC9`, bank 3): 256 x 256 blocks, a row of runs at the pointers the address
    `$DF81` holds (`$9D95`), a byte one block `$00`-`$1F` or a kind (bits 5-7) and a count less one
    (bits 0-4) (`$E0C0`, scanning from the row's start for x below `$80`, from its end above:
    every row makes 256 blocks, the same either way); special places: `$D0` (Malroth) at
    `$5E`-`$5F`, `$A4`-`$A5`; the watergate `$CE` at `$44`, `$86`-`$88`; the cave to Rhone `$05F9`
    at `$73`, `$C5`; the sea cave's shoals `$05F8` (`$E13A`); water (4) takes its shore from its
    four neighbours that are not water, 9 nor `$0D`, and a diagonal (`$E01F`, tables
    `$E08C`-`$E0BF`);
  - a town, a castle, a cave, a tower (`$E169`): decoded in PRG-RAM at `$7800` when the map is
    entered (bank 2's map reader, `$ACA8`), `$21` + 1 bytes a row, the block in bits 0-4 and its
    roof in bits 5-7 (`$E222`); a cave's or tower's byte is four blocks (2 x 2, the coordinates
    halved, `$DF89`); a chest taken (block `$14`, the list `$051A`) or a door opened (`$18`-`$1A`,
    the list `$052A`) is block 0; Tuhn's watergate open (map `$12`); Malroth's countdown `$D0`;
  - past the map's width `$21` or height `$22`: the border block `$20`.
  - **As a block is drawn** (`$EAFC`): under another roof than the player's (`$1D`), it is dark
    (`$24`) while the player is under a roof, the roof (`$20`) while the player is outside (but a
    dungeon's blocks 8-11); its tiles and palette are 5 bytes at bank 2's table for the map type
    (`$DEBD`: `$83CB`, `$846B`, `$8533`, `$85FB`), the index an 8-bit sum (`$DF4A`).
- **The people.** Records of 8 bytes from `$053C` (+0 block x, +1 block y, +2/+3 the pixels within
  the block, +4 motion and facing, +5 picture, `$FF` nobody, +6/+7 a script): 0-2 the party, 3-`$16`
  the map's people, all made when the map is entered. The people pass (`$D8CB`, every field frame,
  `$D897` each pixel of a step) moves two of them each frame wherever they are (`$D91A`; only a
  person under an open window waits), then draws (`$DB35`-`$DBB3`): its x less the player's plus
  128 on 16 bits (`$DC33`), drawn from -7 to 255 (`$DB41`), y from -13 to 242 (`$DB58`), not under
  a window (`$DBF8`/`$DC03`, the cover map `$0400` of the 16 x 15 blocks around the player), not
  under another roof than the player's (`$E218`); a person drawn takes the next of 13 groups of
  four sprites (`$DDCB`, rotating), its picture 8 bytes in bank 3 (`$DD3F`: `$B8F7` + 16 x (4 x
  picture + facing) + 8 for the step's frame), each sprite drawn when its x's high byte is 0
  (`$DCDD`).
- **The battles** are random, on their own screen (`$8E`). A party member's record is `$12` bytes
  from `$062D` (status, ..., hit points at `+$0E`). An enemy's attack reduces them in bank 4
  (`$AEFF`: the message, the armours' resistance, then `$AF31`: the subtraction; 0 or less: the
  death `$AF55`); Defeat (`$AD50`, resisted at `$AD5A`) and Sacrifice (`$AD69`) kill at once
  (`$AD63`); the member's own Sacrifice ends with its death (`$A394`). In the field, every hit point
  lost goes through bank 6 `$A1C7` (the poison every fourth step `$A0DE`, the swamps and the damage
  floors `$A161`).
- **The Return spell** (bank 6 `$8C51`): bank 6's test (`$BF3A`, through `$D2E7` with X 2: refused
  on maps 0, `$17`, `$18` and the caves and towers from `$2B`; else the ship moved by the save
  point and `($0C)` its warp record, `$BFA9` + 2 x `$48`), the sound `$95`, the warp `$D88F`
  (`$D837`, then `$E287`, the map loaded). The save point `$48` is where the last king or priest
  recorded the party: 0 Midenhall, 1 Cannock, 2 Tantegel, 3 Osterfair, 4 Beran, 5 Rhone's shrine,
  6 Hamlin.

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/dragonwarrior2.rs`) gives every tile of the margins from
  the game's map, as `$DF89` and `$EAFC` do: the overworld's runs with their shores and special
  places, the towns, caves and towers in PRG-RAM with their roofs, chests and doors, the border
  outside. A row's camera is the player's pixel less the screen's offset, resolved to the row's own
  scroll on the plane (a map pixel is on the plane at itself less 16 x (`$16` - `$14`), 16 x (`$17`
  - `$15`)); it is checked against the centre: a row of which fewer than 6 of its 32 columns show
  the map's tile with the map's palette (the title, the menus' screen, the name entry, the
  battles) keeps empty margins. The game's windows sit over the centre only; the margins show the
  map under them.
- **The widescreen itself** (component `widescreen`) is the reset vector alone (`$FFFC`,
  `wide_boot`): the game's `SEI` and MMC1 reset (`INC $FFDE`), the margin asked for (248, the
  extension giving the host's when it is less), four `NOP`s, then the game's start (`$C5AF`).
  Those 14 cycles are two polls of the game's wait for the PPU (`$2002` every 7 cycles): the wait
  ends on the same cycle. Nothing of the widescreen runs after that, so with every option off the
  game runs as the original. A state made without the pack asks for the margin from the host
  (`builtin_patches::margin_at_reset`), as the reset would have.
- **The frame's settings** (component `margin_enemies`, `wide_nmi`, `$C0C3` in place of
  `JSR $C60B`, every NMI): the margin again, the people's margin (below) and their band, the
  second sprite page's mode (`$5007` bit 2, once the page is cleared), and the CPU time's count
  started again (below).
- **The CPU time** (with `margin_enemies`, `no_slowdown` off): every hook counts the cycles it
  adds to the game's (`ADD`, constants of each path in `src/costs_us.inc` / `costs_jp.inc`, worked
  out from the assembled code by `tools/costs.py` with the cycle walker `tools/cycles.py`, page
  crossings included; every branch of a hook's path has the same cycles both ways, or its own
  constant; some routines are aligned or padded for it). `pay16` pays the count at once:
  L = (count + 113) / 114 lines added to `$5006` (at most 255 in a frame), and the lines' cycles
  past the count (0 to 113) spent in a sled of `NOP`s in `pay16` itself, so that the game gets
  back exactly what the hooks took. Zaxnes grants the lines at line 240, so a payment counts in
  its frame when it is made before then:
  - the NMI's own cost is a constant: its lines (`NMI_LINES`) and its sled (`NMI_SLED_N`) are
    worked out by `tools/costs.py`, the NMI writes them without touching the main loop's count
    (an NMI can come in the middle of a payment); it counts the frames (`WV_FRM`), and the main
    loop's lines are those of the frame its payment is made in (a payment that an NMI cut is made
    again for the new frame);
  - after each person drawn in a margin (`grant`, the end of the person's sprites): the whole
    lines owed so far, at once, so that a long people loop still gets, at line 240, the lines of
    the people drawn before it;
  - at the end of the people loop (`wide_paid`, USA `$DBB6` / Japanese `$D9C5`, in place of
    `STX $3A / LDA $03`), and at the wait for the NMI (smooth scrolling, `wide_wait`).
  - A second people pass in the same frame (the game runs one when its frame ends early) draws
    nothing more: the page keeps the first pass's people (`wide_paid` sets the people's margin
    to 0 until the NMI; `wide_pass` keeps the page when the pass's own call finds it 0).
- **The wait for the NMI** (`margin_enemies`, `wide_wait`, USA `$C1E5` / Japanese `$C0E7`, in
  place of the loop `LDA $00 / BNE`): with `no_slowdown` on, the game's loop, through its own
  place each turn, so that Zaxnes ends the overclock there (`idle_loop`). Off, what is still owed
  is paid, then the same loop turns in the zone, where Zaxnes does not end the overclock: every
  line granted is taken, and the loop turns as the original's from the original's arrival on
  (Zaxnes ending the overclock at the game's own loop would leave the loop's turns out of step
  with the original's by up to 5 cycles after the NMI). With nothing owed, the path to the loop
  is 24 cycles: four of the loop's turns. The game's end of the wait (`$FF` in `$00`) follows.
- **The people in the margins** (`margin_enemies`, labelled "People in the margins": the maps'
  only moving things are their people, the fights are random and on their own screen). The
  game's logic, sprite groups and sprites stay the original's; a person past the screen's edges
  in a margin, and a person's sprites that the game leaves out past the screen, are drawn on the
  extension's second sprite page (`$3300`, 64 sprites, their x's high bytes at `$3400 + 4 n`),
  latched with the frame's OAM DMA:
  - `wide_pass` (`$C468`, the game's sprite page clear, in place of `LDX #$00 / LDA #$F0`: the
    people pass's start `$D8E0`, a change of map, the battle's set-up): the page's sprites of the
    last pass hidden (y 247), the page started again; when more than 64 sprites were asked for,
    the first one drawn moves on by 16 each pass (4 people), so that all of them show in turn;
  - `wide_band` (`$DB41`, in place of the game's 23 bytes of the x test): the game's band, -7 to
    255, widened with the people's margin M to -M-15 to 255+M (16-bit sums); the person then goes
    through the game's own y, window and roof tests;
  - `wide_draw` (`$DB91`, in place of `TXA / TAY / JSR $DDCB`, the tests passed): its picture as
    `$DCDD` reads it (`$DD3F`, bank 3, a follower's attribute through `$DD75`), each of its four
    sprites whose x's high byte is not 0 and that is in a margin (left from x `256 - M - 7`, right
    below `M`) drawn on the second page; then a person of the game's band goes on to the game's
    sprite group and drawing, one past it to the people loop's next person (`$DB9E`), taking no
    group.

  A person crossing the screen's edge is drawn by the game on its side and by the page on the
  other, from the same x. The 8-sprites-per-line limit now counts the margins' people too.
- **Still people** (`margin_freeze`, on by default as in Dragon Warrior III; off, the game's own
  rule that every person walks wherever it is; and `margin_freeze_tint`, on by default), read by
  `wide_still` at the
  people's moves (`$D924`, in place of `LDA $03 / AND #$0F`, X the person, with the people's
  margin only): a person past the game's own band (its x less the player's plus 128 from -7 to
  262 and its y plus `$6F` from -13 to 242, the tests of the people's drawing `$DB41` and `$DB58`)
  keeps its place, its step and its facing (the moves' next person, `$DB29`) and walks again from
  where it stood once it is in the band; the RNG is not drawn for it meanwhile. Two kinds always
  move: every person while a scripted walk runs (`$38` bit 7: the prologue's soldier, King
  Midenhall's walk to the stairs; the field loop `$CCD2` waits on it, `JSR $D8CB / LDA $38 / BMI`)
  and a person on a set path (its motion nibble `$0540,X & $F0` = `$20`). With the tint, its
  sprites on the second page carry the asleep flag (`$3400 + 4 n + 1` bit 0: drawn grey).
- **The joypad in the overclock**: the first build of the pack kept the last buttons when a read
  gave `$FF`; Zaxnes' core now counts the overclock's cycles for the controller ports (a `$4016`
  strobe made in it reloads the controller), so the guard is gone and the joypad read is the
  game's own.
- **No slowdown** (component `no_slowdown`): `wide_clock` (`$C0C6`, in place of
  `LDA #$03 / JSR $C3D8`, the NMI's bank switch to the sound), after the frame's settings: the
  overclock 255. Zaxnes ends it at the game's wait (`idle_loop` `$C1E5`-`$C1E8`).
- **Smooth scrolling** (component `smooth_scroll`): `wide_smooth` at the wait for the NMI (`$C1DC`,
  in place of `LDA #$00 / STA $6007`), the frame's work done: the player's pixel less the screen's
  offset (`$2A:$2B` - 128, `$2C:$2D` - 112), x and y in whole pixels (status 5: the game moves a
  pixel a frame, there is no fraction). Only in the field (`$1F` not `$FF`, `$8E` 0, a map loaded:
  `$31` not 0); the battles, the menus' screen, the title and the name entry report nothing
  (status 0).
- **Invincible** (component `invincible`), every path by which a party member's hit points go
  down:
  - the battles' damage (bank 4 `$AF31`, `LDA $B0` / `LDA $B1` made `LDA #$00`): the subtraction
    takes 0; its message still says the damage (`$AEFF` is the only way to it, through `$AF9B`);
  - an enemy's Defeat and Sacrifice (bank 4 `$AD63`, `wide_defeat` in place of `JSR $AF55`): the
    member resists, the game's own message of a resisted Defeat (`$40`, as at `$AD5A`), for an
    enemy's Sacrifice too (`$AD69` goes to the same `$AD63`): the battle then says the Defeat
    was resisted;
  - the member's own Sacrifice (bank 4 `$A394`, `RTS` in place of `LDA #$27`): the enemies are
    hit, the caster lives;
  - the field (bank 6 `$A1C7`, `RTS` in place of `STA $0C`): the only routine that takes hit
    points outside the battles (its two callers `$A102` the poison, `$A19E` the swamps and damage
    floors); the sound and the flash stay.
- **Level select** (component `level_select`): `wide_level` at the field loop's A test (`$C707`, in
  place of `LDA $2F / LSR A`, the carry and A as they leave them). Select newly pressed in the
  field (the buttons of the loop's last look kept; after a gap of 24 frames or more, a menu or a
  battle in between, Select counts only as held), the next of the 7 save points through the
  game's own Return spell: the save point `$48` set to it for the spell's test and destination
  (`$D2E7` X 2: refused in the caves and towers, on maps 0, `$17`, `$18`; the ship moved to it as
  the spell does), then put back; the spell's sound and warp (`$D88F`), then the field loop as
  after the spell's menu (`$C712`: `$35` 0, `$C700`). The story's flags and the save point are not
  changed: a place reached early is as the game has it then.
- **Not here, for this game** (with the code that says so):
  - the player's attacks limited to 4:3 (A4): there are none on the map; the fights are on their
    own screen;
  - edge spawns (A5): no generators; the people come from the map's list, the fights at random;
  - the reserve and slotless sleepers (A6): every person has its record from the map's start, and
    the margins' people take none of the game's 13 sprite groups (they skip `$DDCB` and are drawn
    on the extension's second page), so the people of the 4:3 screen keep all of them.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the people of the towns, castles and shrines drawn in the margins |
| `margin_freeze` | 5 | on | the people past the game's band stand still until they come into it |
| `margin_freeze_tint` | 6 | on | the still people of the margins drawn grey |
| `invincible` | 1 | off | no hit points lost: the battles' damage, Defeat, Sacrifice, the poison, the swamps, the floors |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the player's pixel less the screen's offset reported at the wait for the NMI, x and y |
| `level_select` | 4 | off | in the field, Select: the next of the 7 save points, by the game's Return spell |

With `margin_enemies` off, its hooks are not in the ROM at all, and with every option off the RAM
and PRG-RAM are the original's byte for byte (5, Parity).

## 5. Checks

- **The decoder's model** against the nametables (a Python copy of it, `probes/model.py`, every
  tile of the screen's 32 columns and 30 rows, tile and palette): Midenhall's throne room (map 2)
  960 of 960; the overworld at Cannock 960 of 960; Cannock castle (map 6) 960 of 960 on two frames;
  the cave to Hamlin (map `$2B`, type 2, the player under roof 1, the rest dark) 960 of 960; a
  tower (map `$58`, type 3) 960 of 960. The overworld's run scan checked over all 65536 blocks:
  from the row's start or from its end the same (every row's runs make 256). Pictures at margin
  128: the margins go on from the centre (deserts, forests, mountains, shores; the castles' walls
  and floors; the border outside the maps; the cave's dark), the menus and windows over the
  centre only, the battles with empty margins.
- **The state the decoder reads**: Tantegel's door at (10, 4) in the left margin, drawn as a door;
  with the doors list's first entry set to it (`$052A`/`$052B`, as an opened door is recorded),
  drawn as the floor (block 0), as the game draws an opened door.
- **The people** (M = 128): in Cannock castle, people walking into both margins; two people put by
  the probe at blocks +9 and +14 of the player (`PIN` of `$0554`/`$055C`): drawn at picture x 400
  and 480 (screen x 272 and 352, high byte 1), on the player's row; in Tantegel at blocks -10 and
  -14: at picture x 96 and 32 (screen x -32 and -96, high byte `$FF`); a person at screen x 252
  drawn whole across the right edge (the game's left half, the page's right half). The command
  menu opened: the margins' people stay, the game's person under the window hidden by the game.
  The centre with the people on and off (`no_slowdown` on both) the same, pixel for pixel, on 100
  pictures over 200 frames walking in Cannock; the RAM the same but the stack's return addresses
  (`$1F4`-`$1F6`), the PRG-RAM the same.
- **Parity** (every option off, `OPTS=0`, against the ROM without the pack, `PATCH=0 OPTS=0`,
  20000 frames from power-on through the title, the name entry, the prologue and the King's speech
  to walking in Midenhall's throne room with Select pressed, `probes/press_par.txt`): RAM
  (`$0000`-`$07FF`, the stack page included) and PRG-RAM the same byte for byte at frames 2000,
  6000, 12000, 16000 and 20000, at margin 0 and at margin 128; again with this build, every 1000
  frames from 1000 to 20000, margins 0 and 128 (`probes/par2.ps1`).
- **Lag and the CPU time** (`margin_enemies` on, `no_slowdown` off, `OPTS=1`, from power-on with
  `probes/press_par.txt`, against the ROM without the pack): the frames whose end finds the game
  outside its wait (`$00` not 1 at the frame's end, `probes/busy00.ps1`; by the PC,
  `probes/busy.ps1`, the hack's own loop counted as the wait) the original's 298 of 9000, the
  same frames, at margins 0, 128 and 248; RAM (the stack page aside) and PRG-RAM the same byte
  for byte every 1000 frames from 1000 to 9000 at the three margins. From frame 9279 the game
  walks in a crowded room whose people loop takes 20000 cycles of the original's frame, its wait
  reached at 28200 to 28800 of the 29780 (line 227 to 232): the hooks' cycles of the people met
  after line 240 cannot be paid in that frame (Zaxnes grants the lines at line 240 only), the
  hack has a lag frame every second frame there and the RAM differs from frame 10000 on, at the
  three margins (12000 frames: 161 to 165 frames differ). The walker's counts against the
  measured cycles: the NMI from `$C0C3` to `$C0C6` 1026 cycles more than the original's with the
  accounting's first build (9 lines, its payment then made in the NMI), to the cycle; this
  build's 228 (2 lines); the Japanese NMI's 342 (3 lines) from `$C09C` to `$C09F`; the wait's
  arrival (`$C1DC`) and the people loop's places are the original's plus the cycles counted,
  frame by frame. The Japanese build (`OPTS=1`,
  `probes/press_jp_par.txt`): the original's 38 lag frames of 9000 by `$00`, the same frames, at
  margins 0, 128 and 248; RAM and PRG-RAM the same at every 1000 frames from 1000 to 20000 but
  one byte of the sound's work at frame 9000 (`$F4`, `$AE` against `$AF`: its sound runs in the
  APU's IRQ, which the overclock's stall can let finish earlier, so the NMI cuts it elsewhere;
  the next shot the same again). By the PC its sound IRQ, cut by the frame's end in the
  original, counts as lag there (231 frames against the hack's 111): the main loop waits in both.
  With the core's controller fix the command menu never opens by itself (Tantegel, margin 248,
  the people on, with and without `no_slowdown`, 1200 frames, `$35` watched every frame: 0
  frames open; the same in the Japanese build's Cannock).
- **Smooth scrolling**: on the overworld walking right, the camera reported against the PPU's
  playfield on each of the 16 frames it moved, a constant offset (-128); in Tantegel walking up
  and down, the reported y against the scroll `$06` a constant 192 (mod 240) on every frame. The
  title and the name entry (`$31` 0, frames 1 to 1100 from power-on): nothing reported on any
  frame.
- **Invincible**: a battle from the overworld by Cannock (three Big Slugs), 4000 frames with A
  pressed: without the option the hit points `$063B` 28 down to 0 by frame 2000, then the death's
  return to Midenhall; with it 28 throughout, a slug dying. Sacrifice forced (the attack `$06E1`
  set to `$16` at `$A944` by the probe): without the option the status `$062D` `$84` to `$04` and
  the hit points to 0; with it 28 and `$84`. The poison (`$062D` `$A4`, the step count `$05FB` 3):
  one step, 28 to 27 without the option, 28 with it. The hero's own Sacrifice (the command's
  action forced to spell `$0C` at bank 4 `$A136`, its magic points set to 255): without the
  option the enemies die (`$98` `$FD`) and the hero (`$063B` 0, back to Midenhall); with it the
  enemies die and the hero keeps 28. A Defeat that lands (the enemy's action `$15` at `$A944`, the
  1-in-8 test's random number 0 at `$B00C`, called from `$AD53`): without the option the hero
  dies, with it every Defeat of the fight resisted (three in 200 frames), 28 kept. A damage floor (the floor's kind
  forced to `$80` at bank 6 `$A123`, 15 points a step): without the option 28, 13, 0; with it 28.
- **Level select**: from the overworld by Cannock, eight presses: Tantegel (`$3A`, `$2E`),
  Osterfair (`$D6`, `$8E`), Beran (`$23`, `$C0`), Rhone's shrine (`$8A`, `$9B`), Hamlin (`$7D`,
  `$56`), Midenhall (`$D6`, `$3C`), Cannock (`$A0`, `$11`), Tantegel; `$48` kept 0 each time, the
  ship's place moved as the spell moves it. In the cave to Hamlin: refused, nothing moves. Select
  held from frame 30 to 250 with the command menu opened at 20 and closed at 80: no warp.
- **Still people** (margin 128, `margin_freeze` on): in Tantegel over 900 frames standing, the
  11 people past the band all keep their place (4 of them walk without the option), the one in
  the band walks; in Cannock over 300 frames the 14 past the band still, the people of the right
  margin drawn grey with the tint and in colour without it; walking right 100 frames, the two
  people of the right margin come into the band and walk again (x 320 to 237 then 256). With the
  option on at margin 0 nothing is still (Tantegel, 900 frames: the same 4 people walk as without it).
  The prologue and King Midenhall's walk to the stairs with the option on (margin 128, `OPTS=21`,
  power-on and `probes/press_par.txt`, 9000 frames): the scripted walks end (`$38` `$84` at
  frames 4800-4900, `$82` at 6400, `$81` at 7100, `$85` at 8100, each back below `$80`), `$38`,
  `$31`, the player's place `$2A`-`$2D` and the frame counter `$03` every 100 frames the same as
  with the option off. Before the fix the soldier of the prologue (person `$84`, at `$0574`,
  y +144, below the band) stood still and `$38` stayed `$84`.
- **States**: a state made without the pack (Midenhall's throne room) loaded with it: the game goes
  on, the level select and the people work.
- **Not checked (untested)**: the people of the later towns, shrines and Hargon's castle (the same
  people code); the ship (no state with the ship); the shoals, the watergate and Malroth's
  places on the overworld (the decoder follows their code; not seen in pictures); a still
  person whose script must walk it off the screen (it waits at the band's edge while the
  option is on); the swamps (the same field routine as the floors and the poison). The cycle
  walker counts an indexed read without a page crossing: the pictures' reads (`LDA ($12),Y`, Y 0
  to 7) would take a cycle more where a picture crosses a page (not met in the checks above).
  The crowded room from frame 9279 (5, Lag) lags with the people on and `no_slowdown` off: an
  exact count there needs Zaxnes to grant the lines at the write (the stall at once), not at line
  240.

## 6. Other builds

- *Dragon Quest II - Akuryou no Kamigami (Japan)* (data CRC `48349B0B`, the Hackset's `[!!]`):
  its own pack (`tools/build.py`, `-D JAPAN`, `dragonquest2-japan-widescreen.zxpk`), the same
  options. UNROM, 128 KiB, the fixed bank 7 at `$C000`, the bank switch `$C2D0` (`$05F6`), no
  PRG-RAM; the same engine, its code moved. Each place was found from the USA's by its
  instruction run (opcodes, immediates, branches and the zero page kept, the absolute operands
  masked, the run found once in the ROM; `probes/findseq.py`, `probes/mapjp.py`) and read there:
  - the reset `$C4BB` (SEI, then CLD and the polls at `$C4BC`: `wide_boot` 14 cycles more, a NOP
    and a BIT of the zero page in place of the MMC1 reset);
  - the NMI (`$C000`) has no bank work and no sound: the sound runs in the APU frame IRQ (`$C49D`,
    bank 3 `$8000`); the people's frame settings go at the NMI's end (`$C09C`, in place of
    `PLA / TAX / PLA`, every NMI, the busy one too), no_slowdown at the IRQ's sound bank switch
    (`$C4A7`, `LDA #$03 / JSR $C2D5`; the frame settings then leave the overclock to it); the
    wait at `$C0E3` (`LDA #$01 / STA $00`, smooth scrolling), its loop `$C0E7` (`idle_loop`,
    `wide_wait`);
  - the people: their moves `$D724`, their loop's x test `$D94D` (29 bytes, written with JMPs), its
    y test `+$11` (-17 to 238), their drawing `$D9A0`, the sprite group `$DB7D`, the next person
    `$D9AD`, the picture `$DB45` (its attribute from the table, no follower's case), bank 3 `$FE9A`,
    the moves' next person `$D932`; the sprite page's clear `$C372`;
  - the field loop's A test `$C580`, the Return's test `$D0DF` (bank 5 `$BEDC`), the sound `$C46C`,
    the warp `$D68F`, the field loop `$C579`;
  - the battles' damage bank 4 `$AED6`, Defeat `$AD08` (its resisted message `$9C8C`), the own
    Sacrifice `$A339`, the field's loss bank 6 `$AF3F`.

  The decoder's Japanese layout (`DRAGON_QUEST_2_JAPAN`): the overworld's rows at `$DD9B`
  (`$9CC0`, bank 3, the same runs), the shores `$DEA0`-`$DECF`, the block tables `$DC6F`; a town or
  dungeon is read from bank 2 at the pointer `$23:$24` (`$DFC8`, no PRG-RAM), a dungeon's block
  in bits 5-7 times 4 (`$DFE8`); the roofs are runs at `$25:$26` (`$E046`: a row's runs end with
  bit 7, each covers `(byte & mask) + 1` blocks, mask `$3F` in a town, `$0F` in a dungeon, the
  roof the bits above it).

  Checks: the decoder's model (`probes/model_jp.py`) against the nametables: Midenhall's throne
  room 888 of 960 (the rest the open window), the overworld 888 of 960 (the status window), six
  towns and castles 960 of 960 (one under a roof: map `$0F`, roof 1), the cave to Hamlin (map
  `$2B`, type 2, dark) and a tower (map `$58`, type 3) 960 of 960; pictures at margin 128 with
  the margins going on. Parity: every option off against the ROM without the pack, 20000 frames
  from power-on (`probes/press_jp_par.txt`: the title, the name entry, the prologue, then walking
  out of the throne room), RAM the same byte for byte at frames 2000 to 20000, margins 0 and 128.
  The people: Cannock, the centre with the people on and off the same RAM but the stack page
  (`$1E9`-`$1FC`); margin people drawn; still and grey as in the USA build (14 past the band
  still over 600 frames, walking right brings two into the band, they walk). Invincible: the
  battles' damage, the hero's own Sacrifice, a Defeat that lands, a damage floor, as the USA
  build (the hero dies or keeps 28). Level select: seven warps in turn, refused in the cave, `$48`
  kept. Smooth scrolling: 16 of 16 moving frames at -128 across. Lag: above.
- The Hackset's `zz_Dragon Warrior II [USA][GoodSet]` is the USA build with 128 bytes of the
  game's name after the PRG (its first 256 KiB are `8C5A784E`), not another build. Its
  translations and hacks are not builds of the game.

### A. `src/wide.s`

```asm
; Dragon Warrior II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the game's RAM and PRG-RAM, the extension's RAM). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dragonwarrior2.rs) builds the blocks around the screen from
; the game's own map data (the town or dungeon decoded in PRG-RAM at $7800, the overworld's runs
; in bank 3).
;
; The people of the maps (the game's NPCs, records of 8 bytes from $053C, 3-$16 the map's: the
; fights are random and on their own screen) move wherever they are (the fixed bank's people pass
; $D8CB, two of them each frame, on or off the screen); the pass draws those near the screen
; ($DB35-$DBB3: x on 16 bits from the player's, -7 to 255; then the window cover and the roof
; tests) in 13 sprite groups it lends in turn ($DDCB). Here (margin_enemies) the people past the
; screen's edges that are in a margin go through the game's row and roof tests in the hack's
; code, then are drawn on the extension's second sprite page ($3300, 64 sprites, their high bytes
; at $3400 + 4 n) from their own place and picture, so that the game's sprite groups, logic and
; RAM stay the original's. The halves of a person the game draws that are past the screen's edge
; go on that page too. Every cycle the hooks add is counted and paid with overclock lines in the
; same frame (below), so that the game's frames end where the original's do.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 2: the second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies (the people)
OPT_FREEZE      = $20           ; margin_freeze (the people past the screen still)
OPT_TINT        = $40           ; margin_freeze_tint (and drawn grey)
OPT_NO_SLOWDOWN = $04           ; no_slowdown
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites, OAM format
PAGE2_HI        = EXT + $400    ; + 4 n: the high byte of the x of its sprite n
PAGE2_GREY      = EXT + $401    ; + 4 n: bit 0, its sprite n drawn grey (asleep)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up, clear of the second page and of the report).
; Written by the NMI only:
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the people's margin (0: the game's screen alone)
WV_LV           = EXT + $202    ; a sprite in the left margin shows from this x low byte up
WV_LIMLO        = EXT + $203    ; the band's width: 2 M + 271 (a person from -M-15 to 255+M)
WV_LIMHI        = EXT + $204
WV_NT           = EXT + $206    ; the NMI's scratch
WV_FZ           = EXT + $207    ; 1: the people past the screen still (margin_freeze, people on)
WV_GREY         = EXT + $208    ; 1: and drawn grey (margin_freeze_tint)
; Written by the main code:
WV_INIT         = EXT + $210    ; $A5 once the second page is cleared
WV_N            = EXT + $211    ; the second page's sprites made this pass
WV_OLD          = EXT + $212    ; and the last pass's
WV_R            = EXT + $213    ; the sprites asked for this pass
WV_RL           = EXT + $214    ; and the last pass's
WV_K            = EXT + $215    ; the first one drawn when they are more than 64 (the rotation)
WV_XL           = EXT + $216    ; the person's x on 16 bits (screen pixels)
WV_XH           = EXT + $217
WV_Y            = EXT + $218    ; its top row's y
WV_HX           = EXT + $219    ; the sprite being placed: its x
WV_HH           = EXT + $21A    ; and its high byte
WV_SY           = EXT + $21B    ; its y
WV_K4           = EXT + $21C    ; the sprite's number in the picture (0-3)
WV_T0           = EXT + $21D
WV_T1           = EXT + $21E
WV_T2           = EXT + $21F
WV_PAD          = EXT + $220    ; the buttons held at the field's last look (the level select)
WV_SEEN         = EXT + $221    ; the frame count then
WV_TOWN         = EXT + $222    ; the level select's last save point
WV_SAVE         = EXT + $223    ; the game's own save point, kept
WV_OUT          = EXT + $224    ; the person being drawn is past the game's band (0 or 1)
WV_S0           = EXT + $225    ; the still test's scratch
WV_S1           = EXT + $226

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
NPC_X           = $053C         ; a person's block across, ,X (8 bytes a person)
NPC_Y           = $053D         ; down
NPC_SUB_X       = $053E         ; its pixel in the block across (0-15)
NPC_SUB_Y       = $053F         ; down
NPC_FLAGS       = $0540         ; its motion and facing
NPC_SPRITE      = $0541         ; its picture ($FF: nobody)
X_REL_LO        = $0E           ; at $DB7D: its x less the player's, plus 128 (screen pixels)
X_REL_HI        = $0F
Y_REL_LO        = $10           ; its y less the player's, plus $6F
MAP_TYPE        = $1F           ; 0 the overworld, 1 a town, 2-3 a dungeon, $FF the menus
PICTURE         = $12           ; the picture's pointer (bank 3), from $DD3F
PICTURE_ID      = $6D           ; the person's picture number, from $DD3F
FRAMES          = $03           ; the NMI's count
JOYPAD          = $2F           ; the buttons held (A bit 0 ... Right bit 7), $C476
IN_SELECT       = $04
MENU_OPEN       = $35
IN_BATTLE       = $8E
SAVE_POINT      = $48           ; the last save point (the Return spell's destination)
SAVE_POINTS     = 7             ; Midenhall, Cannock, Tantegel, Osterfair, Beran, Rhone, Hamlin
PLAYER_X_PX     = $2A           ; the player's place in pixels, across ($2B high) and down
PLAYER_Y_PX     = $2C

SND_RETURN      = $95
.ifdef JAPAN
; Dragon Quest II (Japan): UNROM, 8 banks, the fixed one 7 at $C000; the same engine, moved (the
; places found by their instruction runs, the operands masked: tools/build.py).
PICTURE_PTR     = $DB45         ; Y the person: $12/$13 its picture
LOAD_BANK3      = $FE9A
NPC_GROUP       = $DB7D         ; the next of the 13 sprite groups (X its OAM offset)
NPC_NEXT        = $D9AD         ; the people loop's next person (X the person)
BANK_SWITCH     = $C2D5         ; A the bank (the IRQ's own, without its record)
RETURN_TEST     = $D0DF         ; X 2: CLC, ($0C) the Return's warp, where the Return works
WARP            = $D68F         ; the warp to ($0C) (the spell's end), A the facing
PLAY_SOUND      = $C46C
FIELD_LOOP      = $C579
NPC_MOVED       = $D932         ; the moves' next person (X the person)
DEFEAT_MESSAGE  = $9C8C         ; bank 4: the battle message A
Y_BAND          = $80           ; the people's y band test: + $6F + $11 (-17 to 238)
Y_TEST          = $11
WAIT_LOOP       = $C0E7         ; the wait for the NMI's loop
PASS_RETURN     = $D6E2         ; the people pass's call of the page clear ($D6E0), returning
BANK_REC        = $C2D0         ; A the bank, recorded ($05F6, X at $43)
.else
PICTURE_PTR     = $DD3F         ; Y the person: $12/$13 its picture, $6D its number
PARTY_ATTR      = $DD75         ; a follower's sprite attribute (carry set: A)
LOAD_BANK3      = $F775
NPC_GROUP       = $DDCB         ; the next of the 13 sprite groups (X its OAM offset)
NPC_NEXT        = $DB9E         ; the people loop's next person (X the person)
NMI_PART        = $C60B         ; the NMI's MMC1 refresh
BANK_SWITCH     = $C3D8         ; A the bank (the NMI's own, without its record)
RETURN_TEST     = $D2E7         ; X 2: CLC, ($0C) the Return's warp, where the Return works
WARP            = $D88F         ; the warp to ($0C) (the spell's end), A the facing
PLAY_SOUND      = $C561
FIELD_LOOP      = $C700
NPC_MOVED       = $DB29         ; the moves' next person (X the person)
DEFEAT_MESSAGE  = $9CE5         ; bank 4: the battle message A
Y_BAND          = $7C           ; the people's y band test: + $6F + $0D (-13 to 242)
Y_TEST          = $0D
WAIT_LOOP       = $C1E5         ; the wait for the NMI's loop
PASS_RETURN     = $D8E2         ; the people pass's call of the page clear ($D8E0), returning
BANK_REC        = $FFBB         ; A the bank, recorded ($05F6, X at $43)
.endif
MAP_NUMBER      = $31

; The cycles of each hook's paths (tools/cycles.py writes them).
.ifdef JAPAN
.include "costs_jp.inc"
.else
.include "costs_us.inc"
.endif

; ---------------------------------------------------------------------------------------------
; The CPU time (margin_enemies). Every hook counts the cycles it adds to the game's frame: the
; ADD of each path is the path's own cycles (its ADD's 22 included) less the cycles of the game's
; instructions it replaces on that path, worked out on the assembled code (tools/cycles.py:
; every instruction, the branches' page crossings, the extension's RAM reads). They are owed in
; WV_CL:WV_CH; pay16 adds them to the remainder WV_REM and turns each 114 cycles into a line of
; overclock written to $3006 at once (no_slowdown off), so that the main loop is paid in the
; frame the cost was taken, before the picture's end (line 240, where Zaxnes arms it), at the
; people loop's end ($DBB6) and in the NMI. A line's own loop (PAY_STEP cycles) is counted in it.
; At an NMI that finds the main loop at its wait ($00 not negative: the frame ended in time),
; the game and the hack are again at the same point and the remainder starts again from half a
; line (PAY_BIAS: the hack within 57 cycles of the original either way); at a busy NMI ($00
; negative) the remainder carries on. With no_slowdown on (WV_PAYS 0) nothing is written: its
; 255 lines cover all of it.
WV_REM          = EXT + $228    ; 16 bits ($228, $229): the cycles owed past the lines granted
WV_LINES        = EXT + $22A    ; the lines granted this frame
WV_PAYS         = EXT + $22B    ; 1: write them (no_slowdown off)
WV_CL           = EXT + $22C    ; the cost taken since the last payment, 16 bits
WV_CH           = EXT + $22D
WV_T9           = EXT + $22E
WV_T8           = EXT + $22F
WV_SAVE12       = EXT + $230    ; the game's $12, $13 (and $6D) kept around a person's drawing
WV_SAVE13       = EXT + $231
WV_SAVE6D       = EXT + $232
WV_BANK         = EXT + $233    ; the game's recorded bank ($05F6) kept
WV_S43          = EXT + $234    ; and its bank switch's X ($43)
WV_BX           = EXT + $235    ; a roof's block, across and down
WV_BY           = EXT + $236
WV_END          = EXT + $237    ; the roof runs' end
WV_MASK         = EXT + $238
WV_VEC          = EXT + $239    ; the PRG-RAM read's stub (2 bytes)
WV_PL           = EXT + $23B    ; the town map's offset, 16 bits
WV_PH           = EXT + $23C
WV_MC           = EXT + $23D    ; the multiplicand
WV_MB           = EXT + $23E    ; the multiplier
WV_FRM          = EXT + $240    ; the NMIs counted (the frame of the lines)
WV_LF           = EXT + $241    ; the frame WV_LINES is of
WV_NL           = EXT + $242    ; the NMI's own lines this frame
WV_NA           = EXT + $243    ; the NMI's own temporaries
WV_NB           = EXT + $244
WV_NC           = EXT + $245
WV_GF           = EXT + $246    ; the frame a grant began in
WV_Q            = EXT + $247    ; the frame a payment began in
GRANT_LINES     = EXT + $500    ; 256 bytes: floor(h x 256 / 114), at most 255 (page2_init)

PAY_BIAS        = 57
PAY_STEP        = 55            ; the cycles of one line's turn of pay16
BANK_RECORD     = $05F6
BANK_X          = $43
PLAYER_ROOF     = $1D
ROOFS           = $25           ; the roofs' pointer (Japan) / their presence (USA)
WIDTH           = $21
HEIGHT          = $22
MOVING_SCRIPT   = $38           ; bit 7: a scripted walk runs (the game waits for it)

.macro ADD n
    LDA      WV_CL
    CLC
    ADC      #<(n)
    STA      WV_CL
    LDA      WV_CH
    ADC      #>(n)
    STA      WV_CH
.endmacro

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFD7): the game's SEI and its MMC1 reset
; (INC $FFDE), the margin asked for, the most the decoder fills (the extension gives the host's
; when it is less), then the game's start. The game waits for the PPU at once ($C5AF: CLD, then
; $2002 polled every 7 cycles); this path takes 14 cycles more than the game's (the load and
; store 6, four NOPs 8), two polls exactly: the wait ends on the same cycle and the game runs as
; without the hack from there. Nothing of the widescreen runs after this: the people's code and
; the NMI's settings are the component margin_enemies'.
.ifdef JAPAN
; The Japanese build: the vector at $FFFC points here instead of $C4BB (SEI, then CLD and the
; same $2002 polls at $C4BC); the load and store 6, a NOP 2, a BIT of the zero page 3 and the
; JMP 3: 14 cycles, two polls.
RESET_GO        = $C4BC

wide_boot:
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_GO
.else
RESET_GO        = $C5AF
MMC1_RESET      = $FFDE

wide_boot:
    SEI
    INC      MMC1_RESET
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    NOP
    NOP
    NOP
    JMP      RESET_GO
.endif

; pay16: the cost owed (WV_CL:WV_CH, PAY_COST of this routine in it) paid at once, to the cycle:
; L = (cost + 113) / 114 lines added (written to $3006, no_slowdown off), and the lines' cycles
; past the cost (113 less the division's remainder, 0 to 113) spent here in a sled of NOPs (an
; odd count ending with a BIT of the zero page; 1 cycle, which no instruction takes, as a line
; more and 115), so that the hack takes exactly the lines' cycles. The division in 16 steps of
; the same cycles; every way through the same cycles but the sled's. A and the flags not kept, X
; and Y kept.
pay16:
    TXA
    PHA
    LDA      WV_CL                  ; + 113
    CLC
    ADC      #113
    STA      WV_CL
    LDA      WV_CH
    ADC      #$00
    STA      WV_CH
    LDA      #$00                   ; the remainder
    LDX      #16
@div:
    ASL      WV_CL
    ROL      WV_CH
    ROL
    BCS      @big
    CMP      #114
    BCC      @small
    SBC      #114
    INC      WV_CL
    JMP      @step
@big:
    SBC      #114
    INC      WV_CL
    BIT      $00
    JMP      @step
@small:
    NOP
    NOP
    BIT      $00
    JMP      @step
@step:
    DEX
    BNE      @div
    EOR      #$FF                   ; the cycles to spend: 113 - the remainder
    SEC
    ADC      #113
    CMP      #$01
    BNE      @spend
    LDA      #115                   ; 1 cycle: a line more
    INC      WV_CL
    JMP      @lines
@spend:
    NOP
    NOP
    BIT      $00
    BIT      $00
@lines:
    STA      WV_REM
@frame:
    LDA      WV_FRM                 ; the lines of this frame: 0 at its first payment
    STA      WV_Q
    CMP      WV_LF
    BEQ      @same
    STA      WV_LF
    LDA      #$00
    STA      WV_LINES
    JMP      @sum
@same:
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
@sum:
    LDA      WV_LINES               ; + the lines (at most 255 in all)
    CLC
    ADC      WV_CL
    BCS      @full
    LDX      WV_CH
    BNE      @full2
    JMP      @count
@full:
    NOP
    NOP
    NOP
@full2:
    LDA      #$FF
@count:
    STA      WV_LINES
    CLC                             ; and the NMI's
    ADC      WV_NL
    BCC      @put
    LDA      #$FF
    JMP      @write
@put:
    NOP
    NOP
@write:
    LDX      WV_PAYS
    BEQ      @nopay
    STA      WIDE_OVERCLOCK
    JMP      @check
@nopay:
    NOP
    NOP
    NOP
@check:
    LDA      WV_FRM                 ; an NMI since: this frame's lines again
    CMP      WV_Q
    BNE      @frame
    LDA      #$00
    STA      WV_CL
    STA      WV_CH
@sled:
    LDA      WV_REM                  ; the sled: an even count's NOPs, an odd count's NOPs + BIT
    LSR
    BCS      @odd
    EOR      #$FF                   ; even: sled_even + 57 - n / 2
    SEC
    ADC      #57
    CLC
    ADC      #<sled_even
    STA      WV_VEC
    LDA      #>sled_even
    ADC      #$00
    STA      WV_VEC + 1
    NOP
    JMP      @go
@odd:
    SEC                             ; odd: sled_odd + 57 - (n - 1) / 2 (the BIT 3 cycles of them)
    SBC      #$01
    EOR      #$FF
    SEC
    ADC      #56
    CLC
    ADC      #<sled_odd
    STA      WV_VEC
    LDA      #>sled_odd
    ADC      #$00
    STA      WV_VEC + 1
@go:
    JSR      @jump
    PLA
    TAX
    RTS
@jump:
    JMP      (WV_VEC)

sled_even:
    .res     57, $EA
    RTS
sled_odd:
    .res     56, $EA
    BIT      $00
    RTS
.if (NMI_SLED_N .mod 2) = 0
NMI_SLED        = sled_even + 57 - NMI_SLED_N / 2
.else
NMI_SLED        = sled_odd + 56 - (NMI_SLED_N - 3) / 2
.endif

; The NMI's settings of the frame (every NMI; the USA's at $C0C3 in place of JSR $C60B, the
; Japanese build's at the NMI's end $C09C): the payment's start (above), the margin again, the
; people's margin and their band, the still people's flags, the second sprite page's mode
; ($5007 bit 2, once the page is cleared). Its cycles the same on every path.
nmi_body:
    INC      WV_FRM                 ; a new frame for the lines
    LDA      WIDE_OPTIONS           ; WV_PAYS: no_slowdown off
    AND      #OPT_NO_SLOWDOWN
    CMP      #$01
    LDA      #$00
    ROL
    EOR      #$01
    STA      WV_PAYS
    LDA      WIDE_HOST              ; the margin (the host offers at most 248)
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    STA      WV_MO
    CMP      #$01                   ; still people (bit 5) and grey (bit 6), with a margin
    LDA      #$00
    ROL
    STA      WV_NA
    LDA      WIDE_OPTIONS
    LSR
    LSR
    LSR
    LSR
    LSR
    AND      WV_NA
    STA      WV_FZ
    LDA      WIDE_OPTIONS
    LSR
    LSR
    LSR
    LSR
    LSR
    LSR
    AND      WV_FZ
    STA      WV_GREY
    LDA      WV_M                   ; a sprite of the left margin: from x 256 - M - 7
    CLC
    ADC      #$07
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LV
    LDA      WV_M                   ; the band: 2 M + 271 wide
    ASL
    STA      WV_NA
    LDA      #$00
    ADC      #$01
    STA      WV_LIMHI
    LDA      WV_NA
    CLC
    ADC      #$0F
    STA      WV_LIMLO
    LDA      WV_LIMHI
    ADC      #$00
    STA      WV_LIMHI
    LDX      WV_INIT                ; the second page on once it is cleared
    CPX      #$A5
    LDA      #$00
    BNE      @notyet
    LDA      #$04
    BNE      @mode
@notyet:
    NOP
    NOP
@mode:
    STA      WIDE_MODE
    LDA      #NMI_LINES             ; the NMI's own cycles: its lines, the rest spent (the main
    STA      WV_NL                  ; loop's count and lines left as they are)
    LDX      WV_PAYS
    BEQ      @nopay
    STA      WIDE_OVERCLOCK
    JMP      @sled
@nopay:
    NOP
    NOP
    NOP
@sled:
    JSR      NMI_SLED
    RTS

.ifdef JAPAN
; The Japanese NMI's end ($C09C, in place of PLA / TAX / PLA, every NMI): the settings, then the
; game's two pulls (X, then its Y into A for the TAY that follows).
wide_nmi:
    JSR      nmi_body
    PLA
    STA      WV_NA
    PLA
    STA      WV_NB
    PLA
    TAX
    PLA
    STA      WV_NC
    LDA      WV_NB
    PHA
    LDA      WV_NA
    PHA
    LDA      WV_NC
    RTS
.else
wide_nmi:
    JSR      nmi_body
    JMP      NMI_PART
.endif

; No slowdown (the component no_slowdown): the overclock 255 (the USA's NMI bank switch to the
; sound $C0C6, in place of LDA #$03 / JSR $C3D8; the Japanese build's IRQ, $C4A7, in place of
; LDA #$03 / JSR $C2D5).
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$03
    JMP      BANK_SWITCH

; The second page cleared once (y 247 everywhere, high bytes and flags 0), then on; the grant's
; table made (floor(h x 256 / 114), at most 255: 256 = 2 x 114 + 28 a step), in the extension's
; RAM (the zone's own bytes are code only: a read there is the PPU's).
page2_init:
    LDX      #$00
@clear:
    LDA      #$F7
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    INX
    BNE      @clear
    STA      WV_T8                  ; A, X 0
    TAY
@fill:
    TYA
    STA      GRANT_LINES,X
    LDA      WV_T8
    CLC
    ADC      #28
    CMP      #114
    BCC      @under
    SBC      #114
    JMP      @rest
@under:
    NOP
    NOP
@rest:
    STA      WV_T8
    TYA
    ADC      #$02
    BCC      @room
    LDA      #$FF
    JMP      @next
@room:
    NOP
    NOP
@next:
    TAY
    INX
    BNE      @fill
    LDA      #$A5
    STA      WV_INIT
    ADD      C_INIT
    RTS

; The game's sprite page cleared ($C468, in place of LDX #$00 / LDA #$F0: the people pass's
; start, a change of map, a battle, the menus' screen): the second page's sprites of the last
; pass hidden too (16 cycles each, counted), the page started again; the rotation when they were
; more than the page holds. X and A as the game's two instructions.
wide_pass:
    TSX                             ; the people pass's own call ($D8E0 / $D6E0) with the
    LDA      $0104,X                ; people's margin 0 (a second pass in a frame: wide_paid
    EOR      #>PASS_RETURN          ; puts it at 0 till the NMI; or no margin): the page kept
    STA      WV_T0                  ; as the frame's first pass left it, nothing drawn again
    LDA      $0103,X
    EOR      #<PASS_RETURN
    ORA      WV_T0
    ORA      WV_MO
    BNE      @pass
    ADD      C_PASS_SKIP
    LDX      #$00
    LDA      #$F0
    RTS
@pass:
    LDA      WV_INIT
    CMP      #$A5
    BEQ      @inited
    LDA      #$00
    STA      WV_T0
    ADD      C_PASS_NEW
    JMP      @counts
@inited:
    LDA      WV_OLD
    CMP      WV_N
    BCS      @old
    LDA      WV_N
    JMP      @n
@old:
    NOP
    NOP
    NOP
@n:
    STA      WV_T0
    ASL
    ASL
    BEQ      @zero
    TAX
    LDA      #$F7
@hide:
    DEX
    DEX
    DEX
    DEX
    STA      PAGE2,X
    BNE      @hide
    JMP      @counted
@zero:
    NOP
    BIT      $00
@counted:
    LDA      #$00                   ; 16 cycles a sprite hidden
    STA      WV_T1
    LDA      WV_T0
    ASL
    ROL      WV_T1
    ASL
    ROL      WV_T1
    ASL
    ROL      WV_T1
    ASL
    ROL      WV_T1
    CLC
    ADC      WV_CL
    STA      WV_CL
    LDA      WV_T1
    ADC      WV_CH
    STA      WV_CH
    ADD      C_PASS
@counts:
    LDA      WV_N
    STA      WV_OLD
    LDA      WV_R                   ; the sprites asked for last pass: more than 64, the first
    STA      WV_RL                  ; drawn moves on by 16 (4 people)
    CMP      #65
    BCS      @rot
    LDA      #$00
    STA      WV_K
    JMP      @start
@rot:
    LDA      WV_K
    CLC
    ADC      #16
    CMP      WV_RL
    BCC      @keep
    SBC      WV_RL
    JMP      @set
@keep:
    NOP
    NOP
    NOP
@set:
    STA      WV_K
    ADD      C_PASS_ROT
@start:
    LDA      #$00
    STA      WV_N
    STA      WV_R
    LDX      #$00
    LDA      #$F0
    RTS

; The people loop's test of a person's x (the USA's $DB41, the Japanese $D94D, in place of the
; game's test, its x less the player's plus 128 at $0F:$0E, X the person): $0E + 7 as the game
; leaves it; the game's band (-7 to 255): Z set, the game's tests and drawing go on. Past it, with
; the people's margin M, a person in the margins (-M-15 to 255+M) goes through the game's own
; row and roof tests here (margin_person) and is drawn on the second page; Z clear: the loop's
; next person, as the game. X and Y kept.
wide_band:
    LDA      X_REL_LO
    CLC
    ADC      #$07
    STA      X_REL_LO
    LDA      X_REL_HI
    ADC      #$00
    STA      WV_T1
    BEQ      @in0
    CMP      #$01
    BNE      @far
    LDA      X_REL_LO
    CMP      #$07
    BCC      @in1
    ADD      C_BAND_NEAR
    JMP      @past
@far:
    ADD      C_BAND_FAR
    JMP      @past
@in0:
    ADD      C_BAND_IN0
    LDA      #$00
    RTS
@in1:
    ADD      C_BAND_IN1
    LDA      #$00
    RTS
@past:
    LDA      WV_MO
    BNE      @wide
    ADD      C_BAND_M0
    LDA      #$01
    RTS
@wide:
    CLC                             ; x + 7 + M + 8 below 2 M + 271
    ADC      X_REL_LO
    STA      WV_T0
    LDA      WV_T1
    ADC      #$00
    STA      WV_T2
    LDA      WV_T0
    CLC
    ADC      #$08
    STA      WV_T0
    LDA      WV_T2
    ADC      #$00
    STA      WV_T2
    LDA      WV_T0
    CMP      WV_LIMLO
    LDA      WV_T2
    SBC      WV_LIMHI
    BCC      @margin
    ADD      C_BAND_OUT
    LDA      #$01
    RTS
@margin:
    JSR      margin_person
    ADD      C_BAND_MARGIN
    LDA      #$01
    RTS

; A person in a margin (X): the game's row test ($DB58, $DC65: its y less the player's plus $6F,
; drawn from -13 to 242; the Japanese -17 to 238) and roof test ($E218: its block's roof the
; player's, $1D), as the game's but here (counted, the game's RAM untouched); then its sprites
; on the second page (people_sprites, from its x and y). The game's window test leaves it alone:
; the windows cover the screen's blocks only. X kept.
margin_person:
    LDA      NPC_Y,X                ; block y 16 + pixel - the player's + $6F
    STA      WV_S1
    LDA      #$00
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    ORA      NPC_SUB_Y,X
    SEC
    SBC      PLAYER_Y_PX
    STA      WV_S0
    LDA      WV_S1
    SBC      PLAYER_Y_PX + 1
    STA      WV_S1
    LDA      WV_S0
    CLC
    ADC      #$6F
    STA      WV_Y
    LDA      WV_S1
    ADC      #$00
    STA      WV_S1
    LDA      WV_Y                   ; the row: + $0D (+ $11), high byte 0
    CLC
    ADC      #Y_TEST
    LDA      WV_S1
    ADC      #$00
    BEQ      @row
    ADD      C_MP_ROW
    RTS
@row:
    JSR      person_roof
    CMP      PLAYER_ROOF
    BEQ      @roof
    ADD      C_MP_ROOF
    RTS
@roof:
    LDA      X_REL_LO               ; its x: the game's $0F:$0E before its + 7
    SEC
    SBC      #$07
    STA      WV_XL
    LDA      X_REL_HI
    STA      WV_XH
    LDA      #$01
    STA      WV_OUT
    TXA
    PHA
    TAY
    JSR      people_sprites
    PLA
    TAX
    ADD      C_MP_DRAW
    RTS

; The roof of person X's block (the game's $E218: the block halved in a dungeon; 0 without
; roofs, $25 | $26 0, or past the map's width $21 or height $22). A the roof; X kept.
    .res     3, $EA ; pad
person_roof:
    LDA      NPC_X,X
    STA      WV_BX
    LDA      NPC_Y,X
    STA      WV_BY
    LDA      MAP_TYPE
    CMP      #$02
    BCC      @whole
    LSR      WV_BX
    LSR      WV_BY
    JMP      @half
@whole:
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
@half:
    LDA      ROOFS
    ORA      ROOFS + 1
    BEQ      @none
    LDA      WIDTH
    CMP      WV_BX
    BCC      @outw
    LDA      HEIGHT
    CMP      WV_BY
    BCC      @outh
.ifdef JAPAN
    JMP      roof_runs
.else
    JMP      roof_map
.endif
@none:
    ADD      C_ROOF_NONE
    LDA      #$00
    RTS
@outw:
    ADD      C_ROOF_OUTW
    LDA      #$00
    RTS
@outh:
    ADD      C_ROOF_OUTH
    LDA      #$00
    RTS

.ifdef JAPAN
; The Japanese roofs ($E046): runs in bank 2 at ($25), a row's last with bit 7, each
; (byte & mask) + 1 blocks long (mask $3F in a town, $0F in a dungeon), its roof the bits above
; the mask. Each byte read counts its own cycles (and the page its read crossed). Bank 2 through
; the game's switch ($C2D0), its record and X ($05F6, $43) put back.
roof_runs:
    TXA
    PHA
    LDA      BANK_RECORD
    STA      WV_BANK
    LDA      BANK_X
    STA      WV_S43
    LDA      #$02
    JSR      BANK_REC
    LDA      MAP_TYPE               ; the mask: $3F in a town, $0F in a dungeon
    CMP      #$02
    LDA      #$00
    ROL
    ASL
    ASL
    ASL
    ASL
    STA      WV_T8
    ASL
    ORA      WV_T8
    EOR      #$3F
    STA      WV_MASK
    LDY      #$FF
    LDX      WV_BY
@row:
    CPX      #$00
    BEQ      @found
    DEX
    ADD      K_ROW
@skip:
    INY
    LDA      (ROOFS),Y
    STA      WV_T9
    TYA                             ; carry: the read crossed a page
    CLC
    ADC      ROOFS
    LDA      WV_CL
    ADC      #K_SKIP
    STA      WV_CL
    LDA      WV_CH
    ADC      #$00
    STA      WV_CH
    LDA      WV_T9
    BPL      @skip
    JMP      @row
@found:
    LDA      #$FF
    STA      WV_END
@entry:
    INY
    LDA      (ROOFS),Y
    STA      WV_T9
    TYA
    CLC
    ADC      ROOFS
    LDA      WV_CL
    ADC      #K_ENTRY
    STA      WV_CL
    LDA      WV_CH
    ADC      #$00
    STA      WV_CH
    LDA      WV_T9
    AND      WV_MASK
    SEC
    ADC      WV_END
    STA      WV_END
    CMP      WV_BX
    BCS      @hit
    LDA      WV_T9
    BPL      @entry
    LDA      #$00
    STA      WV_T8
    ADD      C_RUNS_ENDED
    JMP      @back
@hit:
    LDA      MAP_TYPE
    CMP      #$02
    LDA      WV_T9
    AND      #$7F
    BCS      @four
    LSR
    LSR
    LSR
    LSR
    LSR
    LSR
    STA      WV_T8
    ADD      C_RUNS_HIT6
    JMP      @back
@four:
    LSR
    LSR
    LSR
    LSR
    STA      WV_T8
    ADD      C_RUNS_HIT4
@back:
    LDA      WV_BANK
    JSR      BANK_REC
    LDA      WV_S43
    STA      BANK_X
    PLA
    TAX
    LDA      WV_T8
    RTS
.else
; The USA's roofs ($E222): the town map decoded in PRG-RAM at $7800, ($21 + 1) x y + x, the roof
; in bits 5-7. The product in 8 steps of the same cycles; the byte read through a stub of its
; page ($7800-$7FFF; past it, no roof). Aligned so that its loop's branches stay in one page.
    .align   128
roof_map:
    TXA
    PHA
    LDA      WIDTH
    CLC
    ADC      #$01
    STA      WV_MC
    LDA      WV_BY
    STA      WV_MB
    LDA      #$00
    STA      WV_PL
    STA      WV_PH
    LDX      #$08
@mul:
    ASL      WV_PL
    ROL      WV_PH
    ASL      WV_MB
    BCC      @zero
    LDA      WV_PL
    CLC
    ADC      WV_MC
    STA      WV_PL
    LDA      WV_PH
    ADC      #$00
    STA      WV_PH
    JMP      @next
@zero:
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
@next:
    DEX
    BNE      @mul
    LDA      WV_PL                  ; + x
    CLC
    ADC      WV_BX
    TAY
    LDA      WV_PH
    ADC      #$00
    CMP      #$08
    BCS      map_past
    STA      WV_T9                  ; the stub: stubs + 6 x page
    ASL
    CLC
    ADC      WV_T9
    ASL
    CLC
    ADC      #<stubs
    STA      WV_VEC
    LDA      #>stubs
    ADC      #$00
    STA      WV_VEC + 1
    JMP      (WV_VEC)
stubs:
    LDA      $7800,Y
    JMP      map_read
    LDA      $7900,Y
    JMP      map_read
    LDA      $7A00,Y
    JMP      map_read
    LDA      $7B00,Y
    JMP      map_read
    LDA      $7C00,Y
    JMP      map_read
    LDA      $7D00,Y
    JMP      map_read
    LDA      $7E00,Y
    JMP      map_read
    LDA      $7F00,Y
    JMP      map_read
map_read:
    LSR
    LSR
    LSR
    LSR
    LSR
    STA      WV_T8
    ADD      C_MAP_READ
    PLA
    TAX
    LDA      WV_T8
    RTS
map_past:
    ADD      C_MAP_PAST
    PLA
    TAX
    LDA      #$00
    RTS
.endif

; A person the game draws (the USA's $DB91, the Japanese $D9A0, in place of TXA / TAY / JSR to
; its sprite group, X the person, its x at $0F:$0E, its y at $10): its half past the screen's
; edge (x from -7 to -1, or 248 to 255) on the second page; then the game's sprite group. Aligned so
; that its branches stay in one page.
    .align   32
wide_draw:
    TXA
    TAY
    LDA      WV_MO
    BEQ      @game
    LDA      X_REL_HI
    BEQ      @right
    LDA      X_REL_LO               ; high byte $FF (x -7 to -1): its left half
    NOP
    NOP
    JMP      @halves
@right:
    LDA      X_REL_LO
    CMP      #$F8
    BCC      @inside
    NOP
@halves:
    STA      WV_XL
    LDA      X_REL_HI
    STA      WV_XH
    LDA      Y_REL_LO
    STA      WV_Y
    LDA      #$00
    STA      WV_OUT
    TXA
    PHA
    JSR      people_sprites
    PLA
    TAX
    TAY
    ADD      C_DRAW_HALVES
    JMP      NPC_GROUP
@inside:
    ADD      C_DRAW_INSIDE
    JMP      NPC_GROUP
@game:
    ADD      C_DRAW_M0
    JMP      NPC_GROUP

; The four sprites of person Y at WV_XL:WV_XH, WV_Y, as the game's $DCDD places them: 8 pixels
; apart, two rows (the overworld's from y, the other maps' from y - 4), the picture of the game's
; own pointer ($DD3F / $DB45, in bank 3); those in a margin on the second page. The game's $12,
; $13 ($6D), its bank and its record put back. X and Y not kept.
    .res     9, $EA ; pad
people_sprites:
    LDA      PICTURE
    STA      WV_SAVE12
    LDA      PICTURE + 1
    STA      WV_SAVE13
.ifndef JAPAN
    LDA      PICTURE_ID
    STA      WV_SAVE6D
.endif
    LDA      BANK_RECORD
    STA      WV_BANK
    LDA      BANK_X
    STA      WV_S43
    JSR      PICTURE_PTR
    LDA      #$03
    JSR      BANK_REC
    LDA      MAP_TYPE               ; y - 4 but on the overworld
    CMP      #$01
    LDA      #$00
    ADC      #$FF
    EOR      #$FF
    AND      #$FC
    CLC
    ADC      WV_Y
    STA      WV_SY
    LDA      #$00
    STA      WV_K4
    ADD      C_PS_START
@sprite:
    LDA      WV_K4                  ; its x: + 8 for the right column
    AND      #$01
    ASL
    ASL
    ASL
    CLC
    ADC      WV_XL
    STA      WV_HX
    LDA      WV_XH
    ADC      #$00
    STA      WV_HH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BEQ      @left
    ADD      C_PS_SCREEN
    JMP      @next
@left:
    LDA      WV_HX                  ; the left margin: from 256 - M - 7
    CMP      WV_LV
    BCS      @lyes
    ADD      C_PS_LEFT_NO
    JMP      @next
@lyes:
    ADD      C_PS_LEFT_YES
    JMP      @margin
@right:
    LDA      WV_HX                  ; the right margin: below M
    CMP      WV_MO
    BCS      @rno
    ADD      C_PS_RIGHT_YES
    JMP      @margin
@rno:
    ADD      C_PS_RIGHT_NO
    JMP      @next
@margin:
    LDA      WV_R                   ; asked for: drawn when within the 64 of the rotation
    INC      WV_R
    SEC
    SBC      WV_K
    BCS      :+
    ADC      WV_RL
    JMP      @rotated
:   NOP
    NOP
    NOP
@rotated:
    CMP      #64
    BCS      @skip
    LDA      WV_N
    CMP      #64
    BCS      @skip
    JSR      sprite
    ADD      C_PS_DRAWN
    JMP      @next
@skip:
    ADD      C_PS_SKIP
@next:
    LDA      WV_K4
    CMP      #$01                   ; the second row 8 lines down
    BNE      @same
    LDA      WV_SY
    CLC
    ADC      #$08
    STA      WV_SY
    JMP      @count
@same:
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
@count:
    INC      WV_K4
    LDA      WV_K4
    CMP      #$04
    BCS      @last
    JMP      @sprite
@last:
    LDA      WV_BANK
    JSR      BANK_REC
    LDA      WV_S43
    STA      BANK_X
    LDA      WV_SAVE12
    STA      PICTURE
    LDA      WV_SAVE13
    STA      PICTURE + 1
.ifndef JAPAN
    LDA      WV_SAVE6D
    STA      PICTURE_ID
.endif
    ADD      C_PS_END
    JMP      grant

; A sprite of the second page at WV_HX:WV_HH, WV_SY: picture sprite WV_K4 (its tile and
; attribute at ($12),2k and 2k+1); grey when the person is still (past the band, the tint on).
sprite:
    LDA      WV_INIT
    CMP      #$A5
    BEQ      :+
    JSR      page2_init
:   LDA      WV_N
    ASL
    ASL
    TAX
    LDA      WV_SY
    STA      PAGE2,X
    LDA      WV_K4
    ASL
    TAY
    LDA      (PICTURE),Y
    STA      PAGE2 + 1,X
    INY
    LDA      (PICTURE),Y
    STA      PAGE2 + 2,X
    LDA      WV_HX
    STA      PAGE2 + 3,X
    LDA      WV_HH
    STA      PAGE2_HI,X
    LDA      WV_OUT
    AND      WV_GREY
    STA      PAGE2_GREY,X
    INC      WV_N
    RTS

; The lines owed so far granted at once (after each person drawn in a margin), without waiting
; for the people loop's end: whole lines only, floor(the count's high byte x 256 / 114), at most
; 3 lines less than owed (the count and the lines kept: pay16 pays all at the loop's end). So a
; frame whose loop ends late still gets, at line 240, the lines of the people drawn before it.
; X and Y kept.
grant:
    ADD      C_GRANT
    TXA
    PHA
@again:
    LDA      WV_FRM                 ; this frame's lines so far (none yet: 0)
    STA      WV_GF
    CMP      WV_LF
    BEQ      @same
    LDA      #$00
    JMP      @base
@same:
    LDA      WV_LINES
@base:
    LDX      WV_CH
    CLC
    ADC      GRANT_LINES,X
    BCC      @low
    LDA      #$FF
    JMP      @nmi
@low:
    NOP
    NOP
@nmi:
    CLC
    ADC      WV_NL
    BCC      @low2
    LDA      #$FF
    JMP      @write
@low2:
    NOP
    NOP
@write:
    LDX      WV_PAYS
    BEQ      @nopay
    STA      WIDE_OVERCLOCK
    JMP      @done
@nopay:
    NOP
    NOP
    NOP
@done:
    LDA      WV_FRM                 ; an NMI since: again, for the new frame
    CMP      WV_GF
    BNE      @again
    PLA
    TAX
    RTS

; The wait for the NMI's loop (the USA's $C1E5, the Japanese $C0E7, in place of LDA $00 / BNE,
; $00 just made 1). No_slowdown on: the game's loop, through its own place each turn (Zaxnes ends
; the overclock there). Off: the cost not yet paid paid, then the same loop here, out of the
; place where Zaxnes would end the overclock, so that the lines granted are all taken: the loop
; then turns as the original's from the original's arrival on (nothing owed: 24 cycles here
; before the loop, four of its turns). Then the game's end of the wait ($FF in $00).
    .align   64
wide_wait:
    LDA      WV_PAYS
    BEQ      @game
    LDA      WV_CL
    ORA      WV_CH
    BEQ      @paid
    ADD      C_WAIT_PAY
    JSR      pay16
    JMP      @spin
@paid:
    NOP
    NOP
@spin:
    LDA      $00
    BNE      @spin
    LDA      #$FF
    STA      $00
    RTS
@game:
    LDA      $00
    BEQ      @over
    JMP      WAIT_LOOP
@over:
    LDA      #$FF
    STA      $00
    RTS

; The people loop's end (the USA's $DBB6, the Japanese $D9C5, in place of STX $3A / LDA $03):
; the cost of the loop's hooks paid before the frame's end.
wide_paid:
    STX      $3A
    ADD      C_PAID
    JSR      pay16
    LDA      #$00                   ; a second pass in this frame draws nothing (wide_pass)
    STA      WV_MO
    LDA      FRAMES
    RTS

; Still people (margin_freeze, with the people): the people's moves (the USA's $D924, the
; Japanese $D724, in place of LDA $03 / AND #$0F, X the person, A and the flags as they leave
; them). The game moves every person of the map wherever it is (two a frame); here a person past
; the game's own band (its x less the player's plus 128 from -7 to 262, its y plus $6F within
; the row test) keeps its place and its step (the moves' next person), and moves again once in
; the band. A scripted walk ($38 bit 7: the game waits for it, the King's walk to the stairs,
; the prologue's soldier) and a person on a path (motion $20) always move.
wide_still:
    LDA      WV_FZ
    BNE      @on
    ADD      C_STILL_FREE
    LDA      FRAMES
    AND      #$0F
    RTS
@on:
    LDA      MOVING_SCRIPT
    BMI      @scripted
    LDA      NPC_FLAGS,X
    AND      #$F0
    CMP      #$20
    BNE      @test
    ADD      C_STILL_PATH
    JMP      @move
@scripted:
    ADD      C_STILL_SCRIPT
@move:
    LDA      FRAMES
    AND      #$0F
    RTS
@test:
    LDA      NPC_X,X                ; across: block x 16 + pixel - the player's + 128 + 7
    STA      WV_S1
    LDA      #$00
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    ORA      NPC_SUB_X,X
    SEC
    SBC      PLAYER_X_PX
    STA      WV_S0
    LDA      WV_S1
    SBC      PLAYER_X_PX + 1
    STA      WV_S1
    LDA      WV_S0
    CLC
    ADC      #$87
    STA      WV_S0
    LDA      WV_S1
    ADC      #$00
    BEQ      @down
    CMP      #$01
    BNE      @still
    LDA      WV_S0
    CMP      #$07
    BCS      @still
@down:
    LDA      NPC_Y,X                ; down: block y 16 + pixel - the player's + $6F, the row test
    STA      WV_S1
    LDA      #$00
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    LSR      WV_S1
    ROR
    ORA      NPC_SUB_Y,X
    SEC
    SBC      PLAYER_Y_PX
    STA      WV_S0
    LDA      WV_S1
    SBC      PLAYER_Y_PX + 1
    STA      WV_S1
    LDA      WV_S0
    CLC
    ADC      #Y_BAND
    LDA      WV_S1
    ADC      #$00
    BNE      @still
    ADD      C_STILL_IN
    JMP      @move
@still:
    ADD      C_STILL_STILL
    PLA                             ; this JSR's return
    PLA
    JMP      NPC_MOVED

; Smooth scrolling (the component smooth_scroll): the wait for the NMI (the USA's $C1DC, in place
; of LDA #$00 / STA $6007; the Japanese $C0E3, LDA #$01 / STA $00), the frame's work done: the
; camera of the next picture, the player's place less the screen's offset (x 128, y 112), x and y
; in pixels. Only in the field (a map, $31 not 0; not the menus' screen; not a battle). Its
; cycles paid at once when the people's accounting runs (margin_enemies on).
wide_smooth:
    LDA      MAP_NUMBER
    BEQ      @none
    LDA      MAP_TYPE
    CMP      #$FF
    BEQ      @none2
    LDA      IN_BATTLE
    BNE      @none3
    LDA      PLAYER_X_PX
    SEC
    SBC      #$80
    STA      REPORT + 1
    LDA      PLAYER_X_PX + 1
    SBC      #$00
    STA      REPORT + 2
    LDA      PLAYER_Y_PX
    SEC
    SBC      #$70
    STA      REPORT + 4
    LDA      PLAYER_Y_PX + 1
    SBC      #$00
    STA      REPORT + 5
    LDA      #$05                   ; x and y, whole pixels
    STA      REPORT
    ADD      C_SMOOTH_ON
    JMP      @pay
@none:
    NOP
    NOP
    NOP
@none2:
    NOP
    NOP
    NOP
@none3:
    LDA      #$00
    STA      REPORT
    ADD      C_SMOOTH_OFF
@pay:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    JSR      pay16
:
.ifdef JAPAN
    LDA      #$01                   ; the wait's own two instructions ($C0E3)
    STA      $00
.else
    LDA      #$00
    STA      $6007
.endif
    RTS

; Invincible (the component invincible), an enemy's Defeat or Sacrifice on a party member (bank
; 4 $AD63, in place of JSR $AF55, the death): as a Defeat the member resists (bank 4 $AD5A), its
; message ($40, "resisted") for a Sacrifice too.
wide_defeat:
    LDA      #$40
    JMP      DEFEAT_MESSAGE

; Level select (the component level_select): the field loop's A test (the USA's $C707, the
; Japanese $C580, in place of LDA $2F / LSR A; the carry and A as they leave them). Select newly
; pressed in the field (the buttons of the loop's last look kept; after a gap of 24 frames or
; more, a menu or a battle in between, Select only as held) takes the party to the next of the
; game's 7 save points through the game's own Return: its test (refused in the dungeons, the
; towers and some castles), the save point's warp record and the ship moved there, the Return's
; sound, its warp, then the field loop as after the spell's menu. The game's own save point ($48)
; is kept. Its cycles counted (paid at the people loop's end).
wide_level:
    LDA      FRAMES
    SEC
    SBC      WV_SEEN
    CMP      #24
    LDA      FRAMES
    STA      WV_SEEN
    LDA      JOYPAD
    BCC      @kept
    STA      WV_PAD                 ; a gap: Select only as held
    JMP      @seen
@kept:
    NOP
    NOP
    NOP
@seen:
    LDA      WV_PAD
    EOR      #$FF
    AND      JOYPAD
    AND      #IN_SELECT
    PHA
    LDA      JOYPAD
    STA      WV_PAD
    PLA
    BNE      :+
    JMP      @done
:   LDA      IN_BATTLE
    BEQ      :+
    JMP      @done
:
    INC      WV_TOWN                ; the next save point
    LDA      WV_TOWN
    CMP      #SAVE_POINTS
    BCC      :+
    LDA      #$00
    STA      WV_TOWN
:   LDA      SAVE_POINT
    STA      WV_SAVE
    LDA      WV_TOWN
    STA      SAVE_POINT
    LDX      #$02                   ; the Return's test and destination
    JSR      RETURN_TEST
    LDA      WV_SAVE
    STA      SAVE_POINT
    BCC      :+                     ; refused here
    JMP      @done
:
    LDA      #SND_RETURN
    JSR      PLAY_SOUND
    LDA      #$00
    JSR      WARP
    LDA      #$00                   ; as after the command menu
    STA      MENU_OPEN
    PLA                             ; this JSR's return
    PLA
    JMP      FIELD_LOOP
@done:
    ADD      C_LEVEL
    LDA      JOYPAD
    LSR
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Dragon Warrior II (USA) widescreen hack pack.

Usage: python -I tools/build.py <Dragon Warrior II (USA).nes> --pack <out.zxpk>
       python -I tools/build.py <Dragon Quest II (Japan).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (256 KiB of PRG in 16 banks of
16 KiB, bank 15 fixed at $C000), each hook a 16 KiB bank and a CPU address with the game's bytes
it replaces, checked by Zaxnes before it applies them, with checks of the game's code the hack
relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000:
the zone fantome, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the
ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/dragonwarrior2.rs), from
the game's map data.
"""

NAME = 'Dragon Warrior II (USA) widescreen'
SOURCE_CRC = 0x8C5A784E         # Dragon Warrior II (USA), data without the header
JAPAN_CRC = 0x48349B0B          # Dragon Quest II - Akuryou no Kamigami (Japan), UNROM 128 KiB
# The builds: (name, region, layout, wide.s defines, mappers, PRG banks, fixed bank).
BUILDS = {
    SOURCE_CRC: (NAME, 'ntsc', 'usa', (), (1,), 16, 15),
    JAPAN_CRC: ('Dragon Quest II (Japan) widescreen', 'ntsc', 'japan', ('JAPAN',), (2,), 8, 7),
}
BUILD = {'layout': 'usa', 'mappers': (1,), 'banks': 16, 'fixed': 15}   # set by main()


def fixed(address):
    """A place of the fixed bank of the build being made."""
    return (BUILD['fixed'], address)


def layout():
    """The hooks, checks and aids of the build being made."""
    if BUILD['layout'] == 'japan':
        return HOOKS_JP(), CHECKS_JP(), AIDS_JP()
    return HOOKS(), CHECKS(), AIDS()


# The widescreen's patches: (place, the game's bytes, the new bytes); a place (bank, CPU address).
# The reset vector only: the margin asked for once (wide.s wide_boot); no code of the widescreen
# runs each frame, so with every option off the game runs as the original.
HOOKS = lambda: [
    (fixed(0xFFFC), 'd7 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset it goes on with, the NMI's MMC1
# refresh and its bank switch, the people loop around its hooks (the next person, the sprite
# group, the picture's pointer, a follower's attribute, the bank 3 load), the sprite page's
# clear, the Return's test and warp, the sound, the field loop, the Defeat's resisted message.
CHECKS = lambda: [
    (fixed(0xFFD7), 0x07), (fixed(0xC5AF), 0x0B), (fixed(0xC60B), 0x03), (fixed(0xC3D8), 0x04),
    (fixed(0xC46C), 0x0A), (fixed(0xDB58), 0x39), (fixed(0xDB9E), 0x08), (fixed(0xDDCB), 0x17),
    (fixed(0xDD3F), 0x36), (fixed(0xDD75), 0x4D), (fixed(0xF775), 0x04), (fixed(0xD2E7), 0x0A),
    (fixed(0xD88F), 0x08), (fixed(0xC561), 0x03), (fixed(0xC700), 0x07), (fixed(0xC712), 0x07),
    (fixed(0xD928), 0x07), (fixed(0xDB29), 0x0C), (fixed(0xDBBA), 0x04), (fixed(0xC1E9), 0x05),
    ((4, 0xAD56), 0x0B), ((6, 0xBF3A), 0x25), ((6, 0x8C51), 0x11),
]
# The aids: (component, label, label_fr, hooks).
AIDS = lambda: [
    # The people in the margins: the NMI's MMC1 refresh (the frame's settings: the margin, the
    # second page, the NMI's own lines); the game's sprite page clear (the second page
    # with it); the people loop's x test (widened to the margins); its drawing (those past the
    # game's band, and the halves past the screen, on the second page, grey when still); the
    # people's moves (margin_freeze read there: those past the game's band keep their place); the
    # people loop's end (the loop's cost paid); the wait's loop (no_slowdown off: in the zone, the
    # lines granted all taken).
    ('margin_enemies', 'People in the margins', 'Habitants dans les marges',
     [(fixed(0xC0C3), '20 0b c6', lambda s: jsr(s['wide_nmi'])),
      (fixed(0xC468), 'a2 00 a9 f0', lambda s: jsr(s['wide_pass'])),
      (fixed(0xDB41), 'a5 0e 18 69 07 85 0e a5 0f 69 00 f0 0a c9 01 d0 4c a5 0e c9 07 b0 46',
       lambda s: jsr(s['wide_band']) + b'\xf0\x12' + jmp(0xDB9E)),
      (fixed(0xDB91), '8a a8 20 cb dd', lambda s: jsr(s['wide_draw'])),
      (fixed(0xD924), 'a5 03 29 0f', lambda s: jsr(s['wide_still'])),
      (fixed(0xDBB6), '86 3a a5 03', lambda s: jsr(s['wide_paid'])),
      (fixed(0xC1E5), 'a5 00 d0 fc', lambda s: jmp(s['wide_wait']))]),
    # No slowdown: the NMI's bank switch to the sound ($C0C6): the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements',
     [(fixed(0xC0C6), 'a9 03 20 d8 c3', lambda s: jsr(s['wide_clock']))]),
    # Smooth scrolling: the wait for the NMI ($C1DC), the frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)',
     [(fixed(0xC1DC), 'a9 00 8d 07 60', lambda s: jsr(s['wide_smooth']))]),
    # Invincible: the battles' damage to a party member (bank 4 $AF31: the damage taken as 0,
    # its message kept), an enemy's Defeat or Sacrifice (bank 4 $AD63: resisted), the member's
    # own Sacrifice (bank 4 $A394: the caster lives), the field's hit point loss (bank 6 $A1C7,
    # an early return: the poison's steps, the swamps and the damage floors).
    ('invincible', 'Invincible (no hit points lost, no instant death)',
     'Invincible (aucun point de vie perdu, pas de mort instantanée)', [
        ((4, 0xAF31), 'a5 b0 85 9b a5 b1 85 9c', 'a9 00 85 9b a9 00 85 9c'),
        ((4, 0xAD63), '20 55 af', lambda s: jsr(s['wide_defeat'])),
        ((4, 0xA394), 'a9 27 4c 55 af', '60 27 4c 55 af'),
        ((6, 0xA1C7), '85 0c', '60 0c'),
    ]),
    # Level select: the field loop's A test (LDA $2F / LSR A): Select there, the next of the 7
    # save points through the game's Return (its test, its warp).
    ('level_select',
     'Level select (in the field, Select: the next save point, by the Return spell)',
     'Sélecteur de niveau (sur le terrain, Select : le point de sauvegarde suivant, '
     'par le sort Retour)',
     [(fixed(0xC707), 'a5 2f 4a', lambda s: jsr(s['wide_level']))]),
]

# The Japanese build (UNROM, 8 banks, bank 7 fixed at $C000): the same engine, the places moved and
# found from the USA's by their instruction runs (opcodes, immediates, branches and the zero page
# kept, absolute operands masked; each run found once in the ROM): the people's moves $D724
# (USA $D924), their loop's x test $D94D ($DB41, written with JMPs: 29 bytes), their drawing $D9A0
# ($DB91), the sprite page's clear $C372 ($C468), the field loop's A test $C580 ($C707), the
# battles' damage, Defeat and Sacrifice (bank 4 $AED6, $AD08, $A339), the field's loss (bank 6
# $AF3F). This build plays its sound in the APU's frame IRQ ($C49D), its NMI has no bank work:
# the people's frame settings go at the NMI's release of the main loop's wait ($C096, LDA #$00 /
# STA $00, after the picture's writes), no_slowdown at the IRQ's sound bank switch ($C4A7), the
# smooth scrolling at the wait ($C0E3, LDA #$01 / STA $00).
HOOKS_JP = lambda: [
    (fixed(0xFFFC), 'bb c4', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
CHECKS_JP = lambda: [
    (fixed(0xC4BC), 0x0B), (fixed(0xC2D5), 0x07), (fixed(0xC376), 0x09), (fixed(0xC08D), 0x09),
    (fixed(0xC0EB), 0x05), (fixed(0xD96A), 0x36), (fixed(0xD9AD), 0x18), (fixed(0xDB7D), 0x17),
    (fixed(0xDB45), 0x38), (fixed(0xFE9A), 0x0D), (fixed(0xD0DF), 0x0C), (fixed(0xD68F), 0x08),
    (fixed(0xC46C), 0x06), (fixed(0xC579), 0x07), (fixed(0xC58B), 0x07), (fixed(0xD728), 0x07),
    (fixed(0xD932), 0x0C), (fixed(0xD9C9), 0x04), (fixed(0xC09F), 0x03),
    ((4, 0xACFE), 0x0B), ((5, 0xBEDC), 0x25), ((6, 0x9A0C), 0x11),
]
AIDS_JP = lambda: [
    ('margin_enemies', AIDS()[0][1], AIDS()[0][2],
     [(fixed(0xC09C), '68 aa 68', lambda s: jsr(s['wide_nmi'])),
      (fixed(0xC372), 'a2 00 a9 f0', lambda s: jsr(s['wide_pass'])),
      (fixed(0xD94D), 'a5 0e 18 69 07 85 0e a5 0f 69 00 f0 10 c9 01 f0 03 4c ad d9 a5 0e c9 07 '
       '90 03 4c ad d9', lambda s: jsr(s['wide_band']) + b'\xf0\x18' + jmp(0xD9AD)),
      (fixed(0xD9A0), '8a a8 20 7d db', lambda s: jsr(s['wide_draw'])),
      (fixed(0xD724), 'a5 03 29 0f', lambda s: jsr(s['wide_still'])),
      (fixed(0xD9C5), '86 3a a5 03', lambda s: jsr(s['wide_paid'])),
      (fixed(0xC0E7), 'a5 00 d0 fc', lambda s: jmp(s['wide_wait']))]),
    ('no_slowdown', AIDS()[1][1], AIDS()[1][2],
     [(fixed(0xC4A7), 'a9 03 20 d5 c2', lambda s: jsr(s['wide_clock']))]),
    ('smooth_scroll', AIDS()[2][1], AIDS()[2][2],
     [(fixed(0xC0E3), 'a9 01 85 00', lambda s: jsr(s['wide_smooth']))]),
    ('invincible', AIDS()[3][1], AIDS()[3][2], [
        ((4, 0xAED6), 'a5 b0 85 9b a5 b1 85 9c', 'a9 00 85 9b a9 00 85 9c'),
        ((4, 0xAD08), '20 fa ae', lambda s: jsr(s['wide_defeat'])),
        ((4, 0xA339), 'a9 27 4c fa ae', '60 27 4c fa ae'),
        ((6, 0xAF3F), '85 0c', '60 0c'),
    ]),
    ('level_select', AIDS()[4][1], AIDS()[4][2],
     [(fixed(0xC580), 'a5 2f 4a', lambda s: jsr(s['wide_level']))]),
]

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, a hook's place (bank, CPU address)).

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


def offset_of(place):
    bank, address = place
    return bank * 0x4000 + (address & 0x3FFF)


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
        'SEGMENTS { CODE: load = CODE, type = ro, align = $100; }\n')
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


def pack(data, out, name, region, defines=()):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    hooks, checks, aids = layout()
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=BUILD['mappers'])

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*place, original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in checks:
        core.check(*place, length)
    for place, original, new in hooks:
        hook(core, place, original, new)
    for component, label, label_fr, places in aids:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, BUILD['banks'] * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]} ({crc:08X})'
    name, region, kind, defines, mappers, banks, fixed_bank = BUILDS[crc]
    BUILD.update(layout=kind, mappers=mappers, banks=banks, fixed=fixed_bank)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], name, region, defines)
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
