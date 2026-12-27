# Tecmo Super Bowl (USA): the widescreen hack

This document describes completely the modification of *Tecmo Super Bowl (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the disassembly in `tecmosuperbowlwide/disasm/bruddog` (`SOURCE.txt`): bruddog's
asm6 disassembly of the USA build, which names its RAM, its routines and its tables. The places
the hack hooks were found in the ROM's bytes from the disassembly's code (the builder checks
every one of them).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Tecmo Super Bowl (USA)*, MMC3, 256 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `179A0D57` |
| Pack | `tsb-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks (`$C000`-`$DFFF`) and in banks 20 and 23 (the disassembly's numbering, from 1); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC3, PRG mode 0: `$8000` and `$A000` switched, the file's banks 30 and 31 fixed at `$C000`
  and `$E000`. The disassembly numbers its banks from 1 (its `Bank23` is the file's 22).
- The game runs as tasks. The NMI (`NMI_START`) copies the sprite page, draws a field column if
  one is waiting, sets the screen's splits, plays the sound, reads the pads, calls
  `UPDATE_ALL_RANDOMS` (`JSR $C46D` at `$C29E`), counts the frame (`$30`) and runs the tasks
  that are due. When a task has not given the CPU back by the next NMI, that NMI only sets the
  splits (`NMI_TASK_BUSY`): the game slows down. The last task, the sprites' sorting, never waits:
  there is no idle loop.
- The field is one strip of 64 columns of 32 pixels: the stands behind the left end zone, the
  field, the stands behind the right one (bank 23): `GAME_FIELD_24x192_META` (`$8428`) gives each
  column a record of `GAME_FIELD_24x4_META_TBL` (`$8468`, 8 bytes: six 4x4 metatiles from the
  top, a blank, a command for the colours or the stands' graphics), a metatile is 17 bytes of
  `GAME_FIELD_4x4_ATTR_TILE_TBL` (`$8580`: its attribute byte, then four rows of four tiles). The
  field's world x starts at `$0400`. `DRAW_GAME_FIELD` draws 16 columns into the two nametables
  side by side (vertical mirroring); `CHECK_DRAW_NEW_COL` then draws one 384 pixels to the right
  or 96 to the left when the camera crosses a column. A column goes to nametable rows 4-27, at
  nametable column `(x >> 3) & 63`.
- The camera is `CURR_X_SCROLL` (`$54`/`$55`), world pixels. The screen has three splits: the
  banner (rows 0-3), the stands (`IRQ_1`, their own scroll) and the field (`IRQ_2`, the camera
  less 16, `UPDATE_FIELD_X_SCROLL` at `$DCE5`).
- The 22 players always exist, each a `$20`-byte record from `$039F`: x on 24 bits (`X_POS`,
  `+$13`: fraction, pixel, page), y (`+$16`), the pair of 8x16 sprites it uses (`+$0C`). Each
  frame the players' task (`UPDATE_PLAYERS_MAIN_LOOP`, fixed bank) moves them and places a
  player's right sprite at its x less the camera and its left one 8 pixels to the left, hiding a
  half past the screen's edge (`$DB54`-`$DBAC`, y `$F0`). The tackles, the catches and the
  players' aims are of the world positions: nothing is decided by what is drawn.
- The sprites' sorting task (bank 23 at `$8000`, `$9047`-`$90CE`) swaps two players' pairs on the
  sprite page to cycle their priority, and counts the sprites in bands of 16 lines, hiding a ninth
  (its own flicker, four loops at `$913D`, `$9163`, `$9189`, `$91AF`).
- The P1 and P2 markers above the controlled players (sprites 0 and 1, `$DBE5`-`$DC7D`) turn into
  arrows at the screen's edge when their player is past it; the pass target's marker (sprite 3,
  bank 20 at `$A000`, `$A27A`-`$A2B6`) likewise.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/tecmosuperbowl.rs`): each margin tile is read from the
  field's tables as `DRAW_GAME_FIELD` reads them, at the world column under it (the row's left
  edge on the ring of 64 columns placed near the camera). A row is decoded only when 28 of its 32
  visible tiles are the field's: the banner rows, the menus, the play select, the coin toss and
  the cut scenes keep empty margins. Past the strip the margins show the backdrop.
- **The frame's settings** (`wide_nmi`, `$C29E` in place of `JSR $C46D`): the margin asked for
  (the host's, whole tiles, up to 248), the objects' margin, the sprites' high bytes kept from
  one sprite page to the next while it is on (`$5007` bit 3: the players' task, which writes
  them, misses a slow frame; without the objects' margin each page starts from zero), the CPU
  time, then the game's call.
- **The players in the margins** (`margin_enemies`):
  - `wide_player` (`$DB54`, `JMP` in place of the first 11 bytes of the players' screen test):
    with the objects' margin, each half of a player is placed at its 16-bit x less the camera when
    it falls in the wide picture, with its high byte (`$3100 + 4n`, a copy at `$3400 + 4n`), and
    hidden past it, then the game goes on with the jump sprite (`$DBAD`). Without it, the replaced
    instructions and the game's own branches (`$DB5F`, `$DB78`): the original's code and cost.
  - `wide_extra` (`$DBC6`, in place of `STA $0203,X`): the jump or dive sprite, placed by the game
    at the player's left sprite plus a small offset, takes its high byte (moved on or back when
    the offset crosses a page).
  - `wide_swap` (bank 23 `$90AA`, in place of `LSR $2C / STX $41` after the sorting's swap of two
    pairs): the pairs' high bytes swapped as their sprites were.
  - `wide_mark1`, `wide_mark2`, `wide_mark3` (`$DC0C`, `$DC57`, bank 20 `$A293`, in place of `TYA /
    SBC $55`): a marker whose player is in a margin is drawn there above it, with its number or
    the target sign; `wide_arrow_*` and `wide_tarrow_*` (`$DC15`, `$DC1C`, `$DC60`, `$DC67`, bank
    20 `$A29C`, `$A2A9`): past the margins, the arrow is at the wide picture's edge.
  - `wide_ball` and `wide_xmark` (bank 23 `$9DB6`, `$9E18`, in place of `TYA / SBC $55`): the ball
    and its shadow (sprites 2 and 57), and a kick's landing marker (sprite 56), shown in the
    margins as the markers are.
  - `wide_clear` (`SET_ALL_SPR_OFFSCREEN` `$D571`, in place of `LDX #$00 / LDA #$F0`): when the
    game hides every sprite (a menu, a scene, the play select), their high bytes are cleared too,
    so that no sprite of the next screen (the menus' arrows, the field goal's arrow, the injury's
    referee) keeps a margin's.
  - `wide_extra` and `wide_swap` do their high-byte work only with the objects' margin.

  The game's logic is untouched: the players are the original's, at the original's positions,
  only drawn where they are.

  Not here, for this game:
  - asleep players (A3): the 22 players are made at the snap and play wherever they are; nothing
    is made ahead;
  - the attacks limited to 4:3 (A4): there are no attacks; tackles and catches are between the
    players' world positions in the original too;
  - edge spawns (A5): no generators;
  - extra slots (A6): 22 players, a fixed number by the game's design, all drawn;
  - invincible (A7): there is no life to lose; the injuries are the season's simulation, not
    damage the player takes;
  - level select (A10): the game's own menus choose the mode (preseason, season, Pro Bowl), the
    teams and the quarter's length; there are no stages.
- **No slowdown** (`no_slowdown`, on): overclock 255, the game's tasks finish within the frame.
  Off, the hack asks the lines its own code takes (24 with the players in the margins, 6 without):
  it lags no more than the original.
- **Smooth scrolling** (component `smooth_scroll`): where the field's scroll for the next picture
  is set (`$DCE5`, and after an injury bank 20 `$A2FE`, in place of `LDA $0054`), the camera
  (`$55:$54`) is reported.
- **No flicker** (component `no_flicker`, off): the sorting's four band counts compare with
  `$FF` instead of 9 (`CMP #$09` made `CMP #$FF`): the game hides no sprite. In the wide picture
  more players are on the field at once, so the game's own flicker hides more of them; Zaxnes
  draws a sprite in a margin whatever the eight sprites of its line. The game's limiter counts
  the sprites of the margins too (their y is real), so without the option the original screen
  flickers more than in the original game.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the players, their jump sprites and the markers drawn in the margins |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no slowdown |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `no_flicker` | 11 | off | the game's own sprite limiter off: no flicker |

With a margin of 0, or every option off, the game runs its own code: the hooks go back to the
game's instructions and the hack asks the few lines of CPU time its hooks take. A played run's
logic is the original's; its timing differs by the lag frames the extra lines spare (the frame
counter and the random numbers, which the NMI updates each frame the tasks are done, follow the
lag frames: see section 5).

## 5. Checks

- The model against the nametables: the margins of the field at the kickoff (camera `$064A`) and
  in play (`$06B8`, `$0713`, `$0724`) show the stands, the end zone, the yard lines and the NFL
  shield where the game draws them; the menus and the play select have empty margins.
- The players (M = 128): an onside kick, the kicking team's player 20 at 290 and 356 pixels from
  the camera drawn in the right margin, player 0 at -4 in the left one; a pass play, the receivers
  running into the right margin.
- The markers (M = 128, player 1's x held by the probe): at -148 from the camera (past the left
  margin) the arrow is 8 pixels inside the wide left edge, at 412 (past the right one) 16 inside
  the wide right edge; in a margin the marker is above its player.
- No flicker: in a pass play's frame, one half hidden by the game's limiter without the option,
  none with it.
- Smooth scrolling (the probe's `SMOOTHLOG`, a run play from the play select with Right held, 560
  frames, M = 128): 79 moving frames, the reported camera against the PPU's field scroll a
  constant +16 on all (the field's split is the camera less 16: harmless).
- The other builds: Japan (*Tecmo Super Bowl (Japan)*, data CRC `022589B9`, NTSC) has the USA's
  code and field tables at the same places (every hook's bytes and check found by the builder):
  its own pack `tsb-japan-widescreen.zxpk` of the same code, the USA decoder. Played from power-on
  into a pass play at M = 128: the field in the margins, a receiver in the right one. Not done
  yet: the USA beta (a prototype, data CRC `DB2D4F9D`): its field tables are 5 bytes earlier and
  the players' screen test and the NMI's call are not the release's bytes; it needs a port of its
  own.
- Parity (margin 0, options off, against the ROM without the pack, 4400 frames from power-on
  through the menus, a kickoff and two plays): the same code paths; the RAM the same at frames
  1000 and 2000 but the frame counter (one frame: the zone's boot), the stack and the NMI's saved
  registers (the hooks' return addresses); later the frame counter and the random numbers part
  with the lag frames: with the 6 lines asked, the frame counter the original's at frames 1000,
  2000 and 3000, two frames ahead (two lag frames fewer) at 3750 to 4399.

### A. `src/wide.s`

```asm
; Tecmo Super Bowl (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tecmosuperbowl.rs): the
; field read from the game's own tables of bank 23 (the disassembly's numbering).
;
; The 22 players always exist, with x on 24 bits (fraction, pixel, page: X_POS of their $20-byte
; RAM at $039F). Each frame the players' task (UPDATE_PLAYERS_MAIN_LOOP, fixed bank) places a
; player's two 8x16 sprites at x less the camera (CURR_X_SCROLL, $54/$55) and x less 8, in the
; pair of the sprite page the player's RAM names (+$0C), and hides a half past the screen's edge
; (y $F0, $DB54). Here (margin_enemies) a half in a margin is placed there with its high byte. The
; sprites' sorting task (bank 23 $9094 at $8000) swaps two players' pairs to cycle their
; priority: the high bytes are swapped with them. The jump and dive sprite takes the player's.
; The P1 and P2 markers above the controlled players (and their arrows when the player is past
; the screen) go into the margins too.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 3: sprite high bytes kept from one page to the next
MODE_KEEP_HIGH  = $08
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M: a sprite left of the screen is shown from it
WV_DL           = EXT + $203    ; a sprite's x less the camera, low and high
WV_DH           = EXT + $204
WV_SRC          = EXT + $205    ; the jump sprite's source x
WV_T            = EXT + $206    ; scratch
WV_T2           = EXT + $207    ; a marker's second sprite
WV_HIGH         = EXT + $400    ; a copy of the sprites' high bytes (+ 4 n), the sorting's
OBJECT_LINES    = 24            ; the time the objects' extra code takes (22 players)
HACK_LINES      = 6             ; the time the hooks take without the objects' margin

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
RANDOMS         = $C46D         ; UPDATE_ALL_RANDOMS: the NMI's call before the frame counter
CAMERA_X        = $54           ; CURR_X_SCROLL, world pixels
CAMERA_XH       = $55
PLAYER          = $AE           ; CURRENT_PLAYER_ADDR: the player's RAM
SPRITE          = $B8           ; PLAYER_SPR_INDEX_TEMP: the player's pair on the sprite page
NEW_Y           = $45           ; temp_Y_loc: the player's y this frame
OAM_Y           = $0200
OAM_X           = $0203
HIDDEN          = $F0           ; SPRITE_OFFSCREEN
BANK_FLAG       = $2C
SORT_INDEX      = $41           ; cur_spr_index of the sorting task
PLAYER_ON       = $DB5F         ; the players' task: a player on the screen, past it, done
PLAYER_OFF      = $DB78
PLAYER_DONE     = $DBAD

.segment "CODE"
.org $2000

; The NMI's call of UPDATE_ALL_RANDOMS ($C29E, in place of JSR $C46D): the settings of the frame.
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
    LDA      #$00
    STA      WV_MO
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    STA      WV_MO
@objects_set:
    ; The players' high bytes are written by their task, which a busy frame skips: kept from one
    ; sprite page to the next while the objects' margin is on; without it, each page starts from
    ; zero (no sprite is left with a high byte of the margin).
    LDX      #$00
    LDA      WV_MO
    BEQ      @mode
    LDX      #MODE_KEEP_HIGH
@mode:
    STX      WIDE_MODE
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #$FF
    BNE      @clock
@normal:
    LDA      #HACK_LINES
    LDX      WV_MO
    BEQ      @clock
    LDA      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      RANDOMS

; Whether the x less the camera in WV_DH:WV_DL is shown: carry clear and A its high byte (0 on
; the screen, $FF the left margin, 1 the right one), carry set when it is past the margins (past
; the screen when the objects' margin is 0, as the game's own test).
wide_shown:
    LDA      WV_DH
    BEQ      @screen
    LDY      WV_MO
    BEQ      @out
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_DL
    CMP      WV_LOL
    BCC      @out
    LDA      #$FF
    CLC
    RTS
@right:
    LDA      WV_DL
    CMP      WV_M
    BCS      @out
    LDA      #$01
    RTS
@screen:
    CLC
    RTS
@out:
    SEC
    RTS

; A player's sprites ($DB54, JMP in place of SEC / SBC $54 / TAX / INY / LDA ($AE),Y / SBC $55 /
; BNE: A the x's pixel, Y the index of X_POS + 1): with the objects' margin, its right half at x
; less the camera, its left half 8 to the left, each shown or hidden, and the game goes on at
; $DBAD (the jump sprite); without it, the replaced instructions and the game's own branches
; ($DB5F on the screen, $DB78 past it), so that the original costs no more CPU time.
wide_player:
    LDX      WV_MO
    BNE      @wide
    SEC                             ; no objects' margin: the game's own code, at its cost
    SBC      CAMERA_X
    TAX
    INY
    LDA      (PLAYER),Y
    SBC      CAMERA_XH
    BNE      @off
    JMP      PLAYER_ON
@off:
    JMP      PLAYER_OFF
@wide:
    SEC
    SBC      CAMERA_X
    STA      WV_DL
    INY
    LDA      (PLAYER),Y
    SBC      CAMERA_XH
    STA      WV_DH
    LDX      SPRITE
    JSR      wide_sprites
    JMP      PLAYER_DONE

wide_sprites:
    ; The right half (the pair's second sprite).
    JSR      wide_shown
    BCS      @right_hidden
    STA      WIDE_SPRHI + 4,X
    STA      WV_HIGH + 4,X
    LDA      WV_DL
    STA      OAM_X + 4,X
    LDA      NEW_Y
    STA      OAM_Y + 4,X
    JMP      @left
@right_hidden:
    LDA      #$00
    STA      WIDE_SPRHI + 4,X
    STA      WV_HIGH + 4,X
    LDA      #HIDDEN
    STA      OAM_Y + 4,X
@left:
    ; The left half, 8 pixels to the left.
    LDA      WV_DL
    SEC
    SBC      #$08
    STA      WV_DL
    LDA      WV_DH
    SBC      #$00
    STA      WV_DH
    JSR      wide_shown
    BCS      @left_hidden
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    LDA      WV_DL
    STA      OAM_X,X
    LDA      NEW_Y
    STA      OAM_Y,X
    RTS
@left_hidden:
    LDA      #$00
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    LDA      #HIDDEN
    STA      OAM_Y,X
    RTS

; The jump or dive sprite's x ($DBC6, in place of STA $0203,X: A the player's left half's x,
; $0203,Y, plus a small signed offset): its high byte from the left half's.
wide_extra:
    STA      OAM_X,X
    PHA
    LDA      WV_MO
    BNE      @wide
    PLA
    RTS
@wide:
    PLA
    STA      WV_T
    LDA      OAM_X,Y
    STA      WV_SRC
    LDA      WV_HIGH,Y
    PHA
    LDA      WV_T
    SEC
    SBC      WV_SRC
    BMI      @back                  ; the offset to the left
    LDA      WV_T                   ; to the right: a wrap past 255 moves the page on
    CMP      WV_SRC
    PLA
    BCS      @set
    CLC
    ADC      #$01
    JMP      @set
@back:
    LDA      WV_SRC                 ; to the left: a wrap below 0 moves the page back
    CMP      WV_T
    PLA
    BCS      @set
    SEC
    SBC      #$01
@set:
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    RTS

; The sorting's end of a swap ($90AA of bank 23 at $8000, in place of LSR $2C / STX $41: X is
; the second pair's index): the two pairs' high bytes swapped as their sprites were.
wide_swap:
    LSR      BANK_FLAG
    STX      SORT_INDEX
    LDA      WV_MO
    BEQ      @none
    TXA
    SEC
    SBC      #$08
    TAX                             ; the first pair
    LDY      #$02
@pair:
    LDA      WV_HIGH,X
    STA      WV_T
    LDA      WV_HIGH + 8,X
    STA      WV_HIGH,X
    STA      WIDE_SPRHI,X
    LDA      WV_T
    STA      WV_HIGH + 8,X
    STA      WIDE_SPRHI + 8,X
    INX
    INX
    INX
    INX
    DEY
    BNE      @pair
@none:
    LDX      SORT_INDEX
    RTS

; The P1 and P2 markers ($DC0C and $DC57, in place of TYA / SBC $55, the BEQ after them taken
; for a marker shown): X the marker's x less the camera. Shown in a margin, it is placed there.
wide_mark1:
    LDA      #$00
    BEQ      wide_mark
wide_mark2:
    LDA      #$04
    BNE      wide_mark
wide_mark3:
    LDA      #$0C                   ; the pass target's marker
    BNE      wide_mark
wide_xmark:
    LDA      #$E0                   ; the kick's landing marker
wide_mark:
    STA      WV_T2                  ; one sprite
wide_mark_two:
    STA      WV_T                   ; the marker's sprite, and WV_T2 a second one
    STX      WV_DL
    TYA
    SBC      CAMERA_XH
    PHP
    STA      WV_DH
    TXA
    PHA
    JSR      wide_shown
    BCS      @game
    LDX      WV_T
    STA      WIDE_SPRHI,X
    LDX      WV_T2
    STA      WIDE_SPRHI,X
    PLA
    TAX
    PLA                             ; the game's flags dropped: shown
    LDA      #$00
    RTS
@game:
    LDX      WV_T
    LDA      #$00
    STA      WIDE_SPRHI,X
    LDX      WV_T2
    STA      WIDE_SPRHI,X
    PLA
    TAX
    LDA      WV_DH
    PLP                             ; past the margins: the game's arrow
    RTS

; The ball and its shadow (bank 23 $9DB6, in place of TYA / SBC $55: sprites 2 and 57), the
; BNE after it taken past the margins: drawn in the margins as the markers are.
wide_ball:
    LDA      #$E4
    STA      WV_T2
    LDA      #$08
    BNE      wide_mark_two

; All the sprites hidden (SET_ALL_SPR_OFFSCREEN $D571, in place of LDX #$00 / LDA #$F0: the
; field's sprites dropped for a menu, a scene, the play select): their high bytes cleared too, so
; that no sprite of the next screen keeps a margin's.
wide_clear:
    LDX      #$00
    TXA
@clear:
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    INX
    INX
    INX
    INX
    BNE      @clear
    LDA      #HIDDEN
    RTS

; A marker's arrow at the left or right edge ($DC15, $DC1C, $DC60, $DC67, in place of LDX #x /
; LDY #attributes): at the wide picture's edge.
wide_arrow_l1:
    LDY      #$40
    LDA      #$00
    BEQ      wide_arrow_left
wide_arrow_l2:
    LDY      #$42
    LDA      #$04
wide_arrow_left:
    TAX
    LDA      WV_MO
    BEQ      @edge
    LDA      #$FF
    STA      WIDE_SPRHI,X
    LDA      WV_LOL
    CLC
    ADC      #$08
    TAX
    LDA      #$33
    RTS
@edge:
    STA      WIDE_SPRHI,X
    LDX      #$08
    LDA      #$33
    RTS

wide_arrow_r1:
    LDY      #$00
    LDA      #$00
    BEQ      wide_arrow_right
wide_arrow_r2:
    LDY      #$02
    LDA      #$04
wide_arrow_right:
    TAX
    LDA      WV_MO
    CMP      #$10
    LDA      #$00
    BCC      @edge
    LDA      #$01
    STA      WIDE_SPRHI,X
    LDA      WV_MO
    SEC
    SBC      #$10
    TAX
    LDA      #$33
    RTS
@edge:
    STA      WIDE_SPRHI,X
    LDX      #$F0
    LDA      #$33
    RTS

; The pass target marker's arrows at the left and right edges (bank 20 at $A000: $A29C in place
; of LDA $020E / ORA #$40 / STA $020E / LDX #$08, $A2A9 JMP in place of LDX #$F0 / JMP $A2B0):
; at the wide picture's edge. Y, the tile, is kept.
TARGET_ATTR     = $020E
TARGET_SAVE     = $A2B0
wide_tarrow_l:
    LDA      TARGET_ATTR
    ORA      #$40
    STA      TARGET_ATTR
    LDA      WV_MO
    BEQ      @edge
    LDA      #$FF
    STA      WIDE_SPRHI + $0C
    LDA      WV_LOL
    CLC
    ADC      #$08
    TAX
    RTS
@edge:
    STA      WIDE_SPRHI + $0C
    LDX      #$08
    RTS

wide_tarrow_r:
    LDA      WV_MO
    CMP      #$10
    LDA      #$00
    BCC      @edge
    LDA      #$01
    STA      WIDE_SPRHI + $0C
    LDA      WV_MO
    SEC
    SBC      #$10
    TAX
    JMP      TARGET_SAVE
@edge:
    STA      WIDE_SPRHI + $0C
    LDX      #$F0
    JMP      TARGET_SAVE

; Smooth scrolling (the component smooth_scroll): the field's scroll for the next picture
; ($DCE5 and, after an injury, bank 20 $A2FE; in place of LDA $0054): the camera reported.
wide_smooth:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_XH
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    LDA      CAMERA_X
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Tecmo Super Bowl (USA) widescreen hack pack.

Usage: python -I tools/build.py <Tecmo Super Bowl (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 30 fixed at $C000, 31 at $E000). A hook's place is written here as an
8 KiB bank of the file (the disassembly numbers them from 1: its Bank23 is the file's 22) and a
CPU address; the pack counts in 16 KiB banks, of which only the low 14 bits of the address are
the offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/tecmosuperbowl.rs), from the game's field tables.
"""

NAME = 'Tecmo Super Bowl (USA) widescreen'
SOURCE_CRC = 0x179A0D57         # Tecmo Super Bowl (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x179A0D57: (NAME, 'ntsc', {}),
    0x022589B9: ('Tecmo Super Bowl (Japan) widescreen', 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)
SORT_BANK = 0x16                # the disassembly's bank 23: the field, the sprites' sorting

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed banks, or (8 KiB bank, CPU address). The NMI's call of UPDATE_ALL_RANDOMS before it
# counts the frame: the frame's settings.
HOOKS = [
    (0xC29E, '20 6d c4', lambda s: jsr(s['wide_nmi'])),
    # The players in the margins (margin_enemies, its bit read by the code): a player's two
    # sprites, the jump or dive sprite, the sprites' sorting's swap, the P1/P2 markers and their
    # arrows past the screen.
    (0xDB54, '38 e5 54 aa c8 b1 ae e5 55 d0 19',
     lambda s: jmp(s['wide_player'])),
    (0xDBC6, '9d 03 02', lambda s: jsr(s['wide_extra'])),
    ((SORT_BANK, 0x90AA), '46 2c 86 41', lambda s: jsr(s['wide_swap'])),
    (0xDC0C, '98 e5 55', lambda s: jsr(s['wide_mark1'])),
    (0xDC15, 'a2 08 a0 40', lambda s: jsr(s['wide_arrow_l1'])),
    (0xDC1C, 'a2 f0 a0 00', lambda s: jsr(s['wide_arrow_r1'])),
    (0xDC57, '98 e5 55', lambda s: jsr(s['wide_mark2'])),
    (0xDC60, 'a2 08 a0 42', lambda s: jsr(s['wide_arrow_l2'])),
    (0xDC67, 'a2 f0 a0 02', lambda s: jsr(s['wide_arrow_r2'])),
    # The pass target's marker and its arrows (bank 19 of the file, the disassembly's 20, at
    # $A000).
    ((0x13, 0xA293), '98 e5 55', lambda s: jsr(s['wide_mark3'])),
    ((0x13, 0xA29C), 'ad 0e 02 09 40 8d 0e 02 a2 08', lambda s: jsr(s['wide_tarrow_l'])),
    ((0x13, 0xA2A9), 'a2 f0 4c b0 a2', lambda s: jmp(s['wide_tarrow_r'])),
    # The ball and its shadow, and the kick's landing marker (bank 23 at $8000); all the sprites
    # hidden (the field's dropped: their high bytes cleared).
    ((SORT_BANK, 0x9DB6), '98 e5 55', lambda s: jsr(s['wide_ball'])),
    ((SORT_BANK, 0x9E18), '98 e5 55', lambda s: jsr(s['wide_xmark'])),
    (0xD571, 'a2 00 a9 f0', lambda s: jsr(s['wide_clear'])),
]
# The game's code the hack relies on: (place, length): the routine the NMI's hook goes on to, the
# players' task after a player's sprites (the jump sprite), the swap's loop around its hook, the
# markers' branches and stores after their hooks.
CHECKS = [(0xC46D, 0x03), (0xDBAD, 0x08), (0xDB5F, 0x19), (0xDB78, 0x35), ((SORT_BANK, 0x9098), 0x12), ((SORT_BANK, 0x90AE), 0x03),
          (0xDC0F, 0x02), (0xDC19, 0x03), (0xDC20, 0x03), (0xDC5A, 0x02), (0xDC64, 0x03),
          (0xDC6B, 0x03),
          ((0x13, 0xA296), 0x02), ((0x13, 0xA2A6), 0x03), ((0x13, 0xA2B0), 0x07),
          ((SORT_BANK, 0x9DB9), 0x05), ((SORT_BANK, 0x9E1B), 0x05), (0xD575, 0x08)]
# The game's own sprite limiter (bank 23, four loops: a sprite past 8 in a band of 16 lines is
# hidden, CMP #$09): the limit made one no band reaches.
LIMITER = [(SORT_BANK, 0x913D), (SORT_BANK, 0x9163), (SORT_BANK, 0x9189), (SORT_BANK, 0x91AF)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Smooth scrolling: the field's scroll for the next picture (LDA $0054 / SEC / SBC #$10 /
    # STA $0311), in play and after an injury (bank 19, the disassembly's 20).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D??filement liss?? (RAM du jeu)', [
        (0xDCE5, 'ad 54 00', lambda s: jsr(s['wide_smooth'])),
        ((0x13, 0xA2FE), 'ad 54 00', lambda s: jsr(s['wide_smooth'])),
    ]),
    # No flicker: the game hides a ninth sprite in a band of 16 lines and cycles which (its own
    # limit, kept in 4:3 by the console's); here none is hidden.
    ('no_flicker', 'No flicker (the game hides no sprite past 8 in a band of 16 lines)',
     'Sans clignotement (le jeu ne cache plus de sprite au-del?? de 8 par bande de 16 lignes)',
     [(place, 'c9 09', 'c9 ff') for place in LIMITER]),
]

# ---------------------------------------------------------------------------------------------
# The builder (MMC3: places in 8 KiB banks, the pack's in 16 KiB ones).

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


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed banks ($C000
    and $E000, PRG mode 0)."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED - 1 if place < 0xE000 else FIXED, place)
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
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name, region, moved = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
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
