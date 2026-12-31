# Adventure Island II (USA): the widescreen hack

This document describes completely the modification of *Adventure Island II (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `adventureisland2wide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used). Its
banks 10 to 13 are left mostly as data: the code used there (the island maps, the objects'
scripts, their removal band) was read from the ROM's bytes with a 6502 disassembler, at the
addresses this document gives.

**Partial: the USA build only.** Every option of the list is here; the other builds (A12) are not,
for want of their ROMs (section 3, "Not here").

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Adventure Island II (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `771C8855` |
| Pack | `adventureisland2-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 11 and 13; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: the last two 8 KiB banks fixed at `$C000`/`$E000`; the reset vector points
  to `JMP $E010`.
- The game's logic runs in its NMI (`$E0CE`): the sprites' DMA from `$0200`, `JSR $E59A`
  (`$E0FD`), the scroll (`$E189`), the logic and the script engine (`$E88C`, at `$E113`), last
  `JSR $E20A` (`$E142`). The main loop waits at `$E0B5` (`LDA $26 / BEQ`) and runs the script
  engine itself only after an NMI that found the last one unfinished (`$26`).
- A round's world: screens of 256 x 256 pixels, 240 shown; the screen at `$B6` plus
  `screen_y x ($8E + 1) + screen_x`, its layout 64 bytes at `$92` plus 64 x the screen (32x32
  metatiles), a metatile's 16 tiles at `$C6`, its attribute byte at `$C2`, in the round's bank
  `$C8`. The camera across is `$B3:$B2`.
- **The objects.** 16 slots: 0 Higgins, 2 and 3 his axes, 4 to 15 the enemies and items (15 also
  tested as an attack against the enemies, `$DDA5`). An object's x is on 16 bits relative to the screen (`$0590` high, `$0610`
  low); `$0600` flags it: bit 0 active, bit 1 shown, bit 7 left of the screen, bit 6 right of it
  (bank 13 `$BD10`). The enemies' scripts (bank 12, run from `$DFE4` for each slot by the object
  loop `$DCF0`) show and hide them (`$A9ED`, `$A9FA`).
- **The stage's list.** Entries of 3 bytes (a 32-pixel column, a place in it, a kind), read ahead
  at `$D9BB` (scrolling right: an entry is made when its column is the camera's plus `$120`) and
  `$D9A3` (scrolling left: less `$20`), made at `$DA38` in a free slot of 4 to 15 (`$EF0A`), its
  list id in `$06D0`. The objects are removed past `[-96, 352)` (bank 13 `$BCD7`).
- **The collisions** take two objects on the screen only (`$FD55`: `$0600 & $FB = 3` for both);
  Higgins' axes and the dinosaurs' attacks are tested at `$DDA5` (slots 2, 3, 15), the enemy's
  touch at `$DDDD` then `$DE9D`.
- **Higgins.** His state `$71` runs a handler from the table at `$F2F6` (5 in play, 7 the end of
  the stage, 8 hit); the energy is `$07D3`, the lives `$07D2`, the blinking after a hit `$07C6`.
  The pad: pressed `$65`, held `$67` (A `$80`, B `$40`, Select `$20`, Start `$10`).
- **The game's debug.** Its flags `$F8` (bit 0 makes Higgins untouchable: `$DEC8`, the tiles
  `$A387`/`$AD35`, starving `$F472`, the pits `$F494`; with them Select in play toggles `$FA`,
  `$F4BB`) are never set in a game. A stage menu sits in bank 11 (`$B4A3`, a state of the handler
  table at `$B428`): the d-pad edits a raw stage id `$D9` by 1 and 16, Start goes there with the
  flags `$DA` put in `$F8`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/adventureisland2.rs`): each margin column read from the
  round's screens, layouts and metatiles. A row is kept only when 28 of its 32 visible columns are
  the round's: the title, the map, the menus and the status bar keep empty margins.
- **The margin** is asked for once, at the reset: the reset vector (`$FFFC`) points to
  `wide_boot`, which does the game's `SEI` and `CLD`, asks for 248 and goes on to `$E012`, 14
  cycles later (two of the waits' polls of `$2002`). Zaxnes asks for it again after a state made
  without the pack is restored.
- **The enemies in the margins** (`margin_enemies`). The objects' margin OM is the host's margin,
  at most 160: the game's tests take `$FF` and `$01` as the only off-screen high bytes of x (the
  sprite build skips `$FE`), so `[-256, 512)`. With OM:
  - the list's read-ahead moves out by OM (`wide_ahead_right` at `$D9BB`, `wide_ahead_left` at
    `$D9A3`);
  - the list's column test (`$DA1D`, `wide_col_match`) takes every column the read-ahead passed
    since the last one, not only its own: without it the entries between the game's column and
    the wide one are never made (the stage's first two enemies were lost);
  - the removal band becomes `[-96 - OM, 352 + OM)` (bank 13 `$BCDE`, `wide_band`);
  - the sprite build (`$E622` start, `$E786` each sprite's x, `wide_spr_x`) places each sprite on
    16 bits: on the screen as the game does, in a margin of OM drawn there, its high byte in
    `WIDE_SPRHI`, past it hidden as the game hides one past the edge. The high bytes are kept per
    sprite page (`$5007` bit 5, the page `$02` declared at `$500C`).
  The flags stay the game's: an object in a margin acts, collides and is shown or hidden by its
  script as the original's off the screen. A margin enemy cannot touch Higgins, who never leaves
  the screen.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry of the stage's
  list (only those: the game's other spawns, `$C027` and `$DFDE`, never sleep) made past the
  game's band (x 352 and up, or below -96: the original never has an object there) waits: the
  object loop's call of its script (`$DD08`, `wide_ai`) is skipped until it reaches the place
  the game makes its enemies at (x below 320 scrolling right, -32 and up scrolling left). It still
  moves with the camera. Its record is its list id: a slot the game reuses for something else is
  never taken for it. Greyed with the tint. The original runs one instruction of an object's
  script a frame (bank 12 `$A131`: the table in bank 7 at `$8012`/`$8014`/`$8016`/`$8018` by
  `$05B0` and the sign of `$0690`, the program counter `$06A0`); an object whose first
  instruction is "hide" (`$25`, `$A9FA`) is never seen as made: the fruits that show themselves
  only when Higgins comes near (round 1-1's banana: made at x 302, hidden the next frame, shown
  at x 190). The pack does that hide alone when it makes one asleep (`first_hides`), its script
  still to run from its first instruction when it wakes; before, the banana showed grey in the
  margin and vanished when it woke.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: at the
  next sprite build its flags, frame, place and list entry are kept in a record (8 at most) and
  the slot is freed as the game frees one. After the game's objects are drawn (`$E654`), each
  record is drawn by the game's own object draw (`$E68B`) in a free slot lent for the draw
  alone, while fewer than 40 sprites are placed (the page holds 47 from `$0244`); a record past
  the band is dropped; at the read-ahead, one that reaches the game's place is made by the game's
  spawn from its list entry, and stays a picture, tried again, while no slot is free.
- **Spawns never lost.** The original tries an entry again at each read-ahead of its column (32
  pixels of scrolling); the wide read-ahead never comes back to it. So with an objects' margin a
  spawn that finds no slot is kept in the reserve (8 records) and tried again at each read-ahead,
  until the game's own column is passed, where the original stops trying it.
- **The reserve** (`margin_reserve`). A spawn of the list in a margin (its column past the
  game's own) leaves two enemy slots free for the game's own spawns; when it cannot, it waits in
  the reserve and is tried again at each read-ahead, made at the latest at the game's own column.
  Checked by a build where every margin spawn waits: the stage's 22 enemies made at the same
  frames and places as without the pack.
- **The sweep's starts.** Another stage or direction, the camera gone back, or a jump of 4
  columns or more ahead starts the sweep again from the game's own column: no entry between is
  made at once.
- **Edge spawns** (`margin_edge_spawns`). The one object the game makes at the screen's edge
  rather than from the list: bank 11 `$A9C3`, while Higgins rides the mount `$40`, in slot 8 at
  x 272, 16 pixels past the right edge. With the option it is made 16 pixels past the wide view's
  edge (one slot, one at a time: capped by the game).
- **Higgins' attacks** (`higgins_attacks_4_3`, off by default). On: his axes (slots 2 and 3, which the
  enemies never take) stay unseen past the screen's edge and are removed at the original's band,
  as the original's. Off: drawn in the margins, removed at the wide band, and the collision test
  (`$FD55`, `wide_hit_gate`) takes an attack (slots 2, 3 and 15, as `$DDA5`) and an enemy in
  the same margin, their x's high bytes equal, so that the game's 8-bit compare of the low bytes
  is right. An axe flies about 80 pixels before it falls, so it reaches a margin only thrown near
  the edge.
- **CPU time.** The enemies' code runs in the NMI, for every sprite. With `no_slowdown` off, the
  sprite build's start asks for 16 lines of overclock without an objects' margin and 48 with one,
  which Zaxnes ends at the main loop's wait (`$E0B5`). Measured without a margin (2400 frames from
  power-on, the same inputs): the frame counter `$6F` 189 as the original's with 16 lines, 185
  with 8, 178 with none.
- **No slowdown** (component `no_slowdown`, on): the NMI's call at `$E0FD` (`JSR $E59A`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the NMI's last call (`$E142`, `JSR $E20A`),
  the frame's logic done: in play only (`$3E` = 0; the map, the title and the menus report
  nothing), the camera across `$B3:$B2` and down the world's y, `$B5` screens of 240 plus `$B4`.
  The camera moves by whole pixels: no fraction.
- **Invincible** (component `invincible`), bytes only: the enemy's touch and the two hurting-tile
  tests (bank 13 `$A37C`, `$AD29`) skipped as during the game's own blinking after a hit (each
  `LDA $07C6` made `LDA #$01`), a rock trips Higgins without costing energy (`$DF47`: `SBC #$02`
  made `SBC #$00`), the energy no longer drains with time (`$D034`: its `DEC` made `NOP`s). The
  pits and the water still kill (the label says so). The game's own untouchable flag (`$F8` bit
  0) is not used: it is the debug's, and turns on its other parts (Select's `$FA` in play).
- **Level select** (component `level_select`): Select in a stage of an island's map (`$D2` below
  `$50`) ends the stage the game's own way (`$F448`, `wide_level`): the music stopped and the
  goal's tune played as the goal sign does (bank 11 `$AAF8`), the goal mode `$3E` = 1 and
  Higgins' state 7. He walks off to the right, the energy left is counted as the bonus, the egg
  room follows and the stage is cleared on the island's map. A held Select ends one stage: the
  test reads the newly pressed byte. The bosses, the egg rooms and the other special rooms
  (`$D2` `$50` and up) are played: a boss is fought (with Invincible, safely). The game's own
  stage menu (bank 11 `$B4A3`) was looked at: it picks a raw stage id and sets the debug flags,
  which turn on the debug's other parts; the pack keeps the game's stage end instead.

Not here, for this game: the other builds (A12): neither the European build nor the Japanese
*Takahashi Meijin no Bouken Jima II* is on the disk (ROMs are never downloaded).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 160 pixels) |
| `invincible` | 1 | off | enemies, their shots, the hurting tiles and rocks harmless, no energy drain; pits and water still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in a stage of the islands' maps clears it |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until the game's own place |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `higgins_attacks_4_3` | 7 | off | the attacks unseen past the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the edge spawn made at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave two slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original (the pack's widescreen is not applied). With it
on at margin 0, or with every option off, the game's logic is the original's; the timing differs
by lag frames (the hack's work and its overclock lines are not cycle-exact), so a movie recorded
without the pack may lose sync (section 5).

## 5. Checks

- The margins in round 1-1 (Fern Island), walking right: the palms, the beach and the sea in both
  margins, joined to the centre without a seam.
- The enemies (M = 128, round 1-1): the stage's entries made at x 421 to 430 instead of 291 to
  303, drawn in the right margin (the first egg at x 321), the ones left behind drawn in the left
  margin down to -126; the same 22 entries as without the pack over 1800 frames, none lost.
- Asleep: an entry made at x 389 asleep until x 319, its script not run; slotless: no slot taken
  before x 313 to 318, the picture drawn by the game's draw (the egg at x 449 of the 512 frame).
- The reserve: the build with every margin spawn waiting makes the 22 entries at the frames and
  places of the original (frames 45 to 1730, x 291 to 303).
- The slots: at most 8 of the 12 enemy slots in use over 3000 frames of round 1-1, with or without
  the margins.
- Invincible: 1500 frames walking right into everything: 3 lives kept and the energy rising
  (without it: a life lost at frame 695).
- Level select: Select at frame 100 of round 1-1: the walk off, the bonus, the egg room
  (`$D2` = `$58`), the stage's square cleared on the map (`$03F8` = `$F0`).
- Smooth scrolling (`SMOOTHLOG`, round 1-1, M = 128): 109 moving frames, offset 0.
- Parity: from power-on, the same inputs, 2400 frames: with the widescreen on at margin 0 and
  `no_slowdown` off, the frame counter `$6F` is the original's (189); the RAM differs by the
  timing of single frames (the title's music, the frame an input lands on). At margin 128 with
  every option off: 190, one lag frame of the original avoided.
- Smooth scrolling again after the y was added (round 1-1, M = 128): 381 moving frames, offset 0.
- Not checked in play: the hurting tiles (no such stage reached by the probe; the two tests are
  the touch's own), the mount `$40`'s edge spawn, the vertical stages' smooth y, and the level
  select in a boss stage (excluded by `$D2`).
- Other builds: none on the disk (A12).

### A. `src/wide.s`

```asm
; Adventure Island II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/adventureisland2.rs): the
; round's screens, from the game's own layouts.
;
; The game's logic runs in its NMI ($E0CE); the main loop waits for it at $E0B5. The margin is
; asked for once, at the reset. The enemies' code below runs each frame in the NMI (hooks of the
; core, their options' bits read by the code); with no objects' margin it gives the game's own
; results. Each aid's code runs only while its option is on.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
RESET_GO        = $E012         ; the reset after its SEI and CLD
NMI_TASK        = $E59A         ; the NMI's call the no_slowdown hook goes on to
NMI_LAST        = $E20A         ; the NMI's last call (its logic done)
CAMERA_X        = $B2           ; the camera across: pixels, high byte
CAMERA_X_HIGH   = $B3
CAMERA_Y        = $B4           ; the camera down: pixels in the screen, screens of 240
CAMERA_Y_HIGH   = $B5
PAD_PRESSED     = $65           ; the buttons pressed this frame (A $80, B $40, Select $20, Start $10)
PAD_SELECT      = $20
PLAYER_STATE    = $71           ; the player's state, the handler $F2E5 runs ($F2F6 table)
STATE_CLEAR     = $07           ; the end of the stage: walks off, bonus, back to the map
GAME_MODE       = $3E           ; 0 in play, 1 the goal reached
STAGE           = $D2           ; the stage ($50 and up: bosses, egg rooms, special rooms)
SOUND           = $FF72         ; plays the sound or tune A (0 stops the music)
TUNE_GOAL       = $52

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFAE, the game's JMP $E010): the game's
; SEI and CLD, the margin asked for, the most the decoder fills (the extension gives the host's
; when it is less), then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (LDA 4,
; BPL 3); this path takes 14 cycles more than the game's JMP, SEI and CLD (the stores 6, four NOP
; 8): the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    NOP
    NOP
    NOP
    JMP      RESET_GO

; No slowdown (the component no_slowdown): the NMI's first call ($E0FD, in place of JSR $E59A):
; nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_TASK

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($E142, in place of
; JSR $E20A), the frame's logic done: the camera the next frame is scrolled to, in play only
; (GAME_MODE 0; the map, the title and the menus report nothing). Across $B3:$B2; down the
; world's y, $B5 screens of 240 plus $B4.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      GAME_MODE
    BNE      @done
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_Y_HIGH          ; y = $B5 x 240 + $B4 = $B5 x 256 - $B5 x 16 + $B4
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO
    LDA      CAMERA_Y_HIGH
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_HI
    LDA      REPORT + 4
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
    LDA      #$05                   ; x and y
    STA      REPORT
@done:
    JMP      NMI_LAST

; Level select (the component level_select): the play state's test of the pause ($F448, in place
; of LDA $75 / CMP #$02). Select pressed in a stage of an island's map ($D2 below $50: not the
; bosses, the egg rooms nor the other special rooms; the game uses Select in play only with its
; debug flags $F8 on, $F4BB, never set in a game) puts the player in the game's own end-of-stage
; state ($71 = 7, the one the goal sign gives at $F46D): he walks off to the right, the energy
; left is counted as the bonus and the stage is cleared on the island's map, as at the stage's
; end. Otherwise the game's two instructions, their flags kept for its BNE.
wide_level:
    LDA      PAD_PRESSED
    AND      #PAD_SELECT
    BEQ      @play
    LDA      STAGE
    CMP      #$50
    BCS      @play
    LDA      #$00                   ; what the goal sign does (bank 11, $AAF8): the music
    JSR      SOUND                  ; stopped, the goal's tune, the goal mode
    LDA      #TUNE_GOAL
    JSR      SOUND
    LDA      #$01
    STA      GAME_MODE
    LDA      #STATE_CLEAR
    STA      PLAYER_STATE
    PLA                             ; the play handler's return, dropped: back to its caller
    PLA
    RTS
@play:
    LDA      $75
    CMP      #$02
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies).
;
; The game keeps an object's x on 16 bits, relative to the screen ($0590 high, $0610 low), and
; flags it in $0600 off the screen (bit 7 left, bit 6 right). Its list of a stage's enemies is
; read ahead by 32-pixel columns: an entry is made when its column is the camera's plus $120
; ($D9BB, scrolling right) or less $20 ($D9A3, scrolling left); the objects are removed past
; [-96, 352) (bank 13, $BCD7). The collisions take only objects on the screen ($FD55: $0600 and
; $FB = 3), and the enemies' scripts show and hide them (bank 12 $A9ED, $A9FA).
;
; The hack moves the read-ahead and the band out by the objects' margin OM (the host's margin,
; at most OM_MAX) and draws the sprites that fall in a margin, their high bytes in WIDE_SPRHI;
; the flags stay the game's, so an object in a margin acts, collides and is hidden by its script
; as the original's off the screen.

WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
.ifndef HACK_LINES
HACK_LINES      = 48            ; the scanlines of CPU time the margins' objects take at most
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 16            ; without the objects' margin: measured, 2400 frames from power-on
                                ; with the same inputs, $6F 189 as the original's (0: 178, 8: 185)
.endif
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n
SPRITE_PAGE     = $02           ; the game's sprite page (OAM DMA from $0200)
WV_LO           = EXT + $201    ; scratch: a sprite's x
WV_HI           = EXT + $202
WV_OM           = EXT + $203    ; the objects' margin of this sprite build
WV_TINT         = EXT + $204    ; the sprite build's object is greyed

OM_MAX          = 160           ; the game's x tests take $FF and $01 as the only off-screen
                                ; high bytes (the sprite build skips $FE): [-256, 512)
OBJ_FLAGS       = $0600
OBJ_X           = $0610
OBJ_XHI         = $0590
OAM_BASE        = $0244         ; the objects' sprites ($0200-$0243: the player's and the HUD)
SPR_PAGE_END    = $BC           ; $0244 + $BC = $0300: past the sprite page
SPR_LIMIT       = $28           ; a record is drawn while fewer sprites than this are placed
                                ; ($0D; the page holds $2F from $0244: room for its sprites)
SPR_BUILD_NEXT  = $E7B0         ; the sprite build's next sprite
BAND_KEEP       = $BD10         ; bank 13: the object kept, its flags set
BAND_REMOVE     = $BD81         ; bank 13: the object removed

; OM: the host's margin, at most OM_MAX; 0 with margin_enemies off or no margin: the original.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   RTS

; The read-ahead scrolling right ($D9BB, in place of LDA $B2 / CLC / ADC #$20 / STA $48 /
; LDA $B3 / ADC #$01): the column of the camera plus $120 plus OM. Returns the high byte in A,
; the low one in $48, as the game's code had them. First the reserve's waiting spawns.
wide_ahead_right:
    LDA      CAMERA_X               ; the game's own column: the camera plus $120
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    ADC      #$01
    JSR      column_of
    LDX      #$01
    JSR      reserve_retry
    JSR      slotless_wake
    JSR      objects_margin
    STA      WV_OMF
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      #$01
    ADC      #$00
    STA      WV_HI
    LDA      CAMERA_X
    CLC
    ADC      WV_LO
    STA      $48
    LDA      CAMERA_X_HIGH
    ADC      WV_HI
    STA      WV_AHI
    JSR      column_of_48           ; this read-ahead's column, for the sweep
    LDX      WV_ORIG                ; a new start sweeps from the game's own column
    DEX
    JSR      sweep_from
    LDA      WV_AHI
    RTS

; The read-ahead scrolling left ($D9A3, in place of LDA $B2 / SEC / SBC #$20 / STA $48 /
; LDA $B3 / SBC #$00): the camera less $20 less OM, the carry clear when it is below 0.
wide_ahead_left:
    LDA      CAMERA_X               ; the game's own column: the camera less $20, 0 below
    SEC
    SBC      #$20
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    SBC      #$00
    BCS      :+
    LDA      #$00
    STA      WV_LO
:   JSR      column_of
    LDX      #$02
    JSR      reserve_retry
    JSR      slotless_wake
    JSR      objects_margin
    STA      WV_OMF
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      CAMERA_X
    SEC
    SBC      WV_LO
    STA      $48
    LDA      CAMERA_X_HIGH
    SBC      #$00
    PHP                             ; the carry for the game's BCS
    STA      WV_AHI
    BCS      :+
    LDA      #$00                   ; below 0: the game's column 0
    STA      WV_AHI
    STA      $48
:   JSR      column_of_48
    LDX      WV_ORIG
    INX
    JSR      sweep_from
    LDA      WV_AHI
    PLP
    RTS

; The band's margin for slot X: OM, but the original's 0 for Higgins' axes (slots 2 and 3)
; with higgins_attacks_4_3, so that an axe is removed where the original removes it.
band_margin:
    CPX      #$02
    BEQ      :+
    CPX      #$03
    BNE      :++
:   LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   JMP      objects_margin

; The removal band, scrolling across (bank 13 $BCDE, in place of LDA $0590,X / BEQ $BD10):
; removed below -96 - OM or from 352 + OM on.
wide_band:
    LDA      OBJ_XHI,X
    BNE      :+
    JMP      BAND_KEEP
:   BMI      @left
    CMP      #$02                   ; 512 and past: past any OM
    BCS      @remove
    JSR      band_margin         ; x - 256 < 96 + OM
    CLC
    ADC      #96
    BCS      @keep                  ; 96 + OM past 255: kept (OM <= 160, x < 512)
    STA      WV_LO
    LDA      OBJ_X,X
    CMP      WV_LO
    BCS      @remove
@keep:
    JMP      BAND_KEEP
@left:
    CMP      #$FF
    BCC      @remove
    JSR      band_margin         ; x + 256 >= 160 - OM (x >= -96 - OM)
    STA      WV_LO
    LDA      #160
    SEC
    SBC      WV_LO
    BCC      @keep                  ; OM past 160: kept
    STA      WV_LO
    LDA      OBJ_X,X
    CMP      WV_LO
    BCS      @keep
@remove:
    JMP      BAND_REMOVE

; The sprite build's start ($E622, in place of LDA #$00 / STA $0D): the high bytes of the last
; build put back to 0, the high bytes kept per sprite page (a lag frame shows the page with the
; ones it was built with), the objects' margin of this build.
wide_spr_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #SPRITE_PAGE           ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    JSR      objects_margin
    STA      WV_OM
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work: HACK_LINES with the objects' margin (the
    BNE      :++                    ; margins' objects), HACK_LINES_0 without (Zaxnes ends them
    LDA      #HACK_LINES_0          ; at the game's wait, $E0B5)
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:
    LDA      WIDE_OPTIONS_HI        ; the sleepers to keep as records
    AND      #OPT_SLOTLESS
    BEQ      :+
    JSR      slotless_capture
:   LDA      #$00
    STA      $0D
    RTS

; A sprite's x ($E786, in place of INY / LDA ($0A),Y): the object's 16-bit x plus the sprite's
; signed offset. On the screen: the game's x; in a margin of OM: drawn there, its high byte set;
; past it: hidden, as the game hides a sprite past the screen's edge. Then the build's next
; sprite. X is the object ($00), $03 the sprite's place in the page.
wide_spr_x:
    LDA      #$00                   ; the tint: an asleep enemy's sprites with margin_freeze_tint
    STA      WV_TINT
    JSR      is_asleep
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   INY
    LDA      ($0A),Y
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      OBJ_X,X
    STA      WV_LO
    LDA      WV_HI
    ADC      OBJ_XHI,X
    STA      WV_HI
    LDX      $03
    CPX      #SPR_PAGE_END          ; past the page's last sprite: nothing more written
    BCS      @next
    LDA      WV_HI
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_LO                  ; left: x - 256 + OM >= 0 ... x >= 256 - OM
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
    STA      WV_HI
    LDA      $00                    ; Higgins' axes (slots 2 and 3, which the enemies never
    CMP      #$02                   ; take: $EF0A) with higgins_attacks_4_3: past the screen's
    BEQ      @attack                ; edge as the original's, unseen
    CMP      #$03
    BNE      @shown
@attack:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @hide
@shown:
    LDA      WV_HI
    STA      WIDE_SPRHI + OAM_BASE - $0200,X
@screen:
    LDA      WV_LO
    STA      OAM_BASE + 3,X
    LDA      WV_TINT
    BEQ      @next
    STA      WIDE_SPRHI + OAM_BASE - $0200 + 1,X
    JMP      @next
@hide:
    LDA      #$F8                   ; hidden as the game hides one: y $F8, its x byte written
    STA      OAM_BASE,X
    LDA      WV_LO
    STA      OAM_BASE + 3,X
@next:
    PLA                             ; the hook's return: on to the build's next sprite
    PLA
    JMP      SPR_BUILD_NEXT

; ---------------------------------------------------------------------------------------------
; Higgins' attacks (higgins_attacks_4_3, on: the original's). Off, his axes and the dinosaurs'
; attacks (slots 2, 3 and 15) are drawn in the margins (wide_spr_x) and hit an enemy there: the
; collision test ($FD4F) takes the pair when both are in the same margin, their x's high bytes
; equal, so that the game's 8-bit compare of the low bytes is right.

OPT_ATTACKS_4_3 = $80           ; bit 7: higgins_attacks_4_3

; The collision's test of the two objects ($FD55, in place of LDA $0600,Y / AND #$FB /
; CMP #$03, its BNE kept): Z set when the pair X (an enemy), Y may collide.
wide_hit_gate:
    LDA      OBJ_FLAGS,Y            ; the game's: both on the screen and shown
    AND      #$FB
    CMP      #$03
    BNE      @margin
    LDA      OBJ_FLAGS,X
    AND      #$FB
    CMP      #$03
    BEQ      @done
@margin:
    LDA      WIDE_OPTIONS           ; attacks reaching the margins
    AND      #OPT_ATTACKS_4_3
    BNE      @no
    JSR      objects_margin
    ORA      #$00
    BEQ      @no
    CPY      #$02
    BEQ      :+
    CPY      #$03
    BEQ      :+
    CPY      #$0F
    BNE      @no
:   LDA      OBJ_FLAGS,Y            ; both shown, active, on the screen's height
    AND      #$3B
    CMP      #$03
    BNE      @no
    LDA      OBJ_FLAGS,X
    AND      #$3B
    CMP      #$03
    BNE      @no
    LDA      OBJ_XHI,X              ; in the same margin
    BEQ      @no
    CMP      OBJ_XHI,Y
    RTS
@no:
    LDA      #$01
@done:
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The one object the game makes at the screen's edge rather
; than from the stage's list: bank 11 $A9C3, while Higgins rides the mount $40, in slot 8 at
; x = 272, 16 pixels past the right edge. With the option it is made 16 pixels past the wide
; view's right edge instead (one slot, one at a time: capped by the game).

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns

; Its x's low byte (bank 11 $A9D8, in place of LDA #$10 / STA $0610,X).
wide_edge_low:
    JSR      edge_margin
    CLC
    ADC      #$10
    STA      OBJ_X,X
    RTS

; Its x's high byte (bank 11 $A9E3, in place of LDA #$01 / STA $0590,X).
wide_edge_high:
    JSR      edge_margin
    CLC
    ADC      #$10
    LDA      #$01
    ADC      #$00
    STA      OBJ_XHI,X
    RTS

; The push: OM with margin_edge_spawns on, 0 otherwise.
edge_margin:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    JMP      objects_margin
:   RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve). A spawn of the list in a margin (its column past the game's own)
; leaves RES_KEEP of the enemy slots free for the game's own spawns: when it cannot, it waits in
; the reserve, tried again at each read-ahead, and is made at the latest at the column the game
; makes it at, as the original does (its slot then the game's, free or not).

WV_ORIG         = EXT + $220    ; the game's own column of this read-ahead
WV_RSTAGE       = EXT + $221    ; the stage ($D2) and direction (1 right, 2 left) of the records
WV_RDIR         = EXT + $222
WV_RIX          = EXT + $223    ; the record being tried
WV_NEW          = EXT + $224    ; the sweep starts again (another stage or direction)
WV_PREV         = EXT + $225    ; the sweep: the last read-ahead's column
WV_CUR          = EXT + $226    ; the game's column of the last read-ahead ()
WV_EST          = EXT + $227    ; this read-ahead's column, worked out ahead of the game
WV_AHI          = EXT + $248    ; this read-ahead's high byte
WV_OMF          = EXT + $249    ; this read-ahead's OM (0: the game's own test)
WV_ECOL         = EXT + $24A    ; the column of the entry being made
WV_LISTING      = EXT + $24B    ; the game's spawn runs for an entry of the list
WV_RID          = EXT + $228    ; RES_SIZE records: the list id (0: free), the entry's pointer,
WV_RLO          = EXT + $230    ; its column
WV_RHI          = EXT + $238
WV_RCOL         = EXT + $240
RES_SIZE        = 8
.ifndef RES_KEEP
RES_KEEP        = 2             ; (a test build sets 11: every margin spawn waits)
.endif
OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
WIDE_OPTIONS_HI = EXT + $01D
SCROLL_DIR      = $7E           ; bits 0-1: 1 scrolling right, 2 left (the read-ahead's side)
LIST_ID         = $ED           ; the game's list id and entry pointer at its spawn ($DA38)
LIST_PTR        = $00
LIST_SPAWN      = $DA38
MAP_BANK        = $FF6F         ; maps bank A at register X

; The column of the 16-bit place A:WV_LO, as $D9D2 makes it (taken as $FF from page $20 on,
; where the game clamps to the stage's end), into WV_ORIG.
column_of:
    JSR      column_a
    STA      WV_ORIG
    RTS

column_a:
    CMP      #$20
    BCC      :+
    LDA      #$FF
    RTS
:   STA      WV_HI
    LDA      WV_LO
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    RTS

; The column of this read-ahead (WV_AHI:$48 before the game's shift), into WV_EST.
column_of_48:
    LDA      $48
    STA      WV_LO
    LDA      WV_AHI
    JSR      column_a
    STA      WV_EST
    RTS

; The sweep's start: the columns past WV_PREV up to the game's own are tried this read-ahead.
; A new start (another stage or direction, or the camera gone back) sweeps from X (the game's
; own column, one before); otherwise from the last read-ahead's column.
sweep_from:
    LDA      WV_NEW
    BNE      @new
    LDA      WV_RDIR
    CMP      #$01
    BNE      @left
    LDA      WV_EST                 ; right: gone back (below the last column) or jumped
    SEC                             ; ahead (4 columns or more): a new start
    SBC      WV_CUR
    BCC      @new
    CMP      #$04
    BCS      @new
    BCC      @last
@left:
    LDA      WV_CUR                 ; left: the same the other way
    SEC
    SBC      WV_EST
    BCC      @new
    CMP      #$04
    BCS      @new
@last:
    LDA      WV_CUR
    STA      WV_PREV
    RTS
@new:
    STX      WV_PREV
    LDA      #$00
    STA      WV_NEW
    RTS

; The list's column test ($DA1D, in place of LDA ($00),Y / CMP $48): Z set to make the entry.
; Without a margin, the game's own test (its column is the read-ahead's). With one, every column
; the read-ahead passed since the last: (WV_PREV, $48] scrolling right, [$48, WV_PREV) left,
; and the read-ahead's own.
wide_col_match:
    LDA      $48
    STA      WV_CUR
    LDA      (LIST_PTR),Y
    CMP      $48
    BEQ      @done                  ; the game's own match
    STA      WV_LO
    LDA      WV_OMF
    BEQ      @no                    ; no margin: the game's test
    LDA      WV_RDIR
    CMP      #$01
    BNE      @left
    LDA      WV_PREV                ; right: WV_PREV < col < $48
    CMP      WV_LO
    BCS      @no
    LDA      WV_LO
    CMP      $48
    BCS      @no
    BCC      @yes
@left:
    LDA      $48                    ; left: $48 < col < WV_PREV
    CMP      WV_LO
    BCS      @no
    LDA      WV_LO
    CMP      WV_PREV
    BCS      @no
@yes:
    LDA      #$00                   ; Z set
    RTS
@no:
    LDA      #$01                   ; Z clear
@done:
    RTS

; The free enemy slots (4-15), in A.
free_slots:
    LDY      #$00
    LDX      #$04
:   LDA      OBJ_FLAGS,X
    BNE      :+
    INY
:   INX
    CPX      #$10
    BNE      :--
    TYA
    RTS

; The list's spawn ($DA23, in place of JSR $DA38). A margin's spawn waits in the reserve
; when the slots are short (margin_reserve). Any spawn that finds no slot with an objects' margin
; is kept in the reserve too: the original tries an entry again at each read-ahead of its column,
; which the wide read-ahead never makes again.
wide_spawn_try:
    JSR      is_record              ; a slotless sleeper's entry: it is there already
    BNE      :+
    RTS
:   LDY      #$00                   ; the entry's column
    LDA      (LIST_PTR),Y
    STA      WV_ECOL
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @try
    LDA      WV_ECOL
    CMP      WV_ORIG
    BEQ      @try                   ; the game's own column
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCC      store_record
@try:
    JSR      list_spawn
    BNE      @done                  ; made (or there already)
    LDA      WV_OMF
    BNE      store_record           ; no slot: tried again at the next read-ahead
@done:
    RTS

; Keeps entry LIST_ID (column WV_ECOL) in the reserve, once.
store_record:
    LDX      #RES_SIZE - 1          ; already waiting?
:   LDA      WV_RID,X
    CMP      LIST_ID
    BEQ      @done
    DEX
    BPL      :-
    LDX      #RES_SIZE - 1          ; a free record
:   LDA      WV_RID,X
    BEQ      @store
    DEX
    BPL      :-
    RTS                             ; the reserve full: not kept
@store:
    LDA      LIST_ID
    STA      WV_RID,X
    LDA      LIST_PTR
    STA      WV_RLO,X
    LDA      LIST_PTR + 1
    STA      WV_RHI,X
    LDA      WV_ECOL
    STA      WV_RCOL,X
    LDA      STAGE
    STA      WV_RSTAGE
    LDA      SCROLL_DIR
    AND      #$03
    STA      WV_RDIR
@done:
    RTS

; The game's spawn of entry LIST_ID (pointer LIST_PTR), marked as a list's spawn (the sleep
; applies to these only): Z clear when a slot holds the entry after it.
list_spawn:
    LDA      #$01
    STA      WV_LISTING
    JSR      LIST_SPAWN
    LDA      #$00
    STA      WV_LISTING
    LDX      #$0F
:   LDA      OBJ_FLAGS,X
    BEQ      :+
    LDA      OBJ_LIST_ID,X
    CMP      LIST_ID
    BEQ      @made
:   DEX
    CPX      #$03
    BNE      :--
    LDA      #$00                   ; Z set: not made
    RTS
@made:
    LDA      #$01                   ; Z clear
    RTS

; The reserve's waiting spawns, at a read-ahead scrolling in direction X (1 right, 2 left), the
; game's own column in WV_ORIG: dropped with another stage or direction; made when the slots
; allow it or at the game's own column.
reserve_retry:
    LDA      STAGE
    CMP      WV_RSTAGE
    BEQ      :++
    LDA      #$00                   ; another stage: the slotless sleepers dropped too
    LDY      #SL_SIZE - 1
:   STA      WV_SID,Y
    DEY
    BPL      :-
    BMI      @clear
:   CPX      WV_RDIR
    BEQ      @try
@clear:
    STX      WV_RDIR
    STX      WV_NEW                 ; the sweep starts again (sweep_from)
    LDA      STAGE
    STA      WV_RSTAGE
    LDA      #$00
    LDX      #RES_SIZE - 1
:   STA      WV_RID,X
    DEX
    BPL      :-
    RTS
@try:
    LDX      #RES_SIZE - 1
@next:
    LDA      WV_RID,X
    BEQ      @skip
    STX      WV_RIX
    LDA      WV_RCOL,X              ; at the game's own column (or past it): made
    CMP      WV_ORIG
    BEQ      @make
    LDA      WV_RDIR
    CMP      #$01
    BNE      @leftward
    LDA      WV_RCOL,X
    CMP      WV_ORIG
    BCC      @make
    BCS      @room
@leftward:
    LDA      WV_ORIG
    CMP      WV_RCOL,X
    BCC      @make
@room:
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCC      @kept
@make:
    LDX      WV_RIX
    LDA      WV_RID,X
    STA      LIST_ID
    LDA      WV_RLO,X
    STA      LIST_PTR
    LDA      WV_RHI,X
    STA      LIST_PTR + 1
    LDA      #$00
    STA      WV_RID,X
    LDX      #$06                   ; the list's bank at $8000, as $D9E1 maps it
    LDA      #$08
    JSR      MAP_BANK
    JSR      list_spawn
    BNE      @kept                  ; made
    LDX      WV_RIX                 ; no slot: kept until the game's column is passed, as the
    LDA      WV_RDIR                ; original stops trying it then
    CMP      #$01
    BNE      :+
    LDA      WV_RCOL,X
    CMP      WV_ORIG
    BCC      @kept                  ; right: passed
    BCS      @again
:   LDA      WV_ORIG
    CMP      WV_RCOL,X
    BCC      @kept                  ; left: passed
@again:
    LDA      LIST_ID
    STA      WV_RID,X
@kept:
    LDX      WV_RIX
@skip:
    DEX
    BPL      @next
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An enemy of the list made past the
; game's band ([-96, 352): the original never has one there) waits, its script not run, until it
; reaches the place the game makes its enemies at (x below 320 scrolling right, -32 and up
; scrolling left); its sprites greyed with the tint. Its record is the list entry's id ($06D0):
; a slot the game reuses for something else (a shot, a fruit) is never asleep.

WV_SLEEP        = EXT + $210    ; per slot: the list id of an asleep enemy, 0 awake
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OBJ_LIST_ID     = $06D0
OBJ_AI          = $DFE4         ; the object's script (bank 12), for slot $7F

; The list's spawn (DBC8, in place of LDA #$03 / STA $0600,X): the game's store, then asleep
; when made past the band with margin_freeze on.
wide_spawned:
    LDA      #$03
    STA      OBJ_FLAGS,X
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      WV_LISTING             ; a spawn of the stage's list only (not $C027, $DFDE)
    BEQ      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      OBJ_XHI,X
    BEQ      @done
    BMI      @left
    CMP      #$02
    BCS      @asleep
    LDA      OBJ_X,X                ; right: 352 and up
    CMP      #$60
    BCC      @done
    BCS      @asleep
@left:
    CMP      #$FF                   ; left: below -96
    BCC      @asleep
    LDA      OBJ_X,X
    CMP      #$A0
    BCS      @done
@asleep:
    LDA      OBJ_LIST_ID,X
    STA      WV_SLEEP,X
    LDA      LIST_PTR               ; its list entry, for a slotless sleeper
    STA      WV_ELO,X
    LDA      LIST_PTR + 1
    STA      WV_EHI,X
    JSR      first_hides
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @done
    LDA      #$01
    STA      WV_CAPTURE,X
@done:
    RTS

; An asleep enemy as the original has it after its first frame. The original runs one instruction
; of the object's script a frame (bank 12 $A131: the script's table in bank 7 at $8012, $8014,
; $8016 or $8018 by $05B0 and the sign of $0690, its program counter $06A0); an object whose first
; instruction is "hide" ($25, $A9FA: $0600 bit 1 cleared) is never seen as made, a fruit that
; shows itself only when Higgins comes near (round 1-1's banana, owner's movie 2026-12-29). The
; asleep one does not run it, so the hide is done here, alone: the script is still to run from
; its first instruction when it wakes, which hides it again. Nothing else of the script is read.
WV_PX           = EXT + $2D0    ; the slot of first_hides
SCRIPT_ID       = $0690
SCRIPT_PC       = $06A0
SCRIPT_ALT      = $05B0
OP_HIDE         = $25

first_hides:
    STX      WV_PX
    LDA      $10
    PHA
    LDA      $11
    PHA
    LDX      #$06                   ; the scripts' bank at $8000, as $A136 maps it
    LDA      #$07
    JSR      MAP_BANK
    LDX      WV_PX
    LDY      #$00                   ; the table's pointer: $8012 + 2 x (alt, sign), as $A13F
    LDA      SCRIPT_ALT,X
    BEQ      :+
    LDY      #$04
:   LDA      SCRIPT_ID,X
    BPL      :+
    INY
    INY
:   LDA      $8012,Y
    STA      $10
    LDA      $8013,Y
    STA      $11
    LDA      SCRIPT_ID,X            ; the script's pointer ($A187)
    ASL      A
    TAY
    LDA      ($10),Y
    PHA
    INY
    LDA      ($10),Y
    STA      $11
    PLA
    STA      $10
    LDY      SCRIPT_PC,X            ; its first instruction
    LDA      ($10),Y
    CMP      #OP_HIDE
    BNE      :+
    LDA      OBJ_FLAGS,X
    AND      #$FD
    STA      OBJ_FLAGS,X
:   LDX      #$06                   ; the list's bank back, as the spawn maps it ($DC07)
    LDA      #$08
    JSR      MAP_BANK
    PLA
    STA      $11
    PLA
    STA      $10
    LDX      WV_PX
    RTS

; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). An asleep enemy gives its slot back: at the next
; sprite build its picture (flags, frame, place) is kept in a record, the slot freed as the game
; frees one ($BD81). Each sprite build draws the records through the game's own object draw
; ($E68B), in a free slot lent for the draw alone and freed again; a record past the band is
; dropped, as the game drops the object; at the read-ahead, one that reaches the place the game
; makes its enemies at is made in a slot by the game's spawn, from its list entry.

OPT_SLOTLESS    = $04           ; bit 10 (the options' second byte): margin_freeze_slotless
WV_CAPTURE      = EXT + $250    ; per slot: to keep as a record at the next build
SL_SIZE         = 8
WV_SID          = EXT + $260    ; the records: the list id (0: free),
WV_SPLO         = EXT + $268    ; the entry's pointer,
WV_SPHI         = EXT + $270
WV_SWXLO        = EXT + $278    ; the x in the stage (the screen's plus the camera's),
WV_SWXHI        = EXT + $280
WV_SY           = EXT + $288    ; the y, its high byte,
WV_SYHI         = EXT + $290
WV_SFRAME       = EXT + $298    ; the frame ($0630) and flags ($0600)
WV_SFLAGS       = EXT + $2A0
WV_SIX          = EXT + $2A8    ; the record being drawn
WV_SLOT         = EXT + $2A9    ; the slot lent
WV_SIDE         = EXT + $2AA    ; the record's off-screen flag ($80 left, $40 right)
WV_ELO          = EXT + $2B0    ; per slot: its list entry's pointer
WV_EHI          = EXT + $2C0
OBJ_Y           = $0620
OBJ_YHI         = $05A0
OBJ_FRAME       = $0630
OBJ_ACTIVE      = $0710
OBJ_DRAW        = $E68B         ; the game's draw of object X

; Is entry LIST_ID a record? Z set when it is.
is_record:
    LDX      #SL_SIZE - 1
:   LDA      WV_SID,X
    BEQ      :+
    CMP      LIST_ID
    BEQ      @yes
:   DEX
    BPL      :--
    LDA      #$01
@yes:
    RTS

; At the sprite build's start: the sleepers to keep as records, their slots freed.
slotless_capture:
    LDX      #$04
@slot:
    LDA      WV_CAPTURE,X
    BEQ      @next
    LDA      #$00
    STA      WV_CAPTURE,X
    JSR      is_asleep              ; still the same, still asleep
    BEQ      @next
    STX      WV_SLOT
    LDY      #SL_SIZE - 1           ; a free record
:   LDA      WV_SID,Y
    BEQ      @keep
    DEY
    BPL      :-
    BMI      @restore               ; none: it stays a sleeper in its slot
@keep:
    LDA      WV_SLEEP,X
    STA      WV_SID,Y
    LDA      WV_ELO,X
    STA      WV_SPLO,Y
    LDA      WV_EHI,X
    STA      WV_SPHI,Y
    LDA      OBJ_X,X
    CLC
    ADC      CAMERA_X
    STA      WV_SWXLO,Y
    LDA      OBJ_XHI,X
    ADC      CAMERA_X_HIGH
    STA      WV_SWXHI,Y
    LDA      OBJ_Y,X
    STA      WV_SY,Y
    LDA      OBJ_YHI,X
    STA      WV_SYHI,Y
    LDA      OBJ_FRAME,X
    STA      WV_SFRAME,Y
    LDA      OBJ_FLAGS,X
    AND      #$3F
    STA      WV_SFLAGS,Y
    LDA      #$00                   ; the slot freed, as $BD81 frees one
    STA      OBJ_FLAGS,X
    STA      OBJ_LIST_ID,X
    STA      OBJ_ACTIVE,X
    STA      WV_SLEEP,X
@restore:
    LDX      WV_SLOT
@next:
    INX
    CPX      #$10
    BNE      @slot
    RTS

; After the game's objects are drawn ($E654, in place of LDA #$00 / STA $00): the records, each
; in a lent free slot; a record past the band dropped.
wide_slotless_draw:
    LDX      #SL_SIZE - 1
@record:
    STX      WV_SIX
    LDA      WV_SID,X
    BEQ      @next
    LDA      WV_SWXLO,X             ; its screen x
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_SWXHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    BEQ      @draw                  ; on the screen: drawn (it wakes at the read-ahead)
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      #$80                   ; left: kept from -96 - OM ($BCF2)
    STA      WV_SIDE
    LDA      #160
    SEC
    SBC      WV_OM
    BCC      @draw
    CMP      WV_LO
    BEQ      @draw
    BCC      @draw
    BCS      @drop
@right:
    LDA      #$40                   ; right: kept below 352 + OM
    STA      WV_SIDE
    LDA      WV_OM
    CLC
    ADC      #96
    BCS      @draw
    CMP      WV_LO
    BEQ      @drop
    BCS      @draw
@drop:
    LDA      #$00
    STA      WV_SID,X
    BEQ      @next
@draw:
    JSR      lend_slot
@next:
    LDX      WV_SIX
    DEX
    BPL      @record
    LDA      #$00
    STA      $00
    RTS

; Draws record WV_SIX (screen x WV_HI:WV_LO) in a free slot, then frees it again.
lend_slot:
    LDA      $0D                    ; the sprites placed: room left in the page for the record
    CMP      #SPR_LIMIT
    BCC      :+
    RTS
:   LDY      #$04
:   LDA      OBJ_FLAGS,Y
    BEQ      :+
    INY
    CPY      #$10
    BNE      :-
    RTS                             ; no free slot: not drawn this frame
:   STY      WV_SLOT
    LDX      WV_SIX
    LDA      WV_SFLAGS,X
    LDY      WV_HI
    BEQ      :+
    ORA      WV_SIDE
:   LDY      WV_SLOT
    STA      OBJ_FLAGS,Y
    LDA      WV_SID,X
    STA      OBJ_LIST_ID,Y
    STA      WV_SLEEP,Y             ; drawn asleep (the tint)
    LDA      WV_SY,X
    STA      OBJ_Y,Y
    LDA      WV_SYHI,X
    STA      OBJ_YHI,Y
    LDA      WV_SFRAME,X
    STA      OBJ_FRAME,Y
    LDA      WV_LO
    STA      OBJ_X,Y
    LDA      WV_HI
    STA      OBJ_XHI,Y
    LDX      WV_SLOT
    JSR      OBJ_DRAW
    LDX      WV_SLOT
    LDA      #$00
    STA      OBJ_FLAGS,X
    STA      OBJ_LIST_ID,X
    STA      WV_SLEEP,X
    RTS

; At the read-ahead: the records that reach the place the game makes its enemies at made in a
; slot by its spawn, from their list entry (the list's bank mapped first).
slotless_wake:
    LDX      #SL_SIZE - 1
@record:
    LDA      WV_SID,X
    BEQ      @next
    STX      WV_SIX
    LDA      WV_SWXLO,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_SWXHI,X
    SBC      CAMERA_X_HIGH
    BEQ      @wake
    CMP      #$01
    BNE      @left
    LDA      WV_LO                  ; right: below 320
    CMP      #$40
    BCC      @wake
    BCS      @next
@left:
    CMP      #$FF
    BNE      @next
    LDA      WV_LO                  ; left: -32 and up
    CMP      #$E0
    BCC      @next
@wake:
    LDA      WV_SID,X
    STA      LIST_ID
    LDA      WV_SPLO,X
    STA      LIST_PTR
    LDA      WV_SPHI,X
    STA      LIST_PTR + 1
    LDA      #$00
    STA      WV_SID,X
    LDX      #$06
    LDA      #$08
    JSR      MAP_BANK
    JSR      list_spawn
    BNE      @made
    LDX      WV_SIX                 ; no slot: still a picture, tried again
    LDA      LIST_ID
    STA      WV_SID,X
@made:
    LDX      WV_SIX
@next:
    DEX
    BPL      @record
    RTS

; Is slot X asleep? Z clear when it is (and still the same enemy).
is_asleep:
    LDA      WV_SLEEP,X
    BEQ      :++                    ; awake: Z set
    CMP      OBJ_LIST_ID,X
    BNE      :+
    LDA      #$01                   ; asleep: Z clear
    RTS
:   LDA      #$00                   ; the slot holds something else: Z set
:   RTS

; The object loop's call of the script ($DD08, in place of JSR $DFE4): not run while asleep; an
; asleep enemy wakes at the game's own band of spawns.
wide_ai:
    LDX      $7F
    LDA      WV_SLEEP,X
    BEQ      @run
    CMP      OBJ_LIST_ID,X
    BNE      @wake                  ; the slot holds something else
    LDA      OBJ_XHI,X
    BEQ      @wake
    BMI      @left
    CMP      #$01
    BNE      @sleep
    LDA      OBJ_X,X                ; right: awake below 320
    CMP      #$40
    BCC      @wake
@sleep:
    RTS
@left:
    CMP      #$FF
    BNE      @sleep
    LDA      OBJ_X,X                ; left: awake from -32 on
    CMP      #$E0
    BCC      @sleep
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JMP      OBJ_AI

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Adventure Island II (USA) widescreen hack pack.

Usage: python -I tools/build.py <Adventure Island II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/adventureisland2.rs).
"""

NAME = 'Adventure Island II (USA) widescreen'
SOURCE_CRC = 0x771C8855         # Adventure Island II (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x771C8855: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes). The reset vector: the reset
# goes through the hack's code first (the margin asked for once, the reset's wait ending on the
# game's own cycle). The enemies' hooks below run their code each frame, in the NMI.
HOOKS = [
    (0xFFFC, 'ae ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the list's read-ahead scrolling right and left, the removal band across
    # (bank 13), the sprite build's start and its sprites' x.
    (0xD9BB, 'a5 b2 18 69 20 85 48 a5 b3 69 01', lambda s: jsr(s['wide_ahead_right'])),
    (0xD9A3, 'a5 b2 38 e9 20 85 48 a5 b3 e9 00', lambda s: jsr(s['wide_ahead_left'])),
    # The list's column test (LDA ($00),Y / CMP $48, its BNE kept): every column the read-ahead
    # passed, not only its own, or the entries between the game's column and the wide one are
    # never made (the stage's first two enemies were lost).
    (0xDA1D, 'b1 00 c5 48', lambda s: jsr(s['wide_col_match'])),
    ((13, 0xBCDE), 'bd 90 05 f0 2d', lambda s: jmp(s['wide_band'])),
    (0xE622, 'a9 00 85 0d', lambda s: jsr(s['wide_spr_start'])),
    (0xE786, 'c8 b1 0a', lambda s: jsr(s['wide_spr_x'])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the list's spawn
    # (LDA #$03 / STA $0600,X), the object loop's call of the script (JSR $DFE4).
    (0xDBC8, 'a9 03 9d 00 06', lambda s: jsr(s['wide_spawned'])),
    # The reserve (margin_reserve, its bit read by the code): the read-ahead's spawn (JSR $DA38).
    (0xDA23, '20 38 da', lambda s: jsr(s['wide_spawn_try'])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the one object made at the
    # screen's edge (bank 11, mount $40), its x's low and high bytes.
    ((11, 0xA9D8), 'a9 10 9d 10 06', lambda s: jsr(s['wide_edge_low'])),
    ((11, 0xA9E3), 'a9 01 9d 90 05', lambda s: jsr(s['wide_edge_high'])),
    # Higgins' attacks (higgins_attacks_4_3, its bit read by the code): the collision's test of
    # the two objects' flags (both on the screen), then on to the game's compare at $FD67.
    (0xFD55, 'b9 00 06 29 fb c9 03 d0 65 bd 00 06 29 fb c9 03 d0 5c',
     lambda s: jsr(s['wide_hit_gate']) + bytes.fromhex('d0 69 4c 67 fd')),
    (0xDD08, '20 e4 df', lambda s: jsr(s['wide_ai'])),
    # Slotless sleepers (margin_freeze_slotless, its bit read by the code): after the game's
    # objects are drawn (LDA #$00 / STA $00), the records' pictures.
    (0xE654, 'a9 00 85 00', lambda s: jsr(s['wide_slotless_draw'])),
]
# The game's code the hack relies on: (place, length): the reset's jump and start, the NMI's calls
# around the aids' hooks.
CHECKS = [(0xFFAE, 0x03), (0xE010, 0x14), (0xE59A, 0x03), (0xE20A, 0x03), (0xE100, 0x03),
          (0xE145, 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's first call (JSR $E59A): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE0FD, '20 9a e5', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $E20A), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xE142, '20 0a e2', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the touch of an enemy or its shot and the hurting tiles (bank 13,
    # twice) skipped as during the game's own blinking after a hit (each test of $07C6 made a
    # constant), a rock trips without costing energy (SBC #$02 made SBC #$00), and the energy no
    # longer drains with time (its DEC made NOPs). The pits and the water still kill.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        (0xDEBE, 'ad c6 07', 'a9 01 ea'),
        # The hurting tiles (bank 13): the same test of the blinking, twice.
        ((13, 0xA37C), 'ad c6 07', 'a9 01 ea'),
        ((13, 0xAD29), 'ad c6 07', 'a9 01 ea'),
        (0xDF47, 'e9 02', 'e9 00'),
        (0xD034, 'ce d3 07', 'ea ea ea'),
    ]),
    # Level select: Select in play ends the stage the game's own way (src/wide.s wide_level).
    ('level_select', 'Level select (Select in play clears the stage)',
     'Choix du niveau (Select en jeu finit le stage)', [
        (0xF448, 'a5 75 c9 02', lambda s: jsr(s['wide_level'])),
    ]),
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
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again at their columns.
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
