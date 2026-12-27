# Kid Icarus (USA, Europe): the widescreen hack

This document describes completely the modification of *Kid Icarus (USA, Europe)* that Zaxnes
ships as a built-in hack pack, and of its Rev 1 and the Rev 1's Virtual Console release. The
appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces.

Studied from the local disassembly in `kidicaruswide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: the mapper is
MMC1, not UNROM as `HANDOFF.md` says, and the sprite page is rotated, section 2).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Kid Icarus (USA, Europe)*, MMC1, 128 KiB PRG, CHR-RAM, 8 KiB PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `D9F0749F` |
| Pack | `ki-widescreen.zxpk` (format 2, NTSC, MMC1); `ki-rev1-widescreen.zxpk` (Rev 1, data CRC `D67FD6A6`), `ki-rev1-vc-widescreen.zxpk` (its Virtual Console release, `654EC7C0`) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`) and in banks 2, 3 and 5; nothing in the game's free space |

## 2. The game

- MMC1: 8 banks of 16 KiB, the last fixed at `$C000`. The code bank at `$8000` is `$BE`: 2 for
  world 1 (vertical) and world 2 (across), 3 for world 3 (vertical) and the sky world, 5 for the
  fortresses, 1 and 6 for the title, the story and the menus.
- The world is `$012F` (0-3), the stage in it `$0130` (0-2; the fortress after the third). Worlds
  1 and 3 are vertical: one screen wide, closed on themselves across (Pit and the enemies walk off
  one side and come in at the other), scrolled up only (`$FD` the line, `$1A` the screen,
  counting down). World 2 and the sky world scroll right only: the camera is `$1B` x 256 + `$FE`,
  the screen at the left edge `$1B` - 1. A fortress is an 8 x 8 map of one-screen rooms (`$46` the
  room, `$70AF` the map in PRG-RAM), changed by a flip when Pit walks off one.
- The game runs in its NMI (a handler per mode, through `$6FFA`): the sprite copy first
  (`$EB2E`), the PPU's updates, the frame's logic, then `$C856` (the sound) last. Between two NMIs
  each stage loop (bank 2 `$8095` and `$9A38`, bank 3 `$8095` and `$9CD5`, bank 5 `$8094`) stirs
  the random number `$26` (`$EB21`) at each turn and tests `$AB` (bit 7: the stage cleared).
- Objects: `$0700`, one slot of 16 bytes (slots `$C0`-`$D8` of 8 bytes in world 2) per object: y at
  +0, the kind at +1, x at +3, all 8-bit on the screen. Pit is `$20`. Each object draws its
  sprites in the page's bytes of its slot (`$0200` + slot); at the frame's end `$EEB8` rotates the
  page (the 32 bytes at `$0260` swapped with those at `$43`, which steps through `$60`-`$E0`: the
  flicker) and `$EE9B` swaps them back before the next frame's drawing.
- World 2: when the camera moves, `$27` is 1 and every object's x is moved left by it (`$9F17`).
  Two lists place objects by the camera: the items (slot `$50`, `$AA07`: the entry at `$A1`, made
  at the camera `screen x 256 + column x 16` exactly, if the slot is free; skipped once passed)
  and the moving platforms (kind `$78`, `$A936`: each of the slots `$60`-`$90` has a list of 8
  entries, an entry made at its camera exactly, at x `$F8`, whatever the slot held). The other
  enemies come from the screen itself: the Rokman wave of four at the player's column from the
  top when slots `$60`-`$90` are all free (`$9F54`), the snakes out of the pots of the screen
  (`$A65B`: a cell of the screen, sampled from the frame counter, holding tile `$6F`).
- Collisions are 8-bit compares of screen coordinates: an arrow's hit (`$D941`/`$D95C`), a touch
  (`$D963`), Pit's touch (`$DA09`). Pit's arrows end on a timer, about 48 pixels from him.
- Pit's health is `$A6`. A touch or a shot takes its amount from a table (`$DB2E`); the hurting
  tiles take 1 every 32 frames (`$CFA3`); the sky world's damage `$07FF` (bank 3 `$B149`). A fall
  ends a life. Paused is `$38` = 2; the buttons pressed this frame `$18` (Select `$20`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/kidicarus.rs`):
  - a vertical stage closes on itself: the world left of the screen is the stage's right side and
    the world right of it its left side; each margin tile is the stage row's own tile there, from
    the row the game drew whole (32 tiles) as it scrolled in, with its attribute bits;
  - world 2 and the sky world: the screens around, decoded from the ROM the way the game decodes
    a screen into its buffers (bank 2 `$AE60` / bank 3 `$B8A2`: the attribute fill, then
    structures placed at a cell until `$FD`, each structure rows of metatiles until `$FF`, their
    attribute bits; a metatile 4 tiles), from the stage's list of screens (`$BB04`; the sky
    world's `$BE7C`, its screens 1-12 looping until 50 enemies are down, `$C9`);
  - a fortress: the rooms left and right of the screen's on the map, built as the game builds a
    room (bank 5 `$916F`: the same decoder with the fortress's tables in PRG-RAM, the openings of
    its walls `$955F`, its changed cells `$960E` from the list `$71BD`, attribute row 6 cleared);
    a side with no room on the map is empty; nothing while a room is being changed (`$3A`);
  - every row is checked against the centre (30 of 32 tiles): the title, the menus, the status
    lines and the transitions keep empty margins.
- **The frame's end** (`$C856`, the NMIs' last call, in place of `LDA $B6 / PHA`): with no
  margin, nothing (12 cycles). Otherwise the margin asked for (248 at most), the CPU time, the
  extension's sprite layout (second sprite page, high bytes kept per page), the page declared,
  then the sprites (below), each place in the page mapped through the rotation (`$43`). The
  tables are first cleared, 16 bytes a frame for 16 frames, the second page off meanwhile. Not in
  the NMI's first part: what it writes to the PPU must stay within the vertical blank.
- **Enemies and items in the margins** (`margin_enemies`, on; the objects' margin OM = the
  margin, 248 at most):
  - in a vertical stage each sprite of the stage's objects (Pit included; not the hearts and the
    life, the page's first 16 bytes and its last sprite) is drawn again in the margin that shows
    its place, on the second page: at x - 256 when x >= 256 - OM, at x + 256 when x < OM. The
    margins are the same places as the screen: what is there is these objects;
  - in world 2 an entry of the two lists whose camera is within OM ahead is in the right margin,
    at the place the camera brings it to the game's (x 256 + Q - C for an item, `$F8` + Q - C
    for a platform, Q the entry's camera, C the camera now), until the game makes it there;
  - in world 2 and the sky world, an object the game removes at the left edge (`$DD2B`, every
    removal; its sprites all below 16 or wrapped from 240) is drawn on as it was, moving with the
    camera, until past the left margin (8 such pictures at most); a sprite of an object across
    the screen's edge (x from 240 and the sprite wrapped below 16, or the other way) is drawn in
    the margin it is in, not at the other edge.
- **Asleep, tint, reserve, slotless** (world 2's list objects):
  - with `margin_freeze` and `margin_freeze_slotless` on (the defaults), an entry ahead is a
    picture: the game's own drawing of its sprite set (`$C667` set `$1B` for a platform, `$19` or
    `$C4CD` set `$36` for an item, as `$A9F4` and `$AA98` pick them) in a scratch slot (`$E0`,
    its object bytes and sprites put back after), copied to the second page; it takes no slot, and
    the game makes the object at Q as the original does, its slots untouched;
  - `margin_freeze_tint` draws the pictures and the asleep objects in grey;
  - with `margin_freeze_slotless` off, an asleep platform ahead takes its slot (made as `$A97B`
    makes it), its handler not run (`$A9A4`): drawn at its place, the game making it again at Q;
  - with `margin_freeze` off, a platform ahead is awake in its slot: its handler runs as if at x
    `$F8` (its place at the screen's edge; it moves up and down only), then it is drawn at its
    place; at Q the game makes it again, at y `$80`;
  - `margin_reserve` (on): a platform ahead takes its slot only while one of the other three
    slots of `$60`-`$90` is busy, so that the game's wave of four (all four free, `$9F54`) is never
    held back; meanwhile it is a picture. Off, it takes its slot as soon as it is free;
  - the items do not act: they are pictures whatever the options;
  - a margin object in a slot is kept out of every collision (`$D948`, `$D963`, `$DA09`: no hit
    when the object or the other one is one), its x high byte in hack RAM.
- **No slowdown** (component `no_slowdown`, on): the NMIs' sprite copy (`$EB2E`, in place of
  `LDA #$00 / STA $2003`): overclock 255 first. Off, the frame's end asks for 48 lines with an
  objects' margin and 4 without (section 5).
- **Smooth scrolling** (component `smooth_scroll`): each stage loop's stirring (in place of
  `JSR $EB21`), the NMI's work done: in a vertical stage y = screen x 240 + line (`$1A`, `$FD`;
  modulo 65536, decreasing as Pit climbs); in world 2 and the sky world x = (`$1B` - 1) x 256 +
  `$FE`; in a fortress (rooms of one screen) nothing.
- **Level select** (component `level_select`): each stage loop's call after its end test (in
  place of `JSR $E198`): paused, Select clears the stage as its end does (bit 7 of `$AB`): the
  next stage, the fortress after the third, the next world after the fortress. In the sky world
  first the flight on to Medusa (`$C9` = 50, the count of enemies down its screens loop for,
  `$B61E`), then, there, its end. The story flags (the items, the score) are not changed.
- **Invincible** (component `invincible`): `SBC ($00),Y` at `$DB2E` becomes `SBC #$00` (touches
  and shots), `DEC $A6` at `$CFA3` NOPs (the hurting tiles), bank 3 `SBC $07FF` at `$B149`
  `SBC #$00` (the sky world). A fall still ends a life (the label says so). No debug invincibility
  nor stage select was found in the disassembly (no dead test of the controller in the stages'
  code), so the aids are the hack's own.

Not here, for this game:

- **Attacks limited to 4:3** (A4): nothing Pit can hit is ever in a margin. His arrows end on a
  timer about 48 pixels from him. In a vertical stage the margins are the same places as the
  screen (the stage closes on itself): their objects are the screen's, drawn again, and an arrow
  past the edge would be an arrow going round the stage, which the game does not do. In world 2
  the margins hold the items and the platforms (the platforms' handler has no hit test) and
  pictures; a fortress's margins are other rooms, whose enemies the game makes only when Pit
  enters them.
- **Edge spawns** (A5) in the stages and the fortresses: no generator there makes enemies at the
  screen's edge: the Rokman wave falls at the player's column from the top (`$9F54`, `$A3D7`),
  the snakes come out of the pots of the screen (`$A65B`), a vertical stage's enemies are made by
  height from its list (`$8434`), a fortress's with its room. The sky world's waves enter at the
  edges: see the limits.
- **Enemies in a fortress's margins** (A2, A3, A6): a room's enemies are made when Pit enters it
  (all eight slots, state `$48`, bank 5), and fly within it; the rooms of the margins have none in
  the game's state, so none is drawn (no picture of enemies that do not exist).
- **Asleep, reserve, slotless in a vertical stage** (A3, A6): nothing is made ahead across (the
  enemies come by height, and the margins are the screen's own places).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects drawn in the margins: a vertical stage's sprites at the stage's other side, world 2's items and platforms ahead, the objects leaving left, the sprites across the edges |
| `margin_freeze` | 5 | on | world 2's platforms ahead asleep (not run) until the game makes them |
| `margin_freeze_tint` | 6 | on | the asleep objects and the pictures in grey |
| `margin_reserve` | 9 | on | a platform ahead takes its slot only while the game's wave of four cannot come |
| `margin_freeze_slotless` | 10 | on | an asleep platform takes no slot: a picture until the game makes it |
| `invincible` | 1 | off | touches, shots, hurting tiles and the sky world's damage take nothing; falls still end a life |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes: y in a vertical stage, x across |
| `level_select` | 4 | off | paused in a stage or a fortress, Select: the next stage (the sky world: on to Medusa, then its end) |

With a margin of 0 the game is the original (section 5); with every option off and a margin, the
original's objects on the screen only.

## 5. Checks

- **Margins**: stage 1-1 and 3-1 (the stage's other side), 2-1, 2-2 and 2-3 (continuous with the
  centre on both sides as the camera moves; the start's left margin empty), the sky world, the
  fortress of 1-4 (its rooms left and right, the openings and the changed cells of each, the room
  change's 50 frames with empty margins).
- **Vertical stages' objects**: Pit and the snakes of 1-1 drawn again in the margin of their place
  (Pit at x 37 also at 293, at 202 also at -54).
- **World 2's lists**: 2-3, the platforms of screen 5 drawn grey in the right margin, moving left
  with the camera, white at the screen's edge where the game makes them; the harp of 2-1 likewise
  (it shows one frame late at the hand-over: the frame the game makes it, at x 0, it draws
  nothing, as in the original). The objects the game made over 2400 frames of 2-3, with margin 0
  and 128 (defaults): the same seven platforms, the same slots and x, at the same cameras.
  `margin_freeze` off: the platform ahead in slot `$70` moves up (y `$7C`, `$74`, `$6D`) in the
  margin; `margin_freeze_slotless` off: in its slot, y `$80` kept; defaults: the slot left to the
  game.
- **Leaving**: 2-1, the harp and the Rokman drawn on in the left margin after the game removed
  them at the edge.
- **Invincible**: 1500 frames of 2-1 into the enemies: health 7 kept, 7 to 5 without.
- **Level select**: 1-1 to 1-2 and on; 2-1 to 2-2, 2-3, the fortress 2-4, then world 3; the sky
  world to Medusa's part (`$C9` = `$32`).
- **Smooth scrolling**: world 2, 600 frames: the reported x against the picture's scroll, a
  constant offset of 256 on all 519 frames the camera moved (neither late nor early).
- **Parity**: 4000 frames from power-on (title, story, stage 1-1, walking and jumping), against
  the ROM without the pack: at margin 0, the frame counter the same at every frame and the RAM and
  PRG-RAM the same at frames 1000, 2000, 3000 and 4000 but the random number `$26` (stirred
  between NMIs by the stage loop, a few cycles fewer each frame: REQUIREMENTS D11) and the
  stack's bytes.
- **CPU time**: with an objects' margin and `no_slowdown` off, 48 lines; without, 4. Over 2400
  frames of 1-1 and of 2-3, against margin 0 with the same inputs: never a frame behind (the
  game's own lag frames are sometimes absorbed: a frame ahead). The stirring (`$EB21`-`$EB2D`) is
  the catalogue's idle loop, so that the overclock does not stir the random number more.
- Rev 1 and its Virtual Console release: the fixed bank's code from `$C025` on is moved, by `$38`
  from the hurting tiles (`$CFDB`, `$D980`, `$D99B`, `$DA41`, `$DB66`, `$DD63`, `$EB59`, `$EB66`,
  `$E1D0`); bank 3's sky world 5 bytes earlier (`$B144`, its tables `$BE77`, `$BEC1`, `$BCA3`,
  the decoder's `REV1`); banks 2 and 5 at the same places, their calls changed. The builder takes
  each build's places (`configure`) and checks every hook's bytes; both played into stage 1-1 at
  margin 128 with every option on: every part found, the margins and the sprites drawn.
- The Japanese original (Famicom Disk System, *Hikari Shinwa*) is another format, not a
  cartridge build.

## 6. Limits

- The sky world's objects: its enemies come in timed waves at the screen's edges (bank 3, slots
  `$60`-`$90`, kinds `$20`/`$21`, `$30`/`$31`); they are not pushed to the wide view's edge nor
  made in the margins (not done yet). Its objects leaving left and its sprites across the edges
  are drawn in the margins.
- World 2's other enemies (the Rokman, the snakes) live in the screen's coordinates only, by the
  game's design (made at the player's column, out of the screen's pots): the pots of the margins
  give no snake.
- No sprite in the vertical margins (the extension has no y high byte): the vertical stages'
  margins are across only.
- The sprites of the margins share the console's 64 sprites with the screen's and the second
  page's 64: more flicker when many objects show.
- A picture leaving left moves with the camera only, its last pose; it is removed past the left
  margin.

---

## Appendices

### A. `src/wide.s`

```asm
; Kid Icarus (USA, Europe) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, and the game's own tables in ROM).
; Its registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/kidicarus.rs): the vertical
; stages' rows around, the horizontal stages' screens, the fortresses' rooms left and right.
;
; The game runs in its NMI; between two NMIs a stage's loop stirs the random number $26 at each
; turn ($EB21). The widescreen's frame work runs at the NMI's last call ($C856), after the game's
; logic; it costs 12 cycles a frame with no margin, more with one: the stir loop turns a little
; less, so the random number differs from the original's (REQUIREMENTS D11); the frames, the
; objects, the level and the player do not otherwise.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: second sprite page; bit 5: high bytes kept per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites of 4 bytes
PAGE2_HI        = EXT + $400    ; its high bytes at +4n, flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_RESERVE     = $02           ; bit 9 (second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (second byte): margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 48            ; the scanlines of CPU time the margins' sprites and pictures take
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 4             ; without an objects' margin: the frame's settings
.endif

; Hack RAM ($3200-$32FF and $3500-$37EF: $3300-$34FF is the second sprite page).
WV_M            = EXT + $200    ; the margin of this frame
WV_OM           = EXT + $201    ; the objects' margin (0: margin_enemies off or no margin)
WV_MODE         = EXT + $202    ; 0 none, 1 a vertical stage, 2 world 2, 3 the sky world
WV_P2N          = EXT + $203    ; the second page's sprites placed this frame
WV_P2OLD        = EXT + $204    ; and the last frame
WV_LO           = EXT + $205    ; scratch
WV_HI           = EXT + $206
WV_TL           = EXT + $207    ; a picture's x, 16 bits
WV_TH           = EXT + $208
WV_TINT         = EXT + $209    ; the picture's sprites greyed (1) or not (0)
WV_K            = EXT + $20A    ; loop counters
WV_E            = EXT + $20B
WV_D            = EXT + $20C
WV_INIT         = EXT + $20D    ; $A5 once the tables are cleared
WV_SX           = EXT + $20E    ; scratch: a slot
WV_N            = EXT + $20F
WV_LG           = EXT + $240    ; a sprite's place in the slots' order
WV_OI           = EXT + $241    ; scratch of oam_of
WV_XHIF         = EXT + $242    ; a margin object was made (xhi_clear to do out of world 2)
WV_SAVE         = EXT + $210   ; 16 bytes: the scratch slot's object bytes
WV_OAMSV        = EXT + $220    ; 32 bytes: the scratch slot's sprites
WV_QL           = EXT + $250    ; by slot / 16: the list entry of a margin object in that slot
WV_QH           = EXT + $260
WV_SLT          = EXT + $270    ; by slot / 16: the x its sprites were drawn at, 16 bits
WV_STH          = EXT + $280
WV_STN          = EXT + $290    ; by slot / 16: greyed
WV_XHI          = EXT + $500    ; by object offset: the high byte of a margin object's x
LEAVE           = EXT + $600    ; 8 records of 32 bytes: a picture of an object leaving left
LEAVE_N         = 8

; The game.
PPU_CTRL        = $2000
OAM_ADDR        = $2003
OAM_DMA         = $4014
.ifndef STIR
STIR            = $EB21         ; the stage loop's stirring of the random number (Rev 1: $EB59)
.endif
.ifndef PAUSE_TASK
PAUSE_TASK      = $E198         ; the stage loop's call the level select goes on to (Rev 1: $E1D0)
.endif
SOUND_BANK      = $B6           ; the bank in use, which the frame's last call ($C856) keeps
SOUND_GO        = $C859         ; that call after its LDA $B6 / PHA
DRAW_SET        = $C667        ; draws sprite set A at the object X's place (OAM $0200 + X)
DRAW_SET2       = $C4CD         ; the same for the sets of $C529's table
K78_BODY        = $A9A9         ; bank 2: the rest of the kind $78 handler
.ifndef PIT_TOUCH_GO
PIT_TOUCH_GO    = $DA0D         ; the player's touch test after its first test (Rev 1: $DA45)
PIT_TOUCH_NO    = $DA05         ; its "no touch" exit (Rev 1: $DA3D)
.endif
CODE_BANK       = $BE           ; the bank at $8000: 2 the stages, 3 world 3 and the sky, 5 fortresses
PAUSED          = $38           ; 2 paused
PAD_EDGE        = $18           ; the buttons pressed this frame
STAGE_FLAGS     = $AB           ; bit 7: the stage cleared (bank 2, $809C)
WORLD           = $012F         ; 0-3: 0 and 2 vertical, 1 across, 3 the sky
STAGE           = $0130         ; the stage in the world
SCROLL_Y        = $FD           ; a vertical stage's scroll: line 0-239 of its screen
SCREEN_Y        = $1A           ; its screen, down (it counts down as Pit climbs)
SCROLL_X        = $FE           ; a horizontal stage's scroll
SCREEN_X        = $1B           ; its screen right of the left one
CAM_MOVED       = $27           ; world 2: 1 when the camera moved this frame ($AB58)
SKY_KILLS       = $C9           ; the sky world: the enemies down ($9E5B)
SKY_LOOPS       = $32           ; its screens loop until that many ($B61E)
ITEM_INDEX      = $A1           ; world 2: the next entry of the items' list ($AA18)
OAM_ROT         = $43           ; the sprite page's rotated block ($EEB8)
OBJ_Y           = $0700
OBJ_KIND        = $0701
OBJ_DATA        = $0702
OBJ_X           = $0703
OAM             = $0200
SCRATCH         = $E0           ; the slot the pictures are drawn in (put back after)
K78_LIST        = $BDB3         ; bank 2: 4 lists of 8 entries (stage, screen, scroll; $FF ends)
ITEM_COUNT      = $BC2A         ; bank 2: the items' list: its count, then 4 bytes an entry
ITEM_LIST       = $BC2B

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset ($C002, in place of LDA #$00 / STA $2000, before the wait for the PPU): the margin
; asked for, the most the decoder fills (the extension gives the host's when it is less). The
; wait polls $2002 every 7 cycles (LDA 4, BPL 3); this path takes 28 cycles more than the game's
; two instructions (JSR 6, the stores 12, NOPs 6, RTS 6, the two NOPs back at $C005 4, less the
; game's 6), four polls exactly: the wait ends on the same cycle as the original's.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      PPU_CTRL
    NOP
    NOP
    NOP
    RTS

; No slowdown (the component no_slowdown): the NMIs' sprite copy ($EB2E, in place of LDA #$00 /
; STA $2003): nearly a frame more of CPU time (overclock 255), then the game's two instructions.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      OAM_ADDR
    RTS

; ---------------------------------------------------------------------------------------------
; The frame's end (each mode's NMI calls $C856, the sound, last; in place of LDA $B6 / PHA, a
; JMP): the game's logic is done and its sprite page built for the next NMI's copy. The margin,
; the CPU time, the extension's sprite layout, the page declared (its high bytes from 0), then
; the high bytes and the second page; then the game's two instructions and on. X and Y kept. Not
; in the NMI's first part: what it writes to the PPU must stay within the vertical blank.
wide_late:
    LDA      WIDE_HOST              ; no margin: nothing to do (12 cycles more than the game's
    BNE      :+                     ; two instructions, the NMI's time nearly the original's)
    LDA      SOUND_BANK
    PHA
    JMP      SOUND_GO
:   TXA
    PHA
    TYA
    PHA
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   STA      WIDE_REQ
    STA      WV_M
    LDX      #$00
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDX      WV_M
:   STX      WV_OM
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work
    BNE      :++
    LDA      #HACK_LINES_0
    LDX      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      WV_INIT                ; first the tables cleared, 16 bytes a frame (the NMI's
    CMP      #$A5                   ; time stays the original's; the second page off meanwhile)
    BEQ      :+
    JSR      wide_clear_step
    LDA      #$00
    STA      WIDE_LAYOUT
    JMP      @end
:   LDA      #$24                   ; the second sprite page, high bytes kept per page
    STA      WIDE_LAYOUT
    LDA      #$02                   ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_P2N
    STA      WV_TINT
    JSR      frame_mode
    LDA      WV_MODE
    CMP      #$02
    BEQ      :+
    LDA      WV_XHIF                ; out of world 2: no margin object in a slot
    BEQ      :+
    JSR      xhi_clear
:   LDA      WV_OM
    BEQ      @done
    LDA      WV_MODE
    CMP      #$01
    BNE      :+
    JSR      dup_sprites
    JMP      @done
:   CMP      #$02
    BNE      :+
    JSR      world2_frame
    JMP      @done
:   CMP      #$03
    BNE      @done
    JSR      leave_frame            ; the sky world: no list of the kinds above
    JSR      wrap_frame
@done:
    JSR      page2_finish
@end:
    PLA
    TAY
    PLA
    TAX
    LDA      SOUND_BANK
    PHA
    JMP      SOUND_GO

; A sixteenth of the tables cleared (WV_INIT 0-15, then $A5): the second page hidden, every
; margin object's high byte 0, the pictures.
wide_clear_step:
    LDA      WV_INIT
    CMP      #$10
    BCC      :+
    LDA      #$00                   ; another pack's or a state's value: from the start
:   ASL      A
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDY      #$10
:   LDA      #$F8
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    STA      WV_XHI,X
    STA      LEAVE,X
    INX
    DEY
    BNE      :-
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_INIT
    BNE      :+
    STA      WV_P2OLD               ; all done (X back to 0)
    LDA      #$A5
    STA      WV_INIT
:   RTS

; Every margin object's high byte 0 (out of world 2, a slot holds the game's own objects only).
xhi_clear:
    LDA      #$00
    STA      WV_XHIF
    LDX      #$50
:   LDA      #$00
    STA      WV_XHI,X
    TXA
    CLC
    ADC      #$10
    TAX
    CMP      #$F0
    BCC      :-
    RTS

; WV_MODE from the code bank and the world: 1 a vertical stage (bank 2 world 1, bank 3 world 3),
; 2 world 2 (bank 2), 3 the sky world (bank 3); 0 otherwise (title, menus, fortresses).
frame_mode:
    LDX      #$00
    LDA      CODE_BANK
    CMP      #$02
    BNE      @bank3
    LDA      WORLD
    BNE      :+
    LDX      #$01
    BNE      @done
:   CMP      #$01
    BNE      @done
    LDX      #$02
    BNE      @done
@bank3:
    CMP      #$03
    BNE      @done
    LDA      WORLD
    CMP      #$02
    BNE      :+
    LDX      #$01
    BNE      @done
:   CMP      #$03
    BNE      @done
    LDX      #$03
@done:
    STX      WV_MODE
    RTS

; The second page's sprites past this frame's last, hidden.
page2_finish:
    LDY      WV_P2N
@loop:
    CPY      WV_P2OLD
    BCS      @done
    TYA
    ASL      A
    ASL      A
    TAX
    LDA      #$F8
    STA      PAGE2,X
    INY
    BNE      @loop
@done:
    LDA      WV_P2N
    STA      WV_P2OLD
    RTS

; Sprite X of the game's page copied to the second page, its high byte A, greyed by WV_TINT.
; X kept.
p2_copy:
    LDY      WV_P2N
    CPY      #$40
    BCS      @full
    STA      WV_D
    TYA
    ASL      A
    ASL      A
    TAY
    LDA      OAM,X
    STA      PAGE2,Y
    LDA      OAM + 1,X
    STA      PAGE2 + 1,Y
    LDA      OAM + 2,X
    STA      PAGE2 + 2,Y
    LDA      OAM + 3,X
    STA      PAGE2 + 3,Y
    LDA      WV_D
    STA      PAGE2_HI,Y
    LDA      WV_TINT
    STA      PAGE2_HI + 1,Y
    INC      WV_P2N
@full:
    RTS

; Whether the 16-bit x WV_HI:WV_LO is in a margin of the wide view: carry set when it is (high
; byte 1 and the low one below OM, or $FF and the low one from 256 - OM on).
in_margin:
    LDA      WV_HI
    CMP      #$01
    BNE      @left
    LDA      WV_LO
    CMP      WV_OM
    BCS      @no
    SEC
    RTS
@left:
    CMP      #$FF
    BNE      @no
    LDA      WV_LO
    CLC
    ADC      WV_OM                  ; x - 256 + OM >= 0: carry out
    RTS
@no:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; A vertical stage is one screen wide and closes on itself across: what is at x is at x - 256
; and x + 256 as well, and the margins show the stage's other side (the decoder). Each sprite of
; the stage's objects (the page from $0210; $0200-$020F and $02FC: the hearts and the life, the
; status's) is drawn again in the margin that shows its place: at x - 256 when x >= 256 - OM, at
; x + 256 when x < OM, on the second page.
dup_sprites:
    LDA      #$10
    STA      WV_LG
@loop:
    LDA      WV_LG
    JSR      oam_of
    TAX
    LDA      OAM,X
    CMP      #$F0
    BCS      @next
    LDA      OAM + 3,X
    CLC
    ADC      WV_OM
    BCC      :+
    LDA      #$FF
    JSR      p2_copy
:   LDA      OAM + 3,X
    CMP      WV_OM
    BCS      @next
    LDA      #$01
    JSR      p2_copy
@next:
    LDA      WV_LG
    CLC
    ADC      #$04
    STA      WV_LG
    CMP      #$FC
    BCC      @loop
    RTS

; The game's sprite page at the frame's end is rotated (the flicker, $EEB8): the 32 bytes of
; $0260 and those at $43 (one of $60, $80 ... $E0) swapped, $EE9B swapping them back before the
; objects draw, each into the page's bytes of its slot. The place in the page now of the sprite
; whose place is A in the slots' order (A, X and Y kept but A).
oam_of:
    CMP      #$60
    BCC      @other
    CMP      #$80
    BCS      @other
    SEC
    SBC      #$60
    CLC
    ADC      OAM_ROT
    RTS
@other:
    STA      WV_OI
    SEC
    SBC      OAM_ROT
    CMP      #$20
    BCS      @same
    CLC
    ADC      #$60
    RTS
@same:
    LDA      WV_OI
    RTS

; ---------------------------------------------------------------------------------------------
; World 2 scrolls right only: the camera C = $1B x 256 + $FE (the screen at the left edge is
; $1B - 1), the objects' x 8-bit on the screen, moved left by $27 when the camera moves ($9F17).
; Two lists place objects by the camera:
;
; - the items (slot $50, $AA07): the entry at $A1 (stage, screen, row and column, data) is made
;   when the camera is the entry's screen x 256 + column x 16 (Q), at x 0 (256 on the screen: the
;   camera moves it to 255 the next frame), if the slot is free;
; - the kind $78 (slots $60-$90, $A936): each slot has a list of 8 entries (stage, screen,
;   scroll); an entry is made when the camera is its Q exactly, at x $F8, whatever the slot held.
;
; Ahead of the game, an entry whose Q is within OM of the camera is in the right margin, at the
; place the camera brings it to the game's: x 256 + Q - C (items) or $F8 + Q - C (kind $78). It
; is shown there until the game makes it at Q:
;
; - a picture drawn from the reserve (the game's own drawing of its sprite set, in a scratch
;   slot put back after), taking no slot (margin_freeze and margin_freeze_slotless on): the game
;   makes it as the original does, its slots untouched;
; - or, kind $78 only, in its slot (margin_freeze off, or margin_freeze_slotless off): made
;   there at once, asleep (margin_freeze: not run) or awake (run as if at its x $F8, its
;   collisions kept out), until the game makes it again at Q. With margin_reserve on, the slot is
;   taken only when one of the other three is busy, so that the slots' wave of four the game makes
;   when all four are free ($9F54) is never held back; meanwhile it is a picture.
;
; The items do not act: they are pictures whatever the options (greyed with margin_freeze_tint
; while margin_freeze is on). An object the game removes at the left edge ($DD2B) is drawn on as
; it was, moving with the camera, until past the left margin. A sprite of an object across the
; screen's edge (the game's x past 240 and the sprite's wrapped below 16, or the other way) is
; drawn in the margin it is in, not at the other edge.

world2_frame:
    JSR      pic_begin              ; the scratch slot set aside for this frame's pictures
    JSR      k78_frame
    JSR      items_frame
    JSR      pic_end
    JSR      leave_frame
    JSR      wrap_frame
    RTS

; The scratch slot set aside: its object bytes and its 8 sprites.
pic_begin:
    LDX      #$0F
:   LDA      OBJ_Y + SCRATCH,X
    STA      WV_SAVE,X
    DEX
    BPL      :-
    LDX      #$1F
:   LDA      OAM + SCRATCH,X
    STA      WV_OAMSV,X
    DEX
    BPL      :-
    RTS

pic_end:
    LDX      #$0F
:   LDA      WV_SAVE,X
    STA      OBJ_Y + SCRATCH,X
    DEX
    BPL      :-
    LDX      #$1F
:   LDA      WV_OAMSV,X
    STA      OAM + SCRATCH,X
    DEX
    BPL      :-
    RTS

; The scratch slot's sprites hidden, before a set is drawn there.
pic_clear:
    LDX      #$1C
:   LDA      #$F8
    STA      OAM + SCRATCH,X
    DEX
    DEX
    DEX
    DEX
    BPL      :-
    RTS

; The scratch slot's sprites, drawn at x WV_TL, to the second page at the 16-bit x WV_TH:WV_TL
; plus each one's offset, those in a margin.
pic_copy:
    LDX      #SCRATCH
@loop:
    LDA      OAM,X
    CMP      #$F0
    BCS      @next
    LDA      OAM + 3,X              ; the sprite's offset from the drawing's x, signed
    SEC
    SBC      WV_TL
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_TL
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_TH
    STA      WV_HI
    JSR      in_margin
    BCC      @next
    LDA      WV_HI
    JSR      p2_copy
@next:
    TXA
    CLC
    ADC      #$04
    TAX
    BNE      @loop                  ; SCRATCH + $20 is $100: the page's end
    RTS

; The tint of this frame's asleep pictures: margin_freeze and margin_freeze_tint on.
asleep_tint:
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   RTS

; WV_HI:WV_LO = the 16-bit Q at Y of a list (screen at +1, scroll at +2 of K78_LIST) less C.
k78_diff:
    LDA      K78_LIST + 2,Y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      K78_LIST + 1,Y
    SBC      SCREEN_X
    STA      WV_HI
    RTS

; Carry set when 0 < WV_HI:WV_LO <= OM: the entry is in the right margin, ahead of the game.
ahead:
    LDA      WV_HI
    BNE      @no                    ; negative (passed) or a screen ahead and more
    LDA      WV_LO
    BEQ      @no
    CMP      WV_OM
    BEQ      :+
    BCS      @no
:   SEC
    RTS
@no:
    CLC
    RTS

; The kind $78: the margin objects in their slots kept, the entries ahead made or drawn.
k78_frame:
    LDA      #$60
    STA      WV_SX
@slot:
    LDX      WV_SX
    LDA      WV_XHI,X               ; a margin object in the slot: its sprites' high bytes
    BEQ      @entries
    LDA      OBJ_KIND,X
    CMP      #$78
    BNE      :+
    JSR      k78_kept               ; still ahead of the game, or handed over
    JMP      @entries
:   LDA      #$00                   ; the slot taken for something else: it is the game's
    STA      WV_XHI,X
@entries:
    LDA      WV_SX                  ; its list: 8 entries from (slot - $60) x 2
    SEC
    SBC      #$60
    ASL      A
    STA      WV_E
@entry:
    LDY      WV_E
    LDA      K78_LIST,Y
    CMP      #$FF
    BEQ      @next
    CMP      STAGE
    BNE      @skip
    JSR      k78_diff
    JSR      ahead
    BCC      @skip
    JSR      k78_ahead
@skip:
    LDA      WV_E
    CLC
    ADC      #$04
    STA      WV_E
    AND      #$1F
    BNE      @entry
@next:
    LDA      WV_SX
    CLC
    ADC      #$10
    STA      WV_SX
    CMP      #$A0
    BCC      @slot
    RTS

; The margin object of slot X: handed to the game once its Q is reached (the game makes it then,
; or did); otherwise its sprites' high bytes from the x they were drawn at (k78_handler).
k78_kept:
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_QL,Y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      WV_QH,Y
    SBC      SCREEN_X
    BMI      @handed
    BNE      @ahead
    LDA      WV_LO
    BNE      @ahead
@handed:
    LDA      #$00
    STA      WV_XHI,X
    RTS
@ahead:
    LDA      WV_SLT,Y
    STA      WV_TL
    LDA      WV_STH,Y
    STA      WV_TH
    LDA      WV_STN,Y
    STA      WV_N
    LDA      #$04
    STA      WV_K
    STX      WV_LG
@sprite:
    LDA      WV_LG
    JSR      oam_of
    TAX
    LDA      OAM,X
    CMP      #$F0
    BCS      @nexts
    LDA      OAM + 3,X
    SEC
    SBC      WV_TL
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_TL
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_TH
    STA      WV_HI
    JSR      in_margin
    BCS      :+
    LDA      #$F8                   ; past the wide view, or in the centre where the original has
    STA      OAM,X                  ; nothing yet: hidden as the game hides a sprite
    BNE      @nexts
:   LDA      WV_HI
    STA      WIDE_SPRHI,X
    LDA      WV_N
    STA      WIDE_SPRHI + 1,X
@nexts:
    LDA      WV_LG
    CLC
    ADC      #$04
    STA      WV_LG
    DEC      WV_K
    BNE      @sprite
    RTS

; An entry of slot WV_SX, at Y of its list, WV_HI:WV_LO ahead of the camera (in the margin):
; made in the slot, or drawn.
k78_ahead:
    LDX      WV_SX
    LDA      WV_XHI,X               ; already made in the slot: kept by k78_kept
    BEQ      @new
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      K78_LIST + 2,Y
    CMP      WV_QL,X
    BNE      @picture
    LDA      K78_LIST + 1,Y
    CMP      WV_QH,X
    BNE      @picture
    RTS
@new:
    LDA      WIDE_OPTIONS           ; asleep and slotless: a picture
    AND      #OPT_FREEZE
    BEQ      @slot
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BNE      @picture
@slot:
    LDA      OBJ_KIND,X             ; the slot busy: a picture until it frees
    BNE      @picture
    LDA      WIDE_OPTIONS_HI        ; the reserve: only while the game cannot make its wave of
    AND      #OPT_RESERVE           ; four (one of the other slots busy)
    BEQ      @make
    LDA      OBJ_KIND + $60
    ORA      OBJ_KIND + $70
    ORA      OBJ_KIND + $80
    ORA      OBJ_KIND + $90
    BEQ      @picture
@make:
    LDA      #$78                   ; made as the game makes it ($A97B), at x $F8 + Q - C
    STA      OBJ_KIND,X
    LDA      #$C0
    STA      OBJ_DATA,X
    LDA      #$80
    STA      OBJ_Y,X
    LDA      WV_LO
    CLC
    ADC      #$F8
    STA      OBJ_X,X
    LDA      #$01                   ; marked: a margin object (its x kept by k78_handler)
    STA      WV_XHI,X
    STA      WV_XHIF
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      K78_LIST + 2,Y
    STA      WV_QL,X
    LDA      K78_LIST + 1,Y
    STA      WV_QH,X
    RTS
@picture:
    LDA      WV_LO                  ; at x $F8 + Q - C
    CLC
    ADC      #$F8
    STA      WV_TL
    LDA      WV_HI
    ADC      #$00
    STA      WV_TH
    JSR      asleep_tint
    JSR      pic_clear
    LDX      #SCRATCH
    LDA      #$80
    STA      OBJ_Y,X
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$78
    STA      OBJ_KIND,X
    LDA      #$C0
    STA      OBJ_DATA,X
    LDA      #$1B                   ; its set ($A9F4)
    JSR      DRAW_SET
    JMP      pic_copy

; The kind $78 handler ($A9A4, in place of LDA $0701,X / AND #$F8; A and its flags for the
; game's CMP #$78 / BNE): the game's objects run as the original; a margin object made ahead
; (WV_XHI,X not 0), at x $F8 + Q - C with C the camera after this frame's move, asleep: drawn
; there, not run (margin_freeze); awake: run as if at x $F8, its moves kept (it moves up and
; down only), then drawn there. Both leave the handler.
k78_handler:
    LDA      WV_XHI,X
    BNE      @margin
    LDA      OBJ_KIND,X
    AND      #$F8
    RTS
@margin:
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_QL,Y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      WV_QH,Y
    SBC      SCREEN_X
    STA      WV_HI
    BMI      @handed
    BNE      :+
    LDA      WV_LO
    BNE      :+
@handed:
    LDA      #$00                   ; reached: the game's from now on
    STA      WV_XHI,X
    LDA      OBJ_KIND,X
    AND      #$F8
    RTS
:   LDA      WV_LO
    CLC
    ADC      #$F8
    STA      WV_TL
    LDA      WV_HI
    ADC      #$00
    STA      WV_TH
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @draw
    LDA      #$F8                   ; awake: run at its spawn place, the screen's edge
    STA      OBJ_X,X
    JSR      @body
    LDA      OBJ_KIND,X
    CMP      #$78
    BEQ      @draw
    LDA      #$00                   ; it ended itself: the game's slot again
    STA      WV_XHI,X
    PLA
    PLA
    RTS
@draw:
    JSR      asleep_tint
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$1B
    JSR      DRAW_SET
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_TL
    STA      WV_SLT,Y
    LDA      WV_TH
    STA      WV_STH,Y
    LDA      WV_TINT
    STA      WV_STN,Y
    PLA                             ; the handler left, as its own RTS does
    PLA
    RTS
@body:
    LDA      OBJ_KIND,X
    AND      #$F8
    JMP      K78_BODY

; The item of the list's entry $A1, ahead in the right margin while the slot waits for it.
items_frame:
    LDA      OBJ_KIND + $50
    BPL      @done                  ; no list reader
    AND      #$0F
    BNE      @done                  ; an item made: the next waits for it
    LDA      ITEM_INDEX
    CMP      ITEM_COUNT
    BCS      @done
    ASL      A
    ASL      A
    TAY
    LDA      ITEM_LIST,Y
    CMP      STAGE
    BNE      @done
    LDA      ITEM_LIST + 2,Y        ; Q = screen x 256 + column x 16
    AND      #$0F
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      ITEM_LIST + 1,Y
    SBC      SCREEN_X
    STA      WV_HI
    JSR      ahead
    BCC      @done
    LDA      WV_LO                  ; at x 256 + Q - C
    STA      WV_TL
    LDA      #$01
    STA      WV_TH
    STY      WV_E
    JSR      asleep_tint
    JSR      pic_clear
    LDY      WV_E
    LDX      #SCRATCH
    LDA      ITEM_LIST + 2,Y        ; as the game makes it ($AA51)
    AND      #$F0
    STA      OBJ_Y,X
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$81
    STA      OBJ_KIND,X
    LDA      ITEM_LIST + 3,Y
    STA      OBJ_DATA,X
    BEQ      :+
    LDA      #$36                   ; its set, as the item's drawing picks it ($AA98)
    JSR      DRAW_SET2
    JMP      :++
:   LDA      #$19
    JSR      DRAW_SET
:   JMP      pic_copy
@done:
    RTS

; The pictures of objects leaving left: moved with the camera, drawn while in the left margin.
leave_frame:
    LDA      #$00
    STA      WV_TINT
    LDX      #$00
@record:
    LDA      LEAVE,X
    BNE      :+
    JMP      @next
:   STX      WV_SX
    LDA      #$00
    STA      WV_N                   ; sprites still in the margin
    LDA      #$04
    STA      WV_K
    INX
@sprite:
    LDA      LEAVE + 3,X            ; x -= $27
    SEC
    SBC      CAM_MOVED
    STA      LEAVE + 3,X
    STA      WV_LO
    LDA      LEAVE + 4,X
    SBC      #$00
    STA      LEAVE + 4,X
    STA      WV_HI
    LDA      WV_HI                  ; still on the screen's part (not drawn) or in the margin
    BNE      :+
    INC      WV_N
    BNE      @nexts
:   JSR      in_margin
    BCC      @nexts
    INC      WV_N
    LDA      LEAVE,X
    CMP      #$F0
    BCS      @nexts
    TXA                             ; drawn: its 4 bytes copied by p2_copy from the page
    PHA
    LDY      WV_P2N
    CPY      #$40
    BCS      :+
    TYA
    ASL      A
    ASL      A
    TAY
    LDA      LEAVE,X
    STA      PAGE2,Y
    LDA      LEAVE + 1,X
    STA      PAGE2 + 1,Y
    LDA      LEAVE + 2,X
    STA      PAGE2 + 2,Y
    LDA      LEAVE + 3,X
    STA      PAGE2 + 3,Y
    LDA      WV_HI
    STA      PAGE2_HI,Y
    LDA      #$00
    STA      PAGE2_HI + 1,Y
    INC      WV_P2N
:   PLA
    TAX
@nexts:
    TXA
    CLC
    ADC      #$05
    TAX
    DEC      WV_K
    BNE      @sprite
    LDX      WV_SX
    LDA      WV_N
    BNE      @next
    STA      LEAVE,X                ; gone past the margin
@next:
    TXA
    CLC
    ADC      #$20
    TAX
    BEQ      :+
    JMP      @record
:   RTS

; An object removed by the game ($DD2B, in place of LDA #$F8 / STA $0700,X: the removal of
; every object, DD1D's and the items'): in world 2 with a margin, an enemy or an item whose
; sprites (drawn last frame) are all at the left edge (below 16, or wrapped from 240) is kept as
; a picture leaving left. Then the game's two instructions.
wide_removed:
    LDA      WV_MODE
    CMP      #$02
    BCC      @out
    LDA      WV_OM
    BEQ      @out
    CPX      #$50
    BCC      @out
    CPX      #$F0
    BCC      :+
@out:
    JMP      @done
:   STX      WV_SX
    JSR      sprites_of             ; WV_K = 4 or 2
    LDA      #$00
    STA      WV_N                   ; sprites at the left edge
    LDA      WV_K
    STA      WV_E
@test:
    LDA      OAM,X
    CMP      #$F0
    BCS      @tnext
    LDA      OAM + 3,X
    CMP      #$10
    BCC      @edge
    CMP      #$F0
    BCC      @back                  ; one on the screen: not leaving
    BCS      @tnext
@edge:
    INC      WV_N
@tnext:
    INX
    INX
    INX
    INX
    DEC      WV_E
    BNE      @test
    LDA      WV_N
    BEQ      @back
    LDY      #$00                   ; a free record
@find:
    LDA      LEAVE,Y
    BEQ      @found
    TYA
    CLC
    ADC      #$20
    TAY
    BNE      @find
    BEQ      @back
@found:
    LDA      #$01
    STA      LEAVE,Y
    INY
    LDX      WV_SX
@copy:
    LDA      OAM,X
    STA      LEAVE,Y
    LDA      OAM + 1,X
    STA      LEAVE + 1,Y
    LDA      OAM + 2,X
    STA      LEAVE + 2,Y
    LDA      OAM + 3,X
    STA      LEAVE + 3,Y
    CMP      #$F0                   ; wrapped from the left edge: x - 256
    LDA      #$00
    BCC      :+
    LDA      #$FF
:   STA      LEAVE + 4,Y
    TYA
    CLC
    ADC      #$05
    TAY
    INX
    INX
    INX
    INX
    DEC      WV_K
    BNE      @copy
    LDA      WV_K                   ; a 2-sprite object: the record's last two hidden
    LDA      WV_SX
    JSR      sprites_count
    CMP      #$04
    BEQ      @back
    LDA      #$F8
    STA      LEAVE,Y
    STA      LEAVE + 5,Y
@back:
    LDX      WV_SX
@done:
    LDA      #$F8
    STA      OBJ_Y,X
    RTS

; WV_K = the sprites of the object at X: 2 for the 8-byte slots ($A0-$DF), 4 otherwise.
sprites_of:
    TXA
    JSR      sprites_count
    STA      WV_K
    RTS

sprites_count:
    CMP      #$A0
    BCC      :+
    CMP      #$E0
    BCS      :+
    LDA      #$02
    RTS
:   LDA      #$04
    RTS

; The sprites of the game's objects across the screen's edge: an object at x 240 and more whose
; sprite wrapped below 16 is drawn at 256 + x in the right margin; one below 16 whose sprite
; wrapped to 240 and more at x - 256 in the left one (not the margin objects: k78_kept).
wrap_frame:
    LDA      #$50
    STA      WV_SX
@slot:
    LDX      WV_SX
    LDA      WV_XHI,X
    BNE      @next
    LDA      OBJ_KIND,X
    BEQ      @next
    LDA      OBJ_X,X
    STA      WV_D
    CMP      #$10                   ; an object away from the edges: nothing across them
    BCC      :+
    CMP      #$F0
    BCC      @next
:   JSR      sprites_of
    STX      WV_LG
@sprite:
    LDA      WV_LG
    JSR      oam_of
    TAX
    LDA      OAM,X
    CMP      #$F0
    BCS      @nexts
    LDA      WV_D
    CMP      #$F0
    BCC      @low
    LDA      OAM + 3,X              ; the object right: a sprite below 16 is right of 255
    CMP      #$10
    BCS      @nexts
    CMP      WV_OM
    BCS      @nexts
    LDA      #$01
    STA      WIDE_SPRHI,X
    BNE      @nexts
@low:
    CMP      #$10
    BCS      @nexts
    LDA      OAM + 3,X              ; the object left: a sprite from 240 on is left of 0
    CMP      #$F0
    BCC      @nexts
    CLC
    ADC      WV_OM
    BCC      @nexts
    LDA      #$FF
    STA      WIDE_SPRHI,X
@nexts:
    LDA      WV_LG
    CLC
    ADC      #$04
    STA      WV_LG
    DEC      WV_K
    BNE      @sprite
@next:
    LDA      WV_SX
    JSR      sprites_count
    ASL      A
    ASL      A
    CLC
    ADC      WV_SX
    STA      WV_SX
    CMP      #$F0
    BCC      @slot
    RTS

; ---------------------------------------------------------------------------------------------
; The collisions of the margin objects (WV_XHI not 0): kept out, the game's 8-bit compares of
; the low bytes being wrong across 256. An arrow's hit ($D948, in place of LDA $0700,Y / CLC /
; ADC #$06 / SEC / SBC $0700,X) and a touch ($D963, in place of LDA $0700,Y / SEC /
; SBC $0700,X): no hit (the carry set, back to the test's caller) when X or Y is a margin object;
; otherwise the game's instructions, their flags for its BCS.
gate_arrow:
    LDA      WV_XHI,X
    ORA      WV_XHI,Y
    BNE      gate_no
    LDA      OBJ_Y,Y
    CLC
    ADC      #$06
    SEC
    SBC      OBJ_Y,X
    RTS

gate_touch:
    LDA      WV_XHI,X
    ORA      WV_XHI,Y
    BNE      gate_no
    LDA      OBJ_Y,Y
    SEC
    SBC      OBJ_Y,X
    RTS

gate_no:
    PLA
    PLA
    SEC
    RTS

; Pit's touch ($DA09, in place of LDA $A2 / BMI $DA05): none for a margin object.
gate_pit:
    LDA      WV_XHI,X
    BNE      :+
    LDA      $A2
    BMI      :+
    JMP      PIT_TOUCH_GO
:   JMP      PIT_TOUCH_NO

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): each stage loop's stirring (bank 2 $8095 and
; $9A38, bank 3 $8095 and $9CD5, bank 5 $8094, in place of JSR $EB21), the NMI's work done: the
; camera the next NMI scrolls to. In a vertical stage y = screen x 240 + line (the screen counts
; down, so y does, modulo 65536); in world 2 and the sky world x = ($1B - 1) x 256 + $FE; in a
; fortress (rooms of one screen) and elsewhere none.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JSR      frame_mode
    LDA      WV_MODE
    CMP      #$01
    BEQ      @vertical
    CMP      #$02
    BCC      @none
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      SCREEN_X
    SEC
    SBC      #$01
    STA      REPORT + 2
    LDA      #$01                   ; x
    STA      REPORT
    JMP      STIR
@none:
    LDA      #$00
    STA      REPORT
    JMP      STIR
@vertical:
    LDA      #$00
    STA      REPORT + 1
    STA      REPORT + 2
    STA      REPORT + 4
    LDA      SCREEN_Y
    STA      REPORT + 5             ; screen x 240 = screen x 256 - screen x 16
    LDA      SCREEN_Y
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      REPORT + 6             ; scratch: screen x 16 (low byte)
    LDA      SCREEN_Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      REPORT + 7             ; scratch: screen x 16 (high byte)
    LDA      REPORT + 4
    SEC
    SBC      REPORT + 6
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      REPORT + 7
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      SCROLL_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 6
    STA      REPORT + 7
    LDA      #$05                   ; x and y
    STA      REPORT
    JMP      STIR

; The level select (the component level_select): each stage loop's call after its test of the
; stage's end (bank 2 $809E and $9A41, bank 3 $809E and $9CDE, bank 5 $809D, in place of
; JSR $E198): paused, Select clears the stage the way its end does (bit 7 of $AB: the next
; stage, the fortress after the third, the next world after the fortress; the sky world's end
; goes on to its last part, as when it is flown through).
wide_level:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      PAUSED
    CMP      #$02
    BNE      @done
    LDA      PAD_EDGE
    AND      #$20                   ; Select
    BEQ      @done
    LDA      #$00
    STA      PAUSED
    LDA      WORLD                  ; the sky world: its screens loop until 50 enemies are
    CMP      #$03                   ; down ($C9, $9E5B; $B61E): first that count reached, the
    BNE      @clear                 ; flight on to Medusa's part; there, the end
    LDA      SKY_KILLS
    CMP      #SKY_LOOPS
    BCS      @clear
    LDA      #SKY_LOOPS
    STA      SKY_KILLS
    BNE      @done
@clear:
    LDA      STAGE_FLAGS
    ORA      #$80
    STA      STAGE_FLAGS
@done:
    JMP      PAUSE_TASK

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Kid Icarus (USA, Europe) widescreen hack pack.

Usage: python -I tools/build.py <Kid Icarus (USA, Europe).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/kidicarus.rs), the vertical stages' rows around.
"""

NAME = 'Kid Icarus (USA, Europe) widescreen'
SOURCE_CRC = 0xD9F0749F         # Kid Icarus (USA, Europe), data without the header
# The builds: (name, region, places). Rev 1 (and its Virtual Console release) moved the fixed
# bank's code from the damage on by $38 bytes; bank 2's stage loop is where the first build has
# it, its calls to the moved routines changed.
FIRST = {'damage': 0xDB2E, 'sprites': 0xEB2E, 'stir': 0xEB21, 'pause': 0xE198, 'removed': 0xDD2B,
         'hurt': 0xCFA3, 'arrow': 0xD948, 'touch': 0xD963, 'pit': 0xDA09, 'sky': 0xB149}
# Rev 1: the fixed bank's code from the hurting tiles on is $38 bytes further; bank 3's sky world
# damage 5 bytes before.
REV1 = {'damage': 0xDB66, 'sprites': 0xEB66, 'stir': 0xEB59, 'pause': 0xE1D0, 'removed': 0xDD63,
        'hurt': 0xCFDB, 'arrow': 0xD980, 'touch': 0xD99B, 'pit': 0xDA41, 'sky': 0xB144}
BUILDS = {
    0xD9F0749F: (NAME, 'ntsc', FIRST),
    0xD67FD6A6: ('Kid Icarus (USA, Europe) (Rev 1) widescreen', 'ntsc', REV1),
    0x654EC7C0: ('Kid Icarus (USA, Europe) (Rev 1) (Virtual Console) widescreen', 'ntsc', REV1),
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB
STAGE_BANK = 2                  # the stages' code (bank 2 at $8000)
# The stage loops: (bank, the place of their JSR to the stirring); their JSR to the pause task 9
# bytes on. Bank 2: the vertical world 1 and world 2; bank 3: world 3 and the sky world; bank 5:
# the fortresses.
LOOPS = [(2, 0x8095), (2, 0x9A38), (3, 0x8095), (3, 0x9CD5), (5, 0x8094)]


def le(address):
    return f'{address & 0xFF:02x} {address >> 8:02x}'


def configure(places):
    """The hooks, checks and aids of a build, from its places; the assembler's defines."""
    global HOOKS, CHECKS, AIDS
    damage, sprites, stir, pause, removed = (places[k] for k in ('damage', 'sprites', 'stir', 'pause', 'removed'))
    hurt, arrow, touch, pit, sky = (places[k] for k in ('hurt', 'arrow', 'touch', 'pit', 'sky'))
    os.environ['WIDE_DEFINES'] = (f'STIR=${stir:04X},PAUSE_TASK=${pause:04X},'
                                  f'PIT_TOUCH_GO=${pit + 4:04X},PIT_TOUCH_NO=${pit - 4:04X}')
    # The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address
    # of the fixed bank, or (bank, address). The reset, before the wait for the PPU (the margin
    # asked for once); the NMIs' last call (the frame's settings and sprites); world 2's kind
    # $78 handler (its margin objects); an object's removal (the pictures leaving left); the
    # collision tests (the margin objects kept out). src/wide.s.
    HOOKS = [
        (0xC002, 'a9 00 8d 00 20', lambda s: jsr(s['wide_boot'])),
        (0xC856, 'a5 b6 48', lambda s: jmp(s['wide_late'])),
        ((STAGE_BANK, 0xA9A4), 'bd 01 07 29 f8', lambda s: jsr(s['k78_handler'])),
        (removed, 'a9 f8 9d 00 07', lambda s: jsr(s['wide_removed'])),
        (arrow, 'b9 00 07 18 69 06 38 fd 00 07', lambda s: jsr(s['gate_arrow'])),
        (touch, 'b9 00 07 38 fd 00 07', lambda s: jsr(s['gate_touch'])),
        (pit, 'a5 a2 30 f8', lambda s: jmp(s['gate_pit'])),
    ]
    # The game's code the hack relies on: (place, length): the reset's wait after the hook, the
    # NMIs' last call's rest, the damage's store, the vertical stage loop, world 2's kind $78 handler,
    # its set, its list reader, its maker, the items' reader and drawing, the drawing routines,
    # the removal's rest, the collision tests' rest, Pit's touch test's exits.
    CHECKS = [(0xC007, 0x10), (0xC859, 0x0D), (damage + 2, 0x06),
              ((STAGE_BANK, 0x8098), 0x06), ((STAGE_BANK, 0x80A1), 0x09), ((STAGE_BANK, 0x80B8), 0x0A),
              ((STAGE_BANK, 0xA9A9), 0x1F), ((STAGE_BANK, 0xA9F4), 0x05), ((STAGE_BANK, 0xA936), 0x2A),
              ((STAGE_BANK, 0xA960), 0x30), ((STAGE_BANK, 0xAA07), 0x63), ((STAGE_BANK, 0xAA98), 0x0F),
              (0xC4CD, 0x08), (0xC667, 0x10), (removed + 5, 0x0F), (arrow + 10, 0x08), (touch + 7, 0x1A),
              (pit - 4, 0x04), (pit + 4, 0x0E)]
    # The aids: (component, label, label_fr, hooks).
    AIDS = [
        # Invincible: the damage of a touch or a shot taken from the health (SBC ($00),Y at $DB2E:
        # SBC #$00), of the hurting tiles every 32 frames ($CFA3 DEC $A6: NOPs), and the sky
        # world's (bank 3 $B149 SBC $07FF: SBC #$00).
        ('invincible', 'Invincible (falls still end a life)',
         'Invincible (les chutes coûtent toujours une vie)', [
            (damage, 'f1 00', 'e9 00'),
            (hurt, 'c6 a6', 'ea ea'),
            ((3, sky), 'ed ff 07', 'e9 00 ea'),
        ]),
        # No slowdown: the NMIs' sprite copy (LDA #$00 / STA $2003): the overclock first.
        ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
            (sprites, 'a9 00 8d 03 20', lambda s: jsr(s['wide_clock'])),
        ]),
        # Smooth scrolling: each stage loop's stirring (JSR to it), the NMI's work done.
        ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
            (loop, '20 ' + le(stir), lambda s: jsr(s['wide_smooth'])) for loop in LOOPS
        ]),
        # Level select: each stage loop's call after the stage's end test.
        ('level_select', 'Level select (paused, Select: next stage)',
         'Sélecteur de niveau (en pause, Select : niveau suivant)', [
            ((bank, address + 9), '20 ' + le(pause), lambda s: jsr(s['wide_level'])) for bank, address in LOOPS
        ]),
    ]


import os  # noqa: E402 (configure() above sets the assembler's defines)
HOOKS = CHECKS = AIDS = None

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
    extra = [d for d in (os.environ.get('WIDE_DEFINES', '') + ',' + os.environ.get('WIDE_EXTRA', '')).split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(address), length)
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
    global NAME, REGION
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Kid Icarus'
    NAME, REGION, places = BUILDS[crc]
    configure(places)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
