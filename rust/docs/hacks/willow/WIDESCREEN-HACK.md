# Willow: the widescreen hack

This document describes completely the modification of *Willow* that Zaxnes ships as built-in hack
packs, one for the USA build, one for the European build (PAL), one for the Japanese build. The
appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces.

Studied from the disassembly in `willowwide/disasm/lb-local` (`SOURCE.txt`): a local disassembly
that rebuilds the ROM byte for byte. Its `ram.inc` and `HANDOFF.md` swap across and down: `$42` is
the screen across and `$43` the screen down, `$25` the scroll across and `$24` the scroll down,
`$CE` Willow's x and `$CC` his y (the NMI writes `$25` first to `$2005`, `$C0BB`; the scroll up and
down wraps at 240, `$DBE6`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Willow (USA)*, MMC1, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `103E7E7F` |
| Packs | `willow-widescreen.zxpk` (NTSC), `willow-europe-widescreen.zxpk` (PAL), `willow-japan-widescreen.zxpk` (NTSC); format 2, MMC1 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (7, at `$C000`) and in banks 5 and 6; nothing in the game's free space, the ROM keeps its size |
| Other builds | *Willow (Europe)* `D9323EE6` (the USA's code at every place the hack uses, PAL); *Willow (Japan)* `752743EC` (its fixed bank shifted: the play frame's wait `$E04E`, the scroll's `$DDEF`, the continue's tail `$DF4D`; bank 6's restart places `$B8CF`) |

## 2. The game

- MMC1: 16 KiB banks at `$8000`, bank 7 fixed at `$C000` (`$C1A7` selects a bank, `$C17A` keeps
  it in `$35`). Bank 6 holds Willow's code (`$8000`, called by the play frame), bank 5 the objects'
  (`$8800` jump table), bank 4 the sprite builder, banks 2 and 3 the map.
- The main loop (`$DEA9`) calls the play frame (`$DF27`: the special screens' events `$DF4C`, the
  player `$8000`, the screen edges `$DB7C`, the objects, the sprites) and waits for the NMI at
  `$C12D` (`LDA #1 / STA $22`, then `$C131`: `LDA $22 / BNE`, the idle loop). The NMI (`$C080`)
  does the frame's PPU work when `$22` is set, writes the scroll (`$C0BB`), reads the pads
  (`$C0D0`, `JSR $C20F`: held `$27`, pressed `$29`; A `$80`, B `$40`, Select `$20`, Start `$10`, Up
  8, Down 4, Left 2, Right 1), then plays the sound (`$C0EB`, `JSR $C0F5`).
- **The world** is a grid of 32 x 32 screens (`$42` across, `$43` down), one shown at a time. As
  Willow reaches an edge (`$DB7C`: `$CC` = `$18` or `$D8`, `$CE` = `$10` or `$F0`) the game scrolls to
  the next screen, 4 pixels a frame, the player moving with it: up and down (`$DBBB`, `$DC06`) the
  next screen is drawn a metatile row at a time into the same nametable, ring of 30 rows; across
  (`$DC55`, `$DC81`) it is drawn whole into the other nametable (vertical mirroring: screen x even
  in `$2000`, odd in `$2400`, `$DA42`), then scrolled to. `$20` bit 0 follows `$42` bit 0
  (`$DCD7`).
- **A screen** (`$DA52`, `$DAA4`): bank 3 `$B800` + 64 y + 2 x holds two bytes, the first (times 4)
  a page offset of the screen's blocks, the second its descriptor, `$8000` + 64 n in bank 2 (rows
  below `$1D`) or bank 3. A descriptor is 8 x 8 blocks of 32 x 32 pixels; a block n is four
  metatiles at bank 3 ((`$90` + n >> 6 + the page offset) << 8) | (n << 2): top left, top right,
  bottom left, bottom right. Metatile m is the tiles 4 (m & `$3F`) + 0 (top left), 1 (bottom left),
  2 (top right), 3 (bottom right) (`$D93A`), its sub-palette m >> 6 (`$D95D`). Its collision type
  is the byte `$18` pages further (`$C439`); Willow walks on type 0 only (`$832D`). A screen is 16 x
  15 metatiles, the whole nametable.
- **The background's look**: its CHR bank (`$53`, `$C1DB`) and palette (`$2F`, `$C6B0`) change as
  Willow enters some screens (`$9DC9`, bank 6, at each change of screen: the table at `$9E66`, screen
  down and across, `$9EBD` an index into `$9EE9`, three bytes a row: CHR bank, palette, music; then
  the table at `$9F74`, a palette at `$9F85`). Elsewhere the screen keeps the look Willow brought.
- **The objects**: 24 slots (`$0300` the kind, `$0480` y, `$04B0` x, 8-bit screen coordinates, no
  page), 0-7 Willow's, 8-23 the enemies. At each change of screen `$DCF1` clears all of them
  (`JSR $C394`), then `$DD31` makes the new screen's from its list (`$52`, the map's byte `$400`
  past `$51`, bank 5 `$8000` + 32 y + x; bank 5 `$AF12`: spawners at the screen's border, `$B028`,
  which make the enemies at their places in it, `$880F`, `$8CF4`). An object exists only while its
  screen is the one in play.
- **The life**: the damage of a frame is added to `$79` and taken from the life `$7B` by `$F44D`
  each frame (`$F469`: Willow dies at 0). The additions: an enemy's touch and shots (`$D470`, with
  the area's extra by `$51` bits 3-4, `$D465`), a hit an enemy's own code deals (bank 5 `$ACBA`), the
  poison tiles (bank 6 `$84B6`, one every other frame without the item `$42`) and the hurting places
  (bank 6 `$8592`, while `$55` is 1). The test at `$D477` compares the life with the damage first; a hit sets the blinking
  `$C7` (`$D496`).
- **The restart places**: a continue (`$B871`, bank 6) puts Willow at one of 8 screens (`$B90C`:
  screen down, across) chosen by the story's flags (`$B8C4`), at y `$89`, x `$98`; the title's
  continue then runs `$DE44`: the screen's tables (`$9DC9`), the screen drawn (`$DEF3`), the status
  box (`$F000`), the play loop (`$DEA9`). The game's own changes of place (`$E03C`, `$DFD9`) start
  the play loop again on an empty stack (`$E03F`).

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/willow.rs`) builds, for each nametable row, the screens left
  and right of the one the centre shows, as `$DA52` / `$DAA4` read the map (the model checked
  against the nametable of the first screen: 912 of 960 tiles and 228 of 240 attribute cells, the
  others the status box). For each row it takes the screen at the row's left edge (the one in play
  when the PPU's nametable is its own, the one before it while scrolling right into it) and the
  screen row of the grid (the one in play, the one above or below it while the camera scrolls
  between two) whose tiles at least 24 of the centre's 32 columns show (the status box in the top
  left covers 8). A neighbour shows only when the game would scroll to it, or its picture goes on
  across the edge, in the same look: a metatile row open (type 0) on both sides of the common edge,
  or the two edge columns the same metatiles on at least 8 of their 15 rows (not one kind of tile
  all along, a wall that would match anything: 11 closed edges of the map, cliffs and forests that
  continue); and the tables of `$9DC9` keeping the CHR bank and the palette of the frame when
  Willow enters it. The CHR banks 0-2 count as one: the game cycles them 0, 1, 0, 2 while a wave of
  enemies is under way (`$55`, `$E117`-`$E137`) and `$DCF1` makes any of them 0 when Willow leaves
  the screen. Past a closed edge (a cave's
  wall, a fence, a screen of the grid that belongs to another place), past a change of look and
  past the grid's edges the margin stays empty. Rows the centre does not match (the title, the
  menus, the map, the text boxes, the intro's pictures) keep empty margins.
- **The frame's settings** (`wide_nmi`, in place of the NMI's `JSR $C20F`, `$C0D0`, once a finished
  frame): the margin asked for (the host's, whole tiles, up to 248) and the overclock (255 with
  `no_slowdown`, else 0, written every frame); then the game's read of the pads.
- **Invincible** (component `invincible`): the five additions to `$79` (`CLC / ADC $79`) become
  `LDA $79 / NOP`, the `STA $79` after them kept: no damage is taken, the push back, the sound and
  the blinking stay the game's. Nothing in Willow kills at once (no pit): the only death is the life
  at 0 (`$F469`, `$D480`).
- **No slowdown** (component `no_slowdown`): the NMI's sound call (`$C0EB`, `JSR $C0F5`) writes 255
  to the overclock first.
- **Smooth scrolling** (component `smooth_scroll`): the play frame's wait (`$DF45`, Japan `$E04E`)
  and the screen scroll's (`$DCE6`, Japan `$DDEF`), `JSR $C12D`, report the camera of the next
  picture, its scroll final there: across, the left edge's screen times 256 plus `$25`; down, the
  screen times 240 plus `$24`, or the screen above it while scrolling down into the one in play
  (the one nearer the last camera). A jump of more than 8 pixels (a warp, a door, the menu) reports
  nothing for that frame; the title, the menus and the text boxes never report (their waits are
  other calls). No fraction: the game moves whole pixels.
- **Level select** (component `level_select`): a warp to places, the game having no stages. In
  place of the play frame's `LDA $29 / AND #$20` (bank 6 `$801C`, the `BEQ` after it kept): Select
  pressed (`$29`, the game's newly pressed byte: one place a press) with Left or Right held takes
  Willow to the previous or next of the game's 8 restart places (`$B90C`, Japan `$B8CF`: the
  screens a continue starts from), placed as a continue
  places him, the objects cleared (`$C394`), the stack emptied as the game's own changes of place
  do, then the continue's tail (`$DE44`, Japan `$DF4D`) sets the screen's CHR bank, palette and
  music from its tables, draws it and runs the play loop. Select alone stays the game's (the map,
  once Willow has it). The story's flags are not changed: a place reached early is as walked to.

Not here, for this game:

- **Enemies in the margins** (A2), and with them **asleep enemies and their tint** (A3), **the
  reserve and the slotless sleepers** (A6). This follows the owner's ruling for Zelda 1 (a game
  played screen by screen: the margins show the neighbouring rooms, the enemies belong to the room
  in play); it is a choice, not an impossibility, and these are the game's reasons for it:
  - every object belongs to the screen in play: at each change of screen `$DCF1` clears the 24
    slots (`$C394`) and `$DD31` makes the next screen's; their positions are bytes of that screen
    (`$0480`, `$04B0`, no page), and a piece that would fall past its edge is not made (bank 5
    `$A9BC`-`$A9DA`). The neighbouring screens hold nobody until Willow walks in;
  - a screen's enemies are not made when it is entered but late, by spawners put at its border
    (`$AF12`, places `$B028`) that count down (bank 5 `$95EF`-`$961A`) before making the formation
    (`$880F`, `$8CF4`); and an entry with bit 7 is made only when the screen is entered on an odd
    frame (`$AF41`-`$AF4B`). A margin showing a neighbour's enemies ahead would show enemies the
    game may never make there, or not yet;
  - what would be possible: previews of a neighbour's list, read as the game reads it (`$52` of the
    map, bank 5 `$8B72` the lists, `$B028` the spawners' places, `$8CF4` the formations), drawn as
    still pictures. They are not made, by the ruling above.
- **Edge spawns** (A5): the spawners at the screen's border (`$AF12`, places `$B028`) are the
  screen's own list, made when it is entered and making its enemies at their places in it
  (`$880F`); pushed to the wide view's edge they would stand in the neighbouring screen, which
  belongs to another list.
- **Willow's attacks limited to 4:3** (A4): his sword and magic hit the screen's objects only
  (`$D4D7`, `$D8C4`: 8-bit positions against the screen's slots); past the screen's edge is the next
  screen, with nothing to hit.

With every option off, or a margin of 0, the game is the original: `wide_nmi` only sets the
extension's registers before the game's read of the pads.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `invincible` | 1 | off | no damage from enemies, their shots and hits, the poison and the hurting places; the push back stays |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes: the scrolls between screens, across and down |
| `level_select` | 4 | off | Left or Right held, Select pressed: the previous or next of the 8 restart places |

## 5. Checks

- The decoder's model against the nametables: the first screen (`$1C`, `$0F`), 912 of 960 tiles and
  228 of 240 attribute cells, the rest the status box. In play at margin 128: the village, the
  crossroads (`$13`, `$0F`) scrolled left into `$13`, `$0E` (the margins continuous with the centre
  at every frame of the scroll), the forest (`$12`, `$0F`) reached by scrolling up (the screen
  above drawn row by row, the left neighbour empty: walking there switches to the CHR bank 0 the
  table gives `$12`, `$0E`; the right one closed by trees), the cave `$02`, `$18` (its right
  neighbour closed, empty; the cave going on in the left margin). The title, the start menu, the
  intro's pictures and the status menu keep empty margins.
- Invincible: Willow walked for 2400 frames among the enemies of `$12`, `$0E` (four made by their
  spawners): off, the life 24 down to 12; on, 24 kept, `$79` 0 at each look. Japan: 24 down to 18
  off, 24 kept on.
- Level select: from the village, Right held + Select eight times: `$13`/`$0F`, `$13`/`$03`,
  `$0A`/`$09`, `$08`/`$03`, `$0C`/`$10`, `$0F`/`$19`, `$02`/`$18`, `$1A`/`$0E`, each drawn (Willow walked on from
  the first); Left + Select from the village: `$02`/`$18`. Europe and Japan: Right +
  Select gives `$13`/`$0F`.
- Smooth scrolling: the camera reported against the picture's playfield scroll on every frame the
  camera moved across (64 of 64 frames of a scroll left, offset 0; USA, Europe, Japan); scrolling up,
  y from `$11D0` (`$13` x 240) down to `$10E0` by 4 a frame.
- No slowdown and the CPU time: the frame counter `$23` the same as without the pack after 2000,
  4000 and 6000 frames of play (margin 0 and 128, every option off): the hack adds no lag, so no
  lines are asked for without `no_slowdown`. With it, 11 more frames finished in the first 2000 (the
  original's lag removed).
- Off: from power-on, 6000 frames (`probes/parity3.ps1`): a new game, a screen with an enemy list
  (`$12`, `$0E`, its four enemies made by their spawners), four hits taken (the life 8, set by the
  probe, down to 0 by 2 at frames 2112-2357), the death, the game over, the continue at `$1A`,
  `$0E`, then play and the enemies' screen again: RAM, PRG-RAM and nametables the same as the game
  without the pack at frames 2000, 2450, 3400, 4000, 5000 and 6000, with a margin of 0 and of 128
  and every option off. An earlier run of screen changes only (`probes/parity2.ps1`) left up to 5
  stack bytes below the stack pointer different in some runs (`$01E3`-`$01E7`, registers an
  interrupt pushed two bytes deeper; the game never reads them); with `smooth_scroll` alone 2 more
  (`$01F9`-`$01FA`, the address an interrupt left when it landed in the hack's code); with
  `level_select` on and Select not pressed, the same as every option off.
- The other builds: Europe and Japan from power-on into the village with their packs, every part
  found; the margins as the USA's.

### A. `src/wide.s`

```asm
; Willow (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM and the game's ROM). Its registers
; and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The world is a grid of 32 x 32 screens, one shown at a time ($42 across, $43 down), the next
; one scrolled to as Willow walks off an edge. The margins are not the nametables': Zaxnes'
; decoder for this game (rust/crates/zax-nes/src/wide_decode/willow.rs) builds the screens left
; and right of the one the centre shows from the game's own map data, empty past the grid's edges
; and where the game would draw the neighbour in other tiles or colours. The objects belong to the
; screen in play (all 24 slots cleared at each change of screen, $DCF1 / $C394, and the next
; screen's made from its list, $DD31): so the core only asks for the margin and the frame's CPU
; time. The aids are components, each with its own places.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown

; Hack RAM (EXT + $200 up).
WV_XL           = EXT + $200    ; the smooth scrolling's camera: x low, high, y low, high
WV_XH           = EXT + $201
WV_YL           = EXT + $202
WV_YH           = EXT + $203
WV_LAST         = EXT + $204    ; 1 once a camera was kept
WV_T0           = EXT + $205    ; scratch
WV_T1           = EXT + $206
WV_T2           = EXT + $207
WV_T3           = EXT + $208
WV_PLACE        = EXT + $209    ; the level select's place, 0-7

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
NO_SLOWDOWN_LINES = 255

; The game.
PPU_CTRL        = $20           ; the PPU control's copy: bit 0 the nametable across
SCROLL_Y        = $24           ; the scroll down in the screen (0-239)
SCROLL_X        = $25           ; the scroll across
PAD_HELD        = $27           ; buttons held (A $80, B $40, Select $20, Start $10, Up 8, Down 4,
PAD_PRESSED     = $29           ; Left 2, Right 1), pressed this frame
SCREEN_X        = $42           ; the screen in play across, down
SCREEN_Y        = $43
READ_PADS       = $C20F
WAIT_NMI        = $C12D
NMI_SOUND       = $C0F5
CLEAR_OBJECTS   = $C394
.ifndef CONTINUE_TAIL
CONTINUE_TAIL   = $DE44         ; the continue's end: the screen's tables, drawn, play (Japan $DF4D)
.endif
.ifndef RESTART_PLACES
RESTART_PLACES  = $B90C         ; bank 6: the 8 restart places, (screen down, across) (Japan $B8CF)
.endif

.segment "CODE"
.org $2000

; The frame's settings (the NMI's read of the pads, $C0D0, in place of JSR $C20F; once a finished
; frame): the margin asked for (the host's, whole tiles), the CPU time (255 with no_slowdown, else
; none: the hack's own work is this routine), then the game's read.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @clock
    LDA      #NO_SLOWDOWN_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      READ_PADS

; No slowdown (the component no_slowdown): the NMI's sound call ($C0EB, in place of JSR $C0F5):
; nearly a frame more of CPU time (overclock 255), then the game's sound.
wide_clock:
    LDA      #NO_SLOWDOWN_LINES
    STA      WIDE_OVERCLOCK
    JMP      NMI_SOUND

; Smooth scrolling (the component smooth_scroll): the play frame's wait for the NMI ($DF45) and
; the screen scroll's ($DCE6), in place of JSR $C12D: the scroll of the next picture is final
; there. The camera in world pixels: across, the screen at the picture's left edge (the one in
; play when the PPU's nametable is its own, the one before it while scrolling right into it)
; times 256 plus $25; down, the screen times 240 plus $24, or the screen before it while
; scrolling down into the one in play (the one of the two nearer the last camera). A jump of more
; than 8 pixels (a warp, a door, the menu) reports nothing for that frame. A only (X and Y kept).
wide_smooth:
    LDA      PPU_CTRL               ; across: the left edge's screen
    EOR      SCREEN_X
    AND      #$01
    STA      WV_T0
    LDA      SCREEN_X
    SEC
    SBC      WV_T0
    STA      WV_T1                  ; x high
    LDA      SCREEN_Y               ; down: screen x 240 = screen x 256 - screen x 16
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T2
    LDA      SCREEN_Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_T3
    LDA      #$00
    SEC
    SBC      WV_T2
    STA      WV_T2                  ; y low
    LDA      SCREEN_Y
    SBC      WV_T3
    STA      WV_T3                  ; y high
    LDA      WV_T2
    CLC
    ADC      SCROLL_Y
    STA      WV_T2
    LDA      WV_T3
    ADC      #$00
    STA      WV_T3
    LDA      WV_LAST                ; the screen above when it is nearer the last camera: the
    BEQ      @keep                  ; new y less the last y past 120
    LDA      WV_T2
    SEC
    SBC      WV_YL
    STA      WV_T0
    LDA      WV_T3
    SBC      WV_YH
    BMI      @keep
    BNE      @above
    LDA      WV_T0
    CMP      #121
    BCC      @keep
@above:
    LDA      WV_T2
    SEC
    SBC      #240
    STA      WV_T2
    LDA      WV_T3
    SBC      #$00
    STA      WV_T3
@keep:
    LDA      WV_LAST                ; the move from the last camera: 8 pixels at most each way
    BEQ      @new
    LDA      SCROLL_X
    SEC
    SBC      WV_XL
    STA      WV_T0
    LDA      WV_T1
    SBC      WV_XH
    JSR      near
    BNE      @new
    LDA      WV_T2
    SEC
    SBC      WV_YL
    STA      WV_T0
    LDA      WV_T3
    SBC      WV_YH
    JSR      near
    BNE      @new
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      WV_T1
    STA      REPORT + 2
    LDA      WV_T2
    STA      REPORT + 4
    LDA      WV_T3
    STA      REPORT + 5
    LDA      #$05                   ; x and y
    STA      REPORT
@new:
    LDA      SCROLL_X
    STA      WV_XL
    LDA      WV_T1
    STA      WV_XH
    LDA      WV_T2
    STA      WV_YL
    LDA      WV_T3
    STA      WV_YH
    LDA      #$01
    STA      WV_LAST
    JMP      WAIT_NMI

; Whether the move (A high, WV_T0 low) is within 8 pixels: Z set when it is.
near:
    CMP      #$00
    BEQ      @ahead
    CMP      #$FF
    BNE      @far
    LDA      WV_T0                  ; back: low $F8 and up
    CMP      #$F8
    BCC      @far
    LDA      #$00
    RTS
@ahead:
    LDA      WV_T0
    CMP      #$09
    BCS      @far
    LDA      #$00
    RTS
@far:
    LDA      #$01
    RTS

; Level select (the component level_select): the play frame's test of Select (bank 6 $801C, in
; place of LDA $29 / AND #$20, the BEQ after it kept). Select pressed with Left or Right held
; takes Willow to the previous or next of the game's 8 restart places (bank 6 $B90C, the screens a
; continue starts from, $B8D6), through the continue's own end ($DE44: the screen's CHR bank,
; palette and music from its tables, the screen drawn, the play loop). The objects are cleared
; and Willow placed as a continue places him; the story's flags are not changed. Select alone
; stays the game's (the map, with its item).
wide_level:
    LDA      PAD_PRESSED
    AND      #$20
    BEQ      @done
    LDA      PAD_HELD
    AND      #$03
    BNE      @warp
    LDA      PAD_PRESSED            ; the game's Select: Z clear
    AND      #$20
@done:
    RTS
@warp:
    AND      #$01                   ; Right: the next place, Left: the previous
    BEQ      @back
    LDA      WV_PLACE
    CLC
    ADC      #$01
    BNE      @set
@back:
    LDA      WV_PLACE
    SEC
    SBC      #$01
@set:
    AND      #$07
    STA      WV_PLACE
    JSR      CLEAR_OBJECTS
    LDA      WV_PLACE
    ASL      A
    TAX
    LDA      RESTART_PLACES,X       ; bank 6 is the one at $8000 here (the player's code)
    STA      SCREEN_Y
    LDA      RESTART_PLACES + 1,X
    STA      SCREEN_X
    LDA      #$80                   ; as the continue places Willow ($B8A8-$B8BA)
    STA      $C0
    LDA      #$02
    STA      $C1
    LDA      #$06
    STA      $C8
    LDA      #$89
    STA      $CC
    LDA      #$98
    STA      $CE
    LDA      #$00
    STA      $C7                    ; no blink
    STA      $B8                    ; no action under way
    STA      $59                    ; no special tile, no scripted state: what the game's own warp
    STA      $70                    ; to a place clears ($F6D8)
    STA      $F8
    STA      $24                    ; the scroll at the screen's origin
    STA      $25
    LDX      #$FF                   ; the play loop starts again on an empty stack, as the
    TXS                             ; game's own changes of place do ($E03F)
    JMP      CONTINUE_TAIL

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Willow widescreen hack pack.

Usage: python -I tools/build.py <Willow (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): MMC1 (8 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/willow.rs), from the game's map data.
"""

MAPPERS = (1,)
PRG_BANKS = 8

# The builds: data CRC (header excluded) -> name, region.
# The places the builds move: the play frame's wait for the NMI, the screen scroll's, the
# continue's tail, its read of the restart places (bank 6) and their table (bank 6). Europe's
# code is the USA's at these places (PAL); Japan's fixed bank is shifted there ($DE44 -> $DF4D),
# and so are the restart places in bank 6 ($B90C -> $B8CF).
USA_PLACES = dict(frame_wait=0xDF45, scroll_wait=0xDCE6, tail=0xDE44, restart_read=0xB8D2,
                  restart=0xB90C)
BUILDS = {
    0x103E7E7F: dict(name='Willow (USA) widescreen', region='ntsc', **USA_PLACES),
    0xD9323EE6: dict(name='Willow (Europe) widescreen', region='pal', **USA_PLACES),
    0x752743EC: dict(name='Willow (Japan) widescreen', region='ntsc', frame_wait=0xE04E,
                     scroll_wait=0xDDEF, tail=0xDF4D, restart_read=0xB895, restart=0xB8CF),
}
BUILD = None                    # set by main()

# The invincible's places: the five additions to the life taken ($79, taken from the life $7B by
# $F44D each frame), CLC / ADC $79 made LDA $79 / NOP, the STA $79 after them kept: the touch of
# an enemy and its shots ($D470) with the area's extra ($D465, by the map's $51 bits 3-4), a
# hit an enemy's own code deals (bank 5 $ACBA), the poison tiles (bank 6 $84B6) and the hurting
# places (bank 6 $8592).
HARM = [0xD465, 0xD470, (5, 0xACBA), (6, 0x84B6), (6, 0x8592)]


def hooks():
    """The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address
    of the fixed bank, or (bank, address). The NMI's read of the pads (JSR $C20F, $C0D0), once a
    finished frame: the frame's settings."""
    return [(0xC0D0, '20 0f c2', lambda s: jsr(s['wide_nmi']))]


def checks():
    """The game's code the hack relies on: (place, length): the pad read the core goes on to, the
    wait for the NMI the smooth scrolling goes on to, the NMI's sound call, the play frame's
    wait ($DF45) and the scroll's ($DCE6), the continue's tail the level select enters ($DE44-
    $DE76, the screen's tables at $9DC9, bank 6), the restart places it reads (bank 6 $B90C),
    the clear of the objects ($C394)."""
    return [(0xC20F, 0x08), (0xC12D, 0x09), (0xC0F5, 0x08), (BUILD['frame_wait'], 0x03),
            (BUILD['scroll_wait'], 0x03), (BUILD['tail'], 0x33), ((6, 0x9DC9), 0x10),
            ((6, BUILD['restart_read']), 0x0E), ((6, BUILD['restart']), 0x10), (0xC394, 0x0B)]


def aids():
    """The aids: (component, label, label_fr, hooks)."""
    return [
        ('invincible', 'Invincible', 'Invincible',
         [(place, '18 65 79', 'a5 79 ea') for place in HARM]),
        ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
            (0xC0EB, '20 f5 c0', lambda s: jsr(s['wide_clock'])),
        ]),
        ('smooth_scroll', 'Smooth scrolling between screens (from game RAM)',
         'Défilement lissé entre les écrans (RAM du jeu)', [
            (BUILD['frame_wait'], '20 2d c1', lambda s: jsr(s['wide_smooth'])),
            (BUILD['scroll_wait'], '20 2d c1', lambda s: jsr(s['wide_smooth'])),
        ]),
        ('level_select', 'Warp to places (hold Left / Right, press Select)',
         'Téléportation (Gauche / Droite tenu, Select)', [
            ((6, 0x801C), 'a5 29 29 20', lambda s: jsr(s['wide_level'])),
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
    code, sym = assemble([f'CONTINUE_TAIL=${BUILD["tail"]:04X}',
                          f'RESTART_PLACES=${BUILD["restart"]:04X}'] + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(BUILD['name'], code[:used], region=BUILD['region'], mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in checks():
        core.check(*pack_place(address), length)
    for address, original, new in hooks():
        hook(core, address, original, new)
    for component, label, label_fr, places in aids():
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps only the smooth scrolling's last camera and the warp's place).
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
    BUILD = BUILDS.get(zlib.crc32(data))
    assert BUILD, 'not a Willow build this hack knows'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
