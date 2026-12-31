# City Connection (USA): the widescreen hack

This document describes completely the modification of *City Connection (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`cityconnectionwide/disasm`, its
`HANDOFF.md` and `ram.inc`; the block `$DB00`-`$DFF8` of the fixed bank, shown there as data, is
code: the bank 0 calls it).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *City Connection (USA)*, CNROM, 32 KiB PRG, 32 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `AE8666B4` |
| Pack | `cityconnection-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$838D`): OAM DMA from `$0700`, then the player, its cans, the
  enemies, the stage's end check (`$85F5`), the camera (`$9C69`), the score (sprites), the sound.
  The main loop (`$D149`) waits on the state `$63`.
- The city scrolls across the ring of two nametables (vertical mirroring, 512 pixels; scroll
  `$25:$24`, `$25` bit 0 the nametable), drawn once when the stage starts. The four highways
  (nametable rows 9, 15, 21, 27, `$9F41`) are not part of it: the stage is 4 rows of 128 cells in
  RAM (`$0300`, `$0380`, `$0400`, `$0480`, laid out by `$A160` from the stage's runs of road `$3D`
  and gap `$40`, `$D984`), and each frame the game writes the 33 cells from `$64` into the highway
  rows of the screen's columns only (`$9E95`, two highways a frame, from the column `$24 / 8`
  rounded, `$9F11`), each gap cell first given the city's tile under it (`$9FAB`, from the
  highway rows of the ring as the stage started, kept at `$0500 + 64 h` by `$9F51`). `$64` steps
  a cell every 4 pixels of scroll when the car is fast (`$9D0A`): the highways run twice as fast
  as the city. So the ring off the screen holds no highway ahead and, behind, highways left where
  they were written, at the wrong place (the owner's movie of 2026-12-26: nothing in the right
  margin); the margins' highways come from the stage (section 3).
- The objects (cars, cats, balloons, the oil cans: `$0600` page, screen positions) are moved by
  each kind's own code, by the car's speed `$2E`, and removed at the screen's edges.
  Each object is an OAM-like entry `$0600 + n` (y, flags with bit 7 in play, x), copied each frame
  to the OAM page `$0700` as its sprites (the copies add their offsets to the x). The kinds: the
  heavy enemies of the fixed bank (`$18`, `$60`, `$80`, `$98`, 6 sprites), the balloons (`$30`,
  `$38`, 2 sprites; `$B0`, 4), the cats (`$58`, `$5C`, 1), the oil (`$C0`, 4), the police car
  (`$D0`, 4); the car is `$40`, its cans `$78`/`$7C`. Each kind has one slot: it sends an object
  only when the slot is free (`LDA $0601,X` / `BMI` at `$9612`, `$970B`, `$9888`, `$9967`,
  `$9A75`, `$9AE4`, `$9B46`, `$DD29`), at a screen edge (x `$EC`/`$04`, `$EF`/`$01`, the side the car
  drives toward), and removes it once x is from `$F0` (from `$F8` for the cats), before moving
  it (`$965A`, `$97A3`, `$98DD`, `$99B3`, `$9B1B`, `$9B73`). The touches are against the car at
  x `$80` (`$969B`). The NMI swaps OAM blocks for the flicker after the frame's draw (`$86AE`,
  `$28`: `$40` swaps `$0740`-`$077F` with `$0780`-`$07BF`) and swaps them back at its start (`$8691`).
- Death: the touch tests `$969B` of a cat (`$979E`), a police car (`$98F8`) and the fixed bank's
  enemies (`$DBD9`) lead to `$951D` / `$97C7` (state `$63` 4 or 2). The stage is won when every
  road is painted (`$85F5`: `$A7`/`$A8` all set, `$63` = 8).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$83E6` (`JSR $8249`) | the NMI's frame count | `wide_nmi`: the frame's settings (margin up to 128, the ring, the objects' option, 32 more scanlines with it; off, the stand-ins dropped), then the count |
| `$83F2` (`JSR $9032`) | the player's move, before the objects' updates | `wide_pre`: the stand-ins' last OAM entries hidden; each followed object past an edge (its high byte not 0) or within 2 of an edge is shown to the game at x `$01` or `$EF`, so the game neither removes it nor finds it near the car; then the player's move |
| `$8423` (`JSR $86AE`) | the OAM's shuffle | `wide_post`: each object's move (the x now less the x shown) added to its whole x; removed past M + 16 pixels; its sprites put at their whole x (each sprite's offset kept), their high bytes kept by OAM entry and hidden out of the wide view; the stand-ins moved and drawn into free OAM entries; the shuffle; the high bytes written in the shuffled order. In a frame without the objects' updates (the car's death, the stage's end) the objects in the margins are removed and the stand-ins dropped |
| `$9612`, `$970B`, `$9888`, `$9967`, `$9A75`, `$9AE4`, `$9B46`, `$DD29` (`LDA $0601,X`; the `BMI` kept) | a kind's test of its slot before a send | `wide_slot`: an object the game would have removed by now (past an edge, or from x `$F0`, or below 2) goes on as a stand-in (its picture and last move) and its slot is freed as the game had it; then the game's load |

The margins: the city is the nametables' ring (the extension's 128 pixels a side); the four
highway rows come from the stage in RAM, through the decoder `wide_decode/cityconnection.rs` of
Zaxnes: at each margin column the cell the game would write there (a road cell as it is, painted
or not; a gap, the city's tile of that ring column, `$0500 + 64 h`), the offset between the
ring's columns and the stage's cells taken from the row's centre (the one, near `$64` against
`$24`, for which every centre column but 2 is what the game writes: RAM is read after the frame,
the game writes each highway every other frame, and a painted cell reaches the screen a frame
before or after RAM). A row whose centre matches no offset (the title, the "1 PLAYER" screen, the
frames the stage is drawn again after a death) is left to the nametables. Checked over 3000
frames of driving both ways: every highway row of play decoded.

### The heavy enemies past the left edge

The game removes a heavy enemy from x below 8 (`$DBBD`), the others past x 0. The first pass now
shows a heavy enemy past the left edge at x 8 (the others at 1, as before), and takes one below 8
as past the edge in the slot test (below 2 for the others): before, a heavy enemy shown at 1 was
removed by the game at once and never went on in the left margin.

### The oil cans (`clarice_attacks_4_3`)

On, the cans are removed at the screen's edges as in the game. Off (the default), the two cans (`$78`,
`$7C`, one sprite each) are followed as the other objects (a high byte to their x, shown at the
edge to the game, removed M + 16 pixels out), so they fly on into the margins. The game's only
targets for a can are the heavy enemies (`$DBCB`/`$DBD2`: `JSR $969D` with Y = `$78`, `$7C`); that
test now takes the whole x of both (`wide_canhit`, the game's y within 8 and x within 16), so a
can in a margin hits the enemy there, and, the objects in the margins being on, an enemy the game
is shown at an edge is no longer hit by a can near that edge. A heavy enemy past an edge goes on
as a stand-in (its slot test runs every frame); a can touching such a stand-in (same test) does
what the game does when a can hits a heavy enemy (`$DC10`: the can removed `$9505`, its sound
`$A60A` 2, 40 points `$A244`) and the stand-in goes. The car still throws only with both cans
gone (`$93FC`): a can flying in a margin delays the next throw, as a shot that flies on does in
other games.

### The objects in the margins

With `margin_enemies` (default on) each object's x has a high byte: an object past an edge goes on
in the margin as the game's own, moved by its kind's code (the scroll, its own way), until M + 16
pixels out. In the margin the car (at x `$80`) and its cans never reach it. Each kind having one
slot, an object kept there would keep the game from sending the next one; so when the game comes to
send one into that slot, the object it would already have removed becomes a stand-in: its picture
goes on with its last move, out of the game, and the game sends its object as it does. Every send
is made: 3000 frames driving at M = 128 (22 and 22 cats, 10, 10 and 10 heavy enemies, against 22,
22, 9, 10 and 9 without the option: the frames differ a little as the game's timing does). The
objects are sent at the screen's edges as in the game: sending them at the wide view's would keep
each slot taken longer than the game does and lose sends (measured: 39 of 73).

With M = 0 and the options off the hack changes nothing: 2000 frames driving and throwing, the
RAM equal to the unpatched game's at each of 40 frames (with `no_slowdown`, on by default, the lag
frames the game has go, and the runs part). With `margin_enemies` off the new hooks take the game's
paths: 3000 frames at M = 0 and at M = 128, the RAM equal to the previous pack's.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects past the edges kept with a high byte and drawn in the margins, stand-ins when the game reuses the slot (`$83F2`, `$8423`, the eight slot tests) |
| 1 | `invincible` | Invincible / Invincible | off | the three killers' touch tests skipped (`$979E`, `$98F8`, `$DBD9` jump past them) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$25:$24` reported at the NMI's end (`$8426`) |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select while driving ends the stage as painting the last road does (`$840A`) |
| 7 | `clarice_attacks_4_3` | Oil cans limited to 4:3 / Bidons d'huile limités au 4:3 | off | off: the cans followed into the margins, the heavy enemies' can test on the whole x, the stand-ins hit (`$DBCD`, `$DBD4`, `wide_post`) |

Not offered for this game, with the reason:

- `margin_freeze` and its tint: nothing is made ahead; every object is sent at the screen's edge when its kind's slot is free, so none waits in a margin (as Kung Fu's walkers).
- `margin_edge_spawns`: the game's sends are generators (each kind sends at the screen's edge on its own timers), but each kind has one slot: a send made at the wide view's edge keeps its slot while it crosses the margin and the kind's next send waits. Measured: 39 of 73 sends lost (section 3). Making the margins' sends a reserve of their own would mean running each kind's code (the chases, the jumps from road to road) outside its slot.
- `margin_reserve` and `margin_freeze_slotless`: each kind has one slot by the game's design, and the stand-ins already free it as the game would (section 3): every send is made, the margins take no slot.

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above; no `margin_edge_spawns` (it would lose sends, above).
- Margins: the highways of both margins from the stage (decoder), checked over 3000 frames of
  driving both ways; the city from the ring.
- Cans (`clarice_attacks_4_3` off): 1800 frames at M = 128, the cans flying to x 399 and -144 and
  hitting a heavy enemy at the left edge; on, none past the screen.
- Objects: the hack does not move the game's send places, and the slot tests free the slots the
  game would have freed: every object is made as in the game (counted above). Checked in play at
  M = 128: police cars and cats drawn in the right margin at their whole x, a cat's stand-in going
  on in the left margin after the game sent the next cat, nothing drawn without the option.
- The decoder reads the stage as the game writes it (`$0300`, `$0500`, `$64`, `$24`, `$25`) and
  checks every highway row against the centre.

## Appendices

### A. `src/wide.s`

```asm
; City Connection (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The city scrolls across the ring of two nametables (vertical mirroring, 512 pixels, $25:$24),
; the extension's 128 pixels a side; the four highways the game writes only on the screen's columns,
; from the stage in RAM, so Zaxnes' decoder (wide_decode/cityconnection.rs) draws them in the
; margins from that stage. The score is sprites. The objects keep 8-bit screen
; positions, moved by each kind's own code; with margin_enemies each gets a high byte and goes
; on in the margins (below).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 128           ; the nametables' ring: 512 pixels
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif
.ifndef OBJECT_LINES
OBJECT_LINES    = 32            ; the objects' two passes and the high bytes
.endif

OPT_MARGIN_ENEMIES = $01        ; margin_enemies
OPT_ATTACKS_4_3 = $80           ; clarice_attacks_4_3: the cans removed at the screen's edges
COLLIDE         = $969D         ; the game's touch test of X and Y (C clear: a touch)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at $3100 + 4n, taken at the next DMA

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_ON           = EXT + $201    ; the objects in the margins (margin_enemies and a margin)
WV_CANS         = EXT + $202    ; the cans followed too (WV_ON, clarice_attacks_4_3 off)
WV_PRE          = EXT + $203    ; the first pass ran this frame
WV_FAR          = EXT + $204    ; M + 16: further out an object is removed
WV_N            = EXT + $205    ; the object's sprites
WV_T0           = EXT + $206
WV_T2           = EXT + $207
WV_LO           = EXT + $208    ; the object's whole x being worked out
WV_T1           = EXT + $209
WV_DIRTY        = EXT + $20A    ; high bytes written since the last clear
WV_E           = EXT + $20B    ; a stand-in's index
WV_K           = EXT + $20C    ; its sprite's
WV_OP          = EXT + $20D    ; the free OAM entry search's place
WV_USEDN       = EXT + $20E    ; the OAM entries the stand-ins took last frame
WV_HI           = EXT + $210    ; 13 objects: the x's high byte (signed)
WV_ACT          = EXT + $220    ; 13: followed (in play at the last pass)
WV_VIEW         = EXT + $230    ; 13: the x the game's update saw
WV_LOS          = EXT + $240    ; 13: the x's low byte before the update
WV_DELTA        = EXT + $250    ; 13: the last update's move
WV_USED         = EXT + $260    ; 48: those OAM entries
; The cans' touch test against the heavy enemies, in whole x.
WV_CX           = EXT + $290    ; the heavy enemy
WV_CY           = EXT + $291    ; the can
WV_AL           = EXT + $292    ; the heavy enemy's whole x
WV_AH           = EXT + $293
WV_WL           = EXT + $294    ; whole_x's result
WV_WH           = EXT + $295
WV_DL           = EXT + $296    ; the distance
WV_DH           = EXT + $297
WV_LEFT_VIEW    = EXT + $298    ; the x an object past the left edge is shown at
WV_LEFT_GONE    = EXT + $299    ; below it the game removes the object
SHADOW          = EXT + $300    ; the high byte of the sprite at OAM byte n, before the shuffle

; The stand-ins: an object the game would have removed (past an edge) whose slot the game sends
; a new object into goes on as a picture, its last move each frame. Stand-in e's sprite k at
; + e + 8 * k.
SI_N            = 8
SI_USED         = EXT + $400
SI_LO           = EXT + $408
SI_HI           = EXT + $410
SI_D            = EXT + $418
SI_COUNT        = EXT + $420    ; its sprites
SI_SY           = EXT + $430    ; 6 x 8: y
SI_ST           = EXT + $460    ; tile
SI_SA           = EXT + $490    ; attributes
SI_SO           = EXT + $4C0    ; x offset from the object's x
SI_OY           = EXT + $4F0    ; the object's y
SI_KIND         = EXT + $4F8    ; the object's index (the heavy enemies 0, 5, 6, 7)

OBJ_Y           = $0600         ; the objects (OAM-like entries copied to the OAM page $0700)
OBJ_FLAGS       = $0601         ; bit 7: in play
OBJ_X           = $0603
OAM             = $0700
OAM_SHUFFLE     = $86AE         ; the OAM's blocks swapped for the flicker ($28: $40 or $80)
SHUFFLE         = $28
PLAYER_MOVE     = $9032

; The game.
SCROLL          = $24           ; the playfield's scroll, $25 bit 0 its nametable
STATE           = $63           ; bit 3: the stage won; 0 while driving
PADS            = $1D           ; bit 2 Select
PADS_BEFORE     = $1F           ; the last frame's
FRAME_COUNT     = $8249
STAGE_CHECK     = $85F5
STAGE_SOUND     = $A5CC
CAN_GONE        = $9505         ; a can removed (X the can)
SOUND           = $A60A         ; Y the sound
SCORE_ADD       = $A244         ; A the points
FRAME_END       = $85AB

.segment "CODE"
.org $2000

; The NMI's frame count ($83E6, in place of JSR $8249): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    CLC
    ADC      #$10
    STA      WV_FAR
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$00
    STA      WV_ON
    LDA      WV_M
    BEQ      @objects_off
    LDA      WIDE_OPTIONS
    AND      #OPT_MARGIN_ENEMIES
    STA      WV_ON
    BNE      @objects_set
@objects_off:
    LDX      #SI_N - 1              ; off: the stand-ins dropped
    LDA      #$00
@si_clear:
    STA      SI_USED,X
    DEX
    BPL      @si_clear
@objects_set:
    LDA      #$00
    STA      WV_CANS
    LDA      WV_ON
    BEQ      @cans_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @cans_set
    LDA      #$01
    STA      WV_CANS
@cans_set:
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
    JMP      FRAME_COUNT

; Level select (the component level_select): the NMI's check of the stage's end ($840A, in place
; of JSR $85F5). Select ends the stage as painting the last road does ($85F5's end: $63 = 8,
; $0644 = $80, its sound).
wide_stage:
    LDA      STATE
    BNE      @game
    LDA      PADS
    AND      #$04
    BEQ      @game
    LDA      PADS_BEFORE
    AND      #$04
    BNE      @game
    LDA      #$08
    STA      STATE
    LDA      #$80
    STA      $0644
    JMP      STAGE_SOUND
@game:
    JMP      STAGE_CHECK

; Smooth scrolling (the component smooth_scroll): the NMI's end ($8426, in place of JSR $85AB):
; the scroll ($25:$24, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCROLL + 1
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      FRAME_END

; The objects in the margins (margin_enemies). Each object is an OAM-like entry at $0600 + n (y,
; flags with bit 7 in play, x), moved by its kind's own code with the car's speed, made at an edge
; (x $EC/$04, $EF/$01) and removed once x is from $F0 or $F8, then copied to the OAM page $0700 as
; its sprites. Here each object followed has a high byte to its x. A first pass, before the
; updates, shows the game each object past an edge (or within 2 of 256 where the game removes
; it) at x $01 or $EF, so the game neither removes it nor finds it near the car ($80); a second
; one, before the OAM's shuffle, adds each update's move to the whole x, removes the objects M + 16
; pixels past the wide view's edges, and puts each object's sprites at their whole x with their
; high bytes; the high bytes follow the shuffle.

.macro OBJECTS m
    m $18, 0, 6                     ; the heavy enemies (the fixed bank's), 6 sprites
    m $30, 1, 2                     ; the second balloons, 2
    m $38, 2, 2
    m $58, 3, 1                     ; the cats, 1
    m $5C, 4, 1
    m $60, 5, 6
    m $80, 6, 6
    m $98, 7, 6
    m $B0, 8, 4                     ; the balloon, 4
    m $C0, 9, 4                     ; the oil, 4
    m $D0, 10, 4                    ; the police car, 4
.endmacro
; The car's cans (1 sprite each), followed with clarice_attacks_4_3 off.
.macro CANS m
    m $78, 11, 1
    m $7C, 12, 1
.endmacro
; Y the index: where the left edge is for that kind. The game removes the heavy enemies (0, 5,
; 6, 7) from x below 8 ($DBBD), shown at 8; the others go on to x 0 and are removed past it
; (from $F0), shown at 1, those below 2 taken as past.
.macro DO_PRE base, i, n
    LDX      #base
    LDY      #i
    JSR      obj_pre
.endmacro
.macro DO_POST base, i, n
    LDX      #base
    LDY      #i
    LDA      #n
    STA      WV_N
    JSR      obj_post
.endmacro
.macro DO_DROP base, i, n
    LDX      #base
    LDY      #i
    LDA      #n
    STA      WV_N
    JSR      obj_drop_margin
.endmacro

; The first pass (the player's move, $83F2, in place of JSR $9032), then the player's move.
wide_pre:
    LDA      WV_ON
    BEQ      @go
    JSR      standin_hide_old
    OBJECTS  DO_PRE
    LDA      WV_CANS
    BEQ      @cans_done
    CANS     DO_PRE
@cans_done:
    LDA      #$01
    STA      WV_PRE
@go:
    JMP      PLAYER_MOVE

; X the object, Y its index.
obj_pre:
    LDA      OBJ_FLAGS,X
    BPL      @off
    LDA      OBJ_Y,X
    CMP      #$F0
    BCS      @off
    LDA      WV_ACT,Y
    BNE      @followed
    LDA      #$01                   ; in play since a frame without the passes: followed
    STA      WV_ACT,Y
    LDA      #$00
    STA      WV_HI,Y
@followed:
    JSR      left_view
    LDA      OBJ_X,X
    STA      WV_LOS,Y
    LDA      WV_HI,Y
    BEQ      @page0
    BMI      @left
@right:
    LDA      #$EF
    BNE      @view
@left:
    LDA      WV_LEFT_VIEW
    BNE      @view
@page0:
    LDA      OBJ_X,X
    CMP      WV_LEFT_GONE           ; where the game would remove it: shown at the edge
    BCC      @left
    CMP      #$EF
    BCS      @right
@view:
    STA      WV_VIEW,Y
    STA      OBJ_X,X
    RTS
@off:
    LDA      #$00
    STA      WV_ACT,Y
    STA      WV_HI,Y
    RTS

; The second pass (the OAM's shuffle, $8423, in place of JSR $86AE): the objects' whole x and
; sprites, the shuffle, then the high bytes in the shuffled order.
wide_post:
    LDA      WV_ON
    BNE      @on
    JSR      standin_hide_old
    LDA      WV_DIRTY
    BEQ      @plain
    LDX      #$00                   ; off since: the high bytes cleared once
    TXA
    STA      WV_DIRTY
@clear:
    STA      WIDE_SPRHI,X
    INX
    INX
    INX
    INX
    BNE      @clear
@plain:
    JMP      OAM_SHUFFLE
@on:
    LDA      WV_PRE
    BEQ      @drop
    JMP      @passes
@drop:
    OBJECTS  DO_DROP                ; no first pass (the car's death, the stage's end): the
    CANS     DO_DROP
    JSR      standin_hide_old       ; objects in the margins removed, the stand-ins dropped
    LDX      #SI_N - 1
    LDA      #$00
@si_drop:
    STA      SI_USED,X
    DEX
    BPL      @si_drop
    JMP      @shuffle
@passes:
    OBJECTS  DO_POST
    LDA      WV_CANS
    BNE      @cans_post
    CANS     DO_DROP                ; not followed: one left in a margin removed
    JMP      @cans_done
@cans_post:
    CANS     DO_POST
    LDX      #$78
    LDY      #11
    JSR      can_standins
    LDX      #$7C
    LDY      #12
    JSR      can_standins
@cans_done:
    JSR      standin_run
@shuffle:
    LDA      #$00
    STA      WV_PRE
    LDA      #$01
    STA      WV_DIRTY
    JSR      OAM_SHUFFLE
    ; The high bytes: OAM bytes $40-$7F and $80-$BF swapped when the shuffle's $28 is $40.
    LDX      #$00
@write:
    TXA
    LDY      SHUFFLE
    CPY      #$40
    BNE      @same
    CPX      #$40
    BCC      @same
    CPX      #$C0
    BCS      @same
    EOR      #$C0
@same:
    TAY
    LDA      SHADOW,Y
    STA      WIDE_SPRHI,X
    INX
    INX
    INX
    INX
    BNE      @write
    RTS

; X the object, Y its index, WV_N its sprites.
obj_post:
    LDA      OBJ_FLAGS,X
    BPL      @gone
    LDA      OBJ_Y,X
    CMP      #$F0
    BCS      @gone
    LDA      WV_ACT,Y
    BNE      @moved
    ; Made in this frame's update: at the game's x.
    LDA      #$01
    STA      WV_ACT,Y
    LDA      OBJ_X,X
    STA      WV_VIEW,Y              ; (its sprites were drawn from it)
    STA      WV_LO
    LDA      #$00
    STA      WV_T1
    STA      WV_DELTA,Y
    JMP      @place
@gone:
    LDA      #$00
    STA      WV_ACT,Y
    STA      WV_HI,Y
    JMP      sprites_clear
@moved:
    LDA      OBJ_X,X                ; the move: the x now less the x seen
    SEC
    SBC      WV_VIEW,Y
    STA      WV_DELTA,Y
    JSR      signed
    LDA      WV_LOS,Y
    CLC
    ADC      WV_T0
    STA      WV_LO
    LDA      WV_HI,Y
    ADC      WV_T2
    STA      WV_T1
@place:
    ; Kept within M + 16 pixels past each edge of the screen.
    LDA      WV_T1
    BEQ      @keep
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @remove
    LDA      WV_LO                  ; left: 256 - (M + 16) at least
    CLC
    ADC      WV_FAR
    BCS      @keep
    BCC      @remove
@right:
    LDA      WV_LO
    CMP      WV_FAR
    BCC      @keep
@remove:
    LDA      #$00
    STA      WV_ACT,Y
    STA      WV_HI,Y
    JMP      obj_remove
@keep:
    LDA      WV_T1
    STA      WV_HI,Y
    LDA      WV_LO
    STA      OBJ_X,X
    ; Its sprites: each x less the x seen is its offset, put at the whole x.
@sprite:
    LDA      OAM + 3,X
    SEC
    SBC      WV_VIEW,Y
    JSR      signed
    LDA      WV_LO
    CLC
    ADC      WV_T0
    STA      OAM + 3,X
    PHA
    LDA      WV_T1
    ADC      WV_T2
    STA      SHADOW,X
    BEQ      @in
    CMP      #$01
    BEQ      @in_right
    CMP      #$FF
    BNE      @hide
    PLA                             ; left: 256 - M at least
    PHA
    CLC
    ADC      WV_M
    BCS      @in
    BCC      @hide
@in_right:
    PLA                             ; right: below M
    PHA
    CMP      WV_M
    BCC      @in
@hide:
    LDA      #$F8
    STA      OAM,X
    LDA      #$00
    STA      SHADOW,X
@in:
    PLA
    INX
    INX
    INX
    INX
    DEC      WV_N
    BNE      @sprite
    RTS

; A = an 8-bit signed difference: WV_T0 it, WV_T2 its sign ($00/$FF).
signed:
    STA      WV_T0
    LDA      #$00
    BIT      WV_T0
    BPL      @pos
    LDA      #$FF
@pos:
    STA      WV_T2
    RTS

; The object removed as the game removes them (y $F8, not in play), its sprites hidden.
obj_remove:
    LDA      #$F8
    STA      OBJ_Y,X
    LDA      #$00
    STA      OBJ_FLAGS,X
@hide:
    LDA      #$F8
    STA      OAM,X
    LDA      #$00
    STA      SHADOW,X
    INX
    INX
    INX
    INX
    DEC      WV_N
    BNE      @hide
    RTS

; The object's sprites' high bytes cleared.
sprites_clear:
    LDA      #$00
@clear:
    STA      SHADOW,X
    INX
    INX
    INX
    INX
    DEC      WV_N
    BNE      @clear
    RTS

; Without the first pass: an object in a margin removed, the others' high bytes cleared.
obj_drop_margin:
    LDA      WV_ACT,Y
    BEQ      @clear
    LDA      WV_HI,Y
    BEQ      @clear
    LDA      #$00
    STA      WV_ACT,Y
    STA      WV_HI,Y
    JMP      obj_remove
@clear:
    JMP      sprites_clear

; A kind's test of its slot before a send ($9612 cats, $970B and $9888 balloons, $9967 oil,
; $9A75, $9AE4 and $9B46 the police, $DD29 the heavy ones; in place of LDA $0601,X; the BMI that
; skips the send follows). An object the game would have removed by now (past an edge, or from
; x $F0 where the game removes it) gives the slot back as the game had it: it goes on as a
; stand-in and the slot is free for the send.
wide_slot:
    LDA      WV_ON
    BEQ      @game
    JSR      obj_find
    BMI      @game                  ; (not followed)
    LDA      WV_ACT,Y
    BEQ      @game
    LDA      WV_HI,Y
    BNE      @past
    JSR      left_view
    LDA      WV_LOS,Y
    CMP      #$F0
    BCS      @past
    CMP      WV_LEFT_GONE
    BCS      @game
@past:
    JSR      standin_take
    LDA      #$00
    STA      WV_ACT,Y
    STA      WV_HI,Y
    JSR      obj_remove
    LDX      WV_T1                  ; (the object, kept by obj_find)
@game:
    LDA      OBJ_FLAGS,X
    RTS

; X an object: Y its index ($FF and N set when not followed), WV_N its sprites, WV_T1 X.
.macro FIND base, i, n
.local next
    CPX      #base
    BNE      next
    LDY      #i
    LDA      #n
    STA      WV_N
    LDA      #$00
    RTS
next:
.endmacro
obj_find:
    STX      WV_T1
    OBJECTS  FIND
    LDY      #$FF
    RTS

; The object X (index Y, WV_N sprites) to a free stand-in, its last picture and move.
standin_take:
    STY      WV_K
    LDY      #SI_N - 1
@find:
    LDA      SI_USED,Y
    BEQ      @found
    DEY
    BPL      @find
    LDY      WV_K                   ; none free: removed as in the game
    RTS
@found:
    STY      WV_E
    LDA      #$01
    STA      SI_USED,Y
    LDA      WV_K
    STA      SI_KIND,Y
    LDA      OBJ_Y,X
    STA      SI_OY,Y
    LDA      WV_N
    STA      SI_COUNT,Y
    LDY      WV_K
    LDA      WV_LOS,Y
    STA      WV_LO
    LDA      WV_HI,Y
    STA      WV_T2
    LDA      WV_DELTA,Y
    LDY      WV_E
    STA      SI_D,Y
    LDA      WV_LO
    STA      SI_LO,Y
    LDA      WV_T2
    STA      SI_HI,Y
    ; Its sprites as the last frame drew them (the x less the object's).
    LDA      WV_N
    STA      WV_T0
@sprite:
    LDA      OAM,X
    STA      SI_SY,Y
    LDA      OAM + 1,X
    STA      SI_ST,Y
    LDA      OAM + 2,X
    STA      SI_SA,Y
    LDA      OAM + 3,X
    SEC
    SBC      WV_LO
    STA      SI_SO,Y
    TYA
    CLC
    ADC      #$08
    TAY
    INX
    INX
    INX
    INX
    DEC      WV_T0
    BNE      @sprite
    LDX      WV_T1
    LDY      WV_K
    RTS

; The OAM entries the stand-ins took last frame hidden (before the game draws again).
standin_hide_old:
    LDX      WV_USEDN
    BEQ      @done
@hide:
    LDY      WV_USED - 1,X
    LDA      #$F8
    STA      OAM,Y
    LDA      #$00
    STA      SHADOW,Y
    DEX
    BNE      @hide
    STX      WV_USEDN
@done:
    RTS

; Each stand-in moved by its last move and drawn into free OAM entries; dropped past M + 16.
standin_run:
    LDA      #$FC
    STA      WV_OP
    LDA      #$00
    STA      WV_USEDN
    LDY      #SI_N - 1
@entry:
    STY      WV_E
    LDA      SI_USED,Y
    BNE      @used
    JMP      @next
@used:
    LDA      SI_D,Y
    JSR      signed
    LDY      WV_E
    LDA      SI_LO,Y
    CLC
    ADC      WV_T0
    STA      SI_LO,Y
    STA      WV_LO
    LDA      SI_HI,Y
    ADC      WV_T2
    STA      SI_HI,Y
    STA      WV_T1
    BEQ      @on_screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      WV_LO
    CLC
    ADC      WV_FAR
    BCS      @draw
    BCC      @drop
@right:
    LDA      WV_LO
    CMP      WV_FAR
    BCC      @draw
@drop:
    LDA      #$00
    STA      SI_USED,Y
    JMP      @next
@on_screen:
    LDA      WV_LO                  ; back past the screen's own band: dropped
    CMP      #$F0
    BCS      @draw
    CMP      #$02
    BCC      @draw
    BCS      @drop
@draw:
    LDA      SI_COUNT,Y
    STA      WV_N
    TYA
    STA      WV_K                   ; the sprite's index: e + 8 k
@sprite:
    LDY      WV_K
    LDA      SI_SY,Y
    CMP      #$F0
    BCS      @sprite_next           ; (hidden in its picture)
    ; A free OAM entry, from the end of the page.
    LDX      WV_OP
@free:
    LDA      OAM,X
    CMP      #$F0
    BCS      @take
    DEX
    DEX
    DEX
    DEX
    CPX      #$18
    BCS      @free
    JMP      @next                  ; none left: the rest not drawn
@take:
    LDA      SI_SO,Y
    JSR      signed
    LDY      WV_K
    LDA      WV_LO
    CLC
    ADC      WV_T0
    STA      OAM + 3,X
    PHA
    LDA      WV_T1
    ADC      WV_T2
    STA      SHADOW,X
    BEQ      @in
    CMP      #$01
    BEQ      @in_right
    CMP      #$FF
    BNE      @out
    PLA
    PHA
    CLC
    ADC      WV_M
    BCS      @in
    BCC      @out
@in_right:
    PLA
    PHA
    CMP      WV_M
    BCC      @in
@out:
    PLA
    LDA      #$00
    STA      SHADOW,X
    JMP      @sprite_next
@in:
    PLA
    LDA      SI_SY,Y
    STA      OAM,X
    LDA      SI_ST,Y
    STA      OAM + 1,X
    LDA      SI_SA,Y
    STA      OAM + 2,X
    TXA
    LDX      WV_USEDN
    STA      WV_USED,X
    INC      WV_USEDN
    TAX
    DEX
    DEX
    DEX
    DEX
    STX      WV_OP
@sprite_next:
    LDA      WV_K
    CLC
    ADC      #$08
    STA      WV_K
    DEC      WV_N
    BEQ      @next
    JMP      @sprite
@next:
    LDY      WV_E
    DEY
    BMI      @done
    JMP      @entry
@done:
    RTS

; The heavy enemies' touch test with a can ($DBCD with Y = $78, $DBD4 with $7C; in place of
; JSR $969D): with the objects in the margins, the game's test (y within 8, x within 16) on the
; whole x of both, so that a can flying in a margin hits what is there and an enemy the game is
; shown at an edge is not hit by a can near that edge. X and Y kept; C clear: a touch.
wide_canhit:
    LDA      WV_ON
    BNE      @wide
    JMP      COLLIDE
@wide:
    LDA      OBJ_Y,Y
    SEC
    SBC      OBJ_Y,X
    BCS      @y
    EOR      #$FF
@y:
    CMP      #$08
    BCS      @done                  ; C set: no touch
    STX      WV_CX
    STY      WV_CY
    JSR      whole_x
    LDA      WV_WL
    STA      WV_AL
    LDA      WV_WH
    STA      WV_AH
    LDX      WV_CY
    JSR      whole_x
    LDX      WV_CX
    LDY      WV_CY
    LDA      WV_WL                  ; the can less the enemy, as the game's
    SEC
    SBC      WV_AL
    STA      WV_DL
    LDA      WV_WH
    SBC      WV_AH
    BPL      @abs
    EOR      #$FF
    STA      WV_DH
    LDA      WV_DL
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_DL
    LDA      WV_DH
    ADC      #$00
@abs:
    BNE      @far
    LDA      WV_DL
    CMP      #$10                   ; C set: no touch
    RTS
@far:
    SEC
@done:
    RTS

; X an object: its whole x in WV_WL/WV_WH (its x the game sees, for one not followed); Y lost.
.macro INDEX base, i, n
.local next
    CPX      #base
    BNE      next
    LDY      #i
    RTS
next:
.endmacro
obj_index:
    OBJECTS  INDEX
    CANS     INDEX
    LDY      #$FF
    RTS
whole_x:
    JSR      obj_index
    CPY      #$FF
    BEQ      @plain
    LDA      WV_ACT,Y
    BEQ      @plain
    LDA      OBJ_X,X                ; the x seen and its move since
    SEC
    SBC      WV_VIEW,Y
    JSR      signed
    LDA      WV_LOS,Y
    CLC
    ADC      WV_T0
    STA      WV_WL
    LDA      WV_HI,Y
    ADC      WV_T2
    STA      WV_WH
    RTS
@plain:
    LDA      OBJ_X,X
    STA      WV_WL
    LDA      #$00
    STA      WV_WH
    RTS

; A can (X, index Y) against the heavy enemies' stand-ins (those the game would have removed past
; an edge, going on as pictures): the game's touch test (y within 8, x within 16, whole x) and,
; on a touch, what the game does when a can hits a heavy enemy ($DC10: the can removed, its sound,
; 40 points), the stand-in gone.
can_standins:
    LDA      OBJ_FLAGS,X
    BPL      @none
    STX      WV_CX
    STY      WV_CY
    LDA      OBJ_X,X
    STA      WV_AL
    LDA      #$00
    STA      WV_AH
    LDA      WV_ACT,Y
    BEQ      @look
    LDA      WV_HI,Y
    STA      WV_AH
@look:
    LDY      #SI_N - 1
@entry:
    LDA      SI_USED,Y
    BEQ      @next
    LDA      SI_KIND,Y
    BEQ      @heavy
    CMP      #$05
    BCC      @next
    CMP      #$08
    BCS      @next
@heavy:
    LDA      OBJ_Y,X
    SEC
    SBC      SI_OY,Y
    BCS      @y
    EOR      #$FF
@y:
    CMP      #$08
    BCS      @next
    LDA      WV_AL
    SEC
    SBC      SI_LO,Y
    STA      WV_DL
    LDA      WV_AH
    SBC      SI_HI,Y
    BPL      @abs
    EOR      #$FF
    STA      WV_DH
    LDA      WV_DL
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_DL
    LDA      WV_DH
    ADC      #$00
@abs:
    BNE      @next
    LDA      WV_DL
    CMP      #$10
    BCC      @touch
@next:
    DEY
    BPL      @entry
@none:
    RTS
@touch:
    LDA      #$00
    STA      SI_USED,Y
    LDY      WV_CY
    STA      WV_ACT,Y
    STA      WV_HI,Y
    STA      SHADOW,X
    LDA      #$F8
    STA      OAM,X
    JSR      CAN_GONE
    LDY      #$02
    JSR      SOUND
    LDA      #$04
    JMP      SCORE_ADD

; Y an object's index: where the left edge is for that kind (WV_LEFT_VIEW, WV_LEFT_GONE). X, Y kept.
left_view:
    LDA      #$01
    STA      WV_LEFT_VIEW
    LDA      #$02
    CPY      #$00
    BEQ      @heavy
    CPY      #$05
    BCC      @set
    CPY      #$08
    BCS      @set
@heavy:
    LDA      #$08
    STA      WV_LEFT_VIEW
@set:
    STA      WV_LEFT_GONE
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the City Connection (USA) widescreen hack pack.

Usage: python -I tools/build.py <City Connection (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, CNROM (32 KiB of PRG, not bank-switched),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'City Connection (USA) widescreen'
SOURCE_CRC = 0xAE8666B4         # City Connection (USA), data without the iNES header
MAPPERS = (3,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's frame count
# (JSR $8249): the frame's settings.
HOOKS = [
    (0x83E6, '20 49 82', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code): the first pass
    # before the objects' updates (the player's move, JSR $9032), the second before the OAM's
    # shuffle (JSR $86AE), each kind's test of its slot before a send (LDA $0601,X; the BMI
    # kept): the cats, the balloons, the oil, the police, the heavy ones.
    (0x83F2, '20 32 90', lambda s: jsr(s['wide_pre'])),
    (0x8423, '20 ae 86', lambda s: jsr(s['wide_post'])),
] + [(a, 'bd 01 06', lambda s: jsr(s['wide_slot']))
     for a in (0x9612, 0x970B, 0x9888, 0x9967, 0x9A75, 0x9AE4, 0x9B46, 0xDD29)] + [
    # The heavy enemies' touch tests with the two cans (JSR $969D, Y = $78 then $7C): on the
    # whole x of both (the cans followed into the margins with clarice_attacks_4_3 off).
    (a, '20 9d 96', lambda s: jsr(s['wide_canhit'])) for a in (0xDBCD, 0xDBD4)]
# The game's code the hack's code relies on: (address, length): the frame count, the stage's
# end check and its end, the frame's end, the touch test of X and Y, what a can's hit of a heavy
# enemy does (the can removed, its sound, the points; $DC10).
CHECKS = [(0x8249, 0x08), (0x85F5, 0x10), (0x862E, 0x0C), (0x85AB, 0x08), (0x969D, 0x1D),
          (0x9505, 0x0B), (0xA60A, 0x0F), (0xA244, 0x08), (0xDC10, 0x1B)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the touches of the three killers (a cat $979E, a police car $98F8, the fixed
    # bank's enemies $DBD9) skipped.
    ('invincible', 'Invincible', 'Invincible', [
        (0x979E, '20 9b 96 90 24', '4c a3 97'),
        (0x98F8, '20 9b 96 b0 11', '4c 0e 99'),
        (0xDBD9, '20 9b 96 b0 1e', '4c fc db'),
    ]),
    # Level select: the stage's end check (JSR $85F5), Select ending the stage.
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x840A, '20 f5 85', lambda s: jsr(s['wide_stage'])),
     ]),
    # Smooth scrolling: the NMI's end (JSR $85AB).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x8426, '20 ab 85', lambda s: jsr(s['wide_smooth'])),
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
