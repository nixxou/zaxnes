# Legacy of the Wizard (USA): the widescreen hack

This document describes completely the modification of *Legacy of the Wizard (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

The background of the margins is the emulator's Legacy of the Wizard margin decoder
(`zax-nes/src/wide_decode/lotw.rs`). Studied from the owner's byte-identical disassembly
(`legacyofthewizardwide/disasm`, its `HANDOFF.md` and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Legacy of the Wizard (USA)*, MMC3, 128 KiB PRG, 64 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `F181C021` |
| Pack | `legacyofthewizard-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed 16 KiB; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in its main loop (`$C06D`, `$C093`), which waits for the NMI at its end
  (`$C158`, `$36`); the NMI (`$D1FE`) does a queued PPU job, then the status bar (scroll 0,
  `$C4`: nametable rows 24-29), a sprite 0 split and the playfield's scroll (`$D36E`: `$1C`, the
  nametable `$1D`), then restores the banks (`$D351`, `$D41D`).
- A room is 64 metatiles of 16 pixels across and 12 down. The game keeps its map in RAM at
  `$0500 + 12 c + r` (`$CA54`): bits 0-5 the metatile, bits 6-7 its sub-palette; the metatiles'
  four tiles (upper left, lower left, upper right, lower right) at `$79`, read with PRG bank 9
  mapped at `$A000` (`$C833`). The camera is `$7C` × 16 + `$7B` (`$C15D`, `$C1C7`). Scrolling, the
  game draws one metatile column 16 pixels past the edge it scrolls toward (`$C7FE`, `$C871`) into
  nametable rows 0-23 of the ring of two nametables.
- The life `$58` (the most `$6D`) is lost one point at a time (`$E7CE`) or several (`$E7DB`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$D351` (`JSR $D41D`) | the NMI's end: the banks restored | `wide_nmi`: the frame's settings (margin up to 248, the objects' range, 24 lines of overclock for their draw), then the banks |
| `$C30D` (`LDA $040C,Y`) | an object's two sprites: x = (column - camera's) x 16 + fine, the object hidden past 16 columns, its right sprite from x `$EF` | `wide_obj`: with `margin_enemies` the same x on 16 bits, the object drawn from K = (M + 31) / 16 columns past each edge, each sprite with the high byte of its x, one past [-(M + 7), 256 + M) hidden; off, the game's code (the high bytes 0) |

The margins are the decoder's: rows 0-23 from the room's map in RAM, as the game would draw them
(each row only when most of its centre shows the map), nothing past the room's ends; the status
bar's margins, and those of screens that are not a room (the house, the menus), stay empty: the
ring holds only 16 pixels past the screen's edges.

The objects (16 of 16 bytes at `$0400`: monsters, their fireballs, the treasures) are all made with
the room (its loader, bank `$0D`) and live in all of it (`$F628` runs them wherever the camera is);
only their draw (`$C2DB`) keeps them to the screen's 16 metatile columns. So `margin_enemies` is a
draw: no spawn test moves, nothing is made ahead or asleep (no `margin_edge_spawns`,
`margin_freeze` or `margin_reserve`), and the collisions are room coordinates as before (the
player's sword and magic, the monsters' contact: no `attacks_4_3`). Checked: with the option on at
margin 248, the same 2600 frames give the game's RAM equal to the unpatched game's but for the OAM
page and the draw's temporary `$08` (the 24 lines of overclock cover the longer draw: without
them a frame was lost after 1750 frames); in the dungeon's first room, monsters shown in the right
margin with the option, none without it.

With M = 0, or at margin 248, and the options off the hack changes nothing: 2600 frames from power-on, through the
house and its menus, the walk outside and the climb down into the dungeon, the RAM equal to the
unpatched game's at each of 52 frames.

The level select is a warp, as Crystalis' and Castlevania II's: the game is one dungeon of 4 x 16
rooms (the room's column `$47`, its row `$48`, row `$10` the home's) joined by ladders and doors,
its goals (the four crowns, the dragon) reached in any order. In play, Left or Right held and Select
pressed gives the previous or next of twelve places: the home (before the house's door), the
dungeon's entrance (where the way down from the home lands), then ten rooms over the dungeon's 16
rows, among them the rooms the game's own warp doors lead to (each room's header, bytes `$0C`-`$0F`,
read by `$D5F3`), the player put on a floor of the room:

| Place | Room (column, row) | Player (`$44`, `$45`) |
|---|---|---|
| 0 | the home (3, `$10`) | `$3C`, `$A0` |
| 1 | the entrance (0, 0) | `$01`, `$70` |
| 2-11 | (1, 1), (3, 1), (1, 3), (3, 3), (0, 5), (3, 5), (2, 9), (3, `$0C`), (0, `$0D`), (1, `$0F`) | `$37` `$30`, `$27` `$50`, `$12` `$A0`, `$31` `$80`, `$22` `$50`, `$20` `$90`, `$38` `$80`, `$1E` `$A0`, `$05` `$40`, `$20` `$30` |

- The hook (`$D475`, in place of `LDA $20` / `AND #$20`) is the play state's (`$D42B`) test of Select;
  `$20` is the pads held (A B Select Start Up Down Left Right, bits 7-0). Select alone keeps the
  game's own use, the item selector (`$D55A`, Left / Right move its cursor): the warp needs a
  direction held, and the press is edge-detected (Select held at the last test, `$3211`), so one
  press gives one place. Start (`$E00F`, the pause) and the input lock (`$46`) are tested before.
- The warp enters the room through the game's own room entry, as a door does (`$D5F3`): the room
  `$47` `$48`, the player `$44` `$45`, the camera `$7C` = `$44` - 8 within 0-`$30`, `$43` = `$7B` = 0,
  then `$D895` (the fade, the room's load and objects, its drawing, the fade back). The hook's
  return is dropped as the door's way drops its caller's (`$DD3D`), so `$D895`'s `RTS` goes back to
  the main loop (`$C0A1`). The jump counters `$4E` `$4F` are cleared as the game's landing does
  (`$D54E`).
- The game's flags are not changed: the items, crowns, keys, gold and the family member are those
  the player has; a room reached early is as walked to.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the room's objects drawn in the margins (`$C30D`) |
| 1 | `invincible` | Invincible / Invincible | off | the life's losses return at once (`$E7CE`: `CLC`, `$E7DB`: `SEC`, as when life is left) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$1D` : `$1C` of the frame's camera reported at the main loop's last call (`$C0C3`) |
| 4 | `level_select` | Level select (hold Left / Right, press Select: previous / next place) / Sélecteur de niveau (gauche / droite maintenu, Select : lieu précédent / suivant) | off | the warp at the play state's Select test (`$D475`), through the room entry `$D895` |

Not offered for this game, with the reason:

- `margin_freeze_slotless`: nothing is made ahead or asleep; the monsters are the room's, in their slots, as in the original.

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: in the dungeon's first room, among
  its creatures for 6000 frames, the life stayed at 97 with invincible (without it it fell to 46).
- Objects: the hack does not move the game's spawn tests (the room's loader makes them all).
- The decoder reads the map (`$0500`), the metatile table's address (`$79`) and the camera
  (`$7C`, `$7B`, placed against each row's own scroll) as the game writes them. Checked against
  the nametables: outside the house at three camera places across the 1024 pixels (every tile of
  the screen's 32 columns and 24 rows, 768 of 768, and every sub-palette, 384 of 384, equal to the
  decoding).
- Level select: each of the twelve places reached from the dungeon's entrance with Right held and
  Select pressed, 12 presses, 300 frames apart, at margin 0 and at margin 128 with
  `margin_enemies`: the room `$47` `$48` and the player as listed, the player standing (`$45`
  unchanged 140 frames after), then walking left and right (`$44` moves), the game running on
  (pictures of each room). Left + Select from the first place gives the last. Select alone, the
  option on or off, opens the game's item selector: the same RAM 300 frames after. A warp in the
  middle of a jump, from the home, lands in the entrance standing.
- Smooth scrolling, measured with the probe's `SMOOTHLOG` (`smoothan.py`, `smoothlag.py`): reported
  at the NMI's scroll (`$D357`) it was one picture late (best lag k = -1, the offsets +1 walking
  left and -1 walking right, 1218 frames of 1220 moving); reported at the main loop's last call
  (`$C0C3`), the offsets 0 on every moving frame and best k = +0: before the house (from power-on,
  700 frames left then 700 right, 1220 moving frames) and in the dungeon (room (1, 3), 464 moving
  frames), at margin 128 and at margin 0.

### A. `src/wide.s`

```asm
; Legacy of the Wizard (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A room is 64 metatiles across; the game keeps its map in RAM ($0500) and draws a metatile
; column only 16 pixels past the edge it scrolls toward. The margin decoder
; (wide_decode/lotw.rs) draws the margins from that map, past the room's ends nothing, the status
; bar's empty. The room's objects (made with it, living in all of it) are drawn in the margins
; at the game's draw ($C30D, option margin_enemies).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; margin the objects are drawn in (0: margin_enemies off)
WV_K            = EXT + $202    ; metatile columns past each edge an object is drawn from
WV_KW           = EXT + $203    ; 16 + 2 K: the columns the drawn objects span
WV_D            = EXT + $204    ; the object's column - the camera's
WV_XH           = EXT + $205    ; the high byte of its x
WV_LOL          = EXT + $206    ; the drawn range [-(M + 8), 256 + M), signed 16-bit
WV_LOH          = EXT + $207
WV_HIL          = EXT + $208    ; (its high byte always 1)

; The objects (16 of 16 bytes at $0400 + Y): $0401 kind, $040C fine x, $040D column, $040E y,
; $040F a shake of kind 1. The camera: $7C column, $7B fine.
OBJ_KIND        = $0401
OBJ_FINE        = $040C
OBJ_COLUMN      = $040D
OBJ_Y           = $040E
OBJ_SHAKE       = $040F
CAM_FINE        = $7B
CAM_COLUMN      = $7C
DRAW_REST       = $C310         ; the game's draw of an object, past its first instruction
DRAW_HIDDEN     = $C35A         ; its end: both sprites hidden

.ifndef MAX_MARGIN
MAX_MARGIN      = 248
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif
OBJECT_LINES    = 24            ; the objects' draw in the margins, 16 objects

; The game.
SCROLL          = $1C           ; the scroll x, $1D its bit 8 (the nametable)
SCROLL_HI       = $1D
BANKS           = $D41D         ; the NMI's banks restored
FRAME_END       = $C135         ; the main loop's drawing and wait for the NMI

.segment "CODE"
.org $2000

; The NMI's end ($D351, in place of JSR $D41D): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    ; The objects' margin: with margin_enemies, the margin; K = (M + 31) / 16 columns past
    ; each edge, the drawn range [-(M + 7), 256 + M).
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    CLC
    ADC      #31
    ROR      A                          ; the carry in: M + 31 up to 279
    LSR      A
    LSR      A
    LSR      A
    STA      WV_K
    ASL      A
    CLC
    ADC      #16
    STA      WV_KW
    LDA      WV_MOBJ                    ; -(M + 7): a sprite showing one pixel at least
    CLC
    ADC      #$07
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      #$FF
    STA      WV_LOH
    LDA      WV_MOBJ
    STA      WV_HIL
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      WV_MOBJ                    ; the objects' 16-bit draw: 24 lines more
    BEQ      @plain
    LDA      #OVERCLOCK_LINES + OBJECT_LINES
    BNE      @clock
@plain:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      BANKS

; Smooth scrolling (the component smooth_scroll): the main loop's last call ($C0C3, in place of
; JSR $C135: the new column's or row's drawing, then the wait for the NMI), the camera of the
; frame's work done ($C15D, $C1C7: $1D : $1C, whole pixels) reported: the scroll the next
; picture is drawn with. (Reported at the NMI's scroll, $D357, it was one picture late: the
; NMI writes the playfield's scroll after the status bar's split, for the picture being drawn.)
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCROLL_HI
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      FRAME_END

; ---------------------------------------------------------------------------- ;
; An object's two sprites ($C30D, in place of LDA $040C,Y; Y the object, X its OAM bytes). The
; game: x = (column - camera's) * 16 + fine, the object hidden past 16 columns (256 pixels),
; its right sprite hidden from x $EF. Here, with the objects' margin, the same x on 16 bits: the
; object drawn from K columns past each edge, each sprite with the high byte of its x, one
; past [-(M + 7), 256 + M) hidden. The objects all live in the room (made at its load), so
; nothing else changes. Off: the game's code, the sprites' high bytes 0.
wide_obj:
    LDA      WV_MOBJ
    BNE      @wide
    STA      WIDE_SPRHI,x
    STA      WIDE_SPRHI + 4,x
    LDA      OBJ_FINE,y
    JMP      DRAW_REST
@wide:
    LDA      OBJ_FINE,y
    SEC
    SBC      CAM_FINE
    AND      #$0F
    STA      $08
    LDA      OBJ_COLUMN,y
    SBC      CAM_COLUMN
    STA      WV_D
    CLC                                 ; -K <= d < 16 + K
    ADC      WV_K
    CMP      WV_KW
    BCC      @drawn
    JMP      DRAW_HIDDEN
@drawn:
    LDA      WV_D                       ; x = d * 16 + fine
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ORA      $08
    STA      $08
    LDA      WV_D
    CMP      #$80
    ROR      A
    CMP      #$80
    ROR      A
    CMP      #$80
    ROR      A
    CMP      #$80
    ROR      A
    STA      WV_XH
    LDA      OBJ_KIND,y                 ; kind 1's shake, as the game adds it
    CMP      #$01
    BNE      @shaken
    LDA      OBJ_SHAKE,y
    BEQ      @shaken
    CLC
    ADC      $08
    STA      $08
    BCC      @carried
    INC      WV_XH
@carried:
    LDA      #$00
    STA      OBJ_SHAKE,y
@shaken:
    LDA      OBJ_Y,y                    ; the game's y
    CLC
    ADC      #$2B
    STA      $0200,x
    STA      $0204,x
    LDA      #$00
    STA      WIDE_SPRHI + 1,x
    STA      WIDE_SPRHI + 5,x
    LDA      $08                        ; the left sprite
    STA      $0203,x
    LDA      WV_XH
    STA      WIDE_SPRHI,x
    JSR      in_drawn
    BCS      @left
    LDA      #$EF
    STA      $0200,x
@left:
    LDA      $08                        ; the right sprite, 8 pixels on
    CLC
    ADC      #$08
    STA      $08
    STA      $0207,x
    LDA      WV_XH
    ADC      #$00
    STA      WV_XH
    STA      WIDE_SPRHI + 4,x
    JSR      in_drawn
    BCS      @right
    LDA      #$EF
    STA      $0204,x
@right:
    RTS

; Whether x WV_XH:$08 is in the drawn range [-(M + 7), 256 + M): C set.
in_drawn:
    LDA      $08
    CMP      WV_LOL
    LDA      WV_XH
    SBC      WV_LOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @out
    LDA      $08
    CMP      WV_HIL
    LDA      WV_XH
    SBC      #$01
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @out
    SEC
    RTS
@out:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): a warp. The game is one dungeon of 4 x 16 rooms
; (the room's column $47, its row $48; row $10 the home's) joined by ladders and doors, its goals
; reached in any order, so the aid is a warp, as Crystalis' and Castlevania II's: in play, Left or
; Right held and Select pressed gives the previous or next of PLACES places. At $D475 (in place of
; LDA $20 / AND #$20, the play state's test of Select, $D42B): Select alone keeps the game's own
; use (its item selector, $D55A: Left / Right move the cursor). The warp enters the room through
; the game's own room entry, as a door does ($D5F3: the room $47 $48, the player $44 $45, the
; camera $7C = $44 - 8 within 0-$30, $43 = $7B = 0, then $D895: the fade, the room's load, its
; objects, its drawing and the fade back), the hook's return dropped as the door's way drops its
; caller's ($DD3D: $D895's RTS goes back to the main loop). The jump counters are cleared as the
; game's landing does ($D54E). The game's flags (items, crowns, keys) are not changed.
WV_PLACE        = EXT + $210    ; the warp's place, 0 to PLACES - 1
WV_SELPREV      = EXT + $211    ; Select held at the last test (the press edge)
OPT_LEVEL       = $10           ; level_select
BUTTONS         = $20           ; the pads, held: A B Select Start Up Down Left Right (bit 7-0)
ROOM_COLUMN     = $47
ROOM_ROW        = $48
PLAYER_FINE     = $43
PLAYER_X        = $44
PLAYER_Y        = $45
JUMP_COUNT      = $4E
JUMP_FALL       = $4F
ROOM_ENTRY      = $D895         ; the game's room entry (a door's, $D5F3; the way out, $D866)

.macro place pn, pcol, prow, px, py
    CPX      #pn
    BNE      :+
    LDA      #pcol
    STA      ROOM_COLUMN
    LDA      #prow
    STA      ROOM_ROW
    LDA      #px
    STA      PLAYER_X
    LDA      #py
    STA      PLAYER_Y
  .if px < 8
    LDA      #0
  .elseif px > $38
    LDA      #$30
  .else
    LDA      #px - 8
  .endif
    STA      CAM_COLUMN
    JMP      warp_go
:
.endmacro

wide_warp:
    LDA      WIDE_OPTIONS
    AND      #OPT_LEVEL
    BEQ      @game
    LDA      BUTTONS
    AND      #$20
    BNE      @select
    STA      WV_SELPREV                 ; Select released
@game:
    LDA      BUTTONS                    ; the game's test
    AND      #$20
    RTS
@select:
    LDX      WV_SELPREV
    STA      WV_SELPREV
    BNE      @game                      ; held since an earlier frame
    LDA      BUTTONS
    AND      #$03
    BEQ      @game                      ; Select alone: the game's item selector
    LSR      A                          ; C: Right
    LDX      WV_PLACE
    BCC      @previous
    INX
    CPX      #PLACES
    BCC      @chosen
    LDX      #0
    BEQ      @chosen
@previous:
    DEX
    CPX      #PLACES
    BCC      @chosen
    LDX      #PLACES - 1
@chosen:
    STX      WV_PLACE
    PLA                                 ; the hook's return dropped: $D895 returns to the
    PLA                                 ; main loop, as a door's entry does
    ; The places, top to bottom: the home (before the house's door, where the player comes out),
    ; the dungeon's entrance (where the way down from the home lands, $D883), then ten rooms over
    ; the dungeon's 16 rows (among them the rooms the game's own warp doors lead to, the room
    ; headers' bytes $0C-$0F that $D5F3 reads), the player on a floor of the room.
    place    0, $03, $10, $3C, $A0
    place    1, $00, $00, $01, $70
    place    2, $01, $01, $37, $30
    place    3, $03, $01, $27, $50
    place    4, $01, $03, $12, $A0
    place    5, $03, $03, $31, $80
    place    6, $00, $05, $22, $50
    place    7, $03, $05, $20, $90
    place    8, $02, $09, $38, $80
    place    9, $03, $0C, $1E, $A0
    place    10, $00, $0D, $05, $40
    place    11, $01, $0F, $20, $30
PLACES = 12
warp_go:
    LDA      #$00
    STA      PLAYER_FINE
    STA      CAM_FINE
    STA      JUMP_COUNT
    STA      JUMP_FALL
    JMP      ROOM_ENTRY

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Legacy of the Wizard (USA) widescreen hack pack.

Usage: python -I tools/build.py <Legacy of the Wizard (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG, the last 16 KiB
fixed at $C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'Legacy of the Wizard (USA) widescreen'
SOURCE_CRC = 0xF181C021         # Legacy of the Wizard (USA), data without the iNES header
MAPPERS = (4,)
PRG_BANKS = 8

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's end (JSR $D41D): the frame's settings.
HOOKS = [
    (0xD351, '20 1d d4', lambda s: jsr(s['wide_nmi'])),
    # An object's two sprites: their x on 16 bits, drawn in the margins.
    (0xC30D, 'b9 0c 04', lambda s: jmp(s['wide_obj'])),
]
# The game's code the hack's code relies on: (place, length): the banks' restore and the main
# loop's drawing and wait the hooks go on to, the life's losses' callers' targets, the object's
# draw the hook goes on to, the play state's Select test after the warp's hook and the room entry
# the warp goes to.
CHECKS = [(0xD41D, 0x06), (0xC135, 0x28), (0xE7D0, 0x0B), (0xE7DD, 0x13), (0xC310, 0x53),
          (0xD479, 0x05), (0xD895, 0x1A)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the life's two losses return at once, the player alive (a point, $E7CE: CLC as
    # when life is left; A points, $E7DB: SEC as when the subtraction does not go below 0).
    ('invincible', 'Invincible', 'Invincible', [
        (0xE7CE, 'a5 58', '18 60'),
        (0xE7DB, '85 08', '38 60'),
    ]),
    # Smooth scrolling: the main loop's last call (JSR $C135), the frame's camera done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC0C3, '20 35 c1', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: a warp, Left or Right held and Select pressed in play (the play state's test
    # of Select, LDA $20 / AND #$20), through the game's room entry ($D895, a door's).
    ('level_select', 'Level select (hold Left / Right, press Select: previous / next place)',
     'Sélecteur de niveau (gauche / droite maintenu, Select : lieu précédent / suivant)', [
        (0xD475, 'a5 20 29 20', lambda s: jsr(s['wide_warp'])),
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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region='ntsc', mappers=MAPPERS)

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
    assert zlib.crc32(data) == SOURCE_CRC, f'not {NAME[:-11]}'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
