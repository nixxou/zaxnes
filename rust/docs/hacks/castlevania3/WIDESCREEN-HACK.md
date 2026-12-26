# Castlevania III: Dracula's Curse (USA): the widescreen hack

This document describes completely the modification of *Castlevania III: Dracula's Curse (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the disassemblies in `cv3wide/disasm` (`SOURCE.txt`): cyneprepou4uk's, which rebuilds
the ROM byte for byte and names most of the RAM, and vinheim3's, which names the room data and
reads the room maps (`tools/genTilemap.py`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Castlevania III - Dracula's Curse (USA)*, MMC5, 256 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `ED2465BE` (file SHA-1 `F91281D5D9CC26BCF6FB4DE2F5BE086BC633D49B`) |
| Packs | `castlevania3-widescreen.zxpk` (NTSC), `castlevania3-europe-widescreen.zxpk` (PAL), `akumajou-densetsu-widescreen.zxpk` (*Akumajou Densetsu*, Japan, VRC6, NTSC); format 2 |
| Other builds | World `3095A71C` and the USA's Virtual Console release `E7015A29` (the USA pack: the same code where the hack hooks and checks it); Europe `671F23A8` and its Virtual Console release `04C2DC72` (the Europe pack); *Akumajou Densetsu* (Japan) `E349AF38` (its own pack) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$1F`, at `$E000`) and in banks `$09`, `$1A` and `$1C`; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC5 in PRG mode 2: 16 KiB at `$8000`, 8 KiB at `$C000` (bank `$1E` there in play) and the
  fixed 8 KiB bank `$1F` at `$E000`. The places below are written as an 8 KiB bank and a CPU
  address.
- The game runs all of its frame in the NMI (`$E053`): the OAM's DMA, the PPU buffer, the
  scanline IRQ under the status bar (`$E103`), the scroll and the CHR banks, the camera's copy
  for the frame (`$E098`: `$6F`/`$70` from `$56`/`$57`), the sound (`$E0A0`, `JSR $E24E`), the
  buttons (`$E27A`, pressed `$F8`, held `$FA`), the main script (`$E37B`, `$18`: 0 the title, 4
  the game, 7 the debug menu), the sprites (bank `$1A`, `$8001`). The main loop (`$E047`) only
  stirs the random value `$1F`.
- A room is a group, a section and a room (`$32`, `$33`, `$34`). Its map is a byte (its screens
  less one, `$71`) and 6 rows of 8 blocks of 32 x 32 pixels a screen (8 a screen in a room that
  scrolls down, `$68` bit 7); the game keeps its address in `$50` (16 KiB at `$8000`), its
  blocks' tiles in `$5D` (16 bytes a block) and their attributes in `$5F` (one byte a block). The
  16 KiB is the room group's, from the fixed bank's table `$C94B` (four rooms of groups `$0D` and
  `$0E` are read in another group's, `$C900`).
- The camera across is `$57:$56` (its fraction `$58`). The game draws each 32-pixel column as
  it scrolls, keeping in the ring of two nametables the blocks from 64 pixels left of the screen
  to 16 right of it at least (`$59`, `$5A`, `$CFCB`). The map's first block row is nametable row
  4; the status bar is rows 0-5, the playfield from row 6.
- The damage a hit deals is `$8263` of bank `$1C` (`$3C` the life; Z set: still alive). Pits
  and crushers kill through `$8398` and `$83F4`.
- The objects are parallel arrays by slot (28, 0 the player): `$0438` the x, `$041C` the y,
  `$054E` the kind, `$0400` the picture (0: none), `$0470` the flags: bit 0 the x's other page
  (in a room that scrolls down, the y's), bit 3 hidden, bit 7 not drawn. The x is 9 bits: each
  move (bank `$0B` `$8001`) and the scroll's shift (bank 9 `$B906`) carry into bit 0.
- Each frame an object on the other page (or hidden) is marked not drawn (bank 9 `$B73E`); one
  of kinds `$90` up is then removed, one of kinds `$40`-`$76` as a table says (`$B806`): at once,
  or once its x is in [`$31`, `$D0`) (`$B7AD`; kind `$59`: [`$41`, `$C0`)). The game keeps such
  objects within 48 pixels of the screen's edges. Not drawn, they touch nothing.
- The sprites' build (bank `$1A` `$8001`) skips an object without a picture or not drawn; a
  sprite's x is the object's plus a signed offset (`$F8` less it for an object facing right),
  hidden (y `$F4`) when the sum leaves the screen.
- The enemies come from 6 generators (`$07C2`, their x `$07DA`, its page `$07E0`) the game
  loads 64 pixels at a time as the camera goes; a generator makes its objects only on the
  screen's page, each kind where its script puts them, and is dropped on the other page
  (`$8401`).
- The game holds a debug menu (script 7, `$E543`) that no button reaches: it sets the room
  group, section, room and character, and starts there.

- **The European build** (PAL) has the same code but for its fixed bank and bank 9: its NMI adds a
  PAL step, so the frame's camera copy is `$E0A9`, the sound `JSR $E273` at `$E0B1`, the title's wait
  `$E3E3`, the main loop `$E058`; bank 9's band is 8 bytes on (`$B7F6`). `tools/build.py` takes these places
  for it (`EUROPE_PLACES`) and the code the sound's address (`-D EUROPE`).
- **Akumajou Densetsu** (Japan) is the same engine on VRC6 (16 KiB at `$8000`, 8 KiB at `$C000`, the last
  8 KiB fixed), with the same rooms at the same places of the same PRG banks. Its fixed bank's code
  moved (the camera copy `$E0B1`, the sound `JSR $E238` at `$E0B9`, the title's wait `$E39F`, the main
  loop `$E04B`), the band is in bank `$16` (`$8203`), the sprites' build 9 bytes back in bank `$1A` and the
  damage 10 back (bank `$1C` `$8259`); part of its zero page moved: the room group, section and room
  `$34`-`$36`, the lives `$37`, the map `$4D`, the camera `$53`-`$55` and its copy `$6C`, the blocks `$5A`/`$5C`,
  the room's kind `$65`. The group table at `$C94B` holds the VRC6 16 KiB bank. `tools/build.py` takes
  its places (`JAPAN_PLACES`), `src/wide.s` its zero page (`-D JAPAN`), the decoder its RAM (`JAPAN`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$E0A0` (`JSR $E24E`) | the NMI's sound | `wide_nmi`: the frame's settings (the margin, up to 248; the extents; the objects' margin and band; the CPU time of `no_slowdown`), then the sound |

The margins are the margin decoder's (Zaxnes, `wide_decode/castlevania3.rs`): for each row of
the playfield, the tiles of the room's map at the margins' places, from the blocks and their
attributes the game keeps the addresses of. A column the nametables still hold for its place, as
the game drew it, is taken from them (the game redraws blocks: broken walls, crumbling floors). A
row whose centre does not show what the map gives (the title, a transition, the status bar) keeps
the nametables; past the room's ends the margins are empty, as in a room that scrolls down.

### The objects

| Place | The game's | The hack's |
|---|---|---|
| bank 9 `$B7EE` (`LDA $0438,X` / `CMP #$D0` / `BCS` / `CMP #$31`) | an object on the other page removed in [`$31`, `$D0`) | `wide_band`: with `margin_enemies` the band [MO, 256 − MO) |
| bank `$1A` `$800A` (`LDA #$00` / `STA $05`) | the sprites' build: its start | `wide_draw_start`: the sprites' high bytes of the last frame cleared |
| bank `$1A` `$8026` (`LDA $0470,X` / `BMI`) | an object not drawn skipped | `wide_vis`: also one not drawn only for being on the other page (bits 7 and 0 set, bit 3 clear), its x's high byte kept (`$FF` from x `$80`: the left margin; else 1: the right one) |
| bank `$1A` `$80CE` and `$812A` (the x's sum and `STA $0203,X`, facing left and right) | a sprite's x, hidden off the screen | `wide_sxl`, `wide_sxr`: the sum on 16 bits; on the screen as the game's, in a margin its high byte given (`$3100`), past the wide view hidden |

With `margin_enemies` an object on the other page is kept within MO = M + 48 pixels of an edge
(the game: 48), at most 120 (the 9 bits hold the screen and 2 x 128: a band of 16 pixels is kept
for the removal), and drawn in the margin it is in; it moves, acts and is removed as the game has
it, its behaviour the game's. Still not drawn for the game, it touches nothing until it is back
on the screen. In a room that scrolls down bit 0 is the page down: there the objects stay the
game's.

### The edge spawns

| Place | The game's | The hack's |
|---|---|---|
| bank `$14` `$85F6`, `$866C`, `$8696`, `$86DF` (`LDA tbl_85E4,Y`), `$883F`, `$88A7`, `$89A6`, `$8A4E` (`LDA tbl_8882,Y`), `$8900` (`LDA tbl_891D,Y`) | a spawner's x at a screen's edge (8 or 248) | `wide_edge_85e4`, `_8882`, `_891d`: the same value and flags, the edge's x noted |
| bank `$14` `$8E05` (`LDA $00` / `STA $0438,X` in `sub_8DFF`) | the made object's x | `wide_spawn`: with `margin_edge_spawns`, an object made at the noted edge's x moved E pixels out, on the other page (bit 0 of `$0470,X`) |

The enemies come from the 6 spawners; a spawner makes its objects only while on the screen's
page. Most place them at the spawner's own place; those that send an enemy in from a side of the
screen (the zombies of the towns, the bats, the fish, the ravens of the forest) take its x from
three tables of two edges, x 8 and 248, then make it with `sub_8DFF`. With `margin_edge_spawns`
(default on, needing `margin_enemies`) such an enemy is made E pixels farther out, E = M at most
72, on the other page: the game keeps it there (its band, above), the margins show it, and it
comes in as from the screen's edge, touching nothing until it is on the screen. 72 keeps the 56
pixels the game leaves an object past the edge before its band (`MO` 120 less 48). The kinds the
game removes at once on the other page (`$40`-`$48`, `$4B`, `$51`: `tbl_B806` 0; `$90` up) stay
at the game's edges, so none is lost.

## 4. Options and aids

| Bit | Key | Label | Default | Places |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects on the other page kept within M + 48 pixels (120 at most) and drawn in the margins (bank 9 `$B7EE`, bank `$1A` `$800A`, `$8026`, `$80CE`, `$812A`) |
| 1 | `invincible` | Invincible | off | bank `$1C` `$8263` (`LDA $054E` becomes `LDA #$00` / `RTS`): a hit deals no damage; its knockback, the pits and the crushers stay the game's |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006` = 255 in `wide_nmi`: nearly a frame more of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) | off | `$E0B1` (`LDA #$00` / `JSR $ED14`, the NMI's last call; Europe `$E0D6`, Japan `$E0CA`): `wide_smooth`, the camera `$57:$56` and its fraction `$58` reported once the main script has moved it for the next picture (at the NMI's copy, `$E098`, it was one picture late: the PPU's scroll of the frame is written before) |
| 4 | `level_select` | Level select (title: Select, room menu) | off | `$E3BE` (`LDA $F8` / `AND #$30`): `wide_title`; on the title Select, which there does what Start does, opens the game's debug menu (A and B change the number, Select moves, Start plays), the lives set to 2 as a new game sets them |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the enemies the spawners send in at the screen's edges sent from E pixels farther (bank `$14`, nine table reads and `$8E05`); needs `margin_enemies` |

Not offered for this game, with the reason:

- `margin_freeze` and its tint: the objects the game keeps on the other page are already out of
  play there (not drawn, they touch nothing, bank 9 `$B73E`); those of the margins are those, and
  the edge spawns come in that way.
- `<hero>_attacks_4_3`: the game keeps every object past the edge out of its collisions (bit 7,
  not drawn), the player's whip and sub-weapons included; reaching the margins would need the
  collision tests run on those objects with their 9-bit x, a test the game does not make. Left to
  4:3, as the original.
- `margin_reserve` and `margin_freeze_slotless`: the edge spawns are as many with the push as
  without (room 8-1, 1200 frames walking right at M = 128: 13 against 12 of kind `$58`, 8 and 8 of
  `$4A`); the objects keep their slots no longer than the game's band allows, and no spawner was
  seen short of a slot.

With every option off or a margin of 0 the game is the original: `wide_nmi` only sets the
extension's registers before the game's sound, and the objects' hooks compute what the game
does (the band [`$31`, `$D0`), the skip, the sprites' x).

## 5. Checks

- Every room of the game (140, through the debug menu, walking right then left, M = 128): the
  margins show the room's map, end at its ends, and are empty in the rooms that scroll down; with
  `margin_enemies`, no stray sprite.
- The objects (M = 128): an enemy kept and drawn into the left margin up to 100 pixels out (the
  forest's ravens, room 2-1-0), the candles and braziers in both margins.
- Smooth scrolling: stage 1 walking right, 1200 frames: on the 512 frames the camera moved, the
  camera reported is the playfield's scroll the PPU drew (0 pixels off; one picture late before
  the fix, at `$E098`).
- The edge spawns (M = 128, every group, sections 0-2, walking right then left, 1500 frames
  each): pushed in 18 of 90 runs (groups 5, 6, 8, 9, A, C, E; up to 26 in room 8-1-0); room
  8-1-0: a fish of kind `$4A` made 64 pixels into the left margin and flying in, drawn there;
  the counts of the edge kinds equal with and without the option (above).
- Made as many: the enemies made walking right, left and right again in 6 rooms (2-1-0, 0-0-0,
  3-1-0, 6-0-1, 7-0-0, 4-0-0), the same counts by kind with `margin_enemies` on and off (11, 0,
  4, 14, 43, 36).
- The European build: room 2-1-0 through the debug menu with `margin_enemies` (the margins and a
  raven drawn in the left margin), the room menu from the title with `level_select` (as the USA's).
- Akumajou Densetsu: room 2-1-0 through the debug menu (``-``), the margins and the ravens drawn in
  the left margin; the room menu from the title; invincible: the life stays `` (`` without).
- Invincible (USA, Europe): the same walk in room 2-1-0, the life `` stays `` (``, `` without).
- The aids: the room menu from the title (Select), then the room chosen; the smooth scrolling's
  report read in the code.
- Off: the RAM is not compared frame by frame against the base pack, the random value `$1F`
  being stirred by the main loop while it waits for the NMI (each cycle the hooks add moves it);
  without a margin the hooks' paths are the game's instructions.

### A. `src/wide.s`

```asm
; Castlevania III: Dracula's Curse (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The game (MMC5, PRG mode 2: 16 KiB at $8000, 8 KiB at $C000 and $E000, the last fixed) runs
; all of its frame in the NMI; its main loop only stirs the random value ($E047). The margins are
; the margin decoder's (wide_decode/castlevania3.rs: the room's map the game keeps in RAM); a
; room that scrolls down shows none.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT2_EDGE       = $01           ; (bit 8) margin_edge_spawns
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin: kept within it past an edge (0: the game's)
WV_FLO          = EXT + $202    ; the other page's band an object is removed in [FLO, FHI)
WV_FHI          = EXT + $203
WV_LOL          = EXT + $204    ; 256 - M: a sprite left of the screen is shown from it
WV_BASEH        = EXT + $205    ; the high byte of the x of the object being drawn
WV_DIRTY        = EXT + $206    ; a sprite's high byte was set (cleared at the next draw)
WV_T            = EXT + $207    ; a sprite's x, low byte
WV_H            = EXT + $208    ; its high byte
WV_EDGE         = EXT + $209    ; the edge spawns' push E (0: the game's edges)
WV_EDGEP        = EXT + $20A    ; non-zero: an edge spawner just read its edge's x
WV_EDGEX        = EXT + $20B    ; that x ($08 the left edge, $F8 the right one)
WV_PUSHES       = EXT + $20C    ; the edge spawns pushed out so far (a count for the checks)
EDGE_CAP        = 72            ; E at most MO's cap (120) less the game's own slack of 48 pixels
SPAWN_X         = $00           ; the spawning object's x (sub_8DE7 and the edge tables)
SPAWN_ID        = $03           ; its kind
.ifdef JAPAN
EDGE_TBL_A      = $85DE         ; Akumajou Densetsu's three edge tables (bank $14)
EDGE_TBL_B      = $8863
EDGE_TBL_C      = $88F7
.else
EDGE_TBL_A      = $85E4         ; tbl_85E4, tbl_8882, tbl_891D (bank $14)
EDGE_TBL_B      = $8882
EDGE_TBL_C      = $891D
.endif
OBJ_MARGIN_CAP  = 120           ; 9 bits hold the screen and 2 x 128: a band of 16 pixels kept
OBJECT_LINES    = 8             ; the time the objects' extra code takes

.ifndef MAX_MARGIN
MAX_MARGIN      = 248
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
SCRIPT          = $18           ; the main script: 0 the title, 7 the debug menu
SUBSCRIPT       = $19
.ifdef JAPAN
; Akumajou Densetsu (VRC6): the same engine, part of its zero page moved.
LIVES           = $37
CAMERA_LOW      = $53
CAMERA_HIGH     = $54
CAMERA_FRACTION = $55
CAMERA_COPY     = $6C
ROOM_KIND       = $65
.else
LIVES           = $35
CAMERA_LOW      = $56           ; the camera in the room, $57 its screen
CAMERA_HIGH     = $57
CAMERA_FRACTION = $58
CAMERA_COPY     = $6F           ; the frame's copy of $56
ROOM_KIND       = $68           ; bit 7: the room scrolls down
.endif
OBJ_FLAGS       = $0470         ; bit 0: the x's other page; bit 7: not drawn; bit 3: hidden
OBJ_X           = $0438
DRAW_X          = $02           ; the drawn object's x
SPRITE_DATA     = $0A           ; the drawn object's sprite list (a pointer)
OAM             = $0200
DRAW_INDEX      = $05           ; the object being drawn
PRESSED         = $F8           ; the buttons pressed this frame
HELD            = $FA           ; the buttons held
BTN_START       = $10
BTN_SELECT      = $20
.ifdef JAPAN
SOUND           = $E238         ; the NMI's sound update (Akumajou Densetsu's)
.elseif .defined(EUROPE)
SOUND           = $E273         ; the NMI's sound update (the European build's)
.else
SOUND           = $E24E         ; the NMI's sound update
.endif
.ifdef JAPAN
BUFFER_BYTE     = $EC72         ; the NMI's last call (a byte to the PPU buffer)
.elseif .defined(EUROPE)
BUFFER_BYTE     = $ED3C
.else
BUFFER_BYTE     = $ED14
.endif

.segment "CODE"
.org $2000

; The NMI's sound ($E0A0, in place of JSR $E24E): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    EOR      #$FF                   ; 256 - M (0 when M is 0: no margin)
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    ; The objects' margin (margin_enemies): kept on the other page within MO = M + 48 pixels of
    ; an edge (the game: 48), at most 120; the band [MO, 256 - MO) removed.
    LDA      #$00
    STA      WV_MO
    STA      WV_EDGE
    STA      WV_EDGEP
    LDA      WV_M
    BEQ      @objects_set
    LDA      ROOM_KIND               ; a room that scrolls down: bit 0 is the page down
    BMI      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    CLC
    ADC      #48
    BCS      @cap
    CMP      #OBJ_MARGIN_CAP
    BCC      @mo
@cap:
    LDA      #OBJ_MARGIN_CAP
@mo:
    STA      WV_MO
    STA      WV_FLO
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_FHI
    ; The edge spawns (margin_edge_spawns, needing the objects): a spawner that sends its
    ; enemies in from the screen's edge (x 8 or 248) sends them from E pixels farther, in the
    ; margin, E = M at most 72: the object keeps the 56 pixels the game leaves it before its band.
    LDA      WIDE_OPTIONS_HI
    AND      #OPT2_EDGE
    BEQ      @objects_set
    LDA      WV_M
    CMP      #EDGE_CAP
    BCC      @edge
    LDA      #EDGE_CAP
@edge:
    STA      WV_EDGE
@objects_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      #OVERCLOCK_LINES
    LDX      WV_MO
    BEQ      @clock
    CLC
    ADC      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SOUND

; Smooth scrolling (the component smooth_scroll): the NMI's last call, after the main script
; has moved the camera for the next picture ($E0B1, in place of LDA #$00 / JSR $ED14): the
; camera ($57:$56 and its fraction $58) reported, then the game's call. (Reported at the NMI's
; copy of the camera, $E098, it was one picture late: the PPU's scroll of this frame was written
; before that copy.)
wide_smooth:
    LDA      CAMERA_LOW
    STA      REPORT + 1
    LDA      CAMERA_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    LDA      #$00
    JMP      BUFFER_BYTE

; Level select (the component level_select): the title's wait for Start or Select ($E3BE, in
; place of LDA $F8 / AND #$30). Select, which there does what Start does, opens the game's own
; debug menu instead (script 7: the room group, section, room and character, A and B to change,
; Select to move, Start to play), the lives set as a new game sets them; Start is the title's.
wide_title:
    LDA      PRESSED
    AND      #BTN_SELECT
    BEQ      @title
    LDA      #$07
    STA      SCRIPT
    LDA      #$00
    STA      SUBSCRIPT
    LDA      #$02
    STA      LIVES
    LDA      #$00                   ; Z set: the title stays where it is this frame
    RTS
@title:
    LDA      PRESSED
    AND      #(BTN_START | BTN_SELECT)
    RTS

; The objects in the margins (margin_enemies). An object's x is 9 bits: $0438,X and bit 0 of
; its flags $0470,X, the other page (each move and the scroll's shift carry into it, bank $0B
; $8001, bank 9 $B906). The game marks an object on the other page not drawn (bit 7, bank 9
; $B73E) and removes those of kinds $40-$76 that have a page band once their x is in [$31,
; $D0) ($B7AD): it keeps them within 48 pixels of the screen's edges. Here the band is
; [MO, 256 - MO) and an object on the other page is drawn in the margin it is in (x from $80:
; the left one, high byte $FF; below: the right one, high byte 1).
;
; The removal's band (bank 9 $B7EE, in place of LDA $0438,X / CMP #$D0 / BCS / CMP #$31):
; carry set, the object is removed.
wide_band:
    LDA      WV_MO
    BEQ      @game
    LDA      OBJ_X,X
    CMP      WV_FHI
    BCS      @keep
    CMP      WV_FLO
    RTS
@game:
    LDA      OBJ_X,X
    CMP      #$D0
    BCS      @keep
    CMP      #$31
    RTS
@keep:
    CLC
    RTS

; The sprites' build's start (bank $1A $800A, in place of LDA #$00 / STA $05): the sprites'
; high bytes of the last frame cleared.
wide_draw_start:
    LDA      WV_DIRTY
    BEQ      @clean
    LDX      #$00
    TXA
@clear:
    STA      WIDE_SPRHI,X
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    BNE      @clear
    STA      WV_DIRTY
@clean:
    LDA      #$00
    STA      DRAW_INDEX
    RTS

; An object drawn (bank $1A $8026, in place of LDA $0470,X before BMI): N set, it is not. Its
; x's high byte kept for its sprites.
wide_vis:
    LDA      #$00
    STA      WV_BASEH
    LDA      OBJ_FLAGS,X
    BPL      @drawn
    LDY      WV_MO
    BEQ      @drawn                  ; the game's: not drawn
    AND      #$09                   ; on the other page, not hidden for its own sake
    CMP      #$01
    BNE      @not
    LDA      OBJ_X,X
    BMI      @left
    LDA      #$01
    BNE      @base
@left:
    LDA      #$FF
@base:
    STA      WV_BASEH
    LDA      #$00                   ; N clear: drawn
@drawn:
    RTS
@not:
    LDA      #$80
    RTS

; A sprite's x, the object facing left (bank $1A $80CE, in place of LDA ($0A),Y / BMI / CLC /
; ADC $02 / BCS / STA $0203,X): the object's x plus the sprite's signed offset, on 16 bits.
wide_sxl:
    LDA      (SPRITE_DATA),Y
    JMP      wide_sx

; The same, the object facing right ($812A, in place of LDA #$F8 / SEC / SBC ($0A),Y / BMI /
; CLC / ADC $02 / BCS / STA $0203,X): the offset is $F8 less the sprite's.
wide_sxr:
    LDA      #$F8
    SEC
    SBC      (SPRITE_DATA),Y
wide_sx:
    BMI      @negative
    CLC
    ADC      DRAW_X
    STA      WV_T
    LDA      WV_BASEH
    ADC      #$00
    JMP      @place
@negative:
    CLC
    ADC      DRAW_X
    STA      WV_T
    LDA      WV_BASEH
    ADC      #$FF
@place:
    BEQ      @screen
    STA      WV_H                    ; (Y is the sprite list's index: kept)
    LDA      WV_M
    BEQ      @hide
    LDA      WV_H
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_T                    ; the left margin: from 256 - M
    CMP      WV_LOL
    BCC      @hide
    LDA      #$FF
    BNE      @high
@right:
    LDA      WV_T                    ; the right margin: below M
    CMP      WV_M
    BCS      @hide
    LDA      #$01
@high:
    STA      WIDE_SPRHI,X
    LDA      #$00
    STA      WIDE_SPRHI + 1,X
    LDA      #$01
    STA      WV_DIRTY
@screen:
    LDA      WV_T
    STA      OAM + 3,X
    RTS
@hide:
    LDA      #$F4
    STA      OAM,X
    RTS

; The edge spawns (margin_edge_spawns). The spawners of bank $14 that send an enemy in from an
; edge of the screen read its x from one of three tables of two edges, x 8 and 248 (tbl_85E4
; at $85F6, $866C, $8696, $86DF; tbl_8882 at $883F, $88A7, $89A6, $8A4E; tbl_891D at $8900),
; then make the object with sub_8DFF ($8E05: its x from $00, its kind from $03). The table's
; read (in place of LDA tbl,Y: the same value, its flags kept) notes the edge's x; the making
; then moves an object of that x E pixels out, on the other page (bit 0 of its flags), where
; the game keeps it and the margins show it, moving in as from the screen's edge. Kinds the game
; removes at once on the other page stay at the game's edge: $40-$48, $4B, $51 (tbl_B806 0) and
; $90 up.
wide_edge_85e4:
    LDA      #$01
    STA      WV_EDGEP
    LDA      EDGE_TBL_A,Y
    STA      WV_EDGEX
    RTS
wide_edge_8882:
    LDA      #$01
    STA      WV_EDGEP
    LDA      EDGE_TBL_B,Y
    STA      WV_EDGEX
    RTS
wide_edge_891d:
    LDA      #$01
    STA      WV_EDGEP
    LDA      EDGE_TBL_C,Y
    STA      WV_EDGEX
    RTS

; The object's making (sub_8DFF $8E05, in place of LDA $00 / STA $0438,X): its x, pushed out
; for an edge spawn.
wide_spawn:
    LDA      SPAWN_X
    STA      OBJ_X,X
    LDA      WV_EDGEP
    BEQ      @done
    LDA      #$00
    STA      WV_EDGEP
    LDA      WV_EDGE
    BEQ      @done
    LDA      SPAWN_X
    CMP      WV_EDGEX
    BNE      @done
    LDA      SPAWN_ID               ; the kinds the game removes at once on the other page
    CMP      #$90
    BCS      @done
    CMP      #$40
    BCC      @push
    CMP      #$49
    BCC      @done
    CMP      #$4B
    BEQ      @done
    CMP      #$51
    BEQ      @done
@push:
    LDA      SPAWN_X
    BMI      @right
    SEC                             ; the left edge: x 8 - E, on the other page
    SBC      WV_EDGE
    JMP      @page
@right:
    CLC                             ; the right edge: x 248 + E, past the page
    ADC      WV_EDGE
@page:
    STA      OBJ_X,X
    LDA      OBJ_FLAGS,X
    ORA      #$01
    STA      OBJ_FLAGS,X
    INC      WV_PUSHES
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Castlevania III: Dracula's Curse (USA) widescreen hack pack.

Usage: python -I tools/build.py <Castlevania III - Dracula's Curse (USA) or (Europe).nes>
       --pack <out.zxpk>

The European build (PAL) gets its own pack: the same code, its moved places (EUROPE_PLACES), the
sound's address passed to the code (-D EUROPE).

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC5 (256 KiB of PRG in mode 2: 16 KiB at
$8000, 8 KiB at $C000 and $E000, the last 8 KiB fixed). A hook's place is written here as an 8 KiB
bank and a CPU address; the pack counts in 16 KiB banks, of which only the low 14 bits of the
address are the offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook
carries the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of
the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when
not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the
game's free space and the ROM keeps its size.
"""

NAME = 'Castlevania III: Dracula\'s Curse (USA) widescreen'
SOURCE_CRC = 0xED2465BE         # Castlevania III - Dracula's Curse (USA), data without the header
EUROPE = 0x671F23A8             # Castlevania III - Dracula's Curse (Europe), PAL
# Where the European build has the USA's places the pack hooks or checks (8 KiB bank, address):
# its fixed bank's NMI moved by 17 bytes (a PAL step added), its code after it by 37; bank 9's
# band by 8. Banks $1A and $1C are the USA's.
EUROPE_PLACES = {
    (0x1F, 0xE0A0): (0x1F, 0xE0B1), (0x1F, 0xE098): (0x1F, 0xE0A9), (0x1F, 0xE0B1): (0x1F, 0xE0D6),
    (0x1F, 0xE24E): (0x1F, 0xE273), (0x1F, 0xE3BE): (0x1F, 0xE3E3),
    (0x09, 0xB7EE): (0x09, 0xB7F6), (0x09, 0xB7F7): (0x09, 0xB7FF),
}
# The European bytes where they are not the USA's: the NMI's call of its moved sound.
EUROPE_ORIGINAL = {0xE0A0: '20 73 e2', 0xE0B1: 'a9 00 20 3c ed'}
EUROPE_ON = False               # set by main() for the European build

JAPAN = 0xE349AF38              # Akumajou Densetsu (Japan), VRC6, NTSC
# Where Akumajou Densetsu has the USA's places (8 KiB bank, address): the same engine on VRC6
# (16 KiB at $8000, 8 KiB at $C000, the last 8 KiB fixed), its fixed bank's code moved, the
# band in bank $16, the sprites' build (bank $1A, at $8000) 9 bytes back, the damage (bank $1C)
# 10 back; its zero page moved too (src/wide.s, -D JAPAN).
JAPAN_PLACES = {
    (0x1F, 0xE0A0): (0x1F, 0xE0B9), (0x1F, 0xE098): (0x1F, 0xE0B1), (0x1F, 0xE0B1): (0x1F, 0xE0CA),
    (0x1F, 0xE24E): (0x1F, 0xE238), (0x1F, 0xE3BE): (0x1F, 0xE39F),
    (0x09, 0xB7EE): (0x16, 0x8203), (0x09, 0xB7F7): (0x16, 0x820C),
    (0x1C, 0x8263): (0x1C, 0x8259),
    **{(0x1A, a): (0x1A, a - 9) for a in (0x800A, 0x8026, 0x802B, 0x80CE, 0x80DA, 0x812A, 0x8139)},
    # The spawners of bank $14 (found by their code, the operands into the bank left out).
    **{(0x14, a): (0x14, b) for a, b in ((0x85F6, 0x85F0), (0x866C, 0x8666), (0x8696, 0x8690),
       (0x86DF, 0x86C0), (0x883F, 0x8820), (0x88A7, 0x8888), (0x89A6, 0x8969), (0x8A4E, 0x8A04),
       (0x8900, 0x88DA), (0x8E05, 0x8D7C), (0x8E0A, 0x8D81), (0x85E4, 0x85DE), (0x8882, 0x8863),
       (0x891D, 0x88F7))},
}
JAPAN_ORIGINAL = {0xE0A0: '20 38 e2', 0xE098: 'a5 53 85 6c', 0xE0B1: 'a9 00 20 72 ec',
                  # the edge tables' reads, the tables moved
                  **{(0x14, a): 'b9 de 85' for a in (0x85F6, 0x866C, 0x8696, 0x86DF)},
                  **{(0x14, a): 'b9 63 88' for a in (0x883F, 0x88A7, 0x89A6, 0x8A4E)},
                  (0x14, 0x8900): 'b9 f7 88'}
JAPAN_ON = False                # set by main() for Akumajou Densetsu


def cpu(address):
    """A CPU address of the sprites' build (bank $1A at $8000) in the build being made."""
    return address - 9 if JAPAN_ON and 0x8000 <= address < 0xA000 else address
MAPPERS = (5,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's sound (JSR $E24E): the frame's settings.
HOOKS = [
    (0xE0A0, '20 4e e2', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code): the removal's band
    # of an object on the other page (bank 9), the sprites' build (bank $1A): its start, an
    # object drawn, a sprite's x facing left and facing right.
    ((0x09, 0xB7EE), 'bd 38 04 c9 d0 b0 03 c9 31', lambda s: jsr(s['wide_band'])),
    ((0x1A, 0x800A), 'a9 00 85 05', lambda s: jsr(s['wide_draw_start'])),
    ((0x1A, 0x8026), 'bd 70 04 30 12',
     lambda s: jsr(s['wide_vis']) + branch(0x30, cpu(0x8029), cpu(0x803D))),
    ((0x1A, 0x80CE), 'b1 0a 30 18 18 65 02 b0 18 9d 03 02',
     lambda s: jsr(s['wide_sxl']) + jmp(cpu(0x80DA))),
    ((0x1A, 0x812A), 'a9 f8 38 f1 0a 30 18 18 65 02 b0 18 9d 03 02',
     lambda s: jsr(s['wide_sxr']) + jmp(cpu(0x8139))),
    # The edge spawns (margin_edge_spawns, its bit read by the code): the spawners' reads of an
    # edge's x (bank $14: tbl_85E4, tbl_8882, tbl_891D), the object's making (sub_8DFF).
    *[((0x14, a), 'b9 e4 85', lambda s: jsr(s['wide_edge_85e4'])) for a in (0x85F6, 0x866C, 0x8696, 0x86DF)],
    *[((0x14, a), 'b9 82 88', lambda s: jsr(s['wide_edge_8882'])) for a in (0x883F, 0x88A7, 0x89A6, 0x8A4E)],
    ((0x14, 0x8900), 'b9 1d 89', lambda s: jsr(s['wide_edge_891d'])),
    ((0x14, 0x8E05), 'a5 00 9d 38 04', lambda s: jsr(s['wide_spawn']) + bytes([NOP, NOP])),
]
# The game's code the hack's code relies on: (place, length): the sound update the hook goes on
# to, the band's RTS, the sprites' build after the x (both facings) and after the object test.
CHECKS = [(0xE24E, 0x06), ((0x14, 0x85E4), 2), ((0x14, 0x8882), 2), ((0x14, 0x891D), 4),
          ((0x14, 0x8E0A), 0x10), ((0x09, 0xB7F7), 0x01), ((0x1A, 0x80DA), 0x10), ((0x1A, 0x8139), 0x10),
          ((0x1A, 0x802B), 0x12)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the damage a hit deals ($8263 of bank $1C, Z set: still alive) is none; the
    # hit's knockback and the instant deaths (pits, crushers) stay the game's.
    ('invincible', 'Invincible', 'Invincible', [
        ((0x1C, 0x8263), 'ad 4e 05', 'a9 00 60'),
    ]),
    # Smooth scrolling: the NMI's last call, after the main script moved the camera (LDA #$00 /
    # JSR $ED14).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE0B1, 'a9 00 20 14 ed', lambda s: jsr(s['wide_smooth']) + bytes([NOP, NOP])),
    ]),
    # Level select: the title's wait for Start or Select (LDA $F8 / AND #$30): Select opens the
    # game's debug menu.
    ('level_select', 'Level select (title: Select, room menu)',
     'Sélecteur de niveau (titre : Select, menu des salles)', [
         (0xE3BE, 'a5 f8 29 30', lambda s: jsr(s['wide_title'])),
     ]),
]


# ---------------------------------------------------------------------------------------------
# The builder (MMC5 in PRG mode 2: places in 8 KiB banks, the pack's in 16 KiB ones).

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


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if not isinstance(place, tuple):
        assert place >= 0xE000, hex(place)
        place = (FIXED, place)
    if EUROPE_ON:
        return EUROPE_PLACES.get(place, place)
    if JAPAN_ON:
        return JAPAN_PLACES.get(place, place)
    return place


def pack_place(place):
    """The pack's place: the 16 KiB bank and an address whose low 14 bits are the offset."""
    bank, address = bank8k(place)
    return bank >> 1, 0x8000 | ((bank & 1) << 13) | (address & 0x1FFF)


def offset_of(place):
    bank, address = bank8k(place)
    return bank * 0x2000 + (address & 0x1FFF)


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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble((['EUROPE'] if EUROPE_ON else []) + (['JAPAN'] if JAPAN_ON else [])
                         + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name = NAME.replace('(USA)', '(Europe)') if EUROPE_ON else NAME
    if JAPAN_ON:
        name = 'Akumajou Densetsu (Japan) widescreen'
    result = hackpack.Pack(name, code[:used], region='pal' if EUROPE_ON else 'ntsc',
                           mappers=(24,) if JAPAN_ON else MAPPERS)

    def hook(group, place, original, new):
        if EUROPE_ON and place in EUROPE_ORIGINAL:
            original = EUROPE_ORIGINAL[place]
        if JAPAN_ON and place in JAPAN_ORIGINAL:
            original = JAPAN_ORIGINAL[place]
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(place), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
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
    global EUROPE_ON, JAPAN_ON
    assert zlib.crc32(data) in (SOURCE_CRC, EUROPE, JAPAN), f'not {NAME[:-11]}, its European build or Akumajou Densetsu'
    EUROPE_ON = zlib.crc32(data) == EUROPE
    JAPAN_ON = zlib.crc32(data) == JAPAN
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
