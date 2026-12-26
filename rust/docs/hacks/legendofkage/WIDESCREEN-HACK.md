# The Legend of Kage (USA): the widescreen hack

This document describes completely the modification of *The Legend of Kage (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

The background of the margins is the emulator's Kage margin decoder
(`zax-nes/src/wide_decode/kage.rs`). Studied from the owner's byte-identical disassembly
(`legendofkagewide/disasm`, its `HANDOFF.md` and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Legend of Kage, The (USA)*, CNROM, 32 KiB PRG, 16 KiB CHR-ROM, horizontal mirroring |
| Source data (iNES header excluded) | CRC-32 `BBED6E6E` |
| Pack | `legendofkage-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$88F9`); the main loop (`$817A`) waits for it, drawing a random
  number each pass (`$A52A`, `$0E`/`$0F`), and ends a stretch when `$D1` is set (`$81B2`: the
  next stretch, `$2C` its type: `$00` the forest, `$40` the wall, `$80` the climb, `$C0` the
  castle). Select there only waits for the button's release (`$818F`, `$81AF`).
- Horizontal mirroring: the ring holds one screen across. The forest is two nametables stacked,
  `$2000` (rows 0-23 from the map, 24-29 a ground of four columns repeated) and `$2800` above it
  (the tree tops); the game draws the column at the screen's edge from the map of the camera's
  screen (`$A1C4`, `$D49E`/`$D476` + 2 × screen, tiles `$D278`/`$D377`, attributes
  `$F8E7`/`$F8BF`). The forest has 20 screens; some screens' tree tops point into RAM (`$02C4`).
  The castle is five floors of three screens (`$A0C9`: `$E500`, attributes `$FDCE`, tiles
  `$E3EE`/`$E477`), the floor at the screen's top `$30`.
- The player's hit (`$9B58`, from the enemies' bodies, blades and shots): unless the crystal or
  the game's own invincibility protects him, he falls (`$4E` = `$80`), or, in the air, only drops.
- The ninjas: 3 slots, state `$89,X`, x `$8C,X`, y `$8F,X` (from `$E8`: out of play), facing `$95,X`.
  The x is a screen x, with no high byte. Each frame `$942B` calls their update `$AC69` slot by
  slot: the scroll's shift (`$9B16`) and, past `$F8`, the removal (`$AC89`-`$AC93`: the slot's y
  set from `$F8`); the AI (jumps, walks of 1 to 3 pixels, `$AE37`-`$AE6E`, `$B26A`-`$B3D4`), the
  tests against the player (`$53`), his sword and his shurikens (`$65`-`$6C` y, `$70`-`$77` x,
  `$ACC2`), the throws. An empty slot's update sends a ninja in (`$AF2C`-`$B047`): from a tree
  (a random x) or at an edge, x 3 facing right or `$F5` facing left (`$B039`, `$B041`). Every read
  of a ninja's x is in its update; outside it only the draw reads it (`$BF15`-`$BF4A`, the builder
  `$B99C`, which drops a sprite whose x, the ninja's plus the frame's signed offset, is from 249:
  past the right edge or wrapped from the left one, `$BA22`-`$BA27`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$890E` (`LDA #$07` / `STA $C6`) | the NMI's busy flag | `wide_nmi`: the frame's settings (margin up to 248, the ninjas' options and band, 16 more scanlines with `margin_enemies`), then the flag |
| `$942B` (`JSR $AC69`) | a ninja's update | `wide_ninja`: off, the game's. On, a ninja on the screen is updated as it is; one in a margin is updated with its x at the edge it is past (`$00` left, `$FF` right), the player's x put half a screen the other way (`$7F`, `$80`: on the same side, far) and the player's shurikens out of play (their y `$F0`), all put back after; its move (the update's x less the one it saw: its walk and the scroll's shift) is added to its x and high byte; past M + 16 pixels out it is removed (y `$F8`). A ninja sent in by the update takes the place the send gave. A ninja past the game's removal point (a margin, or from x `$F8`) first has its slot shown empty to the update (its 8 fields kept): the game's send attempt runs as it would there; if it sends, the old ninja becomes a stand-in and the slot is the new one's, else the fields are put back and the ninja's update follows |
| `$BF5A` (`LDX $01` / `LDA $83`) | the ninjas' draw's end | `wide_kstand`: each stand-in moved by its last move and drawn by the builder as the game draws a ninja (its state's picture, its facing), its high byte given; dropped past M + 16 pixels or back on the screen; then the game's two instructions |
| `$AC89` (`LDA $B7` / `CMP #$F8`) | the removal past `$F8` after the scroll's shift | `wide_far`: on, never (the update's end does it); off, the game's |
| `$B039`, `$B041` (`LDA #$03` / `#$F5`, `STA $8C,X`) | a ninja sent in at an edge | `wide_spawn_left` / `_right`: the game's x; with `margin_edge_spawns`, the wide view's edge instead (3 − M, 245 + M) |
| `$BF4A` (`JSR $B99C`) | a ninja's draw | `wide_ndraw`: the builder given the ninja's high byte, 0 again after |
| `$BA22` (`CLC` / `ADC $7B` / `CMP #$F9`; the `BCS` to the dropped sprite kept) | a sprite's x | `wide_kx`: off, the game's drop from 249. On, the sprite's high byte (the object's, plus the add's carry, less the offset's sign) at `$3100` + 4n; dropped out of the wide view only |
| `$B777` (`LDX #$3C` / `LDA #$00`) | the sprites' build | `wide_draw_start`: the high bytes of the last frame cleared (the game's other sprite writers leave them), then the game's two instructions |

The margins are the decoder's. In the forest and the castle the rows come from the maps as the
game would draw them (each row only when most of its centre shows the map); past a map's ends
nothing is drawn, the ground's rows are the nametables' up to those ends. The wall and the climb
(patterns that repeat across the screen) keep the nametables.

### The ninjas in the margins

With `margin_enemies` each ninja's x has a high byte, kept by the hack: the ninjas live in the
margins as on the screen and are removed only M + 16 pixels past the wide view's edges. While a
ninja is in a margin the game's tests see it at the screen's edge with the player half a screen
away: it walks or jumps by its own rules, turns toward the screen as the game's edge tests make
it, and cannot touch the player, his sword or his shurikens (which never leave the screen), nor
throw at him; once on the screen it is the game's again. With `margin_edge_spawns` the ninjas the
game sends in at an edge come in at the wide view's edge and walk in through the margin. The
items and the other objects (removed past 256 pixels from the camera, `$9AD1`) stay on the
original screen; with the option their sprites past an edge are drawn in the margin, not dropped.

The game sends a ninja only into an empty slot, and it empties a slot once its ninja is past the
screen's edge. A ninja kept in a margin would keep its slot, so the game would send fewer ninjas;
so each frame a ninja past the game's removal point has its slot shown empty to the game's send
attempt, which runs as in the game: when the game sends, the ninja kept in the margin goes on as a
stand-in (a picture with its last move, out of the game) and the new ninja takes the slot. The
sends are the game's, at its times.

A ninja sent in at an edge the scroll is leaving is removed before it reaches the screen, as the
game's is at the screen's edge (3 pixels past it): no ninja the game makes is lost. Checked at
M = 128 walking left then right through the forest (4000 frames): ninjas drawn in the left and
the right margins, sent in at the wide edges and walking in, removed past them, the high bytes
back to 0 once on the screen.

With M = 0 and the options off the game plays the same, with one timing difference: the main loop
draws a random number each pass while it waits for the NMI, and the hook's few cycles change how
many passes a frame has; the random sequence (the enemies' choices) differs from the first frames
on (`$0E`/`$0F`), as a console's would with another power-on timing. Every other byte follows from
it. With `margin_enemies` off or M = 0 the new hooks take the game's paths (the same tests and
stores, a few cycles more), so the same holds against the previous pack.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the ninjas' high bytes, kept until M + 16 pixels out and drawn in the margins, stand-ins when the game sends into their slot (`$942B`, `$AC89`, `$BF4A`, `$BA22`, `$B777`, `$BF5A`) |
| 1 | `invincible` | Invincible / Invincible | off | the player's hit (`$9B58`) ends at once |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll of the next picture, `$0106` bit 0 : `$0109`, reported where the NMI's play branch stores it (`$8AEE`, after the PPU's scroll is written and moved by the speed `$CD`); not reported outside play |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select in play ends the stretch as the game's own end does (`$81AF`: `$D1` = `$FF`, `$52` = 0); the next one follows |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the ninjas sent in at the screen's edges (x 3, 245) sent in at the wide view's (`$B039`, `$B041`); needs `margin_enemies` |

Not offered for this game, with the reason:

- `margin_freeze` and its tint: nothing is made ahead; a ninja sent in at the wide edge walks in awake, and in a margin it cannot touch the player nor throw at him (the game sees him half a screen away).
- `<hero>_attacks_4_3`: the sword reaches only what is next to Kage, and the game removes his shurikens at the screen's edges. Shurikens flying on would need a 16-bit x and a hit test against the ninjas of the margins, whom the game sees at the screen's edge: left to 4:3, as the original.
- `margin_reserve` and `margin_freeze_slotless`: the stand-ins (section 3) free a ninja's slot whenever the game sends into it, so the margins take no slot from the game's sends.

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: invincible kept the lives over 3000
  frames among the enemies; Select went from the forest to the wall, the climb and the castle.
- Objects: with `margin_edge_spawns` the edge sends move to the wide view's edges; a ninja sent
  in there is made as the game makes it (same slot, state and facing), only its x moved; the
  tree sends are the game's. None is lost (above): the slots past the game's removal point are
  offered to its send attempt every frame. Checked at M = 128: a stand-in drawn at x 367 in the
  right margin after the game sent the next ninja into its slot.
- The decoder reads `$2C` (the stretch), `$C2` (the screen), `$30` (the castle's floor) and
  `$2E:$56` (the camera, placed against each row's own scroll) as the game writes them. Checked
  against the nametables: walking the whole forest (77 frames compared, every row of both
  nametables equal to the decoding) and through two castle floors (tiles and palettes equal).
- Smooth scrolling: the report against the picture (`SMOOTHLOG`, `smoothan.py`, `smoothlag.py`).
  The first report, at the NMI's commit's end (`$A4CA`), was one picture late (offset +2 walking
  left at 2 pixels a frame, best lag k = -1, 1177/1177 frames): the NMI writes the PPU's scroll,
  then moves `$0109` for the next picture. Reported at that store (`$8AEE`): offset 0 on every
  moving frame, best k = +0, walking left (830/830 frames at M = 128, 927/927 at M = 0), left
  and right in turns (978/978) and jumping (1004/1004). Off, the RAM is the previous pack's at
  M = 128 and M = 0 (1800 frames traced); on, the ninjas' sends follow the idle-loop RNG
  (`$0E/$0F`) stirred by the NMI's few cycles more, as with the previous report.

### A. `src/wide.s`

```asm
; The Legend of Kage (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The game has horizontal mirroring: the ring holds one screen across. The margin decoder
; (wide_decode/kage.rs) draws the forest's horizontal stretches from the map in PRG-ROM (the
; trees and the paths, the ground's repeated rows from the nametables); the other stretches (the
; climbs, the castle) keep the nametables. The ninjas get a high byte to their x and live in the
; margins (margin_enemies, margin_edge_spawns, below); the other objects (removed past 256
; pixels from the camera, $9AD1) stay on the original screen.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_MARGIN_ENEMIES = $01        ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
OPT_HI_EDGE     = $01           ; margin_edge_spawns (bit 8)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at $3100 + 4n, taken at the next DMA
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_ON           = EXT + $201    ; the ninjas in the margins (margin_enemies and a margin)
WV_EDGE         = EXT + $202    ; the ninjas sent in at the wide view's edges
WV_BASEH        = EXT + $203    ; the drawn object's x high byte (0 but for a ninja)
WV_T0           = EXT + $204    ; a sprite's offset
WV_LO           = EXT + $205    ; the ninja's x: its low byte before its update
WV_VIEW         = EXT + $206    ; the x its update sees
WV_WAS          = EXT + $207    ; the slot was in play before its update
WV_NEW          = EXT + $208    ; the high byte a spawn in the update gave (0: the game's x)
WV_NEWLO        = EXT + $209
WV_FAR_LO       = EXT + $20A    ; M + 16: past it a ninja is removed
WV_FAR_HI       = EXT + $20B
WV_PLAYER       = EXT + $20C    ; the player's x kept over a margin ninja's update
WV_DIRTY        = EXT + $20D    ; high bytes written since the last clear
WV_HI           = EXT + $210    ; 3 slots: each ninja's x high byte (signed; 0 on the screen)
WV_SHURIKENS    = EXT + $218    ; 8: the player's shurikens' y kept over it
WV_DELTA        = EXT + $220    ; 3: each ninja's last move
WV_SAVE         = EXT + $228    ; 8: a ninja's fields kept over its slot's send attempt
WV_E            = EXT + $230    ; a stand-in's index

; The stand-ins: a ninja past the game's removal point whose slot the game sends a new ninja into
; goes on as a picture (its last state, facing and move).
SI_N            = 4
SI_USED         = EXT + $240
SI_LO           = EXT + $244
SI_HI           = EXT + $248
SI_D            = EXT + $24C
SI_Y            = EXT + $250
SI_STATE        = EXT + $254        ; $89: its picture
SI_FACE         = EXT + $258        ; $95: its attributes

.ifndef OBJECT_LINES
OBJECT_LINES    = 16            ; the time the ninjas' extra code takes
.endif

NINJA_X         = $8C           ; 3 slots
NINJA_Y         = $8F           ; from $E8: out of play
NINJA_UPDATE    = $AC69
PLAYER_X        = $53
SHURIKEN_Y      = $65           ; 8: the player's shurikens ($F0 up: none)
BUILDER         = $B99C
DRAW_X          = $7B

.ifndef MAX_MARGIN
MAX_MARGIN      = 248
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
DMA_PAGE        = $C6           ; the NMI's busy flag: the sprites' page, nonzero from the DMA on
SCREEN          = $C2           ; the screen: 0 the game
STATE           = $C9           ; 0 the game, $80 a transition, $FF the end
DYING           = $4E           ; nonzero while the player falls
ALIVE           = $46           ; bit 7: dead
FACING          = $52
STAGE_END       = $D1           ; nonzero: the main loop ends the stretch ($81B2)
SCROLL          = $0109         ; the scroll x
PPUCTRL_COPY    = $0106         ; bit 0 the nametable across
WAIT_RELEASE    = $81A5         ; the main loop's wait for Select and Start released

.segment "CODE"
.org $2000

; The NMI ($890E, in place of LDA #$07 / STA $C6): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    CLC                             ; a ninja is kept until M + 16 pixels past an edge
    ADC      #$10
    STA      WV_FAR_LO
    LDA      #$00
    ADC      #$00
    STA      WV_FAR_HI
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$00
    STA      WV_ON
    STA      WV_EDGE
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_MARGIN_ENEMIES
    BEQ      @objects_set
    STA      WV_ON
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_EDGE
    STA      WV_EDGE
@objects_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      #OVERCLOCK_LINES
    LDX      WV_ON
    BEQ      @clock
    CLC
    ADC      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    LDA      #$07
    STA      DMA_PAGE
    RTS

; Smooth scrolling (the component smooth_scroll): the store of the next scroll in the NMI's play
; branch ($8AEE, in place of STA $0109). The NMI writes the PPU's scroll first ($A4C7, from
; $A16D), then moves $0109 by the speed $CD for the next picture: the value stored here is the
; scroll of the picture the next frame shows, reported ($0106 bit 0 : $0109, whole pixels; the
; play never sets bit 0, the ring is one screen across).
wide_smooth:
    STA      SCROLL
    STA      REPORT + 1
    LDA      PPUCTRL_COPY
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    RTS                             ; ($8AF1 reloads A and the flags)

; Level select (the component level_select): the main loop's Select ($81AF, in place of JMP
; $81A5). In play (the player standing, no transition) Select ends the stretch as the game's own
; end of it does ($A039: $D1 = $FF, $52 = 0): the main loop goes on to the next one ($81B2).
wide_select:
    LDA      SCREEN
    ORA      STATE
    ORA      DYING
    BNE      @wait
    LDA      ALIVE
    BMI      @wait
    LDA      #$FF
    STA      STAGE_END
    LDA      #$00
    STA      FACING
@wait:
    JMP      WAIT_RELEASE

; The ninjas in the margins (margin_enemies). A ninja's x ($8C,X, 3 slots) is a screen x: the
; game sends one in at x 3 or $F5 and removes it once x is past $F8, after the scroll's shift
; ($AC8B). Here each ninja has a high byte (WV_HI,X, signed): it is kept until M + 16 pixels past
; an edge. Every read of its x is in its update ($AC69, called from $942B alone): a ninja in a
; margin is updated with its x put at the edge it is past ($00 left, $FF right) and the
; player's x ($53) put half a screen the other way ($7F, $80), so each of the game's tests sees
; the player on the right side and far; the player's shurikens ($65-$6C) are out of play for it
; (they never leave the screen). Its move (its walk and the scroll's shift) is then added to its
; whole x, and the player's x and shurikens put back.
;
; The update's call ($942B, in place of JSR $AC69).
wide_ninja:
    LDA      WV_ON
    BNE      @wide
    STA      WV_HI,X                ; (0)
    JMP      NINJA_UPDATE
@wide:
    LDA      #$00
    STA      WV_NEW
    STA      WV_WAS
    LDA      NINJA_Y,X
    CMP      #$E8
    BCS      @out
    INC      WV_WAS                 ; in play
    ; Past the game's removal point (a margin, or from x $F8): the game would have the slot
    ; empty, so it tries its send there first.
    LDA      WV_HI,X
    BNE      @past
    LDA      NINJA_X,X
    CMP      #$F8
    BCC      @out
@past:
    JSR      ninja_try_send
    BCC      @out
    RTS                             ; (sent: the slot is the new ninja's)
@out:
    LDA      NINJA_X,X
    STA      WV_LO
    STA      WV_VIEW
    LDY      WV_HI,X
    BEQ      @update                ; on the screen: the game's update as it is
    ; In a margin: the edge, the player away, the shurikens out.
    LDA      PLAYER_X
    STA      WV_PLAYER
    LDY      #$07
@hide:
    LDA      SHURIKEN_Y,Y
    STA      WV_SHURIKENS,Y
    LDA      #$F0
    STA      SHURIKEN_Y,Y
    DEY
    BPL      @hide
    LDA      WV_HI,X
    BMI      @view_left
    LDA      #$FF
    LDY      #$80
    BNE      @view
@view_left:
    LDA      #$00
    LDY      #$7F
@view:
    STA      WV_VIEW
    STA      NINJA_X,X
    STY      PLAYER_X
    JSR      NINJA_UPDATE
    LDA      WV_PLAYER
    STA      PLAYER_X
    LDY      #$07
@show:
    LDA      WV_SHURIKENS,Y
    STA      SHURIKEN_Y,Y
    DEY
    BPL      @show
    JMP      @after
@update:
    JSR      NINJA_UPDATE
@after:
    LDA      NINJA_Y,X
    CMP      #$E8
    BCS      @gone                  ; out of play now
    LDA      WV_WAS
    BNE      @moved
    LDA      WV_NEW                 ; made in this update: the spawn's place
    STA      WV_HI,X
    BEQ      @done
    LDA      WV_NEWLO
    STA      NINJA_X,X
@done:
    RTS
@gone:
    LDA      #$00
    STA      WV_HI,X
    RTS
@moved:
    ; The move: the x now less the x seen, added to the whole x.
    LDA      NINJA_X,X
    SEC
    SBC      WV_VIEW
    STA      WV_T0
    STA      WV_DELTA,X
    LDY      #$00
    BIT      WV_T0
    BPL      @add
    DEY                             ; (negative: $FF)
@add:
    LDA      WV_LO
    CLC
    ADC      WV_T0
    STA      NINJA_X,X
    TYA
    ADC      WV_HI,X
    STA      WV_HI,X
    ; Kept within M + 16 pixels past each edge.
    BEQ      @done
    BMI      @left
    ; right: (hi:lo) - 256 below M + 16
    SEC
    SBC      #$01
    CMP      WV_FAR_HI
    BCC      @done
    BNE      @remove
    LDA      NINJA_X,X
    CMP      WV_FAR_LO
    BCC      @done
    BCS      @remove
@left:
    ; left: -(hi:lo) at most M + 16
    LDA      #$00
    SEC
    SBC      NINJA_X,X
    STA      WV_T0
    LDA      #$00
    SBC      WV_HI,X
    CMP      WV_FAR_HI
    BCC      @done
    BNE      @remove
    LDA      WV_T0
    CMP      WV_FAR_LO
    BCC      @done
    BEQ      @done
@remove:
    LDA      #$F8                   ; out of play, as the game's removal puts it
    STA      NINJA_Y,X
    LDA      #$00
    STA      WV_HI,X
    RTS

; A ninja past the game's removal point (slot X): its slot shown empty to the game's update (its
; send attempt, as the game would make it there); sent, the ninja goes on as a stand-in and the
; new one takes the slot (carry set); not sent, its fields back (carry clear).
.macro NFIELDS m
    m $86, 0
    m $89, 1                        ; the state: its picture
    m $8C, 2                        ; x
    m $8F, 3                        ; y
    m $92, 4
    m $95, 5                        ; the facing: its attributes
    m $98, 6
    m $9B, 7
.endmacro
.macro N_KEEP addr, fld
    LDA      addr,x
    STA      WV_SAVE + fld
.endmacro
.macro N_BACK addr, fld
    LDA      WV_SAVE + fld
    STA      addr,x
.endmacro
ninja_try_send:
    NFIELDS  N_KEEP
    LDA      #$F0
    STA      NINJA_Y,X
    LDA      #$00
    STA      WV_NEW
    JSR      NINJA_UPDATE
    LDA      NINJA_Y,X
    CMP      #$E8
    BCC      @sent
    NFIELDS  N_BACK
    CLC
    RTS
@sent:
    ; The old ninja to a free stand-in (none free: gone, as in the game).
    LDY      #SI_N - 1
@find:
    LDA      SI_USED,Y
    BEQ      @found
    DEY
    BPL      @find
    BMI      @new
@found:
    LDA      #$01
    STA      SI_USED,Y
    LDA      WV_SAVE + 2
    STA      SI_LO,Y
    LDA      WV_HI,X
    STA      SI_HI,Y
    LDA      WV_DELTA,X
    STA      SI_D,Y
    LDA      WV_SAVE + 3
    STA      SI_Y,Y
    LDA      WV_SAVE + 1
    STA      SI_STATE,Y
    LDA      WV_SAVE + 5
    STA      SI_FACE,Y
@new:
    LDA      WV_NEW                 ; the new ninja's place (the send's)
    STA      WV_HI,X
    BEQ      @done
    LDA      WV_NEWLO
    STA      NINJA_X,X
@done:
    SEC
    RTS

; The ninjas' draw's end ($BF5A, in place of LDX $01; LDA $83): each stand-in moved by its last
; move and drawn as the game draws a ninja (BF1D-BF4A), its high byte given; dropped past M + 16
; pixels or back on the screen; then the game's two instructions.
wide_kstand:
    LDA      WV_ON
    BNE      @run
    LDX      #SI_N - 1              ; off: dropped
@off:
    STA      SI_USED,X
    DEX
    BPL      @off
    JMP      @go
@run:
    LDY      #SI_N - 1
@entry:
    STY      WV_E
    LDA      SI_USED,Y
    BNE      @used
    JMP      @next
@used:
    LDA      SI_D,Y
    STA      WV_T0
    LDX      #$00
    BIT      WV_T0
    BPL      @add
    DEX
@add:
    LDA      SI_LO,Y
    CLC
    ADC      WV_T0
    STA      SI_LO,Y
    TXA
    ADC      SI_HI,Y
    STA      SI_HI,Y
    BNE      @paged
    LDA      SI_LO,Y                ; on the screen's page: drawn from $F8 (where the game
    CMP      #$F8                   ; removes it), else back on the screen: gone
    BCS      @draw
    BCC      @drop
@paged:
    BMI      @left
    SEC                             ; right: (hi:lo) - 256 below M + 16
    SBC      #$01
    CMP      WV_FAR_HI
    BCC      @draw
    BNE      @drop
    LDA      SI_LO,Y
    CMP      WV_FAR_LO
    BCC      @draw
    BCS      @drop
@left:
    LDA      #$00                   ; left: -(hi:lo) at most M + 16
    SEC
    SBC      SI_LO,Y
    STA      WV_T0
    LDA      #$00
    SBC      SI_HI,Y
    CMP      WV_FAR_HI
    BCC      @draw
    BNE      @drop
    LDA      WV_T0
    CMP      WV_FAR_LO
    BCC      @draw
    BEQ      @draw
@drop:
    LDA      #$00
    STA      SI_USED,Y
    JMP      @next
@draw:
    LDA      SI_Y,Y
    STA      $7C
    LDA      SI_STATE,Y             ; its picture, as $BF1D-$BF3C
    PHA
    AND      #$E0
    JSR      $AC40
    TAY
    LDA      $C160,Y
    STA      $04
    LDA      $C161,Y
    STA      $05
    PLA
    AND      #$1F
    ASL      A
    TAY
    LDA      ($04),Y
    STA      $03
    INY
    LDA      ($04),Y
    STA      $04
    LDY      WV_E
    LDA      SI_FACE,Y
    STA      $07
    LDA      SI_LO,Y
    STA      DRAW_X
    LDA      SI_HI,Y
    STA      WV_BASEH
    LDX      $01
    JSR      BUILDER
    STX      $01
    LDA      #$00
    STA      WV_BASEH
@next:
    LDY      WV_E
    DEY
    BMI      @go
    JMP      @entry
@go:
    LDX      $01
    LDA      $83
    RTS

; The game's removal past $F8 after the scroll's shift ($AC89, in place of LDA $B7; CMP #$F8;
; its BCS follows): on, never (the update's end does it); off, the game's.
wide_far:
    LDA      WV_ON
    BNE      @kept
    LDA      $B7
    CMP      #$F8
    RTS
@kept:
    LDA      $B7
    CLC
    RTS

; The sprites' build ($B777, in place of LDX #$3C; LDA #$00): the sprites' high bytes of the
; last frame cleared, as the game's other sprite writers leave them.
wide_draw_start:
    LDA      WV_ON
    ORA      WV_DIRTY
    BEQ      @go                    ; off since a cleared frame: nothing to clear
    LDX      #$00
    TXA
@clear:
    STA      WIDE_SPRHI,X
    INX
    INX
    INX
    INX
    BNE      @clear
    LDA      WV_ON
    STA      WV_DIRTY
@go:
    LDX      #$3C
    LDA      #$00
    RTS

; The ninja sent in at an edge (margin_edge_spawns; $B03B and $B041, in place of LDA #$03 and
; LDA #$F5 / STA $8C,X): at the wide view's edge, 3 pixels in at the left (x 3 - M), 11 at the
; right (x 245 + M); off, the game's place.
wide_spawn_left:
    LDA      #$03
    STA      NINJA_X,X
    LDA      WV_EDGE
    BEQ      @kept
    LDA      #$03
    SEC
    SBC      WV_M
    STA      WV_NEWLO
    LDA      #$FF
    STA      WV_NEW
@kept:
    RTS
wide_spawn_right:
    LDA      #$F5
    STA      NINJA_X,X
    LDA      WV_EDGE
    BEQ      @kept
    LDA      #$F5
    CLC
    ADC      WV_M
    STA      WV_NEWLO
    LDA      #$01
    ADC      #$00
    STA      WV_NEW
@kept:
    RTS

; A ninja's draw ($BF4A, in place of JSR $B99C; its slot in $02): the builder given its high
; byte, then 0 again for the other objects.
wide_ndraw:
    LDY      $02
    LDA      WV_HI,Y
    STA      WV_BASEH
    JSR      BUILDER
    LDA      #$00
    STA      WV_BASEH
    RTS

; The builder's x ($BA22, in place of CLC; ADC $7B; CMP #$F9; its BCS to the dropped sprite
; follows; A = the sprite's signed offset, X its x byte in the OAM page): off, the game's drop
; of a sprite from 249 (past the right edge, or wrapped from the left one). On, the sprite's
; high byte is the object's plus the add's carry less the offset's sign, and it is dropped out
; of the wide view only.
wide_kx:
    STA      WV_T0
    CLC
    ADC      DRAW_X
    PHA
    LDA      WV_ON
    BNE      @wide
    STA      WIDE_SPRHI - 3,X       ; (0)
    PLA
    CMP      #$F9
    RTS
@wide:
    LDA      WV_BASEH
    ADC      #$00
    BIT      WV_T0
    BPL      @sign
    SEC
    SBC      #$01
@sign:
    STA      WIDE_SPRHI - 3,X
    CMP      #$00
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    PLA                             ; left: 256 - M at least
    PHA
    CLC
    ADC      WV_M
    BCS      @in
    BCC      @drop
@right:
    PLA                             ; right: below M
    PHA
    CMP      WV_M
    BCC      @in
@drop:
    PLA
    SEC
    RTS
@in:
    PLA
    CLC
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Legend of Kage (USA) widescreen hack pack.

Usage: python -I tools/build.py <Legend of Kage, The (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, CNROM (32 KiB of PRG, not bank-switched),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'The Legend of Kage (USA) widescreen'
SOURCE_CRC = 0xBBED6E6E         # Legend of Kage, The (USA), data without the iNES header
MAPPERS = (3,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's DMA page
# (LDA #$07 / STA $C6): the frame's settings.
HOOKS = [
    (0x890E, 'a9 07 85 c6', lambda s: jsr(s['wide_nmi'])),
    # The ninjas in the margins (margin_enemies and margin_edge_spawns, their bits read by the
    # code): the ninjas' update's call, the game's removal past $F8 (LDA $B7; CMP #$F8), the
    # sends at the edges (LDA #$03 / #$F5; STA $8C,X), the ninjas' draw (JSR $B99C), the
    # builder's x (CLC; ADC $7B; CMP #$F9; BCS), the sprites' build's start (LDX #$3C; LDA #$00).
    (0x942B, '20 69 ac', lambda s: jsr(s['wide_ninja'])),
    (0xAC89, 'a5 b7 c9 f8', lambda s: jsr(s['wide_far'])),
    (0xB039, 'a9 03 95 8c', lambda s: jsr(s['wide_spawn_left'])),
    (0xB041, 'a9 f5 95 8c', lambda s: jsr(s['wide_spawn_right'])),
    (0xBF4A, '20 9c b9', lambda s: jsr(s['wide_ndraw'])),
    (0xBA22, '18 65 7b c9 f9 b0 08',
     lambda s: jsr(s['wide_kx']) + branch(0xB0, 0xBA25, 0xBA31)),
    (0xB777, 'a2 3c a9 00', lambda s: jsr(s['wide_draw_start'])),
    # The ninjas' draw's end (LDX $01; LDA $83): the stand-ins drawn.
    (0xBF5A, 'a6 01 a5 83', lambda s: jsr(s['wide_kstand'])),
]
# The game's code the hack's code relies on: (address, length): the NMI's play branch that
# moves the scroll by the speed (its store hooked by the smooth scrolling; the next instruction
# reloads A), the main loop's wait for the buttons released and its end of a stretch, the ninjas'
# update and the builder, the removal's store, the dropped sprite's path.
CHECKS = [(0x8AD8, 0x16), (0x8AF1, 0x02),(0x81A5, 0x0D), (0x817A, 0x04), (0x81B2, 0x09), (0xAC69, 0x06),
          (0xB99C, 0x06), (0xAC8D, 0x08), (0xBA29, 0x0C)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the player's hit ($9B58, from the enemies, their blades and shots) ends at once.
    ('invincible', 'Invincible', 'Invincible', [
        (0x9B58, 'a5 54', '60 ea'),
    ]),
    # Level select: the main loop's Select (JMP $81A5), Select ending the stretch.
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x81AF, '4c a5 81', lambda s: jmp(s['wide_select'])),
     ]),
    # Smooth scrolling: the NMI's store of the next picture's scroll (STA $0109), after the
    # PPU's scroll is written.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x8AEE, '8d 09 01', lambda s: jsr(s['wide_smooth'])),
    ]),
]


# ---------------------------------------------------------------------------------------------
# The builder (the same for the games of 32 KiB of PRG, not bank-switched: NROM, CNROM, 87).

import os
import shutil
import subprocess
import sys
import zlib

PRG_SIZE = 0x8000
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


def offset_of(address):
    return address - 0x8000


def pack_place(address):
    offset = offset_of(address)
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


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
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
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
    built = result.build(data, PRG_SIZE)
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
