# Darkwing Duck (USA): the widescreen hack

This document describes completely the modification of *Darkwing Duck (USA)* (Capcom, 1992) that
Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the disassembly in `darkwingduckwide/disasm/zaxnes-local` (`SOURCE.txt`: a local
disassembly rebuilt byte for byte from the USA ROM, SHA-1 `7188D8CE3D8D2A0DCD7B10FBC23A6F84FA9C4161`,
with the corrections it lists: the board is MMC1, not UNROM; the pad bits; `$0340` is the bitmap
of the list entries killed for good).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Darkwing Duck (USA)*, MMC1 (mapper 1), 128 KiB PRG in 16 KiB banks (bank 7 fixed at `$C000`), 128 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `5DCE2EEA` |
| Other builds | *Darkwing Duck (Europe)*, CRC-32 `66F6A39E`, PAL: the same code at every place the hack uses (bank 1's boss code moved, the sound banks 2 and 3, three PAL timings of the fixed bank `$C71E`, `$C773`-`$C779`, `$FFF0` differ); *Darkwing Duck (World) (The Disney Afternoon Collection)*, CRC-32 `EDC7E8C6`: only bank 2's title text `$808C`-`$809F` differs |
| Packs | `darkwingduck-widescreen.zxpk` (NTSC), `darkwingduck-europe-widescreen.zxpk` (PAL), `darkwingduck-afternoon-widescreen.zxpk` (NTSC); format 2, mapper 1 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, hooks in the fixed bank and in banks 1, 4, 5 and 6; nothing in the game's free space |
| Margin decoder | `rust/crates/zax-nes/src/wide_decode/darkwingduck.rs` |

## 2. The game

- **Banks.** `$FF55` switches the 16 KiB bank at `$8000` (A the bank, kept in `$F1`). The reset
  `$FFE0` is `SEI / INC $FFE1` (the MMC1's reset) `/ CLD / JMP $FE00`.
- **Tasks.** The game runs as tasks: the scheduler waits for one to wake at `$FE92`-`$FEA7` (the
  catalogue's `idle_loop`), a task yields with `$FF06`. The NMI (`$C000`) wakes them (`$90 = $FF`,
  `INC $92`) and skips the OAM DMA and the scroll while `$9A` or `$F0` is set: a lag frame.
- **The play loop** `$C9AC`-`$CAE4`: Select switches the gas, Start pauses (bank 4 `$8F00`);
  Darkwing's state dispatch `$CAFC` (state `$50`, table `$CB5F`/`$CB75`), the camera `$DA70`, the
  stage list's scan (bank 4 `$8090`), the objects' routines (bank 6 `$8000` for the classes below
  `$47`, bank 1 `$8800` for the others), the object draw (bank 5 `$8000`, or its copy bank 4
  `$9800` for some screens) after `JSR $C21E` (the rest of the page hidden), the RNG `$C2DE`, then
  `STA $9A` 0 and the yield.
- **The camera** is x `$FD:$FC`, y `$FB:$FA` (lines 0-239 of a screen). The stage is a grid of
  screens: `$22` the camera's index, `$2E` the grid's width, `$2C` its last column, `($32)` the
  screens' ids and `($34)` their flags (bit 6: joined to the screen on the left, so the camera can
  scroll across).
- **The background.** A screen is 64 bytes at `$7FC0 + 64 id` (bank 0, bank 1 from `$36` 6),
  `row x 8 + column` of 32-pixel blocks; a block is 4 metatiles at `$B6E0 + 4 b` of bank `$36`
  (bank 4 when `$31` = 6 and `$6D` = `$0E`); a metatile's tiles at `$BAE0`/`$BBE0`/`$BCE0`/`$BDE0`, its
  palette in `$BEE0` bits 0-1.
- **Objects.** 16 slots: 0 Darkwing, 1 the gauges (screen coordinates), 2-4 his gas, 5-15 the
  list's enemies and their shots. `$0400` flags (bit 7 shown, set by the draw only on the screen and
  required by every collision; 6 facing right; 5 behind; 4 world coordinates; 3 hidden), `$0420`
  state, `$04C0` flash (a hit), `$04D0` active, `$04E0` class, `$04F0`/`$0500` x, `$0510`/`$0520` y,
  `$0570` hitbox, `$0590` the list entry (`$FF` none). The draw removes an object 16 pixels off the
  screen across (bank 5 `$8096`), and at once in some states (`$13`, `$14`, `$17`-`$19`, `$29`:
  Darkwing's gas among them), or off it up and down.
- **The stage list** (bank 4): pointers `$72`-`$7A` (x, x high, y, y high, kind), window indices
  `$70`/`$71`. `$8040` starts it at the camera, `$8090` scans it as the camera moves, `$80DA` tests
  an entry (on the camera's screen), `$80FC` makes it (the bitmap `$0340` of the entries killed for
  good, no second copy of one alive, a free slot from 15 down to 5 at `$8126`). The kind table
  `$8AB3` (`+$100` with kind bit 6): flags, class, state, hitbox.
- **Distances.** `$F928` (the distance across from Darkwing, 8 bits, 54 callers) and the aim
  `$F93F` (its x part `$F95C`); the gas against an enemy `$FAAE` (its distance `$FB08`), an object
  touching Darkwing `$FB7B`. The walkers' edges: bank 6 `$832D`, `$8352`, `$8486`, `$84AB` (the
  8-bit screen x).
- **Damage.** Every heart lost goes through `$F9C2` (8 callers: touches, shots, hurting tiles,
  each first setting the knock-back state 6 and `$7C`); a fall off the bottom kills in the draw
  (`$50` = 7).
- **Stage clear.** Darkwing's state `$11` (`$D838`, then `$D8D1`): the capture scene, `INC $38`,
  back to the map; the last stage goes to the ending.
- **Pads.** `$14` newly pressed, `$16` held (A `$80`, B `$40`, Select `$20`, Start `$10`).

## 3. The hack

### The margins (the decoder)

The decoder follows the stage's grid: a tile's screen is found by walking the bit-6 joints from
the camera's screen (`reachable`), so a margin past a section's end shows nothing; the world line
nearest the camera's, the left column through the 64-column ring of the nametables. A row is kept
only when at least 28 of its 32 on-screen columns match the PPU's (tile and palette), so a
transition, a door or a scene keeps empty margins. The margin asked is 248 (`wide_boot`, the
reset's only change: `LDA / STA` and four `NOP`, 14 cycles, twice the vblank poll's 7, so every
wait ends on the game's own cycle).

### The enemies in the margins (`margin_enemies`)

A component: applied only with the option on, so with it off no code of the hack runs in a frame.
M is the host's margin (at most 248, whole tiles); MO the enemies' (M, or 0 with the option off),
MA the gas' (MO, or 0 with `darkwing_attacks_4_3`).

- `wide_build` (`$C21E`, every sprite build's start): the frame's settings, `$5007` = `$06`
  (sprites free of the extents, the second sprite page), the last build's second-page sprites
  hidden (the whole page at the first build: its RAM is not cleared at power-on), the overclock
  (below).
- `wide_spawn_x` (bank 4 `$80DE`): an entry is in the window on the camera's screen as the game
  says, or within `[camera - MO, camera + 255 + MO]` clamped to the screens joined to the camera's
  (`wide_window`); `wide_scan` / `wide_scan_start` (`$CA6B`, `$DEA1`, `$DE9E`) set the window, and
  the stage's start moves the list's indices back to the first entry in the left margin.
- `wide_slot` (bank 4 `$8126`): on the camera's screen, the game's own try; in a margin, the free
  slot from 15 down, unless the reserve or the slotless sleep keeps it (below).
- `wide_place5` / `wide_place4` (bank 5 `$8042`, bank 4 `$9842`): an object off the screen lives to
  16 pixels past the wide view (the game's removal past that, and up and down as the game does);
  in the margins it is drawn (`DRAW5` / `DRAW4` with bit 7 set for the draw only), bit 7 cleared so
  the game's collisions do not see it. Darkwing, the gauges, and the gas kept to 4:3 take the game's
  own path. Not during the stage's intro (`$50` 9 or `$12`: its sprite tiles are the "GO").
- `wide_sprites` (bank 5 `$81AB`, bank 4 `$999C`): on the screen the game's own sprite loop, the
  same instructions; a sprite it hides past the screen's edge goes to the second page with its high
  byte (1 or `$FF`) when it falls in a margin and the object is a world object. An object drawn in
  a margin has every sprite on the second page (`wide_sprites_all2`). The console's 64 sprites are
  never pushed out.
- `wide_think` (bank 6 `$8008`, bank 1 `$8808`): an asleep enemy's routine is skipped while it is
  off the screen; on the screen, hit, or its slot taken by another entry, it wakes.
- `wide_shot_shown` / `wide_target_shown` / `wide_hit_dx` (`$FAB9`, `$FADF`, `$FB0F`): with MA, the gas
  and an enemy in the wide view count as shown, their distance across in 16 bits (`$FF` past 255).
- `wide_dx` (`$F928`, `$F95C`): the distance across from Darkwing and the aim's side in 16 bits,
  saturated at `$FF` past 255 pixels (the game's own 8-bit result with no margin).
- `wide_edge_*` (bank 6 `$832D`, `$8352`, `$8486`, `$84AB`): a walker's edge is the wide view's,
  on the 16-bit screen x (the gas' edge MA's, Darkwing's and the gauges' the game's).

### Asleep, tint, reserve, slotless

- `margin_freeze`: an entry made in a margin sleeps (`wide_spawned`, bank 4 `$818C`) until it
  reaches the screen or is hit; its picture stays still (its frame and timer kept over the draw).
- `margin_freeze_tint`: the grey flag (`$5401 + 4n` bit 0) on the sprites of an asleep object and
  of a picture.
- `margin_reserve`: a spawn in a margin waits (a record, below) while two enemy slots or fewer are
  free, so the screen's spawns always find one. An entry on the camera's screen always gets the
  game's own try at once: the reserve never delays or loses one.
- `margin_freeze_slotless`: with the freeze, an entry made in a margin takes no slot: it is a
  record drawn as a still picture from the draw's own tables (`wide_picture`: the kind's first state
  in bank 5's or bank 4's state, sprite and offset tables, facing Darkwing as the spawn would, the
  hidden flag honoured). On the camera's screen the record is made the game's way. 8 records.
- The records (`wide_record`, `wide_retry`): a waiting or picture entry out of the window is
  dropped (the list makes it again when it comes back, as the game does).

### The aids

- `no_slowdown` (`$CA59`, the play loop's camera call): overclock 255 each play frame.
- With it off, the play frames get the lines that pay for the hack's own work (`wide_build`): 48
  fixed, 1.75 a second-page sprite, 4 an object drawn in a margin, 6 an enemy awake there (from the
  last frame's counts). Every other build (loads, scenes, the map, the pause) gets 0, so a load
  does not end earlier than the original's.
- `smooth_scroll` (`$CADB`, the play loop's end of its frame): x `$FD:$FC`, its fraction
  Darkwing's sub-pixel `$0470` when the camera moved as far as he did, y `$FB x 240 + $FA`.
- `invincible`: `$F9C2` returns at once (`RTS`): no heart is lost; the knock-back its callers set
  stays, and a fall still kills (the label says so).
- `level_select` (bank 4 `$8FC4`, the pause's wait for Start): Select pressed (held now, not at the
  last test; a pause just begun counts it held) sets Darkwing's state `$11` and ends the pause:
  the game's own stage clear (the scene, the stage counted, the map; the last stage, the ending).
  It works the same in a boss room (the boss's capture ends in that state).

### Not here, for this game

- **`margin_edge_spawns`**: the game has no edge generators. Every enemy comes from the stage list
  (bank 4 `$80FC`, called only from the scan `$8090` and the start `$8040`); no code places an object
  at the camera's edge: the only reads of the camera with an addition into an object's x are
  Darkwing's clamp in `$DA70`, and the falling debris of bank 1 `$93D6` is a boss's, placed from the
  boss's own x. Spawns made in the margins are the list's, which the hack already widens.
- **Germany and the beta**: the German build's fixed bank is moved by `$0C` from `$C5F8` on (its
  tables `$DF50`, `$DEAA` and the play loop's hooks too) and its CHR differs; the beta is a different
  program. Not built.

## 4. Options and aids

| Option | Key | Bit | Default |
|---|---|---|---|
| Enemies in the margins | `margin_enemies` | 0 | on |
| Enemies asleep in the margins | `margin_freeze` | 5 | on |
| Asleep enemies in grey | `margin_freeze_tint` | 6 | on |
| Darkwing's gas limited to 4:3 | `darkwing_attacks_4_3` | 7 | on |
| Free slots kept for the screen's spawns | `margin_reserve` | 9 | on |
| Asleep enemies without a slot | `margin_freeze_slotless` | 10 | on |
| No slowdown | `no_slowdown` | 2 | on |
| Smooth scrolling (from game RAM) | `smooth_scroll` | 3 | off |
| Invincible (pits still kill) | `invincible` | 1 | off |
| Level select (pause, then Select: stage cleared) | `level_select` | 4 | off |

## 5. Checks

All with the probe (`probes/`), the USA build unless said. States made with the pack loaded
(a state made without it leaves the extension locked: the second page is then not shown).

- **Parity**: every option off, 6000 frames from power-on with a played script (title, map, the
  sewers walked, jumped and shot through), at margin 0 and at margin 128: RAM and PRG-RAM equal to
  `PATCH=0 OPTS=0` every frame, nothing pinned. The same for the European and the Afternoon builds.
- **Margins**: the bridge, the city and the sewers at margin 128 continuous with the centre; the map
  and the transitions empty.
- **Enemies**: the three stages from their start, 900 frames: enemies, items and the van drawn in
  the right margin, asleep pictures (the sewers' drops) in grey.
- **Second page**: entries past the last build's hidden (`$F8`) from the first build on.
- **Gas**: with the 4:3 limit its band is the game's (slot 4 removed at x 257 as in the original,
  frame for frame); without it, the gas flies to 383 pixels, and over 3000 frames of fighting it hit
  enemies in the margins 1 (bridge) and 13 (sewers) times, never with the limit.
- **Spawns**: from each stage's start, 2000 frames of the same script, the original against the
  defaults: no entry lost; the pack's run diverges where an enemy the original removes 16 pixels
  off the screen lives on in the margin (the option's purpose), the frames before match exactly.
- **CPU time**: frames whose end found the play loop busy (`$9A` set), 3000 frames from each
  stage's start: the original 0, 0, 8; the defaults with no_slowdown off 0, 0, 2 (48 lines; 32 lines
  gave 8 there but 34 against 6 on the power-on route); awake margins (freeze off) 0, 0, 0. From
  power-on, 6000 frames: the original 6, the defaults 9, awake 2. The hack's code in the sewers
  costs 8300 cycles a frame on average, 13920 at most (the second page's sprites the most).
- **Invincible**: the bridge, 1500 frames walking into enemies: no heart lost; without it Darkwing
  died at about 1200.
- **Level select**: pause then Select on the bridge: the capture scene, `$38` 0 to 1, the map with
  the bridge marked "OK!".
- **Smooth scrolling**: 1500 frames in each stage, `smoothan.py`: 492, 294 and 571 moving frames,
  all at camera - playfield = 0.
- **Other builds**: the European and the Afternoon packs found whole (`PACKDBG`), run into the
  sewers with their margins and pictures.

Not checked at runtime: the bosses' rooms and the later stages (the scripted runs reach the first
three); the tint in the app's renderers other than the probe's picture.

### A. `src/wide.s`

```asm
; Darkwing Duck (USA): the widescreen hack (Zaxnes hack pack).
;
; The code runs in the zone fantome ($2000), which Zaxnes shows to instruction fetches only, from
; power-on; the extension's registers and RAM are at $3000-$3FFF there. The game reaches the code
; through its hooks (tools/build.py). The background of the margins is Zaxnes' margin decoder's
; work (wide_decode/darkwingduck.rs); the hack does the objects:
;
;  * the stage list's entries are made when they come within the margin of the screen (the list's
;    scan, bank 4), within the section the camera can scroll through; an object lives until it is
;    16 pixels past the wide view (the game: 16 past the screen), is drawn in the margins with the
;    high byte of its x, on the extension's second sprite page: the console's page holds exactly
;    the sprites the original places;
;  * an object in a margin is not "shown" for the game ($0400 bit 7, set by the draw on the screen
;    only): Darkwing's touch and every collision of the game skip it, as the original's 16 pixels
;    past the screen; with darkwing_attacks_4_3 off his gas reaches the margins and hits there
;    (the hit test's distance made 16-bit);
;  * the distances across the game's routines take ($F928, $F95C), and the walkers' screen edges
;    (bank 6), are 16-bit with a margin;
;  * asleep (margin_freeze): an entry made in a margin does not run until it reaches the screen,
;    or is hit; grey with margin_freeze_tint; with margin_freeze_slotless it takes no slot at all,
;    a picture until the game makes it at its own place;
;  * the reserve (margin_reserve): a margin's spawn leaves two enemy slots free; any margin spawn
;    that waits is tried again each frame, and last at the original's place;
;  * every routine does exactly what the code it replaces does with a margin of 0.
;
; With every option off no code of the hack runs but the reset's, which ends on the game's own
; cycle: the game is the original, byte for byte.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantome
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 2 second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n; + 1: flags (grey)
REPORT          = EXT + $7F0    ; the camera report

OPT_ENEMIES     = $01           ; bit 0 enemies in the margins
OPT_NO_SLOWDOWN = $04           ; bit 2
OPT_SMOOTH      = $08           ; bit 3
OPT_FREEZE      = $20           ; bit 5 asleep in the margins
OPT_TINT        = $40           ; bit 6 the asleep in grey
OPT_ATTACKS_4_3 = $80           ; bit 7 Darkwing's gas kept to the original screen
OPTH_RESERVE    = $02           ; bit 9 the reserve
OPTH_SLOTLESS   = $04           ; bit 10 asleep pictures take no slot

MAX_MARGIN      = 248
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 48            ; with no_slowdown off: the hack's fixed work paid for, plus what it
.endif                          ; drew in the margins and their awake enemies (doc, CPU time)
.ifndef OBJ_LINES
OBJ_LINES       = 6             ; an enemy awake in a margin: its routine
.endif
.ifndef DRAW_LINES
DRAW_LINES      = 4             ; an object drawn in a margin: the game's draw run for it
.endif
NO_SLOWDOWN_LINES = 255
RESERVE_KEEP    = 2             ; enemy slots a margin's spawn leaves free
RECORDS         = 8             ; the reserve's records (waiting spawns, asleep pictures)

; The hack's RAM (EXT + $200 up; $5300-$54FF is the second sprite page).
WV_M            = EXT + $200    ; the margin shown, this frame
WV_MO           = EXT + $201    ; the enemies' margin (0: margin_enemies off or no margin)
WV_MA           = EXT + $202    ; Darkwing's gas' margin (0: kept to 4:3)
WV_FRZ          = EXT + $203    ; non-zero: margin spawns asleep
WV_TINT_ON      = EXT + $204
WV_RES          = EXT + $205    ; non-zero: the reserve
WV_SLOTLESS     = EXT + $206    ; non-zero: asleep pictures (with WV_FRZ)
WV_SL           = EXT + $207    ; an object's screen x, 16-bit
WV_SH           = EXT + $208
WV_ALL2         = EXT + $209    ; non-zero: the object's sprites all go to the second page
WV_TFLAG        = EXT + $20A    ; the flags of its sprites (1: grey)
WV_P2           = EXT + $20B    ; the second page's next sprite (offset)
WV_P2FULL       = EXT + $20C
WV_T0           = EXT + $20D    ; scratch
WV_T1           = EXT + $20E
WV_T2           = EXT + $20F
WV_X            = EXT + $210    ; X kept
WV_Y            = EXT + $211    ; Y kept
WV_MS           = EXT + $212    ; the margin of the object at hand
WV_WLL          = EXT + $213    ; the spawn window, world x: [WL, WR]
WV_WLH          = EXT + $214
WV_WRL          = EXT + $215
WV_WRH          = EXT + $216
WV_SAVE0        = EXT + $217    ; an asleep object's animation, kept over its draw
WV_SAVE1        = EXT + $218
WV_SELP         = EXT + $219    ; level select: Select held last time
WV_CAMP         = EXT + $21A    ; smooth scrolling: last frame's camera and Darkwing's x
WV_PXP          = EXT + $21B
WV_KIND         = EXT + $21C    ; the spawn at hand: 0 the original's place, 1 a margin
WV_FREE         = EXT + $21D    ; its free enemy slots
WV_BANK         = EXT + $21E    ; the pictures' draw: 0 bank 5's tables, 1 bank 4's
WV_SPY          = EXT + $21F    ; the y of the sprite at hand
WV_MV           = EXT + $280    ; the margin an object's sprites may go to
WV_SELF         = EXT + $281    ; level select: the frame of the last test
WV_NOBJ         = EXT + $282    ; the enemies awake in the margins this frame
WV_NDRAW        = EXT + $283    ; the objects drawn in the margins this frame
WV_OCL          = EXT + $285    ; the overclock lines of the play's frames
WV_CLEAN        = EXT + $284    ; CLEAN_MARK once the whole second page was hidden
CLEAN_MARK      = $A5
WV_SLEEP        = EXT + $220    ; + slot: non-zero asleep (16)
WV_DORM         = EXT + $230    ; + slot: the list entry it sleeps for (16)
; The reserve's records: RE entry, RF 1 waiting / 2 picture (0 free), RXL/RXH/RY/RYH the entry's
; place, RS its first state, RA its flags (the picture's).
WV_RE           = EXT + $240
WV_RF           = EXT + $248
WV_RXL          = EXT + $250
WV_RXH          = EXT + $258
WV_RY           = EXT + $260
WV_RYH          = EXT + $268
WV_RS           = EXT + $270
WV_RA           = EXT + $278

; The game.
OAM             = $0200
CAM_LO          = $FC           ; the camera: x $FD:$FC, y $FB:$FA (lines 0-239 of a screen)
CAM_HI          = $FD
CAM_YLO         = $FA
CAM_YHI         = $FB
GRID_INDEX      = $22           ; the camera's screen in the stage's grid
GRID_LAST       = $2C           ; the grid's last column
SCREENS         = $32           ; ($32): the grid's screens, ($34): their flags (bit 6: joined to
FLAGS           = $34           ; the one on the left)
OAM_NEXT        = $97
DRAW_SLOT       = $96           ; the object being drawn
PAD_NEW         = $14           ; buttons newly pressed (A $80, B $40, Select $20, Start $10)
PAD_HELD        = $16
STATE           = $50           ; Darkwing's state ($11: the stage cleared)
OBJ_FLAGS       = $0400         ; bit 7 shown, 6 facing right, 5 behind, 4 in the world
OBJ_FRAME       = $0410
OBJ_ANIM        = $0420
OBJ_TIMER       = $0430
OBJ_SY          = $0440
OBJ_SX          = $0450
OBJ_SUBX        = $0470
OBJ_FLASH       = $04C0         ; set when hit
OBJ_ACTIVE      = $04D0
OBJ_XLO         = $04F0
OBJ_XHI         = $0500
OBJ_YLO         = $0510
OBJ_YHI         = $0520
OBJ_HITBOX      = $0570
OBJ_ENTRY       = $0590         ; the list entry it came from ($FF none)
LIST_XLO        = $72           ; the stage list: ($72) x, ($74) x high, ($76) y, ($78) y high,
LIST_XHI        = $74           ; ($7A) kind
LIST_YLO        = $76
LIST_YHI        = $78
LIST_KIND       = $7A
FIRST_ENEMY     = $05           ; the list's slots: 5 to 15 (2 to 4 Darkwing's gas, 1 the gauges)

; The game's routines.
RESET_GO        = $FE00
CAMERA          = $DA70         ; the play loop's camera
HIDE_REST       = $C21E
SCAN            = $8090         ; bank 4: the list's scan, the camera moving
SCAN_START      = $8040         ; bank 4: the list's first entry at the camera
ENTRY_TEST      = $80DA         ; bank 4: entry Y in the window (Z), its place into $00-$03
SPAWN           = $80FC         ; bank 4: entry Y made
SPAWN_SLOT      = $8133         ; bank 4: the spawn, its slot X found
SPAWN_NONE      = $8132         ; bank 4: the spawn's RTS
KIND_TABLE      = $8AB3         ; bank 4: 4 bytes a kind: flags, class, state, hitbox
DRAW5           = $80DB         ; bank 5: an object's draw from its state on
DRAW4           = $98DB         ; bank 4: the same
; The draw's tables, bank 5 and bank 4: a state's script, its frames' sprites, their offsets.
STATE_LO5       = $B429
STATE_HI5       = $B4F0
SPRITES_LO5     = $9B0B
SPRITES_HI5     = $9C45
SPRITES2_LO5    = $9C0B
SPRITES2_HI5    = $9D45
OFFSETS_LO5     = $AE53
OFFSETS_HI5     = $AF23
STATE_LO4       = $B222
STATE_HI4       = $B292
SPRITES_LO4     = $A325
SPRITES_HI4     = $A3C5
OFFSETS_LO4     = $AF27
OFFSETS_HI4     = $AFAF

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The reset (the vector at $FFFC points here instead of $FFE0): the game's SEI / INC $FFE1 (the
; MMC1's reset) / CLD, the margin asked for, then the game's reset. Its waits for the vblank loop on
; 7 cycles (LDA $2002 4, BPL 3); this path takes 14 cycles more (LDA 2, STA 4, 4 NOP 8): every
; wait ends on the game's own cycle, and the game runs as without the hack from there.
wide_boot:
    SEI
    INC     $FFE1
    CLD
    LDA     #MAX_MARGIN
    STA     WIDE_REQ
    NOP
    NOP
    NOP
    NOP
    JMP     RESET_GO

; ---------------------------------------------------------------------------- ;
; A sprite build's start ($C21E, in place of LDX $97 / CPX #$04): the frame's settings, the
; second page emptied; then the game's LDX / CPX (its BNE follows).
wide_build:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     :+
    LDA     #MAX_MARGIN
:   AND     #$F8
    STA     WV_M
    LDA     WIDE_OPTIONS
    AND     #OPT_ENEMIES
    BEQ     :+
    LDA     WV_M
:   STA     WV_MO
    BEQ     :+                          ; Darkwing's gas: the enemies' margin, unless 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     :+
@reach:
    LDA     WV_MO
:   STA     WV_MA
    LDA     WIDE_OPTIONS
    AND     #OPT_FREEZE
    STA     WV_FRZ
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    STA     WV_TINT_ON
    LDA     WIDE_OPTIONS_HI
    AND     #OPTH_RESERVE
    STA     WV_RES
    LDA     WIDE_OPTIONS_HI
    AND     #OPTH_SLOTLESS
    STA     WV_SLOTLESS
    LDA     #$06                        ; sprites free of the extents, second sprite page
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS
    AND     #OPT_NO_SLOWDOWN
    BEQ     :+
    LDA     #NO_SLOWDOWN_LINES
    BNE     @overclock
:   LDA     #OVERCLOCK_LINES            ; the hack's fixed work, then what the last build drew in the
    STA     WV_T0                       ; margins (1.75 lines a sprite of the second page) and the
    LDA     WV_P2                       ; enemies awake there (their routines)
    LDY     WV_P2FULL
    BEQ     :+
    LDA     #$FC
:   LSR     A
    LSR     A
    STA     WV_T1                       ; sprites
    LSR     A
    CLC
    ADC     WV_T1
    STA     WV_T1
    LSR     A
    LSR     A
    CLC
    ADC     WV_T1
    CLC
    ADC     WV_T0
    STA     WV_T0
    LDY     WV_NOBJ
    BEQ     @draws
:   LDA     WV_T0
    CLC
    ADC     #OBJ_LINES
    BCS     @most
    STA     WV_T0
    DEY
    BNE     :-
@draws:
    LDY     WV_NDRAW
    BEQ     @lines
:   LDA     WV_T0
    CLC
    ADC     #DRAW_LINES
    BCS     @most
    STA     WV_T0
    DEY
    BNE     :-
@lines:
    LDA     WV_T0
.ifdef FIXL
    LDA     #FIXL
.endif
    CMP     #$FF
    BCC     @overclock
@most:
    LDA     #$FE
@overclock:
    STA     WV_OCL                      ; for the play loop's build (wide_pictures)
    LDA     WIDE_OPTIONS                ; the others (loads, scenes, menus): 0, or 255 with no_slowdown
    AND     #OPT_NO_SLOWDOWN
    BEQ     :+
    LDA     #NO_SLOWDOWN_LINES
:   STA     WIDE_OVERCLOCK
    LDA     #$00
    STA     WV_NOBJ
    STA     WV_NDRAW
    LDA     WV_CLEAN                    ; the first build: the whole page hidden (its RAM as it was)
    CMP     #CLEAN_MARK
    BEQ     :+
    LDA     #CLEAN_MARK
    STA     WV_CLEAN
    LDA     #$00
    STA     WV_P2
    LDA     #$01
    STA     WV_P2FULL
:   LDX     WV_P2                       ; the second page's sprites of the last build hidden
    BNE     :+
    LDA     WV_P2FULL                   ; all 64 when it was full (the offset wrapped to 0)
    BEQ     @empty
:   LDA     #$F8
:   DEX
    DEX
    DEX
    DEX
    STA     EXTRA_OAM,x
    BNE     :-
@empty:
    LDA     #$00
    STA     WV_P2
    STA     WV_P2FULL
    STA     WV_ALL2
    STA     WV_TFLAG
    LDX     OAM_NEXT
    CPX     #$04
    RTS

; ---------------------------------------------------------------------------- ;
; The screen x of object X (x - camera, 16-bit) into WV_SL/WV_SH.
wide_screen_x:
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    STA     WV_SL
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    RTS

; Whether the 16-bit screen x in WV_SL/WV_SH is within [-A, 256 + A): carry clear when it is.
wide_within:
    STA     WV_T2
    LDA     WV_SH
    BEQ     @in
    CMP     #$FF
    BEQ     @left
    CMP     #$01
    BNE     @out
    LDA     WV_SL                       ; 256 + low < 256 + A
    CMP     WV_T2
    RTS
@left:
    LDA     WV_SL                       ; -256 + low >= -A: low + A >= 256
    CLC
    ADC     WV_T2
    BCS     @in
@out:
    SEC
    RTS
@in:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The object draw's place test (bank 5 $8042, bank 4 $9842, in place of LDA $0500,X / SBC $FD;
; the game's BNE $8096 follows, the carry of its x's low subtraction still in): the high byte of
; the object's screen x. On the screen, the game's path (Z set). Off it, the original's path
; for Darkwing, the gauges, his gas kept to 4:3 and with no margin (Z clear, the carry the
; subtraction's). Else the object lives within 16 pixels past the wide view: in the margins it
; is drawn (its sprites on the second page), not shown for the game's collisions; past that band
; it is removed, as the game removes one 16 pixels past the screen.
wide_place5:
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    BNE     :+
    RTS
:   LDA     #$00
    BEQ     wide_place_off
wide_place4:
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    BNE     :+
    RTS
:   LDA     #$01
wide_place_off:
    STA     WV_T1                       ; 0 bank 5's draw, 1 bank 4's
    PHP                                 ; the carry, for the original's path
    CPX     #$02
    BCS     :+                          ; Darkwing (0) and the gauges (1)
    JMP     @original
:
    LDA     WV_MA
    CPX     #FIRST_ENEMY
    BCC     :+                          ; his gas (2-4)
    LDA     WV_MO
:   CMP     #$00
    BNE     :+
    JMP     @original
:   STA     WV_MS
    LDA     OBJ_SX,x                    ; the game's low byte of the screen x
    STA     WV_SL
    LDA     WV_MS                       ; within the band, 16 past the margin?
    CLC
    ADC     #$10
    BCC     :+
    LDA     #$FF
:   JSR     wide_within
    BCC     :+
    JMP     @remove
:   PLP
    LDA     OBJ_YLO,x                   ; the game's screen y (its $8049-$805C)
    SEC
    SBC     CAM_YLO
    BCS     :+
    SBC     #$0F
    CLC
:   STA     OBJ_SY,x
    LDA     OBJ_YHI,x
    SBC     CAM_YHI
    BEQ     :+                          ; above or below the screen: removed, as the game does
    JMP     @remove_y
:
    LDA     OBJ_FLAGS,x                 ; not shown for the game's collisions
    AND     #$7F
    STA     OBJ_FLAGS,x
    LDA     WV_SLEEP,x                  ; awake: its routine runs (the overclock pays for it)
    BNE     :+
    INC     WV_NOBJ
:
    LDA     WV_M                        ; drawn when in the margins shown
    JSR     wide_within
    BCS     @done
    JSR     wide_intro                  ; not during the stage's intro (its sprite tiles)
    BEQ     @done
    LDA     OBJ_ANIM,x
    BEQ     @done
    STX     WV_X
    LDA     #$01
    STA     WV_ALL2
    LDA     #$00
    STA     WV_TFLAG
    LDA     WV_SLEEP,x                  ; asleep: still, in grey with the tint
    BEQ     @draw
    LDA     WV_TINT_ON
    BEQ     :+
    LDA     #$01
    STA     WV_TFLAG
:   LDA     OBJ_FRAME,x
    STA     WV_SAVE0
    LDA     OBJ_TIMER,x
    STA     WV_SAVE1
@draw:
    INC     WV_NDRAW
    LDA     OBJ_FLAGS,x                 ; shown for the draw alone
    ORA     #$80
    STA     OBJ_FLAGS,x
    LDA     WV_T1
    BNE     :+
    JSR     DRAW5
    JMP     :++
:   JSR     DRAW4
:   LDX     WV_X
    LDA     OBJ_FLAGS,x
    AND     #$7F
    STA     OBJ_FLAGS,x
    LDA     WV_SLEEP,x
    BEQ     :+
    LDA     WV_SAVE0
    STA     OBJ_FRAME,x
    LDA     WV_SAVE1
    STA     OBJ_TIMER,x
:   LDA     #$00
    STA     WV_ALL2
    STA     WV_TFLAG
@done:
    PLA                                 ; out of the game's object draw ($802F / $982F)
    PLA
    RTS
@original:
    PLP
    LDA     WV_SH                       ; Z clear, the carry the subtraction's
    RTS
@remove:
    PLP
@remove_y:
    LDA     #$00                        ; the game's removal ($807A)
    STA     OBJ_ACTIVE,x
    STA     $04C0,x
    STA     OBJ_HITBOX,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    PLA
    PLA
    RTS

; ---------------------------------------------------------------------------- ;
; The sprite loop of one object (bank 5 $81AB, bank 4 $999C, in place of LDX $97 / BEQ: the page
; full). Y the index in the tile list ($02) and the offsets ($05), $04 the sprites less one, $12
; the object's y, $13 (and WV_SH) its screen x, $10 its flip, $11 its priority.
; An object on the screen: the game's loop itself ($81AF-$81F6, the same instructions and cycles
; for every sprite it places), and a sprite it hides past the screen's edge (its slot not taken,
; its y $F8) is copied to the second page when it falls in a margin, the high byte of its x 1 or
; $FF: only for an object of the world ($0400 bit 4; the gauges are placed on the screen).
wide_sprites:
    LDA     WV_ALL2
    BEQ     :+
    JMP     wide_sprites_all2
:   LDX     DRAW_SLOT
    LDA     OBJ_FLAGS,x
    AND     #$10
    BEQ     :+
    LDA     WV_M
:   STA     WV_MV                       ; the margin its sprites may go to (0: none)
    LDX     OAM_NEXT
    BEQ     @rts
@sprite:
    INY
    LDA     ($02),y                     ; tile
    STA     OAM+1,x
    LDA     $12                         ; y
    CLC
    ADC     ($05),y
    STA     OAM,x
    LDA     ($05),y
    BMI     @up
    BCC     @y_ok
    BCS     @hide_y
@up:
    BCC     @hide_y
@y_ok:
    INY
    LDA     ($02),y                     ; attributes
    EOR     $10
    ORA     $11
    STA     OAM+2,x
    LDA     $13                         ; x
    CLC
    ADC     ($05),y
    STA     OAM+3,x
    LDA     ($05),y
    BMI     @left
    BCC     @on
    BCS     @right_off
@left:
    BCC     @left_off
@on:
    INX
    INX
    INX
    INX
    STX     OAM_NEXT
    BEQ     @rts
@next:
    DEC     $04
    BPL     @sprite
@rts:
    RTS
@hide_y:
    INY
@hide:
    LDA     #$F8
    STA     OAM,x
    BNE     @next
@right_off:                             ; x 256 and up: below 256 + M?
    LDA     WV_MV
    BEQ     @hide
    LDA     OAM+3,x
    CMP     WV_MV
    BCS     @hide
    LDA     #$01
    BNE     @copy
@left_off:                              ; x below 0: -256 + low >= -M?
    LDA     WV_MV
    BEQ     @hide
    LDA     OAM+3,x
    CLC
    ADC     WV_MV
    BCC     @hide
    LDA     #$FF
@copy:                                  ; to the second page, then hidden here as the game does
    STA     WV_T0
    LDA     WV_P2FULL
    BNE     @hide
    STX     WV_X
    LDA     OAM,x
    STA     WV_SPY
    LDA     OAM+1,x
    STA     WV_T1
    LDA     OAM+2,x
    STA     WV_T2
    LDA     OAM+3,x
    LDX     WV_P2
    STA     EXTRA_OAM+3,x
    LDA     WV_SPY
    STA     EXTRA_OAM,x
    LDA     WV_T1
    STA     EXTRA_OAM+1,x
    LDA     WV_T2
    STA     EXTRA_OAM+2,x
    LDA     WV_T0
    STA     EXTRA_SPRHI,x
    LDA     WV_TFLAG
    STA     EXTRA_SPRHI+1,x
    INX
    INX
    INX
    INX
    STX     WV_P2
    BNE     :+
    INC     WV_P2FULL
:   LDX     WV_X
    JMP     @hide

; Every sprite of an object placed in a margin (or a picture of the reserve) on the second page,
; the x in 16 bits from WV_SH:$13, shown within the margins (the console's page untouched).
wide_sprites_all2:
@loop:
    INY
    LDA     ($02),y                     ; tile
    STA     WV_T1
    LDA     $12                         ; y
    CLC
    ADC     ($05),y
    STA     WV_SPY
    LDA     ($05),y
    BMI     @up
    BCC     @y_ok
    BCS     @hide_y
@up:
    BCS     @y_ok
@hide_y:
    INY
    JMP     @more
@y_ok:
    INY
    LDA     ($02),y                     ; attributes
    EOR     $10
    ORA     $11
    STA     WV_T2
    LDA     ($05),y                     ; x = S + signed offset, 16-bit
    STA     WV_T0
    LDA     $13
    CLC
    ADC     WV_T0
    STA     WV_SL
    LDA     WV_T0
    BMI     @neg
    LDA     WV_SH
    ADC     #$00
    JMP     @high
@neg:
    LDA     WV_SH
    ADC     #$FF
@high:
    STA     WV_T0                       ; the high byte
    BEQ     @put                        ; on the screen: high 0
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @more
    LDA     WV_SL                       ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    BCC     @more
    BCS     @put
@right:
    LDA     WV_SL                       ; 256 <= x < 256 + M?
    CMP     WV_M
    BCS     @more
@put:
    LDA     WV_P2FULL
    BNE     @more
    LDX     WV_P2
    LDA     WV_SPY
    STA     EXTRA_OAM,x
    LDA     WV_T1
    STA     EXTRA_OAM+1,x
    LDA     WV_T2
    STA     EXTRA_OAM+2,x
    LDA     WV_SL
    STA     EXTRA_OAM+3,x
    LDA     WV_T0
    STA     EXTRA_SPRHI,x
    LDA     WV_TFLAG
    STA     EXTRA_SPRHI+1,x
    INX
    INX
    INX
    INX
    STX     WV_P2
    BNE     @more
    INC     WV_P2FULL
@more:
    DEC     $04
    BMI     @rts
    JMP     @loop
@rts:
    RTS
; ---------------------------------------------------------------------------- ;
; The play loop's sprite build (bank 5's draw $CAB8, bank 4's $CACE, in place of JSR $C21E): the
; build's start, then the reserve's asleep pictures (on the second page).
wide_play_build5:
    JSR     HIDE_REST
    LDA     #$00
    BEQ     wide_pictures
wide_play_build4:
    JSR     HIDE_REST
    LDA     #$01
wide_pictures:
    STA     WV_BANK
    LDA     WV_OCL                      ; the play's own frames: their lines (other builds: none)
    STA     WIDE_OVERCLOCK
    LDA     WV_MO
    BEQ     @rts
    JSR     wide_intro
    BEQ     @rts
    LDY     #RECORDS - 1
@record:
    LDA     WV_RF,y
    CMP     #$02
    BNE     @next
.ifndef NOPIC
    STY     WV_Y
    JSR     wide_picture
    LDY     WV_Y
.endif
@next:
    DEY
    BPL     @record
@rts:
    RTS

; Z set during a stage's intro (Darkwing's state 9, or $12 after a death, $D517: the sprite tiles
; are the intro's until it ends, $D560): nothing of the margins drawn then.
wide_intro:
    LDA     STATE
    CMP     #$09
    BEQ     :+
    CMP     #$12
:   RTS

; The picture of record Y (bank 5's tables with WV_BANK 0, bank 4's with 1): its first state's first
; frame, drawn as the game draws an object of the margins (every sprite on the second page).
wide_picture_out:
    RTS
wide_picture:
    LDA     WV_RXL,y                    ; screen x
    SEC
    SBC     CAM_LO
    STA     WV_SL
    LDA     WV_RXH,y
    SBC     CAM_HI
    STA     WV_SH
    LDA     WV_RY,y                     ; screen y, as the game's (lines 0-239 of a screen)
    SEC
    SBC     CAM_YLO
    BCS     :+
    SBC     #$0F
    CLC
:   STA     $12
    LDA     WV_RYH,y
    SBC     CAM_YHI
    BNE     wide_picture_out
    LDA     WV_M
    JSR     wide_within
    BCS     wide_picture_out
    LDA     WV_RA,y                     ; hidden (flags bit 3, as the draw's $8136)
    AND     #$08
    BNE     wide_picture_out
    LDA     WV_SL
    STA     $13
    LDA     WV_RA,y                     ; flip and priority
    AND     #$40
    STA     $10
    BEQ     :+
    LDA     #$01
:   STA     $11
    LDA     WV_RA,y
    AND     #$20
    STA     WV_T2
    LDA     WV_RS,y
    TAX
    LDA     WV_BANK
    BNE     @bank4
    LDA     STATE_LO5,x
    STA     $00
    LDA     STATE_HI5,x
    STA     $01
    LDY     #$02
    LDA     ($00),y                     ; the first frame
    BEQ     wide_picture_out
    TAX
    LDY     #$00
    LDA     ($00),y
    BMI     :+
    LDA     SPRITES_LO5,x
    STA     $02
    LDA     SPRITES_HI5,x
    STA     $03
    JMP     @sprites5
:   LDA     SPRITES2_LO5,x
    STA     $02
    LDA     SPRITES2_HI5,x
    STA     $03
@sprites5:
    JSR     @count
    LDA     OFFSETS_LO5,x
    SEC
    SBC     #$02
    STA     $05
    LDA     OFFSETS_HI5,x
    SBC     #$00
    STA     $06
    JMP     @draw
@bank4:
    LDA     STATE_LO4,x
    STA     $00
    LDA     STATE_HI4,x
    STA     $01
    LDY     #$02
    LDA     ($00),y
    BEQ     @rts
    TAX
    LDA     SPRITES_LO4,x
    STA     $02
    LDA     SPRITES_HI4,x
    STA     $03
    JSR     @count
    LDA     OFFSETS_LO4,x
    SEC
    SBC     #$02
    STA     $05
    LDA     OFFSETS_HI4,x
    SBC     #$00
    STA     $06
@draw:
    LDA     WV_T2
    STA     $11
    LDA     #$01
    STA     WV_ALL2
    LDA     #$00
    STA     WV_TFLAG
    LDA     WV_TINT_ON
    BEQ     :+
    LDA     #$01
    STA     WV_TFLAG
:   LDY     #$01
    JSR     wide_sprites
    LDA     #$00
    STA     WV_ALL2
    STA     WV_TFLAG
@rts:
    RTS
@count:                                 ; $04 the sprites less one, X the offsets' list
    LDY     #$00
    LDA     ($02),y
    STA     $04
    INY
    LDA     ($02),y
    CLC
    ADC     $11
    TAX
    RTS

; ---------------------------------------------------------------------------- ;
; The stage list.

; The window of the list's scan (in the play loop, $CA6B and $DEA1, in place of JSR $8090; bank 4
; mapped): the camera's screen, M wider each side within the section the camera can scroll
; through (the grid's screens joined to the camera's, bit 6 of their flags), then the game's
; scan, then the reserve's records tried again.
wide_scan:
    JSR     wide_window
    JSR     SCAN
    LDA     WV_MO
    BEQ     @rts
    JSR     wide_retry
@rts:
    RTS

; The stage's (or a room's) list started ($DE9E, in place of JSR $8040): the records and the
; asleep marks dropped, the game's first entry at the camera, then at the wide window's left.
wide_scan_start:
    LDA     #$00
    LDX     #RECORDS - 1
:   STA     WV_RF,x
    DEX
    BPL     :-
    LDX     #$0F
:   STA     WV_SLEEP,x
    DEX
    BPL     :-
    JSR     wide_window
    JSR     SCAN_START
    LDA     WV_MO
    BEQ     @rts
    LDY     $70                         ; back while the entries before are within the window's
@back:                                  ; left part, on the camera's screen row
    TYA
    BEQ     @set
    DEY
    LDA     (LIST_YHI),y
    CMP     CAM_YHI
    BNE     @stop
    LDA     (LIST_XLO),y
    SEC
    SBC     WV_WLL
    LDA     (LIST_XHI),y
    SBC     WV_WLH
    BCS     @back
@stop:
    INY
@set:
    STY     $70
    STY     $71
@rts:
    RTS

; The window: [WL, WR] = [camera - MO, camera + 255 + MO] within the section.
wide_window:
    LDA     CAM_LO                      ; WL = camera - MO
    SEC
    SBC     WV_MO
    STA     WV_WLL
    LDA     CAM_HI
    SBC     #$00
    STA     WV_WLH
    BCC     @left_first                 ; before the stage's first pixel
    LDA     CAM_HI                      ; the camera's screen joined to the one on its left?
    BEQ     @left_first
    LDY     GRID_INDEX
    LDA     (FLAGS),y
    AND     #$40
    BEQ     @left_first
    DEY
    LDA     (SCREENS),y
    BNE     @right
@left_first:
    LDA     WV_WLH                      ; the section starts at the camera's screen
    CMP     CAM_HI
    BEQ     @right
    LDA     #$00
    STA     WV_WLL
    LDA     CAM_HI
    STA     WV_WLH
@right:
    LDA     CAM_LO                      ; WR = camera + 255 + MO
    CLC
    ADC     #$FF
    STA     WV_WRL
    LDA     CAM_HI
    ADC     #$00
    STA     WV_WRH
    LDA     WV_WRL
    CLC
    ADC     WV_MO
    STA     WV_WRL
    LDA     WV_WRH
    ADC     #$00
    STA     WV_WRH
    LDA     CAM_HI                      ; the screens joined on the right: the section's end
    STA     WV_T0
    LDY     GRID_INDEX
@join:
    LDA     WV_T0
    CMP     WV_WRH
    BCS     @rts                        ; the window ends within the screens joined
    CMP     GRID_LAST
    BCS     @cut
    INY
    LDA     (FLAGS),y
    AND     #$40
    BEQ     @cut
    LDA     (SCREENS),y
    BEQ     @cut
    INC     WV_T0
    BNE     @join
@cut:
    LDA     #$FF                        ; the last pixel of screen T0
    STA     WV_WRL
    LDA     WV_T0
    STA     WV_WRH
@rts:
    RTS

; An entry's x in the scan's window (bank 4 $80DE, in place of SEC / SBC $FC / LDA ($74),Y /
; STA $01 / SBC $FD; then on to its BNE $80FB; A and $00 the x's low byte, Y the entry): Z set
; when on the camera's screen (the original), or with a margin within the wide window. $01 the
; x's high byte (the spawn's).
wide_spawn_x:
    LDA     (LIST_XHI),y
    STA     $01
    LDA     $00
    SEC
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @rts                        ; the camera's screen
    LDA     WV_MO
    BEQ     @no
    LDA     $00                         ; x - WL >= 0
    SEC
    SBC     WV_WLL
    LDA     $01
    SBC     WV_WLH
    BCC     @no
    LDA     WV_WRL                      ; WR - x >= 0
    SEC
    SBC     $00
    LDA     WV_WRH
    SBC     $01
    BCC     @no
    LDA     #$00
@rts:
    RTS
@no:
    LDA     #$01
    RTS

; The spawn's free slot (bank 4 $8126, in place of its search of slots 15 to 5; Y the entry, $00-$03
; its place): on the camera's screen the original's search; in a margin, with the reserve two
; enemy slots stay free, asleep pictures (slotless) take none, and a spawn that cannot be made
; waits in a record, tried again each frame until the original's place.
wide_slot:
    LDA     #$00
    STA     WV_FREE
    LDX     #$FF
    STX     WV_X
    LDX     #$0F
@count:
    LDA     OBJ_ACTIVE,x
    BMI     :+
    INC     WV_FREE
    LDA     WV_X                        ; the first free slot from 15 down, as the game
    BPL     :+
    STX     WV_X
:   DEX
    CPX     #$04
    BNE     @count
    LDA     $00                         ; on the camera's screen?
    SEC
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @original
    LDA     WV_MO
    BEQ     @original
.ifdef WAITALL                          ; the test build: every margin spawn waits
    JMP     @wait
.endif
    LDA     WV_FRZ                      ; a margin's: an asleep picture
    BEQ     :+
    LDA     WV_SLOTLESS
    BEQ     :+
    LDA     #$02
    JSR     wide_record
    JMP     SPAWN_NONE
:   LDA     WV_RES                      ; the reserve: two slots kept free
    BEQ     :+
    LDA     WV_FREE
    CMP     #RESERVE_KEEP + 1
    BCC     @wait
:   LDX     WV_X
    BMI     @wait
    JSR     wide_unrecord
    LDX     WV_X
    JMP     SPAWN_SLOT
@wait:
    LDA     #$01
    JSR     wide_record
    JMP     SPAWN_NONE
@original:
    JSR     wide_unrecord               ; its last try at the original's place
    LDX     WV_X
    BMI     :+
    JMP     SPAWN_SLOT
:   JMP     SPAWN_NONE

; Record entry Y in the reserve as A (1 waiting, 2 picture), its place from $00-$03, its first
; state and flags from its kind (bank 4's table); a full reserve keeps its records (the entry
; waits for the game's scan to come back to it, as the original's when no slot is free).
wide_record:
    STA     WV_T0
    STY     WV_Y
    LDX     #RECORDS - 1
:   LDA     WV_RF,x                     ; already there
    BEQ     :+
    TYA
    CMP     WV_RE,x
    BEQ     @set
:   DEX
    BPL     :--
    LDX     #RECORDS - 1
:   LDA     WV_RF,x                     ; a free record
    BEQ     @set
    DEX
    BPL     :-
    LDY     WV_Y
    RTS
@set:
    LDA     WV_T0
    STA     WV_RF,x
    TYA
    STA     WV_RE,x
    LDA     $00
    STA     WV_RXL,x
    LDA     $01
    STA     WV_RXH,x
    LDA     $02
    STA     WV_RY,x
    LDA     $03
    STA     WV_RYH,x
    LDA     #<KIND_TABLE                ; the kind's flags and first state, read as the spawn
    STA     $04                         ; reads them ($8153-$8183): ($04) = $8AB3, its high
    LDA     (LIST_KIND),y               ; byte plus the kind's bit 6, Y = 4 x the kind
    ASL     A
    ASL     A
    TAY
    LDA     #>KIND_TABLE
    ADC     #$00
    STA     $05
    LDA     ($04),y
    STA     WV_RA,x
    INY
    INY
    LDA     ($04),y
    STA     WV_RS,x
    LDA     WV_RS,x                     ; facing Darkwing, as the spawn ($F7EE / $F808), but
    CMP     #$1C                        ; the states the spawn leaves as they are ($8194)
    BEQ     @face
    CMP     #$1D
    BEQ     @face
    CMP     #$1E
    BEQ     @face
    CMP     #$9B
    BEQ     @face
    CMP     #$56
    BEQ     @face
    CMP     #$22
    BCC     :+
    CMP     #$29
    BCC     @face
:   LDA     WV_RA,x
    AND     #$BF
    STA     WV_RA,x
    LDA     $00
    SEC
    SBC     OBJ_XLO
    LDA     $01
    SBC     OBJ_XHI
    BCS     :+
    LDA     WV_RA,x
    ORA     #$40
    STA     WV_RA,x
@face:
:   LDY     WV_Y
    RTS

; Entry Y out of the reserve.
wide_unrecord:
    LDX     #RECORDS - 1
:   LDA     WV_RF,x
    BEQ     :+
    TYA
    CMP     WV_RE,x
    BNE     :+
    LDA     #$00
    STA     WV_RF,x
:   DEX
    BPL     :--
    RTS

; The reserve's records tried again (after the scan, bank 4 mapped): a record whose entry left the
; window is dropped (the scan makes it again when it comes back); one on the camera's screen gets
; the original's try; one still in a margin is tried with the margin's rules.
wide_retry:
    LDA     #$00                        ; the free enemy slots, once
    STA     WV_FREE
    LDX     #$0F
:   LDA     OBJ_ACTIVE,x
    BMI     :+
    INC     WV_FREE
:   DEX
    CPX     #$04
    BNE     :--
    LDX     #RECORDS - 1
@record:
    LDA     WV_RF,x
    BEQ     @next
    LDA     WV_RXL,x                    ; on the camera's screen: the original's try
    SEC
    SBC     CAM_LO
    LDA     WV_RXH,x
    SBC     CAM_HI
    BEQ     @try
    LDA     WV_RXL,x                    ; out of the window: dropped (the scan makes it again)
    SEC
    SBC     WV_WLL
    LDA     WV_RXH,x
    SBC     WV_WLH
    BCC     @drop
    LDA     WV_WRL
    SEC
    SBC     WV_RXL,x
    LDA     WV_WRH
    SBC     WV_RXH,x
    BCC     @drop
    LDA     WV_RF,x                     ; a picture stays one while asleep pictures are on
    CMP     #$02
    BNE     @waiting
    LDA     WV_FRZ
    BEQ     @try
    LDA     WV_SLOTLESS
    BEQ     @try
    BNE     @next
@waiting:
    LDA     WV_RES                      ; waiting for a slot: none to give yet
    BEQ     :+
    LDA     WV_FREE
    CMP     #RESERVE_KEEP + 1
    BCC     @next
:   LDA     WV_FREE
    BEQ     @next
@try:
    STX     WV_T2
    LDA     #$00                        ; tried afresh: out of the reserve unless it waits again
    STA     WV_RF,x
    LDY     WV_RE,x
    JSR     ENTRY_TEST
    BNE     :+
    JSR     SPAWN
:   LDX     WV_T2
    JMP     @next
@drop:
    LDA     #$00
    STA     WV_RF,x
@next:
    DEX
    BPL     @record
    RTS

; The end of a list spawn (bank 4 $818C, in place of LDA #$80 / STA $04D0,X; X the slot, Y kept):
; made in a margin with margin_freeze, it sleeps.
wide_spawned:
    LDA     #$80
    STA     OBJ_ACTIVE,x
    LDA     #$00
    STA     WV_SLEEP,x
    LDA     WV_FRZ
    BEQ     @rts
    LDA     WV_MO
    BEQ     @rts
    LDA     $00                         ; its x on the camera's screen: awake
    SEC
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @rts
    LDA     OBJ_ENTRY,x
    STA     WV_DORM,x
    LDA     #$01
    STA     WV_SLEEP,x
@rts:
    RTS

; The objects' loops (bank 6 $8008, bank 1 $8808, in place of LDA $04D0,X; then BPL: next slot):
; an asleep enemy is passed over while in a margin; on the screen, or hit, it wakes.
wide_think:
    LDA     WV_SLEEP,x
    BEQ     @run
    LDA     WV_DORM,x                   ; another object took the slot since
    CMP     OBJ_ENTRY,x
    BNE     @wake
    LDA     OBJ_FLASH,x                 ; hit
    BNE     @wake
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    BEQ     @wake
    LDA     #$00
    RTS
@wake:
    LDA     #$00
    STA     WV_SLEEP,x
@run:
    LDA     OBJ_ACTIVE,x
    RTS

; ---------------------------------------------------------------------------- ;
; Darkwing's gas against an enemy ($FAAE). His shot Y, shown ($FAB9, in place of LDA $0400,Y;
; then BPL: no): with his gas reaching the margins, one in the wide view counts as shown.
wide_shot_shown:
    LDA     OBJ_FLAGS,y
    BMI     @rts
    LDA     WV_MA
    BEQ     @off
    STX     WV_X
    TYA
    TAX
    JSR     wide_screen_x
    LDX     WV_X
    LDA     WV_M
    JSR     wide_within
    BCS     @off
    LDA     OBJ_FLAGS,y
    ORA     #$80
    RTS
@off:
    LDA     OBJ_FLAGS,y
@rts:
    RTS

; The enemy X, shown ($FADF, in place of LDA $0400,X; then BPL: no, and its AND #$04).
wide_target_shown:
    LDA     OBJ_FLAGS,x
    BMI     @rts
    LDA     WV_MA
    BEQ     @off
    JSR     wide_screen_x
    LDA     WV_M
    JSR     wide_within
    BCS     @off
    LDA     OBJ_FLAGS,x
    ORA     #$80
    RTS
@off:
    LDA     OBJ_FLAGS,x
@rts:
    RTS

; Their distance across ($FB0F, in place of the game's 8-bit |$01:$00 - x|; then on to its compare
; $FB22): with his gas reaching the margins, $FF past 255 pixels.
wide_hit_dx:
    LDA     $00
    SEC
    SBC     OBJ_XLO,x
    STA     WV_T0
    LDA     $01
    SBC     OBJ_XHI,x
    BCC     @neg
    BEQ     @pos
    LDA     WV_MA
    BEQ     @pos
    LDA     #$FF
    RTS
@pos:
    LDA     WV_T0
    RTS
@neg:
    CMP     #$FF
    BEQ     :+
    LDA     WV_MA
    BEQ     :+
    LDA     #$FF
    RTS
:   LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
    RTS

; The distance across between Darkwing and object X ($F928, its whole routine; and the aim's
; $F95C): |Darkwing's x - its x| and the carry set when Darkwing is right of it (or level), as the
; game's; with an enemies' margin, $FF past 255 pixels (the game's 8-bit result took the low byte).
wide_dx:
    LDA     OBJ_XLO
    SEC
    SBC     OBJ_XLO,x
    STA     WV_T0
    LDA     OBJ_XHI
    SBC     OBJ_XHI,x
    BCC     @neg
    BEQ     @pos
    LDA     WV_MO
    BEQ     @pos
    LDA     #$FF
    SEC
    RTS
@pos:
    LDA     WV_T0
    SEC
    RTS
@neg:
    CMP     #$FF
    BEQ     :+
    LDA     WV_MO
    BEQ     :+
    LDA     #$FF
    CLC
    RTS
:   LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The walkers' edges (bank 6), in place of LDA $04F0,X / SEC / SBC $FC / CMP #n: the carry the
; game's compare gives, its 8-bit screen x; with an enemies' margin, the same edge of the wide
; view on the 16-bit screen x, never wrapped. Walking right (then BCC: walks on; else removed):
; removed past 256 + M - k. Walking left (then BCS: walks on): removed below k - M.
wide_edge_r4:
    LDA     #$04
    BNE     wide_edge_right
wide_edge_r12:
    LDA     #$0C
wide_edge_right:
    STA     WV_T1
    JSR     wide_edge_margin
    BNE     :+
    LDA     #$00                        ; the game's compare: CMP #256 - k
    SEC
    SBC     WV_T1
    STA     WV_T1
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    CMP     WV_T1
    RTS
:   JSR     wide_screen_x               ; S - (256 + M - k) >= 0: removed
    LDA     WV_MS
    SEC
    SBC     WV_T1
    STA     WV_T1                       ; 256 + M - k, 16-bit
    LDA     #$01
    SBC     #$00
    STA     WV_T2
    LDA     WV_SL
    SEC
    SBC     WV_T1
    LDA     WV_SH
    SBC     WV_T2
    BVC     :+
    EOR     #$80
:   BMI     @walk
    SEC
    RTS
@walk:
    CLC
    RTS

wide_edge_l8:
    LDA     #$08
    BNE     wide_edge_left
wide_edge_l16:
    LDA     #$10
wide_edge_left:
    STA     WV_T1
    JSR     wide_edge_margin
    BNE     :+
    LDA     OBJ_XLO,x                   ; the game's compare: CMP #k
    SEC
    SBC     CAM_LO
    CMP     WV_T1
    RTS
:   JSR     wide_screen_x               ; S - (k - M) >= 0: walks on
    LDA     WV_T1
    SEC
    SBC     WV_MS
    STA     WV_T1
    LDA     #$00
    SBC     #$00
    STA     WV_T2
    LDA     WV_SL
    SEC
    SBC     WV_T1
    LDA     WV_SH
    SBC     WV_T2
    BVC     :+
    EOR     #$80
:   BMI     @removed
    SEC
    RTS
@removed:
    CLC
    RTS

; The margin object X's edges take (into WV_MS, Z set for none): Darkwing and the gauges none,
; his gas the attacks' margin (0 when kept to 4:3), the enemies the enemies' margin.
wide_edge_margin:
    LDA     #$00
    CPX     #$02
    BCC     @set
    LDA     WV_MA
    CPX     #FIRST_ENEMY
    BCC     @set
    LDA     WV_MO
@set:
    STA     WV_MS
    CMP     #$00
    RTS

; ---------------------------------------------------------------------------- ;
; No slowdown (the component no_slowdown): the play loop's camera call ($CA59, in place of
; JSR $DA70): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA     #NO_SLOWDOWN_LINES
    STA     WIDE_OVERCLOCK
    JMP     CAMERA

; Smooth scrolling (the component smooth_scroll): the play loop's end of its frame ($CADB, in
; place of LDA #$00 / STA $9A, before its wait): the camera the next NMI writes to the PPU, x
; $FD:$FC and y $FB x 240 + $FA in world pixels; when the camera moved as far as Darkwing did, its
; fraction is his ($0470).
wide_smooth:
    LDA     CAM_LO
    STA     REPORT+1
    LDA     CAM_HI
    STA     REPORT+2
    LDA     CAM_LO
    SEC
    SBC     WV_CAMP
    BEQ     @still
    STA     WV_T0
    LDA     OBJ_XLO
    SEC
    SBC     WV_PXP
    CMP     WV_T0
    BNE     @still
    LDA     OBJ_SUBX
    JMP     :+
@still:
    LDA     #$00
:   STA     REPORT+3
    LDA     CAM_YHI                     ; y = 256 FB + FA - 16 FB (FB below 16: 16 FB a byte)
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    STA     WV_T0
    LDA     CAM_YLO
    SEC
    SBC     WV_T0
    STA     REPORT+4
    LDA     CAM_YHI
    SBC     #$00
    STA     REPORT+5
    LDA     #$07                        ; x, its fraction, y
    STA     REPORT
    LDA     CAM_LO
    STA     WV_CAMP
    LDA     OBJ_XLO
    STA     WV_PXP
    LDA     #$00
    STA     $9A
    RTS

; Level select (the component level_select): the pause's wait for Start (bank 4 $8FC4, in place of
; LDA $14 / AND #$10; then BEQ: still paused). Select pressed (held now, not at the last test)
; clears the stage the game's own way: Darkwing's state $11, which the boss's capture ends in
; (the scene, the stage counted, back to the map; the last stage, the ending), and the pause ends
; as with Start.
wide_level:
    LDA     $92                         ; a pause just begun (no test the frame before): Select
    SEC                                 ; held already counts as held before
    SBC     WV_SELF
    CMP     #$02
    BCC     :+
    LDA     PAD_HELD
    AND     #$20
    STA     WV_SELP
:   LDA     $92
    STA     WV_SELF
    LDA     WV_SELP                     ; held now and not at the last test
    EOR     #$FF
    AND     PAD_HELD
    AND     #$20
    PHA
    LDA     PAD_HELD
    AND     #$20
    STA     WV_SELP
    PLA
    BEQ     @start
    LDA     #$11                        ; the stage cleared, the pause ended
    STA     STATE
    LDA     #$10
    RTS
@start:
    LDA     PAD_NEW
    AND     #$10
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the Darkwing Duck (USA) widescreen hack pack.

Usage: python -I tools/build.py <Darkwing Duck (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed
at $C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/darkwingduck.rs), from the game's screen layouts.

Banks while the hooked code runs: the object draw in bank 5 ($8000) or its copy in bank 4
($9800, for some screens), the stage list's scan and spawn in bank 4 ($8040, $8090, $80DA,
$80FC), the objects' loops in bank 6 ($8000) and bank 1 ($8800), the pause in bank 4 ($8F00).
"""

NAME = 'Darkwing Duck (USA) widescreen'
SOURCE_CRC = 0x5DCE2EEA         # Darkwing Duck (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x5DCE2EEA: (NAME, 'ntsc', {}),
    # Europe (PAL): the same code at every place the hack uses (bank 1's boss code, the sound
    # banks and three PAL timings in the fixed bank differ).
    0x66F6A39E: ('Darkwing Duck (Europe) widescreen', 'pal', {}),
    # The Disney Afternoon Collection's build: only bank 2's title text differs.
    0xEDC7E8C6: ('Darkwing Duck (World) (The Disney Afternoon Collection) widescreen', 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 8

# The core, always applied: the reset vector only (the reset goes through the hack's code first:
# the margin asked for once, the reset's waits ending on the game's own cycle). No code of the
# hack runs in a frame but its components'.
HOOKS = [
    (0xFFFC, 'e0 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]

# The enemies in the margins, a component of its own (applied only with margin_enemies on; its
# code reads the bits of margin_freeze, margin_freeze_tint, darkwing_attacks_4_3, margin_reserve
# and margin_freeze_slotless).
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # Every sprite build's start (the hiding of the rest of the page, $C21E, LDX $97 / CPX #$04):
    # the frame's settings, the second sprite page emptied.
    (0xC21E, 'a6 97 e0 04', lambda s: jsr(s['wide_build']) + bytes([NOP])),
    # The play loop's two sprite builds (JSR $C21E before the object draw of bank 5 or bank 4):
    # the build, then the asleep pictures of the reserve.
    (0xCAB8, '20 1e c2', lambda s: jsr(s['wide_play_build5'])),
    (0xCACE, '20 1e c2', lambda s: jsr(s['wide_play_build4'])),
    # The object draw (bank 5 and its copy in bank 4): the place test (the x's high byte against
    # the camera's screen, LDA $0500,X / SBC $FD), then the sprite loop of an object.
    ((5, 0x8042), 'bd 00 05 e5 fd', lambda s: jsr(s['wide_place5']) + bytes([NOP, NOP])),
    ((4, 0x9842), 'bd 00 05 e5 fd', lambda s: jsr(s['wide_place4']) + bytes([NOP, NOP])),
    ((5, 0x81AB), 'a6 97 f0 40', lambda s: jmp(s['wide_sprites']) + bytes([NOP])),
    ((4, 0x999C), 'a6 97 f0 40', lambda s: jmp(s['wide_sprites']) + bytes([NOP])),
    # The stage list (bank 4): the scan's x test of an entry (on the camera's screen: in the wide
    # view), its free-slot search, the spawn's end (asleep), the play loop's scan and the stage's
    # start of the list.
    ((4, 0x80DE), '38 e5 fc b1 74 85 01 e5 fd',
     lambda s: jsr(s['wide_spawn_x']) + jmp(0x80E7)),
    ((4, 0x8126), 'a2 0f bd d0 04 10 06 ca e0 04 d0 f6', lambda s: jmp(s['wide_slot'])),
    ((4, 0x818C), 'a9 80 9d d0 04', lambda s: jsr(s['wide_spawned']) + bytes([NOP, NOP])),
    (0xCA6B, '20 90 80', lambda s: jsr(s['wide_scan'])),
    (0xDE9E, '20 40 80', lambda s: jsr(s['wide_scan_start'])),
    (0xDEA1, '20 90 80', lambda s: jsr(s['wide_scan'])),
    # The objects' loops (bank 6, bank 1): an asleep enemy's routine skipped (LDA $04D0,X; its
    # BPL kept).
    ((6, 0x8008), 'bd d0 04', lambda s: jsr(s['wide_think'])),
    ((1, 0x8808), 'bd d0 04', lambda s: jsr(s['wide_think'])),
    # Darkwing's gas against an enemy ($FAAE: both shown; $FB0F: their distance across), for the
    # attacks that reach the margins.
    (0xFAB9, 'b9 00 04', lambda s: jsr(s['wide_shot_shown'])),
    (0xFADF, 'bd 00 04', lambda s: jsr(s['wide_target_shown'])),
    (0xFB0F, 'a5 00 38 fd f0 04 48 a5 01 fd 00 05 68 b0 04 49 ff 69 01',
     lambda s: jsr(s['wide_hit_dx']) + jmp(0xFB22)),
    # The distance across between Darkwing and an object ($F928, and in the aim $F95C): 16 bits.
    (0xF928, 'ad f0 04 38', lambda s: jmp(s['wide_dx']) + bytes([NOP])),
    (0xF95C, 'ad f0 04 38 fd f0 04 48 ad 00 05 fd 00 05 68 b0 06',
     lambda s: jsr(s['wide_dx']) + bytes([0xB0, 0x02, 0xC8, 0xC8]) + jmp(0xF973)),
    # The walkers' edge of the screen (bank 6, two kinds, each way): the wide view's.
    ((6, 0x832D), 'bd f0 04 38 e5 fc c9 fc', lambda s: jsr(s['wide_edge_r4'])),
    ((6, 0x8352), 'bd f0 04 38 e5 fc c9 08', lambda s: jsr(s['wide_edge_l8'])),
    ((6, 0x8486), 'bd f0 04 38 e5 fc c9 f4', lambda s: jsr(s['wide_edge_r12'])),
    ((6, 0x84AB), 'bd f0 04 38 e5 fc c9 10', lambda s: jsr(s['wide_edge_l16'])),
])
# The game's code the hack relies on: (place, length): the reset and its waits, the routines the
# hooks go on to or return into.
CHECKS = [(0xFFE0, 0x08), (0xFE00, 0x1B), (0xC229, 0x0C), ((5, 0x8047), 0x10),
          ((4, 0x9847), 0x10), ((5, 0x80DB), 0x18), ((4, 0x98DB), 0x18), ((5, 0x81AF), 0x48),
          ((4, 0x99A0), 0x48), ((4, 0x80DA), 0x04), ((4, 0x80E7), 0x15), ((4, 0x80FC), 0x2A),
          ((4, 0x8132), 0x0A), ((4, 0x8040), 0x40), ((4, 0x8090), 0x4A), ((6, 0x800B), 0x1C),
          ((1, 0x880B), 0x1C), (0xFB22, 0x17), (0xF973, 0x0F), ((6, 0x8335), 0x0A),
          ((6, 0x835A), 0x0C), ((6, 0x848E), 0x0A), ((6, 0x84B3), 0x0C)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the play loop's call of the camera ($CA59, JSR $DA70): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xCA59, '20 70 da', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's end of its frame (LDA #$00 / STA $9A, before its wait).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xCADB, 'a9 00 85 9a', lambda s: jsr(s['wide_smooth']) + bytes([NOP])),
    ]),
    # Invincible, one byte: the player's hurt routine $F9C2 (the one way to lose a heart: an
    # enemy's touch, its shots, the hurting tiles; every caller goes through it) returns at once.
    # A fall off the bottom of the screen still kills.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        (0xF9C2, 'a5 7c', '60 7c'),
    ]),
    # Level select: the pause's wait for Start (bank 4 $8FC4): Select clears the stage the game's
    # own way (src/wide.s wide_level).
    ('level_select', 'Level select (pause, then Select: stage cleared)',
     'Choix du niveau (pause, puis Select : niveau terminé)', [
         ((4, 0x8FC4), 'a5 14 29 10', lambda s: jsr(s['wide_level']) + bytes([NOP])),
     ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, the last one fixed at $C000: a hook's place is a CPU address there,
# or (bank, address) in a switchable bank).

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
    # original, which makes those entries again when they reach its screen.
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
