# Teenage Mutant Ninja Turtles (USA): the widescreen hack

## 1. Identity

| | |
|---|---|
| Source ROM | *Teenage Mutant Ninja Turtles (USA)*, MMC1, 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `EE921D8E` |
| Pack | `tmnt-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in banks 3, 4, 5 and 6; nothing in the game's free space |
| Margins | the margin decoder `wide_decode/tmnt.rs`: the game's own column routines run in a sandbox |
| Disassembly | `tmntwide/disasm/zaxnes-local` (local, rebuilt byte for byte; its `HANDOFF.md` is wrong in places, see below) |

## 2. The game

Facts checked with the probe (addresses of the USA build).

- **The frame.** The whole game runs in its NMI (`$C3A3`); the main loop is an RNG loop
  (`$C395`-`$C3A2`, `$45`), the catalogue's `idle_loop`. The NMI's normal path (`$1F` 0): OAM DMA,
  the PPU queue (`$C26C`), the scroll (`$C460`), the sound (`$CED5`: bank 0 `$8644` is the sound
  engine, not the enemies' AI as the handoff says), the second queue (`$C532`), `$F481`, the sprite
  build (`$C001`), the mode's handler (`$C551`: `INC $1E`, `$1B` 4 the game, `$34` its state, 6 in
  play), the pads (`$C4C6`) and the scroll copy (`$C413`, the NMI's last call). An NMI that comes
  while the last one's logic still runs (`$1F` 1) only scrolls and plays the sound: that is the
  game's slowdown. The play state works on odd and even frames in turn (`$1E` bit 0).
- **The pads.** `$31` newly pressed this frame, `$30` this frame or the last, `$32` held. A `$80`,
  B `$40`, Select `$20`, Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01` (the handoff's
  bit order is wrong).
- **The views.** `$5C` 0 is the overworld (scrolls both ways, enemies from screen lists), 1 a side
  view (sewers, buildings, the Technodrome: scrolls across, some up and down). `$48` the area
  (0-5), `$5D` its part. Start opens the information screen (`$35`, bank 3 `$A91C`).
- **The camera.** `$50:$4F` across (fraction `$6C`), `$52:$51` down, both world pixels. `$DEE0`
  copies them into the scroll `$FD`/`$FC` (y modulo 240, `$03DF` the nametable down); `$C413` keeps
  that scroll a frame in hand (`$03DB`/`$03DC`) before `$C460` writes it.
- **The nametables.** Mirrored horizontally (MMC1 control `$1F`): one 256-pixel ring across, two
  screens down. When the camera crosses an 8-pixel column the game draws one column of the level
  into its queue `$0300` (end `$22`): `$D82A` in a side view (6 blocks of 32 pixels below the
  camera's y), `$DB1F` on the overworld (15 blocks of 16, the attribute bytes in the second queue
  `$0360`, end `$23`). The level: `$49` points at the area's map (`+0` its width in screens, the
  grid of screen ids from `+2`, `$54` screens down), `$60` + 48 (side) or 64 (overworld) x id
  the screen's blocks, `$4D`/`$4B` (bank 3 or 4) a block's colours and tiles. Each 16-pixel column
  also writes the collision ring `$0700` (`$DE46`: 16 columns of 16 pixels, two a byte, 30 rows of
  16 pixels on the two screens down), which `$C7C7` reads.
- **The right edge.** The column the game draws at the screen's right edge is hidden under 15
  sprites of tile `$0F` at x 248 (OAM 0-14, `$C190`).
- **Objects.** 16 slots of 16-byte arrays from `$0400` (`$0440` type, `$0450` flags, `$0460` y,
  `$0480` x, both 8-bit *screen* coordinates). Slot 0 the turtle, 1-4 his attacks and thrown weapons
  (the attack test `$95A3` runs them against the enemies), 5-15 the enemies and items (the game's
  slot searches `$EEC1`/`$EEC7`/`$EECD`/`$EED3`, body `$EED7`, all from 5 up). Bank 5's loop
  (`$8001`, slots 2-15) takes the camera's motion off each x (`$F161`), runs its handler (`$8032`),
  its animation (`$8049`), its speed (`$EF03`) and removes it past [4, 252) across ([4, 192) or
  [4, 252) down, `$8077`, table `$80F9`). The types `$75`-`$78`, `$4D` and `$4F` are never removed
  there. The terrain of an object is `$F072` (its x and y plus an offset, through `$C7C7`).
- **The lists.** Side view: bank 6 `$810E`, each frame, the list of the screen under the
  read-ahead column (the camera plus `$F8` going right, plus 7 going left, `$864A`/`$F089`), 3 bytes
  an entry (x, y, kind); an entry is made when the column passed it this frame (`$AC - x < $40`).
  Kinds below `$10` are items (slots 14-15); the others are enemies of the area's current group
  (`$0604`, a CHR bank), the group changing with the time and the turtle's progress
  (`$816A`-`$8222`). Overworld: `$8417`, the same lists, looked up at the column's top and bottom
  across, at the row's left and right down. A spawn's x is the column less the camera
  (`$8237`), its facing from its side of the screen (`$829A`).
- **Spawners.** Standing still makes nothing (1500-2500 frames in the sewer and on the overworlds
  of areas 2-5, no slot made). The Technodrome's type `$4D` is placed by its list and releases
  three `$4E` every 256 frames at its own place.
- **Collisions.** Boxes (`$9AD3`, after `$9B11`) between the turtle or his attacks and slots 5-15,
  in 8-bit screen x. Damage to the turtle: bank 6 `$98D5` (the enemy kind's damage from `$8B01`),
  bank 4 `$9A56` (16, hurting tiles and the river's weeds), bank 4 `$A5D4` (16, the overworld's
  hazards); the falls and time limits end a turtle at once (bank 6 `$A008`, bank 4 `$A428`).
  The health of the four turtles is `$77`-`$7A` (`$67` the one played, `$80` full).
- **The areas.** The game's continue (`$CD70`-`$CD94`) starts an area: `$48` and `$5D` the area
  (the Technodrome, 5, a side view `$5C` 1 with `$5D` 0), the state `$34` 2.

## 3. The hack

### The margins (A1)

The decoder runs the game's own column routine (`$D82A` or `$DB1F`, chosen by `$5C`) in a
sandbox (a copy of the console RAM and the PRG-ROM, MMC1 serial writes followed), for each
32-pixel group of margin columns, its four 8-pixel columns one after the other with `$08`/`$09`
the column's x, and reads the two queues it fills: the tiles and attribute bytes the game would
put in the nametables, with the RAM state the game reads. Groups are kept until the area or the
camera's 8-pixel row changes. A row keeps its margins only when the decoded columns at the
screen's two edges are the nametables' (title, map, information screen, status bar and
transitions keep empty ones). Nothing past the area's first or last screen. The column 0 the game
hides is redrawn; the 15 masking sprites at x 248 are dropped and their column redrawn.

### The frame (C1)

`wide_nmi` at the NMI's last call (`$C3FF`, `JSR $C413`): the margin asked for (up to 248), the
objects' margin OM (the host's margin, at most 128; 0 with `margin_enemies` off), the overclock
(255 with `no_slowdown`, 48 lines with an objects' margin, 16 without), the records forgotten out
of play. With OM going to 0, the objects of the margins are removed and all woken.

### The objects (A2)

- **Their ninth bit.** The hack follows each slot's x (`wide_track`): a step of less than 48
  pixels carries into its high byte `XHI` (`$3210`); a new object or a jump takes the high byte
  of a tracked object within 48 pixels (a shot from its thrower), else 0. The camera's motion
  (`$801D`) and the spawn's x (`$8237`) are on 16 bits; a slot cleared (`$EF48`) clears it.
- **The band** (`$80B1`) is [4 - OM, 252 + OM) across; the turtle's objects (slots 2-4) keep the
  game's with `turtle_attacks_4_3`.
- **The lists, the wide pass.** Before the game's own pass the hack runs the same pass with the
  read-ahead column out by OM (`wide_scan`, `wide_edge`; on the overworld when scrolling across,
  `wide_ow`) and records each entry it makes (list, index); the game's pass skips a recorded entry.
  An entry the wide pass does not make (a column past the area's ends, an entry of a new group of
  enemies whose first spawn sets the group's kind and CHR bank, `wide_kind`/`wide_group`, a slot
  or record refused) is made by the game's own pass where the game makes it: nothing is lost. The
  boss fights (`$B0`) have no wide pass (D33).
- **Drawn there.** `wide_sx` (`$C151`) gives each sprite its x on 16 bits from its slot's (`$0C`)
  and puts it in a margin with its high byte (`$5007` bit 5, the page declared at `$C001`).
- **Their terrain.** The collision ring is the screen's 256 pixels. For an object whose x plus the
  offset is off the screen, `wide_terrain` (`$F072`) asks the extension's terrain port: the decoder
  draws that column the game's way in its sandbox and hands back the ring's nibbles, 26 rows of
  16 pixels from the camera's top row.
- **Their tests.** The boxes' overlap (`$9AD3`) is false between objects of different 256-pixel
  pages; `|x - the turtle's x|` (`$F046`) is 16-bit ($FF past 255); the handlers' compares and
  differences with the turtle's x (bank 5 `$89DF`, `$AB18`, `$ABAF`, `$AC2E`, `$AC8E`, `$B277`,
  `$BE20`, `$BE6B`, `$BF7D`, `$8379`, `$83A2`) put an object of the right margin past him, one of
  the left before him. A spawn faces the screen's middle.

### Asleep (A3), tint

An enemy the wide pass makes is asleep with `margin_freeze` (`XVAL` bit 0): bank 5's loop
(`$8020`) runs only its handler's first call (it sets its picture), its position kept, then nothing
until it is on the screen past the game's read-ahead column (x 7 to 248). It is then the game's.
Its sprites are grey with `margin_freeze_tint`.

### Attacks 4:3 (A4)

On: the turtle's thrown weapons (slots 2-4; slot 1, his weapon's hit box, stays with him) keep the
game's band and are removed at the 4:3 edge. Off: they fly on into the margins, where the boxes'
overlap (same page) lets them hit the enemies there.

### The reserve (A6)

- `margin_reserve`: when every slot of a game's search (`$EED7`) is taken in its own pass (its
  list's entries, its spawners' objects), the slot of an object in a margin (one the original would
  not have) is taken: the object is kept as a picture in hack RAM, its slot's 48 bytes
  (`$0400`-`$06FF` by 16) saved, drawn still and moved with the camera, put back in its slot once
  the slot is free again. Off: that object is removed.
- `margin_freeze_slotless`: an asleep enemy of the wide pass gives its slot back once its picture is
  set: a picture (sprite, frame, flags, place) in hack RAM, drawn by the game's own sprite build
  (`$C0C3`) in a slot lent for the draw alone (`$C06D`, the slot's seven bytes put back after),
  moved with the camera, dropped past the band. The game's own pass, where the original makes the
  entry, makes it anew (its record dropped): the enemy is the original's from there.

### The aids

- **Invincible** (component): the three subtractions from the turtle's health made 0 (bank 6
  `$98DB` `SBC $00` to `SBC #$00`, bank 4 `$9A5C` `SBC #$10` to `SBC #$00`, bank 4 `$A5D4`
  `LDA #$10` to `LDA #$00`). The game has no invincibility flag of its own besides its short
  blinking after a hit; the falls and time limits that end a turtle at once are kept (they set the
  health to 0 directly), so the label says "falls still kill".
- **No slowdown** (component): overclock 255 at the NMI's call `$F481`, and the core's frame
  setting writes the same each frame. The overclock is armed at line 240: an NMI still running then
  finishes before the next.
- **Smooth scrolling** (component, `$C44C` in the scroll copy): the camera of the next picture is
  the scroll of the frame before (`$03DE`), its 16-bit value kept from frame to frame, reported
  with its fraction `$6C` and the world y `$52:$51` (status 7), in play only.
- **Level select** (component, bank 3 `$AA64`): on the information screen (Start), Select newly
  pressed (`$31`; the screen has no use for it) starts the next area (1-6, then 1 again) the way the
  game's continue does; the turtles keep their health.

### Not here, for this game

- **Edge spawns (A5).** TMNT has no generator: every enemy comes from a placed screen list
  (`$810E` side views, `$8417` overworld), made when the read-ahead column passes its entry;
  standing still makes nothing (probe: no slot made in 1500-2500 frames in a sewer, the
  Technodrome's corridor aside, and on the overworlds of areas 2-5). The one spawner, the
  Technodrome's type `$4D`, is itself a placed entry that releases its `$4E` at its own place, not
  at the screen's edge: made by the wide pass it sleeps in the margin like the others. So
  `margin_edge_spawns` is not offered.
- **The overworld's vertical scrolling.** Scrolling up or down, the overworld's lists are looked
  up only across the 4:3 view; an entry of a margin's column is made when the view reaches it
  across (the wide pass), as the game itself makes it only then.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 128 pixels) |
| `invincible` | 1 | off | enemies, their shots, the hurting tiles, the weeds and the overworld's hazards harmless; falls and time limits still end a turtle |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no slowdown |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | on the information screen, Select starts the next area |
| `margin_freeze` | 5 | on | enemies made in a margin asleep until the game's own place |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `turtle_attacks_4_3` | 7 | on | the thrown weapons removed at the 4:3 edge, as the original's |
| `margin_reserve` | 9 | on | the game's own spawns take a margin object's slot when they need one; that object waits as a picture |
| `margin_freeze_slotless` | 10 | on | asleep enemies are pictures and take no slot |

## 5. Checks

- **Margins**: the sewer of area 1 (scrolled), the overworlds of areas 1-5 and the Technodrome at
  margin 128: the decoded tiles equal the nametables on the screen's columns (the decoder's
  self-check), continuous on both sides; the title, map and information screens keep empty margins.
- **Objects**: enemies made asleep and grey in the right margin of the sewer, the ones left behind
  walking in the left margin, the Technodrome's soldiers standing on the floor in the left margin
  (terrain port); with `margin_freeze_slotless` the asleep ones are pictures (records `$3300`), made
  anew by the game's pass at its column.
- **Spawns (REVIEW 2)**: the Technodrome's corridor from the area's start, 3000 frames holding right:
  margin 0: `$98` x2, `$99` x7, `$4D` x1, `$4E` x32; margin 128, default options: `$98` x2, `$99`
  x8 (one of them a margin object put back from the reserve), `$4D` x1, `$4E` x31 (its spawner's
  256-frame beat runs some 30 frames later, the turtle held up longer by the enemies kept alive;
  the last one falls after frame 3000). Before the slot search's hand-over (`$EED7`) one `$99` was
  lost to slots taken by margin objects.
- **Parity**: from a state made without the pack, 6000 frames holding right (and left), the pack at
  margin 0 options off, at margin 128 options off, and at margin 0 with the default options but
  `margin_enemies`: the RAM, the nametables equal the original's but the idle loop's RNG `$45` (its
  cycles count differ, D11) and the stack. From power-on the runs part at an area's start, where the
  game picks `$55` from that RNG (`$CB43`): the parity runs start from a state. A change of the pads on a frame whose NMI runs past the
  frame shifts the pad read by a frame (the probe's input boundary), so the checks hold the pads.
- **Invincible**: the Technodrome, 2000 frames into enemies: health `$80` kept, `$44` without.
- **Level select**: from the overworld of area 1, five times Start then Select: `$48` 1, 2, 3, 4, 5
  (the Technodrome: `$5C` 1), each area's start shown.
- **Smooth scrolling**: `SMOOTHLOG` in the sewer (219 moving frames: camera - playfield 0 or 256,
  the ring's width) and on the overworld of area 3.
- **CPU time**: margin 0, the frame counter `$1E` equal to the original's over 6000 frames held;
  with the margins the frame's work grows with the enemies kept alive in them, which `no_slowdown`
  (on by default) covers.

## 6. Builds

| Build | Data CRC | State |
|---|---|---|
| USA | `EE921D8E` | this pack |
| Europe (*Teenage Mutant Hero Turtles*), Europe Virtual Console, Italy | `00AD1189`, `80107F84`, `6F27300B` | done: `tmnt-widescreen-europe.zxpk` (PAL), the USA's code with the fixed bank's code moved from `$C460` by 29 bytes and from `$E300` by 31 (`build.py`: `europe_place`, `EUROPE_BYTES`, `-D EUROPE`), the decoder's routines at `$D847`/`$DB3C`; the three take the same pack by its signatures (49 of 49 parts found each), each run into the sewer of area 1 with its margins and enemies; the Europe build's parity from a state without the pack, 4000 frames held: RAM equal but `$45` and the stack |
| Japan (*Gekikame Ninja Den*), its Virtual Console | `64A02715`, `AAE9E72F` | not done yet: the code differs in some 56 000 bytes, a port of its own |
| USA prototype | `1FF251AE` | not done yet: code moved |
| USA Virtual Console | `DC4DB09A` | no ROM here |

### A. `src/wide.s`

```asm
; Teenage Mutant Ninja Turtles (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tmnt.rs): the game's own
; column routines run in a sandbox.
;
; The game runs all of its logic in its NMI ($C3A3); its main loop is an RNG loop ($C395). The
; frame's settings are made at the NMI's last call. The objects' code below runs in the NMI
; (hooks of the core, their options' bits read by the code); with no objects' margin it gives
; the game's own results. Each aid's code runs only while its option is on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
TERRAIN_LO      = EXT + $00D    ; W: the terrain port's world column
TERRAIN_HI      = EXT + $00E    ; W: its high byte, asks
TERRAIN_OK      = EXT + $00F    ; R: 1 when known
TERRAIN_DATA    = EXT + $010    ; R: 13 bytes
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: turtle_attacks_4_3
OPT_RESERVE     = $02           ; bit 9 (at $501D): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 128           ; the objects' margin at most
.ifndef HACK_LINES
HACK_LINES      = 48
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 16
.endif

; Hack RAM.
WV_M            = EXT + $200    ; the margin of this frame (a multiple of 8)
WV_OM           = EXT + $201    ; the objects' margin (0: the original game)
WV_NM           = EXT + $202    ; 256 - M
WV_NOM          = EXT + $2B1    ; 256 - OM
WV_WIDE         = EXT + $203    ; the enemy list's pass: 0 the game's, 1 the wide one, 2 none
WV_Y            = EXT + $204    ; a hook's saved Y
WV_T1           = EXT + $205
WV_T2           = EXT + $206
WV_EDGE_LO      = EXT + $207    ; the list's read-ahead column this pass, on 16 bits
WV_EDGE_HI      = EXT + $208
WV_X            = EXT + $209
WV_SM_VALID     = EXT + $20A    ; smooth scrolling: the camera of the frame before kept
WV_SM_XL        = EXT + $20B
WV_SM_XH        = EXT + $20C
WV_SM_F         = EXT + $20D
WV_SM_YL        = EXT + $20E
WV_SM_YH        = EXT + $20F
XHI             = EXT + $210    ; per slot: the high byte of the object's x (0 on the screen)
LASTX           = EXT + $220    ; per slot: its x at the last look
XVAL            = EXT + $230    ; per slot: bit 7 tracked, bit 0 asleep, bit 1 made by the margin
SLOT_REC        = EXT + $290    ; per slot: the record of the entry the wide pass made it from
REC_LO          = EXT + $240    ; the wide pass's entries made: the list (16 records)
REC_HI          = EXT + $250
REC_IX          = EXT + $260    ; the entry's index in the list
REC_USED        = EXT + $270    ; 0 free
REC_COUNT       = 16
REC_PIC         = EXT + $280    ; the entry's picture (PIC index + 1), 0 none
; The pictures: objects of the margins kept out of the game's slots (16): kind 1 an asleep
; enemy of the wide pass (margin_freeze_slotless), kind 2 an object that gave its slot to the
; game's own spawn, its slot's bytes kept (margin_reserve).
PIC_KIND        = EXT + $300
PIC_REC         = EXT + $310    ; kind 1: its entry's record
PIC_SLOT        = EXT + $320    ; kind 2: its slot
PIC_XL          = EXT + $330
PIC_XH          = EXT + $340
PIC_Y           = EXT + $350
PIC_ID          = EXT + $360    ; $0400: its sprite
PIC_FR          = EXT + $370    ; $0430: its frame
PIC_FL          = EXT + $380    ; $0450: its flags
PIC_XV          = EXT + $390    ; its XVAL
PIC_SAVE        = EXT + $400    ; kind 2: 48 bytes each, $0400-$05FF and $0600-$06FF by 16
PIC_COUNT       = 16
WV_P            = EXT + $2A0    ; the picture in hand
WV_K            = EXT + $2A1    ; the slot lent for a picture's draw
WV_S0           = EXT + $2A2    ; that slot's own bytes, kept: $0400, $0430, $0450, $0460,
                                ; $0480, XHI, XVAL ($2A2-$2A8)
WV_PTR          = EXT + $2B0    ; a saved slot's bytes: pointer
; The game.
SCROLL_COPY     = $C413         ; the NMI's last call
SPRITE_ONE      = $C0C3         ; the sprite build of one object ($0C)
SPRITE_REST     = $C1C6         ; the sprite build's last part
.ifdef EUROPE
; The European builds (Europe, its Virtual Console, Italy): the fixed bank's code from $C460 moved
; by 29 bytes, from $E3xx by 31.
CHR_BANK_PRG    = $CEC4
TERRAIN_READ    = $C7E4
OBJ_MOVE        = $EF22
OBJ_CLEAR       = $EF67
OBJ_CAMERA      = $F180
NMI_CALL        = $F4A0
.else
CHR_BANK_PRG    = $CEA7         ; selects PRG bank A
TERRAIN_READ    = $C7C7         ; the terrain at $00/$01 (screen), Y kept in $1A
OBJ_MOVE        = $EF03         ; an object's speed applied
OBJ_CLEAR       = $EF48         ; a slot cleared
OBJ_CAMERA      = $F161         ; the camera's motion taken off an object
NMI_CALL        = $F481         ; the NMI's call the no_slowdown hook goes on to
.endif
CAMERA_X        = $4F
CAMERA_X_PAGE   = $50
CAMERA_DX       = $40           ; the camera's motion this frame (signed)
CAMERA_DY       = $41
PLAY_STATE      = $34           ; 6 in play
BOSS            = $B0           ; a boss fight
OBJ_TYPE        = $0440
OBJ_Y           = $0460
OBJ_X           = $0480
LIST_PTR        = $42           ; the enemy list of the read-ahead column's screen
SPAWN_COLUMN    = $AC
SPAWN_PAGE      = $00
LIST_OFFSET     = $04           ; the read-ahead's offset: $F8 (right edge) or 7 (left)
GROUP           = $0604
GROUP_PENDING   = $0605
GROUP_TIME      = $0614
STATUS_SPLIT    = $A2           ; bit 7: no camera motion taken off the objects

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The frame's settings (the NMI's last call, in place of JSR $C413): the margin asked for, the
; objects' margin OM for the next frame's logic, the sprites' layout, the CPU time; the records
; of the wide list pass forgotten out of play.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN + 1
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_NM
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WV_M
    CMP      #OM_MAX + 1
    BCC      :+
    LDA      #OM_MAX
:   CMP      WV_OM
    BEQ      :+
    JSR      wide_om_change
:   STA      WV_OM
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_NOM
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      :+
    LDA      #$FF
    BNE      :++
:   LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
    LDA      PLAY_STATE
    CMP      #$06
    BEQ      :+
    JSR      rec_clear
:   JMP      SCROLL_COPY

; The objects' margin changed (A the new one): with none, the objects in a margin are removed
; and every object woken; the records forgotten. A kept.
wide_om_change:
    PHA
    CMP      #$00
    BNE      @done
    LDX      #$0F
@next:
    LDA      XHI,X
    BEQ      :+
    JSR      OBJ_CLEAR
:   LDA      #$00
    STA      XVAL,X
    DEX
    CPX      #$02
    BCS      @next
@done:
    JSR      rec_clear
    PLA
    RTS

rec_clear:
    LDX      #REC_COUNT - 1
    LDA      #$00
:   STA      REC_USED,X
    STA      REC_PIC,X
    STA      PIC_KIND,X
    DEX
    BPL      :-
    RTS

; ---------------------------------------------------------------------------------------------
; Sprites.

; The sprite build's start ($C001, in place of LDA #$02 / JSR $CEA7): the page declared (its
; high bytes start from 0), then the game's.
wide_spr_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    JMP      CHR_BANK_PRG

; A sprite's x ($C151): the object's x $03 (its high byte XHI of slot $0C) plus the sprite's
; offset $17 (signed), into OAM X. C set: left out (the game leaves out one past the screen's
; edges; the hack keeps one in a margin, its high byte in WIDE_SPRHI). Y kept (the layout's
; index).
wide_sx:
    LDA      WV_OM
    BNE      @wide
    LDA      $03                    ; no objects' margin: the game's test
    BMI      @xr
    LDA      $17
    BMI      :+
    CLC
    ADC      $03
    STA      $0203,X
    CLC
    RTS
:   CLC
    ADC      $03
    BCS      @keep
    SEC
    RTS
@xr:
    LDA      $17
    BMI      :+
    CLC
    ADC      $03
    BCC      @keep
    RTS
:   CLC
    ADC      $03
@keep:
    STA      $0203,X
    CLC
    RTS
@wide:
    STY      WV_Y
    LDY      $0C
    LDA      #$00
    BIT      $17
    BPL      :+
    LDA      #$FF
:   STA      WV_T2
    LDA      $03
    CLC
    ADC      $17
    STA      WV_T1
    LDA      XHI,Y
    ADC      WV_T2
    BEQ      @put
    STA      WV_T2
    LDA      WV_OM
    BEQ      @skip
    LDA      WV_T2
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @skip
    LDA      WV_T1
    CMP      WV_NM
    BCC      @skip
    BCS      @hi
@right:
    LDA      WV_T1
    CMP      WV_M
    BCS      @skip
@hi:
    LDA      WV_T2
    STA      WIDE_SPRHI,X
@put:
    LDA      WV_T1
    STA      $0203,X
    LDA      XVAL,Y                 ; an asleep object greyed with the tint
    AND      #$01
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WIDE_SPRHI + 1,X
    LDY      WV_Y
    CLC
    RTS
@skip:
    LDY      WV_Y
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The objects' high byte of x. The game keeps an object's x as an 8-bit screen x ($0480), taken
; down by the camera's motion each frame ($F161) and up by its speed ($EF03), removed past
; [4, 252). The hack follows its x's motion per slot: a step of less than 48 pixels carries
; into XHI; anything else (a new object, a jump) is a new place, its high byte taken from a
; tracked object within 48 pixels (a shot from its thrower), else 0.

; X: the slot. A clobbered, X and Y kept.
wide_track:
    STY      WV_Y
    LDA      XVAL,X
    BPL      @new
    LDA      OBJ_X,X
    SEC
    SBC      LASTX,X
    STA      WV_T1
    CLC
    ADC      #48
    CMP      #96
    BCS      @new
    LDA      LASTX,X
    CLC
    ADC      WV_T1
    LDA      XHI,X
    ADC      #$00
    BIT      WV_T1
    BPL      :+
    CLC
    ADC      #$FF
:   STA      XHI,X
    JMP      @done
@new:
    JSR      wide_guess
    STA      XHI,X
    LDA      XVAL,X
    ORA      #$80
    STA      XVAL,X
@done:
    LDA      OBJ_X,X
    STA      LASTX,X
    LDY      WV_Y
    RTS

; A: the high byte for slot X's new place.
wide_guess:
    LDA      WV_OM
    BEQ      @none
    LDY      #$02
@next:
    STY      WV_T2
    CPX      WV_T2
    BEQ      @skip
    LDA      XVAL,Y
    BPL      @skip
    LDA      OBJ_TYPE,Y
    BEQ      @skip
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X,Y
    STA      WV_T1
    CLC
    ADC      #48
    CMP      #96
    BCS      @skip
    LDA      OBJ_X,Y
    CLC
    ADC      WV_T1
    LDA      XHI,Y
    ADC      #$00
    BIT      WV_T1
    BPL      :+
    CLC
    ADC      #$FF
:   RTS
@skip:
    INY
    CPY      #$10
    BCC      @next
@none:
    LDA      #$00
    RTS

; An object's slot cleared ($EF48, in place of LDA #$00 / STA $0400,X).
wide_clear:
    LDA      #$00
    STA      XHI,X
    STA      XVAL,X
    STA      $0400,X
    RTS

; Bank 5 $801D (in place of JSR $F161): the camera's motion taken off the object's x, on 16
; bits.
wide_cam:
    LDA      WV_OM
    BNE      :+
    JMP      OBJ_CAMERA
:   JSR      wide_track
    LDA      STATUS_SPLIT
    BMI      @done
    LDA      OBJ_X,X
    STA      $00
    SEC
    SBC      CAMERA_DX
    STA      OBJ_X,X
    STA      LASTX,X
    LDA      XHI,X
    SBC      #$00
    BIT      CAMERA_DX
    BPL      :+
    CLC
    ADC      #$01
:   STA      XHI,X
    LDA      OBJ_Y,X
    SEC
    SBC      CAMERA_DY
    STA      OBJ_Y,X
@done:
    RTS

; Bank 5 $8020 (in place of its three calls): the object's handler, animation and motion,
; unless it is asleep; it wakes once on the screen past the game's read-ahead column (x 7 to
; 248).
wide_act:
    LDA      XVAL,X
    LSR      A
    BCC      @act
    LDA      XHI,X
    BNE      @sleep
    LDA      OBJ_X,X
    CMP      #$07
    BCC      @sleep
    CMP      #$F9
    BCS      @sleep
    LDA      XVAL,X
    AND      #$FE
    STA      XVAL,X
@act:
    JSR      $8032
    JSR      $8049
    JMP      OBJ_MOVE
@sleep:
    LDA      $0400,X                ; not drawn yet: its handler's first run sets its picture,
    BNE      :+                     ; the object kept where it is
    LDA      OBJ_X,X
    PHA
    LDA      OBJ_Y,X
    PHA
    JSR      $8032
    JSR      $8049
    PLA
    STA      OBJ_Y,X
    PLA
    STA      OBJ_X,X
:   LDA      WIDE_OPTIONS_HI        ; slotless: a picture of it kept, its slot given back
    AND      #OPT_SLOTLESS
    BEQ      @kept
    LDA      $0400,X
    BEQ      @kept
    LDA      XVAL,X
    AND      #$02
    BEQ      @kept
    JSR      pic_free
    BCS      @kept
    LDA      #$01
    STA      PIC_KIND,Y
    JSR      pic_take
    STY      WV_P
    LDA      SLOT_REC,X
    STA      PIC_REC,Y
    TAY
    LDA      WV_P
    CLC
    ADC      #$01
    STA      REC_PIC,Y
    JSR      OBJ_CLEAR
@kept:
    RTS

; Bank 5 $80B1 (in place of the x test of the band): C set when the object is out across. The
; game's band [lo, hi) is $80F9,Y; with the objects' margin it goes out by OM, except for the
; turtle's own objects (slots 1-4) with turtle_attacks_4_3.
wide_band:
    STY      WV_Y
    LDA      WV_OM
    BEQ      @orig
    JSR      wide_track
    CPX      #$05
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @orig
:   LDA      XHI,X
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      $80F9,Y
    SEC
    SBC      WV_OM
    BCS      @out                   ; the band's left end still on the screen: never
    STA      WV_T1
    LDA      OBJ_X,X
    CMP      WV_T1
    BCS      @in
    BCC      @out
@right:
    LDA      $80FA,Y
    CLC
    ADC      WV_OM
    BCC      @out
    STA      WV_T1
    LDA      OBJ_X,X
    CMP      WV_T1
    BCC      @in
@out:
    LDY      WV_Y
    SEC
    RTS
@in:
    LDY      WV_Y
    CLC
    RTS
@orig:
    LDY      WV_Y
    LDA      OBJ_X,X
    CMP      $80F9,Y
    BCC      :+
    CMP      $80FA,Y
    RTS
:   SEC
    RTS

; $F072 (in place of its start, an object's terrain at its x + A, y + Y): for an object of a
; margin (its x plus the offset off the screen on 16 bits) the game's collision ring $0700 holds
; another column (it is 256 pixels wide, the screen's); the terrain then comes from the
; extension's terrain port: the margin decoder draws that column the game's way in its sandbox
; and hands back the ring's nibbles of the column, 26 rows of 16 pixels from the camera's top
; row. The answer as $C7C7 gives it: A the nibble (flags of AND #$0F), Y the caller's.
wide_terrain:
    STY      $01
    STA      $00
    LDA      WV_OM
    BNE      :+
    JMP      @game
:   LDA      #$00
    BIT      $00
    BPL      :+
    LDA      #$FF
:   STA      WV_T2
    LDA      OBJ_X,X
    CLC
    ADC      $00
    STA      WV_T1
    LDA      XHI,X
    ADC      WV_T2
    BNE      :+
    JMP      @game
:   STA      WV_T2                  ; the world's x: the camera plus x16
    STY      WV_Y
    LDA      WV_T1
    CLC
    ADC      CAMERA_X
    STA      WV_T1
    LDA      WV_T2
    ADC      CAMERA_X_PAGE
    STA      WV_T2
    LDA      WV_T1                  ; its 16-pixel column: x >> 4
    LSR      WV_T2
    ROR      A
    LSR      WV_T2
    ROR      A
    LSR      WV_T2
    ROR      A
    LSR      WV_T2
    ROR      A
    STA      TERRAIN_LO
    LDA      WV_T2
    STA      TERRAIN_HI
    LDA      TERRAIN_OK
    BEQ      @air
    LDA      OBJ_Y,X                ; its row from the camera's top row
    CLC
    ADC      $01
    STA      WV_T1
    LDA      $51
    AND      #$0F
    CLC
    ADC      WV_T1
    ROR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      #26
    BCS      @air
    LSR      A
    TAY
    LDA      TERRAIN_DATA,Y
    BCC      :+
    LSR      A
    LSR      A
    LSR      A
    LSR      A
:   LDY      WV_Y
    AND      #$0F
    RTS
@air:
    LDY      WV_Y
    LDA      #$00
    RTS
@game:
    LDA      OBJ_X,X
    CLC
    ADC      $00
    STA      $00
    LDA      OBJ_Y,X
    CLC
    ADC      $01
    STA      $01
    JMP      TERRAIN_READ
; Bank 5, the enemies' handlers: their compares of their x with the turtle's (in place of
; CMP $0480 after LDA $0480,X, to face or chase him) and their differences (in place of
; SBC $0480), on 16 bits: an object of the right margin is past him, one of the left margin
; before him, far (A kept by the compare; $FF or 1 for a difference, as 255 pixels).
wide_cmp:
    STA      WV_T1
    LDA      XHI,X
    BEQ      @same
    BMI      @left
    LDA      #$01
    CMP      #$00
    JMP      @out
@left:
    LDA      #$00
    CMP      #$01
@out:
    PHP
    LDA      WV_T1
    PLP
    RTS
@same:
    LDA      WV_T1
    CMP      OBJ_X
    RTS

wide_sbc:
    STA      WV_T1
    LDA      XHI,X
    BEQ      @same
    BMI      @left
    LDA      #$FF
    SEC
    RTS
@left:
    LDA      #$01
    CLC
    RTS
@same:
    LDA      WV_T1
    SBC      OBJ_X
    RTS
; |x - the player's x| (in place of $F046), on 16 bits: $FF when 256 or more apart.
wide_dx:
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    STA      WV_T1
    LDA      XHI,X
    SBC      #$00
    BMI      @neg
    BNE      @far
    LDA      WV_T1
    SEC
    RTS
@neg:
    CMP      #$FF
    BNE      @far
    LDA      WV_T1
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    RTS
@far:
    LDA      #$FF
    SEC
    RTS

; The collision boxes ($9AD3, in place of LDA $0440,X): Z set (no overlap) when the two objects
; X and Y are not on the same 256-pixel page; else the game's type load.
wide_hit:
    LDA      XHI,X
    CMP      XHI,Y
    BNE      :+
    LDA      OBJ_TYPE,X
    RTS
:   LDA      #$00
    RTS

; ---------------------------------------------------------------------------------------------
; The pictures (margin_freeze_slotless, margin_reserve): objects of a margin kept in hack RAM
; out of the game's slots, moved with the camera, drawn by the game's own sprite build in a slot
; lent for the draw alone.

; Y: a free picture (C clear), C set when none.
pic_free:
    LDY      #PIC_COUNT - 1
:   LDA      PIC_KIND,Y
    BEQ      :+
    DEY
    BPL      :-
    SEC
    RTS
:   CLC
    RTS

; The picture Y of slot X: its place, sprite, frame, flags, XVAL (asleep). X, Y kept.
pic_take:
    LDA      OBJ_X,X
    STA      PIC_XL,Y
    LDA      XHI,X
    STA      PIC_XH,Y
    LDA      OBJ_Y,X
    STA      PIC_Y,Y
    LDA      $0400,X
    STA      PIC_ID,Y
    LDA      $0430,X
    STA      PIC_FR,Y
    LDA      $0450,X
    STA      PIC_FL,Y
    LDA      XVAL,X
    ORA      #$01
    STA      PIC_XV,Y
    RTS

; Slot X kept as picture Y of kind 2 (its 48 bytes $0400-$06FF by 16). X, Y kept.
pic_save:
    STX      WV_T1
    STY      WV_T2
:   LDA      $0400,X
    STA      PIC_SAVE,Y
    LDA      $0500,X
    STA      PIC_SAVE + $100,Y
    LDA      $0600,X
    STA      PIC_SAVE + $200,Y
    TXA
    CLC
    ADC      #$10
    TAX
    TYA
    CLC
    ADC      #$10
    TAY
    BCC      :-
    LDX      WV_T1
    LDY      WV_T2
    RTS

; Picture Y of kind 2 put back in its slot X.
pic_restore:
    STX      WV_T1
    STY      WV_T2
:   LDA      PIC_SAVE,Y
    STA      $0400,X
    LDA      PIC_SAVE + $100,Y
    STA      $0500,X
    LDA      PIC_SAVE + $200,Y
    STA      $0600,X
    TXA
    CLC
    ADC      #$10
    TAX
    TYA
    CLC
    ADC      #$10
    TAY
    BCC      :-
    LDX      WV_T1
    LDY      WV_T2
    LDA      PIC_XL,Y
    STA      OBJ_X,X
    STA      LASTX,X
    LDA      PIC_XH,Y
    STA      XHI,X
    LDA      PIC_Y,Y
    STA      OBJ_Y,X
    LDA      PIC_XV,Y
    AND      #$FE
    ORA      #$80
    STA      XVAL,X
    LDA      #$00
    STA      PIC_KIND,Y
    RTS

; Bank 5 $8001 (in place of LDA $27 / CMP #$02, the objects' loop's start): each picture moved
; with the camera as the objects are, dropped past the objects' band (a slotless one's entry
; forgotten, the wide pass may make it again); a kept object put back once its slot is free.
wide_loop:
    LDA      WV_OM
    BEQ      @done
    LDY      #PIC_COUNT - 1
@next:
    LDA      PIC_KIND,Y
    BEQ      @skip
    LDA      STATUS_SPLIT
    BMI      :++
    LDA      PIC_XL,Y
    SEC
    SBC      CAMERA_DX
    STA      PIC_XL,Y
    LDA      PIC_XH,Y
    SBC      #$00
    BIT      CAMERA_DX
    BPL      :+
    CLC
    ADC      #$01
:   STA      PIC_XH,Y
    LDA      PIC_Y,Y
    SEC
    SBC      CAMERA_DY
    STA      PIC_Y,Y
:   LDA      PIC_XH,Y               ; within [-OM, 256 + OM)?
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      PIC_XL,Y
    CMP      WV_NOM
    BCS      @in
    BCC      @drop
@right:
    LDA      PIC_XL,Y
    CMP      WV_OM
    BCC      @in
@drop:
    LDA      PIC_KIND,Y
    CMP      #$01
    BNE      :+
    LDX      PIC_REC,Y
    LDA      #$00
    STA      REC_USED,X
    STA      REC_PIC,X
:   LDA      #$00
    STA      PIC_KIND,Y
    BEQ      @skip
@in:
    LDA      PIC_KIND,Y
    CMP      #$02
    BNE      @skip
    LDX      PIC_SLOT,Y
    LDA      OBJ_TYPE,X
    BNE      @skip
    JSR      pic_restore
@skip:
    DEY
    BPL      @next
@done:
    LDA      $27
    CMP      #$02
    RTS

; $C06D (in place of JSR $C1C6, the sprite build's objects done): each picture drawn by the
; game's own build ($C0C3) in a slot lent for it (15, or 14 when the game draws 15 its own way),
; its seven bytes put back after.
wide_pics:
    LDA      WV_OM
    BNE      :+
    JMP      SPRITE_REST
:
    LDX      #$0F
    CPX      $03E7
    BNE      :+
    DEX
:   STX      WV_K
    LDY      #PIC_COUNT - 1
@next:
    LDA      $08
    BNE      :+
    JMP      SPRITE_REST
:   LDA      PIC_KIND,Y
    BNE      :+
    JMP      @skip
:   STY      WV_P
    LDX      WV_K
    LDA      $0400,X
    STA      WV_S0
    LDA      $0430,X
    STA      WV_S0 + 1
    LDA      $0450,X
    STA      WV_S0 + 2
    LDA      OBJ_Y,X
    STA      WV_S0 + 3
    LDA      OBJ_X,X
    STA      WV_S0 + 4
    LDA      XHI,X
    STA      WV_S0 + 5
    LDA      XVAL,X
    STA      WV_S0 + 6
    LDA      PIC_ID,Y
    STA      $0400,X
    LDA      PIC_FR,Y
    STA      $0430,X
    LDA      PIC_FL,Y
    STA      $0450,X
    LDA      PIC_Y,Y
    STA      OBJ_Y,X
    LDA      PIC_XL,Y
    STA      OBJ_X,X
    LDA      PIC_XH,Y
    STA      XHI,X
    LDA      PIC_XV,Y
    STA      XVAL,X
    STX      $0C
    JSR      SPRITE_ONE
    LDX      WV_K
    LDA      WV_S0
    STA      $0400,X
    LDA      WV_S0 + 1
    STA      $0430,X
    LDA      WV_S0 + 2
    STA      $0450,X
    LDA      WV_S0 + 3
    STA      OBJ_Y,X
    LDA      WV_S0 + 4
    STA      OBJ_X,X
    LDA      WV_S0 + 5
    STA      XHI,X
    LDA      WV_S0 + 6
    STA      XVAL,X
    LDY      WV_P
@skip:
    DEY
    BMI      @done
    JMP      @next
@done:
    JMP      SPRITE_REST

; $EED7 (in place of STA $00 / INC $00, the game's search of a free slot from X to A): the
; game's own search, and when every slot is taken, in the game's own pass, the slot of an object
; in a margin (one the original would not have): it is kept as a picture with margin_reserve
; (put back when its slot is free), else removed. C clear: X the slot.
wide_find:
    STA      $00
    INC      $00
    STX      WV_T2
@loop:
    LDA      OBJ_TYPE,X
    BEQ      @free
    INX
    CPX      $00
    BNE      @loop
    LDA      WV_OM
    BEQ      @full
    LDA      WV_WIDE
    BNE      @full
    LDX      WV_T2
@margin:
    LDA      XHI,X
    BNE      @take
    INX
    CPX      $00
    BNE      @margin
@full:
    PLA
    PLA
    SEC
    RTS
@take:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @drop
    JSR      pic_free
    BCS      @drop
    JSR      pic_take
    JSR      pic_save
    TXA
    STA      PIC_SLOT,Y
    LDA      #$02
    STA      PIC_KIND,Y
@drop:
    JSR      OBJ_CLEAR
@free:
    PLA
    PLA
    CLC
    RTS
; ---------------------------------------------------------------------------------------------
; The side view's enemy list (bank 6, $80F6-$8158). Each frame the game looks at the list of the
; screen under its read-ahead column (the camera plus $F8 when going right, plus 7 when going
; left, $F089/$864A) and makes the entries the column passed this frame ($AC - x < $40). The
; hack first runs the same pass with the column out by OM (the wide pass) and records the
; entries it made; at the game's own pass a recorded entry is skipped (already made), any other
; is made as in the game (the entries already in a margin when an area starts, those refused
; for slots).

; Bank 6 $810B (in place of JSR $864A): the wide pass, then the game's.
wide_scan:
    LDA      WV_OM
    BEQ      @game
    LDA      BOSS
    BNE      @game
    LDA      #$01
    STA      WV_WIDE
    JSR      $864A
    JSR      $810E
    LDA      #$00
    STA      WV_WIDE
@game:
    JMP      $864A

; Bank 6 $80FD (in place of JMP $8417): the overworld's lists (two lookups across, the screens
; of the column's top and bottom, $8423-$84FB). Scrolling across, the same wide pass first;
; scrolling down or up the game's alone (an entry of a margin's column is made when the view
; reaches it across, as in the game).
wide_ow:
    LDA      WV_OM
    BEQ      @game
    LDA      CAMERA_DY
    BNE      @game
    LDA      #$01
    STA      WV_WIDE
    JSR      $8423
    LDA      #$00
    STA      WV_WIDE
@game:
    JMP      $8417

; $F0B2 (in place of the column's sum): $00:$AC = the camera plus $04, out by OM in the wide
; pass; a column out of the area ends the wide pass (WV_WIDE 2: nothing made).
wide_edge:
    LDA      CAMERA_X
    CLC
    ADC      LIST_OFFSET
    STA      WV_EDGE_LO
    LDA      CAMERA_X_PAGE
    ADC      #$00
    STA      WV_EDGE_HI
    LDA      WV_WIDE
    BEQ      @set
    LDA      LIST_OFFSET
    BMI      @right
    LDA      WV_EDGE_LO
    SEC
    SBC      WV_OM
    STA      WV_EDGE_LO
    LDA      WV_EDGE_HI
    SBC      #$00
    STA      WV_EDGE_HI
    BCS      @set
    BCC      @none
@right:
    LDA      WV_EDGE_LO
    CLC
    ADC      WV_OM
    STA      WV_EDGE_LO
    LDA      WV_EDGE_HI
    ADC      #$00
    STA      WV_EDGE_HI
    STY      WV_Y
    LDY      #$00
    CMP      ($49),Y                ; the area's width in screens
    LDY      WV_Y
    BCC      @set
@none:
    LDA      #$02
    STA      WV_WIDE
    LDA      CAMERA_X               ; the game's column, nothing made from it in this pass
    CLC
    ADC      LIST_OFFSET
    STA      WV_EDGE_LO
    LDA      CAMERA_X_PAGE
    ADC      #$00
    STA      WV_EDGE_HI
@set:
    LDA      WV_EDGE_LO
    STA      SPAWN_COLUMN
    LDA      WV_EDGE_HI
    STA      SPAWN_PAGE
    RTS

; Bank 6 $816A (in place of LDA $0604): in the wide pass, an entry made while a new group of
; enemies is pending ($0605, the group's kind and CHR bank set by its first spawn) is left to
; the game's pass.
wide_kind:
    LDA      WV_WIDE
    BEQ      @go
    LDA      GROUP
    CMP      #$07
    BEQ      @go
    LDA      GROUP_PENDING
    BEQ      @go
    PLA
    PLA
    RTS
@go:
    LDA      GROUP
    RTS

; Bank 6 $81C7 (in place of CMP $0614): the same for an entry that would start a new group.
wide_group:
    STA      WV_T1
    LDA      WV_WIDE
    BEQ      @game
    LDA      WV_T1
    CMP      GROUP_TIME
    BEQ      :+
    PLA
    PLA
    RTS
:   RTS
@game:
    LDA      WV_T1
    CMP      GROUP_TIME
    RTS

; Bank 6 $8237 (in place of LDA $AC / SEC / SBC $4F / STA $0480,X): a spawn's x, the read-ahead
; column less the camera, on 16 bits. The wide pass records the entry (list $42, index Y) and
; puts it to sleep with margin_freeze; the game's pass skips an entry recorded (the record
; dropped). Y kept.
wide_spx:
    STY      WV_Y
    LDA      WV_WIDE
    CMP      #$02
    BEQ      @abort
    CMP      #$01
    BEQ      @wide
    JSR      rec_find
    BCC      @make
    LDA      #$00
    STA      REC_USED,Y
    LDA      REC_PIC,Y              ; an asleep picture (slotless): the game makes it now
    BEQ      @abort
    STY      WV_T1
    TAY
    LDA      #$00
    STA      PIC_KIND - 1,Y
    LDY      WV_T1
    STA      REC_PIC,Y
    BEQ      @make
@abort:
    LDY      WV_Y
    PLA                             ; back to the list's loop: nothing made
    PLA
    RTS
@wide:
    JSR      rec_find
    BCS      @abort                 ; made already
    JSR      rec_add
    BCS      @abort                 ; no record left: the game's pass makes it
    TYA
    STA      SLOT_REC,X
@make:
    LDA      WV_EDGE_LO
    SEC
    SBC      CAMERA_X
    STA      OBJ_X,X
    STA      LASTX,X
    LDA      WV_EDGE_HI
    SBC      CAMERA_X_PAGE
    STA      XHI,X
    LDY      #$80
    LDA      WV_WIDE
    BEQ      :+
    LDY      #$82
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDY      #$83
:   TYA
    STA      XVAL,X
    LDY      WV_Y
    RTS

; C set (Y the record) when the entry (list $42/$43, index WV_Y) is recorded.
rec_find:
    LDY      #REC_COUNT - 1
@next:
    LDA      REC_USED,Y
    BEQ      @skip
    LDA      REC_IX,Y
    CMP      WV_Y
    BNE      @skip
    LDA      REC_LO,Y
    CMP      LIST_PTR
    BNE      @skip
    LDA      REC_HI,Y
    CMP      LIST_PTR + 1
    BNE      @skip
    SEC
    RTS
@skip:
    DEY
    BPL      @next
    CLC
    RTS

; Records the entry; C set when no record is free.
rec_add:
    LDY      #REC_COUNT - 1
:   LDA      REC_USED,Y
    BEQ      :+
    DEY
    BPL      :-
    SEC
    RTS
:   LDA      #$01
    STA      REC_USED,Y
    LDA      WV_Y
    STA      REC_IX,Y
    LDA      LIST_PTR
    STA      REC_LO,Y
    LDA      LIST_PTR + 1
    STA      REC_HI,Y
    CLC
    RTS

; Bank 6 $829A (in place of LDA $0480,X / BPL / LDY #$C3): a spawn faces the screen's middle
; (Y = $C3 facing left from the right, $C2 from the left).
wide_face:
    LDA      XHI,X
    BEQ      @screen
    BMI      @left
    LDY      #$C3
    RTS
@left:
    LDY      #$C2
    RTS
@screen:
    LDY      #$C2
    LDA      OBJ_X,X
    BPL      :+
    LDY      #$C3
:   RTS

; ---------------------------------------------------------------------------------------------
; The aids (components: each works without the widescreen, its hook its own).

; No slowdown (the component no_slowdown): the NMI's call $F481 (in place of JSR $F481): nearly
; a frame more of CPU time each frame (overclock 255, armed at line 240: an NMI that runs past
; its frame finishes before the next one), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      NMI_CALL

; Smooth scrolling (the component smooth_scroll): $C44C, in the NMI's scroll copy (in place of
; LDA $FC / STA $03DB). The game keeps its scroll one frame in hand ($03DB/$03DC, $C434): the
; next picture is scrolled to $03DD/$03DE, the camera of the frame before. The camera on 16
; bits of $FD/$FC is kept here from frame to frame ($50:$4F less its lead on $FD across, the
; same down with $52:$51 and $FC) and the one of $03DE reported, in play only ($1B 4, $34 6,
; the information screen shut): the overworld and the side views, x and y.
wide_smooth:
    LDA      $1B
    CMP      #$04
    BNE      @none
    LDA      PLAY_STATE
    CMP      #$06
    BNE      @none
    LDA      $35
    BNE      @none
    LDA      WV_SM_VALID
    BEQ      @keep
    LDA      WV_SM_XL
    STA      REPORT + 1
    LDA      WV_SM_XH
    STA      REPORT + 2
    LDA      WV_SM_F
    STA      REPORT + 3
    LDA      WV_SM_YL
    STA      REPORT + 4
    LDA      WV_SM_YH
    STA      REPORT + 5
    LDA      #$07                   ; x, its fraction, y
    STA      REPORT
    BNE      @keep
@none:
    LDA      #$00
    STA      REPORT
    STA      WV_SM_VALID
    BEQ      @done
@keep:                              ; this frame's $FD/$FC on 16 bits, for the next report
    LDA      CAMERA_X
    SEC
    SBC      $FD                    ; the camera's lead on $FD (signed, small)
    STA      WV_T1
    LDA      CAMERA_X
    SEC
    SBC      WV_T1
    STA      WV_SM_XL
    LDA      CAMERA_X_PAGE
    SBC      #$00
    BIT      WV_T1
    BPL      :+
    CLC
    ADC      #$01
:   STA      WV_SM_XH
    LDA      $6C
    STA      WV_SM_F
    LDA      $51
    STA      WV_SM_YL
    LDA      $52
    STA      WV_SM_YH
    LDA      #$01
    STA      WV_SM_VALID
@done:
    LDA      $FC
    STA      $03DB
    RTS

; Level select (the component level_select): the information screen's last state (bank 3
; $AA64, in place of LDA $31 / AND #$0C, its test of Up and Down newly pressed). Select newly
; pressed ($31 bit 5; the screen has no use for it) starts the next area (1-6, then 1 again) the
; way the game's continue does ($CD70-$CD94): $48 and $5D the area, the Technodrome (5) a side
; view of its own ($5C 1, $5D 0), the information screen shut and the area's start ($34 2). The
; turtles keep their health.
wide_level:
    LDA      $31
    AND      #$20
    BEQ      @game
    LDA      $48
    CLC
    ADC      #$01
    CMP      #$06
    BCC      :+
    LDA      #$00
:   STA      $48
    STA      $5D
    LDX      #$00
    CMP      #$05
    BNE      :+
    INX
    LDA      #$00
    STA      $5D
:   STX      $5C
    LDA      #$00
    STA      $35
    STA      $D0
    LDA      #$02
    STA      PLAY_STATE
    PLA                             ; out of the screen's handler, back to the NMI
    PLA
    RTS
@game:
    LDA      $31
    AND      #$0C
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Teenage Mutant Ninja Turtles (USA) widescreen hack pack.

Usage: python -I tools/build.py <Teenage Mutant Ninja Turtles (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-ROM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/tmnt.rs), drawn by the game's own column routines.
"""

NAME = 'Teenage Mutant Ninja Turtles (USA) widescreen'
SOURCE_CRC = 0xEE921D8E         # Teenage Mutant Ninja Turtles (USA), data without the header
# The builds: (name, region, European code). The European builds (Europe, its Virtual Console,
# Italy) have the USA's code with the fixed bank's code moved from $C460 (29 bytes, 31 from
# $E300): their places come from EUROPE_PLACE, the hooks' bytes that hold a moved address from
# EUROPE_BYTES, and the pack is assembled with -D EUROPE.
BUILDS = {
    0xEE921D8E: (NAME, 'ntsc', False),
    0x00AD1189: ('Teenage Mutant Hero Turtles (Europe) widescreen', 'pal', True),
    0x80107F84: ('Teenage Mutant Hero Turtles (Europe) (Virtual Console) widescreen', 'pal', True),
    0x6F27300B: ('Teenage Mutant Ninja Turtles (Italy) widescreen', 'pal', True),
}
EUROPE = False


def europe_place(place):
    """A USA place in the European builds."""
    if isinstance(place, tuple) or place < 0xC460:
        return place
    return place + (29 if place < 0xE300 else 31)


EUROPE_BYTES = {
    0xC001: 'a9 02 20 c4 ce',
    0xC3F3: '20 a0 f4',
    (5, 0x801D): '20 80 f1',
    (5, 0x8020): '20 32 80 20 49 80 20 22 ef',
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (bank, address) of a switchable one.
HOOKS = [
    # The NMI's last call (JSR $C413, the scroll copy): the frame's settings.
    (0xC3FF, '20 13 c4', lambda s: jsr(s['wide_nmi'])),
    # The sprite build's start (LDA #$02 / JSR $CEA7): the sprite page declared.
    (0xC001, 'a9 02 20 a7 ce', lambda s: jsr(s['wide_spr_start'])),
    # A sprite's x from its object's x and its offset, clipped at the screen's edges.
    (0xC151, 'a5 03 30 29 a5 17 30 1e 18 65 03 9d 03 02',
     lambda s: jsr(s['wide_sx']) + branch(0xB0, 0xC154, 0xC170) + jmp(0xC15F)),
    # The sprite build's objects done (JSR $C1C6): the pictures drawn.
    (0xC06D, '20 c6 c1', lambda s: jsr(s['wide_pics'])),
    # The game's search of a free slot (STA $00 / INC $00): a margin object's slot taken when
    # every one is.
    (0xEED7, '85 00 e6 00', lambda s: jsr(s['wide_find'])),
    # An object's slot cleared: its high byte of x with it.
    (0xEF48, 'a9 00 9d 00 04', lambda s: jsr(s['wide_clear'])),
    # An object's terrain at its x + A, y + Y: from the terrain port for one in a margin.
    (0xF072, '84 01 85 00 bd 80 04 18 65 00 85 00', lambda s: jmp(s['wide_terrain'])),
    # |x - the player's x|, on 16 bits.
    (0xF046, 'bd 80 04 38 ed 80 04', lambda s: jmp(s['wide_dx'])),
    # The enemy list's read-ahead column (the camera plus $F8 or 7), out by the objects' margin
    # in the wide pass.
    (0xF0B2, 'a5 4f 18 65 04 85 ac a5 50 69 00 85 00', lambda s: jsr(s['wide_edge'])),
    # Bank 5, the objects' loop's start (LDA $27 / CMP #$02): the pictures moved.
    ((5, 0x8001), 'a5 27 c9 02', lambda s: jsr(s['wide_loop'])),
    # Bank 5, the objects' loop: the camera's motion taken off an object's x, on 16 bits.
    ((5, 0x801D), '20 61 f1', lambda s: jsr(s['wide_cam'])),
    # Its handler, animation and motion, skipped while asleep.
    ((5, 0x8020), '20 32 80 20 49 80 20 03 ef', lambda s: jsr(s['wide_act'])),
    # Its band: removed past [4, 252) across, out by the objects' margin.
    ((5, 0x80B1), 'bd 80 04 d9 f9 80 90 18 d9 fa 80 b0 13',
     lambda s: jsr(s['wide_band']) + branch(0xB0, 0x80B4, 0x80D1) + jmp(0x80BE)),
    # Bank 5, the enemies' handlers: their x against the turtle's, on 16 bits.
] + [((5, a), 'cd 80 04', lambda s: jsr(s['wide_cmp']))
     for a in (0x89DF, 0xAB18, 0xABAF, 0xAC2E, 0xAC8E, 0xB277, 0xBE20, 0xBE6B, 0xBF7D)] + [
    ((5, 0x8379), 'ed 80 04', lambda s: jsr(s['wide_sbc'])),
    ((5, 0x83A2), 'ed 80 04', lambda s: jsr(s['wide_sbc'])),
    # Bank 6, the side view's enemy list: a wide pass before the game's own.
    ((6, 0x810B), '20 4a 86', lambda s: jsr(s['wide_scan'])),
    # Bank 6, the overworld's lists: the same wide pass when scrolling across.
    ((6, 0x80FD), '4c 17 84', lambda s: jmp(s['wide_ow'])),
    # An entry that would change the group of enemies (and their CHR bank) is the game's.
    ((6, 0x816A), 'ad 04 06', lambda s: jsr(s['wide_kind'])),
    ((6, 0x81C7), 'cd 14 06', lambda s: jsr(s['wide_group'])),
    # A spawn's x: at the read-ahead column, on 16 bits; the wide pass records its entries.
    ((6, 0x8237), 'a5 ac 38 e5 4f 9d 80 04', lambda s: jsr(s['wide_spx'])),
    # A spawn's facing, from its side of the screen.
    ((6, 0x829A), 'bd 80 04 10 02 a0 c3', lambda s: jsr(s['wide_face'])),
    # The collision boxes' overlap: objects of another 256-pixel page never touch.
    ((6, 0x9AD3), 'bd 40 04', lambda s: jsr(s['wide_hit'])),
]
# The game's code the hack relies on: (place, length).
CHECKS = [
    (0xC413, 0x03), (0xC7C7, 0x03), (0xC0C3, 0x03), (0xC1C6, 0x03), (0xEEDB, 0x0E), (0xCEA7, 0x03), (0xC15F, 0x03), (0xC170, 0x03), (0xF161, 0x18),
    (0xEF03, 0x1E), ((5, 0x8032), 0x03), ((5, 0x8049), 0x03), ((5, 0x80BE), 0x03),
    ((5, 0x80D1), 0x03), ((5, 0x80F9), 0x08), ((6, 0x864A), 0x03), ((6, 0x810E), 0x04), ((6, 0x8417), 0x0C),
]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the three subtractions from the turtle's health made 0: an enemy's touch or
    # shot (bank 6 $98DB SBC $00, the damage of the enemy's kind from $8B01), the hurting tiles
    # and the river's weeds (bank 4 $9A5C SBC #$10), the overworld's hazards (bank 4 $A5D4,
    # LDA #$10). The falls and the time limits that end a turtle at once are kept.
    ('invincible', 'Invincible (falls still kill)', 'Invincible (les chutes tuent toujours)', [
        ((6, 0x98DB), 'e5 00', 'e9 00'),
        ((4, 0x9A5C), 'e9 10', 'e9 00'),
        ((4, 0xA5D4), 'a9 10', 'a9 00'),
    ]),
    # No slowdown: the NMI's call JSR $F481.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC3F3, '20 81 f4', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's scroll copy (LDA $FC / STA $03DB).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xC44C, 'a5 fc 8d db 03', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the information screen's test of Up and Down (bank 3 $AA64).
    ('level_select', 'Level select (Start, then Select: next area)',
     'Choix du niveau (Start, puis Select : zone suivante)', [
        ((3, 0xAA64), 'a5 31 29 0c', lambda s: jsr(s['wide_level'])),
    ]),
]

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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + (['EUROPE'] if EUROPE else [])
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        if EUROPE:
            original = EUROPE_BYTES.get(address, original)
            address = europe_place(address)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(europe_place(address) if EUROPE else address), length)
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
    global NAME, REGION, EUROPE
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of TMNT'
    NAME, REGION, EUROPE = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
