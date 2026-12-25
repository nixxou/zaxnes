# Batman - The Video Game (USA): the widescreen hack

This document describes completely the modification of *Batman - The Video Game (USA)* that
Zaxnes ships as a built-in patch. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces: with them the pack can be rebuilt
identically.

The background of the margins is not the hack's work: the emulator's Batman margin decoder
(`zax-nes/src/wide_decode/batman.rs`) reads the stages' maps in PRG-ROM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4). The hack is the
game's **advanced mode**: the objects, which live and show in the margins.

Studied from the owner's byte-identical disassembly of the USA ROM (`batmanwide/disasm`,
`build.py` re-encodes the listing to the ROM's exact bytes); its `HANDOFF.md` and `ram.inc` are
guesses from static analysis, this document is right where they differ.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Batman - The Video Game (USA)*, Sunsoft, MMC3, 128 KiB PRG (16 banks of 8 KiB, banks 14 and 15 fixed at `$C000`-`$FFFF`), 128 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `13C6617E` |
| Changes | none in the ROM: a hack pack, its code in the zone fantôme, hooks in banks 7, 12, 13 and 14 (the aids in 4, 7, 8 and 14) |
| Packs | `batman-usa-widescreen.zxpk`, `batman-europe-widescreen.zxpk`, `batman-japan-widescreen.zxpk` (`tools/build.py <rom> --pack <out>`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`) |

**Hack packs.** Format 2, written by Zaxnes' shared builder (`hackpack.py`): each hook a 16 KiB
bank and a CPU address with the game's bytes it replaces, checked and applied by Zaxnes; the ROM
keeps its size. `src/wide.s` is assembled for `$2000`, the zone fantôme, which Zaxnes shows to
instruction fetches only from power-on, the extension unlocked; its registers and RAM are at
`$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's). The code reads no data
of its own (the game's data reads at `$2000`-`$3FFF` reach the PPU): its constants are immediates.
The widescreen is in two groups: "core" (Base: the settings of each frame, the objects' sprites in
the margins) and "enemies" (Enemies in the margins, needing it: the enemy list's window, the
objects' screen test, the enemies asleep). The aids are components of their own, with or without
the widescreen: invincible, level select, smooth scrolling.

Builds (Hackset-NES, the `[!]`/`[!!]` dumps first):

| Build | Data CRC-32 | Pack |
|---|---|---|
| Batman - The Video Game (USA) | `13C6617E` | `batman-usa-widescreen.zxpk` (NTSC) |
| Batman - The Video Game (Europe) | `D0F70E36` | `batman-europe-widescreen.zxpk`: the same build from the European ROM, PAL. The two differ in bank 15 (the NMI, the sound) and a few tables of banks 3, 12 and 13, none of them the hack's. A European dump whose header says NTSC takes the USA pack by its signatures |
| Batman (Japan) | `4D7859A9` | `batman-japan-widescreen.zxpk` (`-D JAPAN`): Sunsoft's FME-7 (mapper 69), the same code and RAM but for the main loop, 4 bytes later from `$DD29` on, and the areas' flags at `$E0F3` (the decoder's `JAPAN`) |
| Translations of the USA build (checked: French, German, Chinese) | | the USA pack by its signatures (their text is in banks 2, 3, 8 and 11) |
| (USA) (Beta 2) | `CB8F9AB7` | none: its main loop moved, the widescreen group is refused; the margins' background only (the decoder) |
| (USA) (Beta 1) | `816AD178` | none: another build |

## 2. What the game does

**Frame.** The main loop (`$DD25`, fixed bank) reads the pause, runs Batman (bank 4 `$8006`),
scrolls (bank 4 `$8003` = `$8865`: the camera `$DA:$DB` across, `$D8:$D9` down, the PPU scroll
`$FD`/`$FF` bit 0, `$FC`; the column and row drawers), places the enemy list's entries (bank 7
`$8000` = `$8AB0`, skipped in a boss's area: `$E103[$88 / 2]` bit 7), runs the 13 object slots
(bank 12 `$80A2`, the routine of each by its kind `$0540,X` through the jump table after `JSR
$C588`), the second object pass (bank 7 `$8003`), builds the sprites (`$CA20`), hides the rest,
draws the life bar (bank 8), then waits for the NMI (`$C47C`: `LDA $F0 / BMI`). The NMI uploads
two PPU buffers (`$0302` across, `$03C2` down) and sets the scroll; no split in a stage (the life
bar is sprites).

**Stages.** `$88` is the area (an even index, 0 to `$22`), `$E8` = `$DF1C[$88 / 2]` its tables'
index. A stage is a map of 8 screens across and up to 16 down (`$B0`/`$B1`), each screen 15 rows
of 8 blocks of 32 x 16 pixels (`$C422[$E8] + 120 s`, bank `$B2` at `$A000`), each block 8 tiles
(`$C404[$E8] + 8 b`), the attributes of a screen 64 bytes as in a nametable (`$C208[$E8] + 64 s`,
bank `$B3`); the scroll flags of each map screen (`$C02A[$E8]`: bit 1 no scroll left of it, bit 0
none right, bits 2-3 down and up) stop the camera. A screen is 256 x 240 pixels, the nametable's
size: world row `r` is nametable row `r mod 30`.

**Objects.** 13 slots: 0-6 the enemy list's (its entries go to slots 1-6), 7-9 others, 10-12
Batman's weapons (the Batarang, the gun, the dirk's three blades). Every object is in world
coordinates (`$0580/$0590` across, `$05A0/$05B0` down; its sprites' origin `$0500/$0510`,
`$0520/$0530`). Only three things stop at the screen's edges:

* the sprite builder draws an object's columns of 8 pixels only while their screen x has a high
  byte of 0 (`$0E`), and stops at the first column past the right edge;
* the enemy list (`$8AB0`) works in columns of 32 pixels (`screen << 4 | column`): its window
  across is the camera's column - 2 to + 10 (`$1D`, `$1F`: about [-64, 320) of the screen), down
  4 rows of 16 pixels past the screen each side (`$1C`, `$1E`). When the window moves, the entries
  at its new edge are made (`$8CA9`: one not already made, `$05D0,X` its entry, in a free slot of
  1-6, else nothing, the window kept) and the objects past it removed (`$C8D5`);
* most routines end with the screen test `$BC42` (bank 13 at `$A000`): `$22` = the high byte of
  the object's x on the screen, then of its y, non-zero removing it.

## 3. What changes

M is the host's margin (at most 248), K = (M + 31) / 32 columns of 32 pixels.

* **Sprites** (`$CB94`, `$CC0E`: the column test, forward and backward sprite order; `$CBA8`,
  `$CC22`: each sprite's x; `$CBFD`, `$CC77`: the next column): a column is drawn while its x
  (`$0E:$02`) is within [-M, 256 + M), each sprite with the high byte of its x
  (`$3100 + 4n`), and its tint flag (`$3101 + 4n` bit 0) for an asleep enemy with
  `margin_freeze_tint`. With margins the object's columns go on until they pass 512; without, the
  object ends where the game's does (the game reads the builder's scratch `$02` later, bank 7
  `$998E`).
* **The enemy list** (the main loop's `JSR $8000` at `$DD83`): run twice. The first pass has the
  game's window and skips the removals (`$8B5E` sends it on to the entries, `$8C21`): an entry
  reaching the original window comes as in the game, when the margins took the slots it would
  have had. The second has the window K columns wider each side (`$1D` and `$1F` worked in screen
  * 8 + column, clamped as the game's, 0 and screen 7's column 7) and its own window of the frame
  before (the game's `$A0`-`$A3` swapped with the hack's): its entries come at the wide edges and
  its removals apply there. With `margin_reserve`, an entry of the wide pass is made only while
  another of slots 1-6 is free (`$8CCC`), else the game's way out when no slot is free.
* **The screen test** (`$BC54`, bank 13): an object within [-M, 256 + M) across is on the screen
  (then its y is tested as the game does), but for Batman's weapons (slots 10-12) with
  `batman_attacks_4_3`. The gun's own test (bank 12 `$9F7A`) the same; its shot ends by its range
  (50 frames) first anyway. The Batarang turns back by its own 8-bit distances: unchanged.
* **Asleep** (`margin_freeze`, bank 12 `$80B4`, the object loop's `LDA $0540,X` before the
  dispatch): an object of slots 1-6 whose x is outside [-64, 320) of the screen (the original
  window) is drawn but not run (its moves, attacks and contacts are its routine's), once it has run
  the frame it was made in (its sprite origin set). It wakes when it comes within.
* **The frame's settings** (`$DE66`, the main loop's wait): margin asked (`$3003`), extents 0
  (the decoder draws the margins), sprites free of the extents (`$3007` = 2), the overclock (32
  lines, 255 with `no_slowdown`, ended at the wait `$C482`-`$C485`), the options.

## 4. Options

| Key | Bit | Default | Meaning |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects live and show in the margins; off, the game's edges (the background still widens) |
| `invincible` | 1 | off | aid: the five `DEC $B7` (Batman's life) made NOPs: background hazards (bank 4 `$9426`, `$944F`, `$9B0A`), contacts and shots (bank 7 `$9A10`), bank 8 `$9E31` |
| `no_slowdown` | 2 | on | 255 lines of overclock instead of 32 |
| `smooth_scroll` | 3 | off | aid: the camera `$DA:$DB` reported (`$37F1`-`$37F2`, status 1, 3 with the fraction `$37F3`) at `$DD86`, once the scroll is done; the camera is Batman's x (`$D4:$D5`) rounded to the pixel, so the fraction is `$D5` XOR `$80` (the gap plus half a pixel: the picture half a pixel behind, gliding at his 1.31 px a frame), while his rounded distance to the camera stays that of the frame before; else whole pixels |
| `level_select` | 4 | off | aid: Start in the pause (Select) ends it and sends Batman on to the next area (`$CF` = `$40`, the main loop's end `$DE5D`) |
| `margin_freeze` | 5 | on | the enemies outside the original window asleep |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `batman_attacks_4_3` | 7 | on | Batman's weapons kept to the original screen; off, the dirk flies to the wide edge (381 at margin 128, 255 with the option) |
| `margin_reserve` | 9 (`$301D` bit 1) | on | an entry made in a margin needs two free slots of the six |

Not applicable: `margin_edge_spawns` (the enemies found come from the stage's list; no generator
making enemies at the screen's edge was found), `margin_freeze_slotless` (an asleep enemy is the game's object in
its slot).

## 5. Checks

Headless probes (`batmanwide/probes/zz_batman_probe.rs`, Zaxnes' core):

* decoder: on three frames of stage 1, 990 of 990 tiles and sub-palettes of the screen equal the
  nametables'; the 16 areas reached by `$88` = n - 2 and `$CF` = `$40` drawn with their margins,
  the boss rooms with the backdrop around them;
* parity: margin 0, the options without no_slowdown: CPU RAM equal to the plain game's for 1923
  frames of play, then the timing of a frame near its limit differs (the hooks' cycles);
* the dirk with and without `batman_attacks_4_3`; invincible (900 frames into stage 1's enemies,
  the life kept); level select (areas 0, 2, 4); smooth scrolling (the camera reported is the
  scroll the PPU draws on every frame);
* the builds of section 1: boot, stage 1, a walk right at margin 128: the margins drawn and up to
  18 sprites in them with each pack.

## 6. Limits

* Vertical margins: none (the enemy list's window down is the game's).
* The Batarang keeps the game's 8-bit turning distances; the enemies' own 8-bit aims and
  distances (to Batman) are the game's: an awake enemy far in a margin (`margin_freeze` off) may
  act as if nearer.
* An asleep enemy touches nothing, and Batman's weapons pass through it.
* A boss's area shows the backdrop in the margins (its room is one screen).
* Not yet played by the owner in the app.

## Appendices

### A. `src/wide.s`

```asm
; Batman - The Video Game (USA) widescreen hack: the code the patched places call.
;
; A Zaxnes hack pack (tools/build.py): the code is assembled for $2000, the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, so the code reads no data of its own (tables go in immediates).
; Its registers and RAM are at $3000-$3FFF, which the zone holds for its own instructions
; (widescreen MMC5: $5000-$5FFF stays the cartridge's). Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md); the background of the margins comes from the emulator's
; Batman margin decoder (wide_decode/batman.rs), the hack does the objects.
;
; The game keeps every object in world coordinates (16-bit, $0580/$0590 across, $05A0/$05B0
; down; the sprites' origin $0500/$0510, $0520/$0530): only three things stop at the screen's
; edges, and the hack moves them out to the wide view's:
;
;  * the sprite builder ($CA20, fixed bank) draws an object's columns of 8 pixels only while the
;    high byte of their screen x is 0: it draws them within [-M, 256 + M) and gives each sprite
;    the high byte of its x;
;  * the enemy list (bank 7 $8AB0) makes an entry when it comes within 2 columns of 32 pixels of
;    the screen ([-64, 320), in 32-pixel steps) and removes an object past them: run twice, once
;    as the game does without its removals (an entry reaching the original window still comes,
;    when the margins took every slot), once with that window K = M / 32 columns wider each side,
;    where its removals apply (objects live until they leave the wide window). An entry made in
;    a margin needs two free slots of the six (option margin_reserve), so that the margins never
;    take the last slot from an enemy of the original window;
;  * an enemy outside the original window (option margin_freeze) is asleep: drawn, not run (its
;    behaviour, moves and contacts are its routine's, bank 12 $80B4), in grey with the option
;    margin_freeze_tint, until it comes within it. Every object runs the frame it is made in, so
;    that its sprite origin is set.
;
; With M = 0, or the option margin_enemies off, every routine does what the code it replaces
; does.

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1, sprites free of the background extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
OPT_ENEMIES     = $01           ; enemies in the margins
OPT_NO_SLOWDOWN = $04
OPT_FREEZE      = $20           ; the enemies outside the original window asleep
OPT_TINT        = $40           ; the asleep enemies in grey
OPT_ATTACKS_4_3 = $80           ; Batman's attacks kept to the original screen
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_HI_RESERVE  = $02           ; (bit 9) an entry made in a margin needs two free slots
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n, + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 248           ; the widest margin the extension's 8-bit registers carry
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 32            ; pays for the hack's work and the objects of the margins
.endif
NO_SLOWDOWN_LINES = 255         ; with the option "No slowdown": the game never runs late

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites; 0: the option is off)
WV_LEFT         = EXT + $201    ; 256 - M: the lowest low byte of a column x shown left
WV_K            = EXT + $202    ; columns of 32 pixels the enemy list's window is widened by
WV_PASS         = EXT + $203    ; the enemy list's pass: 0 the game's, 1 original, 2 wide
WV_FREEZE       = EXT + $204    ; non-zero: the enemies outside the original window asleep
WV_TINT_ON      = EXT + $205    ; non-zero: the asleep enemies in grey
WV_TWO          = EXT + $206    ; non-zero: an entry made in a margin needs two free slots
WV_T0           = EXT + $207    ; scratch
WV_T1           = EXT + $208
WV_REACH        = EXT + $209    ; non-zero: Batman's weapons fly into the margins (option off)
WV_PREV         = EXT + $20C    ; the wide window of the frame before ($A0-$A3 of the wide pass)
WV_GAP          = EXT + $210    ; the smooth scrolling: Batman's rounded distance to the camera
WSEEN           = EXT + $220    ; per slot: 0 until the object has run once since it was made
WSLEEP          = EXT + $230    ; per slot: non-zero while the object is asleep (drawn grey)

; The game. Batman (Japan) (-D JAPAN), on Sunsoft's FME-7, has the same code and RAM but for its
; main loop, from $DD29 on 4 bytes later.
.ifdef JAPAN
BANKS_C_D       = $DF09         ; maps banks 12 and 13 at $8000 and $A000
.else
BANKS_C_D       = $DF05
.endif
WAIT_NMI        = $C47C         ; the main loop's wait for the next frame
SPAWNER         = $8000         ; bank 7: the enemy list (window, removals, entries)
SPAWN_ENTRIES   = $8C21         ; bank 7: the list's entries (after the removals)
SPAWN_END       = $8C17         ; bank 7: keeps the window in $A0-$A3, returns
SLOT_BITS       = $8C0A         ; bank 7: the bit of slot X in $A4 (slots 0-7), $A5 (8-12)
NEXT_SLOT       = $8116         ; bank 12: the object loop's next slot
OBJ_KIND        = $0540         ; an object's routine
OBJ_X_HI        = $0580         ; its x: screen, pixel
OBJ_X_LO        = $0590
ACTIVE_LO       = $A4           ; a bit per slot in use (0-7, then 8-12 in $A5)
ACTIVE_HI       = $A5
CAMERA_X_HI     = $DA
CAMERA_X_LO     = $DB
BATMAN_X        = $D4           ; Batman's x (pixel), with its 256ths: the camera follows it
BATMAN_X_FRAC   = $D5
CAMERA_Y_HI     = $D8
CAMERA_Y_LO     = $D9
WIN_LEFT        = $1D           ; the enemy list's window across: screen << 4 | column of 32
WIN_RIGHT       = $1F
DRAW_SLOT       = $01           ; the sprite builder's object
DRAW_X          = $02           ; the column's screen x, low byte
DRAW_XH         = $0E           ; its high byte
OAM_X           = $0203
PRESSED         = $F5           ; the buttons pressed this frame: A B Select Start Up Down Left Right
AREA_END        = $CF           ; bit 6: the area is over, the next one comes (the main loop's end)
ENEMY_FIRST     = 1             ; the enemy list's slots
ENEMY_LAST      = 6

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The main loop's wait ($DE66, in place of JSR $C47C): the extension's settings for the next
; frame, then the wait.
wide_frame:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    STA      WIDE_REQ
    TAY                                 ; Y = the host's margin
    LDA      WIDE_OPTIONS               ; the objects follow it with the option margin_enemies
    AND      #OPT_ENEMIES
    BEQ      @objects
    TYA
@objects:
    STA      WV_M
    SEC                                 ; the left margin's lowest low byte: 256 - M
    LDA      #$00
    SBC      WV_M
    STA      WV_LEFT
    LDA      WV_M                       ; K = (M + 31) / 32
    CLC
    ADC      #31
    ROR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_K
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$02                       ; sprites free of the extents
    STA      WIDE_LAYOUT
    LDA      WV_M                       ; the enemies asleep outside the original window
    BEQ      @asleep
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
@asleep:
    STA      WV_FREEZE
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    STA      WV_TINT_ON
    LDA      WV_M                       ; Batman's weapons into the margins: the option off
    BEQ      @reach
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    EOR      #OPT_ATTACKS_4_3
@reach:
    STA      WV_REACH
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    STA      WV_TWO
    LDA      WIDE_OPTIONS               ; no slowdown: nearly a frame more
    AND      #OPT_NO_SLOWDOWN
    BEQ      @overclock
    LDA      #NO_SLOWDOWN_LINES - OVERCLOCK_LINES
@overclock:
    CLC
    ADC      #OVERCLOCK_LINES
    STA      WIDE_OVERCLOCK
    JMP      WAIT_NMI

; ---------------------------------------------------------------------------- ;
; The sprite builder. A column of an object, forward ($CB94) and backward ($CC0E) sprite order,
; in place of LDA $0E / BNE (past it): drawn when its x, $0E:$02, is within [-M, 256 + M).
wide_column_forward:
    JSR      wide_shown
    BCC      @hidden
    JMP      $CB98
@hidden:
    JMP      $CBC0

wide_column_backward:
    JSR      wide_shown
    BCC      @hidden
    JMP      $CC12
@hidden:
    JMP      $CC3A

; Carry set when the column at $0E:$02 is shown.
wide_shown:
    LDA      DRAW_XH
    BEQ      @shown
    LDY      WV_M
    BEQ      @hidden
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hidden
    LDA      DRAW_X                     ; left margin: x >= -M
    CMP      WV_LEFT
    RTS
@right:
    LDA      DRAW_X                     ; right margin: x - 256 < M
    CMP      WV_M
    BCS      @hidden
@shown:
    SEC
    RTS
@hidden:
    CLC
    RTS

; A sprite's x ($CBA8, $CC22, in place of LDA $02 / STA $0203,X): its high byte, and its flags
; (asleep: grey).
wide_sprite_x:
    LDA      DRAW_XH
    STA      WIDE_SPRHI,x
    STY      WV_T1                      ; Y is the builder's
    LDY      DRAW_SLOT
    LDA      WSLEEP,y
    LDY      WV_T1
    AND      WV_TINT_ON
    BEQ      @plain
    LDA      #$01
    STA      WIDE_SPRHI + 1,x
@plain:
    LDA      DRAW_X
    STA      OAM_X,x
    RTS

; The next column ($CBFD, $CC77, in place of INC $0E / BNE (the object's end), on a carry of the
; column's x): with margins the object goes on until its columns pass 512 (none of them shows
; past 256 + M). (The game reads the builder's scratch $02 later, bank 7 $998E.)
wide_next_forward:
    JSR      wide_next
    BEQ      @end
    JMP      $CC01
@end:
    JMP      $CC05

wide_next_backward:
    JSR      wide_next
    BEQ      @end
    JMP      $CC7B
@end:
    JMP      $CC7F

; Z set when the object ends: without margins as the game's (the high byte no longer 0, the
; scratch bytes the game reads later left as its own), with them past 512.
wide_next:
    INC      DRAW_XH
    LDA      WV_M
    BNE      @wide
    LDA      DRAW_XH
    BEQ      @goes_on
    LDA      #$00
    RTS
@wide:
    LDA      DRAW_XH
    CMP      #$02
    RTS
@goes_on:
    LDA      #$01
    RTS

; ---------------------------------------------------------------------------- ;
; The enemy list (the main loop's JSR $8000 at $DD83, bank 7 mapped at $8000): with the margins,
; a pass with the original window that makes the entries reaching it, without the removals,
; then one with the wide window, with them. Each pass keeps its own window of the frame before.
wide_spawner:
    LDA      WV_K
    BNE      @wide
    JMP      SPAWNER
@wide:
    LDA      #$01
    STA      WV_PASS
    JSR      SPAWNER
    JSR      wide_swap_window
    LDA      #$02
    STA      WV_PASS
    JSR      SPAWNER
    JSR      wide_swap_window
    LDA      #$00
    STA      WV_PASS
    RTS

wide_swap_window:
    LDX      #$03
@swap:
    LDA      $A0,x
    LDY      WV_PREV,x
    STA      WV_PREV,x
    STY      $A0,x
    DEX
    BPL      @swap
    RTS

; The window is worked out (bank 7 $8B5E, in place of LDA #0 / STA $10, before the removals):
; the original pass leaves the removals out; the wide pass widens the window across by K columns
; each side.
wide_window:
    LDA      WV_PASS
    CMP      #$01
    BNE      @wide
    PLA                                 ; the original window: on to the entries
    PLA
    JMP      SPAWN_ENTRIES
@wide:
    CMP      #$02
    BNE      @done
    LDA      WIN_LEFT                   ; left: column - K, at least 0
    JSR      wide_linear
    SEC
    SBC      WV_K
    BCS      @left
    LDA      #$00
@left:
    JSR      wide_packed
    STA      WIN_LEFT
    LDA      WIN_RIGHT                  ; right: column + K, at most screen 7's column 7
    JSR      wide_linear
    CLC
    ADC      WV_K
    CMP      #$40
    BCC      @right
    LDA      #$3F
@right:
    JSR      wide_packed
    STA      WIN_RIGHT
@done:
    LDA      #$00
    STA      $10
    RTS

; screen << 4 | column (0-7) to screen * 8 + column, and back.
wide_linear:
    PHA
    AND      #$07
    STA      WV_T0
    PLA
    LSR      A
    AND      #$78
    ORA      WV_T0
    RTS

wide_packed:
    PHA
    AND      #$07
    STA      WV_T0
    PLA
    ASL      A
    AND      #$F0
    ORA      WV_T0
    RTS

; An entry is made in slot X (bank 7 $8CCC, in place of INC $AF / LDA $8C0A,X): in the wide pass
; with the option margin_reserve, only while another slot of the six is free (else the game's
; way out when no slot is free: the window kept, nothing made). The object will run once.
wide_take:
    LDA      WV_PASS
    CMP      #$02
    BNE      @take
    LDA      WV_TWO
    BEQ      @take
    LDY      #ENEMY_FIRST               ; another free slot?
@search:
    CPY      #ENEMY_LAST + 1
    BEQ      @full
    STX      WV_T0
    CPY      WV_T0
    BEQ      @next
    JSR      wide_slot_used
    BEQ      @take
@next:
    INY
    BNE      @search
@full:
    PLA
    PLA
    JMP      SPAWN_END
@take:
    LDA      #$00
    STA      WSEEN,x
    STA      WSLEEP,x
    INC      $AF
    LDA      SLOT_BITS,x
    RTS

; Z clear when slot Y (0-7) is in use.
wide_slot_used:
    LDA      #$01
    STY      WV_T1
@bit:
    DEC      WV_T1
    BMI      @test
    ASL      A
    BNE      @bit
@test:
    AND      ACTIVE_LO
    RTS

; ---------------------------------------------------------------------------- ;
; The object loop (bank 12 $80B4, in place of LDA $0540,X before its routine's dispatch): an
; enemy of the list outside the original window is asleep (drawn, its routine not run), once it
; has run the frame it was made in.
wide_object:
    LDA      #$00
    STA      WSLEEP,x
    LDA      WV_FREEZE
    BEQ      @run
    CPX      #ENEMY_FIRST
    BCC      @run
    CPX      #ENEMY_LAST + 1
    BCS      @run
    LDA      WSEEN,x
    BEQ      @first
    SEC                                 ; its x on the screen, high byte: within [-64, 320)?
    LDA      OBJ_X_LO,x
    SBC      CAMERA_X_LO
    STA      WV_T0
    LDA      OBJ_X_HI,x
    SBC      CAMERA_X_HI
    BEQ      @run                       ; 0-255
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @asleep
    LDA      WV_T0                      ; -64 and up
    CMP      #$C0
    BCS      @run
    BCC      @asleep
@right:
    LDA      WV_T0                      ; below 320
    CMP      #$40
    BCC      @run
@asleep:
    LDA      #$FF
    STA      WSLEEP,x
    PLA
    PLA
    JMP      NEXT_SLOT
@first:
    LDA      #$01
    STA      WSEEN,x
@run:
    LDA      OBJ_KIND,x
    RTS

; ---------------------------------------------------------------------------- ;
; The objects' screen test (bank 13 $BC42 at $A000, called by their routines after a move: $22
; non-zero, off the screen, removes most of them), across, at $BC54 in place of STY $22 / TYA /
; BEQ / RTS (A, Y = the low and high bytes of the object's x on the screen, X its slot): within
; the wide view the object is on the screen across, but for Batman's weapons (slots 10-12) with
; the option attacks_4_3.
wide_onscreen:
    STA      WV_T0
    CPY      #$00
    BEQ      @down
    LDA      WV_M
    BEQ      @off
    CPX      #10
    BCC      @wide
    LDA      WV_REACH
    BEQ      @off
@wide:
    CPY      #$01
    BEQ      @right
    CPY      #$FF
    BNE      @off
    LDA      WV_T0                      ; left margin: x >= -M
    CMP      WV_LEFT
    BCS      @down
    BCC      @off
@right:
    LDA      WV_T0                      ; right margin: x - 256 < M
    CMP      WV_M
    BCC      @down
@off:
    STY      $22
    RTS
@down:
    JMP      $BC5A

; The gun's shot (bank 12 $9F7A, in place of its two tests of its x on the screen): carry set
; when it is gone, past the screen, or with the option off past the wide view.
wide_gun:
    SEC
    LDA      OBJ_X_LO,x
    SBC      CAMERA_X_LO
    STA      WV_T0
    LDA      OBJ_X_HI,x
    SBC      CAMERA_X_HI
    BEQ      @on
    TAY
    LDA      WV_REACH
    BEQ      @off
    CPY      #$01
    BEQ      @right
    CPY      #$FF
    BNE      @off
    LDA      WV_T0
    CMP      WV_LEFT
    BCS      @on
@off:
    SEC
    RTS
@right:
    LDA      WV_T0
    CMP      WV_M
    BCS      @off
@on:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (aid, the pause's wait for Select at $C81A, in place of LDA $F5 / AND #$20): Start
; in the pause ends it and sends Batman on to the next area ($CF bit 6, as at an area's end).
wide_pause:
    LDA      PRESSED
    AND      #$10
    BEQ      @plain
    LDA      #$40
    STA      AREA_END
    LDA      #$20
    RTS
@plain:
    LDA      PRESSED
    AND      #$20
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (aid, the main loop's JSR $DF05 at $DD86, after the scroll; Japan $DD8A): the camera,
; across and down, reported for the picture the next frame shows.
wide_smooth:
    LDA      CAMERA_X_LO
    STA      REPORT + 1
    LDA      CAMERA_X_HI
    STA      REPORT + 2
    ; The camera follows Batman's x ($D4:$D5, pixels and 256ths) rounded to the pixel, at a
    ; distance that depends on which way he walks: the gap to the camera's pixel is within half
    ; a pixel, which the fraction XOR a half gives as a forward shift (the playfield slides
    ; forward only, so the picture sits half a pixel behind and glides at his speed). Taken
    ; while the rounded distance stays that of the frame before (the camera following him, or
    ; both still); when he walks in a still screen the camera shows its whole pixel.
    LDA      BATMAN_X_FRAC
    CMP      #$80                       ; C: his x rounds up
    LDA      BATMAN_X
    ADC      #$00
    SEC
    SBC      CAMERA_X_LO                ; the rounded distance
    CMP      WV_GAP
    STA      WV_GAP
    BNE      @whole
    LDA      BATMAN_X_FRAC
    EOR      #$80
    STA      REPORT + 3
    LDA      #$03
    BNE      @report
@whole:
    LDA      #$01
@report:
    STA      REPORT
    JMP      BANKS_C_D

wide_end:
.assert wide_end <= $2800, error, "widescreen code past the zone's resident 2 KiB"
```

### B. `tools/build.py`

```python
"""Builds the Batman - The Video Game (USA) widescreen hack pack.

Usage: python -I tools/build.py <Batman - The Video Game (USA), (Europe) or (Japan).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3, each hook a 16 KiB bank and a CPU
address, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65,
run through WSL when not on the PATH) for $2000, the zone fantôme, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked (widescreen MMC5: its registers and RAM
at $3000 for the pack's code). Nothing goes in the game's free space and the ROM keeps its size.

The widescreen has two groups: "core" (the settings of each frame, the sprites of the objects in
the margins) and "enemies" (the enemy list's window widened, the enemies outside the original one
asleep); the aids are components of their own: "invincible" (no hook code, two bytes) and
"smooth_scroll" (the camera reported once the scroll is done).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x13C6617E
JAPAN = 0x4D7859A9              # Batman (Japan): Sunsoft's FME-7 (mapper 69), the same code but
                                # for the main loop, 4 bytes later from $DD29 on (JAPAN_PLACES)
EUROPE = 0xD0F70E36             # Batman - The Video Game (Europe): the USA's code but for bank 15
                                # (the NMI, the sound), a few tables (banks 3, 12, 13): PAL
BANK_SIZE = 0x2000              # MMC3: 8 KiB PRG banks
PACK_START = 0x2000             # the pack's code: the zone fantôme, below the extension at $3000
PACK_SIZE = 0x0800              # the resident 2 KiB

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def offset_of(bank, address):
    """File offset (data without header) of `address` in PRG bank `bank`; the fixed banks 14
    and 15 are at $C000 and $E000."""
    if address >= 0xC000:
        bank = 14 if address < 0xE000 else 15
    return bank * BANK_SIZE + (address & 0x1FFF)


def pack_place(offset, address):
    """The place of format 2 for `offset` in the PRG-ROM, run at `address`: its 16 KiB bank, and
    the address with the offset's place in that bank (an 8 KiB bank's half of it)."""
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def hooks(sym):
    """The widescreen's patches by group: (bank, address, original bytes, new bytes); bank None
    for the fixed banks."""
    core, enemies = [], []

    def put(group, bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([0xEA]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        group.append((bank, address, original, new))

    # The main loop's wait: the extension's settings for the next frame.
    put(core, None, 0xDE66, '20 7c c4', jsr(sym['wide_frame']))
    # The sprite builder ($CA20): an object's columns within the wide view, each sprite's high
    # byte, the columns past the right edge, forward and backward sprite order.
    put(core, None, 0xCB94, 'a5 0e d0 28', jmp(sym['wide_column_forward']))
    put(core, None, 0xCC0E, 'a5 0e d0 28', jmp(sym['wide_column_backward']))
    put(core, None, 0xCBA8, 'a5 02 9d 03 02', jsr(sym['wide_sprite_x']))
    put(core, None, 0xCC22, 'a5 02 9d 03 02', jsr(sym['wide_sprite_x']))
    put(core, None, 0xCBFD, 'e6 0e d0 04', jmp(sym['wide_next_forward']))
    put(core, None, 0xCC77, 'e6 0e d0 04', jmp(sym['wide_next_backward']))
    # The enemy list: run twice from the main loop, its window widened in the second pass, an
    # entry made in a margin with two free slots; the object loop's sleep.
    put(enemies, None, 0xDD83, '20 00 80', jsr(sym['wide_spawner']))
    put(enemies, 7, 0x8B5E, 'a9 00 85 10', jsr(sym['wide_window']))
    put(enemies, 7, 0x8CCC, 'e6 af bd 0a 8c', jsr(sym['wide_take']))
    put(enemies, 12, 0x80B4, 'bd 40 05', jsr(sym['wide_object']))
    # The objects' screen test across (bank 13 at $A000), and the gun's own.
    put(enemies, 13, 0xBC54, '84 22 98 f0 01 60', jmp(sym['wide_onscreen']))
    put(enemies, 12, 0x9F7A, 'bd 90 05 38 e5 db bd 80 05 e5 da c9 01 b0 4e bd 90 05 38 e5 db '
        'bd 80 05 e5 da 30 41', jsr(sym['wide_gun']) + bytes([0xB0, 0x58]) + jmp(0x9F96))
    return {'core': core, 'enemies': enemies}


# The game's code the hack's code relies on, by group: (bank, address, length). Core: where the
# sprite builder goes on for a column shown, hidden, the next column and the object's end, both
# orders, and the wait. Enemies: the enemy list's entry, its entries after the removals, its end
# (the window kept), the slots' bits, the object loop's next slot.
CHECKS = {
    'core': [(None, 0xCB98, 3), (None, 0xCBC0, 3), (None, 0xCC12, 3), (None, 0xCC3A, 3),
             (None, 0xCC01, 4), (None, 0xCC05, 2), (None, 0xCC7B, 4), (None, 0xCC7F, 2),
             (None, 0xC47C, 16)],
    'enemies': [(7, 0x8000, 3), (7, 0x8C21, 3), (7, 0x8C17, 10), (7, 0x8C0A, 7),
                (12, 0x8116, 3), (7, 0x8CA9, 0x23), (13, 0xBC5A, 0x13), (12, 0x9F96, 3),
                (12, 0x9FD7, 3)],
}

# Level select: the pause's wait for Select ($C81A); it relies on the main loop's end, which
# takes $CF bit 6 to the next area ($DE5D).
LEVEL_SELECT = (None, 0xC81A, 'a5 f5 29 20')
# Smooth scrolling: the main loop's JSR $DF05 once the scroll is done.
SMOOTH = (None, 0xDD86, '20 05 df')
# Invincible: each DEC $B7 (Batman's life) made two NOPs: the hazards of the background (bank
# 4), an enemy's or a shot's contact (bank 7), and bank 8's.
INVINCIBLE = [(4, 0x9426, 'c6 b7', 'ea ea'), (4, 0x944F, 'c6 b7', 'ea ea'),
              (4, 0x9B0A, 'c6 b7', 'ea ea'), (7, 0x9A10, 'c6 b7', 'ea ea'),
              (8, 0x9E31, 'c6 b7', 'ea ea')]


# Where Batman (Japan) has the USA's places the pack hooks or checks in its main loop, and the
# hooks whose bytes differ there (a JSR's target moved).
JAPAN_PLACES = {0xDE66: 0xDE6A, 0xDD83: 0xDD87, 0xDD86: 0xDD8A, 0xDE5D: 0xDE61}
JAPAN_ORIGINAL = {0xDD86: '20 09 df'}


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
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)],
                   check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, crc, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    if crc == JAPAN:
        extra.append('JAPAN')
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    def moved(bank, address):
        return JAPAN_PLACES.get(address, address) if crc == JAPAN and bank is None else address

    def place(bank, address):
        address = moved(bank, address)
        return pack_place(offset_of(bank, address), address)

    def checked(bank, address, original):
        if crc == JAPAN and bank is None and address in JAPAN_ORIGINAL:
            original = JAPAN_ORIGINAL[address]
        original = bytes.fromhex(original) if isinstance(original, str) else bytes(original)
        address = moved(bank, address)
        at = offset_of(bank, address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        return original

    europe, japan = crc == EUROPE, crc == JAPAN
    name = ('Batman (Japan)' if japan else 'Batman - The Video Game ('
            + ('Europe' if europe else 'USA') + ')') + ' widescreen'
    result_pack = hackpack.Pack(name, code[:used], region='pal' if europe else 'ntsc',
                                mappers=(69,) if japan else (4,))
    widescreen = result_pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    for group, patches in hooks(sym).items():
        for bank, address, original, new in patches:
            groups[group].hook(*place(bank, address), checked(bank, address, original), new)
    if INVINCIBLE:
        aid = result_pack.component('invincible').group('invincible', label='Invincible',
                                                        label_fr='Invincible')
        for bank, address, original, new in INVINCIBLE:
            aid.hook(*place(bank, address), checked(bank, address, original),
                     bytes.fromhex(new))
    select = result_pack.component('level_select').group(
        'level_select', label='Level select (pause, then Start: next area)',
        label_fr='Sélecteur de niveau (pause, puis Start : zone suivante)')
    bank, address, original = LEVEL_SELECT
    select.check(*place(None, 0xDE5D), 0x20)
    select.hook(*place(bank, address), checked(bank, address, original),
                jsr(sym['wide_pause']))
    smooth = result_pack.component('smooth_scroll').group(
        'smooth_scroll', label='Smooth scrolling (from game RAM)',
        label_fr='Défilement lissé (RAM du jeu)')
    bank, address, original = SMOOTH
    smooth.hook(*place(bank, address), checked(bank, address, original),
                jsr(sym['wide_smooth']))
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    result_pack.states(to_off=True, to_on=True)
    result = result_pack.build(data, 0x20000)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({sym["wide_end"] - PACK_START} of code), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    image = bytearray(open(sys.argv[1], 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:])
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE, JAPAN), 'not Batman - The Video Game (USA), (Europe), (Japan)'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, crc, sys.argv[3])
        return
    sys.exit(__doc__)


if __name__ == '__main__':
    main()
```
