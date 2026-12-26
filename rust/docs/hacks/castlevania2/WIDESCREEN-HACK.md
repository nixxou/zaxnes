# Castlevania II: Simon's Quest (USA): the widescreen hack

This document describes completely the modification of *Castlevania II: Simon's Quest (USA)* that
Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`castlevania2wide/disasm`, its `HANDOFF.md`
and `ram.inc`). Its note that the game has fixed rooms is not so: the towns, the roads and the
mansions scroll across (checked in play, below).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Castlevania II - Simon's Quest (USA)*, MMC1, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `C471E42D` |
| Pack | `castlevania2-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and banks 0 and 1; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$C046`): the scroll (`$C0B8`: `$FD`, `$FC`, the nametable `$FF`
  bit 0), the sound (`$C079`), the frame (`$C07C`, `$C453`, skipped on a lag frame); the main
  loop (`$C03C`) waits for it, adding `$1D` to `$2E` each pass (a random number). `$2C` = 3 is
  the game.
- An area is a grid of whole screens: its header (`$70`, set at its load, `$D187`-`$D1AB`, read
  with PRG bank 2 mapped) starts with its screens across and down (`$D418`, `$D40C`). The camera
  across is `$54:$53`; the scroll stops at the area's first screen and at its last (`$841A`).
- The game draws each block of four columns 88 to 120 pixels past the edge it scrolls toward,
  over two frames each, into the ring of two nametables; entering an area it draws the screens
  around the camera.
- The life `$80` (the most `$81`) is lost through `$D354`/`$D356` (`A` or `$08` the loss): the
  marshes (`$8078`, `$807D`), the enemies' touches (bank 1, `$883C`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$C079` (`JSR $C0FB`) | the NMI's sound | `wide_nmi`: the frame's settings (margin up to 88, the extents), then the sound |
| `$D1AD` (`LDA $30` / `ASL A`) | the area's load, `$70` just set | `wide_area`: the header's address and its screens across kept, then the game's two instructions |
| `$E20B` (`LDA $0348,X` / `CMP #$40` / `BCC` / `CMP #$C0` / `BCS`) | an object on the other page in [64, 192) removed (64 pixels past an edge) | `wide_far`: with `margin_enemies` the band [M + 32, 224 - M): kept within M + 32 pixels |
| bank 0 `$ABC5` (`LDA #$00` / `STA $15`) | the objects' draw: its start | `wide_draw_start`: the sprites' high bytes and flags of the last frame cleared |
| bank 0 `$AC07` (`LDA $03C6,X`) | an object drawn when its status is 0 | `wide_vis`: also one hidden only across (status bits 0, 7) inside the wide view; its x's high byte, its tint |
| bank 0 `$AB40` (`CLC` / `ADC $02` / `STA $0203,X`) | a sprite's x | `wide_sx`: the same, its high byte (the object's plus the signed offset's carry) and flags; past [-(M + 7), 256 + M) hidden |
| bank 0 `$AC1A` (`LDX $04` / `LDY $07`) | the draw's end | `wide_draw_end`: the base back on the screen |
| bank 1 `$806D` (`SEC` / `SBC $53` / `STA $01` / `LDA $00` / `SBC $54`) | the area's list: an entry's x against the camera, on its page or not | `wide_listx`: with `margin_enemies` the window is the wide view [-M, 256 + M) |
| bank 1 `$80A4` (`LDA $01` / `CMP #$FC` / `BCS` / `CMP #$04` / `BCC`) | an entry made at an edge of the screen (x < 4 or >= 252) | `wide_listedge`: off the screen's page, at the wide view's edges; on it, the game's edges |
| bank 1 `$8168` (`LDA $01` / `STA $0348,X`) | the made object's x | `wide_place`: on the other page, its status's page bit set |

The margins are the ring's, 88 pixels a side (the block drawn ahead), limited to the area in the
game (`$2C` = 3) when the area kept is the one `$70` points to: the left extent is the camera's x
in its first screen (else the whole margin), the right one 256 − `$53` when the next screen is the
area's last, 0 in the last one. Outside the game no margin is shown.

### The objects

The objects are parallel arrays by object (0 the player, 6-17 the enemies): `$0348` the x and
`$0324` the y (the disassembly's names are swapped: the draw puts `$0324` in the OAM's y), `$03C6`
their status: bit 0 the x's other page, toggled at each wrap (`$E1C3`), bit 7 hidden across
(x < 8 or >= 248 on the screen's page), bits 1 and 6 the same down. On the other page the game
keeps an object within 64 pixels of an edge (`$E204`) and removes it further; it draws, and runs
the AI, the touches and the whip's hits of, only the objects of status 0 (`$AC07`, bank 1
`$8667`, `$88E3`, the AI's `LDA $03C6,X` / `BNE`). So the page bit is a ninth bit of the x: with
a margin up to 88 and the objects kept within M + 32 pixels (120), the other page's low bytes of
the right side ([0, 120)) and the left ([136, 256)) never meet.

- With `margin_enemies` an object hidden only across is drawn in the wide view, each sprite with
  the high byte of its x. It waits there as it waits past the edge in the game (its status is
  not 0): with `margin_freeze_tint` its sprites are grey. It cannot be hit nor touch Simon (the
  game's own status tests), so no attacks option.
- The area's list (bank 1 `$8036`, sorted by x) makes an object when its x - the camera's is on
  the screen's page and at an edge (4 pixels), or anywhere on it when the area is entered
  (`$3C`). With `margin_enemies` the page is the wide view and its edges the wide ones, the
  object made on the other page; an entry on the screen's page is still made at the screen's
  edges as the game makes it (REVIEW point 2: a zombie of Jova at x 192 is never taken past a
  wide edge by the camera, which stops at the town's ends; without that rule it was never made).
  Measured at night in Jova, 2000 frames: the same 8 zombies made as the game makes them.
- No reserve: the area's list makes few objects at once (2 in Jova at night, 12 enemy slots);
  not measured in the busiest mansions.

Checked in play at margin 88: the townsfolk and the zombies drawn in both margins with the option
(none without it), grey with the tint (same state, 20 frames, with and without the tint); removed
120 pixels past the edges.

With M = 0, or at margin 88 and the options off, the game plays the same, with one timing difference (checked: only `$2E` differs for the first 350 frames, then what follows from it): the main loop
adds to its random number `$2E` each pass while it waits for the NMI, and the hook's few cycles
change how many passes a frame has; the random sequence differs from the first frames on, as a
console's would with another power-on timing. Every other byte follows from it.

Level select (component `level_select`): the game is a world of towns, roads and mansions joined
by its paths, without stages; the aid is a town warp, as Crystalis'. In play, Left or Right held
and Select pressed (the play's test of Select for its menu, `$D332`, in place of `LDA $F5 /
AND #$20`; `$F5` the new presses, `$F7` the held buttons) goes to the previous or the next of the
seven towns (`$30` = 0, `$50` = 0-6: Jova, Veros, Aljiba, Alba, Ondol, Doina, Yomi) through the
game's own change of area, as a door's way out does (`$D126`: `$51` = 0, `$89` = `$FF`, `$8E` = 0,
`$2C` = `$0A`), Select eaten; outside a town Right goes to Jova and Left to Yomi. Select alone is
the game's own (`$26` = 2). The game's flags (items, the day) are not changed: a town reached early
is as walked to.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects kept within M + 32 pixels of the edges, drawn in the margins, the area's list making them at the wide view's edges |
| 1 | `invincible` | Invincible / Invincible | off | the life's loss returns at once (`$D356`): the enemies, their shots, the marshes |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$53`, its nametable `$54` bit 0, reported as the main loop sets it for the next NMI (`$D2F5`, `LDA $53 / STA $FD`); from the NMI it was one picture late |
| 4 | `level_select` | Level select (hold Left / Right, press Select: previous / next town) / Sélecteur de niveau (gauche / droite maintenu, Select : ville précédente / suivante) | off | the play's Select test (`$D332`): with Left or Right held, the previous or next town |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | on | the objects waiting in the margins drawn in grey |

Not offered for this game, with the reason:

- `margin_freeze`: an object made at the wide view's edge waits there by the game's own rule (an object past the edge does not run, its status not 0), which is not an option; its grey is `margin_freeze_tint`.
- `margin_freeze_slotless`: that object waits in its game slot, as one past the edge does in the original; the area's list makes few at once (2 in Jova at night, 12 enemy slots), so no send is short of a slot (section 3).

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: at night in Jova, walking among the
  zombies for 7000 frames, the life stayed full with invincible (without it Simon died). Level
  select from Jova: Right + Select Veros (`$50` 1), Left + Select Jova, Left + Select Yomi (6, the
  wrap), Right + Select Jova; Select alone sets the game's menu (`$26` = 2) with and without the
  aid.
- Objects: the area's list makes its objects at the wide view's edges and still at the screen's
  for an entry on the screen's page; at the area's entry, all of the wide view (`$3C`). Checked:
  the zombies of Jova at night all made.
- The margins checked against the screen: each margin column of 475 frames walking Jova's four
  screens right then left, compared with what the screen showed there later: 6518 equal, 20
  differing, the bottom row of the columns of the first two frames after entering the town (the
  game still drawing it).

### A. `src/wide.s`

```asm
; Castlevania II: Simon's Quest (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; An area is a grid of whole screens, its size the first two bytes of its header ($70, read in
; PRG bank 2 by the game, $D418: the screens across, then down). The camera across is $54:$53;
; the game draws each block of columns 88 to 120 pixels past the edge it scrolls toward, into
; the ring of two nametables. The margins are the ring's, 88 pixels a side, limited to the area:
; its size is kept when the game loads the area's header ($D1AD, bank 2 mapped), with the
; header's address, so that another area's is never used.
;
; The objects (option margin_enemies): their status's page bit is a ninth bit of their x; they
; are kept within M + 32 pixels of the edges, drawn in the margins (where they wait, as the game
; has them wait past the edges: grey with margin_freeze_tint), and the area's list makes them at
; the wide view's edges.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
WV_AREA         = $3400         ; the kept area: its header's address (2 bytes), its screens across
WV_ACROSS       = WV_AREA + 2
OPT_ENEMIES     = $01           ; margin_enemies
OPT_TINT        = $40           ; margin_freeze_tint
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; the objects' margin (0: margin_enemies off)
WV_FLO          = EXT + $202    ; the other page's band an object is removed in [FLO, FHI)
WV_FHI          = EXT + $203
WV_LOL          = EXT + $204    ; the drawn range [-(M + 7), 256 + M): its low end (high $FF)
WV_HIL          = EXT + $205    ; its high end (high 1)
WV_BASEH        = EXT + $206    ; the high byte of the x of the object being drawn
WV_T0           = EXT + $207
WV_T1           = EXT + $208
WV_DIRTY        = EXT + $209    ; a sprite's high byte was set (cleared at the next draw)
WV_XPAGE        = EXT + $20A    ; the list's entry: on the other page
WV_XEDGE        = EXT + $20B    ; the list's entry: at the wide view's edge
WV_TINT         = EXT + $20C    ; the object being drawn waits in a margin: its sprites in grey
OBJECT_LINES    = 24

; The objects (parallel arrays by object X, 0 the player): $0348 x, $0324 y (the disassembly's
; names are swapped), $03C6 status: bit 0 the x's other page (toggled at each wrap, $E1C3),
; bit 7 hidden across (x < 8 or >= 248), bits 1 and 6 the same down.
OBJ_X           = $0348
OBJ_STATUS      = $03C6
OAM             = $0200

.ifndef MAX_MARGIN
MAX_MARGIN      = 88            ; the block drawn ahead: 88 pixels past the edge at least
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
MODE            = $2C           ; 3: the game
AREA            = $70           ; the area's header (2 bytes)
CAMERA          = $53           ; the camera across, $54 its screen
CAMERA_SCREEN   = $54
SCROLL          = $FD           ; the scroll x, $FF bit 0 the nametable
PPUCTRL_COPY    = $FF
AREA_SET        = $30
SOUND           = $C0FB
FRAME           = $C453

.segment "CODE"
.org $2000

; The NMI's sound ($C079, in place of JSR $C0FB): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    ; The objects' margin (margin_enemies): kept on the other page within M + 32 pixels of an
    ; edge (the game: 64), the band [M + 32, 224 - M) removed; drawn in [-(M + 7), 256 + M).
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    BEQ      @band_game
    CLC
    ADC      #32
    STA      WV_FLO
    LDA      #224
    SEC
    SBC      WV_MOBJ
    STA      WV_FHI
    JMP      @band_set
@band_game:
    LDA      #$40
    STA      WV_FLO
    LDA      #$C0
    STA      WV_FHI
@band_set:
    LDA      WV_MOBJ
    CLC
    ADC      #$07
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      WV_MOBJ
    STA      WV_HIL
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      MODE
    CMP      #$03
    BNE      @clock_set
    LDA      AREA
    CMP      WV_AREA
    BNE      @clock_set
    LDA      AREA + 1
    CMP      WV_AREA + 1
    BNE      @clock_set
    ; Left: the camera's x in the area (the whole margin past its first screen).
    LDA      CAMERA_SCREEN
    BEQ      @left_first
    LDA      #$FF
    BNE      @left
@left_first:
    LDA      CAMERA
@left:
    STA      WIDE_LEFT
    ; Right: what is left of the area past the screen's right edge.
    LDA      WV_ACROSS
    SEC
    SBC      CAMERA_SCREEN          ; screens from the camera's to the area's end
    BEQ      @right                 ; (0: past the area)
    CMP      #$01
    BEQ      @right_none            ; the last screen: the right edge is the area's
    CMP      #$02
    BNE      @right_free
    LDA      #$00                   ; the next screen is the last: 256 - camera
    SEC
    SBC      CAMERA
    BNE      @right
@right_free:
    LDA      #$FF
    BNE      @right
@right_none:
    LDA      #$00
@right:
    STA      WIDE_RIGHT
@clock_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      WV_MOBJ                ; the objects' draw: 24 lines more
    BEQ      @plain
    LDA      #OVERCLOCK_LINES + OBJECT_LINES
    BNE      @clock
@plain:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SOUND

; The area's load ($D1AD, in place of LDA $30 / ASL A; bank 2 mapped, $70 just set): its
; header's address and its screens across kept.
wide_area:
    LDA      AREA
    STA      WV_AREA
    LDA      AREA + 1
    STA      WV_AREA + 1
    LDY      #$00
    LDA      (AREA),Y
    STA      WV_ACROSS
    LDA      AREA_SET
    ASL      A
    RTS

; Smooth scrolling (the component smooth_scroll): the main loop's scroll for the next NMI
; ($D2F5, in place of LDA $53 / STA $FD): the scroll ($53, its nametable $54 bit 0) reported as
; it is set, then the game's store. (Reported in the NMI, from $FD, it was one picture late:
; the NMI writes $FD before the main loop moves it for the next picture.)
wide_smooth:
    LDA      $54
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    LDA      $53
    STA      REPORT + 1
    STA      SCROLL
    RTS

; ---------------------------------------------------------------------------- ;
; The objects in the margins (margin_enemies). The game keeps an object across the screen's
; edge on the other page within 64 pixels and draws only those whose status is 0 (on the
; screen's page, not hidden). Here it keeps them within M + 32 pixels and draws those hidden
; only across (status bits 0 and 7) in the margins, their sprites with the high bytes of their x.

; The removal across ($E20B, in place of LDA $0348,X / CMP #$40 / BCC / CMP #$C0 / BCS, a BCC
; to $E1D9 after the call): C set to remove (x in [FLO, FHI) on the other page).
wide_far:
    LDA      OBJ_X,x
    CMP      WV_FLO
    BCC      @keep
    CMP      WV_FHI
    BCS      @keep
    SEC
    RTS
@keep:
    CLC
    RTS

; The draw loop's start (bank 0 $ABC5, in place of LDA #$00 / STA $15): the high bytes set last
; frame cleared, the player's base on the screen.
wide_draw_start:
    LDA      WV_DIRTY
    BEQ      @clean
    TXA
    PHA
    LDX      #$00
    TXA
@sprite:
    STA      WIDE_SPRHI,x
    STA      WIDE_SPRHI + 1,x
    INX
    INX
    INX
    INX
    BNE      @sprite
    STA      WV_DIRTY
    PLA
    TAX
@clean:
    LDA      #$00
    STA      WV_BASEH
    STA      WV_TINT
    STA      $15
    RTS

; The loop's object test (bank 0 $AC07, in place of LDA $03C6,X; the BNE after it kept): Z set to
; draw. The game: status 0. Here also an object hidden only across within the wide view, its
; base's high byte kept for its sprites.
wide_vis:
    LDA      OBJ_STATUS,x
    BEQ      @screen
    LDA      WV_MOBJ
    BEQ      @skip
    LDA      OBJ_STATUS,x
    AND      #$7E
    BNE      @skip
    LDA      OBJ_STATUS,x
    LSR      A
    BCC      @screen                    ; hidden on the screen's page (x < 8 or >= 248)
    LDA      OBJ_X,x                    ; the other page: past the right edge below 128
    BMI      @left
    CMP      WV_HIL
    BCS      @skip
    LDA      #$01
    BNE      @base
@left:
    CLC
    ADC      WV_MOBJ
    BCC      @skip
    LDA      #$FF
    BNE      @base
@screen:
    LDA      #$00
@base:
    STA      WV_BASEH
    LDA      OBJ_STATUS,x               ; out of the screen's status it waits (the game runs
    BEQ      @tint                      ; only the objects of status 0): grey with the option
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
@tint:
    STA      WV_TINT
    LDA      #$00
    RTS
@skip:
    LDA      #$01
    RTS

; A sprite's x (bank 0 $AB40, in place of CLC / ADC $02 / STA $0203,X; A its signed offset):
; the game's x, its high byte the object's plus the offset's carry; past the drawn range hidden.
wide_sx:
    STA      WV_T0
    CLC
    ADC      $02
    STA      OAM + 3,x
    LDA      WV_MOBJ
    BEQ      @done
    LDA      WV_BASEH
    ADC      #$00
    STA      WV_T1
    LDA      WV_T0
    BPL      @positive
    DEC      WV_T1
@positive:
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,x
    BEQ      @plain
    STA      WV_DIRTY
@plain:
    LDA      WV_T1
    STA      WIDE_SPRHI,x
    BEQ      @done
    STA      WV_DIRTY
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      OAM + 3,x                  ; left: x >= -(M + 7)
    CMP      WV_LOL
    BCS      @done
    BCC      @hide
@right:
    LDA      OAM + 3,x                  ; right: x < 256 + M
    CMP      WV_HIL
    BCC      @done
@hide:
    LDA      #$F4
    STA      OAM,x
@done:
    RTS

; The area's objects (bank 1 $8036): its list, sorted by x, makes an object when its x - the
; camera's is on the screen's page and at an edge (x < 4 or >= 252), or anywhere on that page
; when the area is entered ($3C). Here, with the objects' margin, the page is the wide view
; [-M, 256 + M) and the edges its own, the object made on the other page past the screen's.

; The entry's x against the camera (bank 1 $806D, in place of SEC / SBC $53 / STA $01 / LDA $00 /
; SBC $54; A the x's low byte, $00 its high): $01 its x on the screen's page; A 0 inside the
; window, negative left of it, positive past it (the game's BEQ / BMI after it kept).
wide_listx:
    SEC
    SBC      CAMERA
    STA      $01
    LDA      $00
    SBC      CAMERA_SCREEN
    STA      WV_T0                      ; (Y, the list's index, kept)
    LDA      WV_MOBJ
    BEQ      @game
    LDA      #$00
    STA      WV_XPAGE
    STA      WV_XEDGE
    LDA      WV_T0
    BEQ      @done                      ; the screen's page (no wide edge there)
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @game                      ; further: the sign as the game's
    LDA      $01                        ; left: x >= 256 - M
    CLC
    ADC      WV_MOBJ
    BCC      @left_out
    CMP      #$04                       ; x + M < 4: the wide edge
    BCS      @in
    INC      WV_XEDGE
    BNE      @in
@left_out:
    LDA      #$FF
    RTS
@right:
    LDA      $01                        ; right: x < M
    CMP      WV_MOBJ
    BCS      @right_out
    CLC
    ADC      #$04
    CMP      WV_MOBJ                    ; x + 4 >= M: the wide edge
    BCC      @in
    INC      WV_XEDGE
@in:
    INC      WV_XPAGE
    LDA      #$00
@done:
    RTS
@game:
    LDA      WV_T0
    RTS
@right_out:
    LDA      #$01
    RTS

; The edge test across (bank 1 $80A4, in place of LDA $01 / CMP #$FC / BCS / CMP #$04 / BCC, a
; BCS to $80BF after the call): C set at an edge. With the objects' margin, the wide view's
; edges, and the screen's as the game's for an entry on the screen's page: an entry the camera
; never takes past a wide edge (the area's ends) is still made where the game makes it.
wide_listedge:
    LDA      WV_MOBJ
    BEQ      @game
    LDA      WV_XPAGE
    BEQ      @game
    LDA      WV_XEDGE
    CMP      #$01
    RTS
@game:
    LDA      $01
    CMP      #$FC
    BCS      @edge
    CMP      #$04
    BCC      @edge
    CLC
    RTS
@edge:
    SEC
    RTS

; The made object's x (bank 1 $8168, in place of LDA $01 / STA $0348,X): on the other page, its
; status's page bit set.
wide_place:
    LDA      $01
    STA      OBJ_X,x
    LDA      WV_MOBJ
    BEQ      @done
    LDA      WV_XPAGE
    BEQ      @done
    LDA      OBJ_STATUS,x
    ORA      #$01
    STA      OBJ_STATUS,x
@done:
    RTS

; The loop's end (bank 0 $AC1A, in place of LDX $04 / LDY $07): the base back on the screen.
wide_draw_end:
    LDA      #$00
    STA      WV_BASEH
    STA      WV_TINT
    LDX      $04
    LDY      $07
    RTS

; Level select (the component level_select): the play's test of Select for the menu ($D332, in
; place of LDA $F5 / AND #$20; its BEQ kept: Z set, no menu). With Left or Right held ($F7)
; when Select is pressed ($F5), the previous or the next of the seven towns ($30 = 0, $50 = 0-6:
; Jova, Veros, Aljiba, Alba, Ondol, Doina, Yomi), through the game's own change of area: $51 = 0,
; $89 = $FF, $8E = 0, $2C = $0A, as a door's way out does ($D126); Select is eaten. Outside a
; town, Right goes to Jova and Left to Yomi. Select alone is the game's menu.
wide_level:
    LDA      $F5
    AND      #$20
    BEQ      @done                  ; no Select: Z set, the game's way
    LDA      $F7
    AND      #$03                   ; Right (bit 0) or Left (bit 1) held
    BNE      @warp
    LDA      #$20                   ; Select alone: the game's menu (Z clear)
    RTS
@warp:
    LSR      A                      ; carry: Right held
    LDA      $30
    BNE      @outside
    LDA      $50
    BCC      @previous
    CLC
    ADC      #$01
    CMP      #$07
    BCC      @go
    LDA      #$00
    BEQ      @go
@previous:
    SEC
    SBC      #$01
    BCS      @go
    LDA      #$06
    BNE      @go
@outside:
    LDA      #$00                   ; Right: Jova
    BCS      @go
    LDA      #$06                   ; Left: Yomi
@go:
    STA      $50
    LDA      #$00
    STA      $30
    STA      $51
    STA      $8E
    LDA      #$FF
    STA      $89
    LDA      #$0A
    STA      $2C
    LDA      #$00                   ; Z set: no menu
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Castlevania II: Simon's Quest (USA) widescreen hack pack.

Usage: python -I tools/build.py <Castlevania II - Simon's Quest (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'Castlevania II: Simon\'s Quest (USA) widescreen'
SOURCE_CRC = 0xC471E42D         # Castlevania II - Simon's Quest (USA), data without the header
MAPPERS = (1,)
PRG_BANKS = 8

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's sound (JSR $C0FB): the frame's settings; the area's load (LDA $30 /
# ASL A after $70 is set): its size kept.
HOOKS = [
    (0xC079, '20 fb c0', lambda s: jsr(s['wide_nmi'])),
    (0xD1AD, 'a5 30 0a', lambda s: jsr(s['wide_area'])),
    # The objects in the margins: the removal band across, the draw loop's start, object test
    # and end (bank 0), a sprite's x (bank 0).
    (0xE20B, 'bd 48 03 c9 40 90 c7 c9 c0 b0 c3',
     lambda s: jsr(s['wide_far']) + branch(0x90, 0xE20E, 0xE1D9)),
    ((0, 0xABC5), 'a9 00 85 15', lambda s: jsr(s['wide_draw_start'])),
    ((0, 0xAC07), 'bd c6 03', lambda s: jsr(s['wide_vis'])),
    ((0, 0xAC1A), 'a6 04 a4 07', lambda s: jsr(s['wide_draw_end'])),
    ((0, 0xAB40), '18 65 02 9d 03 02', lambda s: jsr(s['wide_sx'])),
    # The area's objects made at the wide view's edges (bank 1): the entry's x against the
    # camera, the edge test, the made object's page.
    ((1, 0x806D), '38 e5 53 85 01 a5 00 e5 54', lambda s: jsr(s['wide_listx'])),
    ((1, 0x80A4), 'a5 01 c9 fc b0 15 c9 04 90 11',
     lambda s: jsr(s['wide_listedge']) + branch(0xB0, 0x80A7, 0x80BF)),
    ((1, 0x8168), 'a5 01 9d 48 03', lambda s: jsr(s['wide_place'])),
]
# The game's code the hack's code relies on: (place, length): the sound and the frame step the
# hooks go on to, the area's load and the size's read ($D418).
CHECKS = [(0xC0FB, 0x06), (0xC453, 0x06), (0xD187, 0x26), (0xD418, 0x10),
          (0xE1C3, 0x48), ((0, 0xAB46), 0x4D), ((0, 0xABC9), 0x3E), ((0, 0xAC1E), 0x12)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the life's loss ($D356, after STA $08 at $D354, or called alone by the enemies'
    # touches, bank 1 $883C) returns at once.
    ('invincible', 'Invincible', 'Invincible', [
        (0xD356, 'a5 80', '60 ea'),
    ]),
    # Smooth scrolling: the NMI's frame step (JSR $C453).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xD2F5, 'a5 53 85 fd', lambda s: jsr(s['wide_smooth']) + bytes([NOP])),
    ]),
    # Level select (a world of towns joined by roads: a town warp, as Crystalis'): the play's
    # test of Select for the menu (LDA $F5 / AND #$20 at $D332): with Left or Right held, the
    # previous or next of the seven towns, through the game's own change of area ($2C = $0A).
    ('level_select', 'Level select (hold Left / Right, press Select: previous / next town)',
     'Sélecteur de niveau (gauche / droite maintenu, Select : ville précédente / suivante)', [
        (0xD332, 'a5 f5 29 20', lambda s: jsr(s['wide_level']) + bytes([NOP])),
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
