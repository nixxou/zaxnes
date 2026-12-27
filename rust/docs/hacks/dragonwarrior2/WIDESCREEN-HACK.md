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
  second sprite page's mode (`$5007` bit 2, once the page is cleared), and the CPU time: without
  `no_slowdown`, 64 lines while the people are drawn, 0 otherwise.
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
- **The joypad in the overclock** (`margin_enemies` `$C48E`, in place of `LDX $0C / JSR $C3AB`;
  `no_slowdown` `$C493`, in place of `STX $0C / RTS`): Zaxnes' overclock runs after the picture
  with the PPU and the APU still, and the bus's cycle count with them, so a `$4016` strobe made
  in it does not reload the controller before the overclock ends: the read gives eight 1s, `$2F`
  `$FF`, every button held, and the field opened its command menu (seen in Tantegel at margin 248,
  the people on: a step's last frame ran past the picture and the next read came in the
  overclock). A read of `$FF` (Up and Down together, which a pad cannot give) keeps the last
  read's buttons. Each component that asks for CPU time has its own place.
- **No slowdown** (component `no_slowdown`): `wide_clock` (`$C0C6`, in place of
  `LDA #$03 / JSR $C3D8`, the NMI's bank switch to the sound), after the frame's settings: the
  overclock 255. Zaxnes ends it at the game's wait (`idle_loop` `$C1E5`-`$C1E8`).
- **Smooth scrolling** (component `smooth_scroll`): `wide_smooth` at the wait for the NMI (`$C1DC`,
  in place of `LDA #$00 / STA $6007`), the frame's work done: the player's pixel less the screen's
  offset (`$2A:$2B` - 128, `$2C:$2D` - 112), x and y in whole pixels (status 5: the game moves a
  pixel a frame, there is no fraction). Only in the field (`$1F` not `$FF`, `$8E` 0); the battles
  and the menus' screen report nothing.
- **Invincible** (component `invincible`), every path by which a party member's hit points go
  down:
  - the battles' damage (bank 4 `$AF31`, `LDA $B0` / `LDA $B1` made `LDA #$00`): the subtraction
    takes 0; its message still says the damage (`$AEFF` is the only way to it, through `$AF9B`);
  - an enemy's Defeat and Sacrifice (bank 4 `$AD63`, `wide_defeat` in place of `JSR $AF55`): the
    member resists, the game's own message of a resisted Defeat (`$40`, as at `$AD5A`);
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
  - asleep people and their tint (A3): the hack makes nothing ahead; every person is made when the
    map is entered (Tantegel's 14 people, the same records and pictures over 2400 frames walked)
    and the game moves each one wherever it is (`$D91A`: two a frame in turn, on or off the
    screen; a person 13 blocks away moved), so none waits for the player to come near;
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
  6000, 12000, 16000 and 20000, at margin 0 and at margin 128. With `margin_enemies` on at margin 0
  the game's logic is the original's (only the stack differs at frame 6000), but its hooks take
  cycles and the timing drifts: the random numbers (`$32`, drawn at each joypad read) differ by
  frame 16000.
- **Lag and the CPU time**: walking 2400 frames in Tantegel (14 people), with the people on and
  `no_slowdown` off: 0 lines diverge from the original at margin 128 (the player's place and the
  random numbers), 32 and 64 lines give the original's place and random numbers exactly, at
  margin 128 and 248; with `no_slowdown` on too. The pack asks for 64. Without the joypad guard
  (above) margin 248 diverged at frame 219, the menu opened by the overclock's read.
- **Smooth scrolling**: on the overworld walking right, the camera reported against the PPU's
  playfield on each of the 16 frames it moved, a constant offset (-128); in Tantegel walking up
  and down, the reported y against the scroll `$06` a constant 192 (mod 240) on every frame.
- **Invincible**: a battle from the overworld by Cannock (three Big Slugs), 4000 frames with A
  pressed: without the option the hit points `$063B` 28 down to 0 by frame 2000, then the death's
  return to Midenhall; with it 28 throughout, a slug dying. Sacrifice forced (the attack `$06E1`
  set to `$16` at `$A944` by the probe): without the option the status `$062D` `$84` to `$04` and
  the hit points to 0; with it 28 and `$84`. The poison (`$062D` `$A4`, the step count `$05FB` 3):
  one step, 28 to 27 without the option, 28 with it.
- **Level select**: from the overworld by Cannock, eight presses: Tantegel (`$3A`, `$2E`),
  Osterfair (`$D6`, `$8E`), Beran (`$23`, `$C0`), Rhone's shrine (`$8A`, `$9B`), Hamlin (`$7D`,
  `$56`), Midenhall (`$D6`, `$3C`), Cannock (`$A0`, `$11`), Tantegel; `$48` kept 0 each time, the
  ship's place moved as the spell moves it. In the cave to Hamlin: refused, nothing moves. Select
  held from frame 30 to 250 with the command menu opened at 20 and closed at 80: no warp.
- **States**: a state made without the pack (Midenhall's throne room) loaded with it: the game goes
  on, the level select and the people work.
- **Not checked (untested)**: the people of the later towns, shrines and Hargon's castle (the same
  people code); the ship (no state with the ship); the shoals, the watergate and Malroth's
  places on the overworld (the decoder follows their code; not seen in pictures); the hero's own
  Sacrifice under invincible (a level-1 hero does not know it; the code path read).

## 6. Other builds

- *Dragon Quest II - Akuryou no Kamigami (Japan)* (data CRC `48349B0B`, the Hackset's `[!!]`):
  another cartridge, 128 KiB of PRG on mapper 2 (UxROM, its fixed bank 7), the code moved and
  rewritten in places (the people loop's x test and drawing are not found by their bytes, the
  sprite page clear and the joypad read are at bank 7 `$8372`/`$8380`, the battles' damage at bank
  4 `$AED6`). It needs a port of its own (places, the decoder's tables): not done yet.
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
; screen's edges that are in a margin pass the game's own row, cover and roof tests, then are
; drawn on the extension's second sprite page ($3300, 64 sprites, their high bytes at $3400 + 4 n)
; from their own place and picture, so that the game's sprite groups and logic stay the
; original's. The halves of a person the game draws that are past the screen's edge go on that
; page too.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 2: the second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies (the people)
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites, OAM format
PAGE2_HI        = EXT + $400    ; + 4 n: the high byte of the x of its sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up, clear of the second page and of the report).
; Written by the NMI only:
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the people's margin (0: the game's screen alone)
WV_LV           = EXT + $202    ; a sprite in the left margin shows from this x low byte up
WV_LIMLO        = EXT + $203    ; the band's width: 2 M + 271 (a person from -M-15 to 255+M)
WV_LIMHI        = EXT + $204
WV_NT           = EXT + $206    ; the NMI's scratch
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

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 64            ; the CPU time the people's drawing takes, without no_slowdown
.endif

; The game.
NPC_X           = $053C         ; a person's block across, ,X (8 bytes a person)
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

PICTURE_PTR     = $DD3F         ; Y the person: $12/$13 its picture, $6D its number
PARTY_ATTR      = $DD75         ; a follower's sprite attribute (carry set: A)
LOAD_BANK3      = $F775
NPC_GROUP       = $DDCB         ; the next of the 13 sprite groups (X its OAM offset)
NPC_NEXT        = $DB9E         ; the people loop's next person (X the person)
CLEAR_OAM       = $C468         ; every sprite of the page hidden (y $F0)
NMI_PART        = $C60B         ; the NMI's MMC1 refresh
BANK_SWITCH     = $C3D8         ; A the bank (the NMI's own, without its record)
RETURN_TEST     = $D2E7         ; X 2: CLC, ($0C) the Return's warp, where the Return works
WARP            = $D88F         ; the warp to ($0C) (the spell's end), A the facing
PLAY_SOUND      = $C561
SND_RETURN      = $95
FIELD_LOOP      = $C700

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFD7): the game's SEI and its MMC1 reset
; (INC $FFDE), the margin asked for, the most the decoder fills (the extension gives the host's
; when it is less), then the game's start. The game waits for the PPU at once ($C5AF: CLD, then
; $2002 polled every 7 cycles); this path takes 14 cycles more than the game's (the load and
; store 6, four NOPs 8), two polls exactly: the wait ends on the same cycle and the game runs as
; without the hack from there. Nothing of the widescreen runs after this: the people's code and
; the NMI's settings are the component margin_enemies'.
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

; The NMI's MMC1 refresh ($C0C3, in place of JSR $C60B, every NMI): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    ; The people's margin (margin_enemies).
    LDY      #$00
    LDA      WV_M
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDY      WV_M
:   STY      WV_MO
    TYA                             ; a sprite of the left margin: from x 256 - M - 7 (low byte)
    CLC
    ADC      #$07
    BCC      :+
    LDA      #$FF
:   EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LV
    TYA                             ; the band: 2 M + 271 wide
    ASL
    STA      WV_NT
    LDA      #$00
    ADC      #$01
    STA      WV_LIMHI
    LDA      WV_NT
    CLC
    ADC      #$0F
    STA      WV_LIMLO
    BCC      @mode
    INC      WV_LIMHI
    ; The second page on once it is cleared.
@mode:
    LDA      #$00
    LDX      WV_INIT
    CPX      #$A5
    BNE      :+
    LDA      #$04
:   STA      WIDE_MODE
    ; Without no_slowdown (its own 255): the lines that pay for the people's drawing (Zaxnes ends
    ; them at the game's wait, $C1E5).
    LDA      #$00
    LDX      WV_MO
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
    JMP      NMI_PART

; No slowdown (the component no_slowdown): the NMI's bank switch to the sound ($C0C6, in place
; of LDA #$03 / JSR $C3D8), after the frame's settings: nearly a frame more of CPU time.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$03
    JMP      BANK_SWITCH

; The joypad read with the CPU time the hack asks for. Zaxnes' overclock runs after the picture
; with the PPU and the APU still, and the bus's cycle count with them: a $4016 strobe made then
; does not reload the controller until the overclock ends, so a read in it gives eight 1s ($2F
; $FF, every button, which opens the command menu). The game reads the joypad in one place
; ($C476, from the field loop and the menus); a read of $FF (Up and Down together, which a pad
; cannot give) keeps the last read's buttons instead. Each component that asks for CPU time has
; its own place: the people (margin_enemies) the read's end ($C48E, in place of LDX $0C /
; JSR $C3AB), no_slowdown its last bytes ($C493, in place of STX $0C / RTS).
WV_LASTPAD      = EXT + $224    ; the last joypad read that was not $FF
RANDOM          = $C3AB

pad_guard_people:
    JSR      pad_check
    LDX      $0C
    JMP      RANDOM

pad_guard_clock:
    STX      $0C

pad_check:
    LDA      JOYPAD
    CMP      #$FF
    BNE      :+
    LDA      WV_LASTPAD
    STA      JOYPAD
:   STA      WV_LASTPAD
    RTS

; The second page cleared once (y 247 everywhere, x high bytes 0), then on.
page2_init:
    LDX      #$00
@clear:
    LDA      #$F7
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    INX
    BNE      @clear
    LDA      #$A5
    STA      WV_INIT
    RTS

; The game's sprite page cleared ($C468, in place of LDX #$00 / LDA #$F0: the people pass's
; start $D8E0, a change of map, a battle, the menus' screen): the second page's sprites of the
; last pass hidden too, the page started again (the ones the pass makes are drawn again); the
; rotation when they were more than the page holds. X and A as the game's two instructions.
wide_pass:
    LDA      WV_INIT
    CMP      #$A5
    BNE      @counts
    LDA      WV_OLD
    CMP      WV_N
    BCS      :+
    LDA      WV_N
:   ASL
    ASL
    BEQ      @counts
    TAX
    LDA      #$F7
:   DEX
    DEX
    DEX
    DEX
    STA      PAGE2,X
    BNE      :-
@counts:
    LDA      WV_N
    STA      WV_OLD
    LDA      WV_R                   ; the sprites asked for last pass: more than 64, the first
    STA      WV_RL                  ; drawn moves on by 16 (4 people)
    CMP      #65
    BCS      :+
    LDA      #$00
    STA      WV_K
    BEQ      @start
:   LDA      WV_K
    CLC
    ADC      #16
    CMP      WV_RL
    BCC      :+
    SBC      WV_RL
:   STA      WV_K
@start:
    LDA      #$00
    STA      WV_N
    STA      WV_R
    LDX      #$00
    LDA      #$F0
    RTS

; The people loop's test of a person's x ($DB41, in place of the game's 21 bytes, A its x less
; the player's plus 128, $0F:$0E): the game's band, -7 to 255, widened to the margins
; (-M-15 to 255+M) with the people's margin. Z set: in the band. X (the person) and Y kept.
wide_band:
    LDA      X_REL_LO
    CLC
    ADC      #$07
    STA      X_REL_LO
    LDA      X_REL_HI
    ADC      #$00
    STA      WV_T1
    LDA      WV_MO
    BNE      @wide
    LDA      WV_T1                  ; the game's: high byte 0, or 1 below 263
    BEQ      @in
    CMP      #$01
    BNE      @out
    LDA      X_REL_LO
    CMP      #$07
    BCS      @out
@in:
    LDA      #$00
    RTS
@out:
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
    BCC      @in
    BCS      @out

; A person past the game's tests ($DB91, in place of TXA / TAY / JSR $DDCB, X the person, its x
; less the player's plus 128 at $0F:$0E, its y at $10): its sprites past the screen's edges that
; are in a margin drawn on the second page; then, one of the game's band, the game's drawing
; (its sprite group); one past it, the people loop's next person.
wide_draw:
    TXA
    TAY
    LDA      WV_MO
    BEQ      @game
    LDA      X_REL_LO
    STA      WV_XL
    LDA      X_REL_HI
    STA      WV_XH
    LDA      Y_REL_LO
    STA      WV_Y
    TXA
    PHA
    JSR      people_sprites
    PLA
    TAX
    TAY
    LDA      WV_XH                  ; the game's band: -7 to 255
    BEQ      @game
    CMP      #$FF
    BNE      @past
    LDA      WV_XL
    CMP      #$F9
    BCS      @game
@past:
    PLA                             ; this JSR's return: the loop's next person, X the person
    PLA
    JMP      NPC_NEXT
@game:
    JMP      NPC_GROUP

; The four sprites of person Y at WV_XL:WV_XH, WV_Y, as the game's $DCDD places them: 8 pixels
; apart, two rows (the overworld's from y, the other maps' from y - 4); those in a margin (the
; game draws those of high byte 0) on the second page. X and Y not kept.
people_sprites:
    JSR      PICTURE_PTR            ; $12/$13 and $6D, as the game's drawing
    JSR      LOAD_BANK3
    LDA      #$00
    LDX      MAP_TYPE
    BEQ      :+
    LDA      #$FC
:   CLC
    ADC      WV_Y
    STA      WV_SY
    LDA      #$00
    STA      WV_K4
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
    BNE      @next
    LDA      WV_HX                  ; the left margin: from 256 - M - 7
    CMP      WV_LV
    BCS      @margin
    BCC      @next
@right:
    LDA      WV_HX                  ; the right margin: below M
    CMP      WV_MO
    BCS      @next
@margin:
    LDA      WV_R                   ; asked for: drawn when within the 64 of the rotation
    INC      WV_R
    SEC
    SBC      WV_K
    BCS      :+
    ADC      WV_RL
:   CMP      #64
    BCS      @next
    LDA      WV_N
    CMP      #64
    BCS      @next
    JSR      sprite
@next:
    LDA      WV_K4
    CMP      #$01                   ; the second row 8 lines down
    BNE      :+
    LDA      WV_SY
    CLC
    ADC      #$08
    STA      WV_SY
:   INC      WV_K4
    LDA      WV_K4
    CMP      #$04
    BCC      @sprite
    RTS

; A sprite of the second page at WV_HX:WV_HH, WV_SY: picture sprite WV_K4 (its tile and
; attribute at ($12),2k and 2k+1, a follower's attribute as the game's $DD75 gives it).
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
    LDA      PICTURE_ID
    CMP      #$03
    BCS      @table
    STX      WV_T0
    JSR      PARTY_ATTR
    LDX      WV_T0
    BCS      @attr
@table:
    LDA      (PICTURE),Y
@attr:
    STA      PAGE2 + 2,X
    LDA      WV_HX
    STA      PAGE2 + 3,X
    LDA      WV_HH
    STA      PAGE2_HI,X
    INC      WV_N
    RTS

; Smooth scrolling (the component smooth_scroll): the wait for the NMI ($C1DC, in place of
; LDA #$00 / STA $6007), the frame's work done: the camera of the next picture, the player's
; place less the screen's offset (x 128, y 112; the step's scroll $05 moves with it), x and y in
; pixels. Only in the field (not the menus' screen, not a battle).
wide_smooth:
    LDA      MAP_TYPE
    CMP      #$FF
    BEQ      @none
    LDA      IN_BATTLE
    BNE      @none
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
    BNE      :+
@none:
    LDA      #$00
:   STA      REPORT
    LDA      #$00
    STA      $6007
    RTS

; Invincible (the component invincible), an enemy's Defeat or Sacrifice on a party member (bank
; 4 $AD63, in place of JSR $AF55, the death): as a Defeat the member resists (bank 4 $AD5A).
wide_defeat:
    LDA      #$40
    JMP      $9CE5

; Level select (the component level_select): the field loop's A test ($C707, in place of
; LDA $2F / LSR A; the carry and A as they leave them). Select newly pressed in the field (the
; buttons of the loop's last look kept; after a gap of 24 frames or more, a menu or a battle in
; between, Select only as held) takes the party to the next of the game's 7 save points through
; the game's own Return: its test (bank 6 $BF3A: refused in the dungeons, the towers and some
; castles), the save point's warp record and the ship moved there, the Return's sound, its warp
; ($D88F), then the field loop as after the spell's menu ($C712). The game's own save point ($48)
; is kept.
wide_level:
    LDA      FRAMES
    SEC
    SBC      WV_SEEN
    CMP      #24
    LDA      FRAMES
    STA      WV_SEEN
    LDA      JOYPAD
    BCC      :+
    STA      WV_PAD                 ; a gap: Select only as held
:   LDA      WV_PAD
    EOR      #$FF
    AND      JOYPAD
    AND      #IN_SELECT
    PHA
    LDA      JOYPAD
    STA      WV_PAD
    PLA
    BEQ      @done
    LDA      IN_BATTLE
    BNE      @done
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
    BCS      @done                  ; refused here
    LDA      #SND_RETURN
    JSR      PLAY_SOUND
    LDA      #$00
    JSR      WARP
    LDA      #$00                   ; as after the command menu ($C712)
    STA      MENU_OPEN
    PLA                             ; this JSR's return
    PLA
    JMP      FIELD_LOOP
@done:
    LDA      JOYPAD
    LSR
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Dragon Warrior II (USA) widescreen hack pack.

Usage: python -I tools/build.py <Dragon Warrior II (USA).nes> --pack <out.zxpk>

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
# The builds: (name, region, places moved from the USA's, wide.s defines).
BUILDS = {
    0x8C5A784E: (NAME, 'ntsc', {}, ()),
}
MOVED = {}                      # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 16
FIXED = 15


def fixed(address):
    """A place of the fixed bank, moved for the build being made."""
    return (FIXED, MOVED.get(address, address))


def layout():
    """The hooks, checks and aids of the build being made (MOVED set)."""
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
    (fixed(0xC476), 0x18), (fixed(0xC3AB), 0x0B),
    ((4, 0xAD56), 0x0B), ((6, 0xBF3A), 0x25), ((6, 0x8C51), 0x11),
]
# The aids: (component, label, label_fr, hooks).
AIDS = lambda: [
    # The people in the margins: the NMI's MMC1 refresh (the frame's settings: the margin, the
    # second page, the lines the drawing takes); the game's sprite page clear (the second page
    # with it); the people loop's x test (widened to the margins); its drawing (those past the
    # game's band, and the halves past the screen, on the second page); the joypad read's
    # end (a read made in the overclock, all 1s, keeps the last buttons).
    ('margin_enemies', 'People in the margins', 'Habitants dans les marges',
     [(fixed(0xC0C3), '20 0b c6', lambda s: jsr(s['wide_nmi'])),
      (fixed(0xC468), 'a2 00 a9 f0', lambda s: jsr(s['wide_pass'])),
      (fixed(0xDB41), 'a5 0e 18 69 07 85 0e a5 0f 69 00 f0 0a c9 01 d0 4c a5 0e c9 07 b0 46',
       lambda s: jsr(s['wide_band']) + b'\xf0\x12' + jmp(0xDB9E)),
      (fixed(0xDB91), '8a a8 20 cb dd', lambda s: jsr(s['wide_draw'])),
      (fixed(0xC48E), 'a6 0c 20 ab c3', lambda s: jsr(s['pad_guard_people']))]),
    # No slowdown: the NMI's bank switch to the sound ($C0C6): the overclock 255; the joypad
    # read's last bytes (a read made in the overclock keeps the last buttons).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements',
     [(fixed(0xC0C6), 'a9 03 20 d8 c3', lambda s: jsr(s['wide_clock'])),
      (fixed(0xC493), '86 0c 60', lambda s: jmp(s['pad_guard_clock']))]),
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
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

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
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]} ({crc:08X})'
    name, region, moved, defines = BUILDS[crc]
    MOVED.clear()
    MOVED.update(moved)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], name, region, defines)
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
