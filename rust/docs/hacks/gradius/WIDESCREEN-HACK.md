# Gradius (USA): the widescreen hack

This document describes completely the modification of *Gradius (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every hook
after checking the bytes it replaces.

The background of the margins is the emulator's Gradius margin decoder
(`zax-nes/src/wide_decode/gradius.rs`, with `history.rs`). Studied from the owner's
byte-identical disassembly (`gradiuswide/disasm`, its `HANDOFF.md` and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Gradius (USA)*, CNROM, 32 KiB PRG, 32 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `350D835E` |
| Pack | `gradius-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$8070`, skipped while `$04` says the last one has not ended); the
  main loop is `JMP $8067`. The state `$00` 5 is the gameplay (`$9650`), its sub-state `$1B`:
  `$8x` flying, bit 4 the next stage (`$96CF`: `$19` + 1, the stage's start), set by the stage's
  end after its boss (`$9926`, `$1B` = `$90`).
- A stage scrolls right by itself (`$98EE`: `$3D` += `$80`, the camera `$3F:$3E`) across the ring
  of two nametables (vertical mirroring; the stars are background tiles). The game draws each
  column about 144 pixels past the screen's right edge, a few tiles a frame (measured: the columns
  written land 376 to 450 pixels right of the screen's left edge). The status bar is nametable
  rows 27-29, after a sprite 0 split (`$8BC3`).
- A touch that kills (`$C1B8` an object, `$C247` an enemy's shot, `$C28C` an option's, `$C2B5`
  the terrain) first spends the shield `$46`, else goes to `$C1D6` (the player's death).
- The objects are 32 (tables by object: `$0120` the picture, `$0180` the attributes, `$0320` y,
  `$0360` x; the disassembly's names swap x and y: the draw `$8B10`/`$8AAC` puts `$0320 + n` in
  the sprites' y). The enemies are objects 12 to 21 (10 slots, 21 tables at `$0100`-`$04E0` + 12
  + slot, and two by slot, `$0460` and `$0496`, as `$A527` clears them); `$030C` is the handler
  (0: free). Their x is a screen x with a fraction (`$038C`), no high byte. The sends (`$A2C0`)
  take a free slot and place the enemy at a screen x from the stage's list when the camera
  reaches it. Each frame `$ADAB` runs each slot's handler (`$ADE5`, about 48 of them); most end
  at `$AEDD`: half a pixel left with the scroll, and below 8 the enemy is removed (`$AEF8`). The
  shots' hits on the enemies are tested in the shots' update (`$BFE2`, `$C000`), the enemies'
  fire in `$BBB7` (skipped while `$5D` is set).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$80A1` (`JSR $ED02`) | the NMI's music | `wide_nmi`: the frame's settings (margin up to 120, the enemies' option in flight; out of flight the reserve emptied; 16 more scanlines and 8 per entry with `margin_enemies`), then the music |
| `$AEF1` (`LDA $036C,X` / `CMP #$08`; its `BCS` kept) | the common end's removal below 8 | `wide_gtail`: off, the game's. On, an enemy below 8 goes to a free reserve entry (its 23 fields) and the game's removal then frees its slot; over an entry's run nothing is removed; reserve full: the game's removal |
| `$ADB3` (`LDX #$09` / `STX $A8`) | the enemies' update | `wide_greserve`: each entry run first by its own handler in a lent slot (9, its own fields kept and put back), its x seen as 0 once past the edge, the player's x `$80`, `$5D` set (no fire); its move (the x now less the x seen) added to its x and high byte; dropped past M + 16 pixels or when its handler frees it, given back to a free slot if it comes back past x 8; then the game's two instructions |
| `$8B10` (`LDA #$3E` / `STA $9F`) | the sprites' build | `wide_gdraw_start`: the high bytes of the last frame cleared, then the game's two instructions |
| `$8B8D` (`LDA $19` / `CMP #$04`) | the objects' draw's end | `wide_gdraw`: each entry drawn by the game's builder (picture, attributes, y and x, its high byte), then the game's two instructions |
| `$8AE6` (`CLC` / `LDA ($A0),Y` / `BMI` / `ADC $9A` / `BCS`; the `BCS` to the dropped sprite kept) | a sprite's x | `wide_gx`: off, the game's (a positive offset past 255 drops the sprite, a negative one wraps). On, the sprite's high byte at `$3100` + 4n (the object's, plus the carry, less the offset's sign); dropped out of the wide view only |

The margins are the decoder's: the right one from the nametables (the columns ahead), the left one
from what the screen showed (`history.rs`: each frame the screen's tiles recorded by world column
and nametable row, the stage `$19` the record's key). The status bar's margins are empty, and
outside the gameplay state the nametables are shown as they are. 120 pixels: the right margin ends
before the columns the game is still writing.

### The enemies in the left margin

With `margin_enemies` (default on) an enemy that leaves the screen's left edge goes on in the left
margin: the ground turrets and hatches scroll away with the terrain, the flyers go on by their own
handlers, until M + 16 pixels past the edge. They wait in a reserve of 8 entries, out of the game's
10 slots, so the game's sends find the slots they always found: with the option the game plays the
same (3000 frames flying and firing at M = 120, the RAM equal to the run without it but the draw's
own bytes, `$9E`, `$9F` and the sprites). In the margin an enemy cannot touch the player, be hit by
his shots (tested on the game's slots only) or fire; it is the game's again if it comes back on the
screen. Reserve full, the game removes the enemy as it does. The right margin shows no enemy before
the game sends it: the stage scrolls half a pixel a frame, so sending the enemies M pixels early
would put each one some 4 seconds ahead of its formation and of the terrain's; the game's timing is
kept. Objects partly past an edge have their sprites there drawn in the margin, not dropped.

With M = 0 and the options off the hack changes nothing: 2000 frames flying and firing, the RAM
equal to the unpatched game's at each of 40 frames; with `margin_enemies` off the new hooks take the
game's paths: 3000 frames at M = 0 and at M = 120, the RAM equal to the previous pack's.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the enemies leaving the left edge go on in the left margin (the reserve, `$AEF1`, `$ADB3`), drawn with their high bytes (`$8B10`, `$8B8D`, `$8AE6`) |
| 1 | `invincible` | Invincible / Invincible | off | each killing touch goes on as when the shield takes it, the shield kept (`$C1BF`, `$C24B`, `$C290`, `$C2C1`) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the camera `$3F:$3E` and its fraction `$3D` of the last NMI reported at the NMI's last step (`$80B0`): the camera held there is the next frame's, reported as it is it was one picture early |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select while flying sets `$1B` bit 4 (`$96A5`): the next stage, as after a boss |

Not offered for this game, with the reason:

- `margin_freeze` and its tint: nothing is made ahead (the right margin shows no enemy before the game sends it, section 3), so nothing sleeps.
- `<hero>_attacks_4_3`: the margins' enemies are in the left margin only, behind the ship, which fires right; the right margin holds none to hit. Nothing to choose.
- `margin_edge_spawns`: the enemies come from the stage's list at the game's times; sending them M pixels early would put them some 4 seconds ahead of their formation (section 3).
- `margin_reserve` and `margin_freeze_slotless`: the reserve of 8 is part of `margin_enemies` and never takes a game slot (section 3): the left margin's enemies live outside the game's slots.

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above.
- Objects: the hack does not move the game's spawn tests, and the reserve takes no slot of the
  game's: every enemy the game makes is still made (the RAM equal with and without the option).
  Checked at M = 120: the ceiling turrets of stage 1 drawn in the left margin after leaving the
  screen, three entries at once, dropped past 136 pixels.
- The decoder reads `$00` (the state), `$19` (the stage, the record's key), `$3F:$3E` (the camera,
  placed against each row's own scroll) as the game writes them; checked in play: the left margin
  shows the terrain that scrolled off the screen, the right one the terrain coming, through stage 1
  and into stage 2.

## Appendices

### A. `src/wide.s`

```asm
; Gradius (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A stage scrolls right by itself ($98EE, half a pixel a frame) across the ring of two
; nametables; the game draws each column some 144 pixels past the screen's right edge. The
; margin decoder (wide_decode/gradius.rs) draws the right margin from the nametables and the left
; one from what the screen showed; the margin asked for is 120 pixels, which the columns ahead
; always cover. The enemies leaving the screen's left edge go on in the left margin through a
; reserve out of the game's slots (margin_enemies, below).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 120           ; the columns ahead: 144 pixels past the screen's edge
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif
.ifndef OBJECT_LINES
OBJECT_LINES    = 16            ; the sprites' high bytes
ENTRY_LINES     = 8             ; each reserve entry's run
.endif

OPT_MARGIN_ENEMIES = $01        ; margin_enemies
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at $3100 + 4n, taken at the next DMA

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_ON           = EXT + $201    ; the enemies in the left margin (margin_enemies and a margin)
WV_BASEH        = EXT + $202    ; the drawn object's x high byte (0 but for a reserve entry)
WV_T0           = EXT + $203
WV_LENDING      = EXT + $204    ; nonzero over a reserve entry's run
WV_ENTRY        = EXT + $205    ; the entry run
WV_VIEW         = EXT + $206    ; the x its run sees
WV_LO           = EXT + $207    ; its x before the run
WV_PX           = EXT + $208    ; the player's x kept over the run
WV_FIRE         = EXT + $209    ; $5D kept over it
WV_COUNT        = EXT + $20A    ; the entries in use
WV_DIRTY        = EXT + $20B    ; high bytes written since the last clear
WV_FAR          = EXT + $20C    ; M + 16: an entry further out is dropped

; The reserve: enemies that left the screen's left edge, out of the game's 10 slots. Entry e's
; field f at RES + 8 * f + e.
RES_N           = 8
RES             = EXT + $400
RES_HI          = EXT + $4C0    ; the entry's x high byte (0 or $FF)
RES_USED        = EXT + $4C8
SAVE            = EXT + $4D0    ; the lent slot's own fields over a run (23)
LENT            = 9             ; the slot a reserve entry runs in

; The game's enemies (10 slots; the disassembly's x and y names are swapped: the draw puts
; $0320+n in the sprites' y and $0360+n in their x).
STATE           = $030C         ; 0: free
ENEMY_X         = $036C
PLAYER_X        = $0360
FIRE_BLOCK      = $5D           ; nonzero: no enemy fire
SLOT            = $A8           ; the enemy the handlers run for
ENEMY_UPDATE    = $ADE5
BUILD           = $8AAC         ; an object's sprites: A its picture, $99 y, $9A x, $9E attributes

; The game.
CAMERA_FRAC     = $3D           ; the camera's fraction (256ths), $3E:$3F the camera
CAMERA          = $3E
SUBSTATE        = $1B           ; the gameplay's: $8x flying, bit 4 the next stage
PRESSED         = $05           ; the buttons pressed this frame ($20 Select)
MUSIC           = $ED02
NMI_END         = $8641

.segment "CODE"
.org $2000

; The NMI's music ($80A1, in place of JSR $ED02): the settings of the frame.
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
    ; The enemies in the margins: margin_enemies, a margin, in flight ($1B = $8x).
    LDA      #$00
    STA      WV_ON
    LDA      WV_M
    BEQ      @objects_off
    LDA      SUBSTATE
    AND      #$F0
    CMP      #$80
    BNE      @objects_off
    LDA      WIDE_OPTIONS
    AND      #OPT_MARGIN_ENEMIES
    STA      WV_ON
    BNE      @objects_set
@objects_off:
    LDX      #RES_N - 1             ; off or out of flight: the reserve emptied
    LDA      #$00
@empty:
    STA      RES_USED,X
    DEX
    BPL      @empty
    STA      WV_COUNT
@objects_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      WV_ON
    BEQ      @plain
    LDA      #OVERCLOCK_LINES + OBJECT_LINES
    LDX      WV_COUNT
    BEQ      @clock
@lines:
    CLC
    ADC      #ENTRY_LINES
    DEX
    BNE      @lines
    BEQ      @clock
@plain:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      MUSIC

; Smooth scrolling (the component smooth_scroll): the NMI's last step ($80B0, in place of JSR
; $8641). The camera ($3F:$3E, its fraction $3D) the game holds there is the next frame's: the
; picture that frame shows is drawn with the scroll of the one before. So the camera kept from
; the last NMI is reported, and this one kept (reported as it is, it was one picture early).
WV_SMX          = EXT + $2F0    ; the camera kept from the last NMI: x low, high, fraction
WV_SMH          = EXT + $2F1
WV_SMF          = EXT + $2F2
WV_SMOK         = EXT + $2F3    ; non-zero: kept
wide_smooth:
    LDA      WV_SMOK
    BEQ      @keep
    LDA      WV_SMX
    STA      REPORT + 1
    LDA      WV_SMH
    STA      REPORT + 2
    LDA      WV_SMF
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
@keep:
    LDA      CAMERA
    STA      WV_SMX
    LDA      CAMERA + 1
    STA      WV_SMH
    LDA      CAMERA_FRAC
    STA      WV_SMF
    LDA      #$01
    STA      WV_SMOK
    JMP      NMI_END

; Level select (the component level_select): the gameplay state's test of the next stage ($96A5,
; in place of LDA #$10 / AND $1B). Select while flying ($1B = $8x) sets $1B bit 4, as the
; stage's end after its boss does ($9926: $1B = $90): the next stage, its start ($96CF).
wide_select:
    LDA      PRESSED
    AND      #$20
    BEQ      @game
    LDA      SUBSTATE
    AND      #$F0
    CMP      #$80
    BNE      @game
    LDA      SUBSTATE
    ORA      #$10
    STA      SUBSTATE
@game:
    LDA      #$10
    AND      SUBSTATE
    RTS

; The enemies in the left margin (margin_enemies). An enemy's x ($036C + n, 10 slots) is a screen
; x; the handlers' common end ($AEDD) moves it half a pixel left with the scroll and removes it
; once x is below 8. Here an enemy leaving there goes to the reserve (its 23 fields, out of the
; game's slots, so no send waits for a slot); each frame each entry is run by its own handler in
; a lent slot (9), its x seen as 0 once past the edge, the player's x far right and the enemies'
; fire blocked, its move then added to its x and high byte; it is dropped M + 16 pixels past the
; edge, or when its handler ends it, and given back to a free slot if it comes back on the screen.

.macro FIELDS m
    m $010C, 0
    m $012C, 1                      ; the picture
    m $014C, 2
    m $016C, 3
    m $018C, 4                      ; the attributes
    m $030C, 5                      ; the handler (0: free)
    m $032C, 6                      ; y
    m $034C, 7
    m $036C, 8                      ; x
    m $038C, 9                      ; x's fraction
    m $03AC, 10
    m $03BC, 11
    m $03EC, 12
    m $040C, 13
    m $042C, 14
    m $044C, 15
    m $046C, 16
    m $048C, 17
    m $04AC, 18
    m $04CC, 19
    m $04EC, 20
    m $0460, 21                     ; (the two tables by slot, not by object: $A527)
    m $0496, 22
.endmacro
F_PICTURE       = 1
F_ATTR          = 4
F_STATE         = 5
F_Y             = 6
F_X             = 8

.macro F_TAKE addr, fld         ; slot X -> entry Y
    LDA      addr,x
    STA      RES + 8 * fld,y
.endmacro
.macro F_GIVE addr, fld         ; entry Y -> slot X
    LDA      RES + 8 * fld,y
    STA      addr,x
.endmacro
.macro F_LEND addr, fld         ; the lent slot's own kept, entry Y put in
    LDA      addr + LENT
    STA      SAVE + fld
    LDA      RES + 8 * fld,y
    STA      addr + LENT
.endmacro
.macro F_BACK addr, fld         ; entry Y kept back, the lent slot's own put back
    LDA      addr + LENT
    STA      RES + 8 * fld,y
    LDA      SAVE + fld
    STA      addr + LENT
.endmacro
.macro F_REST addr, fld         ; the lent slot's own put back
    LDA      SAVE + fld
    STA      addr + LENT
.endmacro

reserve_take_fields:
    FIELDS   F_TAKE
    RTS
reserve_give_fields:
    FIELDS   F_GIVE
    RTS
reserve_lend:
    FIELDS   F_LEND
    RTS
reserve_back:
    FIELDS   F_BACK
    RTS
reserve_restore:
    FIELDS   F_REST
    RTS

; The common end's removal ($AEF1, in place of LDA $036C,X; CMP #$08; its BCS to the end
; follows: carry set kept). Off: the game's. On, an enemy below 8 goes to a free entry (the
; game's removal then frees its slot); over an entry's run nothing is removed (the run's end
; decides); with the reserve full the game's removal.
wide_gtail:
    LDA      ENEMY_X,X
    CMP      #$08
    BCS      @rts
    LDY      WV_LENDING
    BNE      @kept
    LDY      WV_ON
    BEQ      @removed
    LDY      #RES_N - 1
@find:
    LDA      RES_USED,Y
    BEQ      @found
    DEY
    BPL      @find
@removed:
    CLC
@rts:
    RTS
@found:
    JSR      reserve_take_fields
    LDA      #$01
    STA      RES_USED,Y
    LDA      #$00
    STA      RES_HI,Y
    CLC                             ; the game's removal frees the slot
    RTS
@kept:
    SEC
    RTS

; The enemies' update ($ADB3, in place of LDX #$09 / STX $A8): the reserve's entries run first,
; then the game's slots.
wide_greserve:
    LDA      WV_ON
    BNE      @run
    JMP      @game
@run:
    LDA      #$00
    STA      WV_COUNT
    LDY      #RES_N - 1
@entry:
    STY      WV_ENTRY
    LDA      RES_USED,Y
    BNE      @used
    JMP      @next
@used:
    INC      WV_COUNT
    JSR      reserve_lend
    LDY      WV_ENTRY
    LDA      ENEMY_X + LENT
    STA      WV_LO
    LDA      RES_HI,Y
    BEQ      @seen                  ; still on the screen's page: its x
    LDA      #$00                   ; past the left edge: at it
    STA      ENEMY_X + LENT
@seen:
    LDA      ENEMY_X + LENT
    STA      WV_VIEW
    LDA      PLAYER_X
    STA      WV_PX
    LDA      #$80                   ; the player to the right, far
    STA      PLAYER_X
    LDA      FIRE_BLOCK
    STA      WV_FIRE
    LDA      #$01
    STA      FIRE_BLOCK
    STA      WV_LENDING
    LDA      SLOT
    PHA
    LDX      #LENT
    STX      SLOT
    JSR      ENEMY_UPDATE
    PLA
    STA      SLOT
    LDA      #$00
    STA      WV_LENDING
    LDA      WV_PX
    STA      PLAYER_X
    LDA      WV_FIRE
    STA      FIRE_BLOCK
    LDY      WV_ENTRY
    LDA      STATE + LENT
    BEQ      @drop                  ; its handler ended it
    ; The move: the x now less the x seen, added to the whole x.
    LDA      ENEMY_X + LENT
    SEC
    SBC      WV_VIEW
    STA      WV_T0
    LDX      #$00
    BIT      WV_T0
    BPL      @add
    DEX
@add:
    LDA      WV_LO
    CLC
    ADC      WV_T0
    STA      ENEMY_X + LENT
    TXA
    ADC      RES_HI,Y
    STA      RES_HI,Y
    BEQ      @on_page
    CMP      #$FF
    BNE      @drop                  ; (far right or left: out)
    LDA      #$00                   ; left: -x at most M + 16
    SEC
    SBC      ENEMY_X + LENT
    CMP      WV_FAR
    BCS      @drop
    BCC      @keep
@on_page:
    LDA      ENEMY_X + LENT
    CMP      #$08
    BCC      @keep                  ; still at the edge
    ; Back on the screen: to a free slot, else kept.
    LDX      #LENT - 1
@slot:
    LDA      STATE,X
    BEQ      @back
    DEX
    BPL      @slot
@keep:
    JSR      reserve_back
    JMP      @next
@back:
    ; The entry, its x now in the lent slot, kept back and given to slot X.
    JSR      reserve_back
    LDY      WV_ENTRY
    JSR      reserve_give_fields
@drop:
    JSR      reserve_restore
    LDY      WV_ENTRY
    LDA      #$00
    STA      RES_USED,Y
@next:
    LDY      WV_ENTRY
    DEY
    BMI      @game
    JMP      @entry
@game:
    LDX      #$09
    STX      SLOT
    RTS

; The sprites' build ($8B10, in place of LDA #$3E / STA $9F): the high bytes of the last frame
; cleared (the game's other sprite writers leave them), then the game's two instructions.
wide_gdraw_start:
    LDA      WV_ON
    ORA      WV_DIRTY
    BEQ      @go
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
    LDA      #$3E
    STA      $9F
    RTS

; The objects' draw's end ($8B8D, in place of LDA $19 / CMP #$04): the reserve's entries drawn
; by the game's builder, each with its high byte, then the game's two instructions.
wide_gdraw:
    LDA      WV_ON
    BEQ      @go
    LDY      #RES_N - 1
@entry:
    LDA      RES_USED,Y
    BEQ      @next
    LDA      RES + 8 * F_PICTURE,Y
    BEQ      @next
    STY      WV_ENTRY
    LDA      RES + 8 * F_Y,Y
    STA      $99
    LDA      RES + 8 * F_X,Y
    STA      $9A
    LDA      RES + 8 * F_ATTR,Y
    STA      $9E
    LDA      RES_HI,Y
    STA      WV_BASEH
    LDA      RES + 8 * F_PICTURE,Y
    JSR      BUILD
    LDA      #$00
    STA      WV_BASEH
    LDY      WV_ENTRY
@next:
    DEY
    BPL      @entry
@go:
    LDA      $19
    CMP      #$04
    RTS

; The builder's x ($8AE6, in place of CLC; LDA ($A0),Y; BMI; ADC $9A; BCS; the BCS to the
; dropped sprite follows; X the sprite's place in the OAM page). Off: the game's (a positive
; offset past 255 drops the sprite, a negative one wraps). On: the sprite's high byte, the
; object's plus the add's carry less the offset's sign, at $3100 + 4n; out of the wide view the
; sprite is dropped.
wide_gx:
    LDA      ($A0),Y
    STA      WV_T0
    CLC
    ADC      $9A
    PHA
    LDA      WV_ON
    BNE      @wide
    STA      WIDE_SPRHI,X           ; (0)
    PLA
    BIT      WV_T0
    BPL      @rts                   ; (the add's carry: dropped)
    CLC
@rts:
    RTS
@wide:
    LDA      WV_BASEH
    ADC      #$00
    BIT      WV_T0
    BPL      @sign
    SEC
    SBC      #$01
@sign:
    STA      WIDE_SPRHI,X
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
"""Builds the Gradius (USA) widescreen hack pack.

Usage: python -I tools/build.py <Gradius (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, CNROM (32 KiB of PRG, not bank-switched),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'Gradius (USA) widescreen'
SOURCE_CRC = 0x350D835E         # Gradius (USA), data without the iNES header
MAPPERS = (3,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's music
# (JSR $ED02): the frame's settings.
HOOKS = [
    (0x80A1, '20 02 ed', lambda s: jsr(s['wide_nmi'])),
    # The enemies in the left margin (margin_enemies, its bit read by the code): the handlers'
    # common end's removal below 8 (LDA $036C,X; CMP #$08; BCS), the enemies' update's start
    # (LDX #$09; STX $A8), the sprites' build's start (LDA #$3E; STA $9F), the objects' draw's
    # end (LDA $19; CMP #$04), the builder's x (CLC; LDA ($A0),Y; BMI; ADC $9A; BCS).
    (0xAEF1, 'bd 6c 03 c9 08 b0 11',
     lambda s: jsr(s['wide_gtail']) + branch(0xB0, 0xAEF4, 0xAF09)),
    (0xADB3, 'a2 09 86 a8', lambda s: jsr(s['wide_greserve'])),
    (0x8B10, 'a9 3e 85 9f', lambda s: jsr(s['wide_gdraw_start'])),
    (0x8B8D, 'a5 19 c9 04', lambda s: jsr(s['wide_gdraw'])),
    (0x8AE6, '18 b1 a0 30 18 65 9a b0 0c',
     lambda s: jsr(s['wide_gx']) + branch(0xB0, 0x8AE9, 0x8AFB)),
]
# The game's code the hack's code relies on: (address, length): the music and the NMI's end the
# hooks go on to, the stage's end test after the level select, the stage ends' table, the
# common end's removal, the enemies' loop and update, the builder and its stores.
CHECKS = [(0xED02, 0x06), (0x8641, 0x06), (0x96A9, 0x06), (0x96CF, 0x1D), (0xAEF8, 0x11),
          (0xADB7, 0x0A), (0xADE5, 0x06), (0x8AAC, 0x3A), (0x8B91, 0x02)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: each touch that kills (an object $C1BF, an enemy's shot $C24B, an option's
    # $C290, the terrain $C2C1) goes on as when the shield takes it, the shield kept.
    ('invincible', 'Invincible', 'Invincible', [
        (0xC1BF, 'f0 15', 'f0 0c'),
        (0xC24B, '4c d6 c1', '4c 50 c2'),
        (0xC290, '4c d6 c1', '4c 95 c2'),
        (0xC2C1, '4c d6 c1', '4c c4 c2'),
    ]),
    # Level select: the gameplay state's test of the next stage (LDA #$10 / AND $1B).
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x96A5, 'a9 10 25 1b', lambda s: jsr(s['wide_select'])),
     ]),
    # Smooth scrolling: the NMI's last step (JSR $8641).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x80B0, '20 41 86', lambda s: jsr(s['wide_smooth'])),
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
