# Gremlins 2: The New Batch (USA, Europe): the widescreen hack

This document describes completely the modification of *Gremlins 2: The New Batch* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `gremlins2wide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte). Its recursive disassembler leaves much of the code as data: the parts used here
(the main loop, the object loop, the stage list, the shots, the rows' and columns' drawer) were
read from the ROM's bytes with a plain 6502 listing, at the addresses this document gives. Its
`HANDOFF.md` is wrong in places, corrected here: the pad's bits are the console's order (A `$80`,
B `$40`, Select `$20`, Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01`), Gizmo is not
an object slot (the camera is his place), the main loop is in the fixed bank.

**Builds**: USA, Europe and the Europe beta are done; the USA beta and the Japanese original are
not done yet (section 4).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Gremlins 2: The New Batch (USA)*, MMC3, 128 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `0ED96F42` (Europe `2B20B022`, Europe beta `8BDD3D93`) |
| Packs | `gremlins2-widescreen.zxpk` (NTSC), `gremlins2-europe-widescreen.zxpk` (PAL, also the beta's) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 0 and 10; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0, the last two 8 KiB banks fixed; `$E6`/`$E7` keep MMC3 registers 6 and 7
  (the bank at `$8000` and at `$A000`, the bank's number modulo 16). The nametables are mirrored
  horizontally (`$CE` = 1): 32 columns across, the two nametables one above the other.
- The reset (`$E3C6`) goes to `$C7B1`; the main loop runs `$C811`-`$C83F`, once a frame: `$C879`
  (the game's states `$CD`), `$C842` (the pause), `$C938`, `$C920` (`$EF` = 0, the sprite page's
  next place), `$C657` (bank 10 `$8000`: the camera, the object loop `$E0AF` through `$C702`),
  `$C6EF` (bank 0 `$9915`: the stage list), `$C67D` (bank 10 `$9D6C`: Gizmo's shots against the
  enemies), `$C6DC` (bank 2 `$9A1E`: the rows and columns drawn), `$C108` (the page's rest
  hidden), then the wait `$C2FB`: `$C303`-`$C308`, `JSR $C1C7 / LDA $F0 / BMI` (the random number
  `$9E`/`$9F` stirred while waiting). The NMI (`$E2DD`) does the sprites' DMA from `$0200`, the
  VRAM queue, the scroll (`$FD`, `$FC`) and the sound only when the frame is finished (`$F0` bit 7).
- **Gizmo** is the camera: `$C0:$C1:$C2` across (screen, pixel, fraction), `$C3:$C4:$C5` down
  (screens of 240 pixels); the pad moves it (bank 10 `$80CA`). The render camera that the screen
  follows is `$C6:$C7:$C8` and `$C9:$CA:$CB`; the NMI writes `$FD` and `$FC`. His hearts are `$AD`,
  his lives `$057C`, his state `$A8` (bit 7 hit, bit 5 dying), his place on the screen `$F3`,`$F4`.
  The pad: new presses `$F5`, held `$F7`.
- **The map.** A screen is at `($ED)` + `screen_x x 16 + screen_y`; a screen's 8 x 8 blocks of
  32 x 32 pixels at `$A000 + row x 256 + (screen & $1F) x 8 + column` (+ `$800` from screen `$20`),
  in the stage's bank at `$A000`; a block's 16 x 16 quarters at `($B0)` (top left), `($B4)` (top
  right), `($B2)` (bottom left), `($B6)` (bottom right); a quarter's tiles at `($B8)`, `($BC)`,
  `($BA)`, `($BE)`; a block's attribute byte at `($EB)`. The collision read is `$C000`, the drawer
  bank 2 `$9A1E` (its screen helper `$9C9F`).
- **The objects.** 16 slots, those of the stage list 0 to 9 (`$9AC8`), the shots and children 8
  to 15 (`$E217`). An object's x is in the world on 16 bits (`$0300` high, `$0310` low), its y in
  screens of 240 (`$0320`, `$0330`). `$0370` is its list entry (`$FF` free, `$FE` a child),
  `$0380` its handler class (bank at `$E163`), `$0589`/`$058A` the slots in use. The object loop
  (`$E0AF`) calls each handler through `$C0F2` (`$E0F6`); a handler ends with `JMP $E0D9`. Each
  handler calls `$DC21`: the place on the screen (`$0450`, `$0460`, `$12`-`$15`), the object freed
  (`$DED0`) past a screen off any side, `$015A` bit 7 off the screen; it returns 0 when the
  object is to be drawn (x from -128 to 255, the same screen down), and the handler then draws it
  with the metasprite routine `$C1D4`, whose `$C24F`-`$C259` leave out a sprite past the edge (a
  9-bit test with `$15`).
- **The collisions.** Gizmo is touched (`$DCFB`) only by objects on the screen (`$14`/`$15`
  clear); his shots (`$0590`/`$059A` in the world, `$05B8`/`$05C2` on the screen, `$05CC` their
  state, removed as soon as they leave the screen at `$9CA5`) are tested at `$9D6C` against the
  enemies of `$015A` bit 7 clear, in 8-bit screen coordinates (`$9DC4`, `$9DD7`).
- **The stage list** (bank 0 `$9915`): its pointers for the stage `$F2` at `$9B5E` (`$9AA7` puts
  them in `$20`-`$2B`, its size in `$19`); its entries sorted across, each with a key across and
  down in 16-pixel units of 32-pixel columns. The camera's window is `[$11, $10]` across and
  `[$13, $12]` down (`$10` = `$11` + one screen); `$96`/`$97` are its first and last entries
  across, `$98`/`$99` down (set at a stage's start from tables, `$CE5E`). When the scroll crosses a
  32-pixel line (`$D4`), the entries of the column coming in at the left or right edge, or of the
  row at the top or bottom, are made by `$9AC8`: a free slot of 0 to 9, not if a slot already
  holds the entry nor if it is done (`$0100` + entry, set when it is killed).
- **The stage's end.** A boss's end sets `$CD` = `$82` (bank 12 `$81AA`, `$99CB`): the fade and the
  next stage (`$CA3E`).

## 3. The hack

| Option | Bit | Default | Label |
|---|---|---|---|
| `margin_enemies` | 0 | on | Enemies in the margins |
| `margin_freeze` | 5 | on | Enemies asleep in the margins |
| `margin_freeze_tint` | 6 | on | Asleep enemies in grey |
| `gizmo_attacks_4_3` | 7 | on | Gizmo's shots limited to 4:3 |
| `margin_reserve` | 9 | on | Extra room for the margins' enemies |
| `margin_freeze_slotless` | 10 | on | Asleep enemies take no slot (pictures until they wake) |
| `no_slowdown` | 2 | on | No slowdown |
| `smooth_scroll` | 3 | off | Smooth scrolling (from game RAM) |
| `invincible` | 1 | off | Invincible (hits and falls cost no heart) |
| `level_select` | 4 | off | Level select (Select in play: next stage) |

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/gremlins2.rs`): each margin column read from the map as
  the game reads it (screens, blocks, quarters, tiles, attributes, in the bank `$E7`). A row is
  kept only when 28 of its 32 visible columns are the stage's: the title, the menus, the map
  between stages and the cut scenes keep empty margins. The decoder fills any margin the host
  offers. The game keeps no map in RAM (its collisions read the same ROM tables, `$C000`), so the
  decoder has no RAM state to follow; tiles an object writes to the nametables itself (through the
  VRAM queue, `$C0A1` from banks 7 and 11) are the object's, not the map's, and show in the margins
  as the map has them.
- **The margin** is asked for once, at the reset: the reset vector (`$FFFC`) points to
  `wide_boot`, which does the game's `SEI` and `CLD`, asks for 248 and goes on to `$E3C8`, 21
  cycles later (three of the waits' polls of `$2002`). Nothing else is in the core: every per-frame
  hook is in its option's component, so with every option off the game runs its own code only.
- **The enemies in the margins** (`margin_enemies`, a component). The objects' margin OM is the
  host's margin, at most 160 (a margin spawn at OM + 32 stays within the screen past each side
  that `$DC21` keeps). With OM:
  - the frame's settings (`wide_nmi`, the NMI's `LDA $F0 / BPL` at `$E2E4`, every NMI): the
    margin asked for, OM of the frame, the overclock;
  - the stage list's margins (`wide_spawn`, bank 0 `$9953`, the window's keys made): the game's
    window and its own spawns are left as they are. When the wide window (the game's plus OM each
    side, in 32-pixel columns) moved since the last scan (a crossing, a stage's start, a death's
    restart, OM changed), or an entry waits for a slot, the entries just before the game's first
    and just after its last (the list is sorted across) whose column is in a margin and whose row
    is on the screen are made by the game's spawn `$9AC8` (its free slot, its tests of an entry
    made or done). So every column passed is swept, a new start is a new scan, and an entry refused
    for slots is tried again each frame;
  - the drawing: `$DC21`'s end (`wide_vis`) works out the object's x on 16 bits; an object in a
    margin (within OM + 32) is drawn (A = 0) and gets an anchor; one on the screen gets one only
    within 64 pixels of an edge, where its sprites may cross it. The metasprite routine's x test
    (`wide_sx`, `$C24F`) places an anchored object's sprites on 16 bits: on the screen the game's
    x, in a margin kept aside, past it left out (the game's own test for every other sprite:
    Gizmo, his shots, the hearts). At the build's end (`wide_spr_end`, the main loop's call of
    `$C108`) the margins' sprites go in the page's places the screen's left, with their high bytes
    in `WIDE_SPRHI` (`$5007` bit 5, the page declared at `$500C` at the build's start,
    `wide_spr_start`), from a first one turned each frame so that a full page drops other ones each
    frame; the screen's sprites are never pushed out. The frame's wait (`wide_wait`, `$C2FB`)
    clears the high bytes when another loop (the title, a menu, the map) rebuilt the page;
  - `$015A`, `$14` and `$15` stay the game's: an object in a margin acts as the original's off
    the screen; neither Gizmo (`$DCFB`) nor his shots (with `gizmo_attacks_4_3` on) can touch it,
    so no 8-bit test reaches it. Its children (shots) are made at its own place, in the margin.
- **Asleep enemies** (`margin_freeze`, `margin_freeze_tint`). An entry made by the hack in a margin
  (the original makes it later at the screen's edge, or never when its row comes in off the
  screen) runs its handler until it has drawn itself once, its picture kept (`pic_keep`: its
  sprites' places from its own, tiles, attributes), then sleeps (`wide_ai`, the object loop's
  call `$E0F6`): its handler is not run, it does not move, its picture is drawn (greyed with the
  tint, `$5101 + 4n` bit 0), and `$DC21` still removes it past a screen off the side. It wakes when
  it reaches the game's band of spawns, the 32 pixels past the screen's edges (`[-32, 288)`), where
  the original makes it. Only the list's entries the hack made sleep; the game's own spawns and
  the children never do. The game's own sleep off the screen: none (D27) — every handler runs
  wherever its object is, and its draw is the only part `$DC21`'s result skips.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: its entry,
  its place in the world and its picture go in a record (8), the slot freed as the game frees one
  (`$DED0`). Each frame (`rec_frame`, from `wide_spawn`, after the objects are drawn) a record is
  drawn from its picture; dropped when the game has made its entry, the entry is done, the stage
  changed or it is past a screen off the side; made again by the game's spawn from its entry when
  it reaches the band (no slot: still a picture, tried again).
- **The reserve** (`margin_reserve`). A margin's spawn leaves 2 of the ten slots free for the
  game's own spawns, and waits (tried again each frame) when it cannot; the game makes the entry at
  its own column at the latest. A test build with every margin spawn waiting (`RES_KEEP=10`) makes
  the original's entries at the original's frames.
- **Gizmo's attacks** (`gizmo_attacks_4_3`). On (default): his shots are removed at the screen's
  edge and hit the enemies on the screen only, as in the original. Off: the shot's test of the
  screen (`wide_shot`, bank 10 `$9CA5`) keeps it while it is within OM of a margin, an anchor for
  its draw (`$963A`); the hit test's list (`wide_hitlist`, `$9D77`) takes the awake enemies of the
  margins on the screen's height, and its distance across (`wide_hitx`, `$9DC4`) is made 16-bit
  from the shot's and the enemy's high bytes (the low bytes' distance otherwise). Note: a shot
  lives about 28 frames and Gizmo is mostly in the screen's middle, so in play a shot reaches the
  edge only where the camera stops (a stage's side).
- **CPU time** (no_slowdown off). The hack's work is counted as its paths run (`COST`, constants
  measured with the probe's CYCLOG: the zone's cycles per label and their counts), plus, for an
  object the hack made ahead and whose handler runs before it reaches the band (the original has
  not made it yet), 1100 cycles (the handlers' average, measured over 1000 frames of stage 1).
  The count is made lines of 114 cycles (`cycles / 128 + cycles / 1024`, rounded up) at the
  build's end, written for this frame (a late frame) and kept for the next NMI; a frame of
  another loop counts its metasprites' tests the same way at its wait. Measured against the
  probe's zone cycles: stage 2's start (margins with asleep enemies and their pictures) computed
  4243 for 4405 measured, stage 1 1621 for 1712 (the rest under one line). Lag frames over 6000
  frames from power-on, the same inputs: 3 for the original, 3 with the enemies in the margins
  at 128 (with and without the reserve); the game uses 9000 to 15000 of its 29780 cycles in play.
- **No slowdown** (`no_slowdown`, a component): the NMI's `STA $9B / STX $9C` (`$E2DE`), before
  the frame's settings: the overclock 255 (Zaxnes ends it at the wait `$C303`, `idle_loop`).
- **Smooth scrolling** (`smooth_scroll`, a component): the main loop's call of its wait (`$C83C`),
  the frame's work done: the scroll the next picture is drawn at (`$C6:$FD` across, with `$DC25`'s
  fix; `$C9 x 240 + $FC` down) and the render camera's fractions (`$C8`, `$CB`), status `$0F`, in
  play only (`$CD` 0). Checked with SMOOTHLOG: across, the picture's camera less the playfield's
  scroll is +256 on all 32 frames that moved (a constant: the ring is 256 wide); down, the report
  equals the next picture's playfield y on all 304 frames that moved.
- **Invincible** (`invincible`, bytes only): the two `DEC $AD` that take a heart (bank 10 `$81CA`,
  the end of a hit's knock-back, which every enemy's touch, shot and hurting floor leads to;
  `$89E1`, the end of a fall into a hole) made `LDA $AD`, their flags the same for the branches
  that follow. Gizmo is knocked back, or put back at the hole's edge, his hearts kept. Every
  change of `$AD` was looked for: `$808C`, `$C80B`, `$C904`, `$CAE0` set it at a stage's or a
  life's start, bank 11 `$80DC` raises it to 8 between stages, bank 11 `$85FC`/`$8619` add
  hearts (an item); no other decrease. The game has no
  debug invincibility.
- **Level select** (`level_select`, a component): the main loop's test of Select held (`$C924`;
  the game copies it to `$A8` bit 0, which nothing reads). Select pressed in play (its own edge,
  from the held pad), not while Gizmo is hit or dying nor out of play, sets the state a boss's end
  sets (`$CD` = `$82`): the stage's fade and the next stage, through the game's password screen
  (Start). The game's own way to choose a stage is its passwords. Checked: `$F2` 0 then 2 then 4.

**Not here, for this game**

- `margin_edge_spawns` (A5): the game has no generator. Every object is made by the stage list
  (`$9AC8`) or as a child at its parent's place (`$E1C0` and the parent's x plus an offset: bank 11
  `$8B5C`, `$95C7`, bank 12 `$980D`, bank 4 `$9BB4`); nothing is made at the screen's edge by a
  timer or a page.

## 4. The builds

| Build | Data CRC | Pack | State |
|---|---|---|---|
| USA | `0ED96F42` | `gremlins2-widescreen.zxpk` (NTSC) | done |
| Europe | `2B20B022` | `gremlins2-europe-widescreen.zxpk` (PAL, `-D EUROPE`) | done: the same code, the fixed bank's from `$C900` and from `$DA00` on 12 bytes earlier (its reset 3 bytes later); every part found, run to stage 2 |
| Europe beta | `8BDD3D93` | the Europe pack, by its signatures | done: every part found, run to stage 2 |
| USA beta | `DCEC4A59` | | not done yet: its code differs at every place the hack uses (a port of its own) |
| Japan (*Gremlin 2: Shinshu Tanjou*) | `0897021B` | | not done yet: mapper 69 (Sunsoft FME-7) and its code moved everywhere (a port of its own) |

## 5. Checks

- **Margins**: stage 1 (the left room past the corridor, the EXIT sign) and stage 2's start
  (both sides continuous with the centre); the title and the map keep empty margins.
- **Parity**: every option off at margin 0, 6000 frames from power-on through play: RAM and
  nametables equal to the game without the pack at 1000 to 5999 (no difference at all: only the
  reset vector is applied). The options on at margin 0 change the frame's timing, so the random
  number stirred in the wait (`$9E`/`$9F`, D11) and what follows from it differ.
- **Entries made** (REVIEW point 2): stage 1, 6000 frames, the same inputs, Gizmo's knock-back
  pinned off so that the camera takes the same path: the same 9 entries made with the original,
  with the margins at 128 (reserve on, off, slotless), the margins making entry `$12` 700 frames
  earlier. With every margin spawn waiting (`RES_KEEP=10`): the original's entries.
- **Options**: asleep enemies and their records seen in stage 2's margins (`WV_SLEEP`, the
  records); a shot put at the screen's left edge kept in the margin with the attacks off, removed
  at once with them on; invincible: hearts 6 kept over 3600 frames that take three without it;
  level select: `$F2` 0, 2, 4.

## Appendices

### A. `src/wide.s`

```asm
; Gremlins 2: The New Batch (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gremlins2.rs): the stage's
; screens, from the game's own map.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
CAM_X_SCREEN    = $C6           ; the render camera across: screen, pixels (the NMI's $FD)
CAM_X           = $C7
SCROLL_X        = $FD
SLOT            = $FB           ; the object loop's slot
OBJ_XHI         = $0300
OBJ_X           = $0310
OBJ_YHI         = $0320
OBJ_Y           = $0330
OBJ_ID          = $0370         ; the list entry of a slot ($FF: free)
OBJ_FLAGS       = $015A         ; bit 7: off the screen
ALIVE_LO        = $0589         ; the slots in use, 0-7 and 8-15
ALIVE_HI        = $058A
OAM             = $0200
OAM_NEXT        = $EF           ; the sprite build's next place
OAM_ROOM        = $51           ; bit 7 clear once the page is full
LIST_TABLES     = $9AA7         ; bank 0: the stage list's pointers into $20-$2B, $19 its size
LIST_SPAWN      = $9AC8         ; bank 0: the spawn of entry Y / 2
LIST_KEYS       = $20           ; the list's keys: across then down, by entry, sorted across
LIST_SIZE       = $19
WIN_LEFT        = $11           ; the window's keys (16 pixels each, even): across, down
WIN_RIGHT       = $10
WIN_TOP         = $13
WIN_BOTTOM      = $12
LIST_FIRST      = $96           ; the first and last entries of the window across
LIST_LAST       = $97
SPR_FILL        = $C108         ; the sprite build's end: the page's rest hidden
; The fixed bank's routines the hack calls: the Europe build (-D EUROPE) has the same code 12
; bytes earlier from $C900 on and from $DA00 on (its reset 3 bytes later).
.ifdef EUROPE
SPR_START       = $C914         ; the main loop's first call of the frame (the build's start)
RESET_GO        = $E3CB         ; the reset after its SEI and CLD
OBJ_POS         = $DC15         ; an object's place on the screen, A = 0: drawn
OBJ_NEXT        = $E0CD         ; the object loop's next slot
OBJ_HANDLER     = $E157         ; the bank of each handler class
NMI_SKIP        = $E331         ; the NMI's way on, the frame not finished
FREE_SLOT       = $DEC4         ; the game's freeing of slot X
.else
SPR_START       = $C920
RESET_GO        = $E3C8
OBJ_POS         = $DC21
OBJ_NEXT        = $E0D9
OBJ_HANDLER     = $E163
NMI_SKIP        = $E33D
FREE_SLOT       = $DED0
.endif

; The CPU time the hack's work takes each frame, in cycles: counted as its paths run, given back
; as overclock lines (114 cycles each) so that the game lags as without the hack (cost_lines).
; Each value is the path's cycles more than the game's own, measured (the probe's CYCLOG, the
; zone's cycles per label and their counts), its own counting included.
.ifndef COST_BASE
COST_BASE       = 1130           ; every frame: the NMI's settings, the build's start and end, the
.endif                          ; wait, the spawn hook's keys, the count
.ifndef COST_MENU
COST_MENU       = 450           ; a frame of another loop: the NMI's settings, the wait, the count
.endif
.ifndef COST_REC
COST_REC        = 420           ; an asleep enemy made a record (its slot freed)
.endif
.ifndef COST_RECF
COST_RECF       = 150           ; a record's turn of the frame
.endif
.ifndef COST_SHOT
COST_SHOT       = 60            ; a shot of Gizmo's kept in a margin
.endif
COST_SX         = 38            ; a sprite of the game's own test (counted)
COST_AI         = 22            ; a slot's handler call (counted)
.ifndef COST_SXW
COST_SXW        = 163           ; a sprite made 16-bit
.endif
.ifndef COST_BUF
COST_BUF        = 150            ; and kept for the margins
.endif
.ifndef COST_VIS
COST_VIS        = 123            ; an object's place worked out on 16 bits
.endif
.ifndef COST_SLEEP
COST_SLEEP      = 130           ; an asleep enemy's turn ($DC21 included)
.endif
.ifndef COST_PIC
COST_PIC        = 130            ; a sprite of its picture
.endif
.ifndef COST_PUT
COST_PUT        = 111            ; a margin sprite put in the page
.endif
.ifndef COST_ENTRY
COST_ENTRY      = 53            ; a list entry looked at by the margins' scan
.endif
.ifndef COST_SCAN
COST_SCAN       = 330           ; a scan's start (the list's pointers, $9AA7)
.endif
.ifndef COST_SPAWN
COST_SPAWN      = 420           ; a margin spawn (the game's $9AC8)
.endif
.ifndef COST_HANDLER
COST_HANDLER    = 1100          ; a margin spawn's handler run before it reaches the game's band
.endif                          ; (the original has not made it yet): measured, 1100 on average

; COST n: n cycles added to the frame's count (A and the carry used).
.macro COST n
    LDA      WV_COSTL
    CLC
    ADC      #<(n)
    STA      WV_COSTL
    LDA      WV_COSTH
    ADC      #>(n)
    STA      WV_COSTH
.endmacro

; MULADD var, c: the byte var times the constant c added to the frame's count (shifts and adds).
.macro MULADD var, c
    LDA      #$00
    STA      WV_TT1
    LDA      var
    STA      WV_TT0
    .repeat 8, I
    .if (c >> I) & 1
    LDA      WV_TT0
    CLC
    ADC      WV_COSTL
    STA      WV_COSTL
    LDA      WV_TT1
    ADC      WV_COSTH
    STA      WV_COSTH
    .endif
    .if I < 7 && (c >> (I + 1)) <> 0
    ASL      WV_TT0
    ROL      WV_TT1
    .endif
    .endrepeat
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core: the reset only (the vector at $FFFC points here instead of $E3C6): the game's SEI and
; CLD, the margin asked for once (the decoder fills any the host offers), then the game's reset.
; Its waits for the PPU poll $2002 every 7 cycles (BIT 4, BPL 3); this path takes 21 cycles more
; than the game's SEI and CLD (the LDA/STA 6, six NOP 12, the JMP 3): the wait ends on the same
; cycle, and the game runs as without the hack from there. Nothing else of the hack runs while
; every option is off: each per-frame hook is in its option's component.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    JMP      RESET_GO

; ---------------------------------------------------------------------------------------------
; No slowdown (the component no_slowdown): the NMI's STA $9B / STX $9C ($E2DE, every NMI, before
; the frame's settings of margin_enemies, which then leave the overclock alone): nearly a frame
; more of CPU time (overclock 255), the margin asked for, the game's two stores.
wide_clock:
    STA      $9B
    STX      $9C
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    RTS

; Smooth scrolling (the component smooth_scroll): the main loop's wait for the frame ($C83C, in
; place of JSR $C2FB), the frame's work done: the scroll the next picture is drawn at, as the NMI
; will write it ($FD across with its screen $C6, the fix $DC25 makes; $FC down in the screen $C9
; of 240 pixels), with the render camera's fractions ($C8, $CB). In play only ($CD 0: not the
; map, a stage's end, the game over).
CAM_X_FRAC      = $C8
CAM_Y_SCREEN    = $C9
CAM_Y           = $CA
CAM_Y_FRAC      = $CB
SCROLL_Y        = $FC
GAME_STATE      = $CD           ; 0 in play; $80-$85 the map, a stage cleared, the game over...
WV_SY           = EXT + $230    ; scratch of wide_smooth
wide_smooth:
    LDA      #$00
    STA      REPORT
    LDA      GAME_STATE
    BNE      @done
    LDY      CAM_X_SCREEN
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STA      REPORT + 1
    STY      REPORT + 2
    LDA      CAM_X_FRAC
    STA      REPORT + 3
    LDA      CAM_Y_SCREEN           ; y = $C9 x 240 + $FC = $C9 x 256 - $C9 x 16 + $FC
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_SY
    LDA      CAM_Y_SCREEN
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_SY + 1
    LDA      #$00
    SEC
    SBC      WV_SY
    STA      REPORT + 4
    LDA      CAM_Y_SCREEN
    SBC      WV_SY + 1
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      SCROLL_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      CAM_Y_FRAC
    STA      REPORT + 6
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
@done:
    JMP      $C2FB

; Level select (the component level_select): the main loop's test of Select held ($C924, in
; place of LDA $F7 / AND #$20; the game copies it to $A8 bit 0, which nothing reads). Select
; pressed in play (its own edge, from the held pad: the last frame's kept) ends the stage the
; game's own way: the state $82 a boss's end sets (bank 12 $81AA), the stage's fade and the
; next stage. Not while Gizmo is hurt or dying ($A8 bits 7 and 5) nor out of play ($CD).
PAD_HELD        = $F7           ; the buttons held (A $80, B $40, Select $20, Start $10)
PAD_SELECT      = $20
PLAY_FLAGS      = $A8           ; bit 7: hurt, bit 5: dying
STAGE_CLEARED   = $82
WV_SEL          = EXT + $232    ; Select held the last frame
wide_level:
    LDA      PAD_HELD
    AND      #PAD_SELECT
    BEQ      @up
    LDA      WV_SEL
    BNE      @held
    LDA      #$01
    STA      WV_SEL
    LDA      GAME_STATE
    BNE      @held
    LDA      PLAY_FLAGS
    AND      #$A0
    BNE      @held
    LDA      #STAGE_CLEARED
    STA      GAME_STATE
@held:
    LDA      PAD_HELD
    AND      #PAD_SELECT
    RTS
@up:
    STA      WV_SEL
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies: none of this is there with the option
; off). The game keeps an object's x on 16 bits in the world ($0300 high, $0310 low) and its y
; in screens of 240 ($0320, $0330). Its list of a stage's objects is read at the screen's edges:
; an entry is made when its 32-pixel column comes in at the left or right edge, or its row at
; the top or bottom, the camera's window [$11, $10] across, [$13, $12] down (bank 0 $9915, the
; spawn $9AC8). The objects are kept a screen past each side ($DC21: high byte -1, 0 or 1) and
; drawn only from 128 pixels left of the screen to its right edge; the shots and the collisions
; take only the objects on the screen ($015A bit 7 clear, 8-bit screen coordinates: bank 10
; $9D6C).
;
; The hack leaves the game's window and its own spawns as they are, and makes, at each move of
; the window, the entries of the margins' columns (OM pixels each side) whose row is on the
; screen (wide_spawn). It draws the objects that fall in a margin (wide_vis, wide_sx), their
; sprites put after the screen's in the page (wide_spr_end), their high bytes in WIDE_SPRHI.
; $015A stays the game's: an object in a margin acts as the original's off the screen, and
; neither shots nor Gizmo can touch it there.

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: gizmo_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (high byte): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9 (high byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (high byte): margin_freeze_slotless

.ifndef OM_MAX
OM_MAX          = 160           ; the objects are kept within a screen of each side ($DC21); a
.endif                          ; margin spawn at OM + 32 stays inside it
.ifndef RES_KEEP
RES_KEEP        = 2             ; slots a margin's spawn leaves free for the game's own (a test
.endif                          ; build sets 10: every margin spawn waits)

; Hack RAM.
WV_OM           = EXT + $200    ; the objects' margin of the frame (0: the game's results)
WV_LINES        = EXT + $201    ; the overclock lines of the last frame's work
WV_BUILT        = EXT + $202    ; frames since the last sprite build of the play loop
WV_LO           = EXT + $203    ; scratch
WV_HI           = EXT + $204
WV_DCSLOT       = EXT + $205    ; the slot whose place $DC21 worked out last ($FF: none)
WV_XHI          = EXT + $206    ; its x on the screen: high byte, low byte, its y
WV_X12          = EXT + $207
WV_Y13          = EXT + $208
WV_OFF          = EXT + $209    ; a sprite's offset across
WV_SLO          = EXT + $20A    ; a sprite's x on 16 bits
WV_SHI          = EXT + $20B
WV_NBUF         = EXT + $20C    ; the margins' sprites of this build
WV_ROT          = EXT + $20D    ; the first of them put in the page, turned each frame
WV_APP0         = EXT + $20E    ; the page's place of the first put, how many
WV_APPN         = EXT + $20F
WV_APPY         = EXT + $210    ; that sprite's y, tile, x (to see the page built again)
WV_APPT         = EXT + $211
WV_APPX         = EXT + $212
WV_KL           = EXT + $213    ; the wide window's keys of the last scan: left, right, top
WV_KR           = EXT + $214
WV_KT           = EXT + $215
WV_PEND         = EXT + $216    ; a margin entry waits for a slot: scan again next frame
WV_WL           = EXT + $217    ; the wide window: left, right keys
WV_WR           = EXT + $218
WV_I            = EXT + $219    ; the scan's entry (x 2)
WV_TINT         = EXT + $21A    ; the sprite drawn greyed
WV_K            = EXT + $21B    ; scratch
WV_N            = EXT + $21C
WV_FLAG         = EXT + $21D    ; the flags of a margin sprite
WV_DIRTY        = EXT + $21E    ; high bytes set in the page
WV_ANCH         = EXT + $227    ; an anchor set by $DC21 for the slot WV_DCSLOT
WV_OX           = EXT + $21F    ; the place in the page of the sprite drawn
WV_COSTL        = EXT + $220    ; the frame's hack cycles (cost_lines)
WV_COSTH        = EXT + $221
WV_TT0          = EXT + $222
WV_TT1          = EXT + $223
WV_TT2          = EXT + $224
WV_NSX          = EXT + $225    ; the frame's sprites of the game's own test
WV_NAI          = EXT + $226    ; the frame's handler calls
WV_MSP          = EXT + $330    ; per slot: the list entry + 1 of an object made ahead
WV_SLEEP        = EXT + $300    ; per slot: the list entry + 1 of an asleep enemy, 0 awake
WV_CAPT         = EXT + $310    ; per slot: 1 its picture being kept this frame, 2 kept
WV_CN           = EXT + $320    ; per slot: its picture's sprites
BUF_Y           = EXT + $400    ; the margins' sprites of the build (BUF_SIZE)
BUF_T           = EXT + $440
BUF_A           = EXT + $480
BUF_X           = EXT + $4C0
BUF_H           = EXT + $500
BUF_F           = EXT + $540
BUF_SIZE        = 64
PIC_DX          = EXT + $600    ; per slot (10) 8 sprites of its kept picture: x and y from its
PIC_DY          = EXT + $650    ; place, tile, attributes
PIC_T           = EXT + $6A0
PIC_A           = EXT + $6F0
PIC_SIZE        = 8

; The frame's settings (the NMI's LDA $F0 / BPL $E33D, at $E2E4, reached by every NMI): the
; margin asked for, the objects' margin of the frame, the CPU time; then the game's test, the
; NMI's work skipped on a frame the main loop did not finish (its PLA / PLA and the game's path).
wide_nmi:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      @om
    LDA      #OM_MAX
@om:
    STA      WV_OM
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work of the last finished frame (cost_lines),
    BNE      @game                  ; for this one; none when no frame finished since (a frame
    LDA      WV_LINES               ; running late writes its own as it ends)
    STA      WIDE_OVERCLOCK
@game:
    LDA      #$00
    STA      WV_LINES
    LDA      WV_BUILT
    BMI      :+
    INC      WV_BUILT
:   LDA      $F0
    BMI      :+
    PLA
    PLA
    JMP      NMI_SKIP
:   RTS

; The sprite build's start (the main loop's JSR $C920 at $C81A): the high bytes kept per page,
; the page's cleared, no margin sprite yet, then the game's call.
wide_spr_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #>OAM
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_NBUF
    STA      WV_BUILT
    STA      WV_DIRTY
    STA      WV_APPN
    STA      WV_ANCH
    JMP      SPR_START

; The sprite build's end (the main loop's JSR $C108 at $C829): the margins' sprites put in the
; page's places the screen's left, each with its high byte (and its grey flag), from a first
; one turned each frame so that a full page drops other ones each frame; then the game's end.
wide_spr_end:
    LDX      OAM_NEXT
    STX      WV_APP0
    LDA      WV_NBUF
    BEQ      :+
    BIT      OAM_ROOM
    BMI      :++                    ; room left in the page
:   JMP      @done
:   INC      WV_ROT
    LDA      WV_ROT
    CMP      WV_NBUF
    BCC      :+
    LDA      #$00
    STA      WV_ROT
:   TAY
    LDA      WV_NBUF
    STA      WV_N
@put:
    COST     COST_PUT
    LDA      BUF_Y,Y
    STA      OAM,X
    LDA      BUF_T,Y
    STA      OAM + 1,X
    LDA      BUF_A,Y
    STA      OAM + 2,X
    LDA      BUF_X,Y
    STA      OAM + 3,X
    LDA      BUF_H,Y
    STA      WIDE_SPRHI,X
    LDA      BUF_F,Y
    STA      WIDE_SPRHI + 1,X
    INC      WV_APPN
    INY
    CPY      WV_NBUF
    BCC      :+
    LDY      #$00
:   INX
    INX
    INX
    INX
    BEQ      @full                  ; the page's last place taken
    DEC      WV_N
    BNE      @put
    BEQ      @end
@full:
    DEC      OAM_ROOM               ; as the game marks a full page
@end:
    STX      OAM_NEXT
    LDA      #$01
    STA      WV_DIRTY
    LDX      WV_APP0                ; the first put, to see the page built again
    LDA      OAM,X
    STA      WV_APPY
    LDA      OAM + 1,X
    STA      WV_APPT
    LDA      OAM + 3,X
    STA      WV_APPX
@done:
    COST     COST_BASE
    JSR      cost_lines
    JMP      SPR_FILL

; The frame's wait (the game's LDA $F0 / ORA #$80 at $C2FB, every loop's): when no play frame
; built the page since the last wait and another loop rewrote the margins' sprites (a menu, a cut
; scene, a stage's start), their high bytes are cleared, as the screen's would show them.
wide_wait:
    LDA      #$00
    STA      WV_ANCH
    LDA      WV_BUILT
    BEQ      @game
    COST     COST_MENU              ; a frame of another loop (the title, a menu, a map): its
    JSR      cost_lines             ; metasprites' tests counted
    LDA      WV_DIRTY
    BEQ      @game
    LDX      WV_APP0
    LDA      OAM,X
    CMP      WV_APPY
    BNE      @clear
    LDA      OAM + 1,X
    CMP      WV_APPT
    BNE      @clear
    LDA      OAM + 3,X
    CMP      WV_APPX
    BEQ      @game
@clear:
    LDA      #>OAM
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_DIRTY
@game:
    LDA      $F0
    ORA      #$80
    RTS

; An object's place on the screen ($DC21's end, in place of LDA $20 / RTS): with an objects'
; margin, the object of the loop's slot is drawn (A = 0) when its x on 16 bits is within the
; margins plus 32 pixels and its y is the game's; its x kept for its sprites (wide_sx). Without
; one, or another object's place, the game's result.
wide_vis:
    LDA      WV_OM
    BEQ      @fast
    CPX      SLOT
    BEQ      :+
@fast:
    LDA      $20
    RTS
:   COST     COST_VIS
    LDA      $13                    ; its y on the screen
    STA      WV_Y13
    LDY      CAM_X_SCREEN           ; the x less the scroll, as $DC25 works it out
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STY      WV_HI
    LDA      OBJ_X,X
    SEC
    SBC      SCROLL_X
    STA      WV_X12
    LDA      OBJ_XHI,X
    SBC      WV_HI
    STA      WV_XHI
    STA      WV_EHI,X               ; kept for the shots' hit test (wide_hitx)
    LDY      #$00
    LDA      $14
    BNE      :+
    INY
:   TYA
    STA      WV_EY,X                ; on the screen's height
    LDA      WV_XHI
    BNE      @off
    LDA      WV_X12                 ; on the screen: its sprites made 16-bit (an anchor) only
    CMP      #$40                   ; near an edge, where they may cross it; the game's own
    BCC      @anchor                ; test is exact for the others
    CMP      #$C0
    BCC      @game
@anchor:
    STX      WV_DCSLOT
    LDA      #$01
    STA      WV_ANCH
    LDA      $20
    RTS
@off:
    STX      WV_DCSLOT
    LDA      #$01
    STA      WV_ANCH
    LDA      $14                    ; the game's y test: below the screen by half a screen
    AND      $13
    BMI      @game
    LDA      WV_XHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @game
    LDA      WV_X12                 ; left: x >= -32 - OM
    CLC
    ADC      WV_OM
    BCS      @drawn
    ADC      #$20
    BCS      @drawn
    BCC      @game
@right:
    LDA      WV_OM                  ; right: x - 256 < OM + 32
    CLC
    ADC      #$20
    BCS      @drawn
    CMP      WV_X12
    BCC      @game
    BEQ      @game
@drawn:
    LDA      #$00
    RTS
@game:
    LDA      $20
    RTS

; A sprite's x (the metasprite draw $C24F, in place of ADC $12 / STA $0203,X / ROR / EOR $15 /
; EOR $20; its BMI to the next sprite kept): A the sprite's offset ($20), the carry clear, X its
; place in the page, Y the sprite. N set: not put in the page. The objects $DC21 placed for this
; slot: the x on 16 bits; on the screen, the game's x; in a margin, kept for the build's end
; (wide_spr_end) with its high byte; past it, left out as the game leaves out one past the edge.
; Any other sprite (Gizmo, his shots, the hearts): the game's own test.
wide_sx:
    STX      WV_OX
    LDX      WV_ANCH                ; an anchor of the object loop's slot ($DC21's this frame)
    BEQ      :+
    LDX      SLOT
    CPX      WV_DCSLOT
    BEQ      @wide
:   INC      WV_NSX
    LDX      WV_OX
    CLC                             ; (clear here as at the game's ADC)
    ADC      $12
    STA      OAM + 3,X
    ROR      A
    EOR      $15
    EOR      $20
    RTS
@wide:
    STA      WV_OFF
    COST     COST_SXW
    LDA      #$00                   ; the anchor: $DC21's x moved by the handler's change of $12
    STA      WV_HI
    LDA      $12
    SEC
    SBC      WV_X12
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_X12
    STA      WV_SLO
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SHI
    LDA      #$00                   ; plus the sprite's signed offset
    BIT      WV_OFF
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_SLO
    CLC
    ADC      WV_OFF
    STA      WV_SLO
    LDA      WV_SHI
    ADC      WV_HI
    STA      WV_SHI
    LDA      WV_CAPT,X              ; the object's picture kept this frame (an asleep enemy)
    CMP      #$02
    BNE      :+
    JSR      pic_keep
:   LDX      WV_OX
    LDA      WV_SHI
    BNE      @margin
    LDA      WV_SLO                 ; on the screen
    STA      OAM + 3,X
    LDA      #$00                   ; N clear: put
    RTS
@margin:
    LDA      #$00
    STA      WV_FLAG
    LDA      WV_SLO
    STA      WV_LO
    LDA      OAM,X                  ; the game's y and attributes, written already
    STA      WV_K
    LDA      OAM + 2,X
    STA      WV_N
    TYA
    PHA
    LDA      ($24),Y                ; its tile, as $C25B makes it
    ORA      $10
    TAY
    JSR      buf_put
    PLA
    TAY
    LDX      WV_OX
    LDA      #$FF                   ; N set: not put in the page
    RTS

; Keeps a margin sprite: x WV_SHI:WV_LO, y WV_K, tile Y, attributes WV_N, flags WV_FLAG; past
; the margins (or the buffer full) left out.
buf_put:
    LDA      WV_SHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO                  ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @in
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @out
@in:
    COST     COST_BUF
    LDX      WV_NBUF
    CPX      #BUF_SIZE
    BCS      @out
    LDA      WV_K
    STA      BUF_Y,X
    TYA
    STA      BUF_T,X
    LDA      WV_N
    STA      BUF_A,X
    LDA      WV_LO
    STA      BUF_X,X
    LDA      WV_SHI
    STA      BUF_H,X
    LDA      WV_FLAG
    STA      BUF_F,X
.ifdef DEBUG
    LDA      SLOT
    STA      EXT + $580,X
    LDA      WV_XHI
    STA      EXT + $5C0,X
    LDA      WV_X12
    STA      EXT + $600 - $10,X
.endif
    INC      WV_NBUF
@out:
    RTS

; Keeps sprite Y of slot X's picture (wide_sx, x WV_SHI:WV_SLO): its place from the object's.
pic_keep:
    LDA      WV_CN,X
    CMP      #PIC_SIZE
    BCS      @done
    STA      WV_K
    TXA
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_K
    STX      WV_N
    TAX
    LDA      WV_SLO
    SEC
    SBC      WV_X12
    STA      PIC_DX,X
    STY      WV_K
    LDY      WV_OX
    LDA      OAM,Y
    SEC
    SBC      WV_Y13
    STA      PIC_DY,X
    LDA      OAM + 2,Y
    STA      PIC_A,X
    LDY      WV_K
    LDA      ($24),Y
    ORA      $10
    STA      PIC_T,X
    LDX      WV_N
    INC      WV_CN,X
@done:
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, margin_freeze_tint). An entry made in a margin by the hack (the
; original makes it later, at the screen's edge, or never when its row comes in off the screen)
; runs its handler for its first frame (its picture kept, pic_keep), then sleeps: its handler is
; not run, it does not move, its kept picture is drawn (greyed with the tint), and $DC21 still
; removes it past a screen off the side. It wakes when it reaches the game's band of spawns, the
; 32 pixels past the screen's edges, as the original makes it there.

; The object loop's call of a slot's handler ($E0F6, in place of LDY $0380,X / LDA $E163,Y).
wide_ai:
    INC      WV_NAI
    LDA      #$00
    STA      WV_ANCH
    LDA      WV_SLEEP,X
    BNE      :+
    JMP      @run
:   SEC
    SBC      #$01
    CMP      OBJ_ID,X
    BEQ      @lb776                 ; the slot holds something else
    JMP      @awake
@lb776:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @lb779                 ; the option turned off: awake
    JMP      @awake
@lb779:
    LDA      WV_CAPT,X
    CMP      #$01
    BNE      :+
    LDA      #$02                   ; its first frame: run, its picture kept (pic_keep)
    STA      WV_CAPT,X
    LDA      #$00
    STA      WV_CN,X
    BEQ      @run
:   CMP      #$02
    BNE      :+
    LDA      WV_CN,X                ; run until it has drawn itself once
    BEQ      @run
    LDA      #$03                   ; asleep from now on
    STA      WV_CAPT,X
:   LDA      WV_OM
    BEQ      @awake
    COST     COST_SLEEP
    JSR      OBJ_POS                ; its place; removed past the screen's side ($DED0)
    STA      WV_K
    LDX      SLOT
    LDA      OBJ_ID,X
    CMP      #$FF
    BEQ      @skip
    LDA      WV_ANCH
    BNE      :+
    LDA      WV_K                   ; no anchor: in the screen's middle (awake), or above or
    BEQ      @awake                 ; below it (asleep, not drawn)
    BNE      @skip
:   LDA      WV_XHI                 ; the game's band: [-32, 288)
    LDA      WV_XHI                 ; the game's band: [-32, 288)
    BEQ      @awake
    CMP      #$01
    BEQ      @right
    LDA      WV_X12
    CMP      #$E0
    BCS      @awake
    BCC      @asleep
@right:
    LDA      WV_X12
    CMP      #$20
    BCC      @awake
@asleep:
    JSR      pic_draw
    LDA      WIDE_OPTIONS_HI        ; slotless: kept as a record, its slot given back
    AND      #OPT_SLOTLESS
    BEQ      @skip
    JSR      rec_keep
@skip:
    PLA                             ; the handler not run: on to the next slot
    PLA
    JMP      OBJ_NEXT
@awake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    LDA      WV_MSP,X
    BEQ      :+
    JSR      ahead_time
:   LDY      $0380,X
    LDA      OBJ_HANDLER,Y
    RTS

; Slot X, made ahead by the hack, runs its handler: its time counted while it is past the game's
; band of spawns ([-32, 288) across), where the original has not made it yet; from the band on,
; no more (the original has it too).
ahead_time:
    SEC
    SBC      #$01
    CMP      OBJ_ID,X
    BNE      @band                  ; the slot holds something else
    LDY      CAM_X_SCREEN
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STY      WV_HI
    LDA      OBJ_X,X
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      WV_HI
    BEQ      @band
    CMP      #$01
    BEQ      @right
    LDA      WV_LO
    CMP      #$E0
    BCS      @band
    BCC      @count
@right:
    LDA      WV_LO
    CMP      #$20
    BCC      @band
@count:
    COST     COST_HANDLER
    RTS
@band:
    LDA      #$00
    STA      WV_MSP,X
    RTS

; Draws slot X's kept picture at its place (WV_XHI:WV_X12, WV_Y13) into the margins' sprites.
pic_draw:
    LDA      #$00
    STA      WV_FLAG
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_FLAG
:   LDA      WV_CN,X
    BEQ      @done
    STA      WV_I
    TXA
    ASL      A
    ASL      A
    ASL      A
    TAX
@sprite:
    COST     COST_PIC
    LDA      #$00
    STA      WV_HI
    LDA      PIC_DX,X
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_X12
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SHI
    LDA      PIC_DY,X
    CLC
    ADC      WV_Y13
    CMP      #$F0
    BCS      @next                  ; past the screen's bottom
    STA      WV_K
    LDA      PIC_A,X
    STA      WV_N
    LDY      PIC_T,X
    STX      WV_TINT
    JSR      buf_put
    LDX      WV_TINT
@next:
    INX
    DEC      WV_I
    BNE      @sprite
@done:
    LDX      SLOT
    RTS

; ---------------------------------------------------------------------------------------------
; The margins' spawns (bank 0 $9953, in place of LDA $D2 / BIT $D4: the window's keys made,
; before the game's test of a move of its window). When the wide window (the game's plus OM
; each side, in keys of 32 pixels) has moved since the last scan, or an entry waits for a slot,
; the entries of its margins' columns whose row is on the screen are made by the game's spawn
; (its slot, its copy of the entry, its test of an entry made already or done): the list is
; sorted across, so they are the ones just before the game's first and just after its last.
; With margin_reserve a margin's spawn leaves RES_KEEP slots free for the game's own, and waits.
; Then the game's two instructions, their flags kept for its branches.
wide_spawn:
    JSR      rec_frame
    LDA      WV_OM
    BEQ      @game
    CLC                             ; k: OM in keys, a whole number of 32-pixel columns
    ADC      #$1F
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    AND      #$FE
    STA      WV_K
    LDA      WIN_LEFT
    SEC
    SBC      WV_K
    BCS      :+
    LDA      #$00
:   STA      WV_WL
    LDA      WIN_RIGHT
    CLC
    ADC      WV_K
    BCC      :+
    LDA      #$FF
:   STA      WV_WR
    LDA      WV_PEND
    BNE      @scan
    LDA      WV_WL
    CMP      WV_KL
    BNE      @scan
    LDA      WV_WR
    CMP      WV_KR
    BNE      @scan
    LDA      WIN_TOP
    CMP      WV_KT
    BEQ      @game
@scan:
    LDA      WV_WL
    STA      WV_KL
    LDA      WV_WR
    STA      WV_KR
    LDA      WIN_TOP
    STA      WV_KT
    LDA      #$00
    STA      WV_PEND
    JSR      margin_scan
@game:
    LDA      $D2
    BIT      $D4
    RTS

margin_scan:
    COST     COST_SCAN
    JSR      LIST_TABLES
    LDA      LIST_FIRST             ; left: from the game's first entry down
    ASL      A
    STA      WV_I
@left:
    COST     COST_ENTRY
    LDA      WV_I
    BEQ      @right_start
    SEC
    SBC      #$02
    STA      WV_I
    TAY
    LDA      (LIST_KEYS),Y
    CMP      WV_WL
    BCC      @right_start           ; past the wide window
    CMP      WIN_LEFT
    BCS      @left                  ; the game's own column
    JSR      margin_entry
    JMP      @left
@right_start:
    LDA      LIST_LAST
    ASL      A
    STA      WV_I
@right:
    COST     COST_ENTRY
    LDA      WV_I
    CLC
    ADC      #$02
    STA      WV_I
    LSR      A
    CMP      LIST_SIZE
    BCS      @done
    LDY      WV_I
    LDA      (LIST_KEYS),Y
    CMP      WIN_RIGHT
    BCC      @right
    BEQ      @right                 ; the game's own column
    CMP      WV_WR
    BEQ      :+
    BCS      @done                  ; past the wide window
:   JSR      margin_entry
    JMP      @right
@done:
    RTS

; Entry WV_I / 2 of the margins: made when its row is on the screen, a slot free (and with the
; reserve, RES_KEEP more), asleep with margin_freeze.
margin_entry:
    LDY      WV_I
    INY
    LDA      (LIST_KEYS),Y          ; its row
    CMP      WIN_TOP
    BCS      @lb1045
    JMP      @done
@lb1045:
    LDA      WIN_BOTTOM
    CMP      (LIST_KEYS),Y
    BCC      @done
    LDA      WV_I                   ; made already? (the game's test, $9AF1)
    LSR      A
    LDX      #$0A
:   CMP      OBJ_ID,X
    BEQ      @done
    DEX
    BPL      :-
    TAX
    LDA      $0100,X                ; done (the game's own flag)
    BNE      @done
    TXA
    JSR      is_record              ; a slotless sleeper's: there already
    BEQ      @done
    JSR      free_slots
    STX      WV_N
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      :+
    LDA      WV_N
    CMP      #RES_KEEP + 1
    BCC      @wait
:   LDA      WV_N
    BEQ      @wait
    COST     COST_SPAWN
    LDY      WV_I
    JSR      LIST_SPAWN
    LDX      $1F                    ; the slot it took
    LDA      WV_I
    LSR      A
    CMP      OBJ_ID,X
    BNE      @done
    LDA      OBJ_ID,X               ; made ahead: its handler's time counted until the band
    CLC
    ADC      #$01
    STA      WV_MSP,X
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_CN,X
    STA      WV_CAPT,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      OBJ_ID,X
    CLC
    ADC      #$01
    STA      WV_SLEEP,X
    LDA      #$01
    STA      WV_CAPT,X
@done:
    RTS
@wait:
    LDA      #$01
    STA      WV_PEND
    RTS

; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). An asleep enemy gives its slot back: its entry, its
; place in the world and its kept picture go in a record (REC_SIZE of them), the slot freed as the
; game frees one ($DED0). Each frame (wide_spawn, after the objects are drawn) a record is drawn
; from its picture; dropped when the game has made its entry, the entry is done ($0100), the
; stage changed or it is past a screen off the side (where $DC21 removes an object); and made
; again by the game's spawn, from its list entry, when it reaches the game's band of spawns.
REC_SIZE        = 8
REC_ID          = EXT + $800    ; the list entry + 1 (0: free)
REC_XL          = EXT + $808    ; its x in the world
REC_XH          = EXT + $810
REC_YH          = EXT + $818    ; its y: screen of 240, pixels
REC_YL          = EXT + $820
REC_CN          = EXT + $828    ; its picture's sprites
REC_DX          = EXT + $840    ; 8 sprites a record: x and y from its place, tile, attributes
REC_DY          = EXT + $880
REC_T           = EXT + $8C0
REC_A           = EXT + $900
WV_RSTAGE       = EXT + $233    ; the stage of the records ($F2)
WV_RI           = EXT + $234    ; the record being drawn
WV_RW           = EXT + $235    ; a record waits for a slot to wake
STAGE           = $F2
WV_RC           = EXT + $236    ; a record's sprites left to draw

; Slot X (asleep, its picture kept) made a record; its slot freed. A full set of records: it stays
; asleep in its slot.
rec_keep:
    LDY      #REC_SIZE - 1
:   LDA      REC_ID,Y
    BEQ      @free
    DEY
    BPL      :-
    RTS
@free:
    COST     COST_REC
    LDA      WV_SLEEP,X
    STA      REC_ID,Y
    LDA      OBJ_X,X
    STA      REC_XL,Y
    LDA      OBJ_XHI,X
    STA      REC_XH,Y
    LDA      OBJ_YHI,X
    STA      REC_YH,Y
    LDA      OBJ_Y,X
    STA      REC_YL,Y
    LDA      WV_CN,X
    STA      REC_CN,Y
    STA      WV_N
    LDA      STAGE
    STA      WV_RSTAGE
    STX      WV_K
    TXA                             ; the picture: slot X's 8 sprites to record Y's
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO
    TYA
    ASL      A
    ASL      A
    ASL      A
    TAY
    LDX      WV_LO
    LDA      #PIC_SIZE
    STA      WV_N
:   LDA      PIC_DX,X
    STA      REC_DX,Y
    LDA      PIC_DY,X
    STA      REC_DY,Y
    LDA      PIC_T,X
    STA      REC_T,Y
    LDA      PIC_A,X
    STA      REC_A,Y
    INX
    INY
    DEC      WV_N
    BNE      :-
    LDX      WV_K
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_MSP,X
    STA      WV_CAPT,X
    JSR      FREE_SLOT              ; the slot freed as the game frees one
    LDX      WV_K
    RTS

; Is entry A a record? Z set when it is.
is_record:
    CLC
    ADC      #$01
    LDY      #REC_SIZE - 1
:   CMP      REC_ID,Y
    BEQ      :+
    DEY
    BPL      :-
    LDY      #$00                   ; (Z clear: A is never 0)
    CMP      #$00
:   RTS

; Each frame (wide_spawn, bank 0 at $8000): the records drawn, dropped or woken.
rec_frame:
    LDA      STAGE
    CMP      WV_RSTAGE
    BEQ      :+
    STA      WV_RSTAGE
    LDA      #$00                   ; another stage: all dropped
    LDY      #REC_SIZE - 1
@clr:
    STA      REC_ID,Y
    DEY
    BPL      @clr
    RTS
:   LDA      WV_OM
    BNE      :+
    STA      WV_RW                  ; no margin: none shown, none woken (dropped as they go)
:   LDX      #REC_SIZE - 1
@rec:
    STX      WV_RI
    LDA      REC_ID,X
    BNE      :+
    JMP      @next
:   COST     COST_RECF
    LDA      REC_ID,X               ; the game made it, or it is done: dropped
    SEC
    SBC      #$01
    LDY      #$0A
:   CMP      OBJ_ID,Y
    BNE      @lb1231
    JMP      @drop
@lb1231:
    DEY
    BPL      :-
    TAY
    LDA      $0100,Y
    BEQ      @lb1236
    JMP      @drop
@lb1236:
    LDY      CAM_X_SCREEN           ; its x on the screen, as $DC25 works it out
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STY      WV_HI
    LDA      REC_XL,X
    SEC
    SBC      SCROLL_X
    STA      WV_X12
    LDA      REC_XH,X
    SBC      WV_HI
    STA      WV_XHI
    BEQ      @wake
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop                  ; a screen off the side: removed
    LDA      WV_X12
    CMP      #$E0
    BCS      @wake
    BCC      @draw
@right:
    LDA      WV_X12
    CMP      #$20
    BCC      @wake
@draw:
    LDA      WV_OM
    BEQ      @next
    JSR      rec_draw
    JMP      @next
@wake:
    LDA      WV_OM
    BEQ      @next
    LDA      REC_ID,X               ; made by the game's spawn from its entry
    SEC
    SBC      #$01
    ASL      A
    STA      WV_I
    LDA      WV_RW
    BNE      :+
    JSR      LIST_TABLES
    LDA      #$01
    STA      WV_RW
:   COST     COST_SPAWN
    LDY      WV_I
    JSR      LIST_SPAWN
    LDX      WV_RI
    LDY      $1F
    LDA      REC_ID,X
    SEC
    SBC      #$01
    CMP      OBJ_ID,Y
    BNE      @draw                  ; no slot: still a picture, tried again
@drop:
    LDX      WV_RI
    LDA      #$00
    STA      REC_ID,X
@next:
    LDX      WV_RI
    DEX
    BMI      :+
    JMP      @rec
:   LDA      #$00
    STA      WV_RW
    RTS

; Draws record X (its place WV_XHI:WV_X12) when its y is on the screen.
rec_draw:
    LDY      CAM_Y_SCREEN           ; its y on the screen, as $DC5E works it out
    LDA      SCROLL_Y
    BNE      :+
    BIT      CAM_Y
    BPL      :+
    INY
:   STY      WV_HI
    LDA      REC_YH,X
    SEC
    SBC      WV_HI
    STA      WV_HI
    LDA      REC_YL,X
    SEC
    SBC      SCROLL_Y
    BCS      :+
    SBC      #$0F
    DEC      WV_HI
:   STA      WV_Y13
    LDA      WV_HI
    BNE      @done                  ; above or below the screen
    LDA      #$00
    STA      WV_FLAG
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_FLAG
:   LDA      REC_CN,X
    BEQ      @done
    STA      WV_RC
    TXA
    ASL      A
    ASL      A
    ASL      A
    TAX
@sprite:
    COST     COST_PIC
    LDA      #$00
    STA      WV_HI
    LDA      REC_DX,X
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_X12
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SHI
    LDA      REC_DY,X
    CLC
    ADC      WV_Y13
    CMP      #$F0
    BCS      :+
    STA      WV_K
    LDA      REC_A,X
    STA      WV_N
    LDY      REC_T,X
    STX      WV_TINT
    JSR      buf_put
    LDX      WV_TINT
:   INX
    DEC      WV_RC
    BNE      @sprite
@done:
    LDX      WV_RI
    RTS

; ---------------------------------------------------------------------------------------------
; Gizmo's attacks (gizmo_attacks_4_3). His shots (10, at $0590/$059A in the world, their screen
; x $05B8) are removed as soon as they leave the screen (bank 10 $9CA5) and hit only the enemies
; on the screen, in 8-bit screen coordinates (bank 10 $9D6C). On, the original's. Off, a shot
; flies on into a margin and is drawn there (an anchor for its sprites), the hit test takes the
; enemies of the margins (awake, on the screen's height), and its distance across is made 16-bit.
WV_SHOTHI       = EXT + $340    ; per shot: its x's high byte on the screen
WV_EHI          = EXT + $350    ; per slot: its x's high byte on the screen ($DC21, wide_vis)
WV_EY           = EXT + $360    ; per slot: 1 on the screen's height
SHOT_KILL       = $9CDC         ; bank 10: the shot removed (its routine's way out)

; The shot's test of the screen (bank 10 $9CA5, in place of SBC $C6 / BCC $9CDC / AND #$FF /
; BNE $9CDC): X the shot, $12 its x on the screen.
wide_shot:
    SBC      CAM_X_SCREEN
    STA      WV_K
    LDA      #$00
    STA      WV_ANCH
    LDA      WV_K
    BNE      @off
    STA      WV_SHOTHI,X
    RTS
@off:
    LDA      WV_OM
    BEQ      @kill
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @kill                  ; 4:3: removed as in the original
    LDA      WV_K
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @kill
    LDA      $12                    ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @kill
    BCS      @keep
@right:
    LDA      $12                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @kill
@keep:
    COST     COST_SHOT
    LDA      WV_K
    STA      WV_SHOTHI,X
    STA      WV_XHI
    LDA      $12
    STA      WV_X12
    LDA      SLOT                   ; its draw follows ($963A): an anchor for its sprites
    STA      WV_DCSLOT
    LDA      #$01
    STA      WV_ANCH
    RTS
@kill:
    PLA                             ; the game's way out: the shot removed
    PLA
    JMP      SHOT_KILL

; The hit test's list of the enemies (bank 10 $9D77, in place of LDA $015A,Y, its BMI kept): N
; clear to take slot Y. On the screen, the game's; off, with the attacks reaching the margins,
; an awake enemy of a margin on the screen's height.
wide_hitlist:
    LDA      OBJ_FLAGS,Y
    BPL      @done
    LDA      WV_OM
    BEQ      @no
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @no
    LDA      OBJ_ID,Y               ; (a slot of the list's or a child's)
    CMP      #$FF
    BEQ      @no
    LDA      WV_EHI,Y
    BEQ      @no
    LDA      WV_EY,Y
    BEQ      @no
    LDA      WV_SLEEP,Y
    BNE      @no
    LDA      #$00
    RTS
@no:
    LDA      #$FF
@done:
    RTS

; The hit test's distance across (bank 10 $9DC4, in place of LDA $05B8,Y / SEC / SBC $1B / BCS /
; EOR #$FF / ADC #$01): Y the shot, $1B the enemy's x on the screen, $10,$1A its slot. A = the
; distance; with the attacks reaching the margins, on 16 bits ($FF: far).
wide_hitx:
    LDA      WV_OM
    BEQ      @game
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @game
    LDX      $1A
    LDA      $10,X
    TAX
    LDA      $05B8,Y
    SEC
    SBC      $1B
    STA      WV_K
    LDA      WV_SHOTHI,Y            ; the high bytes', the low's borrow
    SBC      WV_EHI,X
    BEQ      @pos
    CMP      #$FF
    BEQ      @neg
    LDA      #$FF                   ; far
    RTS
@pos:
    LDA      WV_K
    RTS
@neg:
    LDA      WV_K
    EOR      #$FF
    CLC
    ADC      #$01
    RTS
@game:
    LDA      $05B8,Y                ; the game's 8-bit distance
    SEC
    SBC      $1B
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   RTS

; The free slots of the list's enemies (0-9), in X.
free_slots:
    LDX      #$00
    LDA      ALIVE_LO
    LDY      #$08
:   LSR      A
    BCS      :+
    INX
:   DEY
    BNE      :--
    LDA      ALIVE_HI
    LSR      A
    BCS      :+
    INX
:   LSR      A
    BCS      :+
    INX
:   RTS

; The frame's CPU time (the sprite build's end): the cycles the hack's paths counted as they ran
; (WV_COST), made lines of 114 cycles (rounded up) for the next NMI to ask; this frame's own when
; it runs late. The count then starts again.
cost_lines:
    MULADD   WV_NSX, COST_SX        ; the counted sprites and handler calls
    MULADD   WV_NAI, COST_AI
    ; lines = cycles / 128 + cycles / 1024, rounded up (1 / 114 = 1 / 128 + 1 / 1024, 0.3 %)
    LDA      WV_COSTH
    STA      WV_TT1
    LDA      WV_COSTL
    ASL      A                      ; cycles / 128 = (cycles x 2) / 256
    ROL      WV_TT1
    LDA      WV_TT1
    STA      WV_TT0                 ; (cycles / 128, at most 255 below)
    LDA      WV_COSTH               ; cycles / 1024 = high byte / 4
    LSR      A
    LSR      A
    SEC                             ; + 1: rounded up
    ADC      WV_TT0
    BCC      :+
    LDA      #$FF
:   STA      WV_LINES
    LDA      WIDE_OPTIONS           ; this frame's own when it runs late (armed at line 240)
    AND      #OPT_NO_SLOWDOWN
    BNE      :+
    LDA      WV_LINES
    STA      WIDE_OVERCLOCK
:
.ifdef COST_LOG
    LDA      WV_COSTL
    STA      EXT + $240
    LDA      WV_COSTH
    STA      EXT + $241
.endif
    LDA      #$00
    STA      WV_COSTL
    STA      WV_COSTH
    STA      WV_NSX
    STA      WV_NAI
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Gremlins 2: The New Batch (USA) widescreen hack pack.

Usage: python -I tools/build.py <Gremlins 2 - The New Batch (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/gremlins2.rs).
"""

NAME = 'Gremlins 2: The New Batch (USA) widescreen'
SOURCE_CRC = 0x0ED96F42         # Gremlins 2: The New Batch (USA), data without the header
# Europe: the USA's code everywhere the hack goes, but the fixed bank's from $C900 and from $DA00
# on 12 bytes earlier (its reset 3 bytes later); wide.s assembled with -D EUROPE for its calls.
EUROPE_PLACES = {
    0xE2E4: 0xE2D8, 0xDCA8: 0xDC9C, 0xE2DE: 0xE2D2, 0xC924: 0xC918,
    0xE3C6: 0xE3C9, 0xE33D: 0xE331, 0xC920: 0xC914, 0xE0D9: 0xE0CD, 0xE163: 0xE157, 0xDED0: 0xDEC4,
}
# The hooks whose bytes differ in the Europe build: (USA place) -> (its place, its bytes).
EUROPE_HOOKS = {
    0xFFFC: (0xFFFC, 'c9 e3'),                          # the reset vector, $E3C9
    0xC81A: (0xC81A, '20 14 c9'),                       # JSR $C914
    0xE0F6: (0xE0EA, 'bc 80 03 b9 57 e1'),              # LDY $0380,X / LDA $E157,Y
}
# The builds: (name, region, places moved from the USA's, wide.s defines, hooks of other bytes).
BUILDS = {
    0x0ED96F42: (NAME, 'ntsc', {}, (), {}),
    0x2B20B022: ('Gremlins 2: The New Batch (Europe) widescreen', 'pal', EUROPE_PLACES, ('EUROPE',),
                 EUROPE_HOOKS),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset vector: the margin asked for once, the reset going on on the game's own cycle.
    # Nothing else is in the core: with every option off the hack runs no code.
    (0xFFFC, 'c6 e3', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length).
CHECKS = [(0xE3C6, 0x04), (0xE33D, 0x03), (0xC920, 0x03), (0xC108, 0x03), (0xE0D9, 0x03),
          (0xE163, 0x03), (0xDED0, 0x04), ((0, 0x9AA7), 0x03), ((0, 0x9AC8), 0x03),
          ((0, 0x9AED), 0x02), ((0, 0x9B04), 0x03), ((10, 0x9CDC), 0x03), ((10, 0x963A), 0x03),
          ((10, 0x9DA7), 0x09), ((10, 0x9DD0), 0x02)]
# The components: (component, label, label_fr, hooks). margin_enemies is a widescreen option
# applied as a component: its hooks are not there with the option off (the original game).
AIDS = [
    # Enemies in the margins: the NMI's test of a finished frame (the frame's settings), the
    # stage list's window (bank 0), the object loop's call of a handler, an object's place on
    # the screen and the metasprite draw's x test (the fixed bank), the main loop's calls of the
    # sprite build's start and end, the frame's wait. The code reads the asleep, grey, attacks,
    # reserve and slotless options' bits.
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
        (0xE2E4, 'a5 f0 10 55', lambda s: jsr(s['wide_nmi'])),
        ((0, 0x9953), 'a5 d2 24 d4', lambda s: jsr(s['wide_spawn'])),
        (0xE0F6, 'bc 80 03 b9 63 e1', lambda s: jsr(s['wide_ai'])),
        (0xDCA8, 'a5 20 60', lambda s: jmp(s['wide_vis'])),
        (0xC24F, '65 12 9d 03 02 6a 45 15 45 20 30 0f',
         lambda s: jsr(s['wide_sx']) + bytes.fromhex('30 16')),
        (0xC81A, '20 20 c9', lambda s: jsr(s['wide_spr_start'])),
        (0xC829, '20 08 c1', lambda s: jsr(s['wide_spr_end'])),
        (0xC2FB, 'a5 f0 09 80', lambda s: jsr(s['wide_wait'])),
        # Gizmo's shots (bank 10): their test of the screen, the hit test's list of enemies and
        # its distance across (the gizmo_attacks_4_3 bit read by the code).
        ((10, 0x9CA5), 'e5 c6 90 33 29 ff d0 2f', lambda s: jsr(s['wide_shot'])),
        ((10, 0x9D77), 'b9 5a 01', lambda s: jsr(s['wide_hitlist'])),
        ((10, 0x9DC4), 'b9 b8 05 38 e5 1b b0 04 49 ff 69 01', lambda s: jsr(s['wide_hitx'])),
    ]),
    # No slowdown: the NMI's STA $9B / STX $9C, before the frame's settings: the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE2DE, '85 9b 86 9c', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's wait for the frame (JSR $C2FB), its scroll final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC83C, '20 fb c2', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the two DEC $AD that take a heart (bank 10: the end of a hit's
    # knock-back, $81CA, which every enemy's touch, shot and hurting floor leads to; the end of a
    # fall into a hole, $89E1) made LDA $AD: Gizmo is knocked back or put back at the hole's
    # edge as before, his hearts kept.
    ('invincible', 'Invincible (hits and falls cost no heart)',
     'Invincible (coups et chutes sans perte de cœur)', [
        ((10, 0x81CA), 'c6 ad', 'a5 ad'),
        ((10, 0x89E1), 'c6 ad', 'a5 ad'),
    ]),
    # Level select: Select in play ends the stage the game's way (src/wide.s wide_level).
    ('level_select', 'Level select (Select in play: next stage)',
     'Choix du niveau (Select en jeu : stage suivant)', [
        (0xC924, 'a5 f7 29 20', lambda s: jsr(s['wide_level'])),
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
    name, region, moved, defines, other_hooks = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        if place in other_hooks:
            place, original = other_hooks[place]
        else:
            place = moved.get(place, place)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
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
