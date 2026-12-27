# Vice: Project Doom (USA): the widescreen hack

This document describes completely the modification of *Vice: Project Doom (USA)* (and its
Japanese build *Gun-Dec*) that Zaxnes ships as a built-in hack pack. The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `vicewide/disasm/zaxnes-local` (`SOURCE.txt`), the fixed
banks and the banked code the hack touches read from the ROM's bytes with a 6502 disassembler, at
the addresses this document gives.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Vice: Project Doom (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `753768A6` |
| Other build | *Gun-Dec (Japan)*, CRC-32 `619BEA12`: pack `vice-japan-widescreen.zxpk` |
| Pack | `vice-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`, seen by the CPU at `$5000`-`$5FFF`), hooks in the fixed banks and in banks 10 and 12; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: 8 KiB banks 14 and 15 fixed at `$C000`/`$E000`; a 16 KiB bank n is mapped
  at `$8000` by `$DFC2` (8 KiB banks 2n and 2n+1, the current one kept in `$0E`).
- **The main loop** `$E427`: `JSR $E97B` (the wait for the NMI: `LDA $0F / CMP $11 / BEQ`, 9
  cycles a turn), the pad (`$D6EC`: held `$05`/`$06`, newly pressed `$07`/`$08`; A `$80`, B `$40`,
  Select `$20`, Start `$10`), the debug test `$E4C2`, the mode's handler from the table at `$E4A6`
  (`$90`), `JMP $E427` at `$E455`.
- **The modes** `$90`: 0 to 9 the side-scrolling stages (0 the platforms, 12 rows of 16 pixels;
  1 the climbing, 24 rows on one screen; 2, 6, 7 and 8 with a scenery the IRQ's splits scroll at
  other speeds; 4 and 5 the shooting galleries), `$0A` the driving stages, `$0B` the scenes (the
  title, the story, the game over), `$0C` the sound test, `$0D` the debug stage menu. `$91` is
  the mode's step (0 its start).
- **The map.** A stage's map is a list of columns of metatiles at `($9E)` in the 16 KiB bank
  `$A2`, `height` bytes a column (the table at `$F0C2`, the rows' band at `$EDF6`/`$EE00`); a
  metatile's four tiles at `($9C) + 4m`, its palette `($9A)[m] & 3`. The camera across is
  `$0C:$0B`, down `$0D`; `$AC` the last screen. The column drawn when the camera moves is the
  camera's column plus 17 scrolling right (`$EEE3`) or less 1 scrolling left (`$EEF0`), a row a
  pixel moved; the drawn metatiles also go to a ring at `$0400`/`$0500`.
- **The stage's list.** Each metatile drawn tests the list (`$F9B6`/`$F9C3`, `JMP $FE05`, bank 6):
  entries of 5 bytes per screen at `($BB)`, their x the column x 16 plus an offset. **Each entry
  has its own slot** (the low nibble of its byte 1, `$FEB3`): when the slot is busy the entry is
  lost (`$FEB8`, `BMI`). The game has no generator: no code reads the camera to place an enemy.
- **The objects.** 16 slots: 0 Quinn (the sight in the galleries), 1 to 3 his attacks (the hit
  loop `$F860` tests them against 15 to 4), 4 to 15 the enemies, their children (bank 12 `$8A97`/
  `$8ABE`: a free slot from 15 down). x on 16 bits in the world (`$01F0` low, `$0200` high), y
  `$0210`/`$0220`; `$0160` the state (bit 7 in use), `$0170` bit 4 off the screen. The objects'
  loop `$F1EE` runs each script (`JSR $F263` at `$F20D`) and its moves (`JSR $F225` at `$F21D`);
  an object is removed past `[-112, 368)` of the camera (`$F283`/`$F28E`). The collisions are on
  16 bits (`$FACE`, `$FB06`).
- **The sprites.** The draw loop `$C356` (slot `$2D`; `$C2EF` sets the screen x `$32:$31` and y
  `$28:$27`) builds the OAM at `$0700` in bank 10: path A `$80A5` (its x test `$80B2`, y `$80C3`),
  path B `$818F` (x `$81D9`); `$EBF4` ends the page (`$E990` hides the rest).
- **Quinn's life** `$27`'s single subtraction `$FCD0`/`$FCD6` (every hit), the enemies' contact
  `$FA53`, the hurting tiles `$D24C`, the crushing `$DD28` (each tested against the blink after a
  hit `$0180`); the time `$035E` counted down at `$FD7F`, its end a death; the pits `$CA61`/`$CA72`.
- **The game's debug.** A held at power-on sets `$93` bit 0; then the second pad's B opens the
  stage menu (mode `$0D`, `$E4D2`): Up and Down choose `$92` (0 to 21), A starts it.

## 3. The hack

### The frame (`wide_frame`, `$E455`)

The main loop's `JMP $E427` goes through the hack: in play (a side-scrolling or driving mode past
its start) the second sprite page's sprites of the last frame are hidden, the margin's edges
started at an area's start, the hack's records aged; out of play every record is dropped. The
overclock is written every frame: in play 18 lines at margin 0 (`HACK_LINES_0`); with an
objects' margin the frame's own counted work (`work_lines`): the band's objects (`WV_NB`), those
past the original band (`WV_NM`, the game's update and draw of each), the asleep ones' skipped
updates, the build's sprites, the entries the wide edge reads, the reserve's remakes, the
pictures, the entries through the spawn and the second page's sprites, each times its measured
cycles more than the original's (the probe's `CYCLOG`: the hack's code, the game's code it calls,
the game's work for the objects past the original band; a least-squares fit over 3464 frames of
5 stages at margins 64 and 128, its mean error about 700 cycles a frame; the fixed part, 2720
cycles, and a sprite's 128 then set by the lag measures), made lines of 113.67 cycles for the next
frame (the overclock is armed at line 240: a frame running late gets the last finished one's).
The drawn object's asleep state is kept for its sprites' tests (`sleep_cached`), which halved
the hack's own time. None in the scenes, 255 with `no_slowdown`. The
measures are in section 5.

### The margin decoder (`wide_decode/vice.rs`)

The margins are the stage's map read as the game's column draw reads it (`$9E`, `$9C`, `$9A`,
`$A2`, the tables `$F0C2`, `$EDF6`/`$EE00`), the rows outside the map's band (the parallax
sceneries of modes 2, 6, 7, 8, the status bar) from the nametables. A row is taken as the map's
when the nametable shows its tile and sub-palette on 26 of its 32 columns, and three quarters of
its tiles other than the row's most common one (the sky, a blank) as well: a row of blanks does
not pass for a scenery's row. A tile an object changes
(`$D279`) is drawn on the nametable only: the game draws the column from the map again when it
scrolls back, as the decoder does. The climbing stages (mode 1, one screen) keep empty margins
(their nametables mirror the screen); the driving stages (`$0A`: the road is the screen's width,
`$D3F7`) and the scenes too.

### The enemies in the margins (`margin_enemies`)

- **Band** (`$F28E`, `wide_band`): the removal band moved out by the margin; Quinn's attacks keep
  the original band with `quinn_attacks_4_3`.
- **Edge spawns** (`$EF02`, `wide_col`, `edge_made`): each column the camera's move brings to the
  wide view's edge has its list entries made there (`scan_column`, the game's own `$FEB3` with the
  hack's flag), a sweep of the margin's columns at an area's start or after a jump
  (`edge_start`). An entry the edge made is recorded (`WV_MADE`): when the game's own column
  reaches it, the game's make is suppressed (`wide_entry` at `$FEB3`), the object woken if asleep.
- **Slots** (`entry_x`): the game's own entry whose slot an object of the margins holds takes it
  back while that object is still ahead of its own column (`WV_MADE`; the margin's object
  evicted, its record kept for the reserve); a slot held by a child of such an object is freed the
  same way (`WV_CHILD`: the parent's slot + 1, cleared when the parent's column is reached); a slot
  held past the original band is freed as the original would have. A slot the game's own object
  holds (one the game made, or one whose column the game reached) is never taken: the game refuses
  its entry (`$FEB8`), which with `margin_reserve` waits for the slot (below).
- **Sprites** (bank 10 `$80B2`, `$80C3`, `$81D9`): a sprite in the margins goes to the second
  sprite page (`$3300`, its high x byte at `$3400 + 4n`), the game's own page unchanged: no
  on-screen sprite is pushed out of the 64. Each frame the page's sprites the last frame used past
  this frame's count are hidden (y `$F8`), all of them out of play (`frame_hide`).
- **From afar** (`$F3A8`, `wide_seen`): the op that hurts Quinn only when the object is on the
  screen counts the wide view. `$D279` (`wide_break`) the same for the op that turns an object
  into a tile.
- **Children** (bank 12 `$8ABE`, `wide_child`): the child of an object still ahead of its column is
  marked with its parent's slot, its slot given back with the parent's.
- **Standing on an object** (`$F557`, `wide_near`): the op that lets Quinn stand on an object
  (`$F552`, the op table `$F363`) tested the low bytes of the x distance only (24 pixels); with
  margins the 16-bit distance is used: an object 256 pixels away is far.
- **The galleries' sight** (`$CE23`, `wide_aim`): slot 0 in modes 4 and 5 is the sight, kept in
  `[16, 240]` of the screen by the game; without `quinn_attacks_4_3` it reaches the margins.

### Asleep, grey, reserve, slotless

- `margin_freeze` (`$F20D`, `$F21D`): an entry the wide edge made runs its first frame (its
  picture), then its script and moves are not run until the game's column makes it (the
  original's moment of its spawn, also for an entry placed left of its column that shows on the
  screen first) or it is hit.
- `margin_freeze_tint`: the asleep objects' sprites carry the second page's grey flag
  (`$3401 + 4n`).
- `margin_reserve`: an entry the edge reaches while its slot is busy, or whose object the game's
  entry evicted, waits in a record (8 at `$52B0`) and is made as soon as its slot is free, its
  place still off the 4:3 screen. The game's own entry that its slot refused (a live object the
  wider band keeps, `$FEB8`) waits too (`WV_RVGAME`, `$5608`) and is made as soon as the slot is
  free while its place is in the band `[-112 - OM, 368 + OM)`, on the 4:3 screen too (waiting there
  for the margins lost entries whose slot was taken again meanwhile): one enemy more rather than
  one lost.
- `margin_freeze_slotless` (`$EBF4`): an asleep object gives its slot back; its sprites are kept
  as a picture (8 pictures of 16 sprites, `$5500`, `$5800`-`$59FF`) drawn on the second page at
  its place, the object made again in its slot at the game's column. Past the second page's 64
  sprites the pictures drawn first turn each frame (`WV_SROT`), so none is left out for good.
- A new area (`$9E` reloaded, `$ED9D`, `records_area`): the sweeps start again, the reserve and the
  pictures are dropped (the game's columns make those entries), the records of the live objects the
  wide edge made are kept.

### Cycles

Every hook is the `margin_enemies` component's: with it off (and every aid off) the pack applies
no hook and costs no cycle. With it on and a margin of 0 each hook's path is the game's own work
plus a multiple of 9 cycles (the main loop's wait), 63 or 126 for the hooks that run in the
screens' changes (multiples of the 7 cycles of the `$2002` waits too); every hook's fast entry is
in the code's first page (`.assert`), so no branch crosses a page.

### Hack RAM (`EXT` = `$3000`, CPU `$5000`)

`$5200`-`$521F` scalars; `$5220`/`$5230` the made entries' pointers per slot, `$5240`/`$5250` their
column and row, `$5260` alive, `$5270` asleep, `$5280`/`$5290` the scripts, `$52A0` captured,
`$52B0`-`$52D7` the reserve, `$52E0` children, `$52F0` play; `$5601`-`$5604` the pictures' turn,
the overclock's product and the game's-own remake flag, `$5605`-`$5607` the frame's work,
`$5620`-`$5628` its counts, `$5608`-`$560F` the reserve's game-own
flags; `$5500`-`$554F` the slotless records,
`$5800`-`$59FF` their sprites. The second sprite page `$5300`-`$54FF` and the report `$57F0` are
left free.

## 4. Options and aids

| Key | Bit | Default | Label (EN / FR) | Code |
|---|---|---|---|---|
| `margin_enemies` | 0 | on | Enemies in the margins / Ennemis dans les marges | every hook of section 3 (component) |
| `invincible` | 1 | off | Invincible (pits still kill; the time stops at 1) / Invincible (les trous tuent toujours ; le temps s'arrête à 1) | `$FA53`, `$D24C`, `$DD28` tested as during the blink; `$FCD6` subtracts 0; `$FD7F` stops at 1 |
| `no_slowdown` | 2 | on | No slowdown / Sans ralentissements | `$E5C1`: overclock 255 each frame |
| `smooth_scroll` | 3 | off | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | `$E427`: the camera reported before the wait, frames on time only |
| `level_select` | 4 | off | Level select (Select on the title or a story scene: Up/Down, then A) / Choix du niveau (Select sur le titre ou une scène : Haut/Bas, puis A) | `$E4C2`: Select newly pressed in mode `$0B` opens `$E4D2` |
| `margin_freeze` | 5 | on | Enemies ahead in the margins wait asleep / Les ennemis en avance dans les marges attendent endormis | `$F20D`, `$F21D` |
| `margin_freeze_tint` | 6 | on | Asleep enemies greyed / Ennemis endormis grisés | the second page's flag |
| `quinn_attacks_4_3` | 7 | on | Quinn's attacks limited to 4:3 / Attaques de Quinn limitées au 4:3 | slots 1-3: band and sprites 4:3, the sight `[16, 240]` |
| `margin_reserve` | 9 | on | Enemies of the margins wait for their slot (reserve) / Les ennemis des marges attendent leur emplacement (réserve) | `reserve_slot_*` |
| `margin_freeze_slotless` | 10 | on | Asleep enemies take no slot (pictures) / Les ennemis endormis ne prennent pas d'emplacement (images) | `$EBF4`, `slotless_frame` |

**Not here, with their reasons.**

- `margin_edge_spawns`: the game has no generator (every enemy is a list entry with its own slot,
  `$FE05`, or a child of an object, bank 12 `$8ABE`; the camera is read only by the follow, the
  scroll and the removal band).
- The driving stages: their road is the screen's width (`$D3F7`): no margins, no margin enemies.
- The climbing stages (mode 1) keep empty margins: one screen, its nametables mirrored; their
  vertical-scroll spawns (`$EF08`/`$EF1A`) are left to the game.
- `smooth_scroll` reports nothing in the parallax modes 2, 6, 7 and 8 (the IRQ splits scroll the
  scenery at other speeds) and on a late frame (a slowdown).
- No flicker option: the game hides no sprite of its own; it only starts the OAM 4 sprites lower
  each frame in play (`$E432`: `$1C` less 16), so the flicker past 8 sprites on a line is the
  console's, which Zaxnes' own sprite limit setting removes. The margins' sprites go to the second
  page.

## 5. Checks

- **Parity.** A 6000-frame play from power-on (the debug start, stage 3-1 and on), every option
  off: CPU RAM equal to the original's at every 250 frames, margins 0 and 128, USA and Japan.
- **Decoder.** The model against the nametables in 3-1: 1456 tiles equal, 32 different (the
  column being drawn); pictures continuous at margin 128 in 3-1, 2-1 (parallax from the
  nametables), the gallery 4-2; driving and climbing empty.
- **Entries.** An entry log build (`ENTRYLOG`) over 2000 frames from the starts of stages 1, 2,
  3, 5, 6, 7, 8, 9, 14 and 15 with the same pad: with margin 128, the defaults and `invincible`
  (the same play as the original's run with `invincible`), every entry the original makes is made at margins 128 and 64, but one of 1-1 at 128 (`), whose column the wide run never reaches: its Quinn falls in a pit twice and starts again.
  With the defaults alone one entry of 8-1 (`$92CA`, slot 4) is not: the original's run stalls 200
  frames and dies at another place, its slot-4 enemy leaving the band, while the wide run goes on
  with that enemy alive inside the original band (58 pixels left of the screen): its entry waits in
  the reserve, the slot never freed before the death. A reserve test build (`RES_TEST`, every edge
  spawn waits for the game's column) makes the original's entries.
- **Lag** (`no_slowdown` off, missed NMIs = the change of `$94` less that of `$11`; the original is
  the pack with `invincible` only at margin 0, the pack has the defaults with `invincible`, `$6E3`).
  The plays part after a while (a death, a ledge taken another way), so the missed NMIs are
  compared when the camera first reaches the same places, the original's against margin 128 and
  64: `walk1` 2000 frames, 8-1 at `$200`/`$300`/`$400`: 78/68/68, 128/142/131, 217/219/216; 3-1
  12/14/13. `walk1` for 300 frames then standing: 7-1 at `$156` 15/11/12, 1-1 at `$129` 10/8/9,
  9-1 at `$27E` 21/21/22. For 600 frames: 8-1 at `$22B` 85/76/76, 1-1 at `$297` 70/59/58. In all
  430 against 408 and 406. The weights' first fit (3464 frames) left the busier stages lagging
  more (8-1 at `$400` 323); the fixed part 200 lagged less, 170 these. The fixed overclocks of the
  first rounds (48 lines, then 168) lagged 276 against 40 and 351 against 238.- **Aids.** Level select: Select in a scene opens the menu, Up x3 then A starts 4-1. Invincible: an
  enemy pinned on Quinn leaves his life at 20 (13 without), the time poked to 2 stays at 1 alive.
  Smooth scrolling: the report equal to the picture's camera over 126 frames at margins 0 and 128.
- **Gun-Dec (Japan).** Built from the same source (its code from `$D58B` to `$DFD2` 31 bytes lower:
  `$DD09`, `$DFA3`), run to 3-1 with the margins and their enemies.

## Appendices

### A. `src/wide.s`

```asm
; Vice: Project Doom (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/vice.rs): the stage's map.
;
; The game's logic runs in its main loop ($E427): it waits for the NMI at $E97B, reads the pads
; ($E446, JSR $D6EC) and runs the mode's handler. The frame's settings are made at that pad read
; (wide_frame). The enemies' code runs in the main loop too (hooks of the core, their options'
; bits read by the code); with no objects' margin it gives the game's own results. Each aid's
; code runs only while its option is on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites, OAM format
PAGE2_HI        = EXT + $400    ; their x's high byte at +4n, flags at +4n+1 (bit 0: grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; Options.
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
.ifndef RES_TEST
RES_TEST        = 0             ; (a test build sets 1: every wide spawn waits in the reserve)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 18            ; the overclock in play at margin 0 (margin_enemies on): at the first
.endif                          ; frame whose lag differs from the original's, 16 lagged more in 7
                                ; stages of 7, 20 less in 7 of 7, 18 4 more, 3 less. With an objects'
                                ; margin the frame's counted work (work_lines).
OM_MAX          = 128

; Hack RAM ($3200-$32FF, then $3500 up: $3300-$34FF is the second sprite page).
WV_LO           = EXT + $200    ; scratch
WV_HI           = EXT + $201
WV_OM           = EXT + $202    ; the objects' margin of this frame (0: the original)
WV_P2N          = EXT + $203    ; the second page's sprites placed this frame (x 4)
WV_P2OLD        = EXT + $204    ; and the last frame's
WV_DIRTY        = EXT + $21F    ; the records were used since they were last cleared
WV_PLAY         = EXT + $2F0    ; $FF in play (a side-scrolling mode past its start), else 0

; The game.
RESET_GO        = $E3A0         ; the reset after its SEI and CLD
MAIN_LOOP       = $E427         ; the main loop's start (its wait for the NMI)
CAMERA_X        = $0B           ; the camera across, pixels
CAMERA_X_HIGH   = $0C
SUBSTATE        = $91           ; the mode's state: 0 its start
MODE            = $90           ; the mode: 0-9 the side-scrolling stages, $0A driving, $0B-$0D
                                ; the scenes, the title and the debug menus

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The hooks' entries, in the code's first page (no branch taken here crosses a page). Without an
; objects' margin each one does the game's own instructions and returns, its time a multiple of 9
; cycles more than the game's: the main loop's wait for the NMI ($E97B: LDA $0F / CMP $11 / BEQ)
; takes 9 cycles a turn, so that the game goes on from each NMI on the cycle it would without the
; hack (its waits on $2002 in the screens' changes, $E923, then see the same race). The extra
; cycles of each entry are counted in its comment (the game's instructions excluded).

; The removal band ($F28E, JMP in place of LDA $01F0,X / SEC / SBC $0B / TAY / LDA $0200,X /
; SBC $0C, on at $F29A): extra 3 + 6 + 6 of padding + 3 = 18.
wide_band:
.ifdef COUNTS
    INC      EXT + $F00 + 0
.endif
    LDA      WV_OM
    BNE      @x
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    TAY
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    NOP
    NOP
    NOP
    JMP      BAND_BACK
@x:
    JMP      band_x

; The objects' column draw ($EF02, JSR in place of JSR $F99E): extra 6 + 6 + 6 = 18.
wide_col:
.ifdef COUNTS
    INC      EXT + $F00 + 1
.endif
    JSR      TILE_DRAW
    LDA      WV_OM
    BNE      @x
    RTS
@x:
    JMP      col_x

; The entry's spawn ($FEB3, JSR + 2 NOP in place of LDA ($25),Y / AND #$0F / TAX): extra 6 + 6
; + 41 of padding + 6 + 4 = 63.
wide_entry:
.ifdef COUNTS
    INC      EXT + $F00 + 2
.endif
    LDA      WV_OM
    BNE      @x
    LDX      #$07                   ; 36 of padding (63: the stage's start draws its screen with
:   DEX                             ; the NMI off, between waits on $2002)
    BNE      :-
    LDA      ($25),Y
    AND      #$0F
    TAX
    NOP
    JMP      :+
:
.ifdef ENTRYLOG
    JSR      log_entry
.endif
    RTS
@x:
    JMP      entry_x

; A sprite's x and y tests (bank 10 $80B2 and $80C3, JSR in place of TXA / ADC $32 and $28, the
; game's BNE kept): extra 6 + 6 + 6 = 18.
wide_sxa:
.ifdef COUNTS
    INC      EXT + $F00 + 3
.endif
    LDA      WV_OM
    BNE      @x
    TXA
    ADC      $32
    RTS
@x:
    JMP      sxa_x

wide_sya:
.ifdef COUNTS
    INC      EXT + $F00 + 4
.endif
    LDA      WV_OM
    BNE      @x
    TXA
    ADC      $28
    RTS
@x:
    JMP      sya_x

; Path B's x test (bank 10 $81D9, JSR / BNE $820A / NOP in place of LDA $30 / BNE $820A / LDY $2E):
; Y is $2E on both ways (the game's skip reloads it), the branch on itself evens the two ways out
; (the game's: 8 cycles on, 7 off): extra 36 either way (10 of padding).
wide_sxb:
.ifdef COUNTS
    INC      EXT + $F00 + 5
.endif
    LDA      WV_OM
    BNE      @x
    LDY      $2E
    NOP
    NOP
    NOP
    NOP
    NOP
    LDA      $30
    BEQ      :+
:   LDA      $30
    RTS
@x:
    JMP      sxb_x

; The object loop's script and moves ($F20D and $F21D, JSR in place of JSR $F263 and $F225): extra
; 4 + 2 + 3 = 9.
wide_ai:
.ifdef COUNTS
    INC      EXT + $F00 + 6
.endif
    LDA      WV_SLEEP,X
    BNE      @x
    JMP      OBJ_RUN
@x:
    JMP      ai_x

wide_post:
.ifdef COUNTS
    INC      EXT + $F00 + 7
.endif
    LDA      WV_SLEEP,X
    BNE      @x
    JMP      OBJ_AFTER
@x:
    JMP      post_x

; After the game's objects are drawn ($EBF4, JSR / JMP $EBFB in place of LDA $21 / BEQ / JSR
; $E990): extra 6 + 6 + 6 of padding + 6 + 3 = 27 either way.
wide_after_draw:
.ifdef COUNTS
    INC      EXT + $F00 + 8
.endif
    LDA      WV_OM
    BNE      @x
    NOP
    NOP
    NOP
    LDA      $21
    BEQ      @r
    JSR      SPRITES_HIDE
@r:
    RTS
@x:
    JMP      after_x

; An object's child (bank 12 $8ABE, JSR + 2 NOP in place of ASL A / TAY / LDA $9E10,Y): extra 6 +
; 6 + 5 of padding + 6 + 4 = 27.
wide_child:
.ifdef COUNTS
    INC      EXT + $F00 + 9
.endif
    ASL      A
    TAY
    LDA      WV_OM
    BNE      @x
    LDA      CHILD_SCRIPTS,Y
    NOP
    JMP      :+
:   RTS
@x:
    JMP      child_x

; The test of an object on the screen before it hurts the player from afar ($F3A8, JSR + 2 NOP in
; place of LDA $0170,X / AND #$10) and a tile the player's attack breaks ($D279, the same in place
; of LDA $0170,X / ORA #$0C): extra 27 each.
wide_seen:
.ifdef COUNTS
    INC      EXT + $F00 + 10
.endif
    LDA      WV_OM
    BNE      @x
    LDA      OBJ_STATE2,X
    AND      #$10
    NOP
    JMP      :+
:   RTS
@x:
    JMP      seen_x

wide_break:
.ifdef COUNTS
    INC      EXT + $F00 + 11
.endif
    LDA      WV_OM
    BNE      @x
    LDA      OBJ_STATE2,X
    ORA      #$0C
    NOP
    JMP      :+
:   RTS
@x:
    JMP      break_x

; The script op that lets the player stand on an object ($F552, the op table $F363): its x test
; |object - player| < 24 takes the low bytes only ($F557, JSR + JMP $F55E in place of LDA $01F0,X
; / SEC / SBC $01F0). With margins the 16-bit difference is used: an object 256 pixels away is
; far. Extra 6 + 6 + 6 of padding + 6 + 3 = 27.
wide_near:
    LDA      WV_OM
    BNE      @x
    NOP
    NOP
    NOP
    LDA      $01F0,X
    SEC
    SBC      $01F0
    RTS
@x:
    JMP      near_x

; The gallery's aim (modes 4 and 5: slot 0 is the sight; $CE23, JMP in place of LDA $01F0 / SEC /
; SBC $0B, on at $CE29): the game keeps it in [16, 240] of the screen; extra 3 + 6 + 6 of padding
; + 3 = 18.
wide_aim:
    LDA      WV_OM
    BNE      @x
    LDA      OBJ_X
    SEC
    SBC      CAMERA_X
    NOP
    NOP
    NOP
    JMP      AIM_BACK
@x:
    JMP      aim_x

fast_end:.assert fast_end <= $2100, error, "the hooks' entries past the code's first page"
.res $2100 - *, $EA
; The frame's settings (the main loop's end, $E455, in place of JMP $E427: each frame the game
; runs, its logic and its sprites done, before its wait for the NMI): the margin asked for, the
; second sprite page's sprites of the last frame not placed again hidden, the next frame's
; objects' margin (OM, the host's margin at most OM_MAX in a side-scrolling mode in play with
; margin_enemies on, else 0: the original), the area's records, the overclock. Extra cycles with
; no objects' margin: 3 + 92 + 31 of padding = 126.
wide_frame:
.ifdef COUNTS
    INC      EXT + $F00 + 12
.endif
    LDA      #MAX_MARGIN            ; 2
    STA      WIDE_REQ               ; 4
    LDA      #$04                   ; 2   the second sprite page
    STA      WIDE_LAYOUT            ; 4
    LDA      WV_P2OLD               ; 4   the last frame's sprites past this frame's
    ORA      WV_P2N                 ; 4
    BNE      fm_hide                ; 2
fm_margin:
    LDA      MODE                   ; 3   the objects' margin, and in play or not (40 on each
    CMP      #$0A                   ; 2   path to 0)
    BCS      fm_n1                  ; 2
    LDA      SUBSTATE               ; 3   the mode's start (0): not in play yet
    BEQ      fm_n2                  ; 2
    LDA      WIDE_OPTIONS           ; 4
    AND      #OPT_ENEMIES           ; 2
    BEQ      fm_n3                  ; 2
    LDX      #$FF                   ; 2
    STX      WV_PLAY                ; 4
    LDA      WIDE_HOST              ; 4
    CMP      #OM_MAX                ; 2
    BCC      :+                     ; 3
    LDA      #OM_MAX
:   AND      #$F0                   ; 2
    JMP      fm_om                  ; 3
fm_n1:
    LDX      #$00                   ; 8 + 6 + 2 + 21 + 3
    STX      WV_PLAY
    LDA      #$00
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    JMP      :+
:   JMP      fm_om
fm_n2:
    LDX      #$00                   ; 13 + 6 + 2 + 16 + 3
    STX      WV_PLAY
    LDA      #$00
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    JMP      fm_om
fm_n3:
    LDX      #$FF                   ; 21 + 6 + 2 + 8 + 3
    STX      WV_PLAY
    LDA      #$00
    NOP
    NOP
    NOP
    NOP
    JMP      fm_om
fm_hide:
    JMP      frame_hide
fm_om:
    STA      WV_OM                  ; 4
    BNE      fm_play                ; 2
    LDA      WV_DIRTY               ; 4   records left from play: cleared
    BNE      fm_clean               ; 2
fm_clock:
    LDA      WIDE_OPTIONS           ; 4   the overclock (no_slowdown: its own 255, its component):
    AND      #OPT_NO_SLOWDOWN       ; 2   HACK_LINES_0 in play, none in the scenes and the
    BNE      fm_back                ; 2   screens' changes (whose waits on $2002 it would only
    LDA      WV_PLAY                ; 4   move)
    AND      #HACK_LINES_0          ; 2
    STA      WIDE_OVERCLOCK         ; 4
    NOP                             ; 5 + 26 of padding (126: 2 x 63, a multiple of the
    JMP      :+                     ; 7 cycles of the waits on $2002 too, when the frame ends
:   LDX      #$05                   ; after the NMI and goes on at once)
:   DEX
    BNE      :-
fm_back:
    JMP      MAIN_LOOP
fm_play:
    JMP      frame_play
fm_clean:
    JMP      frame_clean

frame_end:
.assert frame_end <= $2200, error, "the frame's settings past the code's second page"


; The frame's slow ways: the second page's sprites of the last frame hidden, back to the margin;
; in play the edges' start and the records, the hack's overclock; out of play after it, every
; record dropped.
frame_hide:
    LDX      WV_P2OLD
    CPX      WV_P2N
    BCC      @done
    BEQ      @done
    LDA      #$F8
:   DEX
    DEX
    DEX
    DEX
    STA      PAGE2,X
    CPX      WV_P2N
    BNE      :-
@done:
    LDA      #$FF                   ; the asleep states kept again from this frame
    STA      WV_CSLOT
    LDA      WV_P2N
    STA      WV_P2OLD
    LDA      #$00
    STA      WV_P2N
    JMP      fm_margin

frame_play:
    LDA      #$01
    STA      WV_DIRTY
    JSR      edge_start
    JSR      records_frame
    JSR      work_lines
.ifdef FIXED_LINES
    LDA      #FIXED_LINES
.endif
work_done:
    TAY
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      :+
    STY      WIDE_OVERCLOCK
:   JMP      MAIN_LOOP

; The overclock in play with an objects' margin: the CPU time the hack's work took this frame
; (the game's next frame much like it), in lines of 113.67 cycles, in A. Each count of the frame
; (WV_NB...) times its cycles more than the original's (K_..., in units of 16 cycles: measured
; with the probe's CYCLOG, the hack's code and the game's work for objects past the original
; band, a least-squares fit over 3464 frames of 5 stages at margins 64 and 128; the fixed part
; and the sprites' weight then set by the lag measures, the missed NMIs at the same camera as
; the original's in 5 stages), plus the fixed part K_BASE; the counts then start again.
.ifndef K_BASE
K_BASE          = 170           ; 2720 cycles: the frame's settings, the edges, the records (set
                                ; by the lag measures: 200 lagged less, 170 matched within 5 %)
.endif
.ifndef K_NB
K_NB            = 12            ; 192: an object the band keeps (the hooks of its update, draw)
.endif
.ifndef K_NM
K_NM            = 204           ; 3267: one past the original's band (the game's update and draw)
.endif
K_NS            = 23            ; 367: an asleep one's skipped update
.ifndef K_NSP
K_NSP           = 8             ; 128: a sprite of the build (its tests and the game's own work on
                                ; it; the profile's 14 left the busier stages lagging more)
.endif
K_NSC           = 34            ; 542: a list entry the wide edge reads
K_NRS           = 5             ; 81: a reserve record made again
K_NPC           = 15            ; 235: a picture drawn
K_NEX           = 62            ; 997: an entry through the spawn
.ifndef K_NP2
K_NP2           = 15            ; 236: a sprite on the second page
.endif
work_lines:
    LDA      #<K_BASE
    STA      WV_CL
    LDA      #>K_BASE
    STA      WV_CM
    LDA      WV_P2OLD
    LSR      A
    LSR      A
    STA      WV_NP2
.ifdef COSTLOG
    LDX      #$08
:   LDA      WV_NB,X
    STA      EXT + $610,X
    DEX
    BPL      :-
.endif
    LDA      WV_NB
    LDY      #K_NB
    JSR      work_add
    LDA      WV_NM
    LDY      #K_NM
    JSR      work_add
    LDA      WV_NS
    LDY      #K_NS
    JSR      work_add
    LDA      WV_NSP
    LDY      #K_NSP
    JSR      work_add
    LDA      WV_NSC
    LDY      #K_NSC
    JSR      work_add
    LDA      WV_NRS
    LDY      #K_NRS
    JSR      work_add
    LDA      WV_NPC
    LDY      #K_NPC
    JSR      work_add
    LDA      WV_NEX
    LDY      #K_NEX
    JSR      work_add
    LDA      WV_NP2
    LDY      #K_NP2
    JSR      work_add
    LDA      #$00
    LDX      #$08
:   STA      WV_NB,X
    DEX
    BPL      :-
    LDA      WV_CL                  ; lines = units x 16 / 113.67 = units x 9 / 64, rounded up
    STA      WV_TLO                 ; (units x 8 + units, then x 4: its second byte)
    LDA      WV_CM
    STA      WV_THI
    LDA      #$00
    STA      WV_CH
    LDX      #$03
:   ASL      WV_TLO
    ROL      WV_THI
    ROL      WV_CH
    DEX
    BNE      :-
    LDA      WV_TLO
    CLC
    ADC      WV_CL
    STA      WV_TLO
    LDA      WV_THI
    ADC      WV_CM
    STA      WV_THI
    LDA      WV_CH
    ADC      #$00
    STA      WV_CH
    LDX      #$02
:   ASL      WV_TLO
    ROL      WV_THI
    ROL      WV_CH
    DEX
    BNE      :-
    LDA      WV_CH
    BNE      @full
    LDA      WV_THI
    CLC
    ADC      #$01
    BCC      :+
@full:
    LDA      #$FF
:   RTS
; Adds count A x Y units to the frame's work (the count's bits from the lowest, done when no bit
; is left).
work_add:
    STA      WV_TMUL
    STY      WV_TLO
    LDA      #$00
    STA      WV_THI
@bit:
    LSR      WV_TMUL
    BCC      :+
    LDA      WV_TLO
    CLC
    ADC      WV_CL
    STA      WV_CL
    LDA      WV_THI
    ADC      WV_CM
    STA      WV_CM
:   LDA      WV_TMUL
    BEQ      @done
    ASL      WV_TLO
    ROL      WV_THI
    JMP      @bit
@done:
    RTS

; The drawn object's (OBJ_SLOT) asleep state, kept for its next sprites (A, Z clear when asleep;
; X kept): its sprites' tests call it for each.
sleep_cached:
    LDA      OBJ_SLOT
.ifndef NOCACHE
    CMP      WV_CSLOT
    BEQ      @hit
.endif
    STA      WV_CSLOT
    STX      WV_XS2
    TAX
    JSR      is_asleep
    STA      WV_CASLEEP
    LDX      WV_XS2
    LDA      WV_CASLEEP
    RTS
@hit:
    LDA      WV_CASLEEP
    RTS

frame_clean:
    LDA      #$00
    STA      WV_DIRTY
    JSR      records_clear
    JMP      fm_clock

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies).
;
; The game keeps an object's x in the world on 16 bits ($0200 high, $01F0 low) and every test
; between objects in the world (the collisions $FACE/$FB06, the moves and the turns towards the
; player $F778-$F7E4): an object in a margin acts and collides as on the screen. It removes the
; objects past [-112, 368) of the camera ($F283). Its stage's list makes an entry when the game
; draws its metatile at the screen's edge (the column the camera's plus 17 scrolling right,
; less 1 scrolling left: $EEE3, $EEF0, the spawn's test $FE05 for each metatile drawn), each
; entry in its own slot (the low nibble of its second byte; a slot in use: the entry is not made,
; $FEB8). The sprite build (bank 10) leaves out a sprite past the screen's edge ($80B5, $81D9).
;
; The hack moves the band out by the objects' margin OM (the host's margin, at most OM_MAX),
; makes the entries of the column OM/16 past the game's (the wide view's edge), and draws the
; sprites that fall in a margin on the second sprite page; the game's page keeps exactly its own
; sprites. An entry the wide edge made is not made again at the game's own column (WV_MADE, per
; slot): an enemy killed in a margin stays killed, as the original's never was there.

WV_SXH          = EXT + $205    ; the sprite's x high byte (path A, between its x and y tests)
WV_DIRR         = EXT + $206    ; the last wide column made scrolling right, and its flag
WV_RSET         = EXT + $207
WV_DIRL         = EXT + $208    ; the same scrolling left
WV_LSET         = EXT + $209
WV_MAPLO        = EXT + $20A    ; the area of the records (the map's pointer)
WV_MAPHI        = EXT + $20B
WV_COL          = EXT + $20C    ; the column being made
WV_END          = EXT + $20D    ; the sweep's last column
WV_WIDE         = EXT + $20E    ; the hack's own read of the list is running
WV_ROW          = EXT + $20F    ; the scan's row
WV_SAVE1D       = EXT + $210    ; the game's $1D, $1E, $25, $26 kept across the hack's read
WV_SAVE1E       = EXT + $211
WV_SAVE25       = EXT + $212
WV_SAVE26       = EXT + $213
WV_STEP         = EXT + $214    ; the entry's length in the list (5, or 6 in mode 1)
WV_M            = EXT + $215    ; the band: the slot's margin, t (x less the camera plus 112 + m)
WV_TLO          = EXT + $216
WV_THI          = EXT + $217
WV_STARTED      = EXT + $218    ; the area's edges made at its start
WV_YSAVE        = EXT + $219    ; scratch: Y, X kept
WV_XSAVE        = EXT + $21A
WV_FORCE        = EXT + $21B    ; the hack's spawn makes the entry wherever it is, awake
WV_ROUTE        = EXT + $21C    ; the sprite goes to the second page
WV_RIX          = EXT + $21D    ; the reserve's record being tried
WV_SIX          = EXT + $21E    ; the picture being drawn
WV_SX2          = EXT + $2DF    ; scratch
WV_MADE_LO      = EXT + $220    ; per slot: the list entry the wide edge made (high 0: none),
WV_MADE_HI      = EXT + $230
WV_MCOL         = EXT + $240    ; its column and row,
WV_MROW         = EXT + $250
WV_ALIVE        = EXT + $260    ; the slot still holds it,
WV_SLEEP        = EXT + $270    ; asleep (1 its first frame to run, 2 asleep),
WV_SPLO         = EXT + $280    ; its script when it fell asleep,
WV_SPHI         = EXT + $290
WV_CAP          = EXT + $2A0    ; its picture's record + 1 being kept ($FF: none)
WV_RVLO         = EXT + $2B0    ; the reserve: RES_SIZE records of a list entry (high 0: free),
WV_RVHI         = EXT + $2B8
WV_RVCOL        = EXT + $2C0    ; its column, row and slot
WV_RVROW        = EXT + $2C8
WV_RVSLOT       = EXT + $2D0
WV_ELO          = EXT + $2D8    ; a record's entry, column and row; scratch
WV_EHI          = EXT + $2D9
WV_RC           = EXT + $2DA
WV_RR           = EXT + $2DB
WV_RY           = EXT + $2DC
WV_ATTR         = EXT + $2DD
WV_PICT         = EXT + $2DE    ; a picture is being drawn
WV_CHILD        = EXT + $2E0    ; per slot: a child of an entry the wide edge made (its parent's
                                ; slot + 1)
WV_SROT         = EXT + $601    ; the pictures' turning start
WV_SCNT         = EXT + $602    ; the pictures left to draw
WV_GAMEOWN      = EXT + $603    ; a remake of the game's own refused entry
WV_TMUL         = EXT + $604    ; the overclock's product
WV_CL           = EXT + $605    ; the frame's work in cycles (24 bits)
WV_CM           = EXT + $606
WV_CH           = EXT + $607
WV_NB           = EXT + $620    ; the frame's work counts: objects kept by the band,
WV_NM           = EXT + $621    ; those past the original's band, asleep skips, sprites
WV_NS           = EXT + $622    ; of the build, list entries read, reserve records made
WV_NSP          = EXT + $623    ; again, pictures drawn, entries through the spawn
WV_NSC          = EXT + $624
WV_NRS          = EXT + $625
WV_NPC          = EXT + $626
WV_NEX          = EXT + $627
WV_NP2          = EXT + $628    ; and the second page's sprites
WV_CSLOT        = EXT + $629    ; the slot whose asleep state is kept ($FF: none)
WV_CASLEEP      = EXT + $62A
WV_XS2          = EXT + $62B
WV_RVGAME       = EXT + $608    ; per reserve record: the game's own entry its slot refused
WV_SLLO         = EXT + $500    ; the sleepers' pictures: SL_SIZE records of a list entry (high 0:
WV_SLHI         = EXT + $508    ; free), its column, row and slot, its place in the world,
WV_SLCOL        = EXT + $510
WV_SLROW        = EXT + $518
WV_SLSLOT       = EXT + $520
WV_SLXLO        = EXT + $528
WV_SLXHI        = EXT + $530
WV_SLYLO        = EXT + $538
WV_SLYHI        = EXT + $540
WV_SLN          = EXT + $548    ; its sprites (SL_SPRITES at most: x and y less the object's,
WV_SLDX         = EXT + $800    ; tile, attributes, at 16 x the record + the sprite)
WV_SLDY         = EXT + $880
WV_SLT          = EXT + $900
WV_SLA          = EXT + $980
SL_SPRITES      = 16
SPRITES_HIDE    = $E990         ; hides the page's sprites left ($21 of them from $1B)

OBJ_STATUS      = $0160         ; bit 7 active
OBJ_X           = $01F0
OBJ_XHI         = $0200
COLUMN          = $1D           ; the metatile column and row the game draws
ROW             = $1E
DRAW_DIR        = $BD           ; the draw's side: $80 right, $40 left, $10/$20 down/up
LISTS           = $BB           ; the stage's lists: a word per screen
LAST_SCREEN     = $AC
LIST_SIDES      = $036D         ; the lists' sides (0: entries from the right, a flag for the left)
MAP_PTR         = $9E
OBJ_SLOT        = $2D           ; the object the loops (update, draw) are on
BANK_NOW        = $0E
.ifndef MAP_BANK
MAP_BANK        = $DFC2         ; maps 16 KiB bank A at $8000 (A kept in $0E; Japan: $DFA3)
.endif
LIST_BANK       = $06
TILE_DRAW       = $F99E         ; the metatile's record and the spawn's test
ENTRY_MAKE      = $FEB3         ; the spawn of the entry at ($25),Y (Y: its slot's byte)
BAND_BACK       = $F29A         ; the band's test, after the x less the camera
FIRST_ROWS      = $EDF6         ; per mode: the map's band of rows (ROM tables)
END_ROWS        = $EE00

; The band's margin for slot X: OM, but 0 (the original's) for the player's attacks (slots 1-3:
; the hit loop $F860 tries slots 4-15 only) with the attacks 4:3.
band_margin:
    CPX      #$04
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      WV_OM
    RTS

; The removal band ($F28E, in place of LDA $01F0,X / SEC / SBC $0B / TAY / LDA $0200,X / SBC $0C):
; without an objects' margin the game's own test (on at $F29A); with one, kept while
; -112 - m <= x - camera < 368 + m (m the slot's band margin).
band_x:
    JSR      band_margin
    STA      WV_M
    LDA      OBJ_X,X                ; t = x - camera + 112 + m, 16 bits
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      WV_TLO
    CLC
    ADC      #112
    STA      WV_TLO
    BCC      :+
    INC      WV_THI
:   LDA      WV_TLO
    CLC
    ADC      WV_M
    STA      WV_TLO
    BCC      :+
    INC      WV_THI
:   LDA      WV_THI
    BMI      @remove                ; t < 0
    LDA      WV_M                   ; the band's width 480 + 2m ($1E0 + 2m)
    ASL      A
    STA      WV_LO
    LDA      #$01
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      #$E0
    STA      WV_LO
    BCC      :+
    INC      WV_HI
:   LDA      WV_TLO                 ; t below it: kept
    CMP      WV_LO
    LDA      WV_THI
    SBC      WV_HI
    BCS      @remove
@keep:
    INC      WV_NB                  ; (the work counts: an object kept, one past the original's
    LDA      WV_TLO                 ; band [-112, 368))
    SEC
    SBC      WV_M
    LDA      WV_THI
    SBC      #$00
    BMI      @far
    BEQ      @near
    CMP      #$01
    BNE      @far
    LDA      WV_TLO
    SEC
    SBC      WV_M
    CMP      #$E0
    BCC      @near
@far:
    INC      WV_NM
@near:
    RTS
@remove:
    LDA      #$00                   ; removed as the game removes it, its record dropped (it
    STA      OBJ_STATUS,X           ; may be made again)
    STA      WV_MADE_HI,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    RTS

; The objects' column draw ($EF02, in place of JSR $F99E; the column the camera's plus 17 or less
; 1, $BD its side): the game's record and spawn, then the wide view's edge column, OM/16 farther,
; and every column passed since the last one on that side (a new area, a jump of the camera or a
; side taken again: from the game's own column on).
col_x:
    LDA      #$00                   ; the other side starts again when taken
    LDX      DRAW_DIR
    CPX      #$80
    BNE      :+
    STA      WV_LSET
:   CPX      #$40
    BNE      edge_made
    STA      WV_RSET

; The wide edge's columns for the game's column COLUMN on side DRAW_DIR, the game's $1D, $1E,
; $25 and $26 kept.
edge_made:
    LDA      COLUMN
    STA      WV_SAVE1D
    LDA      ROW
    STA      WV_SAVE1E
    LDA      $25
    STA      WV_SAVE25
    LDA      $26
    STA      WV_SAVE26
    LDA      WV_OM                  ; OM / 16 columns
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_LO
    LDA      DRAW_DIR
    CMP      #$80
    BEQ      @right
    CMP      #$40
    BEQ      @left
    JMP      @restore
@right:
    LDA      COLUMN                 ; the edge: the game's column plus OM/16 (past 255: none)
    CLC
    ADC      WV_LO
    BCC      :+
    JMP      @restore
:
    STA      WV_END
    LDA      WV_RSET
    BEQ      @rnew
    LDA      WV_END                 ; from the last one made, unless gone back or jumped ahead
    SEC
    SBC      WV_DIRR
    BEQ      @restore               ; this column made already
    BCC      @rnew
    CMP      #$04
    BCS      @rnew
    LDA      WV_DIRR
    JMP      @rfrom
@rnew:
    LDA      COLUMN                 ; a new start: from the game's own column on
@rfrom:
    STA      WV_COL
    LDA      #$01
    STA      WV_RSET
    LDA      WV_END
    STA      WV_DIRR
@rloop:
    INC      WV_COL
    JSR      scan_column
    LDA      WV_COL
    CMP      WV_END
    BNE      @rloop
    JMP      @restore
@left:
    LDA      COLUMN                 ; the edge: the game's column less OM/16 (below 0: none)
    CMP      #$F0                   ; the game's own column below 0 ($FF): none
    BCS      @restore
    SEC
    SBC      WV_LO
    BCC      @restore
    STA      WV_END
    LDA      WV_LSET
    BEQ      @lnew
    LDA      WV_DIRL
    SEC
    SBC      WV_END
    BEQ      @restore
    BCC      @lnew
    CMP      #$04
    BCS      @lnew
    LDA      WV_DIRL
    JMP      @lfrom
@lnew:
    LDA      COLUMN
@lfrom:
    STA      WV_COL
    LDA      #$01
    STA      WV_LSET
    LDA      WV_END
    STA      WV_DIRL
@lloop:
    DEC      WV_COL
    JSR      scan_column
    LDA      WV_COL
    CMP      WV_END
    BNE      @lloop
@restore:
    LDA      WV_SAVE1D
    STA      COLUMN
    LDA      WV_SAVE1E
    STA      ROW
    LDA      WV_SAVE25
    STA      $25
    LDA      WV_SAVE26
    STA      $26
    RTS

; At the frame's start: out of play (no objects' margin: a scene, a death, another mode) no record
; is kept; in another area the same. In play with a side not started (the area's first frame, a
; restart), its edge's columns are made from the game's own on, as the camera stands (the game
; makes them only once the camera moves).
edge_start:
    LDA      WV_OM
    BNE      :+
    JMP      records_clear
:   LDA      MAP_PTR
    CMP      WV_MAPLO
    BNE      :+
    LDA      MAP_PTR + 1
    CMP      WV_MAPHI
    BEQ      :++
:   LDA      MAP_PTR
    STA      WV_MAPLO
    LDA      MAP_PTR + 1
    STA      WV_MAPHI
    JSR      records_area
:   LDA      WV_STARTED
    BEQ      :+
    RTS
:   LDA      #$01
    STA      WV_STARTED
    LDA      DRAW_DIR
    PHA
    LDA      COLUMN
    PHA
    JSR      camera_column          ; the game's right column: the camera's plus 17
    CLC
    ADC      #17
    BCS      :+
    STA      COLUMN
    LDA      #$80
    STA      DRAW_DIR
    JSR      edge_made
:   LDA      WV_LSET
    BNE      :+
    JSR      camera_column          ; the left one: less 1
    SEC
    SBC      #$01
    STA      COLUMN
    LDA      #$40
    STA      DRAW_DIR
    JSR      edge_made
:   PLA
    STA      COLUMN
    PLA
    STA      DRAW_DIR
    RTS

; The camera's metatile column (as $F115), in A.
camera_column:
    LDA      CAMERA_X_HIGH
    STA      WV_HI
    LDA      CAMERA_X
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    RTS

; No record kept (a new area): every slot's and both sides' sweeps.
records_clear:
    LDA      #$00
    STA      WV_STARTED
    STA      WV_RSET
    STA      WV_LSET
    LDX      #$0F
:   STA      WV_MADE_HI,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_CAP,X
    STA      WV_CHILD,X
    DEX
    BPL      :-
    LDX      #RES_SIZE - 1
:   STA      WV_RVHI,X
    DEX
    BPL      :-
    LDX      #SL_SIZE - 1
:   STA      WV_SLHI,X
    DEX
    BPL      :-
    RTS

; A new area ($9E reloaded, $ED9D): both sides' sweeps again, the reserve and the pictures
; dropped (the game's own columns make those entries), but the records of the live objects the
; wide edge made kept (their entries not made again, their slots given back as before), their
; pictures to be taken again.
records_area:
    LDA      #$00
    STA      WV_STARTED
    STA      WV_RSET
    STA      WV_LSET
    LDX      #$0F
@slot:
    LDA      OBJ_STATUS,X
    BPL      @clear
    LDA      #$00
    STA      WV_CAP,X
    BEQ      @next
@clear:
    LDA      #$00
    STA      WV_MADE_HI,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_CAP,X
    STA      WV_CHILD,X
@next:
    DEX
    BPL      @slot
    LDX      #RES_SIZE - 1
:   STA      WV_RVHI,X
    DEX
    BPL      :-
    LDX      #SL_SIZE - 1
:   STA      WV_SLHI,X
    DEX
    BPL      :-
    RTS

; Makes the entries of column WV_COL, every row of the mode's map band, side DRAW_DIR, as the
; game's test does for each metatile it draws ($FE28-$FE74; mode 1: $FE95-$FEB1), through the
; game's spawn ($FEB3) with the list's bank mapped.
scan_column:
    LDA      WV_COL
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      LAST_SCREEN            ; past the stage's last screen: nothing
    BEQ      :+
    BCC      :+
    JMP      @none
:   ASL      A
    TAY
    LDA      BANK_NOW
    PHA
    LDA      #LIST_BANK
    JSR      MAP_BANK
    LDA      (LISTS),Y
    STA      $25
    INY
    LDA      (LISTS),Y
    STA      $26
    LDA      #$01
    STA      WV_WIDE
    LDA      MODE
    CMP      #$01
    BEQ      @tall
    LDA      #$05
    STA      WV_STEP
@entry:
    INC      WV_NSC                 ; (the work counts: an entry read)
    LDY      #$00
    LDA      ($25),Y
    CMP      #$FF
    BNE      :+
    JMP      @done
:
    LSR      A                      ; its column within the screen
    LSR      A
    LSR      A
    LSR      A
    STA      WV_LO
    LDA      WV_COL
    AND      #$0F
    CMP      WV_LO
    BNE      @next
    LDA      ($25),Y                ; its row, in the mode's band
    AND      #$0F
    JSR      row_in_band
    BCC      @next
    STA      ROW
    INY                             ; its sides ($FE62-$FE74)
    LDA      ($25),Y
    AND      #$10
    ASL      A
    ASL      A
    LDX      LIST_SIDES
    BEQ      :+
    ASL      A
:   ORA      $FE85,X
    AND      DRAW_DIR
    BEQ      @next
    LDA      WV_COL
    STA      COLUMN
    LDY      #$01
    JSR      ENTRY_MAKE
@next:
    LDA      $25
    CLC
    ADC      WV_STEP
    STA      $25
    BCC      @entry
    INC      $26
    BCS      @entry
@tall:
    LDA      #$06                   ; mode 1: column, row, sides and slot ($FE95)
    STA      WV_STEP
@tentry:
    INC      WV_NSC
    LDY      #$00
    LDA      ($25),Y
    CMP      #$FF
    BEQ      @done
    CMP      WV_COL
    BNE      @tnext
    INY
    LDA      ($25),Y
    AND      #$1F
    JSR      row_in_band
    BCC      @tnext
    STA      ROW
    INY
    LDA      ($25),Y
    AND      #$F0
    AND      DRAW_DIR
    BEQ      @tnext
    LDA      WV_COL
    STA      COLUMN
    LDY      #$02
    JSR      ENTRY_MAKE
@tnext:
    LDA      $25
    CLC
    ADC      WV_STEP
    STA      $25
    BCC      @tentry
    INC      $26
    BCS      @tentry
@done:
    LDA      #$00
    STA      WV_WIDE
    PLA
    JSR      MAP_BANK
@none:
    RTS

; Carry set when row A is in the mode's map band [$EDF6, $EE00); A kept.
row_in_band:
    STA      WV_ROW
    LDX      MODE
    CMP      FIRST_ROWS,X
    BCC      @out
    CMP      END_ROWS,X
    BCS      @no
    SEC
    LDA      WV_ROW
    RTS
@no:
    CLC
@out:
    LDA      WV_ROW
    RTS

; The entry's spawn ($FEB3, in place of LDA ($25),Y / AND #$0F / TAX): its slot in X, as the
; game's, Y on the entry's slot byte (its x's offset at Y + 1).
;
; Made by the hack's read (wide_col, the reserve, a sleeper woken): only when the entry's place
; is in a margin or past the wide view (one the game puts on the screen waits for the game's own
; column: the screen shows nothing more than the original's), and its slot free (else it waits
; in the reserve with margin_reserve); kept for its slot (WV_MADE), asleep with margin_freeze.
;
; Made by the game at its own column, with an objects' margin: an entry the wide edge made
; already is not made again (an asleep one wakes: the place the game makes it is reached); one
; waiting in the reserve or as a slotless sleeper is left to the game's spawn (its record
; dropped). A slot held by another entry the wide edge made ahead of its column is given back to
; the game's own entry: that one waits in the reserve (or is dropped without it), as the original
; would not have made it yet.
entry_x:
    INC      WV_NEX
    LDA      ($25),Y
    AND      #$0F
    TAX
    LDA      WV_WIDE
    BEQ      :+
    JMP      entry_wide
:   JSR      records_drop_entry     ; the reserve's and the sleepers' records of this entry
    LDA      WV_MADE_HI,X
    BEQ      @other
    CMP      $26
    BNE      @other
    LDA      WV_MADE_LO,X
    CMP      $25
    BNE      @other
    LDA      #$00                   ; made already: its record dropped, awake, not made again;
    STA      WV_MADE_HI,X           ; from now on the game's own object (its children too)
    STA      WV_SLEEP,X
    STA      WV_ALIVE,X
    JSR      children_free
    PLA
    PLA
    RTS
@other:
    LDA      OBJ_STATUS,X           ; another entry of the wide edge in the slot (or a child
    BPL      @done                  ; of one): given back
    LDA      WV_CHILD,X
    BEQ      :+
    LDA      #$00
    STA      WV_CHILD,X
    STA      OBJ_STATUS,X
    RTS
:   LDA      WV_MADE_HI,X           ; an entry the wide edge made ahead of its column
    BNE      :+
    JSR      past_band              ; an object the band kept past the original's: removed
    BCC      @held                  ; as the original removed it
    LDA      #$00
    STA      OBJ_STATUS,X
    BEQ      @done
:   STY      WV_YSAVE
    JSR      reserve_slot_entry     ; it waits (margin_reserve) for its slot
    LDY      WV_YSAVE
    LDA      #$00
    STA      OBJ_STATUS,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_MADE_HI,X
    JSR      children_free
    BEQ      @done
@held:
    STY      WV_YSAVE               ; the slot held by the game's own object: the game refuses
    JSR      reserve_slot_game      ; the entry ($FEB8); with margin_reserve it waits for its
    LDY      WV_YSAVE               ; slot, made while its place is in the band
@done:
.ifdef ENTRYLOG
    JSR      log_entry
.endif
    RTS

; The children marked with slot X as their parent: the game's own from now on.
children_free:
    STX      WV_XSAVE
    INX
    TXA
    LDX      #$0F
:   CMP      WV_CHILD,X
    BNE      :+
    PHA
    LDA      #$00
    STA      WV_CHILD,X
    PLA
:   DEX
    BPL      :--
    LDX      WV_XSAVE
    LDA      #$00
    RTS

; Carry set when object X is past the original's band of the camera ([-112, 368): $F283), where
; the original game would have removed it.
past_band:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      WV_TLO                 ; t = x - camera + 112
    CLC
    ADC      #112
    STA      WV_TLO
    BCC      :+
    INC      WV_THI
:   LDA      WV_THI
    BMI      @past                  ; t < 0
    CMP      #$02
    BCS      @past
    CMP      #$01
    BCC      @in
    LDA      WV_TLO                 ; t in [256, 512): past from 480 ($1E0)
    CMP      #$E0
    BCS      @past
@in:
    CLC
    RTS
@past:
    SEC
    RTS

; The hack's own spawn of the entry at ($25),Y, slot X.
entry_wide:
    LDA      WV_FORCE               ; a sleeper woken on the screen: made where it is
    BEQ      :+
    JMP      @place_ok
:   STY      WV_YSAVE               ; its x: ($1D x 2 + the offset) x 8 ($FF11)
    INY
    LDA      #$00
    STA      WV_HI
    LDA      ($25),Y
    BPL      :+
    DEC      WV_HI
:   STA      WV_LO
    LDY      WV_YSAVE
    LDA      COLUMN
    ASL      A
    PHP
    CLC
    ADC      WV_LO
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    PLP
    ADC      #$00
    STA      WV_HI
    ASL      WV_LO
    ROL      WV_HI
    ASL      WV_LO
    ROL      WV_HI
    ASL      WV_LO
    ROL      WV_HI
    LDA      WV_LO                  ; less the camera: on the screen, the game's column makes it
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_HI
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    LDA      WV_GAMEOWN
    BNE      @game_band
    LDA      WV_HI
    BNE      @place_ok
@refuse:
    PLA                             ; not made now (back to the read)
    PLA
    RTS
@game_band:                         ; the game's own entry its slot refused: made where it would
    LDA      WV_HI                  ; be while that place is in the band [-112 - OM, 368 + OM)
    BEQ      @game_ok               ; (on the 4:3 screen too: waiting for the margins there lost
                                    ; entries whose slot was taken again)
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @refuse
    LDA      #144
    SEC
    SBC      WV_OM
    STA      WV_TLO
    LDA      WV_LO
    CMP      WV_TLO
    BCC      @refuse
    BCS      @game_ok
@right:
    LDA      #112
    CLC
    ADC      WV_OM
    STA      WV_TLO
    LDA      WV_LO
    CMP      WV_TLO
    BCS      @refuse
@game_ok:
    LDA      OBJ_STATUS,X
    BMI      @refuse
.ifdef ENTRYLOG
    JSR      log_entry
.endif
    RTS                             ; the game's own object: no record
@place_ok:
.if RES_TEST
    LDA      WV_FORCE               ; (the test build: every spawn of the wide edge waits for the
    BNE      :+                     ; game's own column)
    JSR      reserve_slot_new
    PLA
    PLA
    RTS
:
.endif
    LDA      OBJ_STATUS,X
    BPL      :+
    JSR      reserve_slot_new       ; its slot in use: it waits (margin_reserve), the game's
    PLA                             ; test would leave it
    PLA
    RTS
:   LDA      $25
    STA      WV_MADE_LO,X
    LDA      $26
    STA      WV_MADE_HI,X
    LDA      COLUMN
    STA      WV_MCOL,X
    LDA      ROW
    STA      WV_MROW,X
    LDA      #$01
    STA      WV_ALIVE,X
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      WV_FORCE
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$01                   ; asleep after its first frame (its picture set)
    STA      WV_SLEEP,X
:
.ifdef ENTRYLOG
    JSR      log_entry
.endif
    RTS

; An object's child (bank 12 $8ABE, in place of ASL A / TAY / LDA $9E10,Y: its shots, the pieces
; it throws, made in a free slot 4-15 at its place): marked when its parent is an entry the wide
; edge made, so that the game's own entry takes that slot back as from its parent.
child_x:
    LDA      #$00
    STA      WV_CHILD,X
    STY      WV_YSAVE
    LDY      OBJ_SLOT
    LDA      WV_MADE_HI,Y           ; its parent an entry the wide edge made ahead: the parent's
    BEQ      :+                     ; slot + 1
    INY
    TYA
    STA      WV_CHILD,X
:   LDY      WV_YSAVE
    LDA      CHILD_SCRIPTS,Y
    RTS
CHILD_SCRIPTS   = $9E10         ; bank 12: the children's scripts

; The stand-on op's x difference in 16 bits ($F557): A the low byte and C as the game's SBC when
; the difference is in [-255, 255], else A = $FF and C set (the game's CMP #24 then fails).
near_x:
    LDA      $01F0,X
    SEC
    SBC      $01F0
    PHA
    LDA      $0200,X
    SBC      $0200
    BEQ      @pos
    CMP      #$FF
    BNE      @far
    PLA
    BEQ      @far2
    CLC
    RTS
@pos:
    PLA
    SEC
    RTS
@far:
    PLA
@far2:
    LDA      #$FF
    SEC
    RTS

; The game's test of an object on the screen before it hurts the player from afar ($F3A8, in place
; of LDA $0170,X / AND #$10, its BNE kept: Z set to hurt): with an objects' margin, an object in
; the wide view (the margins show it) hurts as one on the screen does.
seen_x:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    BEQ      @yes
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      WV_LO
    CMP      WV_OM
    BCS      @no
    BCC      @yes
@left:
    LDA      WV_LO
    CLC
    ADC      WV_OM
    BCC      @no
@yes:
    LDA      #$00
    RTS
@no:
    LDA      #$01
    RTS
OBJ_STATE2      = $0170         ; bit 4: off the screen at its last draw

; A tile the player's attack breaks ($D279, in place of LDA $0170,X / ORA #$0C): the game keeps
; 32 columns of the map in RAM ($0400, $0500: the column modulo 32), and draws them at the screen's
; edge as the camera moves. With an objects' margin an attack reaches farther left than the
; original's band: a tile there (14 columns and more left of the camera's) would land on the
; column being drawn at the right edge; it is not broken (the game draws its column from the map
; again before showing it, as it does for any column).
break_x:
    JSR      camera_column
    SEC
    SBC      #14
    BCC      @game
    STA      WV_LO
    LDA      COLUMN
    CMP      WV_LO
    BCS      @game
    PLA                             ; not broken: back to the terrain's caller
    PLA
    RTS
@game:
    LDA      OBJ_STATE2,X
    ORA      #$0C
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An entry the wide edge makes runs
; its script for its first frame (its picture, its box) and then waits, its script and its moves
; not run, until the place the game makes it is reached (the game's own column, wide_entry) or it
; comes onto the screen; a hit (its script changed by the game, $F8B3) wakes it too. Its sprites,
; on the second page wherever it is, greyed with the tint.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
SCRIPT_LO       = $02BF         ; an object's script pointer
SCRIPT_HI       = $02CE
OBJ_RUN         = $F263         ; runs the object's script ($B8:$B7) for this frame
OBJ_AFTER       = $F225         ; its moves and its terrain

; Z clear when slot X is asleep.
is_asleep:
    LDA      WV_SLEEP,X
    CMP      #$02
    BNE      :+
    LDA      SCRIPT_LO,X            ; still the same: its script as when it fell asleep
    CMP      WV_SPLO,X
    BNE      @woke
    LDA      SCRIPT_HI,X
    CMP      WV_SPHI,X
    BNE      @woke
    LDA      #$01
    RTS
@woke:
    LDA      #$00
    STA      WV_SLEEP,X
:   LDA      #$00
    RTS

; The object loop's call of the script ($F20D, in place of JSR $F263): not run while asleep.
ai_x:
    LDA      WV_SLEEP,X
    CMP      #$01
    BNE      :+
    LDA      #$02                   ; its first frame: run, asleep from the next
    STA      WV_SLEEP,X
    JSR      OBJ_RUN
    LDA      $B7                    ; (the game stores $B7/$B8 back after the call)
    STA      WV_SPLO,X
    LDA      $B8
    STA      WV_SPHI,X
    RTS
:   JSR      is_asleep              ; asleep until the game's own column reaches its entry
    BEQ      @run                   ; (entry_x) or it is hit (is_asleep), even on the screen:
.ifdef WAKE_ON_SCREEN
    JSR      on_screen
    BCC      :+
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      OBJ_RUN
:
.endif
    INC      WV_NS                  ; it starts at the original's moment
    RTS
@run:
    JMP      OBJ_RUN

; The object loop's moves and terrain ($F21D, in place of JSR $F225): not while asleep.
post_x:
    JSR      is_asleep
    BEQ      :+
    RTS
:   JMP      OBJ_AFTER

; Carry set when object X's x is on the screen (0 to 255 past the camera).
on_screen:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    CLC
    BNE      :+
    SEC
:   RTS

; The tint flag (1: grey) of the object being drawn ($2D), in A.
sprite_tint:
    LDA      WV_PICT                ; a sleeper's picture
    BNE      @tint
    JSR      sleep_cached
    BEQ      @no
@tint:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @no
    LDA      #$01
@no:
    RTS

; ---------------------------------------------------------------------------------------------
; The sprites. Path A ($80A5, one sprite at an offset): its x's test ($80B2, in place of TXA /
; ADC $32, the game's BNE kept: Z set to go on) and its y's ($80C3, the same with $28): a sprite
; in a margin goes to the second page, the game's page left as without the hack. Path B ($818F,
; a grid of sprites): its x's test ($81D9, in place of LDA $30 / BNE / LDY $2E).

OPT_ATTACKS_4_3 = $80           ; bit 7: vice_attacks_4_3

; Z set when the sprite of x WV_SXH:$2F is drawn, WV_ROUTE 1 when it goes to the second page: in
; a margin of OM, or anywhere for an asleep object (its sprites greyed there); on the screen
; otherwise, the game's page. A sprite of the player's attacks (slots 1-3) with the attacks 4:3
; stays out of the margins.
sprite_in_view:
    LDA      #$00
    STA      WV_ROUTE
    LDA      WV_OM
    BNE      :+
    LDA      WV_SXH                 ; no objects' margin: the game's test
    RTS
:   LDA      OBJ_SLOT
    BEQ      @kind
    CMP      #$04
    BCS      @kind
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      @kind
    LDA      WV_SXH                 ; an attack, 4:3: the game's test
    RTS
@kind:
    JSR      sleep_cached
    STA      WV_ROUTE
    LDA      WV_SXH
    BEQ      @yes
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      $2F                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @no
    BCC      @margin
@left:
    LDA      $2F                    ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @no
@margin:
    LDA      #$01
    STA      WV_ROUTE
@yes:
    LDA      #$00
    RTS
@no:
    LDA      #$01
    RTS

sxa_x:
    INC      WV_NSP                 ; (the work counts: a sprite of the build)
    TXA
    ADC      $32
    STA      WV_SXH
    JMP      sprite_in_view

sya_x:
    TXA
    ADC      $28
    BNE      @skip                  ; off the screen's height: the game's skip
    LDA      WV_ROUTE
    BEQ      @game                  ; the game's write
    DEY                             ; a second page's sprite: tile ($25),Y-1 | $23, attributes
    LDA      ($25),Y                ; ($25),Y | $22 (as $80CF-$80DC)
    ORA      $23
    STA      WV_HI
    INY
    LDA      ($25),Y
    ORA      $22
    JSR      page2_put
@skip:
    LDA      #$01
    RTS
@game:
    LDA      #$00
    RTS

sxb_x:
    INC      WV_NSP
    LDA      $30
    STA      WV_SXH
    JSR      sprite_in_view
    LDY      $2E
    CMP      #$00
    BNE      @skip
    LDA      WV_ROUTE
    BEQ      @game
    LDA      ($25),Y                ; a second page's sprite: tile ($25),$2E (0: none) | $23,
    BEQ      @skip                  ; attributes $20 (as $81DD-$81F3)
    ORA      $23
    STA      WV_HI
    LDA      $20
    JSR      page2_put
    LDY      $2E
@skip:
    LDA      #$01
    RTS
@game:
    LDA      #$00
    RTS

; Puts a sprite on the second page: y $2B, tile WV_HI, attributes A, x $2F, its x's high byte
; WV_SXH; greyed when its object is asleep with the tint; kept in its picture when it is a
; sleeper being kept. 64 at most.
page2_put:
    LDX      WV_P2N
    CPX      #$FC
    BCS      @full
    STA      PAGE2 + 2,X
    LDA      WV_PICT
    BNE      :+
    LDA      PAGE2 + 2,X
    JSR      capture_sprite
:   LDX      WV_P2N
    LDA      WV_HI
    STA      PAGE2 + 1,X
    LDA      $2F
    STA      PAGE2 + 3,X
    LDA      $2B
    STA      PAGE2,X
    LDA      WV_SXH
    STA      PAGE2_HI,X
    JSR      sprite_tint
    STA      PAGE2_HI + 1,X
    TXA
    CLC
    ADC      #$04
    STA      WV_P2N
@full:
    LDX      $1B                    ; X as the game's sprite paths leave it
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve) and the slotless sleepers (margin_freeze_slotless).
;
; Each entry of the game has its own slot: an entry the wide edge reaches while its slot is in use,
; or whose slot the game's own entry takes back (wide_entry), waits as a record of its list entry
; (RES_SIZE records), made by the game's spawn as soon as its slot is free and its place is still
; out of the screen; the game's own column drops the record and makes the entry itself, as the
; original does. With the slotless sleepers, an asleep enemy gives its slot back: at the frame
; after it fell asleep its sprites, drawn on the second page, are kept as a picture (SL_SIZE
; records of 8 sprites), the slot freed; each frame the picture is drawn at its place (after the
; game's sprites), dropped past the band; on the screen or at the game's own column the entry is
; made again by the game's spawn, in its slot.

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
RES_SIZE        = 8
SL_SIZE         = 8
SCREEN_Y        = $A5           ; the sprites' y origin of the build (the camera down or 0)
OBJ_Y           = $0210
OBJ_YHI         = $0220
SCREEN_OX       = $31           ; the object drawn: its screen x (16 bits), y
SCREEN_OXHI     = $32
SCREEN_OY       = $27

; A reserve record of the entry at ($25:$26), its column and row COLUMN and ROW, slot X: margin
; reserve on, once.
reserve_slot_new:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BNE      :+
    RTS
:   LDA      $25
    STA      WV_ELO
    LDA      $26
    STA      WV_EHI
    LDA      COLUMN
    STA      WV_RC
    LDA      ROW
    STA      WV_RR
    JMP      reserve_put

; A reserve record of the entry slot X holds for the wide edge (WV_MADE, WV_MCOL, WV_MROW).
reserve_slot_entry:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BNE      :+
    RTS
:   LDA      WV_MADE_LO,X
    STA      WV_ELO
    LDA      WV_MADE_HI,X
    STA      WV_EHI
    LDA      WV_MCOL,X
    STA      WV_RC
    LDA      WV_MROW,X
    STA      WV_RR

; Stores the record WV_EHI:WV_ELO (column WV_RC, row WV_RR, slot X) once; the reserve full: none.
reserve_put:
    STY      WV_RY
    LDY      #RES_SIZE - 1
:   LDA      WV_RVHI,Y
    CMP      WV_EHI
    BNE      :+
    LDA      WV_RVLO,Y
    CMP      WV_ELO
    BEQ      @done
:   DEY
    BPL      :--
    LDY      #RES_SIZE - 1
:   LDA      WV_RVHI,Y
    BEQ      @store
    DEY
    BPL      :-
    BMI      @done
@store:
    LDA      WV_ELO
    STA      WV_RVLO,Y
    LDA      WV_EHI
    STA      WV_RVHI,Y
    LDA      WV_RC
    STA      WV_RVCOL,Y
    LDA      WV_RR
    STA      WV_RVROW,Y
    TXA
    STA      WV_RVSLOT,Y
    LDA      WV_GAMEOWN
    STA      WV_RVGAME,Y
@done:
    LDY      WV_RY
    RTS

; A reserve record of the game's own entry at ($25:$26) whose slot X is held ($FEB8 would lose it).
reserve_slot_game:
    LDA      #$01
    STA      WV_GAMEOWN
    JSR      reserve_slot_new
    LDA      #$00
    STA      WV_GAMEOWN
    RTS

; The game makes the entry at ($25:$26) at its own column: its reserve and slotless records
; dropped (X and Y kept).
records_drop_entry:
    STY      WV_RY
    LDY      #RES_SIZE - 1
:   LDA      WV_RVHI,Y
    CMP      $26
    BNE      :+
    LDA      WV_RVLO,Y
    CMP      $25
    BNE      :+
    LDA      #$00
    STA      WV_RVHI,Y
:   DEY
    BPL      :--
    LDY      #SL_SIZE - 1
:   LDA      WV_SLHI,Y
    CMP      $26
    BNE      :+
    LDA      WV_SLLO,Y
    CMP      $25
    BNE      :+
    LDA      #$00
    STA      WV_SLHI,Y
:   DEY
    BPL      :--
    LDY      WV_RY
    RTS

; Makes the entry WV_ELO:WV_EHI again (column WV_RC, row WV_RR) through the game's spawn, the list's
; bank mapped, the game's $1D, $1E, $25 and $26 kept; WV_FORCE 1 makes it wherever it is, awake.
remake:
    LDA      COLUMN
    PHA
    LDA      ROW
    PHA
    LDA      $25
    PHA
    LDA      $26
    PHA
    LDA      BANK_NOW
    PHA
    LDA      #LIST_BANK
    JSR      MAP_BANK
    LDA      WV_ELO
    STA      $25
    LDA      WV_EHI
    STA      $26
    LDA      WV_RC
    STA      COLUMN
    LDA      WV_RR
    STA      ROW
    LDA      #$01
    STA      WV_WIDE
    LDY      #$01
    LDA      MODE
    CMP      #$01
    BNE      :+
    INY
:   JSR      ENTRY_MAKE
    LDA      #$00
    STA      WV_WIDE
    STA      WV_FORCE
    PLA
    JSR      MAP_BANK
    PLA
    STA      $26
    PLA
    STA      $25
    PLA
    STA      ROW
    PLA
    STA      COLUMN
    RTS

; Z clear when slot X holds the entry WV_ELO:WV_EHI made by the hack.
made_here:
    LDA      OBJ_STATUS,X
    BPL      :+
    LDA      WV_MADE_HI,X
    CMP      WV_EHI
    BNE      :+
    LDA      WV_MADE_LO,X
    CMP      WV_ELO
    BNE      :+
    LDA      #$01
    RTS
:   LDA      #$00
    RTS

; Each frame in play: the slots the wide edge filled that are free again, the reserve's records
; whose slots are free made, the sleepers to keep as pictures.
records_frame:
    LDX      #$0F
:   LDA      OBJ_STATUS,X
    BMI      :+
    LDA      #$00
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_CHILD,X
    BEQ      :++
:   LDY      WV_CHILD,X             ; a child whose parent is no longer ahead: the game's own
    BEQ      :+
    LDA      WV_MADE_HI - 1,Y
    BNE      :+
    STA      WV_CHILD,X
:   DEX
    BPL      :---
    JSR      slotless_frame
.if RES_TEST
    RTS
.endif
    LDA      #RES_SIZE - 1
    STA      WV_RIX
@record:
    LDY      WV_RIX
    LDA      WV_RVHI,Y
    BEQ      @next
    LDX      WV_RVSLOT,Y
    LDA      OBJ_STATUS,X
    BPL      @free
    LDA      WV_RVGAME,Y            ; the game's own refused entry: its slot's holder past the
    BEQ      @next                  ; original's band (kept by the wider band only) is removed
    JSR      past_band              ; as the original would have removed it
    BCC      @next
    LDA      #$00
    STA      OBJ_STATUS,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_MADE_HI,X
    JSR      children_free
    LDY      WV_RIX
@free:
    INC      WV_NRS                 ; (the work counts: a record made again)
    LDA      WV_RVLO,Y
    STA      WV_ELO
    LDA      WV_RVHI,Y
    STA      WV_EHI
    LDA      WV_RVCOL,Y
    STA      WV_RC
    LDA      WV_RVROW,Y
    STA      WV_RR
    LDA      WV_RVGAME,Y
    STA      WV_GAMEOWN
    LDA      #$00                   ; free while it is tried (a busy slot keeps it again)
    STA      WV_RVHI,Y
    JSR      remake
    LDA      #$00
    STA      WV_GAMEOWN
@next:
    DEC      WV_RIX
    BPL      @record
    RTS

; The sleepers: a picture kept last frame frees its slot now; a sleeper not yet kept gets a
; record, filled by its draw this frame (page2_put).
slotless_frame:
    LDX      #$0F
@slot:
    LDA      WV_CAP,X
    BEQ      @new
    CMP      #$FF
    BNE      :+
    JMP      @next
:
    SEC                             ; the record WV_CAP - 1, filled last frame
    SBC      #$01
    TAY
    JSR      is_asleep
    BEQ      @drop                  ; awake meanwhile: no picture
    LDA      WV_SLN,Y
    BEQ      @drop                  ; not drawn: it stays in its slot
    LDA      #$00                   ; the picture now: the slot freed as the game frees one
    STA      OBJ_STATUS,X
    STA      WV_SLEEP,X
    STA      WV_ALIVE,X
    STA      WV_MADE_HI,X
    STA      WV_CAP,X
    BEQ      @next
@drop:
    LDA      #$00
    STA      WV_SLHI,Y
    LDA      #$FF                   ; not tried again for this sleeper
    STA      WV_CAP,X
    BNE      @next
@new:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @next
    JSR      is_asleep
    BEQ      @next
    LDY      #SL_SIZE - 1           ; a free record
:   LDA      WV_SLHI,Y
    BEQ      :+
    DEY
    BPL      :-
    BMI      @next
:   LDA      WV_MADE_LO,X
    STA      WV_SLLO,Y
    LDA      WV_MADE_HI,X
    STA      WV_SLHI,Y
    LDA      WV_MCOL,X
    STA      WV_SLCOL,Y
    LDA      WV_MROW,X
    STA      WV_SLROW,Y
    TXA
    STA      WV_SLSLOT,Y
    LDA      OBJ_X,X
    STA      WV_SLXLO,Y
    LDA      OBJ_XHI,X
    STA      WV_SLXHI,Y
    LDA      OBJ_Y,X
    STA      WV_SLYLO,Y
    LDA      OBJ_YHI,X
    STA      WV_SLYHI,Y
    LDA      #$00
    STA      WV_SLN,Y
    TYA
    CLC
    ADC      #$01
    STA      WV_CAP,X
@next:
    DEX
    BMI      :+
    JMP      @slot
:   RTS

; A sprite of the drawn object kept in its picture (page2_put, the sprite on the second page):
; offsets from the object's screen place, tile WV_HI, attributes in A (kept).
capture_sprite:
    PHA
    STX      WV_XSAVE
    LDX      OBJ_SLOT
    LDA      WV_CAP,X
    BEQ      @done
    CMP      #$FF
    BEQ      @done
    SEC
    SBC      #$01
    TAY
    LDA      WV_SLN,Y
    CMP      #SL_SPRITES
    BCS      @done
    STA      WV_SX2                 ; record Y x 16 + sprite n
    TYA
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_SX2
    TAX
    LDA      $2F                    ; x and y less the object's
    SEC
    SBC      SCREEN_OX
    STA      WV_SLDX,X
    LDA      $2B
    SEC
    SBC      SCREEN_OY
    STA      WV_SLDY,X
    LDA      WV_HI
    STA      WV_SLT,X
    PLA
    PHA
    STA      WV_SLA,X
    LDA      WV_SLN,Y
    CLC
    ADC      #$01
    STA      WV_SLN,Y
@done:
    LDX      WV_XSAVE
    PLA
    RTS

; After the game's objects are drawn ($EBF4, in place of LDA $21 / BEQ / JSR $E990): the
; pictures (dropped past the band; made again by the game's spawn once on the screen), then the
; game's own end of the build (the sprites left hidden).
after_x:
    INC      WV_SROT                ; the pictures drawn from a start that turns each frame:
    LDA      WV_SROT                ; past the second page's 64 sprites, a different one is left
    AND      #SL_SIZE - 1           ; out each frame
    STA      WV_SIX
    LDA      #SL_SIZE
    STA      WV_SCNT
@record:
    LDY      WV_SIX
    LDA      WV_SLHI,Y
    BEQ      @next
    LDX      WV_SLSLOT,Y            ; still being kept (its slot not freed yet): drawn by it
    LDA      WV_CAP,X
    SEC
    SBC      #$01
    CMP      WV_SIX
    BEQ      @next
    LDA      WV_SLXLO,Y             ; its screen x
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      WV_SLXHI,Y
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    BEQ      @draw                  ; on the screen too: the game's own column makes it
@off:
    CMP      #$FF                   ; the band: x - camera in [-112 - OM, 368 + OM)
    BEQ      @draw
    CMP      #$01
    BEQ      @draw
    LDA      #$00
    STA      WV_SLHI,Y
    BEQ      @next
@draw:
    JSR      picture_draw
@next:
    LDA      WV_SIX
    SEC
    SBC      #$01
    AND      #SL_SIZE - 1
    STA      WV_SIX
    DEC      WV_SCNT
    BNE      @record
@game:
    LDA      $21
    BEQ      :+
    JSR      SPRITES_HIDE
:   RTS

; Draws picture WV_SIX (screen x WV_THI:WV_TLO) on the second page.
picture_draw:
    INC      WV_NPC
    LDY      WV_SIX
    LDA      WV_SLYLO,Y             ; its screen y
    SEC
    SBC      SCREEN_Y
    STA      WV_RY
    LDA      WV_SLYHI,Y
    SBC      #$00
    BEQ      :+
    RTS
:   LDA      WV_SLN,Y
    STA      WV_RC
    TYA
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_RR
@sprite:
    LDA      WV_RC
    BNE      :+
    RTS
:   DEC      WV_RC
    LDX      WV_RR
    LDA      #$00                   ; x: the picture's plus the signed offset
    LDY      WV_SLDX,X
    BPL      :+
    LDA      #$FF
:   STA      WV_SXH
    TYA
    CLC
    ADC      WV_TLO
    STA      $2F
    LDA      WV_SXH
    ADC      WV_THI
    STA      WV_SXH
    LDA      WV_SLDY,X              ; y
    CLC
    ADC      WV_RY
    STA      $2B
    LDA      WV_SLT,X
    STA      WV_HI
    LDA      WV_SLA,X
    STA      WV_ATTR
    INC      WV_RR
    JSR      picture_in_view
    BNE      @sprite
    LDA      #$01
    STA      WV_PICT
    LDA      WV_ATTR
    JSR      page2_put
    LDA      #$00
    STA      WV_PICT
    JMP      @sprite

; Z set when a picture's sprite at x WV_SXH:$2F is in the wide view.
picture_in_view:
    LDA      WV_SXH
    BEQ      @yes
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      $2F
    CMP      WV_OM
    BCS      @no
    BCC      @yes
@left:
    LDA      $2F
    CLC
    ADC      WV_OM
    BCC      @no
@yes:
    LDA      #$00
    RTS
@no:
    LDA      #$01
    RTS

; The gallery's aim with an objects' margin: with Quinn's attacks 4:3 the game's own bounds; off,
; the sight goes into the margins, [16 - OM, 240 + OM] of the screen, and shoots the enemies there.
AIM_BACK        = $CE29         ; the game's bounds, its x less the camera in A
AIM_DONE        = $CE44
aim_x:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      OBJ_X
    SEC
    SBC      CAMERA_X
    JMP      AIM_BACK
:   LDA      OBJ_X                  ; t = x - camera, 16 bits
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      OBJ_XHI
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      #$10                   ; the left bound 16 - OM
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      #$00
    SBC      #$00
    STA      WV_HI
    LDA      WV_TLO                 ; t < it: set to it
    CMP      WV_LO
    LDA      WV_THI
    SBC      WV_HI
    BVC      :+
    EOR      #$80
:   BMI      @set
    LDA      #$F0                   ; the right bound 240 + OM
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      #$00
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO                  ; it < t: set to it
    CMP      WV_TLO
    LDA      WV_HI
    SBC      WV_THI
    BVC      :+
    EOR      #$80
:   BPL      @done
@set:
    LDA      WV_LO
    CLC
    ADC      CAMERA_X
    STA      OBJ_X
    LDA      WV_HI
    ADC      CAMERA_X_HIGH
    STA      OBJ_XHI
@done:
    JMP      AIM_DONE
; ---------------------------------------------------------------------------------------------
; The aids (components: their hooks are applied only while their option is on).

; No slowdown (no_slowdown): the NMI's INC $0F / INC $94 ($E5C1): nearly a frame more of CPU
; time (overclock 255) before the next, then the game's two counts.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    INC      $0F
    INC      $94
    RTS

; Smooth scrolling (smooth_scroll): the main loop's call of its wait for the NMI ($E427, in place
; of JSR $E97B), its frame done: the camera the next picture is scrolled to, in play (a
; side-scrolling mode past its start, or driving): across $0C:$0B, down $0D (the camera moves by
; whole pixels: no fraction), the status bar's top line under the playfield.
PLAYFIELD_END   = 200           ; the status bar's first line (its IRQ split)
NMI_WAIT        = $E97B
wide_smooth:
    LDA      $0F                    ; the frame done before its NMI only (a frame done late, a
    CMP      $11                    ; slowdown, is shown a picture late: no report)
    BNE      @done
    LDX      MODE
    CPX      #$0B
    BCS      @done
    LDA      SUBSTATE
    BEQ      @done
    CPX      #$0A                   ; driving: the whole playfield scrolls with the camera
    BEQ      :+
    LDA      FIRST_ROWS,X           ; a side-scrolling mode whose map fills the playfield (not
    BNE      @done                  ; the ones with a scenery the IRQ's splits scroll at other
    LDA      END_ROWS,X             ; speeds, modes 2, 6, 7 and 8: no report)
    CMP      #12
    BCC      @done
:   LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      #$00
    STA      REPORT + 5
    LDA      #PLAYFIELD_END
    STA      REPORT + 7
    LDA      #$15                   ; x, y, the playfield's bottom
    STA      REPORT
@done:
    JMP      NMI_WAIT
CAMERA_Y        = $0D

; Invincible (invincible): the player's life ($0280) is taken only by $FCD0 (the enemies' touch
; $DDB0, the hurting tiles $D253, the shots that hit from afar $F3B2, the crushing $DD3B, the
; cars of the driving stages $FAA0); its SBC $27 is made SBC #$00 (bytes only). The time running
; out kills too ($FD7F): it stops at 1 (wide_time). The pits still kill ($CA61).
wide_time:
    LDA      $035E                  ; in place of DEC $035E, its BNE kept: Z clear (the time's
    CMP      #$02                   ; display goes on), the time kept at 1
    BCC      :+
    DEC      $035E
:   LDA      #$01
    RTS

; Level select (level_select): the debug test of the main loop ($E4C2, in place of LDA $93 /
; LSR, the game's BCC kept): Select newly pressed during a scene (mode $0B: the title, the story
; between the stages, the game over) opens the game's own stage menu (mode $0D, $E4D2, the one
; its debug mode gives to the second pad's B): Up and Down choose the stage ($92, 0-21), A starts
; it through its scene.
PAD_NEW         = $07           ; the first pad's buttons newly pressed (Select $20)
DEBUG           = $93
STAGE_MENU      = $E4D2         ; mode $0D set, as from the debug test
wide_level:
    LDA      MODE
    CMP      #$0B
    BNE      @game
    LDA      PAD_NEW
    AND      #$20
    BEQ      @game
    PLA                             ; the menu, then back to the main loop (the debug test's
    PLA                             ; caller)
    JMP      STAGE_MENU
@game:
    LDA      DEBUG
    LSR      A
    RTS

; (A test build's log of the entries made: their pointers at EXT + $C00, 128 at most.)
.ifdef ENTRYLOG
log_entry:
    PHA
    LDA      OBJ_STATUS,X
    BMI      :+
    STY      WV_RY
    LDY      EXT + $BFF
    BMI      :+
    LDA      $25
    STA      EXT + $C00,Y
    LDA      $26
    STA      EXT + $C80,Y
    INC      EXT + $BFF
    LDY      WV_RY
:   PLA
    RTS
.endif

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Vice: Project Doom (USA) widescreen hack pack.

Usage: python -I tools/build.py <Vice - Project Doom (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/vice.rs).
"""

NAME = 'Vice - Project Doom (USA) widescreen'
SOURCE_CRC = 0x753768A6         # Vice: Project Doom (USA), data without the header
# The builds: (name, region, places moved from the USA's, the assembler's defines). Gun-Dec
# (Japan): the same game, its code from $D58B to $DFD2 moved down by 31 bytes (the crushing's
# test $DD28 at $DD09, the bank switch $DFC2 at $DFA3); the rest of the code at the same places.
BUILDS = {
    0x753768A6: (NAME, 'ntsc', {}, ()),
    0x619BEA12: ('Gun-Dec (Japan) widescreen', 'ntsc', {0xDD28: 0xDD09}, ('MAP_BANK=$DFA3',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes).
# The main loop's end (each frame the game runs, its logic done): the frame's settings.
HOOKS = [
    (0xE455, '4c 27 e4', lambda s: jmp(s['wide_frame'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the removal band, the column draw's spawn test, the entry's spawn, the
    # sprite build's x and y tests (bank 10, paths A and B).
    (0xF28E, 'bd f0 01 38 e5 0b a8 bd 00 02 e5 0c', lambda s: jmp(s['wide_band'])),
    (0xEF02, '20 9e f9', lambda s: jsr(s['wide_col'])),
    (0xFEB3, 'b1 25 29 0f aa', lambda s: jsr(s['wide_entry'])),
    ((10, 0x80B2), '8a 65 32 d0 3c', lambda s: jsr(s['wide_sxa']) + bytes.fromhex('d0 3c')),
    ((10, 0x80C3), '8a 65 28 d0 2b', lambda s: jsr(s['wide_sya']) + bytes.fromhex('d0 2b')),
    # Asleep enemies (margin_freeze, its tint margin_freeze_tint): the object loop's script and
    # its moves.
    (0xF20D, '20 63 f2', lambda s: jsr(s['wide_ai'])),
    (0xF21D, '20 25 f2', lambda s: jsr(s['wide_post'])),
    # The slotless sleepers' pictures (margin_freeze_slotless): after the game's objects are
    # drawn (LDA $21 / BEQ / JSR $E990).
    (0xEBF4, 'a5 21 f0 03 20 90 e9', lambda s: jsr(s['wide_after_draw']) + jmp(0xEBFB)),
    # An object's child (bank 12): marked when its parent is a wide edge's entry. The test of an
    # object on the screen before it hurts the player from afar; a tile the player's attack breaks.
    ((12, 0x8ABE), '0a a8 b9 10 9e', lambda s: jsr(s['wide_child'])),
    (0xF3A8, 'bd 70 01 29 10', lambda s: jsr(s['wide_seen'])),
    (0xD279, 'bd 70 01 09 0c', lambda s: jsr(s['wide_break'])),
    # The op that lets the player stand on an object: its x distance in 16 bits.
    (0xF557, 'bd f0 01 38 ed f0 01', lambda s: jsr(s['wide_near']) + jmp(0xF55E)),
    # The gallery's aim (modes 4 and 5): its bounds on the screen.
    (0xCE23, 'ad f0 01 38 e5 0b', lambda s: jmp(s['wide_aim'])),
    ((10, 0x81D9), 'a5 30 d0 2d a4 2e', lambda s: jsr(s['wide_sxb']) + bytes.fromhex('d0 2c')),  # BNE $820A
]
# The game's code the hack relies on: (place, length).
CHECKS = [(0xE427, 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's counts (INC $0F / INC $94): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE5C1, 'e6 0f e6 94', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's call of its wait for the NMI, the frame done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xE427, '20 7b e9', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the player's touch by an enemy, the hurting tiles and the crushing skipped as
    # during the game's own blinking after a hit (each test of $0180 made a constant), the life's
    # one subtraction made 0 for what hits without that test (the shots from afar, the driving
    # stages' cars), the time's count kept at 1. The pits still kill.
    ('invincible', 'Invincible (pits still kill; the time stops at 1)',
     'Invincible (les trous tuent toujours ; le temps s\u2019arr\u00eate \u00e0 1)', [
        (0xFA53, 'ad 80 01', 'a9 01 ea'),
        (0xD24C, 'ad 80 01', 'a9 01 ea'),
        (0xDD28, 'ad 80 01', 'a9 01 ea'),
        (0xFCD6, 'e5 27', 'e9 00'),
        (0xFD7F, 'ce 5e 03', lambda s: jsr(s['wide_time'])),
    ]),
    # Level select: the main loop's debug test: Select in a scene opens the game's stage menu.
    ('level_select', 'Level select (Select on the title or a story scene: Up/Down, then A)',
     'Choix du niveau (Select sur le titre ou une sc\u00e8ne : Haut/Bas, puis A)', [
        (0xE4C2, 'a5 93 4a', lambda s: jsr(s['wide_level'])),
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
    name, region, moved, defines = BUILD
    code, sym = assemble(extra + list(defines))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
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

    # The core: the checks alone. Every hook is the margin enemies' component's: with it off (and
    # every aid off) the pack costs the game no cycle, its RAM the original's byte for byte.
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    margin = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    for place, original, new in ([] if os.environ.get('WIDE_NOHOOKS') else HOOKS):
        hook(margin, place, original, new)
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
    print(f'{out}: {len(built)} bytes ({used} of code, {len(margin.hooks)} hooks), '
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
