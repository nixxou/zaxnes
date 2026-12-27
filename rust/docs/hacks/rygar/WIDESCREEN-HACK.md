# Rygar (USA): the widescreen hack

This document describes completely the modification of *Rygar (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `rygarwide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: several of
their names are wrong, see section 2). Much of the code is left as data there; it was read from
the ROM's bytes with a 6502 disassembler, at the addresses this document gives.

**Partial.** Every option of the list is here but the slotless sleepers
(`margin_freeze_slotless`, not done yet), and the other builds (A12) are not done yet (section 3,
"Not here").

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Rygar (USA)*, UNROM (mapper 2), 128 KiB PRG, CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `B3783F2A` |
| Pack | `rygar-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in banks 3, 5 and 6, and the word of task 4 in the tasks' table; nothing in the game's free space |

## 2. The game

- UNROM: the bank at `$8000` is selected through `$C0EC` (`LDA $C0D3,X / STA $C0D3,X`); the
  last bank is fixed at `$C000`. The reset (`$C000`) ends in `JMP $C08F` to itself: the idle
  loop. Everything runs in the NMI (`$C0F6`): the sprites' DMA (`$C10A`), the PPU writes queued
  by the last frame (bank 6 `$8CA9`), the scroll from `$10`/`$11`, then the tasks (`$C15B`,
  called at `$C132`), the sound (`$E000`) and the sprites (bank 3 `$8000`).
- **The tasks.** `$0300`-`$030F`, each run while its byte is positive, from the tables `$C193`
  (bank) and `$C1A8` (address): 0 the pad (bank 6 `$8000`), 1 the game's flow (`$804C`, the
  state `$0301`), 2 the play (bank 5 `$9900`; `$0302` 1 in a side view, 2 in a view from above),
  3 the camera and the strips (bank 6 `$90DE`), 4 the area's list (bank 6 `$9600`), 5 the
  sprite decorations (bank 6 `$9C51`), 8 the timed generator (bank 6 `$AB0F`), 9 the enemies
  (bank 5 `$AF66`). Each adds its cost to `$13` (`$C155`); the tasks past `$68` (`$C163`) and
  the enemies past `$60` (`$AF7F`) wait for the next frame: the game's own slowdown.
- **The camera.** Across: `$15` (high nibble the fraction, low nibble the screen) and `$17`
  (pixels); down: `$14` and `$16` (screens of 240 lines). `ram.inc` calls `$14`/`$15` the x and
  `$16`/`$17` the y: wrong, the move at bank 6 `$9167` and the pushes at `$91EB` show it. The
  move is taken from every object with bit 5 of its flags each frame (`$910E`-`$9165`).
- **The background.** One strip at a time when the camera enters another 8-pixel row or column
  (`$91AE`): its place pushed on the game's stack `$0100,X` (`$FF` the top), then the fixed
  bank's `$C1D4`: the area's map of 128-pixel cells (bank 4), the single blocks over them (the
  lists at `$C922`), the blocks' tiles (bank 6 `$B000`) and colours (bank 4 `$803C`), queued as
  PPU writes in `$0320`/`$0330`.
- **The objects.** 16 slots: 0 Rygar, 1 his weapon (the Diskarmor), 2-15 the enemies and their
  shots. The flags `$0492`: bit 7 kept, bit 6 shown, bit 5 moved with the camera, bit 4 counted
  in the area's limit, bit 0 the x page, bit 1 the y page. The place is on the screen, 9 bits:
  x `$0512` (fraction `$0502`), y `$04F2` (`$04E2`). The kind `$04A2` picks the routine. Each
  kind is kept while its x and y halved fall in a band of its own (bank 5 `$B0E1`, tables
  `$B13B`-`$B222`; across at most from -32 to 288) and shown on the screen.
- **The spawns.** Task 4 makes the list's entries of the strip at the screen's edge (`$9696`,
  `$9786` the place, `$CD46` the spawn in free slots, the area's limit `$31`, the made flags
  `$A0`); task 8 makes a timed enemy at a random edge (`$AB7E`: x 0 or 256 in a side view).
- **The touches.** The player's (bank 5 `$AD8D`) and his weapon's (`$ACFF`) loops compare the
  low bytes of x only. The life is `$CB`; its only loss is bank 5 `$AEAD`.
- **The pad.** Held `$28`, pressed `$2A` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up `$08`,
  Down `$04`). Select in play toggles the pause (bank 6 `$802D`, bit 5 of `$20`); Start opens the
  status screen (bank 5 `$9900`). A door goes to entrance `$1D` with the state 6 (bank 5 `$9B38`);
  the entrance gives the area `$1C` (bank 6 `$867E`).

## 3. The hack

### Options

| Option | Key | Bit | Default | What it does in Rygar |
|---|---|---|---|---|
| Enemies in the margins | `margin_enemies` | 0 | on | objects kept, moving and drawn in the margins up to 88 pixels |
| Enemies asleep in the margins | `margin_freeze` | 5 | on | an entry made ahead waits until it reaches the place the game makes it at |
| Asleep enemies in grey | `margin_freeze_tint` | 6 | on | their sprites greyed |
| Attacks limited to 4:3 | `rygar_attacks_4_3` | 7 | on | the Diskarmor unseen past the screen and never touching the margins' objects |
| Enemy generators pushed to the widescreen edge | `margin_edge_spawns` | 8 | on | the timed generator's enemy made at the wide edge |
| Extra room for the margins' enemies | `margin_reserve` | 9 | on | the margins' objects not counted in the area's limit, three slots left to the game |
| No slowdown | `no_slowdown` | 2 | on | overclock 255, every task and enemy run each frame |
| Smooth scrolling (from game RAM) | `smooth_scroll` | 3 | off | the camera reported after the tasks |
| Invincible (pits still kill) | `invincible` | 1 | off | the loss of life takes nothing |
| Level select (hold Up or Down, press Select: next or previous area) | `level_select` | 4 | off | the 16 areas' first entrances, through the doors' way |

### Margins (A1)

The decoder (`wide_decode/rygar.rs`) runs the game's own strip routine `$C1D4` in a sandbox (a
copy of the console RAM and the PRG-ROM, UNROM banks) for each margin column, pushing the place
as the game pushes it for a column (`$91EB`-`$9223`, the camera's y) and reading the PPU writes it
queues (the NMI's format, `$8CA9`): the tiles and attribute bytes the game would put there. The
same for the side views and the views from above. A row keeps its margins only when the decoded
edge columns match the nametables (title, menus, status screen, transitions keep empty margins).
Checked: the right margin of a frame against the centre of a later frame at the same world
place, side view of the first area: 23391 of 24000, 28489 of 30720, 23520 of 23520 pixels the
same (the others are sprites). In the views from above the camera does not move across: the
margins show the area map's neighbouring cells, which the game never scrolls to.

### Objects (A2)

- `wide_frame` (`$C132`): the objects' margin OM, the host's margin at most 88 (a 9-bit x then
  tells left from right over [-128, 384)).
- `wide_keep` (bank 5 `$B107`): each kind's band across widened by OM each side (a kind without
  a band stays never kept).
- `wide_spr_start`, `wide_obj_vis`, `wide_spr_x` (bank 3): a kept object off the screen, on the
  screen's height, is drawn too; each sprite's x on 16 bits, its high byte in `WIDE_SPRHI`, kept
  per sprite page (`$5007` bit 5).
- `wide_touch`, `wide_weapon` (bank 5 `$AD98`, `$AD0A`): an object past the original's band is
  left out of the touches (its low byte would match a place on the screen).
- The list read ahead: task 4's word in the tasks' table points to `wide_spawn_task`, which runs
  the game's task, then the list's entries (`$9696`) of every column passed up to OM / 16 cells
  past the game's (a new area, a turn or a jump starts again from the game's column). An entry
  made ahead is not made again at the game's column (`wide_spawn` at `$9779`); one that could not
  be made ahead is made there by the game. `wide_neg` (`$97CE`) places a column read left of the
  screen across without the game's wrap of 15 cells.

### Asleep enemies (A3)

An object made ahead sleeps (`WV_SLEEP` per slot, its kind kept): the enemies' loop (bank 5
`$AF7A`) skips its routine until it reaches the place the game makes it at (x below 264 right,
-8 and up left), still runs its band test and removes it past it. Its sprites take the tint.

### Attacks (A4)

On: the Diskarmor (slot 1) is drawn as the game draws it (left out past the screen's edge) and
never touches an object past the original's band. Off: drawn in the margins, it touches the
objects of the margin on its own x page.

### Edge spawns (A5)

Task 8's enemy is made at -OM or 256 + OM in a side view (`$AB7E`), its band moved by as much (it
keeps the game's 32 pixels of slack), not past the area's left end; the game's limit `$31` caps
it. Its spawn (`$AB97`) marks the slots awake.

### Reserve (A6)

`wide_count` (bank 6 `$9114`): an object past the original's band is not counted in `$31`, so
the game's own spawns find the limit the original gives them. The hack's spawns (ahead, at the
wide edge) leave three enemy slots free; when they cannot, the read-ahead's entry is made by the
game at its column and the generator's at the screen's edge. Checked with a test build where
every hack spawn waits (`RES_KEEP=14`): the objects made over 1000 frames of the first area are
the original's (kind, frame, place), but two slot numbers (an object the wider band keeps) and
one object the original removes the frame it makes it.

### Aids

- No slowdown: `$C10A` (overclock 255 before the DMA), `$C163` and `$AF7F` (the budgets made
  `$FF`).
- Smooth scrolling: `$C135`, after the tasks, in play only (`$0301` 0, `$0302` 1 or 2): x and its
  fraction, y and its fraction. Checked with `SMOOTHLOG`: 448 moving frames of 448 at offset 0.
- Invincible: bank 5 `$AEAF` `SBC $AEDE,X` made `SBC #$00`. Checked: `$CB` 6 kept to frame 900
  walking into the first area's enemies, 0 without. The pits still kill (bank 5 `$A343`).
- Level select: bank 6 `$802D`: Up or Down held and Select pressed, not paused, set `$1D` to the
  next or previous of the areas' first entrances (`$00`, `$0C`, `$13`, `$17`, `$19`, `$20`,
  `$22`, `$26`, `$28`, `$31`, `$33`, `$39`, `$3B`, `$43`, `$40`, `$49`) and the state 6, as a
  door does; the Select is eaten. Checked: all 16 areas reached in turn. Story items are not
  given: an area reached early is as walked to.

### CPU time and parity (A8, A11)

Without no_slowdown the pack asks for 32 lines (64 with an objects' margin), the cost of its
hooks (about 3600 cycles a frame at most). The game runs all its logic in the NMI and lags often:
at margin 0 with every option off the RAM is the original's (but the hooks' return addresses on
the stack) until play starts; in play the hooks' cycles move some of the game's own lag frames
by a frame, and the run then goes another way (measured: the camera at frame 560 after the same
inputs differs by a few pixels for every count of lines tried, 0 to 64). This is a timing
difference only: no hook changes a result with no objects' margin.

### Not here, for this game

- `margin_freeze_slotless`: **not done yet** (an asleep enemy keeps its slot; the reserve's
  three slots left to the game cover the game's own spawns).
- Other builds (A12): Rygar (USA) (Rev 1), CRC `37C474D5`, takes the USA pack by its signatures (two
  bytes differ, bank 3 `9DBE` and the fixed bank's `D04C`, outside every hooked or checked place),
  played into the first area at margin 128 with every part found. **Not done yet:** Rygar (Europe,
  PAL, `8F197B0A`: 14857 bytes differ, the tasks' table at `C1B6`, the count at bank 6 `90FA`, the
  tasks' budget not found as such) and Argos no Senshi (Japan, `E1B260DA`: 30427 bytes differ,
  bank 6 places moved by one byte or more) need ports of their own, the pack's code constants
  included.
- The sprite decorations of task 5 (records `$0608`) are drawn only over the screen's cells.
- At an area's right end the generator's push is not stopped (the area's width is not known to
  the pack).

### A. `src/wide.s`

```asm
; Rygar (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/rygar.rs): the game's own
; strip routine ($C1D4) run in a sandbox for each margin column.
;
; The game runs everything in its NMI ($C0F6): the sprites' DMA, the PPU writes queued by the
; last frame (bank 6 $8CA9), the scroll ($10/$11), the tasks ($C15B: up to 16, $0300-$030F, each
; adding its cost to $13, those past $68 left for the next frame), the sound, the sprites (bank 3
; $8000). The reset ends in JMP $C08F to itself: the idle loop.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, +4n+1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder draws any margin the host offers
.endif

; The game.
RESET_GO        = $C002         ; the reset after its SEI and CLD
TASKS           = $C15B         ; the NMI's run of the tasks
CAMERA_Y_SCREEN = $14           ; high nibble: the fraction of y; low: the screen down (240 lines)
CAMERA_X_SCREEN = $15           ; high nibble: the fraction of x; low: the screen across
CAMERA_Y        = $16           ; the camera's pixels in its screen
CAMERA_X        = $17
FRAME_COUNT     = $32
TASK_PLAY       = $0302         ; the play's task (bank 5 $9900): 1 while an area is played

; Scratch of the hack.
WV_LO           = EXT + $201
WV_HI           = EXT + $202

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $C000): the game's SEI and CLD, the
; margin asked for, then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (LDA 4,
; BPL 3); this path takes 14 cycles more than the game's (LDA zp 3, NOP 2, LDA #2, STA 4, JMP 3):
; the wait ends on the same cycle.
wide_boot:
    SEI
    CLD
    LDA      $00
    NOP
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; The frame's settings (the NMI's JSR $C15B at $C132): the margin asked for, the objects'
; margin of this frame, then the tasks.
wide_frame:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JSR      objects_margin
    STA      WV_OM
    LSR      A
    STA      WV_OMH
    JMP      TASKS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; An object's place is on the screen, 9 bits across and down: $0512 and bit 0 of its flags
; $0492 (x), $04F2 and bit 1 (y); the camera's move is taken from it each frame (bank 6
; $910E-$9165). Each kind of object is kept (bit 7) while its x and y halved fall in a band of
; its own (bank 5 $B0E1, the tables $B13B-$B222: x from -32 to 288 at most) and shown (bit 6)
; on the screen; the sprites are built for the shown ones only (bank 3 $80AA), a sprite past
; the screen's edge left out ($8107). The touch of the player and of his weapon (slot 1) compare
; the low bytes of x only (bank 5 $AD8D, $ACFF).
;
; The hack widens the bands across by the objects' margin OM (the host's margin, at most
; OM_MAX: a 9-bit x then still tells the left from the right, [-128, 384)), draws the kept
; objects in the margins (on the screen's height), and keeps the objects past the original's
; band out of the touches (their low byte would match a place on the screen).

WIDE_LAYOUT_PAGES = $20
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_ATTACKS     = $80           ; bit 7: rygar_attacks_4_3
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
.ifndef HACK_LINES
HACK_LINES      = 64            ; the scanlines of CPU time the margins' objects take at most
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 32            ; without the objects' margin: the hooks' own cost (about 3600
                                ; cycles a frame at most: the sprites' x, the objects' tests)
.endif
OM_MAX          = 88            ; the widest band, $A0 + OM / 2 x 2, stays below 256 halves
WV_OM           = EXT + $203    ; the objects' margin of this frame
WV_OMH          = EXT + $204    ; its half
WV_PAGE         = EXT + $205    ; the object being drawn: its x page
WV_X            = EXT + $206    ; scratch: its x's high byte
OBJ_FLAGS       = $0492
OBJ_X           = $0512
BAND_X_LOW      = $B17D         ; bank 5: the bands across, per kind (start, width, in halves)
BAND_X_WIDTH    = $B19E

; OM: the host's margin, at most OM_MAX, rounded to 8; 0 with margin_enemies off.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :++
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
:   RTS

; The band across (bank 5 $B107, in place of LDA $0001 / SBC $B17D,Y / CMP $B19E,Y; the SEC
; before it, the BCC after it): x / 2 less the band's start less OM / 2, against its width plus
; OM; carry clear: kept. A kind without a band (width 0) is never kept, as in the game.
wide_keep:
    LDA      BAND_X_WIDTH,Y
    BNE      :+
    LDA      $01                    ; the game's: never below 0
    SEC
    SBC      BAND_X_LOW,Y
    CMP      #$00
    RTS
:   LDA      BAND_X_LOW,Y
    SEC
    SBC      WV_OMH
    STA      WV_LO
    LDA      $01
    SEC
    SBC      WV_LO
    STA      WV_HI
    LDA      BAND_X_WIDTH,Y
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      WV_HI
    CMP      WV_LO
    RTS

; The sprite build's start (bank 3 $8000, in place of LDA #$1C / STA $08): the high bytes kept
; per sprite page, the page built (its high bytes start from 0), the hack's CPU time.
wide_spr_start:
    LDA      #WIDE_LAYOUT_PAGES
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work (Zaxnes ends them at the idle loop)
    BNE      :++
    LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      #$1C
    STA      $08
    RTS

; An object's test in the sprite build (bank 3 $80B4, in place of LDA $0492,X / ASL A, its
; BPL kept): the game's for a shown object. A kept one, not shown, on the screen's height (y
; page 0), is drawn too with an objects' margin: its sprites in a margin are placed there
; (wide_spr_x), the others left out. Its x page is kept for wide_spr_x and cleared from what
; the build keeps ($06, $07), as for a shown object.
wide_obj_vis:
    LDA      OBJ_FLAGS,X
    AND      #$01
    STA      WV_PAGE
    LDA      OBJ_FLAGS,X
    ASL      A
    BMI      @done                  ; shown: the game's
    BCC      @done                  ; not kept: nothing
    PHA
    LDA      WV_OM
    BEQ      @no
    CPX      #$01                   ; Rygar's weapon with rygar_attacks_4_3: the game's
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @no
:
    LDA      OBJ_FLAGS,X
    AND      #$02
    BNE      @no                    ; above or below the screen
    PLA
    ORA      #$80
    AND      #$FD
    SEC
    RTS
@no:
    PLA
@done:
    RTS

; A sprite's x (bank 3 $80F8, in place of LDA ($00),Y / CLC / ADC $03 / STA $0203,X /
; LDA ($00),Y / INY / ROL A / ADC $06 / LSR A; the BCS after it leaves the sprite out): the
; object's x on 16 bits ($03, its page: right of the screen below $80, left from it) plus the
; sprite's signed offset. On the screen: the game's x, carry clear; in a margin of OM: placed
; there, its high byte set; past it, carry set: left out, as the game leaves out a sprite past
; the edge. X is the sprite's place in the page, $09 the object.
wide_spr_x:
    LDA      ($00),Y
    INY
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_PAGE
    BEQ      :++
    LDA      $03
    CMP      #$80
    LDA      #$01
    BCC      :+
    LDA      #$FF
:
:   STA      WV_X
    LDA      WV_LO
    CLC
    ADC      $03
    STA      WV_LO
    STA      $0203,X
    LDA      WV_HI
    ADC      WV_X
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_LO                  ; left: x + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @hide
    LDA      #$FF
    BNE      @margin
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @hide
    LDA      #$01
@margin:
    PHA                             ; Rygar's weapon with rygar_attacks_4_3: left out past
    LDA      $09                    ; the screen's edge, as in the game
    CMP      #$01
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BEQ      :+
    PLA
    JMP      @hide
:   PLA
    STA      WIDE_SPRHI,X
@screen:
    LDA      WIDE_OPTIONS           ; an asleep object's sprites greyed with the tint
    AND      #OPT_TINT
    BEQ      :+
    STX      WV_N
    LDX      $09
    LDA      WV_SLEEP,X
    LDX      WV_N
    ORA      #$00
    BEQ      :+
    LDA      #$01
    STA      WIDE_SPRHI + 1,X
:   CLC
    RTS
@hide:
    SEC
    RTS

; The touches (bank 5 $AD98 the player's, $AD0A his weapon's, in place of LDX $04A4,Y): an
; object of slot Y + 2 past the original's band (x page 1 and its low byte from $20 to $DF:
; from 288 on, or left of -32) is left out (the loop's next, $ADFD or $AD43); otherwise the
; game's load of its kind.
TOUCH_NEXT      = $ADFD
WEAPON_NEXT     = $AD43
OBJ_KIND2       = $04A4
wide_touch:
    JSR      past_band
    BCS      :+
    LDX      OBJ_KIND2,Y
    RTS
:   PLA
    PLA
    JMP      TOUCH_NEXT

wide_weapon:
    JSR      past_band
    BCC      @hit
    LDA      WIDE_OPTIONS           ; rygar_attacks_4_3 off: an object of the margin his
    AND      #OPT_ATTACKS           ; weapon reaches on the same page (their low bytes
    BNE      :+                     ; compared as the game compares them)
    LDA      OBJ_FLAGS + 2,Y
    EOR      OBJ_FLAGS + 1
    LSR      A
    BCS      :+
@hit:
    LDX      OBJ_KIND2,Y
    RTS
:   PLA
    PLA
    JMP      WEAPON_NEXT

; ---------------------------------------------------------------------------------------------
; The area's list read ahead. The game makes an area's objects as its strips come in: task 4
; (bank 6 $9600, run when the camera enters another 16-pixel cell, $0304 its direction: 1 up, 2
; down, 3 left, 4 right) takes the strip at the screen's edge ($08 the cell down, $09 across:
; the camera's, plus 16 across scrolling right), the generators of that strip ($962E-$9693, two
; records at $0608) then the list's entries in it ($9696: a range test $984D, the area's limit
; $31, the made flags $A0 for ids from $40), each made by $CD46 at its place from the camera
; ($9786: 8 pixels per cell). The task's address in the tasks' table ($C1B0) points to
; wide_spawn_task: the game's task, then, scrolling across with an objects' margin, the same
; list's entries ($9696) for the columns up to OM / 16 cells past the game's: every column passed
; since the last read-ahead (a new area, a turn or a jump of the camera starts from the game's
; own column). An entry made ahead is not made again at the game's column (wide_spawn); one that
; could not be made ahead (no slot, the limit) is made there by the game, as in the original.

WV_DIR          = EXT + $207    ; this read-ahead's direction
WV_SDIR         = EXT + $208    ; the last read-ahead's direction, area, game's column, wide one
WV_SAREA        = EXT + $209
WV_SCOL         = EXT + $20A
WV_WCOL         = EXT + $20B
WV_HACKCOL      = EXT + $20C    ; the list read at a column ahead of the game's
WV_COL          = EXT + $20D    ; the column being read
WV_YCELL        = EXT + $20F    ; the camera's cell down
WV_GCOL         = EXT + $210    ; the game's column of this read-ahead
WV_ALIVE_LO     = EXT + $211    ; the slots alive before a spawn (2-9, 10-15)
WV_ALIVE_HI     = EXT + $212
WV_ENTRY        = EXT + $213    ; the entry being made
WV_N            = EXT + $214    ; scratch
WV_SLEEP        = EXT + $220    ; per slot: 0 awake, 1 asleep right of the screen, 2 left
WV_STYPE        = EXT + $230    ; per slot: the kind it was put to sleep with
WV_DONE         = EXT + $240    ; 16 entries made ahead (the entry + 1, 0 free)
SPAWN_TASK      = $9600
SPAWN_LIST      = $9696
SPAWN_MAKE      = $CD46
STRIP_DIR       = $0304

wide_spawn_task:
    LDA      STRIP_DIR
    STA      WV_DIR
    LDA      #$00
    STA      WV_HACKCOL
    JSR      SPAWN_TASK
    LDA      WV_OM
    BEQ      @out
    LDA      WV_DIR
    CMP      #$03
    BCS      :+                     ; down or up: the game's only
@out:
    RTS
:
    ; The game's column: the camera's cell across, plus 16 scrolling right.
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      WV_N
    LDA      CAMERA_X
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ORA      WV_N
    LDX      WV_DIR
    CPX      #$04
    BNE      :+
    CLC
    ADC      #$10
:   STA      WV_GCOL
    LDA      CAMERA_Y_SCREEN
    AND      #$0F
    STA      WV_N
    LDA      CAMERA_Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ORA      WV_N
    STA      WV_YCELL
    ; A new start: another area or direction, or the camera moved more than a cell.
    LDA      AREA
    CMP      WV_SAREA
    BNE      @new
    LDA      WV_DIR
    CMP      WV_SDIR
    BNE      @new
    LDA      WV_GCOL
    SEC
    SBC      WV_SCOL
    CLC
    ADC      #$01
    CMP      #$03
    BCS      @new
    LDA      WV_WCOL                ; from the last wide column on
    STA      WV_COL
    JMP      @sweep
@new:
    LDA      #$00                   ; the entries made ahead forgotten, the sleepers kept
    LDX      #$0F
:   STA      WV_DONE,X
    DEX
    BPL      :-
    LDA      WV_GCOL                ; from the game's own column on
    STA      WV_COL
@sweep:
    LDA      AREA
    STA      WV_SAREA
    LDA      WV_DIR
    STA      WV_SDIR
    LDA      WV_GCOL
    STA      WV_SCOL
    LDA      WV_OM                  ; the wide column: OM / 16 cells past the game's
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_N
    LDA      WV_DIR
    CMP      #$04
    BNE      @leftward
    LDA      WV_GCOL
    CLC
    ADC      WV_N
    BCC      :+
    LDA      #$FF
:   STA      WV_WCOL
@right:
    LDA      WV_COL
    CMP      WV_WCOL
    BCS      @done
    INC      WV_COL
    JSR      read_column
    JMP      @right
@leftward:
    LDA      WV_GCOL
    SEC
    SBC      WV_N
    BCS      :+
    LDA      #$00
:   STA      WV_WCOL
@left:
    LDA      WV_WCOL
    CMP      WV_COL
    BCS      @done
    DEC      WV_COL
    JSR      read_column
    JMP      @left
@done:
    RTS

; The list's entries of column WV_COL, read by the game's own code from $9696.
read_column:
    LDA      WV_YCELL
    STA      $08
    LDA      WV_COL
    STA      $09
    LDA      WV_DIR
    STA      STRIP_DIR
    LDA      #$01
    STA      WV_HACKCOL
    JSR      SPAWN_LIST
    LDA      #$00
    STA      WV_HACKCOL
    RTS

; An entry's spawn (bank 6 $9779, in place of JSR $CD46). At the game's column: not made again
; when the hack made it ahead (once; it is forgotten then); otherwise the game's spawn, the
; slots it took awake. Ahead: the game's spawn, the entry remembered when made, its slots asleep
; with margin_freeze.
wide_spawn:
    LDX      $0A
    LDA      $0100,X
    STA      WV_ENTRY
    JSR      alive_snapshot
    LDA      WV_HACKCOL
    BNE      @ahead
    LDX      #$0F
:   LDA      WV_DONE,X
    SEC
    SBC      #$01
    CMP      WV_ENTRY
    BEQ      @made_ahead
    DEX
    BPL      :-
    JSR      SPAWN_MAKE
    LDA      #$00
    JMP      new_slots
@made_ahead:
    LDA      #$00
    STA      WV_DONE,X
    RTS
@ahead:
    JSR      reserve_full           ; the reserve: the slots left to the game
    BCS      @done
    JSR      SPAWN_MAKE
    BCC      @done                  ; not made: the game's column makes it
    LDX      #$0F
:   LDA      WV_DONE,X
    BEQ      :+
    DEX
    BPL      :-
    BMI      :++                    ; the list full: not remembered
:   LDA      WV_ENTRY
    CLC
    ADC      #$01
    STA      WV_DONE,X
:   LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_DIR                 ; asleep: 1 right (direction 4), 2 left (3)
    AND      #$01
    CLC
    ADC      #$01
    JMP      new_slots
@done:
    RTS

; The enemy slots alive (2-15), as two bitmaps.
alive_snapshot:
    LDX      #$0F
    LDA      #$00
    STA      WV_ALIVE_LO
    STA      WV_ALIVE_HI
:   LDA      OBJ_FLAGS,X
    ASL      A
    ROL      WV_ALIVE_LO
    ROL      WV_ALIVE_HI
    DEX
    CPX      #$01
    BNE      :-
    RTS

; The slots made since alive_snapshot get sleep state A (0 awake), and their kind.
new_slots:
    STA      WV_N
    LDX      #$02
@slot:
    LDA      OBJ_FLAGS,X
    BPL      @next
    TXA                             ; alive before? its bit in the snapshot (slot 15 first)
    PHA
    LDA      WV_ALIVE_LO
    STA      WV_LO
    LDA      WV_ALIVE_HI
    STA      WV_HI
    CPX      #$02
    BEQ      :++
:   LSR      WV_HI
    ROR      WV_LO
    DEX
    CPX      #$02
    BNE      :-
:   PLA
    TAX
    LDA      WV_LO
    LSR      A
    BCS      @next                  ; alive before
    LDA      WV_N
    STA      WV_SLEEP,X
    LDA      OBJ_KIND,X
    STA      WV_STYPE,X
@next:
    INX
    CPX      #$10
    BNE      @slot
    RTS

; The place of a list's object across (bank 6 $97CE, in place of EOR #$0F / ORA #$10, after a
; place below the camera's cell): for y (a view from above: the second axis), the game's wrap of
; 15 cells, as the game's; across (X = 1, a side view) for a column the hack reads left of the screen,
; the cells less as they are (the game's own reads keep its wrap).
wide_neg:
    CPX      #$01
    BNE      :+
    PHA
    LDA      WV_HACKCOL
    BEQ      @game
    PLA
    RTS
@game:
    PLA
:   EOR      #$0F
    ORA      #$10
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An object made ahead by the hack
; waits, its routine not run, until it reaches the place the game would have made it at (x
; below 264 right of the screen, -8 and up left of it); it moves with the scroll as the others
; and is removed past the band as the game removes it. Its sprites are greyed with the tint.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OBJ_KIND        = $04A2
OBJ_RUN         = $B243         ; bank 5: an object's routine, for slot X
OBJ_BAND        = $B0E1         ; bank 5: its bands' test
OBJ_REMOVE      = $B0CB         ; bank 5: removes slot $1E and those linked to it

; The enemies' loop's call (bank 5 $AF7A, in place of JSR $B243).
wide_ai:
    LDA      WV_SLEEP,X
    BEQ      @run
    LDA      OBJ_KIND,X
    CMP      WV_STYPE,X
    BNE      @wake                  ; another object in the slot
    JSR      screen_x
    LDA      WV_SLEEP,X
    CMP      #$01
    BNE      @left
    LDA      WV_X                   ; right: awake below 264
    BEQ      @wake
    CMP      #$01
    BNE      @wake
    LDA      OBJ_X,X
    CMP      #$08
    BCC      @wake
    BCS      @asleep
@left:
    LDA      WV_X                   ; left: awake from -8 on
    BEQ      @wake
    CMP      #$FF
    BNE      @wake
    LDA      OBJ_X,X
    CMP      #$F8
    BCS      @wake
@asleep:
    JSR      OBJ_BAND
    LDA      OBJ_FLAGS,X
    BMI      :+
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      OBJ_REMOVE
:   RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JMP      OBJ_RUN

; The high byte of slot X's x into WV_X (0 on the screen, 1 right, $FF left).
screen_x:
    LDA      #$00
    STA      WV_X
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      :++
    LDA      OBJ_X,X
    CMP      #$80
    LDA      #$01
    BCC      :+
    LDA      #$FF
:   STA      WV_X
:   RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The area's timed generator (task 8, bank 6 $AB0F: the area's
; program of waves $AB9B by $0308, an enemy every so many frames while the area's limit $31
; allows it) makes its enemy at a random edge of the screen: in a side view x = 0 or 256 (x / 2
; in $01: 0 or $80, $AB7E), in a view from above at the top or the bottom (the y, $00). With the
; option and an objects' margin, a side view's enemy is made at the wide view's edge instead:
; -OM or 256 + OM, the band moved out by as much, so that it keeps the game's slack before its
; removal (capped by the game's limit).

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns

; The generator's edge (bank 6 $AB7E, in place of LDA #$00 / BCS / LDA #$80 / STA $00,X; the
; carry the random edge, X the axis: 1 across in a side view).
wide_edge:
    LDA      #$00
    BCS      :+
    LDA      #$80
:   CPX      #$01
    BNE      @store
    PHA
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @game
    JSR      reserve_full           ; the reserve: at the screen's edge when short
    LDX      #$01
    BCS      @game
    PLA
    BNE      @right                 ; $80: the right edge
    LDA      WV_OMH                 ; left: -OM, x / 2 = 256 - OM / 2, at most to the area's
    STA      WV_N                   ; left end (world 0)
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    BNE      :+
    LDA      CAMERA_X
    LSR      A
    CMP      WV_N
    BCS      :+
    STA      WV_N
:   LDA      #$00
    SEC
    SBC      WV_N
    JMP      @store
@right:
    CLC
    ADC      WV_OMH
    JMP      @store
@game:
    PLA
@store:
    STA      $00,X
    RTS

; The generator's spawn (bank 6 $AB97, in place of JSR $CD46): the game's, the slots it took
; awake.
wide_gen_spawn:
    JSR      alive_snapshot
    JSR      SPAWN_MAKE
    PHP
    LDA      #$00
    JSR      new_slots
    PLP
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve). The area's limit of enemies ($31, the objects with bit 4 of their
; flags, counted each frame at bank 6 $9110) and the 14 enemy slots are the game's: with the
; reserve, the objects past the original's band are not counted (the game's own spawns, its list
; at its column and its generator, find the room the original gives them), and a spawn the hack
; makes ahead or at the wide edge leaves RES_KEEP slots free: when it cannot, the read-ahead's
; entry is made by the game at its own column and the generator's at the screen's edge.

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
.ifndef RES_KEEP
RES_KEEP        = 3             ; (a test build sets 14: every spawn of the hack waits)
.endif

; The count of the area's enemies (bank 6 $9114, in place of AND #$10 / BEQ $911A / INC $31; Y the
; flags, X the slot).
wide_count:
    TYA
    AND      #$10
    BEQ      @done
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @counted
    LDA      WV_OM
    BEQ      @counted
    TYA
    LSR      A
    BCC      @counted               ; x page 0: on the screen
    LDA      OBJ_X,X
    CMP      #$20
    BCC      @counted
    CMP      #$E0
    BCC      @done                  ; past the band: not counted
@counted:
    INC      $31
@done:
    RTS

; Carry set when the hack's spawn must leave the slots to the game (the reserve on, at most
; RES_KEEP enemy slots free).
reserve_full:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @room
    LDY      #$00
    LDX      #$0F
:   LDA      OBJ_FLAGS,X
    BMI      :+
    INY
:   DEX
    CPX      #$01
    BNE      :--
    CPY      #RES_KEEP + 1
    BCC      @full
@room:
    CLC
    RTS
@full:
    SEC
    RTS

; Carry set when the object of slot Y + 2 is past the original's band across.
past_band:
    LDA      WV_OM                  ; no objects' margin: the game's touches
    BEQ      :+
    LDA      OBJ_FLAGS + 2,Y
    LSR      A
    BCC      :+
    LDA      OBJ_X + 2,Y
    CMP      #$20
    BCC      :+
    CMP      #$E0
    BCS      :+
    SEC
    RTS
:   CLC
    RTS

; No slowdown (the component no_slowdown): the NMI's sprite DMA ($C10A, in place of LDA #$02 /
; STA $4014): nearly a frame more of CPU time (overclock 255), then the game's DMA. Its other
; hook lets every task run each frame.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$02
    STA      $4014
    RTS

; Smooth scrolling (the component smooth_scroll): after the frame's tasks ($C135, in place of
; INC $32 / LDX #$0F): the camera the next frame is scrolled to (the tasks' camera, bank 6
; $9167-$91AC), in play only (the play's task on: the title, the status screen and the
; transitions report nothing; $0302 is 1 in a side view, 2 in a view from above). Across ($15 & $0F) screens and $17 pixels, the fraction the high
; nibble of $15; down ($14 & $0F) screens of 240 lines and $16, the fraction the high nibble of
; $14.
wide_smooth:
    INC      FRAME_COUNT
    LDA      $0301                  ; no state of the game's flow running (a door, a menu)
    BNE      @done
    LDA      TASK_PLAY              ; 1 a side view, 2 a view from above
    BEQ      @done
    CMP      #$03
    BCS      @done
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      REPORT + 2
    LDA      CAMERA_X_SCREEN
    AND      #$F0
    STA      REPORT + 3
    LDA      CAMERA_Y_SCREEN        ; y = screens x 240 + pixels = screens x 256 - screens x 16
    AND      #$0F                   ; + pixels
    STA      REPORT + 5
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO
    LDA      REPORT + 5
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_HI
    LDA      #$00
    SEC
    SBC      WV_LO
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      WV_HI
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      CAMERA_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      CAMERA_Y_SCREEN
    AND      #$F0
    STA      REPORT + 6
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
@done:
    LDX      #$0F
    RTS

; Level select (the component level_select): the pad task's test of Select in play (bank 6
; $802D, in place of LDA $28 / AND $2A / AND #$20, its BEQ kept: Select pressed toggles the
; pause). Up held and Select pressed, not paused: the next of the 16 areas' first entrances;
; Down held: the previous one. The way a door goes there (bank 5 $9B38): the entrance in $1D,
; the state 6 that loads it ($0301), the tasks' budget of the frame spent ($13 = $E0). Select
; is then eaten (A = 0: no pause). Otherwise the game's three instructions.
AREA            = $1C
ENTRANCE        = $1D
STATE           = $0301
TASK_BUDGET     = $13
PAD_HELD        = $28
PAD_NEW         = $2A
PAD_SELECT      = $20
PAD_UP          = $08
PAD_DOWN        = $04
PAUSED          = $20           ; bit 5 of $20

.macro next_if limit, entrance
    CMP      #limit
    BCS      :+
    LDA      #entrance
    JMP      @warp
:
.endmacro

wide_level:
    LDA      PAD_HELD
    AND      PAD_NEW
    AND      #PAD_SELECT
    BEQ      @done                  ; no Select: Z set, as the game's
    LDA      $20
    AND      #PAUSED
    BNE      @select                ; paused: Select unpauses
    LDA      PAD_HELD
    AND      #PAD_UP
    BEQ      :+
    JMP      @next
:   LDA      PAD_HELD
    AND      #PAD_DOWN
    BEQ      @select
    JMP      @previous
@select:
    LDA      #PAD_SELECT            ; the game's result: Z clear
@done:
    RTS
@next:
    LDA      AREA
    next_if  $03, $0C
    next_if  $05, $13
    next_if  $07, $17
    next_if  $09, $19
    next_if  $0B, $20
    next_if  $0D, $22
    next_if  $0E, $26
    next_if  $10, $28
    next_if  $12, $31
    next_if  $14, $33
    next_if  $16, $39
    next_if  $18, $3B
    next_if  $1A, $43
    next_if  $1B, $40
    next_if  $1D, $49
    LDA      #$00
    JMP      @warp
@previous:
    LDA      AREA
    next_if  $01, $49
    next_if  $04, $00
    next_if  $06, $0C
    next_if  $08, $13
    next_if  $0A, $17
    next_if  $0C, $19
    next_if  $0E, $20
    next_if  $0F, $22
    next_if  $11, $26
    next_if  $13, $28
    next_if  $15, $31
    next_if  $17, $33
    next_if  $19, $39
    next_if  $1B, $3B
    next_if  $1C, $43
    next_if  $1E, $40
    LDA      #$49
@warp:
    STA      ENTRANCE
    LDA      #$06
    STA      STATE
    LDA      #$E0
    STA      TASK_BUDGET
    LDA      #$00                   ; Select eaten: Z set
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Rygar (USA) widescreen hack pack.

Usage: python -I tools/build.py <Rygar (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks,
the last one fixed at $C000, no CHR-ROM). A hook's place is written here as a 16 KiB bank and a
CPU address, or a CPU address of the fixed bank ($C000-$FFFF, bank 7). Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/rygar.rs: the
game's own strip routine run in a sandbox), so no hook touches the strip routine ($C1D4).
"""

NAME = 'Rygar (USA) widescreen'
SOURCE_CRC = 0xB3783F2A         # Rygar (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0xB3783F2A: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 7                       # the last 16 KiB bank, at $C000

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset vector: the margin asked for once, then the game's reset.
    (0xFFFC, '00 c0', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The NMI's call of the tasks (JSR $C15B): the frame's settings first.
    (0xC132, '20 5b c1', lambda s: jsr(s['wide_frame'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the band across (bank 5), the sprite build's start, its test of an
    # object and a sprite's x (bank 3), the touches of the player and his weapon (bank 5).
    ((5, 0xB107), 'ad 01 00 f9 7d b1 d9 9e b1', lambda s: jsr(s['wide_keep'])),
    ((3, 0x8000), 'a9 1c 85 08', lambda s: jsr(s['wide_spr_start'])),
    ((3, 0x80B4), 'bd 92 04 0a', lambda s: jsr(s['wide_obj_vis'])),
    ((3, 0x80F8), 'b1 00 18 65 03 9d 03 02 b1 00 c8 2a 65 06 4a', lambda s: jsr(s['wide_spr_x'])),
    ((5, 0xAD98), 'be a4 04', lambda s: jsr(s['wide_touch'])),
    ((5, 0xAD0A), 'be a4 04', lambda s: jsr(s['wide_weapon'])),
    # The area's list read ahead: task 4's address in the tasks' table ($C1B0, the word $9600),
    # an entry's spawn (bank 6 $9779, JSR $CD46), the place across of a column left of the
    # screen (bank 6 $97CE).
    (0xC1B0, '00 96', lambda s: bytes([s['wide_spawn_task'] & 0xFF, s['wide_spawn_task'] >> 8])),
    ((6, 0x9779), '20 46 cd', lambda s: jsr(s['wide_spawn'])),
    ((6, 0x97CE), '49 0f 09 10', lambda s: jsr(s['wide_neg'])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the enemies'
    # loop's call of an object's routine (bank 5 $AF7A).
    ((5, 0xAF7A), '20 43 b2', lambda s: jsr(s['wide_ai'])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the timed generator's edge
    # (bank 6 $AB7E) and its spawn (bank 6 $AB97).
    ((6, 0xAB7E), 'a9 00 b0 02 a9 80 95 00', lambda s: jsr(s['wide_edge'])),
    ((6, 0xAB97), '20 46 cd', lambda s: jsr(s['wide_gen_spawn'])),
    # The reserve (margin_reserve, its bit read by the code): the count of the area's enemies
    # (bank 6 $9114).
    ((6, 0x9114), '29 10 f0 02 e6 31', lambda s: jsr(s['wide_count'])),
]
# The game's code the hack relies on: (place, length): the reset's start, the NMI around the
# hooks, the tasks' loop the frame hook goes on to.
CHECKS = [(0xC000, 0x14), (0xC10A, 0x0A), (0xC12E, 0x0F), (0xC15B, 0x18)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's sprite DMA (LDA #$02 / STA $4014): the overclock first; and the
    # tasks' budget of the frame ($C163 CMP #$68: the tasks past it wait for the next frame)
    # made the most a frame can take.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC10A, 'a9 02 8d 14 40', lambda s: jsr(s['wide_clock'])),
        (0xC163, 'c9 68', 'c9 ff'),
        # The enemies' loop's budget (bank 5 $AF7F CMP #$60): every enemy run each frame.
        ((5, 0xAF7F), 'c9 60', 'c9 ff'),
    ]),
    # Smooth scrolling: after the frame's tasks (INC $32 / LDX #$0F at $C135), the camera the
    # next frame shows.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC135, 'e6 32 a2 0f', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the only loss of life ($CB, bank 5 $AEAD: LDA $CB / SBC $AEDE,X /
    # STA $CB, the damage of an enemy's touch or shot) takes 0. The pits still kill.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        ((5, 0xAEAF), 'fd de ae', 'e9 00 ea'),
    ]),
    # Level select: the pad task's Select test in play (bank 6 $802D): Up or Down held and
    # Select pressed go to the next or previous area's first entrance, a door's way (src/wide.s
    # wide_level).
    ('level_select', 'Level select (hold Up or Down, press Select: next or previous area)',
     'Choix du niveau (Haut ou Bas maintenu, Select : zone suivante ou précédente)', [
        ((6, 0x802D), 'a5 28 25 2a 29 20', lambda s: jsr(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (UNROM: places in 16 KiB banks).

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


def bank16k(place):
    """A place as (16 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED, place)
    return place


def offset_of(place):
    bank, address = bank16k(place)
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
        group.hook(*bank16k(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*bank16k(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_BANKS * 0x4000]
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}: {crc:08X}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
