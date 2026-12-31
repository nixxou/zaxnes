# Metal Gear (USA): the widescreen hack

## 1. Identity

| | |
|---|---|
| Source ROM | *Metal Gear (USA)*, UNROM (mapper 2, the iNES header and the code agree: writes to `$FFD0 + n` map bank n), 128 KiB PRG, CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `817431EC` |
| Pack | `metalgear-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Other builds | Europe `84C4A12E`: `metalgear-europe-widescreen.zxpk` (PAL; the USA's code with the fixed bank's places moved). Japan `805F81BC` (the Famicom original): `metalgear-japan-widescreen.zxpk` (the USA's code with its Japanese text, every bank's places moved; the decoder's bank 4 tables moved too). The *Metal Gear Solid* collection's USA build was not found locally: not done |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`); three places for the widescreen's core (the fixed bank's `$C0AA` and `$D824`, bank 0's `$A7BA`); one to seven places for each aid; nothing in the game's free space |
| Disassembly | `disasm/zaxnes-local/` (made locally from this ROM, see its `SOURCE.txt`; many tables there are decoded as code: the study used its own disassembly of those bytes) |

## 2. The game

- **Banks.** Bank 7 is fixed at `$C000`; `$C942`/`$C946`/`$C94A` map banks 4/5/6 (`$C94C`: the bank before kept in `$27`, the bank number being the byte at `$8000` of each bank).
- **Frame.** The whole game runs in its NMI (`$C06C`); the reset ends in `JMP $C069` to itself, the idle loop (`idle_loop` in the catalogue). The NMI: OAM DMA, the PPU uploads (`$D492`), the scroll (`$C0D7`: x `$FD` = 0, y `$FC` = `$F8`), the pad's first read (`$FF00`), bank 6 (`$C94A`), the sound (`$933C`), the sprite build for the next frame (`$D2E2`), the pad's second read (`$FF26`), the frame's logic (`$C104`, the mode `$10`'s handler: 5 in play, 8 the room change).
- **The pad.** Read twice a frame and the two reads ANDed (`$FF00`): the newly pressed buttons `$F5`, the held ones `$F7` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up 8, Down 4, Left 2, Right 1). The sound plays DPCM samples; a pad read that meets a sample fetch loses a bit (the console does it too), so the hack must add no cycle before those reads (see 3.1 and 5).
- **Rooms.** The map is a set of rooms of one screen (`$30`); the screen never scrolls. A room is entered by walking off an edge (`$E692`, the next room from bank 4 `$8120`/`$81F7`: the exits at word `$8B30 + 2 r`, `$8C30 + (2 r & $FF)` from `$80`, byte 0 up, 1 down, 2 left, 3 right, `$FF` none; rooms `$80`-`$CF` have no walking exits), a door (`$8185`) or a lift (`$8161`). The room change (mode 8, its steps at `$07CE`, `$C460`): the palette, the background's tiles into CHR-RAM `$0000` (from `$FE00 + r` bits 0-1 and `$FD00 + r` bits 6-7), the sprites' patch at `$1C50` (bank `$FE00` bits 2-3, `$FD00` bits 0-4; eight rooms get another set, `$C9B5`), the room built into `$0400`-`$06FF` (`$D930`) and copied to the nametable `$2000` rows 0-23, its attributes (`$0700`) to `$23C0`. The status bar is rows 24-29; with the y scroll `$F8` the first 8 lines show row 31.
- **A room's tiles.** 48 metatiles of 32 x 32 pixels, 8 a row: bank 5, word `$8001 + 2 r` (`$8101 + 2 (r - $80)`), `$DA25`; a metatile's 16 tiles at bank 4 word `$8003 + 2 s` + 16 m, `s` = bits 4-6 of `$FE00 + r`; its attribute byte (the whole 32 x 32 cell) at bank 4 word `$800F + 2 s` + m.
- **Objects.** At the room's entry the game clears every slot (`$C673`: `$0300`-`$037F`; `$C67F`: `$98`-`$D9`), then makes the room's objects from its list (bank 4 `$801C`: word `$8592 + 2 r`, `$8692` from `$80`, none from `$D9`; a kind byte for the whole list, bit 7 none, then entries id, x, y until `$FF`). Each takes an object slot 0-7 (sprite slots 8-15: metasprite `$0308`, y `$0328`, x `$0348`, attributes `$0368` = 2; kind `$98`, id `$A0`), its metasprite `$80E8 + kind` (kinds 5 and 6 by their id, `$80C6`/`$80D7`). `$80F2` leaves out the entries near the edge Snake walks in by (in from the left: x up to `$11`; from the right: x past `$DE`; the same up and down). Objects are 8-bit room coordinates; a guard walks his path (`$C82E`) or chases Snake, clamped to the room (`$DEC8`).
- **The alarm.** With the alarm `$40` on, the objects' loop (`$DAB8`) fills an empty slot 0-3 every 26 frames (`$1A`) with a soldier (bank 0 `$A765`): at one of the room's two places (table `$A7C4`, picked by Snake's x), many at the left or right edge (x `$00`-`$08`, `$EF`-`$F2`), others at a door above or below. This is the game's generator.
- **Sprites.** `$D2E2` draws the 32 sprite slots through `$CA5F` (the metasprites at `$CBBB`/`$CCBB`) into the OAM page, rotating it when it is full (`$D37B`, `$3E`).
- **Snake.** His life `$6D` (0: death, `$D7ED`). It drops at an enemy's touch (`$EAE2`; kinds 2 and 4 set it to 0, `$EAF9`), at a bullet (`$F231`), on two floors every 16 and 32 frames (`$E61B`, `$E9E2`), at bank 3's hit (`$B889`), and two traps of bank 0 set it to 0 (`$B6F5`, `$B97D`). A timer's end sets it to 0 too (bank 0 `$BF62`, the countdown `$07D7`/`$07D8`). His shots are removed at the room's edges (`$F10C`: x below 8 or from `$F8`; y below 8 or from `$C8`).
- **Select** in play opens the equipment screen (`$D7FB`). The game's four attract demos start Snake in rooms `$91`, `$2B`, `$43`, `$80` at the places of `$D6EC` (`$D647`, mode 2).

## 3. The hack

### 3.1 The frame (core and components)

The core group is only the reset vector (`$FFFC`) and the checks: `wide_boot` asks for the most margin the decoder fills (248; the extension gives the host's when it is less) and goes on to the game's reset, its 21 cycles a multiple of the reset's `$2002` wait (7 cycles; Japan has no wait, 9 cycles, a multiple of the idle loop's 3). A state made without the pack gets the same ask from the host (`margin_at_reset`). Every hook that runs in a frame is its option's own component, applied only while the option is on, so with every option off no code of the hack runs in a frame and the game is the original byte for byte (5):

- `margin_enemies`: the NMI's call of the frame's logic (`$C0AA`), after the sprite build and the pad's second read: `wide_draw` asks for the host's margin, builds the pictures once a room and writes the frame's overclock (255 with `no_slowdown`, 96 lines on a frame that builds the pictures, else 0).
- `margin_edge_spawns`: the generator's last stores (bank 0 `$A7BA`), the play routine's call of the objects (`$D824`) and the NMI's release of its lock after the logic (`$C0AD`, `LDA #$00 / STA $13`): `wide_late` draws the walkers after the frame's work and writes the overclock again (the value of the guards' hook if it ran, else 0 or 255; 12 lines more a walker), so it is written every frame, 0 when nothing needs it; it also takes the pictures away if the guards' option went off.
- `no_slowdown`: the NMI's call of the bank switch (`$C09E`): 255 each frame, the pictures and walkers taken away if their options are off.

When an option is turned off the core clears the overclock (its hooks are gone).

`wide_draw` takes the NMI's call of the frame's logic (`$C0AA`), after the sprite build and the pad's second read. With a margin of 0, or the guards' option off and nothing left to undo, it only goes on to the game's logic: 27 cycles, a multiple of 3, so the next NMI finds the idle loop (`JMP $C069`) at the same point; the pad reads keep their cycles, and the game stays the original (5). Otherwise it asks for the host's margin, builds the pictures, draws the walkers and sets the overclock (255 with `no_slowdown`, else none, 96 lines on a frame that builds the pictures, 12 a walker).

### 3.2 The margins (A1)

The decoder (`wide_decode/metalgear.rs`) draws the rooms left and right of the room in play, from the game's own data as `$D930` builds them: their metatiles, tiles and attributes. A room beside is drawn only when the game has a walking exit there and its background's tiles and palette are the room in play's (CHR-RAM holds one set: 121 of the 134 left and right exits). The playfield's rows get margins only while the screen shows the room in play (5 in 6 of the room's model tiles other than the blank `$00`, every other column, against the nametable; a message box over a few rows still leaves them; the blank tiles are left out because rooms `$2D` and `$2E` are 336 and 384 of 384 blank, and a blank screen between two rooms matched them): a room being drawn, the title, the menus and the radio keep empty margins, and so does the status bar. A row-by-row test first gave the title's blank top row the margins of room 0's sky row. The decoder reads only the room `$30` and the ROM: the game keeps no room state in RAM that changes its tiles (only `$D930` writes `$0400`-`$06FF`).

### 3.3 The guards of the rooms beside (A2, `margin_enemies`; A3's tint, `margin_freeze_tint`)

`wide_pictures` (once a room, its first frame in play, or when the margin or the tint changes) reads the lists of the rooms the margins show (bank 4, the game's `$801C` data, with `$80F2`'s rule for the side Snake would walk in by), draws each object with the game's own metasprite draw (`$CA5F`, bank 6 mapped as at the game's sprite build) into the OAM page (kept and put back, with `$80`-`$97`, `$27` and the bank), and copies its sprites that fall in that margin to the extension's second page (sprites 0-39), with their high bytes, grey with the tint. An object whose sprite tiles are the room beside's own patch (`$C5` up) when the room in play has another is left out. They stay still where the game makes them: when Snake walks in, the game makes that room's objects at those places.

### 3.4 Edge spawns (A5, `margin_edge_spawns`)

`wide_spawn` takes the generator's last stores (bank 0 `$A7BA`). A soldier the game made at the left (x below 9) or right edge (x from `$EF`) is held: his slot keeps the kind 8 (whose handler is the RTS `$DAD9`, and the generator sees the slot taken), out of play (y `$E0`, metasprite 0, as `$E382` takes an object away). `wide_objs` (the play routine's call of the objects, `$D824`, so they walk when the game's objects run) walks him in a pixel a frame (the soldiers' pace) from E pixels past the edge (E = the margin, 64 at most) and hands him back where the game made him (kind, y and metasprite put back); `walkers_draw` draws him walking (the game's soldier metasprites `$24`-`$27`) on the second page's sprites 40-63. All are handed back at once if the margin goes to 0, or the option off while `no_slowdown` is on (its hook hands them back; without it, a soldier walking in when the option goes off stays out of play until the room changes, as with a state loaded without the pack); another room's are forgotten (the game cleared its slots). The soldiers are the game's, made at its times: each enters later by E frames.

### 3.5 The aids

- **Invincible** (bytes only): the life kept at every damage of 2: the touch test's five instructions (`$EADA`: no instant kill, no `DEC $6D`), the bullet's `DEC $6D / BPL` made `JMP $F246` (its path for a life left), the two floors' and bank 3's `DEC $6D` made NOPs, bank 0's gas rooms (`$B487`, every 32 frames, rooms `$1D`, `$5E`, `$60`-`$62`, `$64`, `$65`, `$70`, `$72`, unless the gas mask `$3A` = `$0A` is worn) and its floors with sound `$27` (`$BA5E`, every 16 frames, rooms `$10`, `$25`, `$28`, `$6E`, `$74`): their `DEC $6D / BPL` made `LDA $6D / BPL` (the life kept path taken), bank 0's two traps' `STA $6D` made NOPs. The escape timer still kills: its end (`$BF62`) sets the life to 0, as the option's label says.
- **No slowdown**: the NMI's call of the bank switch (`$C09E`): overclock 255 each frame.
- **Warp** (`level_select`): the game has no stages, so a warp through the game's own room change: in play, with Left or Right held, Select pressed (newly pressed `$F5`, so one warp a press) goes to the next or previous of the five places the game itself starts Snake in (the new game's room 0, and its demos' rooms `$91`, `$2B`, `$43`, `$80` at their places): `$30`, `$35`/`$36` and the mode 8, as the demos' start does (`$D66D`), the play routine left as its own RTS would. Select alone still opens the equipment screen. The story's flags are not changed: a place reached early is as walked to.

Not here, for this game:

- **Guards awake in the margins** (`margin_freeze` off): the game runs one room at a time: at each room's entry it clears every slot (`$C673`, `$C67F`) and makes that room's objects anew at their start places (`$801C`). A guard of a room beside never acts in the original; awake, he would act in a room the game does not run, and be put back at his start when Snake walks in. The pictures are that room's guards as the game will make them: always still, so there is no `margin_freeze` bit to turn off.
- **Snake's attacks reaching the margins** (`snake_attacks_4_3`): his shots are removed at the room's edges (`$F10C`, `$F126`), which are the screen's: past them is a room the game does not run, whose guards are pictures, and the held soldiers are out of play until they reach the room. There is nothing to hit there. Live soldiers in the margins would take what the game has not: a 16-bit x for every object (its x, the guards' paths `$C82E` and the clamp `$DEC8` are 8-bit room coordinates), the hits and touches tested on it (`$EADA`, `$F10C`), and a second room's objects run beside the first.
- **The reserve and the slotless sleepers** (`margin_reserve`, `margin_freeze_slotless`): the margins' guards take no game slot (pictures from the hack's records on the second page), so the game's own objects always get their slots; a held soldier keeps the one slot the generator gave him, as the original's soldier does (a free slot there would let the generator make one more).
- **Smooth scrolling**: the screen never scrolls: x is 0, y `$F8`, a room change blanks the screen and draws the next one. The scroll moves only for a shake (bank 0 `$B40B`, y by a few lines) and the transition's row copy (bank 1 `$B7F0`); there is no camera to report.

With every option off or a margin of 0 the game is the original (5).

A state saved while a held soldier walks in and loaded without the pack keeps that soldier out of play until the room changes.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the guards and objects of the rooms beside drawn in the margins, still until Snake walks in |
| `invincible` | 1 | off | Snake loses no life (touch, bullets, floors, gas, traps); the escape timer still kills |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `level_select` | 4 | off | warp: Left / Right held, Select in play: the next / previous of the game's five start places |
| `margin_freeze_tint` | 6 | off | the still guards of the margins drawn grey |
| `margin_edge_spawns` | 8 | on | the alarm's soldiers made at a room's left or right edge come in from the widescreen edge |

## 5. Checks

- **The decoder**: 18 rooms (outdoor, buildings, the desert loop `$D0`, rooms `$80`-`$CF`) entered with the game's room change: the room in play's model against the nametable, 768 of 768 tiles and 48 of 48 attribute bytes in each; the margins continuous with the centre at 128 and 248 (rooms 0, 6, `$D0`), empty past a room with no exit.
- **The pictures**: room `$D0` (four objects a side) at margins 128 and 248: each object in the margin of its x; room 0's right margin at 248 shows room 6's guard where the game makes him when Snake walks in, next to the truck. The second page's 32 sprites read back.
- **Edge spawns**: room 3 with the alarm on: the three soldiers the game makes at x `$EF` held at x `$12F`, walking in a pixel a frame, handed back at `$EF` 64 frames later (kind 1, y `$28`); the soldiers made (`$07CB` = 3) and Snake's life the same with the option off; all handed back by frame 600. With the guards' option off and the edge spawns on (a state made without the pack), the walker is drawn in the margin.
- **Invincible**: room 6 with the alarm on, 2400 frames: the life stays 5; without, it drops to 0 and the game ends (mode 6). The gas room `$1D` at margin 128: 5 kept to frame 600 (without: 0 by frame 300 and the game over); the floor room `$10`: 5 kept (without: 0 and the game over). The same in Europe and Japan (their places `$B487`/`$BA5E` and `$B692`/`$BC63`).
- **Warp**: Right held, Select: room `$91` (Snake at x `$68`, y `$9E`), again: room `$2B`.
- **Parity**: from power-on, 6000 frames with the pad (Start at frames 100, 250, 400 and 550, Right held from 700 to 1000, through the first room build and into room 6), the pack with every option off at margins 0 and 128 against the ROM without it: the whole RAM, stack included, identical at frames 783, 1000, 2000, 3000, 4000, 5000 and 6000 (USA); the same at 2000, 4000 and 6000 for Europe and Japan at margin 128. An earlier pack whose frame hook ran with its option off (27 cycles at `$C0AA`, 9 at `$D824`) put a lag frame in the first room build (`$12` one behind at frame 783) and 27 to 54 bytes apart every 1000 frames: every frame hook is now in its option's component.
- **CPU time**: 2400 frames from power-on through rooms 0 and 6 at margin 248 with the pictures, no_slowdown off: the frame counter `$12` the original's at every 600 frames, also with no overclock of the hack's own (a build falls in the room change's slack). The walkers' draw cost two lag frames over 1050 frames of an alarm without overclock; with 12 lines a walker the counter is the original's at frames 600 and 1200.
- **Europe**: every part found (the reset vector, and every component's places); the first room with its right margin and room 6's guard there at 248.
- **Japan**: every part found; room 0 with room 6 and its guard in the right margin at 248 (the room's model, with Japan's tables, matching the screen); the warp to room `$91`; room 3's alarm soldiers held at the wide edge and handed back at x `$EF`.
- **The title and menus**: no margin pixel on the title at 248; room `$2D`'s blank transition gets no margins, the room in play does.

Not checked: the remaining rooms' pictures one by one (the rule is the game's list for every room); the lifts' and doors' rooms beside (they have no walking exits); the owner's movies (none for this game).

## Appendices

### A. `src/wide.s`

```asm
; Metal Gear (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM). Its registers and
; RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/metalgear.rs): the rooms left
; and right of the one in play, from the game's room data.
;
; The whole game runs in its NMI ($C06C); the reset ends in JMP $C069 to itself, the idle loop.
; The core's hooks:
; - the NMI's call of the sprite build: the margin asked for, the overclock, the guards of the
;   rooms beside drawn in the margins (bit 0, margin_enemies), still pictures on the extension's
;   second sprite page built once for each room entered (sprites 0-39), and the alarm's soldiers
;   walking in from a margin (sprites 40-63);
; - the alarm's generator (bank 0 $A7BA): a soldier made at the room's left or right edge is held
;   at the wide edge and walks in (bit 8, margin_edge_spawns);
; - the play routine's call of the objects ($D824): the held soldiers' walk, each handed to the
;   game where it made him.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: the margin asked for
MAX_MARGIN      = 248           ; the most the decoder fills on each side
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page shown; bit 1: sprites past 128
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' x high bytes at +4n, their flags at +4n+1

LAYOUT_PAGE2    = $06           ; the second page shown (bit 2), sprites free of the extents (bit 1)
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_EDGE        = $01           ; bit 8 (the second byte): margin_edge_spawns
FLAG_TINT       = $01           ; a sprite's flag: drawn grey

.ifdef NOLINES
HACK_LINES      = 0             ; a test build: no overclock of the hack's own
.else
HACK_LINES      = 96            ; the CPU time a room's pictures or the walkers take, at most
.endif
STATIC_END      = 160           ; the pictures: the second page's sprites 0-39
EDGE_MAX        = 64            ; how far out a soldier of the alarm starts, at most

; The game.
.if .defined(JAPAN)
SPRITE_BUILD    = $D2E8         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
SPRITE_BUILD    = $D2E1         ; Metal Gear (Europe): moved
.else
SPRITE_BUILD    = $D2E2         ; the NMI's sprite build (the OAM page the next DMA sends)
.endif
.if .defined(JAPAN)
OBJECTS         = $DAC3         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
OBJECTS         = $DAA6         ; Metal Gear (Europe): moved
.else
OBJECTS         = $DAB8         ; the play routine's objects (each slot's handler, the generator)
.endif
.if .defined(JAPAN)
META_DRAW       = $CA65         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
META_DRAW       = $CA5E         ; Metal Gear (Europe): moved
.else
META_DRAW       = $CA5F         ; draws metasprite ($88) at x $82, y $81, attributes $80 from OAM $84
.endif
.if .defined(JAPAN)
META_LO         = $CBC1         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
META_LO         = $CBBA         ; Metal Gear (Europe): moved
.else
META_LO         = $CBBB         ; the metasprites' addresses, ids $00-$7F
.endif
.if .defined(JAPAN)
META_HI         = $CCC1         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
META_HI         = $CCBA         ; Metal Gear (Europe): moved
.else
META_HI         = $CCBB         ; ids $80-$FF
.endif
META_LEFT       = $24           ; a soldier walking left (and $25), right ($26, $27)
META_RIGHT      = $26
.if .defined(JAPAN)
BANK4           = $C948         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
BANK4           = $C948         ; Metal Gear (Europe): moved
.else
BANK4           = $C942         ; maps bank 4 at $8000 ($27 the bank before)
.endif
.if .defined(JAPAN)
BANK6           = $C950         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
BANK6           = $C950         ; Metal Gear (Europe): moved
.else
BANK6           = $C94A         ; maps bank 6 (the NMI's bank at the sprite build)
.endif
BANK_BEFORE     = $27
MODE            = $10           ; the game's mode: 5 in play
MODE_PLAY       = $05
ROOM            = $30           ; the room in play
ROOM_FLAGS      = $FE00         ; per room: bits 0-1 the background's tiles, 2-3 the sprites' bank
ROOM_SETS       = $FD00         ; per room: bits 6-7 the background's set, 0-4 the sprites' patch
.if .defined(JAPAN)
EXITS           = $8B66         ; Metal Gear (Japan): moved
.else
EXITS           = $8B30         ; bank 4: per room, the address of its exits (2 left, 3 right)
.endif
.if .defined(JAPAN)
EXITS_HI        = $8C66         ; Metal Gear (Japan): moved
.else
EXITS_HI        = $8C30         ; rooms from $80 (the index 2 r & $FF)
.endif
.if .defined(JAPAN)
LISTS           = $85C8         ; Metal Gear (Japan): moved
.else
LISTS           = $8592         ; bank 4: per room, the address of its objects' list
.endif
.if .defined(JAPAN)
LISTS_HI        = $86C8         ; Metal Gear (Japan): moved
.else
LISTS_HI        = $8692
.endif
.if .defined(JAPAN)
KIND_META       = $811D         ; Metal Gear (Japan): moved
.else
KIND_META       = $80E8         ; bank 4: the metasprite of an object of each kind
.endif
.if .defined(JAPAN)
ITEM_IDS        = $80FB         ; Metal Gear (Japan): moved
.else
ITEM_IDS        = $80C6         ; bank 4: kinds 5 and 6, the ids (17) and their metasprites
.endif
.if .defined(JAPAN)
ITEM_META       = $810C         ; Metal Gear (Japan): moved
.else
ITEM_META       = $80D7
.endif
EXIT_LEFT       = 2
EXIT_RIGHT      = 3
SPR_PATCH       = $C5           ; sprite tiles from $C5 ($1C50) are the room's own patch
PTR             = $96           ; the hack's pointer (zero page, saved and restored)
NMI_LOCK        = $13           ; the NMI's lock, released at its end
.if .defined(JAPAN)
BANK_Y          = $C952         ; Metal Gear (Japan): maps bank Y ($27 the bank before)
RESET_GO        = $C001         ; the reset (no wait for the PPU)
.elseif .defined(EUROPE)
BANK_Y          = $C952         ; Metal Gear (Europe): moved
RESET_GO        = $C002         ; the reset after its CLD and SEI
.else
BANK_Y          = $C94C         ; maps bank Y ($27 the bank before)
RESET_GO        = $C003         ; the reset after its CLD and SEI
.endif
.if .defined(JAPAN)
GAME_LOGIC      = $C0F1         ; Metal Gear (Japan): moved
.elseif .defined(EUROPE)
GAME_LOGIC      = $C10E         ; Metal Gear (Europe): moved
.else
GAME_LOGIC      = $C104         ; the NMI's call of the frame's logic (the game's mode handler)
.endif
PAD_NEW         = $F5           ; the buttons pressed this frame (after $FF00)
PAD_HELD        = $F7           ; the buttons held
PAD_SELECT      = $20
PAD_LEFT        = $02
PAD_RIGHT       = $01
MODE_ROOM       = $08           ; mode 8: the room change ($C348), its step $11 from 0
MODE_STEP       = $11
SNAKE_X         = $35           ; Snake's place at a room's entry
SNAKE_Y         = $36
WARPS           = 5
OBJ_KIND        = $98           ; per object slot 0-7: its kind (0 none; 8 does nothing: $DAD9)
OBJ_TILE        = $0308         ; its metasprite, y, x, attributes
OBJ_Y           = $0328
OBJ_X           = $0348
OBJ_ATTR        = $0368
SOLDIERS        = $07CB         ; the alarm's soldiers made, counted
KIND_IDLE       = $08
OUT_OF_PLAY     = $E0           ; the y the game gives an object it takes away ($E382)

; The hack's RAM ($5200 up outside the zone).
WV_M            = EXT + $200    ; the margin of this frame
WV_ON           = EXT + $201    ; the pictures are shown
WV_ROOM         = EXT + $202    ; the room, margin and tint the pictures were built for
WV_BM           = EXT + $203
WV_BT           = EXT + $204
WV_SIDE         = EXT + $205    ; the side being built: its exit (2 left, 3 right)
WV_N            = EXT + $206    ; the second page's next sprite (4 n)
WV_COUNT        = EXT + $207    ; the pictures' sprites placed
WV_NB           = EXT + $208    ; the room beside
WV_IX           = EXT + $209    ; the list's next entry
WV_KIND         = EXT + $20A    ; the list's kind of objects
WV_SKEY         = EXT + $20B    ; 1: the room beside has the room in play's sprite tiles
WV_ID           = EXT + $20C    ; the entry: its id, x, y
WV_X            = EXT + $20D
WV_Y            = EXT + $20E
WV_LPLO         = EXT + $20F    ; the list's address
WV_LPHI         = EXT + $210
WV_SHI          = EXT + $211    ; a sprite's x high byte
WV_B27          = EXT + $212    ; the game's $27, kept
WV_CLASS        = EXT + $213    ; the room in play's sprite set class
WV_WARP         = EXT + $214    ; the level select's last warp (0-4)
WV_BH           = EXT + $215    ; the object's x high byte (the sprites' base)
WV_INROOM       = EXT + $216    ; 1: a sprite on the screen is kept (the walkers)
WV_WSHOWN       = EXT + $217    ; the walkers' sprites are on the second page
WV_HOLDS        = EXT + $218    ; how many soldiers are held
WV_HROOM        = EXT + $219    ; the room they are held in
WV_BUSY         = EXT + $21A    ; WV_ON, WV_WSHOWN or WV_HOLDS: the core's hook has work
WV_E            = EXT + $21B    ; how far out this soldier starts
WV_WX           = EXT + $21C    ; the walker being drawn
WV_CLKSET       = EXT + $21D    ; the guards' hook set the overclock this frame
WV_BANK         = EXT + $21E    ; the bank mapped at the walkers' draw
WV_ZP           = EXT + $220    ; $80-$97 kept while sprites are drawn
WV_HK           = EXT + $240    ; per slot 0-3: the held soldier's kind (0: none)
WV_HX           = EXT + $244    ; its x on 16 bits
WV_HH           = EXT + $248
WV_HT           = EXT + $24C    ; the x the game made it at
WV_HD           = EXT + $250    ; its way: 1 right, $FF left
WV_HY           = EXT + $254    ; the y and metasprite the game gave it
WV_HTILE        = EXT + $258
WV_OAM          = EXT + $500    ; the game's OAM page kept while sprites are drawn

.segment "CODE"
.org $2000

; The reset (core: the vector at $FFFC points here instead of the game's reset): the margin
; asked for once, the most the decoder fills (the extension gives the host's when it is less),
; then the game's reset. The game's waits poll $2002 every 7 cycles: the hack's path takes 21
; cycles more than the game's (a multiple of 7), so the waits end on the game's own cycle (the
; Japanese build has no wait: 9 cycles, a multiple of the idle loop's 3), and the game runs as
; without the hack from there. Nothing of the hack runs in a frame unless one of its options is
; on: each option's code is its own component, applied only while it is on.
wide_boot:
.ifndef JAPAN
    CLD
    SEI
.endif
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
.ifndef JAPAN
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
.endif
    JMP      RESET_GO

; The guards in the margins (the component margin_enemies): the NMI's call of the frame's logic
; ($C0AA, in place of JSR $C104), after the sprite build and the pad's second read: the margin
; asked for, the pictures of the rooms beside (built once a room) and the overclock (255 with
; no_slowdown, else none or the time of a build), then the game's logic.
wide_draw:
    JSR      wide_play
    JMP      GAME_LOGIC

wide_play:
    LDA      WIDE_HOST
    STA      WIDE_REQ
    STA      WV_M
    LDA      #$00
    JSR      set_clock
    LDA      #$01
    STA      WV_CLKSET
    LDA      WV_M
    BEQ      @off
    LDA      MODE
    CMP      #MODE_PLAY
    BNE      @off
    LDA      ROOM
    CMP      WV_ROOM
    BNE      @build
    LDA      WV_M
    CMP      WV_BM
    BNE      @build
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    CMP      WV_BT
    BNE      @build
    LDA      WV_ON
    BNE      @done
@build:
    LDA      #HACK_LINES
    JSR      set_clock
    JSR      wide_pictures
    LDA      #$01
    STA      WV_ON
@done:
    JMP      set_layout
@off:
    JSR      pictures_off
    JMP      set_layout

; The pictures taken away (their sprites hidden) if shown.
pictures_off:
    LDA      WV_ON
    BEQ      @done
    LDA      #$00
    STA      WV_ON
    JSR      static_hide
@done:
    RTS

; The overclock A, or 255 with no_slowdown on (its own hook writes 255 earlier in the frame).
set_clock:
    STA      WIDE_OVERCLOCK
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @done
    LDA      #$FF
    STA      WIDE_OVERCLOCK
@done:
    RTS

; The alarm's soldiers walking in (the component margin_edge_spawns): the NMI's release of its
; lock after the frame's logic ($C0AD, in place of LDA #$00 / STA $13): the overclock written for
; the frame (the guards' hook's value if it ran, else none or 255; 12 lines more a walker), the
; held soldiers drawn walking (bank 6 mapped for the metasprites, the game's bank put back) or
; taken away out of play or in another room, the guards' pictures taken away if their option went
; off, then the game's instructions.
wide_late:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BNE      @clock
    JSR      pictures_off
@clock:
    LDA      WV_CLKSET
    BNE      @set
    LDA      #$00
    JSR      set_clock
@set:
    LDA      #$00
    STA      WV_CLKSET
    LDA      WIDE_HOST
    BEQ      @none
    STA      WV_M
    LDA      WV_HOLDS
    BEQ      @none
    JSR      walk_lines
    LDA      BANK_BEFORE
    STA      WV_B27
    LDA      $8000
    STA      WV_BANK
    JSR      BANK6
    JSR      walkers_draw
    LDY      WV_BANK
    JSR      BANK_Y
    LDA      WV_B27
    STA      BANK_BEFORE
    JMP      @layout
@none:
    JSR      walkers_hide
@layout:
    JSR      set_layout
    LDA      #$00
    STA      NMI_LOCK
    RTS

; The walkers' overclock: 12 scanlines for each (the time their draw takes), added to the frame's
; (none with 255).
walk_lines:
    LDA      WIDE_OVERCLOCK
    CMP      #$FF
    BEQ      @done
    LDA      WV_HOLDS
    ASL      A
    ASL      A
    STA      WV_E
    ASL      A
    CLC
    ADC      WV_E
    CLC
    ADC      WIDE_OVERCLOCK
    STA      WIDE_OVERCLOCK
@done:
    RTS

; The second page shown while it holds pictures or walkers; WV_BUSY kept.
set_layout:
    LDA      WV_ON
    ORA      WV_WSHOWN
    BEQ      @set
    LDA      #LAYOUT_PAGE2
@set:
    STA      WIDE_LAYOUT
busy_flag:
    LDA      WV_ON
    ORA      WV_WSHOWN
    ORA      WV_HOLDS
    STA      WV_BUSY
    RTS

; The pictures' sprites hidden (the second page's 0-39).
static_hide:
    LDX      #$00
@hide:
    LDA      #$F8
    STA      PAGE2,X
    INX
    INX
    INX
    INX
    CPX      #STATIC_END
    BNE      @hide
    RTS

; The walkers' sprites hidden (the second page's 40-63).
walkers_hide:
    LDA      WV_WSHOWN
    BEQ      @done
    LDX      #STATIC_END
@hide:
    LDA      #$F8
    STA      PAGE2,X
    INX
    INX
    INX
    INX
    BNE      @hide
    LDA      #$00
    STA      WV_WSHOWN
@done:
    RTS

; The pictures of the rooms left and right: each object of their lists drawn by the game's
; metasprite draw into the OAM page (kept and put back), then copied to the second page with the
; high bytes of x of the margin it is in.
wide_pictures:
    LDA      ROOM
    STA      WV_ROOM
    LDA      WV_M
    STA      WV_BM
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    STA      WV_BT
    JSR      keep_zp
    LDA      BANK_BEFORE
    STA      WV_B27
    LDX      #$00
@os:
    LDA      $0200,X
    STA      WV_OAM,X
    INX
    BNE      @os
    JSR      BANK4
    LDA      ROOM
    JSR      sprite_class
    STA      WV_CLASS
    LDA      #$00
    STA      WV_N
    STA      WV_COUNT
    STA      WV_INROOM
    LDA      #EXIT_LEFT
    STA      WV_SIDE
    JSR      wide_side
.ifndef ONLYLEFT
    LDA      #EXIT_RIGHT
    STA      WV_SIDE
    JSR      wide_side
.endif
    LDX      WV_N                   ; the rest of the pictures' sprites hidden
@hide:
    CPX      #STATIC_END
    BEQ      @full
    LDA      #$F8
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    STA      PAGE2_HI + 1,X
    INX
    INX
    INX
    INX
    BNE      @hide
@full:
    JSR      BANK6
    LDA      WV_B27
    STA      BANK_BEFORE
    LDX      #$00
@or:
    LDA      WV_OAM,X
    STA      $0200,X
    INX
    BNE      @or
    JMP      put_zp

; $80-$97 kept and put back around the game's metasprite draw and the hack's pointer.
keep_zp:
    LDX      #$17
@keep:
    LDA      $80,X
    STA      WV_ZP,X
    DEX
    BPL      @keep
    RTS

put_zp:
    LDX      #$17
@put:
    LDA      WV_ZP,X
    STA      $80,X
    DEX
    BPL      @put
    RTS

; A's class of sprite tiles: the rooms the game gives an extra sprite set ($C9B5): 1 or 2, else 0.
sprite_class:
    CMP      #$0E
    BEQ      @one
    CMP      #$1B
    BEQ      @one
    CMP      #$1F
    BEQ      @one
    CMP      #$48
    BEQ      @one
    CMP      #$1C
    BEQ      @one
    CMP      #$18
    BEQ      @one
    CMP      #$53
    BEQ      @two
    CMP      #$C1
    BEQ      @two
    LDA      #$00
    RTS
@one:
    LDA      #$01
    RTS
@two:
    LDA      #$02
    RTS

side_none:
    RTS

; The room beside on side WV_SIDE (bank 4 mapped): its objects drawn into the second page, when
; the game has a room there, shown in the margin (the background's set the same, $81F7's walking
; exits) and with a list of objects.
wide_side:
    LDA      ROOM
    CMP      #$80
    BCC      @table
    CMP      #$D0
    BCC      side_none              ; rooms $80-$CF: no walking exits
@table:
    ASL      A
    TAX
    BCS      @high
    LDA      EXITS,X
    STA      PTR
    LDA      EXITS + 1,X
    STA      PTR + 1
    JMP      @exits
@high:
    LDA      EXITS_HI,X
    STA      PTR
    LDA      EXITS_HI + 1,X
    STA      PTR + 1
@exits:
    LDY      WV_SIDE
    LDA      (PTR),Y
    CMP      #$FF
    BEQ      side_none
    CMP      #$D9                   ; no lists from $D9 ($801C)
    BCS      side_none
    STA      WV_NB
    TAX
    LDY      ROOM
    LDA      ROOM_FLAGS,X           ; the background's set: the decoder's rule
    EOR      ROOM_FLAGS,Y
    AND      #$03
    BNE      side_none
    LDA      ROOM_SETS,X
    EOR      ROOM_SETS,Y
    AND      #$C0
    BNE      side_none
    LDA      #$00                   ; the sprites' tiles: the room in play's or not
    STA      WV_SKEY
    LDA      ROOM_FLAGS,X
    EOR      ROOM_FLAGS,Y
    AND      #$0C
    BNE      @list
    LDA      ROOM_SETS,X
    EOR      ROOM_SETS,Y
    AND      #$1F
    BNE      @list
    TXA
    JSR      sprite_class
    CMP      WV_CLASS
    BNE      @list
    LDA      #$01
    STA      WV_SKEY
@list:
    LDA      WV_NB
    ASL      A
    TAX
    BCS      @lhigh
    LDA      LISTS,X
    STA      WV_LPLO
    LDA      LISTS + 1,X
    STA      WV_LPHI
    JMP      @kind
@lhigh:
    LDA      LISTS_HI,X
    STA      WV_LPLO
    LDA      LISTS_HI + 1,X
    STA      WV_LPHI
@kind:
    LDA      WV_LPLO
    STA      PTR
    LDA      WV_LPHI
    STA      PTR + 1
    LDY      #$00
    LDA      (PTR),Y
    BMI      @none
    CMP      #$0A
    BCS      @none
    STA      WV_KIND
    LDA      #$01
    STA      WV_IX
@entry:
    LDA      WV_LPLO
    STA      PTR
    LDA      WV_LPHI
    STA      PTR + 1
    LDY      WV_IX
    LDA      (PTR),Y
    CMP      #$FF
    BEQ      @none
    STA      WV_ID
    INY
    LDA      (PTR),Y
    STA      WV_X
    INY
    LDA      (PTR),Y
    STA      WV_Y
    INY
    STY      WV_IX
    LDA      WV_SIDE                ; the game's rule at the entry ($80F2): walking left in, no
    CMP      #EXIT_LEFT             ; object past x $DE; walking right in, none up to x $11
    BNE      @right
    LDA      #$DE
    CMP      WV_X
    BCC      @entry
    BCS      @meta
@right:
    LDA      #$11
    CMP      WV_X
    BCS      @entry
@meta:
    LDX      WV_KIND
    CPX      #$05
    BEQ      @item
    CPX      #$06
    BEQ      @item
    LDA      KIND_META,X
    JMP      @found
@item:
    LDY      #$10
    LDA      WV_ID
@ids:
    CMP      ITEM_IDS,Y
    BEQ      @id
    DEY
    BPL      @ids
    JMP      @entry
@id:
    LDA      ITEM_META,Y
@found:
    BEQ      @entry                 ; metasprite 0: nothing drawn
    JSR      wide_picture
    JMP      @entry
@none:
    RTS

pic_done:
    RTS

; Draws metasprite A at the entry's x and y into the OAM page from 0, then copies its sprites that
; show in the margin of WV_SIDE to the second page (none when one of its tiles is of a sprite
; patch the room in play does not have).
wide_picture:
    ASL      A
    TAY
    BCS      @high
    LDA      META_LO,Y
    STA      $88
    LDA      META_LO + 1,Y
    STA      $89
    JMP      @draw
@high:
    LDA      META_HI,Y
    STA      $88
    LDA      META_HI + 1,Y
    STA      $89
@draw:
    LDA      #$02                   ; the attributes the game gives a new object ($80A0)
    STA      $80
    LDA      WV_Y
    STA      $81
    LDA      WV_X
    STA      $82
    LDA      #$00
    STA      $84
    STA      $8C                    ; no rotation of the OAM page
    JSR      BANK6                  ; the metasprites' data: bank 6, as at the game's sprite build
    JSR      META_DRAW
    JSR      BANK4
    LDX      #$00
    LDA      WV_SKEY
    BNE      @copy
@check:
    CPX      $84
    BEQ      @copy
    LDA      $0201,X
    CMP      #SPR_PATCH
    BCS      pic_done
    INX
    INX
    INX
    INX
    BNE      @check
@copy:
    LDA      WV_SIDE                ; the sprites' base: the side's high byte
    CMP      #EXIT_LEFT
    BEQ      @left
    LDA      #$01
    BNE      @base
@left:
    LDA      #$FF
@base:
    STA      WV_BH
    LDX      #$00
@sprite:
    CPX      $84
    BEQ      pic_done
    LDA      WV_COUNT
    CMP      #STATIC_END / 4
    BCS      pic_done
    JSR      sprite_place
    BCC      @next
    LDY      WV_N
    JSR      sprite_copy
    LDA      WV_BT
    BEQ      @flag
    LDA      #FLAG_TINT
@flag:
    STA      PAGE2_HI + 1,Y
    TYA
    CLC
    ADC      #$04
    STA      WV_N
    INC      WV_COUNT
@next:
    INX
    INX
    INX
    INX
    JMP      @sprite

; OAM sprite X of an object at x WV_BH:WV_X: its x high byte in WV_SHI (the base's, one more or
; less when the sprite wraps past the object's x), carry set when it shows: in a margin
; (x >= -M on the left, < 256 + M on the right), or on the screen too with WV_INROOM.
sprite_place:
    LDA      WV_BH
    STA      WV_SHI
    LDA      $0203,X
    SEC
    SBC      WV_X
    BMI      @behind
    LDA      $0203,X
    CMP      WV_X
    BCS      @placed
    INC      WV_SHI
    JMP      @placed
@behind:
    LDA      WV_X
    CMP      $0203,X
    BCS      @placed
    DEC      WV_SHI
@placed:
    LDA      WV_SHI
    BEQ      @screen
    CMP      #$FF
    BEQ      @leftm
    CMP      #$01
    BNE      @no
    LDA      $0203,X                ; the right margin: x < M
    CMP      WV_M
    BCS      @no
    SEC
    RTS
@leftm:
    LDA      $0203,X                ; the left margin: x + M >= 256
    CLC
    ADC      WV_M
    RTS
@screen:
    LDA      WV_INROOM
    BEQ      @no
    SEC
    RTS
@no:
    CLC
    RTS

; Copies OAM sprite X to the second page at Y, its high byte WV_SHI.
sprite_copy:
    LDA      $0200,X
    STA      PAGE2,Y
    LDA      $0201,X
    STA      PAGE2 + 1,Y
    LDA      $0202,X
    STA      PAGE2 + 2,Y
    LDA      $0203,X
    STA      PAGE2 + 3,Y
    LDA      WV_SHI
    STA      PAGE2_HI,Y
    RTS

; The held soldiers drawn walking (the second page's 40-63), in play in their room only: each by
; the game's metasprite draw (the walk of its way, two steps 8 pixels apart) into the OAM page's
; first 16 sprites (kept and put back).
walkers_draw:
    LDA      MODE
    CMP      #MODE_PLAY
    BNE      @none
    LDA      ROOM
    CMP      WV_HROOM
    BEQ      @draw
@none:
    JMP      walkers_hide
@draw:
    JSR      keep_zp
    LDX      #$3F
@os:
    LDA      $0200,X
    STA      WV_OAM,X
    DEX
    BPL      @os
    LDA      #STATIC_END
    STA      WV_N
    LDA      #$01
    STA      WV_INROOM
    STA      WV_WSHOWN
    LDA      #$03
    STA      WV_WX
@walker:
    LDX      WV_WX
    LDA      WV_HK,X
    BEQ      @next
    LDA      WV_HX,X
    LSR      A
    LSR      A
    LSR      A
    AND      #$01
    STA      WV_ID
    LDA      WV_HD,X
    BMI      @leftway
    LDA      #META_RIGHT
    BNE      @meta
@leftway:
    LDA      #META_LEFT
@meta:
    CLC
    ADC      WV_ID
    ASL      A
    TAY
    LDA      META_LO,Y
    STA      $88
    LDA      META_LO + 1,Y
    STA      $89
    LDA      OBJ_ATTR,X
    STA      $80
    LDA      WV_HY,X
    STA      $81
    LDA      WV_HX,X
    STA      $82
    STA      WV_X
    LDA      WV_HH,X
    STA      WV_BH
    LDA      #$00
    STA      $84
    STA      $8C
    JSR      META_DRAW
    LDX      #$00
@sprite:
    CPX      $84
    BEQ      @next
    LDA      WV_N
    BEQ      @next                  ; the page full
    JSR      sprite_place
    BCC      @skip
    LDY      WV_N
    JSR      sprite_copy
    LDA      #$00
    STA      PAGE2_HI + 1,Y
    TYA
    CLC
    ADC      #$04
    STA      WV_N
@skip:
    INX
    INX
    INX
    INX
    BNE      @sprite
@next:
    DEC      WV_WX
    BPL      @walker
    LDX      WV_N                   ; the rest hidden
    BEQ      @full
@hide:
    LDA      #$F8
    STA      PAGE2,X
    INX
    INX
    INX
    INX
    BNE      @hide
@full:
    LDX      #$3F
@or:
    LDA      WV_OAM,X
    STA      $0200,X
    DEX
    BPL      @or
    JMP      put_zp

; Edge spawns (core, bit 8): the alarm's generator's last stores (bank 0 $A7BA, in place of
; STA $98,X / INC $07CB): the game's, then, with a margin and the option on, a soldier the game
; made at the room's left edge (x below 9) or right edge (x from $EF) is held: his slot keeps the
; kind 8 (whose handler does nothing, $DAD9, while the generator sees the slot taken, as with the
; soldier), out of play (y $E0, metasprite 0, as the game takes an object away at $E382), and the
; hack walks him in from E pixels out (E = the margin, 64 at most), a pixel a frame, the game's
; soldiers' pace, to be handed to the game where it made him.
wide_spawn:
    STA      OBJ_KIND,X
    INC      SOLDIERS
    LDA      WIDE_HOST
    BEQ      @done
    STA      WV_E
    CMP      #EDGE_MAX
    BCC      @far
    LDA      #EDGE_MAX
    STA      WV_E
@far:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @done
    LDA      WV_HK,X
    BNE      @done
    LDA      OBJ_X,X
    CMP      #$09
    BCC      @left
    CMP      #$EF
    BCS      @right
@done:
    RTS
@left:
    STA      WV_HT,X
    SEC
    SBC      WV_E
    STA      WV_HX,X
    LDA      #$00
    SBC      #$00                   ; $FF after a borrow
    STA      WV_HH,X
    LDA      #$01
    STA      WV_HD,X
    BNE      @hold
@right:
    STA      WV_HT,X
    CLC
    ADC      WV_E
    STA      WV_HX,X
    LDA      #$00
    ADC      #$00
    STA      WV_HH,X
    LDA      #$FF
    STA      WV_HD,X
@hold:
    LDA      OBJ_KIND,X
    STA      WV_HK,X
    LDA      #KIND_IDLE
    STA      OBJ_KIND,X
    LDA      OBJ_Y,X
    STA      WV_HY,X
    LDA      #OUT_OF_PLAY
    STA      OBJ_Y,X
    LDA      OBJ_TILE,X
    STA      WV_HTILE,X
    LDA      #$00
    STA      OBJ_TILE,X
    INC      WV_HOLDS
    LDA      ROOM
    STA      WV_HROOM
    LDA      #$01
    STA      WV_BUSY
    RTS

; The held soldiers' walk (core): the play routine's call of the objects ($D824, in place of
; JSR $DAB8), so they walk when the game's objects run. With none held, 9 cycles more than the
; game's call (a multiple of 3, as wide_draw's). A soldier reaching the x the game made him at is
; handed back (his kind, y and metasprite put back): the game runs him from there. All are handed
; back at once when the margin goes to 0 or the option off; in another room (the game cleared its
; slots at the room change) they are forgotten.
wide_objs:
    LDA      WV_HOLDS
    BNE      @walk
    JMP      OBJECTS
@walk:
    LDA      ROOM
    CMP      WV_HROOM
    BNE      @drop
    LDX      #$03
@slot:
    LDA      WV_HK,X
    BEQ      @next
    LDA      WIDE_HOST
    BEQ      @hand
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @hand
    LDA      WV_HD,X
    BMI      @back
    INC      WV_HX,X
    BNE      @check
    INC      WV_HH,X
    JMP      @check
@back:
    LDA      WV_HX,X
    BNE      @low
    DEC      WV_HH,X
@low:
    DEC      WV_HX,X
@check:
    LDA      WV_HH,X
    BNE      @next
    LDA      WV_HX,X
    CMP      WV_HT,X
    BNE      @next
@hand:
    LDA      OBJ_KIND,X             ; the slot taken from the hold by the game: nothing to give
    CMP      #KIND_IDLE
    BNE      @gone
    LDA      WV_HK,X
    STA      OBJ_KIND,X
    LDA      WV_HY,X
    STA      OBJ_Y,X
    LDA      WV_HTILE,X
    STA      OBJ_TILE,X
@gone:
    LDA      #$00
    STA      WV_HK,X
    DEC      WV_HOLDS
@next:
    DEX
    BPL      @slot
    JSR      busy_flag
    JMP      OBJECTS
@drop:
    LDA      #$00
    STA      WV_HOLDS
    LDX      #$03
@forget:
    STA      WV_HK,X
    DEX
    BPL      @forget
    JSR      busy_flag
    JMP      OBJECTS

; No slowdown (the component no_slowdown): the NMI's call of the bank switch to bank 6 ($C09E, in
; place of JSR $C94A): nearly a frame more of CPU time (overclock 255; the other hooks keep it
; while the option's bit is on), then the game's call. It also puts back what an option turned off
; in play left: the guards' pictures, the walkers' sprites, the held soldiers (handed to the game).
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BNE      @edge
    JSR      pictures_off
@edge:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BNE      @layout
    JSR      walkers_hide
    LDA      WV_HOLDS
    BEQ      @layout
    JSR      hand_all
@layout:
    JSR      set_layout
    JMP      BANK6

; Every held soldier handed to the game where it made him (his slot taken by the game: nothing).
hand_all:
    LDX      #$03
@slot:
    LDA      WV_HK,X
    BEQ      @next
    LDA      OBJ_KIND,X
    CMP      #KIND_IDLE
    BNE      @gone
    LDA      WV_HK,X
    STA      OBJ_KIND,X
    LDA      WV_HY,X
    STA      OBJ_Y,X
    LDA      WV_HTILE,X
    STA      OBJ_TILE,X
@gone:
    LDA      #$00
    STA      WV_HK,X
@next:
    DEX
    BPL      @slot
    LDA      #$00
    STA      WV_HOLDS
    RTS
    JMP      GAME_LOGIC

; Level select (the component level_select): the play routine's test of Select ($D7FB, in place
; of LDA $F5 / AND #$20, whose Z the game's BNE reads: Select opens the equipment screen). With
; Left or Right held, Select pressed is a warp instead: to the next (Right) or previous (Left) of
; the five places the game itself starts Snake in (the new game's room 0, and its four demos'
; rooms and places, $D6EC/$D6F8), through the game's own room change (mode 8 with $30 the room,
; $35/$36 Snake's place, as the demo's start at $D66D does); the play routine is left as its own
; RTS would (its return dropped: the game's mode handler goes on), so the menu stays shut.
wide_warp:
    LDA      PAD_NEW
    AND      #PAD_SELECT
    BEQ      @game
    LDA      PAD_HELD
    AND      #PAD_LEFT | PAD_RIGHT
    BNE      @warp
    LDA      #PAD_SELECT            ; Z clear: the game's equipment screen
@game:
    RTS
@warp:
    AND      #PAD_LEFT
    BEQ      @next
    DEC      WV_WARP
    BPL      @go
    LDA      #WARPS - 1
    STA      WV_WARP
    BPL      @go
@next:
    INC      WV_WARP
    LDA      WV_WARP
    CMP      #WARPS
    BCC      @go
    LDA      #$00
    STA      WV_WARP
@go:
    LDA      WV_WARP
    BNE      @w1
    LDX      #$00                   ; the new game's start
    LDY      #$80
    LDA      #$80
    BNE      @set
@w1:
    CMP      #$01
    BNE      @w2
    LDX      #$91                   ; the demos' places ($D6F8 rooms, $D6EC x and y)
    LDY      #$68
    LDA      #$98
    BNE      @set
@w2:
    CMP      #$02
    BNE      @w3
    LDX      #$2B
    LDY      #$80
    LDA      #$80
    BNE      @set
@w3:
    CMP      #$03
    BNE      @w4
    LDX      #$43
    LDY      #$DC
    LDA      #$9C
    BNE      @set
@w4:
    LDX      #$80
    LDY      #$BB
    LDA      #$58
@set:
    STX      ROOM
    STY      SNAKE_X
    STA      SNAKE_Y
    LDA      #MODE_ROOM
    STA      MODE
    LDA      #$00
    STA      MODE_STEP
    PLA                             ; the play routine left: its caller goes on
    PLA
    RTS

; Invincible (the component invincible) is bytes only: the life $6D kept at every damage
; (build.py, AIDS).

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Metal Gear (USA) widescreen hack pack.

Usage: python -I tools/build.py <Metal Gear (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/metalgear.rs).
"""

NAME = 'Metal Gear (USA) widescreen'
SOURCE_CRC = 0x817431EC         # Metal Gear (USA), data without the header
EUROPE_CRC = 0x84C4A12E         # Metal Gear (Europe): the same game, its fixed bank's code moved
JAPAN_CRC = 0x805F81BC          # Metal Gear (Japan), the Famicom original: the same code moved
BUILDS = {
    0x817431EC: (NAME, 'ntsc'),
    EUROPE_CRC: ('Metal Gear (Europe) widescreen', 'pal'),
    JAPAN_CRC: ('Metal Gear (Japan) widescreen', 'ntsc'),
}
EUROPE = False
JAPAN = False
REGION = 'ntsc'
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches (core): (place, the game's bytes, the new bytes); a place is a CPU
# address of the fixed bank, or (bank, address). The reset vector only: the margin asked for once.
# Every option's code is a component of its own (AIDS), applied only while its option is on, so
# that with every option off no code of the hack runs in a frame.
HOOKS = [
    (0xFFFC, '01 c0', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the NMI's calls around the hooks; the
# bank switches ($C942-$C957); the special rooms' extra sprites ($C9B5-$C9E9); the metasprite draw
# whose work the pictures take ($CA5F-$CBBA) and its tables' start; bank 4's room objects' spawn
# ($801C-$80F1, its tables included) and its walking exits ($81F7-$8226).
CHECKS = [(0xC09B, 0x12), (0xC942, 0x16), (0xC9B5, 0x35), (0xCA5F, 0xAE), (0xCB0D, 0xAE), (0xCBBB, 0x02),
          (0xCCBB, 0x02), ((4, 0x801C), 0xD6), ((4, 0x81F7), 0x30),
          ((0, 0xA765), 0x5F), (0xD81D, 0x10), (0xDAC9, 0x11), (0xDAEB, 0x1A)]
# The aids and the widescreen's options: (component, label, label_fr, hooks).
AIDS = [
    # The guards in the margins: the NMI's call of the frame's logic (JSR $C104, after its sprite
    # build and its pad's second read): the margin, the pictures, the overclock.
    ('margin_enemies', 'Guards of the rooms beside in the margins (still until Snake walks in)',
     'Gardes des salles voisines dans les marges (immobiles jusqu\'\u00e0 l\'entr\u00e9e de Snake)', [
        (0xC0AA, '20 04 c1', lambda s: jsr(s['wide_draw'])),
    ]),
    # Edge spawns: the alarm's generator (bank 0, its last stores STA $98,X / INC $07CB), the play
    # routine's call of the objects (JSR $DAB8: the held soldiers' walk), the NMI's release of its
    # lock (LDA #$00 / STA $13: the walkers drawn, the frame's overclock).
    ('margin_edge_spawns', 'Alarm soldiers come in from the widescreen edge',
     'Les soldats de l\'alerte arrivent du bord de l\'\u00e9cran large', [
        ((0, 0xA7BA), '95 98 ee cb 07', lambda s: jsr(s['wide_spawn'])),
        (0xD824, '20 b8 da', lambda s: jsr(s['wide_objs'])),
        (0xC0AD, 'a9 00 85 13', lambda s: jsr(s['wide_late'])),
    ]),
    # No slowdown: the NMI's call of the bank switch (JSR $C94A): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC09E, '20 4a c9', lambda s: jsr(s['wide_clock'])),
    ]),
    # Invincible: Snake's life $6D kept at every damage: an enemy's touch (and the kinds 2 and 4
    # that kill at once: CPY #$02 / BEQ / CPY #$04 / BEQ / DEC $6D / BMI), the bullets (DEC $6D /
    # BPL $F246: the life kept path taken), the two floors that hurt every 16 and 32 frames
    # ($E61B, $E9E2), bank 3's hit ($B889), bank 0's gas rooms (every 32 frames, $B487) and its
    # floors with sound $27 (every 16 frames, $BA5E), both DEC $6D / BPL made LDA $6D (the BPL
    # taken), and bank 0's two traps that set it to 0 ($B6F5, $B97D). The escape timer's end
    # ($BF62) still ends the game: the label says so.
    ('invincible', 'Invincible (Snake loses no life; the escape timer still kills)',
     'Invincible (Snake ne perd pas de vie ; le compte \u00e0 rebours final tue toujours)', [
        (0xEADA, 'c0 02 f0 1b c0 04 f0 17 c6 6d 30 13', 'ea' * 12),
        (0xF231, 'c6 6d 10 11', lambda s: jmp(moved(0xF246)) + bytes([NOP])),
        (0xE61B, 'c6 6d', 'ea ea'),
        (0xE9E2, 'c6 6d', 'ea ea'),
        ((3, 0xB889), 'c6 6d', 'ea ea'),
        ((0, 0xB487), 'c6 6d', 'a5 6d'),
        ((0, 0xBA5E), 'c6 6d', 'a5 6d'),
        ((0, 0xB6F5), '85 6d', 'ea ea'),
        ((0, 0xB97D), '85 6d', 'ea ea'),
    ]),
    # Level select: the play routine's Select test (LDA $F5 / AND #$20): Left or Right held, a
    # warp to the next or previous of the game's five start places.
    ('level_select', 'Warp (hold Left / Right, press Select in play: the game\'s 5 start places)',
     'T\u00e9l\u00e9portation (Gauche / Droite tenu, Select en jeu : les 5 d\u00e9parts du jeu)', [
        (0xD7FB, 'a5 f5 29 20', lambda s: jsr(s['wide_warp']) + bytes([NOP])),
    ]),
]

# Metal Gear (Europe), PAL: banks 0-6 hold the USA's code at the same places (their data the same,
# only operands into the fixed bank differ); the fixed bank's code is the USA's moved by a few
# bytes, its NMI rewritten around the same calls (a sprite 0 wait added for the status bar, and a
# short path on a late frame). The USA places of the fixed bank and their European ones (found by
# the bytes around each, the operands that are addresses left out), for the hooks, the checks,
# the hack's calls (src/wide.s -D EUROPE) and its jumps.
EUROPE_PLACES = {
    0xFFFC: 0xFFFC, 0xC09E: 0xC092, 0xC0AA: 0xC09E, 0xC0AD: 0xC0A1, 0xC09B: 0xC08C, 0xD824: 0xD812, 0xD7FB: 0xD7E9,
    0xEADA: 0xEAC8, 0xF231: 0xF21F, 0xF246: 0xF234, 0xE61B: 0xE609, 0xE9E2: 0xE9D0,
    0xC942: 0xC948, 0xC9B5: 0xC9B7, 0xCA5F: 0xCA5E, 0xCB0D: 0xCB0C, 0xCBBB: 0xCBBA,
    0xCCBB: 0xCCBA, 0xD81D: 0xD80B, 0xDAC9: 0xDAB7, 0xDAEB: 0xDAD9,
}
EUROPE_LENGTHS = {0xC09B: 0x15}  # the NMI's calls: one more there (the sprite 0 wait)

# Metal Gear (Japan): every bank's code is the USA's with its Japanese text and other places
# (bank 0's by $5C to $20B, bank 3's by $6FB, bank 4's by $35, the fixed bank's by -19 to +11), the
# RAM and the room data the same: every place of the hack moved (found as the European ones), the
# hack's calls and bank 4's tables by src/wide.s -D JAPAN, and the decoder's tables
# (wide_decode/metalgear.rs, METALGEAR_JAPAN).
JAPAN_PLACES = {
    0xFFFC: 0xFFFC, 0xC0AA: 0xC097, 0xC0AD: 0xC09A, 0xC09E: 0xC08B, 0xC09B: 0xC088, 0xD824: 0xD82F, 0xD7FB: 0xD806,
    0xEADA: 0xEAE5, 0xF231: 0xF23C, 0xF246: 0xF251, 0xE61B: 0xE626, 0xE9E2: 0xE9ED,
    0xC942: 0xC948, 0xC9B5: 0xC9BB, 0xCA5F: 0xCA65, 0xCB0D: 0xCB13, 0xCBBB: 0xCBC1,
    0xCCBB: 0xCCC1, 0xD81D: 0xD828, 0xDAC9: 0xDAD4, 0xDAEB: 0xDAF6,
    (0, 0xA7BA): (0, 0xA816), (0, 0xA765): (0, 0xA7C1), (4, 0x801C): (4, 0x8051),
    (4, 0x81F7): (4, 0x822C), (3, 0xB889): (3, 0xBF84), (0, 0xB6F5): (0, 0xB900),
    (0, 0xB97D): (0, 0xBB88), (0, 0xB487): (0, 0xB692), (0, 0xBA5E): (0, 0xBC63),
}


def moved(place):
    """A place of the USA build in the build being made."""
    if JAPAN:
        return JAPAN_PLACES[place]
    if EUROPE and not isinstance(place, tuple):
        return EUROPE_PLACES[place]
    return place


# ---------------------------------------------------------------------------------------------
# The builder (the same for the games of bank-switched PRG in 16 KiB banks, the last one fixed at
# $C000: a hook's place is a CPU address there, or (bank, address) in a switchable bank).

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


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


def pack_place(place):
    """A place: a CPU address of the fixed last bank, or (bank, address) of a switchable one."""
    if isinstance(place, tuple):
        return place
    assert place >= 0xC000, hex(place)
    return PRG_BANKS - 1, place


def offset_of(place):
    bank, address = pack_place(place)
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


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + (['EUROPE'] if EUROPE else []) + (['JAPAN'] if JAPAN else [])
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        address = moved(address)
        at = offset_of(address)
        if EUROPE or JAPAN:
            # The build's bytes: the USA's but for the operands into the moved code.
            here = data[at:at + len(original)]
            assert sum(1 for x, y in zip(here, original) if x != y) <= 2, f'{address}: not the bytes'
            original = here
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        if EUROPE:
            length = EUROPE_LENGTHS.get(address, length)
        core.check(*pack_place(moved(address)), length)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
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
    global NAME, REGION, EUROPE, JAPAN
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Metal Gear'
    NAME, REGION = BUILDS[crc]
    EUROPE = crc == EUROPE_CRC
    JAPAN = crc == JAPAN_CRC
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
