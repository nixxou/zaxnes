# Life Force (USA): the widescreen hack

This document describes completely the modification of *Life Force (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `lifeforcewide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used).

Every option of the Options window that applies to the game is offered (section 4). What is not
here, and why, is in section 3, "Not here, for this game".

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Life Force (USA)*, UNROM, 128 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `C4BC85A2` |
| Pack | `lf-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Other builds | *Life Force (USA) (Rev 1)* `4061D767` (`lf-widescreen-rev1.zxpk`, NTSC); *Life Force (Europe) (Virtual Console)* `D1DF88C6` (`lf-widescreen-europe-vc.zxpk`, PAL); *Life Force (Europe)* `7002FE8D` (`lf-widescreen-europe.zxpk`, PAL) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`, the hack's RAM at `$3200`-`$36FF`), the reset vector and hooks in the fixed bank (`$C000`, listed in `tools/build.py`, each checked); nothing in the game's free space |

## 2. The game

- UNROM: 8 banks of 16 KiB, the last fixed at `$C000`; the engine is all in it, the stages' data
  in the others (`$30` the stage, 0-5; the odd ones vertical, `$40` non-zero).
- The game runs in its NMI (`$E76B`): sprites, PPU, the rendering's set-up (`JSR $E8A3` at
  `$E7A4`), the stage's code, the objects, sound, and last `JSR $F54A` (`$E7C5`). The main loop
  (`$E761`) stirs the random number `$2D` (`$2D + $1A`) at each turn: it is the game's idle loop.
- A horizontal stage scrolls right by itself: the camera `$44:$43`, its fraction `$42`, the whole
  pixels of this frame `$41`, across two nametables side by side. A vertical stage scrolls up:
  `$FC = $EF - $43` in the screen `$44`; it is one nametable wide (the other holds the score bar).
  The state `$18` is 5 in play.
- **The enemies**: 17 slots (X 0-16): `$0384` state (0 free), `$0352` x (8 bits: the screen),
  `$0331` y, `$0310` picture, `$0373` attributes, `$03FB` kind, `$03C8` the kind a generator makes,
  `$0483` the list's byte (bit 7: a generator's enemy), `$01B8` its generator, `$043F`/`$0494`/
  `$03EA`/`$04A5` a generator's counts (gone, killed, total, done `$88`).
- **The list** (`$DE88`, from the NMI's `JMP` at `$E68F`): by stage a table of pages (`$C2AD`), a
  page per screen (`$44`), one entry read per frame from `$4D`: its column, its kind (top two bits:
  the count less one), then the y and list byte of each enemy; they are placed at x `$F0`. A list
  byte with bit 7 makes a generator (kind 3), which places its enemies at x `$F0` at its pace
  (`$DCDA`) and counts a failed placement (`$DCF2`).
- **The enemy loop** (`$D4A4`): each slot's handler (`$D578`, called at `$D4C3`), then its tests:
  the touch of the ship (`$D159`), the shots (`$D219`), the missiles (`$D2C0`). The common moves
  (`$D824`-`$D8AC`) remove an enemy whose x falls under 8 (`$D7A8`, which may leave a capsule).
- **The sprites** (`$F676`): an object table of 33 (`$0300` picture, `$0363` attributes, `$0321` y,
  `$0342` x); the enemies are objects `$10`-`$20`, the ship's shots 4-11. Each object is built by
  `$F6F0`; the rest of the page is filled at `$F6DC`.
- The ship dies only at `$C3E5` (an enemy's touch `$D1B1`, the terrain's at `$C3E2`); `$84,X` is
  the invincibility after a new ship. The pause is `$24` (Start); a stage's end `$4E`.

## 3. The hack

- **The margins** (A1) are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/lifeforce.rs`), Gradius's design: the right margin is the
  columns the game has drawn ahead in the nametables, the left one what the screen showed of the
  stage (`wide_decode/history.rs`, by world column and nametable row, emptied at a new stage).
  Outside play (`$18` not 5: the title, the intros) the margins are empty. The game draws its
  columns ahead by a stage's need: about 144 pixels in stage 1, 48-84 in stage 3; a margin wider
  than what is drawn shows the backdrop beyond (a decoder of the stage's map, `$C295`/`$E292`,
  would be needed for more: not done).
- **The reset**: the reset vector (`$FFFC`) points to `wide_boot`, which does the game's `CLD` and
  `SEI`, asks for a margin of 248 (the extension gives the host's when it is less) and jumps to the
  game's wait for the PPU (`$E70C`); the wait ends on the same cycle as the original.
- **The margin used**, `OM`, is the host's margin (at most 240), rounded down to 8, when
  `margin_enemies` is on and the game is in play; 0 otherwise. With `OM` = 0 every hook does the
  game's own work and nothing more.
- **The enemies in the margins** (A2, `margin_enemies`): each slot keeps a 9-bit x in the hack's
  RAM (`WV_HI`); the game still sees an 8-bit x. A slot right of the screen is run seen at x `$F0`
  (`SEEN_R`), left of it at `$18` (`SEEN_L`), and its move is added to its own x; the handler's
  removal under x 8 is held (`$D850`, `$D86E`, `$D8A7`) and the hack removes an enemy only past the
  band [-`OM`-16, 256+`OM`+16). The sprite builder draws each enemy at its own x (`$F71F`, `$F74A`,
  `$F7B5`, `$F7F1`) with the extension's high x byte (`WIDE_SPRHI`).
- **The list read ahead**: the hack reads the list itself (`$E68F`): its pointer kept, an entry
  whose column is at most `OM` ahead of the screen is made at once in the right margin (x 240 plus
  the distance), the others when the game would make them (at `$F0`). The game's own read order is
  kept: one entry per frame, the same pages, the same list bytes (a jump of the camera, a new
  stage or a camera going back starts the read again from the game's place).
- **Attacks in 4:3** (A3, `vic_attacks_4_3`, on): an enemy in a margin does not touch the ship nor
  take its shots (`$D4C9`); off, the shots fly on into the right margin (`$CA0A`, `$CA2A`, their
  own high x `WV_SHI`) and hit the enemies there (`$D225`, `$D4D8`), the enemies' touch applies.
- **Asleep in the margins** (A4, `margin_freeze`, on): an enemy made in the right margin waits
  there, scrolled with the stage (x less `$41` each frame), and wakes when it reaches the screen's
  edge (x 240): from there it runs as the game's; its generator's enemies wait with it.
- **Grey when asleep** (A5, `margin_freeze_tint`, on): an asleep enemy's sprites carry the
  extension's tint flag (`WIDE_SPRHI`+1).
- **Asleep take no slot** (A6, `margin_freeze_slotless`, on): an asleep enemy is kept as a record
  (24 records, `$3500`-`$36FF`: x, kind, y, list byte, picture) and drawn from it (`$F6CF`),
  without a slot; it gets its slot when it wakes.
- **Spawns at the edge** (A8, `margin_edge_spawns`, on): a generator on screen places its enemies
  at the margin's edge (x 240+`OM`) instead of the screen's (`$DCDA`); at most 3 at a time
  (`EDGE_MAX`) and only with 4 slots free (`EDGE_FREE`), else at the game's place.
- **Reserve** (A9, `margin_reserve`, on): an enemy made in a margin needs 3 free slots
  (`RESERVE_KEEP`); the game's own spawns may take a margin enemy's slot (`$DF18`): an enemy ahead
  goes back to a record, one behind is removed as gone past the band. The screen's enemies always
  get their slot.
- **No slowdown** (A11, `no_slowdown`, on): the NMI's call at `$E7A4` (`JSR $E8A3`) becomes
  `JSR wide_clock`: overclock 255 first. Off, with margin enemies, the hack asks 48 more scanlines
  (the time its own work takes, measured: section 5) so the game lags as the original.
- **Smooth scrolling** (A11, `smooth_scroll`, off): the NMI's last call (`$E7C5`, `JSR $F54A`),
  the frame's logic done: the camera reported, x and its fraction in a horizontal stage, y
  (`$EF - ($44 * 240 + $43)`, fraction `-$42`) in a vertical one.
- **Invincible** (A7, `invincible`, off), bytes only: an enemy's touch passed as in the game's own
  invincibility after a new ship (`$D1A9`: `LDA $84,X` made `LDA #$01`), the terrain's touch
  passed (`$C3E2`: its `BNE` to the death made a `BNE` to the next `RTS`).
- **Level select** (A10, `level_select`, off): the pause's frame (`$FD9C`, `JSR $CE1C`): Select
  during the pause ends the stage (`$4E`), the pause lifted; the game goes on to the next stage.

Not here, for this game:
- the vertical stages' margins (A1): the stage is one nametable wide, walls at both sides; the
  other nametable holds the score bar: nothing of the stage lies beside. The margins stay empty
  there; the enemies still go on sideways into them (A2).
- the enemies' missiles stay in 4:3: they follow the terrain through its collision map, which is
  the screen's only.
- the Japanese *Salamander* (VRC3, mapper 73): another engine build, its code differs everywhere;
  the four USA and European builds are done (A12).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies live in the margins, the list read ahead |
| `invincible` | 1 | off | enemies and walls harmless |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | pause, then Select: next stage |
| `margin_freeze` | 5 | on | an enemy made in the right margin waits until it reaches the screen |
| `margin_freeze_tint` | 6 | on | asleep enemies drawn grey |
| `vic_attacks_4_3` | 7 | on | enemies in the margins harmless and out of reach |
| `margin_edge_spawns` | 8 | on | generators place their enemies at the margin's edge |
| `margin_reserve` | 9 | on | margin enemies leave slots free for the screen |
| `margin_freeze_slotless` | 10 | on | asleep enemies take no slot |

Zaxnes idles the game in its main loop (`$E761`-`$E76A`). With a margin of 0, or every option off,
the game is the original (section 5).

## 5. Checks

All in Zaxnes' headless probe (`probes/zz_new.rs`), from savestates of the stages 1, 3, 5
(horizontal) and 2 (vertical), M = 128 unless said.

- **The list** (`DEDA`/`DE88` counts, 2600 frames): the list's spawns the same as the original's in
  stages 1, 3, 5 (20, 23, 31), at the same frames, a few up to 4 frames earlier (an entry made
  ahead moves its first frame); with every margin spawn made asleep, the same. Generators' sends:
  60 = 60, 40 = 40; stage 5 30 made, 0 failed (the original 25 and 5 failed). Vertical stage: the
  game's own read, counts equal.
- **Margin enemies, asleep, grey, slotless, reserve, edge**: the pictures in the margins at M =
  128 and 248, the asleep ones grey, waking at the edge; each option off in turn (`07C5` freeze
  off, `03E5` slotless off, `05E5` reserve off, `0765` attacks off) plays without wrong pictures or
  lost spawns (reserve off: failed sends, as expected with no reserve).
- **Attacks off**: the ship's shots in the right margin, 5 kills there (PC trace of `$D7A8`).
- **Invincible**: 3000 frames from power-on, the lives kept (2) against 0 without.
- **Level select**: pause at frame 100, Select at 120: `$4E` set, the stage 0 to 1 by frame 600.
- **Smooth scrolling**: stage 1, M = 128 and 0: 1198 moving frames, the reported camera the
  playfield's scroll on all (offset 0); vertical: the reported y the `$FC` scroll.
- **Lag** (no_slowdown off, 2400 frames from power-on, fire and moves): lag frames `$4C` the
  original, `$4C` at M = 0, `$4E` at M = 128 with 48 lines (32: `$41`, 64: `$4F`).
- **Parity** (options off or M = 0, against the ROM without the pack, 1200 and 2400 frames, `$2D`
  pinned): the RAM the same but `$2D` and the stack's bytes. Without the pin, `$2D` drifts: the
  main loop's turns change with the cycles the hooks take in the NMI (the game's random numbers
  come from it; D11).
- **Other builds**: Rev 1, Europe and Europe (Virtual Console): each of the 45 hooked and checked
  places found (`tools/build.py`'s `BUILDS`), the pack built, stage 1 played with margin enemies at
  M = 128, pictures right.

Not checked: a full playthrough of every stage with each option; the European builds beyond stage
1; the right margin's backdrop beyond the drawn columns in the later stages.

### A. `src/wide.s`

```asm
; Life Force (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM; the game's tables at $8000-$FFFF
; are read where the game reads them). Its registers and RAM are at $3000-$3FFF. Talks to the
; Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/lifeforce.rs): the
; horizontal stages, the right margin from the columns the game draws ahead, the left one from
; what the screen showed.
;
; The game runs in its NMI ($E76B); between two NMIs the main loop ($E761) stirs the random
; number $2D at each turn, so the time the NMI takes moves the random numbers. With every option
; off the hack's hooks take the game's own paths, a few cycles each; the enemies' code below runs
; only with an objects' margin (margin_enemies, a margin, in play).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes and flags cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: vic_attacks_4_3
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 240           ; the objects' margin: x on 9 bits, the band 16 more, in [-256, 512)
.ifndef HACK_LINES
HACK_LINES      = 48            ; without no_slowdown: the scanlines the margins' objects take
                                ; (measured: 2400 frames from power-on, firing and moving, at a
                                ; 128-pixel margin, the frame counter $1A $4E against the original's
                                ; $4C; 40 lines $4B; without a margin 0 lines, $4C as the original's)
.endif
.ifndef RESERVE_KEEP
RESERVE_KEEP    = 3             ; a margin's spawn with the reserve: 3 slots free (2 left after it)
.endif

; The game.
RESET_WAIT      = $E70C         ; the reset's first wait for the vertical blank
NMI_TASK        = $E8A3         ; the NMI's call the no_slowdown hook goes on to
; The places of the sprite build and of the NMI's end, by build (tools/build.py: BUILDS).
.if .defined(REV1)
BUILD_SHIFT     = 1             ; Rev 1, Europe's Virtual Console
NMI_LAST        = $F54B
.elseif .defined(EUROPE)
BUILD_SHIFT     = -$11
NMI_LAST        = $F539
.else
BUILD_SHIFT     = 0
NMI_LAST        = $F54A         ; the NMI's last call (its logic done)
.endif
CAMERA_FRACTION = $42           ; the camera: fraction, pixels, high byte (page)
CAMERA_X        = $43
CAMERA_X_HIGH   = $44
SCROLL_STEP     = $41           ; the camera's whole pixels this frame
FINE_Y          = $FC           ; the playfield's y scroll in a horizontal stage
STAGE           = $30           ; 0-5: the odd ones vertical
ORIENTATION     = $40           ; 0 horizontal, else vertical
GAME_STATE      = $18           ; 5 in play
LIST_INDEX      = $4D           ; the game's place in the page's list
CURRENT         = $10           ; the enemy the loop runs
LIST_READ       = $DE88         ; the game's read of the stage's list
LIST_PAGES      = $C2AD         ; by stage: the list's table of pages (in the list's bank)
HANDLER         = $D578         ; an enemy's handler, by its kind and state
REMOVE          = $D7A8         ; the game's removal of an enemy past the band
CLEAR_SLOT      = $DF3C         ; a slot emptied
SLOT_INIT       = $DF30         ; a slot made (its fields cleared)
GEN_SET         = $DBA8         ; a generator's count and pace from the kind it makes
BUILD_ONE       = $F6F0 + BUILD_SHIFT       ; the sprites of one object: A its picture, $00 attr, $01 y, $02 x
SPRITES_LEFT    = $07           ; the sprite build's count of sprites left
SHOT_CLEAR      = $CA4D         ; a shot's terrain test passed
SHOT_NEXT       = $D24C         ; the enemies' test of the shots: the next shot
TOUCH           = $D159         ; an enemy's touch of the ship
MISSILES        = $D2C0         ; the missiles' test of an enemy
SPRITE_FILL     = $F6DC + BUILD_SHIFT       ; the sprite build's filling of the rest of the page (Y the count)
; The enemies' tables (17 slots).
E_STATE         = $0384         ; 0: free
E_PICTURE       = $0310
E_Y             = $0331
E_X             = $0352
E_ATTR          = $0373
E_KIND          = $03FB
E_GENKIND       = $03C8
E_LISTBYTE      = $0483         ; bit 7: a generator's enemy
E_PARENT        = $01B8         ; its generator
E_GONE          = $043F         ; a generator's: its enemies gone past the band, killed, sent in all,
E_KILLED        = $0494         ; ($04A5 $88 when they are all killed or gone)
E_TOTAL         = $03EA
E_DONE          = $04A5

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $E70A): the game's CLD and SEI, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's wait for the PPU. The wait polls $2002 every 7 cycles (LDA 4, BPL 3); this path
; takes 14 cycles more than the game's CLD and SEI (the stores 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    CLD
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_WAIT

; No slowdown (the component no_slowdown): the NMI's call after the rendering's set-up ($E7A4,
; in place of JSR $E8A3): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_TASK

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($E7C5, in place of
; JSR $F54A), the frame's logic done, in play ($18 = 5): the camera the next frame is scrolled
; to. A horizontal stage: x $44:$43, its fraction $42. A vertical one scrolls up: the PPU's y is
; $EF - $43 in the screen of 240 lines $44 ($E0F7), reported as y = $EF - ($44 x 240 + $43), its
; fraction less $42.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      GAME_STATE
    CMP      #$05
    BNE      @none
    LDA      ORIENTATION
    BNE      @vertical
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      REPORT
    JMP      NMI_LAST
@vertical:
    LDA      #$00                   ; $EF00 - $43:$42
    SEC
    SBC      CAMERA_FRACTION
    STA      REPORT + 6
    LDA      #$EF
    SBC      CAMERA_X
    STA      WV_T0
    LDA      #$00
    SBC      #$00
    SEC                             ; less $44 x 256
    SBC      CAMERA_X_HIGH
    STA      WV_T1
    LDA      CAMERA_X_HIGH          ; plus $44 x 16
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_T0
    STA      REPORT + 4
    LDA      CAMERA_X_HIGH
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ADC      WV_T1
    STA      REPORT + 5
    LDA      #$0C                   ; y and its fraction
    STA      REPORT
    JMP      NMI_LAST
@none:
    LDA      #$00
    STA      REPORT
    JMP      NMI_LAST

; Level select (the component level_select): the pause's frame ($FD9C, in place of JSR $CE1C;
; the game pauses with Start, $24, and goes on with Start). Select pressed in the pause, in play
; ($2C = 3) and before the stage's end, ends the pause and starts the game's own end of the stage,
; as a boss's death does (bank 0 $96DA: $4E + 1): the ship flies off ($C39B), then the next stage
; ($FC63-$FC7A, $FC9A). A held Select ends one stage: the test reads the newly pressed byte $F5.
PAD_PRESSED     = $F5           ; the buttons pressed this frame (Select $20, Start $10)
PAUSED          = $24
PLAY_STATE      = $2C           ; 3 in play
STAGE_END       = $4E           ; non-zero: the stage's end under way
PAUSE_FRAME     = $CE1C
wide_level:
    LDA      PAD_PRESSED
    AND      #$20
    BEQ      @game
    LDA      PLAY_STATE
    CMP      #$03
    BNE      @game
    LDA      STAGE_END
    BNE      @game
    INC      STAGE_END
    LDA      #$00
    STA      PAUSED
@game:
    JMP      PAUSE_FRAME

; ---------------------------------------------------------------------------------------------
; The enemies in the margins.
;
; An enemy's x ($0352 + slot, 17 slots) is a screen x on 8 bits. The hack keeps a high byte by
; slot (WV_HI: 0 the screen, 1 right of it, $FF left of it), tracked from each run's move: the
; slot's x before and after its handler, a move of 64 pixels or more being a new place on the
; screen. A slot in a margin is run with its x seen at the screen's edge (SEEN_R, SEEN_L), its
; move then added to its whole x; it collides with nothing. The game's x band ($D853, $D871,
; $D8AA: x below 8 removed) gives way to the wide band [-OM - 16, 256 + OM + 16).

WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_DIRTY        = EXT + $201    ; high bytes written since the last clear
WV_T0           = EXT + $202
WV_T1           = EXT + $203
WV_DHI          = EXT + $204    ; the drawn object's x high byte
WV_DFL          = EXT + $205    ; the drawn object's sprite flags (1: greyed)
WV_BLO          = EXT + $206    ; the run's slot: its x before, low and high byte
WV_BHI          = EXT + $207
WV_SEEN         = EXT + $208    ; the x its handler saw
WV_RUN          = EXT + $209    ; non-zero over a slot's run
WV_CHILD        = EXT + $20A    ; slots made over the run
WV_NOEVICT      = EXT + $20B    ; the hack's own spawn: no slot taken back for it
WV_LO           = EXT + $20C    ; a 16-bit x
WV_HIGH         = EXT + $20D
WV_KIND         = EXT + $20E    ; a spawn: its kind, y, list byte, mode (0 the game's, 1 a margin's)
WV_Y            = EXT + $20F
WV_C            = EXT + $210
WV_MODE         = EXT + $211
WV_RI           = EXT + $212    ; the record in hand
WV_FIRSTRUN     = EXT + $213    ; the run's slot flags before it
WV_SAVEY        = EXT + $21C    ; Y kept
WV_FINDY        = EXT + $21D    ; Y kept over the search of a free slot
SEEN_R          = $F0           ; the x a slot right of the screen is run at (the game's spawn x)
SEEN_L          = $18           ; left of it

; By slot (17 each).
WV_HI           = EXT + $220    ; the x's high byte
WV_FL           = EXT + $240    ; flags, below
WV_SK           = EXT + $260    ; a made-ahead spawn's kind, y and list byte (to make it again)
WV_SY           = EXT + $280
WV_SC           = EXT + $2A0
F_ASLEEP        = $80           ; made ahead, not run (but its first run), out of the collisions
F_INIT          = $40           ; asleep, its first run done
F_AHEAD         = $20           ; made ahead from the list (WV_SK/SY/SC its spawn)
F_EDGE          = $10           ; sent by a generator at the wide edge
F_CHILD         = $08           ; made over another slot's run
F_FIRST         = $04           ; made ahead, its first run to come

; The objects' margin: the host's margin, at most OM_MAX, in play with margin_enemies.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @none
    LDA      GAME_STATE
    CMP      #$05
    BNE      @none
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      @in
    LDA      #OM_MAX
@in:
    AND      #$F8
    RTS
@none:
    LDA      #$00
    RTS

; The sprite build ($F676, in place of LDY $40 / LDA $F674,Y): the frame's objects' margin, the
; high bytes and flags of the last build cleared (the game builds the page here, in the NMI, and
; the next NMI's DMA takes it: on a lag frame the NMI builds nothing and the page goes out again
; with the high bytes it was built with), the overclock without no_slowdown; then the game's two
; instructions. (Not the extension's high bytes kept per page, $5007 bit 5: with it the masked
; left column, composed from the sprites' records, shows the split's sprite 0, behind the
; background at x 0, over the status bar's backdrop.)
wide_draw:
    JSR      objects_margin
    STA      WV_OM
    BNE      @clear
    LDA      WV_DIRTY
    BEQ      @clean
    JSR      records_flush          ; the margins turned off: the records dropped
@clear:
    LDX      #$00
    TXA
@zero:
    STA      WIDE_SPRHI,X
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    BNE      @zero
    LDA      WV_OM
    STA      WV_DIRTY
@clean:
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255): the lines the margins'
    AND      #OPT_NO_SLOWDOWN       ; objects take, Zaxnes ending them at the main loop
    BNE      @game
    LDA      WV_OM
    BEQ      @lines
    LDA      #HACK_LINES
@lines:
    STA      WIDE_OVERCLOCK
@game:
    LDY      ORIENTATION
    LDA      $F674 + BUILD_SHIFT,Y
    RTS

; An object's x for its sprites ($F6C3, in place of LDY $0342,X / STY $02; A its picture, X the
; object: 0-$0F the player's, $10 + slot an enemy): its high byte, its flags.
wide_dobj:
    STA      WV_T0
    LDY      $0342,X
    STY      $02
    LDA      #$00
    STA      WV_DHI
    STA      WV_DFL
    LDA      WV_OM
    BEQ      @done
    CPX      #$10
    BCS      @enemy
    CPX      #$04                   ; the shots (objects 4-11)
    BCC      @done
    CPX      #$0C
    BCS      @done
    LDA      WV_SHI - $04,X
    STA      WV_DHI
    JMP      @done
@enemy:
    LDA      WV_HI - $10,X
    STA      WV_DHI
    LDA      WV_FL - $10,X
    BPL      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @done
    LDA      #$01
    STA      WV_DFL
@done:
    LDA      WV_T0
    RTS

; A sprite's place, WV_HIGH:WV_LO (X its place in the page): carry clear when out of the wide
; view (dropped, as the game drops a sprite past the screen's edge), else its high byte and flags
; written, A its x.
spr_place:
    LDA      WV_HIGH
    BEQ      spr_flags
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      WV_LO                  ; left: x + 256 >= 256 - OM
    CLC
    ADC      WV_OM
    BCS      spr_high
@drop:
    CLC
    RTS
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @drop
; The high byte and the flags written, whatever the place.
spr_high:
    LDA      WV_HIGH
    STA      WIDE_SPRHI,X
spr_flags:
    LDA      WV_DFL
    BEQ      @plain
    STA      WIDE_SPRHI + 1,X
@plain:
    LDA      WV_LO
    SEC
    RTS

; The left sprite of a pair ($F71F, in place of LDA $02 / SEC / SBC #$08; its BCC to the dropped
; sprite follows): x - 8.
wide_sx8:
    LDA      WV_OM
    BNE      @wide
    LDA      $02
    SEC
    SBC      #$08
    RTS
@wide:
    LDA      $02
    SEC
    SBC      #$08
    STA      WV_LO
    LDA      WV_DHI
    SBC      #$00
    STA      WV_HIGH
    JMP      spr_place

; The right sprite of a pair ($F74A, in place of LDA $02 / STA $0203,X): x.
wide_sx0:
    LDA      $02
    STA      WV_LO
    LDA      WV_OM
    BEQ      @store
    LDA      WV_DHI
    STA      WV_HIGH
    JSR      spr_high
@store:
    LDA      WV_LO
    STA      $0203,X
    RTS

; A sprite of a list ($F7B5, in place of LDA ($08),Y / CLC / BMI / ADC $02 / BCS; then BCC to
; the dropped sprite and on to its STA $0203,X): x plus the sprite's signed offset. The game's: a
; positive offset past 255 drops the sprite, a negative one wrapping too.
wide_sxo:
    LDA      ($08),Y
    STA      WV_T0
    LDA      WV_OM
    BNE      @wide
    LDA      WV_T0
    CLC
    BMI      @negative
    ADC      $02
    BCS      @drop
    SEC
    RTS
@negative:
    ADC      $02
    BCC      @drop
    RTS
@drop:
    CLC
    RTS
@wide:
    LDA      WV_T0
    CLC
    ADC      $02
    STA      WV_LO
    LDA      WV_DHI
    ADC      #$00
    BIT      WV_T0
    BPL      @sign
    SEC
    SBC      #$01
@sign:
    STA      WV_HIGH
    JMP      spr_place

; The single sprite ($F7F1, in place of LDA #$FC / CLC / ADC $02; its STA $0203,X follows): x - 4.
wide_sxm4:
    LDA      WV_OM
    BNE      @wide
    LDA      #$FC
    CLC
    ADC      $02
    RTS
@wide:
    LDA      $02
    SEC
    SBC      #$04
    STA      WV_LO
    LDA      WV_DHI
    SBC      #$00
    STA      WV_HIGH
    JMP      spr_high

; The objects' loop's end ($F6CF, in place of DEC $06 / BMI $F6DC): the game's count of objects
; left; at the loop's end the slotless sleepers' pictures are drawn by the game's builder (while
; 8 sprites are left), then on to the game's filling of the rest of the page ($F6DC).
wide_pics:
    DEC      $06
    BMI      @end
    RTS
@end:
    PLA                             ; the hook's return: on to $F6DC instead
    PLA
    LDA      WV_OM
    BEQ      @game
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    CMP      #REC_PICTURE
    BNE      @next
    LDA      SPRITES_LEFT
    CMP      #$08
    BCC      @game
    STX      WV_RI
    LDA      R_ATTR,X
    STA      $00
    LDA      R_SY,X
    STA      $01
    LDA      R_LO,X
    STA      $02
    LDA      R_HI,X
    STA      WV_DHI
    LDA      #$00
    STA      WV_DFL
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
    STA      WV_DFL
@tint:
    LDA      R_TILE,X
    BEQ      @drawn
    JSR      BUILD_ONE
@drawn:
    LDX      WV_RI
@next:
    DEX
    BPL      @record
@game:
    LDY      SPRITES_LEFT           ; the game's count for its filling ($F6CB's)
    BMI      @full
    JMP      SPRITE_FILL
@full:
    RTS

; ---------------------------------------------------------------------------------------------
; The enemies' run ($D4C3, in place of JSR $D578; X the slot, $10 too).
wide_run:
    LDA      WV_OM
    BNE      @wide
    JMP      HANDLER
@wide:
    LDA      WV_FL,X
    STA      WV_FIRSTRUN
    BPL      @awake
    AND      #F_INIT
    BEQ      @awake                 ; asleep, its first run to come
    ; Asleep: it moves with the terrain, and wakes at the game's spawn x on the screen.
    LDA      E_X,X
    SEC
    SBC      SCROLL_STEP
    STA      E_X,X
    LDA      WV_HI,X
    SBC      #$00
    STA      WV_HI,X
    BNE      @sleep
    LDA      E_X,X
    CMP      #SEEN_R + 1
    BCS      @sleep
    LDA      WV_FL,X
    AND      #<~(F_ASLEEP | F_INIT)
    STA      WV_FL,X
    STA      WV_FIRSTRUN
    JMP      @awake
@sleep:
    RTS
@awake:
    LDA      E_X,X
    STA      WV_BLO
    LDA      WV_HI,X
    STA      WV_BHI
    BEQ      @seen
    BMI      @left
    LDA      #SEEN_R
    BNE      @set
@left:
    LDA      #SEEN_L
@set:
    STA      E_X,X
@seen:
    LDA      E_X,X
    STA      WV_SEEN
    LDA      #$01
    STA      WV_RUN
    LDA      #$00
    STA      WV_CHILD
    JSR      HANDLER
    LDX      CURRENT
    LDA      #$00
    STA      WV_RUN
    LDA      E_STATE,X
    BNE      @alive
    STA      WV_FL,X                ; ended by its handler
    STA      WV_HI,X
    JMP      children
@alive:
    ; Its move: the x now less the x seen; 64 pixels or more: a new place, on the screen.
    LDA      E_X,X
    SEC
    SBC      WV_SEEN
    STA      WV_T0
    CLC
    ADC      #$40
    CMP      #$80
    BCS      @place
    LDA      WV_BLO
    CLC
    ADC      WV_T0
    STA      E_X,X
    LDA      #$00
    BIT      WV_T0
    BPL      @add
    LDA      #$FF
@add:
    ADC      WV_BHI
    STA      WV_HI,X
    JMP      @moved
@place:
    LDA      WV_FIRSTRUN            ; a made-ahead spawn placing itself on its first run: made
    AND      #F_FIRST               ; again where the game makes it
    BEQ      @screen
    LDA      #REC_LATE
    JSR      slot_to_record
    BCC      @screen                ; (no record free: where it placed itself)
    JMP      children
@screen:
    LDA      #$00
    STA      WV_HI,X
@moved:
    LDA      WV_FL,X
    AND      #<~F_FIRST
    STA      WV_FL,X
    BPL      @band
    ORA      #F_INIT                ; asleep: its first run done
    STA      WV_FL,X
    AND      #F_AHEAD               ; slotless: a picture, its slot given back
    BEQ      @band
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @band
    LDA      #REC_PICTURE
    JSR      slot_to_record
    BCC      @band                  ; (no record free: asleep in its slot)
    JMP      children
@band:
    ; The wide band: [-OM - 16, 256 + OM + 16). On the screen a generator's enemy sent at the
    ; edge is one as any (the reserve may take it back once in a margin again).
    LDA      WV_HI,X
    BNE      @margin
    LDA      WV_FL,X
    AND      #<~F_EDGE
    STA      WV_FL,X
    JMP      children
@margin:
    LDA      WV_BHI                 ; leaving the screen: counted for its generator now
    BNE      @counted
    JSR      escape_count
@counted:
    LDA      WV_HI,X
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_OM                  ; left: x + OM + 16 >= 0
    CLC
    ADC      #$10
    BCS      children
    ADC      E_X,X
    BCS      children
    BCC      @out
@right:
    LDA      WV_OM                  ; right: x - 256 < OM + 16
    CLC
    ADC      #$10
    BCS      children
    CMP      E_X,X
    BEQ      @out
    BCS      children
@out:
    JSR      REMOVE                 ; the game's removal past its band (X = $10)
    LDX      CURRENT
    LDA      #$00
    STA      WV_FL,X
    STA      WV_HI,X
; The slots made over the run: placed from the run's slot when it was in a margin (the x they
; were given against the x it was seen at), asleep with it.
children:
    LDA      WV_CHILD
    BEQ      @done
    LDY      #$10
@slot:
    LDA      WV_FL,Y
    AND      #F_CHILD
    BEQ      @next
    LDA      WV_FL,Y
    AND      #<~F_CHILD
    STA      WV_FL,Y
    LDA      WV_FIRSTRUN            ; made by an asleep one's first run: asleep too
    BPL      @awake
    LDA      WV_FL,Y
    ORA      #F_ASLEEP
    STA      WV_FL,Y
@awake:
    LDA      WV_BHI
    BEQ      @next
    LDA      E_X,Y
    SEC
    SBC      WV_SEEN
    STA      WV_T0
    LDA      WV_BLO
    CLC
    ADC      WV_T0
    STA      E_X,Y
    LDA      #$00
    BIT      WV_T0
    BPL      @add
    LDA      #$FF
@add:
    ADC      WV_BHI
    STA      WV_HI,Y
@next:
    DEY
    BPL      @slot
@done:
    LDX      CURRENT
    RTS

; A generator's enemy (list byte bit 7, its generator $01B8) leaving the screen for a margin:
; counted as gone for its generator as the game's removal past its band counts it ($D7E9-$D7FE:
; the generator ends once all its enemies are killed or gone), so that the generator ends when
; the original's does; the enemy is then no generator's.
escape_count:
    LDA      E_LISTBYTE,X
    BPL      @rts
    AND      #$7F
    STA      E_LISTBYTE,X
    LDY      E_PARENT,X
    LDA      E_GONE,Y
    CLC
    ADC      #$01
    STA      E_GONE,Y
    LDA      E_KILLED,Y
    CLC
    ADC      E_GONE,Y
    CMP      E_TOTAL,Y
    BCC      @rts
    LDA      #$88
    STA      E_DONE,Y
@rts:
    RTS

; The collisions' test ($D4C9, in place of LDA $0310,X; its BEQ past them follows): a slot in a
; margin, or asleep, collides with nothing (A 0).
wide_coll:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_FL,X
    BMI      @none
    LDA      WV_HI,X
    BEQ      @game
    JSR      attacks_wide           ; in a margin: the shots' test only, attacks reaching it
    BEQ      @none
@game:
    LDA      E_PICTURE,X
    RTS
@none:
    LDA      #$00
    RTS

; The x band of the common moves ($D850, $D86E, $D8A7, in place of STA $0352,X / CMP #$08; their
; BCC to the removal follows): with an objects' margin the run's end decides (wide_run).
wide_xband:
    STA      E_X,X
    LDA      WV_OM
    BNE      @keep
    LDA      E_X,X
    CMP      #$08
    RTS
@keep:
    SEC
    RTS

; A slot made ($DF30, in place of LDA #$01 / STA $0384,X; its STA $0450,X follows with A = 1):
; its high byte and flags cleared, marked when made over a run.
wide_alloc:
    LDA      #$00
    STA      WV_HI,X
    LDA      WV_RUN
    BEQ      @flags
    INC      WV_CHILD
    LDA      #F_CHILD
@flags:
    STA      WV_FL,X
    LDA      #$01
    STA      E_STATE,X
    RTS

; A free slot ($DF18, in place of the game's search, which it does: Z set and X the slot, else
; X $FF). With the reserve, a game's spawn that finds none takes back a margin's: a made-ahead
; one made again later (a record), one gone past the edge removed, as the game removes it.
wide_find:
    LDX      #$10
@scan:
    LDA      E_STATE,X
    BEQ      @found
    DEX
    BPL      @scan
    LDA      WV_OM
    BEQ      @none
    LDA      WV_NOEVICT
    BNE      @none
    LDA      WV_RUN                 ; over a run: only for a slot on the screen, awake
    BEQ      @reserve
    LDA      WV_BHI
    BNE      @none
    LDA      WV_FIRSTRUN
    BMI      @none
@reserve:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @none
    STY      WV_FINDY               ; (Y kept for the game's code after the search)
    LDX      #$10
@ahead:
    LDA      WV_FL,X                ; a made-ahead one still asleep or in the right margin
    AND      #F_AHEAD
    BEQ      @next_ahead
    LDA      WV_FL,X
    BMI      @take_ahead
    LDA      WV_HI,X
    BNE      @take_ahead
@next_ahead:
    DEX
    BPL      @ahead
    LDX      #$10
@margin:
    LDA      WV_FL,X                ; one in a margin, not a generator's at the edge
    AND      #F_EDGE
    BNE      @next_margin
    LDA      WV_HI,X
    BNE      @take_margin
@next_margin:
    DEX
    BPL      @margin
@none:
    LDX      #$FF                   ; (Z clear: none)
    RTS
@take_ahead:
    LDA      #REC_PENDING
    JSR      slot_to_record
    BCS      @taken
    DEX                             ; (no record free: the next one)
    BMI      @margins
    JMP      @ahead
@margins:
    LDX      #$10
    JMP      @margin
@take_margin:
    JSR      escape_count           ; counted for its generator: the removal is then a removal
    LDA      CURRENT                ; the game's removal, for this slot
    PHA
    STX      CURRENT
    JSR      REMOVE
    LDX      CURRENT
    PLA
    STA      CURRENT
@taken:
    LDY      WV_FINDY
    LDA      #$00
    STA      WV_FL,X
    STA      WV_HI,X
@found:
    RTS                             ; (Z set: E_STATE 0, or the LDA/STA of 0 above)

; ---------------------------------------------------------------------------------------------
; The ship's attacks (vic_attacks_4_3, on: the original's). The ship's shots and its options'
; are objects 4-11 (their x $0346 + n, $D6 + n their power, 0 none): a shot moves right by
; $BE ($CA0A) and is removed at x 248 and up, the screen's edge. Off, with an objects' margin, in
; a horizontal stage: a shot flies on into the right margin, its x's high byte kept (WV_SHI),
; drawn there, removed past the wide view; there it passes the terrain (the game's collision map
; is the nametables' ring, which holds the columns past the screen's edge only some 64 to 144
; pixels ahead), and it hits an enemy of the same margin: the enemies' test of the shots ($D219)
; takes a pair whose x's high bytes are equal, its 8-bit compare of the low bytes then right.
; The missiles ($0188 + n) follow the ground through that collision map and stay the original's.
WV_SHI          = EXT + $2C0    ; the shots' x high byte (8)

; Off: the shots reaching the margins.
attacks_wide:
    LDA      WV_OM
    BEQ      @no
    LDA      ORIENTATION
    BNE      @no
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @no
    LDA      #$01
    RTS
@no:
    LDA      #$00
    RTS

; A shot made (its first state, $C946, in place of LDA $9E,X / AND #$0F): on the screen.
wide_shot_init:
    LDA      #$00
    STA      WV_SHI,X
    LDA      $9E,X
    AND      #$0F
    RTS

; A shot's move right ($CA0A, in place of ADC $0346,X / STA $0346,X / CMP #$F8; its BCC on to the
; shot's terrain test follows, carry set: removed).
wide_shot:
    ADC      $0346,X
    STA      $0346,X
    PHP
    JSR      attacks_wide
    BNE      @wide
    PLP
    LDA      $0346,X
    CMP      #$F8
    RTS
@wide:
    PLP
    LDA      WV_SHI,X
    ADC      #$00
    STA      WV_SHI,X
    BEQ      @keep
    CMP      #$01
    BNE      @out
    LDA      $0346,X                ; right: x - 256 < OM
    CMP      WV_OM
    BCC      @keep
@out:
    LDA      #$00
    STA      WV_SHI,X
    SEC
    RTS
@keep:
    CLC
    RTS

; A shot's terrain test ($CA2A, in place of LDY $0325,X / LDA $0346,X; JSR $E3F2 follows): a
; shot in the margin passes it (on to $CA4D, as with no terrain).
wide_shot_map:
    LDA      WV_SHI,X
    BEQ      @game
    PLA
    PLA
    JMP      SHOT_CLEAR
@game:
    LDY      $0325,X
    LDA      $0346,X
    RTS

; The enemies' test of the shots ($D225, in place of LDA $D6,X / BEQ $D24C; X the shot, $10 the
; enemy): a shot with no power, or not in the enemy's margin, is passed by (on to $D24C).
wide_shotgate:
    LDA      $D6,X
    BEQ      @pass
    LDA      WV_OM
    BEQ      @test
    LDY      CURRENT
    LDA      WV_SHI,X
    CMP      WV_HI,Y
    BNE      @pass
@test:
    LDA      $D6,X
    RTS
@pass:
    PLA
    PLA
    JMP      SHOT_NEXT

; The enemy's touch of the ship ($D4D8, in place of JSR $D159), its missiles' test ($D4EE, in
; place of JSR $D2C0): for an enemy on the screen only.
wide_touch:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_HI,X
    BNE      @none
@game:
    JMP      TOUCH
@none:
    RTS
wide_missiles:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_HI,X
    BNE      @none
@game:
    JMP      MISSILES
@none:
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). A generator (kind 3, made from the list: $DEE7) sends its
; enemies one at a time at a pace ($DCA3): each made at x 240, the screen's right edge ($DCDA),
; y its own. With the option, in a horizontal stage with an objects' margin, a generator on the
; screen sends them at the wide view's right edge, 240 + OM, while two slots are left free (else
; at the game's x).
wide_emit:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @game
    LDA      WV_OM
    BEQ      @game
    LDA      WV_BHI                 ; the generator in a margin: its own place
    BNE      @game
    STX      WV_T1
    STY      WV_SAVEY               ; (Y the generator, for the game's code after)
    JSR      count_free
    STA      WV_T0
    JSR      count_edge
    LDX      WV_T1
    LDY      WV_SAVEY
    CMP      #EDGE_MAX              ; at most EDGE_MAX at once on their way in from the edge,
    BCS      @game                  ; and EDGE_FREE slots left free: the generators' own sends
    LDA      WV_T0                  ; (which the reserve never takes back) always find a slot
    CMP      #EDGE_FREE
    BCC      @game
    LDA      #SEEN_R
    CLC
    ADC      WV_OM
    STA      E_X,X
    LDA      #$00
    ADC      #$00
    STA      WV_HI,X
    LDA      WV_FL,X
    ORA      #F_EDGE
    STA      WV_FL,X
    RTS
@game:
    LDA      #SEEN_R
    STA      E_X,X
    RTS

.ifndef EDGE_MAX
EDGE_MAX        = 3
EDGE_FREE       = 4
.endif

; The generators' enemies still in the right margin on their way in, and the generators
; (whose own end waits for all their enemies), counted (in A).
count_edge:
    LDY      #$00
    LDX      #$10
@slot:
    LDA      E_STATE,X
    BEQ      @next
    LDA      E_KIND,X
    CMP      #$03
    BEQ      @count
    LDA      WV_FL,X
    AND      #F_EDGE
    BEQ      @next
@count:
    INY
@next:
    DEX
    BPL      @slot
    TYA
    RTS

; ---------------------------------------------------------------------------------------------
; Records: spawns of the list made ahead that wait, out of the game's slots: R_N of them.
; REC_PENDING: no slot for it yet, made when one is free (by the margins' rule) and at the latest
; where the game makes it; REC_LATE: made only where the game makes it; REC_PICTURE: an asleep
; one's picture (slotless), made where it wakes. Each moves with the terrain.
R_N             = 24
R_ST            = EXT + $500
R_LO            = EXT + $520
R_HI            = EXT + $540
R_K             = EXT + $560
R_Y             = EXT + $580
R_C             = EXT + $5A0
R_TILE          = EXT + $5C0
R_ATTR          = EXT + $5E0
R_SY            = EXT + $600
REC_PENDING     = 1
REC_LATE        = 2
REC_PICTURE     = 3

; Slot X to a free record of state A (its spawn, place and picture), the slot emptied: carry
; set; without a free record nothing is done: carry clear.
slot_to_record:
    STA      WV_T1
    LDY      #R_N - 1
@find:
    LDA      R_ST,Y
    BEQ      @found
    DEY
    BPL      @find
    CLC
    RTS
@found:
    LDA      WV_T1
    STA      R_ST,Y
    LDA      E_X,X
    STA      R_LO,Y
    LDA      WV_HI,X
    STA      R_HI,Y
    LDA      WV_SK,X
    STA      R_K,Y
    LDA      WV_SY,X
    STA      R_Y,Y
    LDA      WV_SC,X
    STA      R_C,Y
    LDA      E_PICTURE,X
    STA      R_TILE,Y
    LDA      E_ATTR,X
    STA      R_ATTR,Y
    LDA      E_Y,X
    STA      R_SY,Y
    JSR      CLEAR_SLOT
    LDA      #$00
    STA      WV_FL,X
    STA      WV_HI,X
    SEC
    RTS

; Every record dropped, and every slot in a margin or asleep emptied (the margins turned off, a
; new start of the list).
records_flush:
    LDA      #$00
    LDX      #R_N - 1
@clear:
    STA      R_ST,X
    DEX
    BPL      @clear
    STA      WV_WON
    LDX      #$10
@slot:
    LDA      E_STATE,X
    BEQ      @flags
    LDA      WV_HI,X
    BNE      @empty
    LDA      WV_FL,X
    BPL      @flags
@empty:
    JSR      CLEAR_SLOT
@flags:
    LDA      #$00
    STA      WV_HI,X
    STA      WV_FL,X
    DEX
    BPL      @slot
    RTS

; The free records, counted (in A).
records_free:
    LDY      #$00
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    BNE      @used
    INY
@used:
    DEX
    BPL      @record
    TYA
    RTS

; The free slots, counted (in A).
count_free:
    LDY      #$00
    LDX      #$10
@slot:
    LDA      E_STATE,X
    BNE      @used
    INY
@used:
    DEX
    BPL      @slot
    TYA
    RTS

; A spawn of the list (WV_KIND, WV_Y, WV_C, at WV_HIGH:WV_LO), made as the game makes it
; ($DEDA-$DF0E, horizontal): carry set when made. WV_MODE 0: the game's own (any slot, the
; reserve taking one back); 1: a margin's (made ahead, leaving slots for the game's with the
; reserve, asleep with margin_freeze).
spawn_one:
    LDA      WV_MODE
    BEQ      @any
    JSR      count_free
    STA      WV_T1
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @one
    LDA      WV_T1
    CMP      #RESERVE_KEEP
    BCC      @fail
@one:
    LDA      WV_T1
    BEQ      @fail
    LDA      #$01
    STA      WV_NOEVICT
@any:
    JSR      wide_find
    BEQ      @found
    LDA      #$00
    STA      WV_NOEVICT
@fail:
    CLC
    RTS
@found:
    LDA      #$00
    STA      WV_NOEVICT
    JSR      SLOT_INIT
    LDA      WV_C
    STA      E_LISTBYTE,X
    ASL      A
    LDA      WV_KIND
    BCC      @plain
    STA      E_GENKIND,X            ; a generator: the kind it sends
    JSR      GEN_SET
    LDA      #$03
@plain:
    STA      E_KIND,X
    LDA      WV_Y
    SEC
    SBC      FINE_Y
    STA      E_Y,X
    LDA      WV_LO
    STA      E_X,X
    LDA      WV_HIGH
    STA      WV_HI,X
    LDA      WV_MODE
    BEQ      @made
    LDA      WV_KIND
    STA      WV_SK,X
    LDA      WV_Y
    STA      WV_SY,X
    LDA      WV_C
    STA      WV_SC,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @awake
    LDA      #F_ASLEEP | F_AHEAD | F_FIRST
    BNE      @flags
@awake:
    LDA      #F_AHEAD | F_FIRST
@flags:
    STA      WV_FL,X
@made:
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The stage's list. The game reads it at $DE88 each frame of play: by page of the camera ($44),
; from its place $4D, an entry made when its column is the camera's ($43) or less, one entry a
; frame, at x 240 (the screen's right edge); an entry: its column, its kind (the top two bits:
; the count of spawns less 1), then each spawn's y and list byte. In a horizontal stage with an
; objects' margin the hack reads ahead (W: WV_WP, WV_WI) every entry whose column is within the
; camera plus OM, made at x 240 plus its distance ahead; the game's place follows behind,
; making nothing (every entry before W is made or in a record).
WV_WON          = EXT + $214    ; W set
WV_WP           = EXT + $215    ; W: the page, the place in it, the page's column so far
WV_WI           = EXT + $216
WV_WX           = EXT + $217
WV_LSTAGE       = EXT + $218    ; the last frame's stage and camera
WV_LCAMH        = EXT + $219
WV_LCAM         = EXT + $21A
WV_PCNT         = EXT + $21B    ; the list's pages, x 2
WV_TBL          = EXT + $21E    ; the stage's table of pages (2)
WV_PG           = EXT + $2C8    ; W's page list (2)

; The game's call of the read ($E68F, in place of JMP $DE88).
wide_list:
    LDA      WV_OM
    BEQ      @game
    LDA      ORIENTATION
    BNE      @game
    JMP      list_wide
@game:
    LDA      #$00
    STA      WV_WON
    JMP      LIST_READ

list_wide:
    LDA      STAGE                  ; the stage's table of pages, at ($08)
    ASL      A
    TAY
    LDA      LIST_PAGES,Y           ; (kept: the game's routines the spawns call use $08)
    STA      $08
    STA      WV_TBL
    LDA      LIST_PAGES + 1,Y
    STA      $09
    STA      WV_TBL + 1
    ; A new start (W not set, another stage, the camera back or 64 pixels ahead at once): W from
    ; the game's place, the records dropped.
    LDA      WV_WON
    BEQ      @start
    LDA      STAGE
    CMP      WV_LSTAGE
    BNE      @start
    LDA      CAMERA_X
    SEC
    SBC      WV_LCAM
    STA      WV_T0
    LDA      CAMERA_X_HIGH
    SBC      WV_LCAMH
    BCC      @start
    BNE      @start
    LDA      WV_T0
    CMP      #$40
    BCC      @go
@start:
    JSR      records_flush
    LDA      #$01
    STA      WV_WON
    LDA      CAMERA_X_HIGH
    STA      WV_WP
    LDA      LIST_INDEX
    STA      WV_WI
    LDA      #$00
    STA      WV_WX
    LDY      #$00                   ; the pages: the first page's place less the table's
    LDA      ($08),Y
    SEC
    SBC      $08
    STA      WV_PCNT
@go:
    LDA      STAGE
    STA      WV_LSTAGE
    LDA      CAMERA_X
    STA      WV_LCAM
    LDA      CAMERA_X_HIGH
    STA      WV_LCAMH
    JSR      records_run            ; (first: a record made by this frame's sweep is at its place)
    JSR      list_sweep
    JMP      list_follow

; The page's list of page A at ($0A); carry clear when the list has no such page.
page_list:
    ASL      A
    CMP      WV_PCNT
    BCS      @none
    TAY
    LDA      WV_TBL
    STA      $08
    LDA      WV_TBL + 1
    STA      $09
    LDA      ($08),Y
    STA      $0A
    STA      WV_PG
    INY
    LDA      ($08),Y
    STA      $0B
    STA      WV_PG + 1
    SEC
    RTS
@none:
    CLC
    RTS

; W: every entry within the camera plus OM made.
list_sweep:
    LDA      WV_WP
    JSR      page_list
    BCS      @entry
    RTS
@entry:
    JSR      records_free           ; W waits while fewer than 4 records are free (an entry
    CMP      #$04                   ; holds up to 4 spawns): no spawn is ever dropped
    BCS      @read
    RTS
@read:
    LDY      WV_WI
    LDA      ($0A),Y
    CMP      #$FF
    BEQ      @page_end
    CMP      WV_WX                  ; its column: not before the page's column so far
    BCS      @column
    LDA      WV_WX
@column:
    STA      WV_T1
    ; Its distance ahead: the page and column less the camera.
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_WP
    SBC      CAMERA_X_HIGH
    STA      WV_HIGH
    BMI      @due                   ; behind the camera: due
    BNE      @done                  ; a page ahead: past any OM
    LDA      WV_LO
    BEQ      @due
    CMP      WV_OM
    BEQ      @ahead
    BCS      @done                  ; past OM: later
@ahead:
    LDA      #$01                   ; a margin's, at x 240 plus the distance
    STA      WV_MODE
    LDA      WV_LO
    CLC
    ADC      #SEEN_R
    STA      WV_LO
    LDA      #$00
    ADC      #$00
    STA      WV_HIGH
    JMP      @make
@due:
    LDA      #$00                   ; the game's own, at x 240
    STA      WV_MODE
    STA      WV_HIGH
    LDA      #SEEN_R
    STA      WV_LO
@make:
    LDA      WV_T1
    STA      WV_WX
    JSR      entry_make
    JMP      @entry
@page_end:
    ; The next page: at once when W's page is behind the camera's, once the camera plus OM
    ; reaches it when it is the camera's.
    LDA      WV_WP
    CMP      CAMERA_X_HIGH
    BCC      @move
    BNE      @done
    LDA      CAMERA_X
    CLC
    ADC      WV_OM
    BCC      @done
@move:
    INC      WV_WP
    LDA      #$00
    STA      WV_WI
    STA      WV_WX
    JMP      list_sweep
@done:
    RTS

; The entry at W's place ($0A),WV_WI: each spawn made (WV_MODE, WV_HIGH:WV_LO), a record when it
; finds no slot; W past it.
entry_make:
    LDY      WV_WI
    INY
    LDA      ($0A),Y                ; its kind; the top two bits: the spawns less 1
    PHA
    AND      #$3F
    BEQ      @kind
    LDX      STAGE                  ; (stages 3 and up: + $40, as $DEB1)
    CPX      #$03
    BCC      @kind
    ADC      #$3F
@kind:
    STA      WV_KIND
    PLA
    ROL      A
    ROL      A
    ROL      A
    AND      #$03
    STA      WV_T0
@spawn:
    INY
    LDA      ($0A),Y
    STA      WV_Y
    INY
    LDA      ($0A),Y
    STA      WV_C
    TYA
    PHA
    LDA      WV_T0
    PHA
    JSR      spawn_one
    BCS      @made
    LDA      #REC_PENDING           ; no slot: a record
    JSR      record_new
@made:
    LDA      WV_PG                  ; (the page's list again: the spawn's routines use $0A)
    STA      $0A
    LDA      WV_PG + 1
    STA      $0B
    PLA
    STA      WV_T0
    PLA
    TAY
    DEC      WV_T0
    BPL      @spawn
    INY
    STY      WV_WI
    RTS

; A free record of state A from the spawn in hand (WV_KIND, WV_Y, WV_C, WV_HIGH:WV_LO).
record_new:
    STA      WV_T1
    LDY      #R_N - 1
@find:
    LDA      R_ST,Y
    BEQ      @found
    DEY
    BPL      @find
    RTS
@found:
    LDA      WV_T1
    STA      R_ST,Y
    LDA      WV_LO
    STA      R_LO,Y
    LDA      WV_HIGH
    STA      R_HI,Y
    LDA      WV_KIND
    STA      R_K,Y
    LDA      WV_Y
    STA      R_Y,Y
    LDA      WV_C
    STA      R_C,Y
    LDA      #$00
    STA      R_TILE,Y
    RTS

; The game's place, one entry a frame as the game reads, never past W: nothing made.
list_follow:
    LDA      CAMERA_X_HIGH
    JSR      page_list
    BCC      @done
    LDY      LIST_INDEX
    LDA      CAMERA_X_HIGH
    CMP      WV_WP
    BCC      @read
    CPY      WV_WI
    BCS      @done
@read:
    LDA      ($0A),Y
    CMP      #$FF
    BEQ      @done
    CMP      CAMERA_X
    BEQ      @past
    BCS      @done
@past:
    INY
    LDA      ($0A),Y
    ROL      A
    ROL      A
    ROL      A
    AND      #$03
    STA      WV_T0
@pair:
    INY
    INY
    DEC      WV_T0
    BPL      @pair
    INY
    STY      LIST_INDEX
@done:
    RTS

; The records, each frame: moved with the terrain; made when due (where the game makes them,
; x 240: any slot) or, pending, as soon as a slot is free by the margins' rule; dropped 16 pixels
; past the place the game makes them at when still without a slot.
records_run:
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    BNE      @used
    JMP      @next
@used:
    LDA      R_LO,X
    SEC
    SBC      SCROLL_STEP
    STA      R_LO,X
    LDA      R_HI,X
    SBC      #$00
    STA      R_HI,X
    BMI      @due
    BNE      @early
    LDA      R_LO,X
    CMP      #SEEN_R + 1
    BCS      @early
@due:
    LDA      R_HI,X
    BMI      @drop
    LDA      R_LO,X
    CMP      #SEEN_R - $10
    BCC      @drop
    LDA      #$00
    BEQ      @try
@early:
    LDA      R_ST,X
    CMP      #REC_PENDING
    BNE      @next
    LDA      #$01
@try:
    STA      WV_MODE
    STX      WV_RI
    LDA      R_K,X
    STA      WV_KIND
    LDA      R_Y,X
    STA      WV_Y
    LDA      R_C,X
    STA      WV_C
    LDA      R_LO,X
    STA      WV_LO
    LDA      R_HI,X
    STA      WV_HIGH
    JSR      spawn_one
    LDX      WV_RI
    BCC      @next
@drop:
    LDA      #$00
    STA      R_ST,X
@next:
    DEX
    BMI      @done
    JMP      @record
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Life Force (USA) widescreen hack pack.

Usage: python -I tools/build.py <Life Force (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/lifeforce.rs).
"""

NAME = 'Life Force (USA) widescreen'
SOURCE_CRC = 0xC4BC85A2         # Life Force (USA), data without the header
# The builds (data CRC without the header): name, region, the define of src/wide.s, the places
# moved from the USA build. Rev 1 and the European Virtual Console build share one layout (the
# sprite build one byte later, the pause's frame at $FDB2, the NMI's last call to $F54B); the
# European build has its own (the sprite build $11 bytes earlier, $FDA0, $F539). The engine (the
# enemies, the list, the shots, the collisions) is at the USA build's places in all of them.
REV1_PLACES = {0xF676: 0xF677, 0xF6C3: 0xF6C4, 0xF71F: 0xF720, 0xF74A: 0xF74B, 0xF7B5: 0xF7B6,
               0xF7F1: 0xF7F2, 0xF6CF: 0xF6D0, 0xFD9C: 0xFDB2, 0xF54A: 0xF54B, 0xF6F0: 0xF6F1,
               0xF674: 0xF675}
EUROPE_PLACES = {0xF676: 0xF665, 0xF6C3: 0xF6B2, 0xF71F: 0xF70E, 0xF74A: 0xF739, 0xF7B5: 0xF7A4,
                 0xF7F1: 0xF7E0, 0xF6CF: 0xF6BE, 0xFD9C: 0xFDA0, 0xF54A: 0xF539, 0xF6F0: 0xF6DF,
                 0xF674: 0xF663}
# The game's bytes of a hook that hold an address of the ROM moved in the build.
REV1_BYTES = {0xF676: 'a4 40 b9 75 f6', 0xE7C5: '20 4b f5'}
EUROPE_BYTES = {0xF676: 'a4 40 b9 63 f6', 0xE7C5: '20 39 f5'}
BUILDS = {
    0xC4BC85A2: (NAME, 'ntsc', None, {}, {}),
    0x4061D767: ('Life Force (USA) (Rev 1) widescreen', 'ntsc', 'REV1', REV1_PLACES, REV1_BYTES),
    0xD1DF88C6: ('Life Force - Salamander (Europe) (Virtual Console) widescreen', 'pal', 'REV1',
                 REV1_PLACES, REV1_BYTES),
    0x7002FE8D: ('Life Force - Salamander (Europe) widescreen', 'pal', 'EUROPE', EUROPE_PLACES,
                 EUROPE_BYTES),
}
REGION = 'ntsc'
DEFINE = None
PLACES = {}
BYTES = {}
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The reset vector: the reset goes through the hack's code first (the margin
# asked for once; src/wide.s: no code of the widescreen runs each frame, and the reset's wait
# ends on the game's own cycle).
HOOKS = [
    (0xFFFC, '0a e7', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The sprite build: the frame's objects' margin and the high bytes cleared; each object's
    # high byte; the four sprite x's; the slotless sleepers' pictures at its end.
    (0xF676, 'a4 40 b9 74 f6', lambda s: jsr(s['wide_draw'])),
    (0xF6C3, 'bc 42 03 84 02', lambda s: jsr(s['wide_dobj'])),
    (0xF71F, 'a5 02 38 e9 08', lambda s: jsr(s['wide_sx8'])),
    (0xF74A, 'a5 02 9d 03 02', lambda s: jsr(s['wide_sx0'])),
    (0xF7B5, 'b1 08 18 30 1a 65 02 b0 0e',
     lambda s: jsr(s['wide_sxo']) + branch(0x90, place(0xF7B5) + 3, place(0xF7B5) + 0x17)),
    (0xF7F1, 'a9 fc 18 65 02', lambda s: jsr(s['wide_sxm4'])),
    (0xF6CF, 'c6 06 30 09', lambda s: jsr(s['wide_pics'])),
    # The enemies' loop: each slot's run (its handler), its collisions' test.
    (0xD4C3, '20 78 d5', lambda s: jsr(s['wide_run'])),
    (0xD4C9, 'bd 10 03', lambda s: jsr(s['wide_coll'])),
    # The common moves' x band.
    (0xD850, '9d 52 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xD86E, '9d 52 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xD8A7, '9d 52 03 c9 08', lambda s: jsr(s['wide_xband'])),
    # A slot made, a free slot found.
    (0xDF30, 'a9 01 9d 84 03', lambda s: jsr(s['wide_alloc'])),
    (0xDF18, 'a2 10 bd', lambda s: jmp(s['wide_find'])),
    # The stage's list read.
    (0xE68F, '4c 88 de', lambda s: jmp(s['wide_list'])),
    # A generator's enemy placed at the screen's right edge (horizontal).
    (0xDCDA, 'a9 f0 9d 52 03', lambda s: jsr(s['wide_emit'])),
    # The ship's shots: made, moved right and removed at the edge, their terrain test; the
    # enemies' test of them, the enemy's touch of the ship and the missiles' test.
    (0xC946, 'b5 9e 29 0f', lambda s: jsr(s['wide_shot_init'])),
    (0xCA0A, '7d 46 03 9d 46 03 c9 f8', lambda s: jsr(s['wide_shot'])),
    (0xCA2A, 'bc 25 03 bd 46 03', lambda s: jsr(s['wide_shot_map'])),
    (0xD225, 'b5 d6 f0 23', lambda s: jsr(s['wide_shotgate'])),
    (0xD4D8, '20 59 d1', lambda s: jsr(s['wide_touch'])),
    (0xD4EE, '20 c0 d2', lambda s: jsr(s['wide_missiles'])),
]
# The game's code the hack relies on: (place, length): the reset's start, the NMI's calls around
# the aids' hooks and its end; the removal, the slot's clear and init, a generator's set-up, the
# builder of an object's sprites, the handlers' dispatch, the list's read and its pages' table.
CHECKS = [(0xE70A, 0x0C), (0xE7A7, 0x0D), (0xE7C8, 0x0A), (0xE8A3, 0x03), (0xF54A, 0x03),
          (0xD7A8, 0x08), (0xDF3C, 0x08), (0xDF35, 0x06), (0xDBA8, 0x08), (0xF6F0, 0x08),
          (0xD578, 0x08), (0xDE88, 0x08), (0xC2AD, 0x0C), (0xF674, 0x02), (0xCA4D, 0x05),
          (0xD24C, 0x04), (0xD159, 0x04), (0xD2C0, 0x04), (0xCE1C, 0x04), (0xDCA3, 0x08),
          (0xD7E9, 0x18), (0xE761, 0x0A)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's call after the rendering's set-up (JSR $E8A3): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE7A4, '20 a3 e8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $F54A), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE7C5, '20 4a f5', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: an enemy's touch passed as during the game's own invincibility
    # after a new ship ($D1A9: LDA $84,X made LDA #$01), the terrain's touch passed ($C3E2: its
    # BNE to the ship's death made a BNE to the RTS that follows).
    ('invincible', 'Invincible (enemies and walls harmless)', 'Invincible (ennemis et murs inoffensifs)', [
        (0xD1A9, 'b5 84', 'a9 01'),
        (0xC3E2, 'd0 01', 'd0 00'),
    ]),
    # Level select: the pause's frame (JSR $CE1C): Select in the pause ends the stage.
    ('level_select', 'Level select (pause, then Select: next stage)',
     'Choix du niveau (pause, puis Select : niveau suivant)', [
        (0xFD9C, '20 1c ce', lambda s: jsr(s['wide_level'])),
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


def place(address):
    """A place of the USA build, in the build being made."""
    return PLACES.get(address, address)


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
    if DEFINE:
        extra.append(DEFINE)
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(BYTES.get(address, original))
        address = place(address)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(place(address)), length)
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
    global NAME, REGION, DEFINE, PLACES, BYTES
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Life Force'
    NAME, REGION, DEFINE, PLACES, BYTES = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
