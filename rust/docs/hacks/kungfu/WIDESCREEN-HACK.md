# Kung Fu (Japan, USA): the widescreen hack

This document describes completely the modification of *Kung Fu (Japan, USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`kungfuwide/disasm`, its `HANDOFF.md` and
`ram.inc`; its names ENT_X `$B0` and ENT_Y `$8E` are swapped: `$8E` is the screen x, `$B0` the y).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Kung Fu (Japan, USA)*, NROM, 32 KiB PRG, 8 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `D5C64257` |
| Pack | `kungfu-widescreen.zxpk` (format 2, NTSC, NROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$82D6`; the main loop is `JMP $82D3`): OAM DMA, the VRAM strings of
  `$52` (set strings in ROM, `$8056/$80A5`), then the state machine `$51` (`$8392`; gameplay is
  state 2, `$8786`).
- The screen: the status bar (tile rows 0-8 of the left nametable, no scroll), the ceiling's waves
  and lanterns, then a sprite 0 split (`$8E22`) and the playfield, scrolled by `$65:$12` (`$65`
  bit 0 the nametable). The floors are one pattern the camera runs through in the ring of the two
  nametables (vertical mirroring, 512 pixels); the game draws nothing as it scrolls.
- The objects (`$80-$DF`, 7 slots; the player's damage is slot 6): world x `$DF:$CE`; each frame
  `$D5FE` makes their screen x `$9F:$8E` = world - scroll + 256, page `$9F` 1 being the screen.
  Only page 1 is drawn: the draw loop (`$B2C8`, by `$03C2`, the order by x) writes the sprites of
  each object into the list `$0600` (`$4B` bytes, Y / tile / attributes / X), copied with two
  other lists into the OAM (`$8A2E`, `$8A4D`, `$8A6C`, from `$4E`).
- The window (`$ACBA` for slots 4-0, `$AD4D`): an object of page 0 or 2 more than 40 pixels past
  an edge is removed (`$B243`).
- Enemies come in at the edges (`$AAB2`): 10 pixels past the screen (`$A296`: `$F6` for the right
  edge, `$0A` for the left), by the floor's timers.
- The player's damage: `$C462` with X = 6 (`$04A6`, its energy, minus `$037A`). A floor ends at
  `$8C42` (`$58,X` the floor of player `$55`, then `$88B7`, the floor's intro).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$82FD` (`JSR $8E0D`) | the scroll reset after the NMI's strings | `wide_nmi`: the frame's settings (margin up to 128, the ring), then the reset |
| `$B2CD` (`LDA $03C2,X / TAX / LDA $80,X`) | the draw loop's next object | `wide_draw`: an object of page 0 (x ≥ 224 - M) or 2 (x < M + 32) gets page 1 for its turn |
| `$B34B` (`LDX $037D`) | the loop's end of an object | `wide_drawn`: each of its sprites gets the high byte of its x (the object's page, the sprite's x as its x plus a signed offset); one past [-(M + 8), 256 + M) is hidden; its page put back |
| `$8A2E` (the whole copy) | the `$0600` list into the OAM | `wide_copy`: the same, each sprite's high byte with it (`$3100 + 4n`) |
| `$ACBA`, `$AD4D` | the window, 40 pixels past the screen | `wide_keep`: also kept within [-(M + 40), 296 + M) |
| `$AAB2` | an enemy comes in 10 pixels past the screen | `wide_spawn`: M further out with `margin_edge_spawns` |
| `$AA2B` (`LDA $80,X / BEQ / LDA $9F,X / CMP #$01`) | no new enemy while the last one made (`$0387`) is alive off page 1 | `wide_last`: over once it is in the wide view (or, gone to the reserve, once there in view) |
| `$87D5` (`JSR $ACDF`) | the AI loop | `wide_ai`: the loop, then the reserve's turns |
| `$87F2` (`JSR $B2C8`) | the draw loop | `wide_draw_all`: the loop, then the reserve's entries drawn and placed |

The margins of the background are the nametables (the extension's 128 pixels a side, what the ring
holds). The margin decoder `wide_decode/kungfu.rs` leaves the margins of the status bar's rows
(0-8) empty: the right nametable there holds blanks and leftovers.

### The spawner's wait

The spawner (`$AA28`) sends no new enemy while the last one it made is alive and off page 1: the
enemy sent in 10 pixels past the screen holds it back for about 7 frames. Sent in M further out, the
same enemy held it back M pixels longer (128: about 90 frames): measured, 4166 frames of 5700 waiting
instead of 341, fewer enemies on the floor. `wide_last` takes "come in" as "in the wide view": 287
frames of waiting at margin 128 (341 at margin 0).

### The reserve (`margin_reserve`)

The game has 4 enemy slots (`$ACD4`, slots 3-0). An enemy sent in at the wide view's edge holds its
slot while it walks the margin; measured over four played runs of 6000 frames at margin 128, 0 to
16 % fewer enemies made and the enemies on the screen down to 1.37 on average (1.57 at margin 0).
Nearly all the enemies out of the game's window are such walkers coming in (one left behind in
6000 frames).

So a walker (types 0-2: the gripper, the small one, the knife thrower) the game has just sent in
at the wide view's edge, not yet inside the game's window (40 pixels past the screen), leaves its
slot for one of 8 entries in the extension's RAM (`$3500 + 8 k + e`, 37 fields: every array the
game keeps by slot for these kinds). It still counts for the game (`$037C`, `$0380` untouched).
Each frame:

- its timers `$2B` and `$3F` are counted down, as the NMI (`$832D`) does for the slots;
- it walks by the game's own routine of its kind (`$ADDA`) in slot 3 lent: the slot's fields kept,
  the entry's put in, the routine run, the entry's kept back, the slot's put back; out of page 1
  these routines only walk (`$B1E3`, `$BDF1`);
- it is drawn by the draw loop's own body (`$B2CA` with index 0 naming slot 3 lent);
- its positions are made as `$D5FE`, `$B9D8` and `$BA0D` make the slots' in the split (`$8E22`):
  after the draw loop, where the scroll and the worlds are already those the split takes, and no
  cycle is added to the split's timing;
- once it reaches the place the game sends enemies in at (10 pixels past the screen) it is handed
  to a free slot (the game's search: slots 3-0); with none, it waits there, as the game waits to
  send one in;
- past the wide view it is removed by the game's `$B243` (its counts with it).

The reserve is emptied out of the gameplay state (`$50`, `$51` = 2): the game starts its objects
and counts again (`$037C` and `$0380` back to 0 at each life, checked). Each entry takes 16 more
scanlines of overclock (without it, five walkers at once pushed the frame past the next NMI and
moved the status bar). Measured on the same four runs at margin 128: 1.10, 1.50, 1.46, 1.60
enemies on the screen on average (margin 0: 1.17, 1.54, 1.46, 1.57; without the reserve 1.13,
1.52, 1.42, 1.37).

Not in the reserve: an enemy left behind the player (it keeps its slot, as before), and the other
kinds (the floors' other makers send them in on the screen).

### What the game keeps to the screen

In the margins the game's own code limits itself, so no option is needed for it: the player's
hits (`$C226`) and the enemies' contact (`$C34B`) take page 1 objects only; the knife throwers
throw from 46-50 pixels of the camera (`$C9D2`); the knives hit on page 1 (`$C957`). Nothing is
made ahead (every enemy comes by timer at an edge), so no enemy waits asleep in a margin
(no `margin_freeze`).

With M = 0, or the options off, every routine does what the code it replaces does: checked, 3000
frames of a floor played (kicks, deaths), RAM (the stack excepted) equal to the unpatched game's at
each of 60 frames, at margin 0 with every option off and at margin 128 with every option off.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects kept 40 pixels past the wide view and drawn in the margins |
| 1 | `invincible` | Invincible / Invincible | off | the player's damage none (`$C46F`); the timer still takes a life |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the playfield's scroll `$65:$12` reported at the NMI's end (`$8384`) |
| 4 | `level_select` | Level select (Select: next floor) / Sélecteur de niveau (Select : étage suivant) | off | Select out of the pause: the next floor through `$88B7` (the fifth followed by the first); the score shown starts again from 0 |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the enemies the game sends in at the edges (its generators, by timer) sent in at the wide view's; with `margin_enemies` |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | the walkers sent in at the wide view's edge wait in 8 entries outside the game's 4 slots until they reach the place the game sends them in at; with `margin_edge_spawns` |

Not offered for this game, with the reason:

- `<hero>_attacks_4_3`: the game's own code keeps the player's hits and the knives to page 1 objects (`$C226`, `$C957`), so the attacks never reach the margins; nothing to choose.
- `margin_freeze` and `margin_freeze_slotless`: nothing is made ahead, every enemy comes by timer at an edge, so no enemy sleeps.

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above; the game's enemies all come from its timed generators
  at the edges, so `margin_edge_spawns` is a generator push.
- Objects: the enemies of a floor come by timer at the edges (`$AAB2`), nothing is placed ahead,
  so the wider window misses none. An entry of the reserve is handed to a slot where the game
  sends its enemies in, or waits there: none is dropped short of leaving the wide view (the
  game's removal). With the reserve full (8), a walker keeps its slot. Not yet played to a
  floor's boss.
- The decoder reads no RAM.

## Appendices

### A. `src/wide.s`

```asm
; Kung Fu (Japan, USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The floors are one pattern the camera runs through in a ring of two nametables (512 pixels,
; vertical mirroring); the game only copies set strings into them. So the margins come from the
; nametables (the extension's 128 pixels a side: the ring), the margin decoder
; (wide_decode/kungfu.rs) leaving the status bar's empty.
;
; The objects ($80-$DF, 7 slots and more) keep a world x ($DF:$CE); each frame $D5FE makes their
; screen x $9F:$8E = world - scroll ($65:$12) + 256: page 1 is the screen, and only page 1 is
; drawn. Here:
;
;  * an object in a margin is drawn: page 1 for its turn of the draw loop ($B2CD-$B34B), then
;    each of its sprites ($0600 list) gets its 16-bit x (the high byte copied with the list into
;    the OAM, $8A2E), its page put back;
;  * the window objects live in ($ACBA, $AD4D: 40 pixels past the screen) is 40 pixels past the
;    wide view;
;  * an enemy coming in at the screen's edge ($AAB2: 10 pixels past it) comes in at the wide
;    view's (option margin_edge_spawns);
;  * the spawner's wait on its last enemy ($AA2B: page 1) is over once it is in the wide view;
;  * the walkers sent in at the wide view's edge wait in a reserve of 8 entries, outside the
;    game's 4 slots, until they reach the place the game sends them in at (option
;    margin_reserve).
;
; In the margins the game's own code limits itself: the player's hits ($C226) and the enemies'
; contact ($C34B) take page 1 objects only, the knife throwers throw from 46-50 pixels of the
; camera ($C9D2), the knives hit on page 1 ($C957); nothing is made ahead (every enemy comes by
; timer at an edge), so nothing waits asleep.
;
; With M = 0, or the option margin_enemies off, every routine does what the code it replaces does.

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
OPT_HI_EDGE     = $01           ; margin_edge_spawns (bit 8)
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 128           ; the nametables' ring: 512 pixels
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 32
NO_SLOWDOWN_LINES = 255
.endif

WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; margin objects live and are drawn in (0: margin_enemies off)
WV_EDGE         = EXT + $202    ; margin the enemies come in at (0: the original)
WV_ENT          = EXT + $203    ; the object being drawn
WV_START        = EXT + $204    ; its first byte in the $0600 list
WV_PAGE         = EXT + $205    ; its page ($9F) as the game had it
WV_X            = EXT + $206    ; its screen x ($8E)
WV_T0           = EXT + $207
WV_T1           = EXT + $208
WV_LOL          = EXT + $209    ; the drawn range [-(M + 8), 256 + M), signed 16-bit
WV_LOH          = EXT + $20A
WV_HIL          = EXT + $20B    ; (its high byte always 1)
WV_KLL          = EXT + $20C    ; the objects' window [-(M + 40), 296 + M), signed 16-bit
WV_KLH          = EXT + $20D
WV_KHL          = EXT + $20E
WV_KHH          = EXT + $20F
WV_HI           = EXT + $400    ; the high byte of the x of each sprite of the $0600 list

; The reserve (option margin_reserve): walkers sent in at the wide view's edge wait outside the
; game's slots until they reach the place the game sends them in at.
OPT_HI_RESERVE  = $02           ; margin_reserve (bit 9)
RES_N           = 8             ; entries
RES             = EXT + $500    ; + 8 k + e: field k of entry e (field 0, $80, nonzero: in use)
SAVE            = EXT + $640    ; + k: the lent slot's own fields
LENT            = 3             ; the slot the entries borrow for their turn
WV_IN           = EXT + $210    ; ,X (slots 0-3): been inside the game's window since made
WV_LASTRES      = EXT + $214    ; the last enemy made ($0387) is entry n - 1, not yet in view
WV_RON          = EXT + $215    ; the reserve on (the objects' margin and the option)
WV_E            = EXT + $216    ; the entry having its turn
WV_RUSED        = EXT + $217    ; entries in use
WV_S6E          = EXT + $218    ; the game's $6E and $036D kept over the entries' turns
WV_S36D         = EXT + $219
WV_DRAWN        = EXT + $21A    ; the draw loop's $037D and $03C2 kept over an entry's drawing
WV_ORDER0       = EXT + $21B

; The game.
OAM             = $0200
LIST            = $0600         ; the objects' sprites (Y, tile, attributes, X), $4B bytes
LIST_END        = $4B
OAM_AT          = $4E           ; the next OAM byte the lists are copied to
PAGE            = $9F           ; ,X: the screen page of an object (1: the screen)
SCREEN_X        = $8E           ; ,X: its x in that page
WORLD_XL        = $CE
WORLD_XH        = $DF
SCROLL          = $12           ; the playfield's scroll, $65 its page
SCROLL_HI       = $65
DRAW_SLOT       = $037D         ; the draw loop's index
DRAW_ORDER      = $03C2         ; ,X: the object drawn at that index
FLOOR           = $58           ; ,X: the floor of player X
PLAYER          = $55
PADS_EDGE       = $14           ; buttons pressed this frame ($20 Select)
PAUSED          = $0537
SCROLL_RESET    = $8E0D
PLAYFIELD_SPLIT = $8E85
SOUND           = $F831
FLOOR_START     = $88B7         ; the end of a floor's next step: the floor's intro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The NMI, its strings drawn ($82FD, in place of JSR $8E0D): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WV_M
    STA      WIDE_REQ
    LDA      #$FF                       ; the margins whole (the decoder leaves the status
    STA      WIDE_LEFT                  ; bar's empty)
    STA      WIDE_RIGHT
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    TAX                                 ; the enemies' way in: the option, with the objects
    BEQ      @edge
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_EDGE
    BEQ      @edge
    TXA
@edge:
    STA      WV_EDGE
    ; The reserve: with the enemies sent in at the wide view's edge and the option; emptied out
    ; of the gameplay state (a floor ended, a life lost: the game makes its objects again).
    TAX
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      @reserve
    TXA
@reserve:
    STA      WV_RON
    LDA      $50
    BEQ      @empty
    LDA      $51
    CMP      #$02
    BEQ      @kept
@empty:
    JSR      reserve_empty
@kept:
    ; The drawn range: [-(M + 8), 256 + M).
    LDA      WV_MOBJ
    CLC
    ADC      #$08
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      #$FF
    STA      WV_LOH
    LDA      WV_MOBJ
    STA      WV_HIL
    ; The window: [-(M + 40), 296 + M).
    LDA      WV_MOBJ
    CLC
    ADC      #40
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_KLL
    LDA      #$FF
    STA      WV_KLH
    LDA      WV_MOBJ
    CLC
    ADC      #<296
    STA      WV_KHL
    LDA      #>296
    ADC      #$00
    STA      WV_KHH
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      WV_RUSED                   ; the reserve's turns: 16 lines an entry more
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      #OVERCLOCK_LINES
    BCC      @clock
    LDA      #$FF
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SCROLL_RESET

; ---------------------------------------------------------------------------- ;
; The draw loop's next object ($B2CD, in place of LDA $03C2,X / TAX / LDA $80,X): an object in a
; margin takes page 1 for its turn. Out: X the object, A and Z its $80.
wide_draw:
    LDA      DRAW_ORDER,x
    TAX
    STX      WV_ENT
    LDA      LIST_END
    STA      WV_START
    LDA      PAGE,x
    STA      WV_PAGE
    LDA      SCREEN_X,x
    STA      WV_X
    LDA      WV_MOBJ
    BEQ      @done
    LDA      PAGE,x
    BEQ      @left
    CMP      #$02
    BNE      @done
    LDA      SCREEN_X,x                 ; page 2: drawn while x < M + 32
    SEC
    SBC      WV_MOBJ
    BCC      @in
    CMP      #$20
    BCS      @done
    BCC      @in
@left:
    LDA      SCREEN_X,x                 ; page 0: drawn while x >= 256 - M - 32
    CLC
    ADC      WV_MOBJ
    BCS      @in
    CMP      #$E0
    BCC      @done
@in:
    LDA      #$01
    STA      PAGE,x
@done:
    LDA      $80,x
    RTS

; The draw loop's end of an object ($B34B, in place of LDX $037D): each of its sprites gets the
; high byte of its x (the object's page, the sprite's x taken as its own x plus a signed offset);
; one past the drawn range is hidden; the object's page put back.
wide_drawn:
    LDX      WV_ENT
    LDA      WV_PAGE
    STA      PAGE,x
    LDA      WV_MOBJ
    BEQ      @end
    LDY      WV_START
@sprite:
    CPY      LIST_END
    BCS      @end
    ; real = (page - 1) * 256 + x + (sprite x - x), the offset signed 8-bit
    LDA      LIST + 3,y
    SEC
    SBC      WV_X
    STA      WV_T0                      ; the offset
    LDA      WV_PAGE
    SEC
    SBC      #$01
    STA      WV_T1                      ; the object's high byte
    LDA      WV_X
    CLC
    ADC      WV_T0
    PHP
    LDA      WV_T0
    BMI      @back
    PLP
    BCC      @high
    INC      WV_T1
    BCS      @high
@back:
    PLP
    BCS      @high
    DEC      WV_T1
@high:
    ; In range? [-(M + 8), 256 + M)
    LDA      LIST + 3,y
    CMP      WV_LOL
    LDA      WV_T1
    SBC      WV_LOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @hide
    LDA      LIST + 3,y
    CMP      WV_HIL
    LDA      WV_T1
    SBC      #$01
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @hide
    TYA
    LSR      A
    LSR      A
    TAX
    LDA      WV_T1
    STA      WV_HI,x
    JMP      @next
@hide:
    LDA      #$F8
    STA      LIST,y
@next:
    INY
    INY
    INY
    INY
    BNE      @sprite
@end:
    LDX      DRAW_SLOT
    RTS

; The copy of the objects' list into the OAM ($8A2E, the whole routine): as the game's, each
; sprite's high byte with it (none with margin_enemies off).
wide_copy:
    LDX      OAM_AT
    LDY      #$00
    LDA      LIST_END
    BEQ      @done
@byte:
    TYA
    AND      #$03
    BNE      @copy
    LDA      #$00
    STA      WIDE_SPRHI + 1,x
    LDA      WV_MOBJ
    BEQ      @low
    STY      WV_T0
    TYA
    LSR      A
    LSR      A
    TAY
    LDA      WV_HI,y
    LDY      WV_T0
@low:
    STA      WIDE_SPRHI,x
@copy:
    LDA      LIST,y
    STA      OAM,x
    INX
    CPX      #$FC
    BCS      @done
    INY
    CPY      LIST_END
    BNE      @byte
@done:
    STX      OAM_AT
    RTS

; ---------------------------------------------------------------------------- ;
; Whether object X leaves: C set to remove it. The game's test ($ACBA, $AD4D): page 1 kept; pages
; 0 and 2 kept with x < 40 or x >= 216 (40 pixels past an edge); 3 and more removed. Here, with
; the objects' margin, also kept within [-(M + 40), 296 + M).
wide_keep:
    LDA      PAGE,x
    CMP      #$03
    BCS      @wide
    CMP      #$01
    BEQ      @keep
    LDA      SCREEN_X,x
    CMP      #$28
    BCC      @keep
    CMP      #$D8
    BCS      @keep
@wide:
    LDA      WV_MOBJ
    BEQ      @remove
    LDA      SCREEN_X,x                 ; rel = (page - 1) * 256 + x
    CMP      WV_KLL
    LDA      PAGE,x
    SEC
    SBC      #$01
    STA      WV_T1
    LDA      SCREEN_X,x
    CMP      WV_KLL
    LDA      WV_T1
    SBC      WV_KLH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @remove
    LDA      SCREEN_X,x
    CMP      WV_KHL
    LDA      WV_T1
    SBC      WV_KHH
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @remove
@keep:
    CLC
    RTS
@remove:
    SEC
    RTS

; The first window loop ($ACBA, slots 4-0): removed through $B243.
wide_keep_list:
    JSR      wide_keep
    BCC      @next
    JMP      $B243
@next:
    JMP      $ACD0

; ---------------------------------------------------------------------------- ;
; An enemy coming in at an edge ($AAB2, in place of LDA $12 / SEC / SBC $A296,Y / STA $CE,X /
; BCS / DEC $DF,X): 10 pixels past it as the game's, M more with margin_edge_spawns. Y: 0 the
; right edge, 1 the left.
wide_spawn:
    LDA      #$00                       ; for the reserve: a new enemy, not yet in the window,
    STA      WV_IN,x                    ; and the last one made in a slot
    STA      WV_LASTRES
    LDA      SCROLL
    SEC
    SBC      $A296,y
    STA      WORLD_XL,x
    BCS      @borrow
    DEC      WORLD_XH,x
@borrow:
    LDA      WV_EDGE
    BEQ      @done
    CPY      #$00
    BNE      @left
    CLC
    ADC      WORLD_XL,x
    STA      WORLD_XL,x
    BCC      @done
    INC      WORLD_XH,x
    RTS
@left:
    LDA      WORLD_XL,x
    SEC
    SBC      WV_EDGE
    STA      WORLD_XL,x
    BCS      @done
    DEC      WORLD_XH,x
@done:
    RTS

; The spawner's wait ($AA2B, in place of LDA $80,X / BEQ / LDA $9F,X / CMP #$01, the BNE after
; it kept): no new enemy while the last one made ($0387) is alive and has not come in, page 1
; for the game. Here, with the objects' margin, come in once inside the wide view: an enemy sent
; in M further out waits the game's 10 pixels, not M more, and one kept in a margin no longer
; holds the spawner back. The last one made gone to the reserve waits the same way, until it
; is in view. Out: Z set when it has come in (or is gone).
wide_last:
    LDA      $80,x
    BNE      @alive
    LDA      WV_LASTRES
    RTS
@alive:
    LDA      PAGE,x
    CMP      #$01
    BEQ      @done
    TAY
    LDA      WV_MOBJ
    BEQ      @out
    CPY      #$00
    BEQ      @left
    CPY      #$02
    BNE      @out
    LDA      SCREEN_X,x                 ; page 2: inside while x < M
    CMP      WV_MOBJ
    BCC      @in
    BCS      @out
@left:
    LDA      SCREEN_X,x                 ; page 0: inside while x >= 256 - M
    CLC
    ADC      WV_MOBJ
    BCS      @in
@out:
    LDA      #$01                       ; Z clear
    RTS
@in:
    LDA      #$00
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (option margin_reserve). A walker (types 0-2: the gripper, the knife thrower, the
; small one) the game has just sent in at the wide view's edge, not yet inside the game's own
; window (40 pixels past the screen), leaves its slot for an entry: the slot is free for the
; game's next enemy, as it would be with the enemy sent in at the screen's edge. The entry
; still counts for the game ($037C, $0380 untouched). Each frame it walks by the game's own
; routine in slot 3 lent (its fields put in, the slot's own kept and put back), takes its
; positions as the game's $D5FE, $B9D8 and $BA0D do, is drawn by the game's draw loop, and is
; handed to a free slot where the game sends its enemies in (10 pixels past the screen); with
; no free slot, it waits there. Past the wide view it is removed by the game's $B243.

; The fields of an object the reserve keeps: (address, field).
.macro FIELDS m
    m $80, 0
    m $87, 1
    m $8E, 2
    m $9F, 3
    m $B0, 4
    m $B7, 5
    m $C0, 6
    m $C7, 7
    m $CE, 8
    m $DF, 9
    m $2B, 10
    m $3F, 11
    m $0394, 12
    m $03D0, 13
    m $03D4, 14
    m $03E4, 15
    m $03E8, 16
    m $03EC, 17
    m $03F0, 18
    m $03F4, 19
    m $0410, 20
    m $0414, 21
    m $0418, 22
    m $041C, 23
    m $045A, 24
    m $0486, 25
    m $0490, 26
    m $0498, 27
    m $04A0, 28
    m $04A8, 29
    m $04B0, 30
    m $04B8, 31
    m $04C0, 32
    m $04D5, 33
    m $04DC, 34
    m $04E3, 35
    m $04EA, 36
.endmacro
F_TIMER         = 10            ; $2B and $3F: counted down by the NMI ($832D) for the slots
F_TIMER2        = 11
F_X             = 2
F_PAGE          = 3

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

; Empty the reserve (out of the gameplay state: the game starts its objects again).
reserve_empty:
    LDA      #$00
    STA      WV_LASTRES
    STA      WV_RUSED
    LDY      #RES_N - 1
@entry:
    STA      RES,y
    DEY
    BPL      @entry
    RTS

; The AI loop ($87D5, in place of JSR $ACDF): the game's, then the reserve's turn.
wide_ai:
    JSR      $ACDF
    LDA      WV_RON
    BEQ      @run
    JSR      reserve_take
@run:
    LDA      WV_RUSED
    BEQ      @done
    JMP      reserve_run
@done:
    RTS

; Whether object X is inside the game's window (page 1, or 0 / 2 within 40 pixels of the screen,
; the test of $ACBA and $AD4D): C set when inside.
in_window:
    LDA      PAGE,x
    CMP      #$01
    BEQ      @in
    CMP      #$02
    BEQ      @right
    CMP      #$00
    BNE      @out
    LDA      SCREEN_X,x
    CMP      #$D8
    RTS                                 ; C: x >= 216
@right:
    LDA      SCREEN_X,x
    CMP      #$28
    BCS      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; Walkers just sent in at the wide view's edge, out of the game's window, go to the reserve.
reserve_take:
    LDX      #$03
@slot:
    LDA      $80,x
    LSR      A
    BCC      @next
    LDA      $87,x
    CMP      #$03
    BCS      @next
    JSR      in_window
    BCC      @out
    LDA      #$01
    STA      WV_IN,x
    BNE      @next
@out:
    LDA      WV_IN,x
    BNE      @next                      ; left behind: stays in its slot
    LDY      #RES_N - 1                 ; a free entry
@free:
    LDA      RES,y
    BEQ      @take
    DEY
    BPL      @free
    BMI      @next                      ; none: it stays in its slot
@take:
    JSR      reserve_take_fields
    INC      WV_RUSED
    CPX      $0387
    BNE      @clear
    INY
    STY      WV_LASTRES
@clear:
    JSR      $B292                      ; the slot emptied as the game's removal does, without
@next:                                  ; its counts
    DEX
    BPL      @slot
    RTS

; Each entry's turn. The game's $6E (the last walker's step) and $036D (the AI's slot) kept.
reserve_run:
    LDA      $6E
    STA      WV_S6E
    LDA      $036D
    STA      WV_S36D
    LDY      #RES_N - 1
@entry:
    STY      WV_E
    LDA      RES,y
    BEQ      @next
    LDA      WV_RON                     ; the reserve turned off: the entry removed
    BEQ      @remove
    LDX      #F_TIMER                   ; the NMI's count down of the slots' timers
    JSR      count_down
    LDX      #F_TIMER2
    JSR      count_down
    JSR      at_entry_point
    BCC      @walk
    JSR      hand_over
    JMP      @next
@walk:
    LDY      WV_E
    JSR      reserve_lend
    LDX      #LENT
    STX      $036D
    LDA      $87,x
    ASL      A
    TAY
    JSR      $ADDA                      ; the game's routine of its kind
    LDX      #LENT
    JSR      in_wide_window
    BCS      @keep
    JSR      $B243                      ; past the wide view: the game's removal, its counts
    LDY      WV_E
    JSR      reserve_restore
    JMP      @gone
@keep:
    LDY      WV_E
    JSR      reserve_back
    JMP      @next
@remove:
    JSR      reserve_lend
    LDX      #LENT
    JSR      $B243
    LDY      WV_E
    JSR      reserve_restore
@gone:
    LDY      WV_E
    LDA      #$00
    STA      RES,y
    DEC      WV_RUSED
    INY
    CPY      WV_LASTRES
    BNE      @next
    LDA      #$00
    STA      WV_LASTRES
@next:
    LDY      WV_E
    DEY
    BPL      @entry
    LDA      WV_S6E
    STA      $6E
    LDA      WV_S36D
    STA      $036D
    RTS

; Field X of entry WV_E counted down if not 0.
count_down:
    TXA
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_E
    TAX
    LDA      RES,x
    BEQ      @done
    DEC      RES,x
@done:
    RTS

; Whether entry WV_E has reached the place the game sends enemies in at (page 2 x < 10, page 0
; x >= 246, or the screen): C set. Also: the entry in the wide view, the spawner's wait over.
at_entry_point:
    LDY      WV_E
    LDA      RES + 8 * F_PAGE,y
    TAX
    LDA      RES + 8 * F_X,y
    CPX      #$01
    BEQ      @in
    CPX      #$02
    BEQ      @right
    CPX      #$00
    BNE      @out
    CMP      #$F6
    BCS      @in
    CLC
    ADC      WV_MOBJ                    ; in the wide view?
    BCS      @view
    BCC      @out
@right:
    CMP      #$0A
    BCC      @in
    CMP      WV_MOBJ
    BCS      @out
@view:
    JSR      in_view
@out:
    CLC
    RTS
@in:
    JSR      in_view
    SEC
    RTS

; Entry WV_E in the wide view: the spawner's wait on it over.
in_view:
    LDY      WV_E
    INY
    CPY      WV_LASTRES
    BNE      @done
    LDA      #$00
    STA      WV_LASTRES
@done:
    RTS

; Entry WV_E to a free slot (slots 3-0, $80 bit 0 clear: the game's search $ACD4); none: it
; waits.
hand_over:
    LDX      #$03
@slot:
    LDA      $80,x
    LSR      A
    BCC      @free
    DEX
    BPL      @slot
    RTS
@free:
    LDY      WV_E
    JSR      reserve_give_fields
    LDA      #$01
    STA      WV_IN,x
    LDA      #$00
    STA      RES,y
    DEC      WV_RUSED
    INY
    CPY      WV_LASTRES
    BNE      @done
    STX      $0387                      ; the last one made: now in that slot
    LDA      #$00
    STA      WV_LASTRES
@done:
    RTS

; Whether object X is inside the objects' window [-(M + 40), 296 + M): C set (wide_keep's test).
in_wide_window:
    JSR      wide_keep
    BCS      @out
    SEC
    RTS
@out:
    CLC
    RTS

; Each entry's positions as the game's $D5FE (screen x), $B9D8 (distance and side to the
; camera) and $BA0D (side) make them in the split ($8E22). Made after the draw loop: the scroll
; and the worlds are those the split takes (no cycles added to the split's timing).
reserve_positions:
    LDY      #RES_N - 1
@entry:
    LDA      RES,y
    BEQ      @next
    ; $D5FE: page = world high - scroll high (+ 1 without a borrow), x = world low - scroll
    LDA      RES + 8 * 9,y
    SEC
    SBC      SCROLL_HI
    STA      RES + 8 * F_PAGE,y
    LDA      RES + 8 * 8,y
    SEC
    SBC      SCROLL
    STA      RES + 8 * F_X,y
    BCC      @b9d8
    LDA      RES + 8 * F_PAGE,y
    CLC
    ADC      #$01
    STA      RES + 8 * F_PAGE,y
@b9d8:
    ; $B9D8: d = world - camera ($E5:$D4); $04E3 = high (one's complement when negative), $04DC
    ; = |d| low as the game takes it
    LDA      #$00
    STA      $00
    STA      $01
    LDA      RES + 8 * 8,y
    SEC
    SBC      $D4
    STA      RES + 8 * 34,y
    LDA      RES + 8 * 9,y
    SBC      $E5
    BPL      @plus
    DEC      $00
    JMP      @side
@plus:
    DEC      $01
@side:
    EOR      $00
    STA      RES + 8 * 35,y
    LDA      RES + 8 * 34,y
    EOR      $00
    CLC
    ADC      $01
    STA      RES + 8 * 34,y
    ; $BA0D: $04EA = carry of camera - world (high bytes, low when equal)
    LDA      $E5
    CMP      RES + 8 * 9,y
    BEQ      @low
    SEC
    SBC      RES + 8 * 9,y
    JMP      @carry
@low:
    LDA      $D4
    SEC
    SBC      RES + 8 * 8,y
@carry:
    LDA      #$00
    ADC      #$00
    STA      RES + 8 * 36,y
@next:
    DEY
    BPL      @entry
    RTS

; The draw loop ($87F2, in place of JSR $B2C8): the game's, then each entry drawn in slot 3 lent
; by the loop's own body (index 0 made to name slot 3 for its turn).
wide_draw_all:
    JSR      $B2C8
    LDA      WV_RUSED
    BEQ      @done
    LDY      #RES_N - 1
@entry:
    STY      WV_E
    LDA      RES,y
    BEQ      @next
    JSR      reserve_lend
    LDA      DRAW_SLOT
    STA      WV_DRAWN
    LDA      DRAW_ORDER
    STA      WV_ORDER0
    LDA      #LENT
    STA      DRAW_ORDER
    LDX      #$00
    JSR      $B2CA                      ; the loop's body for index 0, then its end
    LDA      WV_ORDER0
    STA      DRAW_ORDER
    LDA      WV_DRAWN
    STA      DRAW_SLOT
    LDY      WV_E
    JSR      reserve_restore
@next:
    LDY      WV_E
    DEY
    BPL      @entry
    JMP      reserve_positions
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; Invincible (the component invincible): the damage of slot 6, the player ($C46F, in place of LDA
; $04A0,X / SEC / SBC $037A), none; the enemies' as the game's.
wide_hurt:
    LDA      $04A0,x
    CPX      #$06
    BEQ      @none
    SEC
    SBC      $037A
    RTS
@none:
    LDA      $04A0,x
    SEC
    RTS

; Level select (the component level_select): the gameplay state's start ($8786, in place of LDA
; $0537 / BEQ): Select out of the pause ends the floor as the game's end of a floor does (the
; next floor, the fifth followed by the first), then the floor's intro.
wide_select:
    LDA      PAUSED
    BNE      @game
    LDA      PADS_EDGE
    AND      #$20
    BEQ      @game
    PLA
    PLA
    LDX      PLAYER
    INC      FLOOR,x
    LDA      FLOOR,x
    CMP      #$05
    BCC      @floor
    LDA      #$00
    STA      FLOOR,x
@floor:
    JMP      FLOOR_START
@game:
    LDA      PAUSED
    RTS

; Smooth scrolling (the component smooth_scroll): the NMI's end ($8384, in place of JSR $F831):
; the playfield's scroll ($65:$12, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCROLL_HI
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      SOUND

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Kung Fu (Japan, USA) widescreen hack pack.

Usage: python -I tools/build.py <Kung Fu (Japan, USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, NROM (32 KiB of PRG, no bank switching),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xD5C64257         # Kung Fu (Japan, USA), data without the iNES header
PRG_SIZE = 0x8000
PACK_START = 0x2000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA
BEQ = 0xF0
BCC = 0x90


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


def hooks(sym):
    """The widescreen's patches: (address, original bytes, new bytes)."""
    out = []

    def put(address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((address, original, new))

    # The NMI, its strings drawn (JSR $8E0D): the frame's settings.
    put(0x82FD, '20 0d 8e', jsr(sym['wide_nmi']))
    # The draw loop: an object in a margin drawn with page 1, then its sprites' high bytes.
    put(0xB2CD, 'bd c2 03 aa b5 80 f0 76',
        jsr(sym['wide_draw']) + branch(BEQ, 0xB2D0, 0xB34B))
    put(0xB34B, 'ae 7d 03', jsr(sym['wide_drawn']))
    # The copy of the objects' list into the OAM, the high bytes with it.
    put(0x8A2E, 'a6 4e a0 00 a5 4b f0 14', jmp(sym['wide_copy']))
    # The objects' window, both loops.
    put(0xACBA, 'b4 9f c0 03 b0 0d 88 f0 0d b5 8e c9 28 90 07 c9 d8 b0 03',
        jmp(sym['wide_keep_list']))
    put(0xAD4D, 'b5 9f c9 01 f0 10 b5 8e c9 28 90 0a c9 d8 b0 06',
        jsr(sym['wide_keep']) + branch(BCC, 0xAD50, 0xAD63))
    # An enemy coming in at an edge: past the wide view's.
    put(0xAAB2, 'a5 12 38 f9 96 a2 95 ce b0 02 d6 df', jsr(sym['wide_spawn']))
    # The spawner's wait on its last enemy: come in once inside the wide view (or in the
    # reserve, once there in view).
    put(0xAA2B, 'b5 80 f0 06 b5 9f c9 01', jsr(sym['wide_last']))
    # The reserve's turns: after the AI loop, after the draw loop.
    put(0x87D5, '20 df ac', jsr(sym['wide_ai']))
    put(0x87F2, '20 c8 b2', jsr(sym['wide_draw_all']))
    return out


# The game's code the hack's code relies on: (address, length). The scroll reset and the split's
# scroll the settings go on to, the removal and the window loop's next object, the copy's end
# (the lists after it), the floor's next step, the sound the smooth scrolling goes on to.
CHECKS = [(0x8E0D, 0x0E), (0x8E85, 0x16), (0xB243, 0x08), (0xACD0, 0x04), (0x8A4D, 0x04),
          (0x88B7, 0x10), (0xF831, 0x04), (0xD5FE, 0x18), (0xA296, 0x02),
          (0xACDF, 0x09), (0xADDA, 0x10), (0xB292, 0x28), (0xB2C8, 0x05), (0xB9D8, 0x35),
          (0xBA0D, 0x2D), (0xACD4, 0x0B)]

# The testing aid: the player's damage (slot 6) none.
INVINCIBLE = (0xC46F, 'bd a0 04 38 ed 7a 03')
# Level select: the gameplay state's start (LDA $0537 / BEQ).
LEVEL_SELECT = (0x8786, 'ad 37 05 f0 06')
# Smooth scrolling: the NMI's end (JSR $F831).
SMOOTH = (0x8384, '20 31 f8')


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
    result = hackpack.Pack('Kung Fu (Japan, USA) widescreen', code[:used], region='ntsc',
                           mappers=(0,))
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(address), length)
    for address, original, new in hooks(sym):
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        core.hook(*pack_place(address), original, new)

    def aid(component, label, label_fr, place, new):
        address, original = place
        original = bytes.fromhex(original)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        result.component(component).group(component, label=label, label_fr=label_fr).hook(
            *pack_place(address), original, new)

    aid('invincible', 'Invincible', 'Invincible', INVINCIBLE, jsr(sym['wide_hurt']))
    aid('level_select', 'Level select (Select: next floor)',
        'Sélecteur de niveau (Select : étage suivant)', LEVEL_SELECT,
        jsr(sym['wide_select']) + branch(BEQ, 0x8789, 0x8791))
    aid('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)',
        SMOOTH, jsr(sym['wide_smooth']))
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
    assert zlib.crc32(data[:PRG_SIZE]) == zlib.crc32(data[:PRG_SIZE]) and zlib.crc32(data) == SOURCE_CRC, \
        'not Kung Fu (Japan, USA)'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
