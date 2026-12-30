# Double Dragon II: The Revenge (USA): the widescreen hack

This document describes completely the modification of *Double Dragon II: The Revenge (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the disassembly in `dd2wide/disasm` (`SOURCE.txt`): cyneprepou4uk's, of the Japanese
build, which rebuilds that ROM byte for byte and names its RAM and routines; the USA build has the
same fixed bank, mission and screen tables where the hack and the decoder read them (checked in
its bytes).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Double Dragon II - The Revenge (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `13C774DD` |
| Pack | `dd2-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in the fixed bank (`$E000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC3: `$C000`-`$FFFF` fixed (the last 16 KiB), the screens' data in 16 KiB banks at `$8000`.
- A mission (`ram_mission_id_hi`, `$0422`) is a grid of screens 4 wide: its screen numbers at the
  address of `tbl_C933` (a word a mission; a grid ends where the next one starts, the last at
  `sub_C997`). `sub_C8AD` finds the screen at a position: the column of 256 pixels, the row of
  240 (`sub_C8FE` divides the y by 240).
- A screen's entry is 10 bytes at `tbl_C9D8` + 10 x its number: the address of its 30 rows'
  addresses, the address of its 64 attribute bytes, its palette, its 4 background CHR banks and
  the 16 KiB PRG bank of its data. A still screen (the chopper, the undersea base's end, the trap
  rooms) has no attribute address: the game draws it whole from CHR-ROM (`sub_CD20`, its bank
  byte's bit 7) and does not scroll it.
- A row is 32 tiles; the attribute bytes are a nametable's (`sub_C1D9` writes a column of tiles,
  `sub_C326` its attribute bits).
- The camera is at `$D0`-`$D3` (x, then y). The game scrolls a plane of two nametables one above
  the other (horizontal mirroring): a column `c` at column `c` mod 32, an even screen row's rows
  in the lower nametable (`$2800`), an odd one's in the upper; the status bar is drawn under the
  playfield from a raster split.
- The NMI ends with `JSR $D0A0` at `$EC1E`; a mission's main loop waits at `$EDD9`.

## 3. The hack

- **The margins** are not the nametables' (they would repeat the screen): Zaxnes' margin decoder
  for this game (`rust/crates/zax-nes/src/wide_decode/dd2.rs`) gives every tile of the margins
  from the mission's screens as the game draws them: their rows of tiles and their attribute
  bytes. A row is placed by its nametable row against the camera, and checked against the centre:
  a row too little of which shows the screen (the status bar, the title, a still screen) keeps
  empty margins. Past the mission's screens the margins show the backdrop.
- **The frame's settings** (`wide_nmi`, `$EC1E` in place of `JSR $D0A0`): the margin asked for
  (the host's, whole tiles), the objects' margin and the thrown things' removal (below), the CPU
  time (`no_slowdown`), then the game's call. The extents stay as Zaxnes powers them on.
- **The objects in the margins** (`margin_enemies`). The objects (players 0-1, enemies 2-3,
  weapons and thrown things 4-6, effects 7-8) have x on 16 bits (`$77,X`, `$80,X`) and the game
  keeps them off the screen: enemies walk out of it and back (seen up to 281 pixels from the
  camera). The sprites' build (`sub_E7A2`, fixed bank) places each sprite at the object's x plus
  its offset less the camera, on 16 bits, and leaves out those whose high byte is not 0
  (`$EAB4`). The hack:
  - `wide_spx` (`$EAAF`, in place of `LDA $20 / SBC $D1 / BMI / BNE / LDA $1F / STA $0203,X`): a
    sprite whose high byte is `$FF` with its x from `256 - M`, or 1 with its x below `M`, is
    placed in that margin with its high byte (the second sprite page's, `$3100 + 4n`, and a copy
    at `$3400 + 4n`); the others as the game's;
  - `wide_reverse` (`$D0E2`, in place of `LDA #$20 / STA $19`): when objects crowd the game
    reverses the sprite page (entry n with 63 - n, `sub_D0A0`); the high bytes are swapped the same
    way first;
  - `wide_band` (bank 5 `$A319`; `$A433` in the Japanese disassembly; in place of `LDA $29 / SEC
    / SBC #$60 / LDA $2A / SBC #$00`): a weapon or a thrown thing is removed 96 pixels past the
    margin instead of past the screen, so none vanishes in a margin.

  The game's logic is untouched: the collisions and the enemies' moves are of the 16-bit
  positions already, as in the original. Not here, for this game: asleep enemies (nothing is made
  ahead: an enemy acts off the screen in the original too), edge spawns (no generators: the
  enemies come from the mission's lists), extra slots (two enemies at once by the game's design,
  both drawn wherever they are), the players' attacks into the margins (the players stay on the
  screen, the camera bounds them).
- **Invincible** (component `invincible`): a hit's and a decrease's damage (bank 5 `$AEAC` and
  `$AEC8`, `LDA $041E,X / SEC / SBC $2B`) is none for a player (objects 0 and 1); the pits, the
  water and the falls stay deadly.
- **Smooth scrolling** (component `smooth_scroll`): where the frame's scroll is copied for the
  NMI (`$D9C3`, in place of `LDA $E7 / STA $0662`) the camera across (`$D1:$D0`) is reported.
- **Level select** (component `level_select`): the title's wait for Start, A or B (`$F006`, in
  place of `LDA $E0 / AND #$D0`): Select moves the starting mission on, through the game's ten
  checkpoints (Into the Turf, At the Heliport, Battle in the Chopper, Undersea Base, Forest of
  Death, Mansion of Terror, Trap Room, The Double Illusion, Final Confrontation parts 1 and 2); a
  new game (`$EE31`, in place of `LDA #$00 / STA $0422`) starts there. A continue keeps the
  game's checkpoint.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects off the screen drawn in the margins; thrown things removed past the margin |
| `invincible` | 1 | off | no damage to the players from hits |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | Select on the title: the next starting mission |

With a margin of 0, or `margin_enemies` off, the game is the original (RAM, PRG-RAM and
nametables the same after a played run).
## 5. Checks

- The model against the nametables (the game's own drawing), mission 1 at camera x `$E8`: every
  tile of the 24 playfield rows the same, 762 of 768 attribute quarters the same (the others in
  the column the game was drawing).
- Played (M = 128): mission 1 walked right while fighting, the camera from `$E8` to `$FF`: the
  margins show the screen before and the one after, the buildings, the fence, the rooftop.
- The objects (M = 128): mission 1 walked right, an enemy that walks out of the screen to the
  right drawn in the right margin; the centre of the picture the same as without the hack, the
  game's RAM the same but the sprite page; margin 0 against no pack: RAM, PRG-RAM and nametables
  the same.
- Invincible: standing in mission 1's first fight for 1500 frames, the life 79 without loss
  (without the option: 79 to 49).
- Level select: three Select on the title, then Start: the game starts at the Undersea Base
  (`$0422` = 3).
- Smooth scrolling's timing (2026-12-26; the probe's `SMOOTHLOG`, the reported camera of each
  picture against the PPU's playfield scroll; mission 1 from power-on, Right held and punching,
  invincible, 5000 frames): 0 off on 362 moving frames (117 of them a whole screen apart, the
  nametable bit against the camera's page: a constant offset, harmless), best lag k = +0 (360 of
  362), at margin 128 and 0: the report at the frame's copy of the scroll (`$D9C3`) is the right
  picture's.
- The other builds: the USA Rev 1 (the USA pack: the same code where the hack hooks and checks),
  Europe (a PAL pack of the same code, `dd2-europe-widescreen.zxpk`) and Japan (Sou Setsu Ryuu II,
  `dd2-japan-widescreen.zxpk`: the thrown things' removal at bank 5 `$A433`): each started from
  power-on into mission 1, the margins drawn; the decoder is the USA one for all (the same mission
  and screen tables).

## 6. The left edge while scrolling (owner's movie of 2026-12-30)

- **The problem.** The owner's movie (USA Rev 1, margin 128, options 13: `margin_enemies`,
  `no_slowdown`, `smooth_scroll`; note at frame 338: "problem when scrolling on this column")
  shows, while the camera scrolls right through mission 1 (camera x `$0006` to `$00D1`, frames
  316-530), a band one or two tiles wide at the left edge of the centre in the colours and tiles
  of the crates and the skyline further right: at frame 338 (camera `$16`, fine X 6) the wide
  picture's x 122-137 (the screen's tile columns 0 and 1), at frame 360 (fine X 4) x 124-131
  (column 0, tiles right but the colours of another attribute quarter).
- **The cause.** Not the hack's code: the game's. It scrolls a plane one nametable wide
  (horizontal mirroring) and draws the screen's columns two at a time ahead of the right edge
  (`sub_C1D9` the tiles, `sub_C326` their attribute bits, which cover two columns): the
  nametable columns of the screen's tile columns 0 and 1 then hold the columns 32 and 33 of the
  view. The original hides it under its left 8 pixels (`ram_for_2001` `$E8` = `$18`, PPUMASK bits
  1-2 clear), but for column 1 its 1-2 pixels past x = 8 (the same artefact, on a real console).
  Zaxnes' wide picture shows the masked 8 pixels, composed from the nametable records, and the
  decoder (`wide_decode/dd2.rs`) gives the margins only (columns below 0 and from 32): the
  columns 0 and 1 stay the nametables', so the band shows between the decoded left margin and
  the centre.
- **The fix (core, made in Zaxnes 2026-12-31, commit da105c24; the band gone at frame 338 of the movie).** In `rust/crates/zax-nes/src/wide_decode/dd2.rs`,
  `impl MarginDecoder for DoubleDragon2`: `fn redrawn_left_columns(&self) -> i32 { 2 }` (as
  `metroid.rs`; it covers the masked column too, the first centre column the decoder is asked for
  being the larger of the masked column's and 2), so that the columns 0 and 1 of the decoded rows
  are the decoder's, as the margins are. No pack change can do it: with a nametable plane 32
  columns wide and 33 columns on screen, the game cannot hold both the left edge's column and
  the right edge's; only the decoder knows the left one. The pack is unchanged (rebuilt: the same
  bytes).
- **How checked.** The movie replayed with the harness (margin 128, its options), the flat wide
  pictures of frames 300, 320, 338 and 360: the decoded left margin right up to x 121 (the
  mission's edge at x 106, camera 22) and the band exactly on the screen's columns 0-1 (frame
  338) or 0 (frame 360), the game's `$E8` = `$18` for the whole movie (the RAM trace); the
  decoder already gives the right tile and palette for any column of a decoded row (the margins
  next to the band are right), so the core change above draws those columns from the same model.
  Margin 0 and the requirements: untouched, the pack's code and hooks being the same bytes.

## 7. The margins while climbing (owner's movie of 2026-12-31)

- **The problem.** The owner's second movie (USA Rev 1, margin 128, options 13; notes at frame
  178, "is this a bug or is the scenery really missing? When climbing a ladder", and at frame 358,
  "same problem") climbs the ladder of mission 1 (camera x `$0287`, camera y `$0000` up to `$00E0`
  over frames 1-900): the margins of the rows of the upper screen row were empty (black), at the
  top of the picture while the camera climbed into it (frame 178, camera y `$3C`: the picture's
  lines 0-57) and at its bottom once up (frame 358, the lines from 145 down to the status bar),
  the centre being right.
- **The cause.** The decoder's, not the pack's: it took the camera's y (`$D2`-`$D3`) as growing
  down from the grid's first row of screens. The game counts it up from the mission's bottom: the
  grid's first row is the lowest (`sub_C8AD` / `sub_C8FE`, the row of a height y being y / 240),
  and the scroll (`sub_DEDA`, `$DEDA`-`$DF2E`) divides camera y + 239, the height of the view's top
  line, by 240: the quotient is the screen row (even rows in the lower nametable, `$3A`), 239 less
  the rest the line in it (`$E6`, the scroll Y). On the bottom screen row the two readings agree,
  which is why mission 1's street was right; on any other row the decoder's row was out of its
  window and the margins stayed empty.
- **The fix (core, Zaxnes commit 6eccea76, `rust/crates/zax-nes/src/wide_decode/dd2.rs`,
  `decode_row`).** A row's height is camera y + 239 less its line; it goes to the screen row of
  its nametable's parity nearest that height, its line in the screen being the row's nametable
  row; the rest of the decoder (columns, the check against the centre, the tiles) is unchanged.
  The pack is unchanged (rebuilt: the same bytes for the three builds).
- **How checked.** The movie replayed with the harness built from that commit (margin 128, its
  options): the flat wide pictures of frames 178 (camera y `$3C`), 260 and 358 (the top of the
  ladder) and 1200 (camera `$02D8`, `$E0`, the upper street): every playfield row has its margins,
  the decoded rows continuing the centre's tiles and colours across both edges (the walls, the
  ledge, the ladder's building); the left edge of the first movie (mv1, frame 338) unchanged.
  Margin 0: the game is not touched by a decoder (pictures only); a played run from power-on at
  margin 0 with the pack against no pack (3000 frames, Start into mission 1, walking and
  fighting): the CPU RAM the same on every frame. Zaxnes' core tests (`zax-nes --lib`): 265
  passed. The requirements: nothing of the pack changed (hooks, options, aids the same bytes).
- **Left as it was.** The smooth scrolling reports the camera across only (status 1), as before:
  a climb is not smoothed (REQUIREMENTS C10 would want y too, with the status bar's line).

### A. `src/wide.s`

```asm
; Double Dragon II: The Revenge (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': the game scrolls a plane one nametable wide (horizontal
; mirroring), so they would repeat the screen. Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dd2.rs) builds them from the game's own screen data: the
; mission's screens, their rows of tiles and their attribute bytes.
;
; The objects (players 0-1, enemies 2-3, weapons and thrown things 4-6, effects 7-8) have x on
; 16 bits ($77,X low, $80,X high) and the game keeps them off the screen: enemies walk out of it
; and back. The sprites' build ($E7A2, fixed bank) places each sprite at the object's x plus its
; offset less the camera, on 16 bits, and leaves out those whose high byte is not 0 ($EAB4).
; Here (margin_enemies) a sprite in a margin is placed there with its high byte (the second
; sprite page's); the game's reversal of the sprite page when objects crowd ($D0E2) takes the
; high bytes along. The weapons and the thrown things are removed 96 pixels past the screen
; ($A319 of bank 5; $A433 in the disassembly); here past the margin.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M: a sprite left of the screen is shown from it
WV_BANDL        = EXT + $203    ; the thrown things' removal past the screen: 96 + the margin
WV_BANDH        = EXT + $204
WV_START        = EXT + $205    ; the level select's starting mission, 0-9
WV_HIGH         = EXT + $400    ; a copy of the sprites' high bytes (+ 4 n), the page reversal's
OBJECT_LINES    = 4             ; the time the objects' extra code takes

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
FRAME_END       = $D0A0         ; the NMI's last call
CAMERA_X        = $D0           ; the camera, $D1:$D0 across
CAMERA_XH       = $D1
SPR_X           = $1F           ; a sprite's x less the camera's, low byte ($20 its high byte)
SPR_XH          = $20
OAM             = $0200
BAND_LO         = $29           ; the distance of a thrown thing past the screen ($2A its high)
BAND_HI         = $2A
SCROLL_X        = $E7           ; the frame's scroll across, copied for the NMI at $D9B9
SCROLL_X_NMI    = $0662
BUTTONS_NEW     = $E0           ; the buttons pressed this frame
BTN_SELECT      = $20
BTNS_START      = $D0           ; Start, A, B: the title's start
MISSION         = $0422
HP              = $041E         ; the life of an object ($041E,X)
DAMAGE          = $2B

.segment "CODE"
.org $2000

; The NMI's last call ($EC1E, in place of JSR $D0A0): the settings of the frame.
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
    ; The objects' margin (margin_enemies) and the thrown things' removal past it.
    LDA      #$00
    STA      WV_MO
    STA      WV_BANDH
    LDA      #$60
    STA      WV_BANDL
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    STA      WV_MO
    CLC
    ADC      #$60
    STA      WV_BANDL
    LDA      #$00
    ADC      #$00
    STA      WV_BANDH
@objects_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #$FF
    BNE      @clock
@normal:
    LDA      #$00
    LDX      WV_MO
    BEQ      @clock
    LDA      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      FRAME_END

; A sprite's x ($EAAF, in place of LDA $20 / SBC $D1 / BMI / BNE / LDA $1F / STA $0203,X): the
; carry the low byte's. Carry set: the sprite is left out (the game's $EB17); clear: placed.
wide_spx:
    LDA      SPR_XH
    SBC      CAMERA_XH
    BEQ      @screen
    LDY      WV_MO
    BEQ      @out
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      SPR_X                  ; the left margin: from 256 - M
    CMP      WV_LOL
    BCC      @out
    LDA      #$FF
    BNE      @high
@right:
    LDA      SPR_X                  ; the right margin: below M
    CMP      WV_M
    BCS      @out
    LDA      #$01
    BNE      @high
@screen:
    LDA      #$00
@high:
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    LDA      SPR_X
    STA      OAM + 3,X
    CLC
    RTS
@out:
    SEC
    RTS

; The sprite page's reversal ($D0E2, in place of LDA #$20 / STA $19; the game swaps entry n with
; 63 - n): the high bytes swapped the same way.
wide_reverse:
    LDX      #$00
    LDY      #$FC
@swap:
    LDA      WV_HIGH,X
    PHA
    LDA      WV_HIGH,Y
    STA      WV_HIGH,X
    STA      WIDE_SPRHI,X
    PLA
    STA      WV_HIGH,Y
    STA      WIDE_SPRHI,Y
    INX
    INX
    INX
    INX
    DEY
    DEY
    DEY
    DEY
    BMI      @swap                  ; 32 pairs: Y from $FC down to $80
    LDA      #$20
    STA      $19
    LDX      #$00                   ; as the game's loop sets them
    LDY      #$FC
    RTS

; A thrown thing's distance past the screen ($A319 of bank 5, in place of LDA $29 / SEC /
; SBC #$60 / LDA $2A / SBC #$00; the BCC after it): carry set, it is removed.
wide_band:
    LDA      BAND_LO
    SEC
    SBC      WV_BANDL
    LDA      BAND_HI
    SBC      WV_BANDH
    RTS

; Invincible (the component invincible): a hit's and a decrease's damage ($AEAC and $AEC8 of
; bank 5, in place of LDA $041E,X / SEC / SBC $2B): none for a player (objects 0 and 1).
wide_hit:
    LDA      HP,X
    CPX      #$02
    BCC      @player
    SEC
    SBC      DAMAGE
    RTS
@player:
    SEC                             ; no borrow: the life kept
    RTS

; Smooth scrolling (the component smooth_scroll): the frame's scroll copied for the NMI ($D9C3,
; in place of LDA $E7 / STA $0662): the camera across ($D1:$D0) reported with it.
wide_smooth:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_XH
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    LDA      SCROLL_X
    STA      SCROLL_X_NMI
    RTS

; Level select (the component level_select). The title's wait for Start, A or B ($F006, in place
; of LDA $E0 / AND #$D0): Select there moves the starting mission on (Into the Turf, At the
; Heliport, Battle in the Chopper, Undersea Base, Forest of Death, Mansion of Terror, Trap Room,
; The Double Illusion, Final Confrontation parts 1 and 2: the game's own checkpoints).
wide_title:
    LDA      BUTTONS_NEW
    AND      #BTN_SELECT
    BEQ      @wait
    LDX      WV_START
    INX
    CPX      #10
    BCC      @next
    LDX      #$00
@next:
    STX      WV_START
@wait:
    LDA      BUTTONS_NEW
    AND      #BTNS_START
    RTS

; A new game's first mission ($EE31, in place of LDA #$00 / STA $0422): the one chosen.
wide_start:
    LDX      WV_START
    LDA      #$00
    DEX
    BMI      @set
    LDA      #$01
    DEX
    BMI      @set
    LDA      #$02
    DEX
    BMI      @set
    LDA      #$03
    DEX
    BMI      @set
    LDA      #$05
    DEX
    BMI      @set
    LDA      #$06
    DEX
    BMI      @set
    LDA      #$07
    DEX
    BMI      @set
    LDA      #$0C
    DEX
    BMI      @set
    LDA      #$0D
    DEX
    BMI      @set
    LDA      #$0E
@set:
    STA      MISSION
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Double Dragon II: The Revenge (USA) widescreen hack pack.

Usage: python -I tools/build.py <Double Dragon II - The Revenge (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, the
last fixed at $E000). A hook's place is written here as an 8 KiB bank and a CPU address; the pack
counts in 16 KiB banks, of which only the low 14 bits of the address are the offset, so an 8 KiB
bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its
size. The margins are the decoder's (Zaxnes, wide_decode/dd2.rs), from the game's screen data.
"""

NAME = 'Double Dragon II: The Revenge (USA) widescreen'
SOURCE_CRC = 0x13C774DD         # Double Dragon II - The Revenge (USA), data without the header
# The other builds: (name, region, places moved from the USA's). The Rev 1 has the USA's code where
# the hack hooks and checks (the same pack); the European build (PAL) too, in a PAL pack; the
# Japanese one (Sou Setsu Ryuu II) has the thrown things' removal where the disassembly has it.
BUILDS = {
    0x13C774DD: (NAME, 'ntsc', {}),
    0x8A640AEF: (NAME, 'ntsc', {}),
    0xAEB2D754: ('Double Dragon II: The Revenge (Europe) widescreen', 'pal', {}),
    0xA66596D9: ('Sou Setsu Ryuu II: The Revenge (Japan) widescreen', 'ntsc',
                 {(0x05, 0xA319): (0x05, 0xA433), (0x05, 0xA322): (0x05, 0xA43C)}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's last call (JSR $D0A0): the frame's
# settings.
HOOKS = [
    (0xEC1E, '20 a0 d0', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code): a sprite's x in the
    # sprites' build, the sprite page's reversal, the thrown things' removal (bank 5; the USA build
    # has it at $A319, the disassembly's $A433).
    (0xEAAF, 'a5 20 ed d1 00 30 61 d0 5f a5 1f 9d 03 02',
     lambda s: jsr(s['wide_spx']) + bytes([0xB0, 0x63]) + jmp(0xEABD)),
    ((0x0E, 0xD0E2), 'a9 20 85 19', lambda s: jsr(s['wide_reverse'])),
    ((0x05, 0xA319), 'a5 29 38 e9 60 a5 2a e9 00', lambda s: jsr(s['wide_band'])),
]
# The game's code the hack relies on: (place, length): the routine the NMI's hook goes on to,
# the sprites' build after the x and its "left out", the reversal's loop, the removal's BCC.
CHECKS = [((0x0E, 0xD0A0), 0x04), (0xEABD, 0x08), (0xEB17, 0x02), ((0x0E, 0xD0E6), 0x08),
          ((0x05, 0xA322), 0x02)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: a hit's and a decrease's damage (bank 5, LDA $041E,X / SEC / SBC $2B) is none
    # for a player; the pits, the water and the fall's deaths stay the game's.
    ('invincible', 'Invincible', 'Invincible', [
        ((0x05, 0xAEAC), 'bd 1e 04 38 e5 2b', lambda s: jsr(s['wide_hit'])),
        ((0x05, 0xAEC8), 'bd 1e 04 38 e5 2b', lambda s: jsr(s['wide_hit'])),
    ]),
    # Smooth scrolling: the frame's scroll copied for the NMI (LDA $E7 / STA $0662).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        ((0x0E, 0xD9C3), 'a5 e7 8d 62 06', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the title's wait for Start (LDA $E0 / AND #$D0) and a new game's first
    # mission (LDA #$00 / STA $0422).
    ('level_select', 'Level select (Select on the title: next starting mission)',
     'S\u00e9lecteur de niveau (Select sur le titre : mission de d\u00e9part suivante)', [
         (0xF006, 'a5 e0 29 d0', lambda s: jsr(s['wide_title'])),
         (0xEE31, 'a9 00 8d 22 04', lambda s: jsr(s['wide_start'])),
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
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if not isinstance(place, tuple):
        assert place >= 0xE000, hex(place)
        place = (FIXED, place)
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
    assert crc in BUILDS, f'not a known build of {NAME[:-17]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
