# Felix the Cat (USA): the widescreen hack

This document describes completely the modification of *Felix the Cat (USA)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

The background of the margins is not the hack's work: the emulator's Felix the Cat margin decoder
(`zax-nes/src/wide_decode/felix.rs`, see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4) reads the stage's
columns, and widens the unpatched game on its own. The hack is the game's **advanced mode**: the
objects, drawn in the margins.

Studied from the owner's byte-identical disassembly (`felixthecatwide/disasm`, its `HANDOFF.md`
and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Felix the Cat (USA)*, MMC3, 128 KiB PRG (16 banks of 8 KiB, banks 14 and 15 fixed at `$C000`-`$FFFF`), 128 KiB CHR-ROM, PRG-RAM at `$6000` |
| Source data (iNES header excluded) | CRC-32 `2CAAE01C` |
| Pack | `felix-usa-widescreen.zxpk` (format 2, NTSC, MMC3); `felix-europe-widescreen.zxpk` for *Felix the Cat (Europe)* (data CRC-32 `FBD48274`, PAL) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in banks 2 and 12; nothing in the game's free space, the ROM keeps its size |

`src/wide.s` is assembled for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches
only from power-on, the extension unlocked (no reset hook, no unlock in the NMI). The code reads no
data of its own (the game's data reads at `$2000`-`$3FFF` reach the PPU). Each hook is a 16 KiB
bank and a CPU address with the game's bytes it replaces, checked and applied by Zaxnes, with
checks of the game's code the hack's code relies on.

## 2. What the game does, and what changes

**The stage.** A stage is 384 pixels high (24 metatiles of 16 x 16) and as long as its column list.
The game decodes it one column of 16 pixels at a time (`$EFB8`) into a ring of 32 columns in
PRG-RAM (`$6000`, 32 bytes a column): 512 pixels, the screen and some 100 pixels past each edge.
Its two cursors, `$0301:$0300` (the screen's right edge) and `$0303:$0302` (its left edge), in
units of 8 pixels, move with the camera (`$EBCA`: `$ED7B` right, `$EDD7` left): every 8 pixels the
nametable column coming in is written (`$EE36`), every 16 the stage column 14 units past the
cursor is decoded, or the stage map's objects of the column 12 units past it are spawned
(`$F114`), the cells of the column 12 units past the other cursor forgotten (`$F1E8`, `$F225`).
The nametables are mirrored horizontally: one ring of 256 pixels across, the stage's height on the
two stacked nametables from row 12 (`$2180`); the status bar, under the playfield, is an IRQ split
(`$C189`). The game hides the screen's first column (PPUMASK) and its last one under 12 sprites of
8 x 16 at x 248 (sprites 0-11, the sprite builder starts at `$30`): the column it writes, the
nametable ring being one screen wide.

**The camera** is `$B7:$B9` (the world x 8 pixels into the screen; the PPU's x scroll is the
camera minus 8), `$B8:$BA` down; it follows Felix 112 pixels in (`$EC29`), within `0` to
`$BB:$BD` across and `$BC:$BE` down.

**The objects.** 22 slots, 16-bit world coordinates (`$0642`/`$0658` x, `$0684`/`$069A` y): Felix
in slot 0, his attack in slot 1, the stage map's objects in slots 10-21 (`$F119`). A map object
spawns when the right or left spawn column reaches its cell (`$7400` cell lists, `$7800` row and
flags, `$7900` kind, bit 7 alive) and is removed (`$E01C`, from the behaviours' common test `$DFAC`)
once outside the window `$0395:$0396`-`$0393:$0394` (the spawn columns) with its cell's column
forgotten. So the game runs its objects some 96 pixels past each edge of the screen, unseen on a
television. The sprite builder (bank 2, `$8062`) drops an object whose screen x is not within 32
pixels of the screen (`$8160`) and each sprite whose x is not 0-255 (`$812A` hands back its high
byte, the caller skips the sprite when it is not 0).

**The hack:**

* draws the objects within the margin (`$8160`'s 32 pixels widened to M + 32), each sprite with
  the high byte of its x (`$3100 + 4n`), inside the margin M;
* gives the extension a fresh sprite page as the game starts building one (`$FACD`: `$300C` =
  `$02`, `$3007` bit 5), so a frame the game runs late keeps the high bytes of the page it shows;
* with the margins' objects (and a margin), makes the stage map's objects of the columns past the
  game's window, within the wide view, ahead: the game's own spawn of a column (`$F114`,
  facing as on that side, `$EF79`/`$EFA7`), two columns a frame at most, on the side the camera
  goes, while 3 enemy slots are free at least (the game's own spawns keep room). With "Enemies
  asleep in the margins" those objects are **asleep**: drawn, not run (the object loop skips them, `$E130`), touching nothing (the collision
  pass of Felix and his attack skips them, bank 12 `$8ADD`), in grey with "Asleep enemies in grey"
  (`$3101 + 4n` bit 0). One is woken when the game's window holds it: where and when the game would
  have spawned it (its spawn sees the cell alive and leaves it), the game's own object from then
  on. One past the wide view (16 pixels of slack) is removed, its cell free again (`$7900` bit 7,
  `$7800` bit 6 cleared), as when nothing made it. Without it they are awake from the start, the
  game's own objects;
* keeps the awake objects to the wider of the game's window and the wide view (16 pixels of
  slack): the removal test (`$E035`) removes one only outside both, as the game does past its
  window (`$E054`);
* reads the terrain of an object past the ring: its tile test (`$F284`, `$F251`'s read of the
  ring) takes the ring's metatile while the ring holds the column (12 units of reach past the
  cursors `$0300`, `$0302`), else the column decoded from the stage as `$EFB8` decodes it (the
  margin decoder's rules, below: the column's bytes, the pairs, the runs of `$A617`, the overlay,
  the stage's ends), with the stage's banks mapped for the read (`$2B` set to `$3A`, the game's
  mapping `$C90C`, then the game's banks back). The decoded columns go to a cache of 8 (24
  metatiles each, `$3400`), emptied when the stage changes (`$0304`, `$0305`, `$3A`, `$C4`), a
  column dropped once the ring holds it (the game changes the ring's cells: a block hit, an
  animation), decoded afresh when it leaves the ring as the game decodes it. Checked equal to the
  ring on every column the ring took after its decoding (106 columns, 42 158 checks over three
  stages; the only differences the ring's own changes). Felix's own test (`$F296`) is left: he is
  always on the screen;
* sets the margin, the extents (0: the decoder draws the margins), sprites free of the extents and
  the overclock at the end of each NMI (`$C13A`).

Awake objects are the game's: within its window they live exactly as in the original, seen in the
margins; past it (the margins wider than some 96 pixels) they walk on the terrain the hack decodes
for them.

**The margin decoder** reads the ring for the columns it holds and, past them, decodes the stage's
columns from PRG-ROM exactly as `$EFB8` does: the pointer at `($0304) + 2 c'` (`c'` the column in
8-pixel units, clamped as `$F065`/`$F071` do), its high byte's bit 6 cleared and bit 7 set (bit 7
clear: the column has an overlay), the bytes in the stage's two banks (`$3A` at `$8000`, the next
one at `$A000`): metatiles (below `$80`), pairs `count, metatile` at `($CE) + 2 (b & $7F)`, or, as
a column's first byte only, a run of the table at `$A617` (`$FC`-`$FF`, from `$00`, `$18`, `$30`,
`$48`); an overlay (`$F088`) puts the entries `$6C00 + i` (row) / `$6D00 + i` (metatile) of
`i = $7000[($E3:$E2 + c') / 2]` over the column. Checked equal to the ring on every column of a
1500-frame run of 1-1. A metatile is the CHR tiles `$6800 + m`, `$6880 + m`, `$6900 + m`,
`$6980 + m` (top left, top right, bottom left, bottom right), sub-palette `$6A00[m] >> 6`. A row
whose centre shows the stage at three of four columns is decoded (title, map, status bar and
transitions keep the nametables). Past the stage's ends the margins repeat its first or last
column (the game decodes a column left of 0 as column 0; a bonus room is framed by its walls). The
decoder also draws the screen's first column (`decodes_masked_column`), redraws its last one
(`redrawn_right_columns` 1) and drops the 12 masking sprites (`masking_sprites`); the stage above
the screen in a vertical margin; without one, the side margins of the screen's first row when the
PPU kept none of it (`fills_first_row_margins`, new: a fine Y scroll past 1).

## 3. Variables (extension RAM, `$3200`-)

| Address | Meaning |
|---|---|
| `$3200` | M: the margin the objects' sprites show in (0 with "Enemies in the margins" off) |
| `$3201`-`$3204` | an object is drawn while its screen x is within `[-(M + 32), 256 + M + 32)` |
| `$3205`, `$3206` | a sprite's x high byte, the object being drawn |
| `$3207`, `$3208` | the grey on (option), objects made ahead (option, a margin) |
| `$3209`-`$3216` | the camera at the last pass, the unit worked on and the last one, the wide view in units (with the slack), the side, the free enemy slots, the columns left this frame |
| `$3219`-`$321A` | scratch |
| `$3221`-`$3224` | the cursors: the next column to make ahead on each side |
| `$3230`-`$3238` | `$00`-`$07` and `$0392`, kept around the game's spawn |
| `$3240`-`$3255` | per slot: 1 asleep (made ahead), `$80` free before a spawn |

## 4. Hooks

| Place | Bytes | Becomes | Why |
|---|---|---|---|
| `$C13A` (NMI) | `LDA $29 / ORA #$80 / STA $29` | `JSR wide_nmi` | margin, extents, layout, options, overclock; then the replaced code |
| `$FACD` | `JSR $C9C8` | `JSR wide_page` | the asleep objects looked after, objects made ahead, a fresh sprite page; then the bank mapping |
| `$E130` | `JSR $E156` | `JSR wide_dispatch` | an asleep object is not run |
| bank 12 `$8ADD` | `LDA $0616,X` | `JSR wide_target` | an asleep object is no target of Felix or his attack |
| bank 2 `$8071` | `JSR $8160` | `JSR wide_obj` | the object noted (its grey), then the game's placement |
| bank 2 `$81A0` | the 32-pixel test | `JSR wide_cull / BCC $8176 / PLA PLA RTS` | the object kept within M + 32 |
| bank 2 `$8085`, `$80D5` | `JSR $812A` | `JSR wide_spr_x` | a sprite in the margin kept, with its high byte and flags |
| `$DFF8` (aid) | `LDA $03CD` | `LDA #$01` | "Invincible": the contact's "already hurt" test always true |
| `$F8DD` (aid) | `JSR $C175` | `JSR wide_smooth` | "Smooth scrolling": the camera reported, then the wait |
| `$E035` | `LDA $00 / SEC` | `JMP wide_gone` | an object removed only outside both the game's window and the wide view (`$E054`) |
| `$F284` | `STA $00 / LDA ($00),Y` | `JSR wide_cell` | an object's terrain past the ring decoded from the stage |

Checks (the game's code the hack's code runs or relies on): bank 2 `$812A` (36 bytes) and `$8160`
(64), `$C9C8` (7), `$C175` (14), `$E156` (41), `$F114` (212), `$F0E5` (47), bank 12 `$8AE0` (5),
`$E054` (29), `$C90C` (46).

## 5. Options

The common keys and bits (`FELIX_OPTIONS`): the defaults are the common ones.

| Key | Bit | Default | What |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects of the game's window drawn in the margins; off, the sprites stay on the original screen (the game's own test) and nothing is made ahead |
| `invincible` | 1 | off | testing aid (a component): no damage from a touch; pits and the timer still take a life |
| `no_slowdown` | 2 | on | 255 lines of overclock (`$3006`), ended at the main loop's wait (`idle_loop` `$C17B`-`$C17E`) |
| `smooth_scroll` | 3 | off | a component: the camera `$B7:$B9` reported at the gameplay loop's wait, with Felix's x fraction `$062C` when the camera follows him (steady 2.08 px steps running). Checked 2026-12-26 (probe `SMOOTHLOG`, stage 1 walking right, 1500 frames): on the 261 frames the camera moved (margin 128 and 0) the camera reported is the playfield's scroll the PPU drew less a constant 248 (harmless), lag 0: the next picture's |
| `level_select` | 4 | off | a component: the pads' read ends (`$C9A1`, Europe `$C9A4`, `STA $00 / RTS`); Select pressed in a stage (`$28` 4 or 5) holds `$03B7`, the game's "stage over", set each frame until the stage (`$33`) changes: the game's own end of the stage follows (`$FA20`, the time bonus), then the next one |
| `margin_freeze` | 5 | off | the stage map's objects made ahead past the game's window asleep, woken where the game makes them; off, awake from the start |
| `margin_freeze_tint` | 6 | off | the asleep ones in grey |
| `margin_reserve` | 9 (`$301D` bit 1) | on | the reserve: the objects made ahead kept in 16 extra objects, the game's 12 enemy slots left to its own spawns; off, they take slots while 3 are free |

Not applicable, on purpose:

* **`felix_attacks_4_3`.** Felix's attacks (slot 1, kind `$0C`) end on a timer (`$071E`, some
  100 pixels), not at the screen's edge, and in the original they already hit what the game runs
  off the screen, unseen: "limited to 4:3" would not be the original game, and the margins show
  nothing they could reach that the original did not. The asleep objects are never touched.
* **`margin_edge_spawns`.** The game makes nothing at the screen's edge: its objects come from the
  stage map at its window's edge (which the objects made ahead push to the wide view's), the
  others from their parent's place (`$A07C`); the two it places from the camera do so at fixed
  offsets of its own (bank 12 `$886E`, on the screen; the fixed bank's `$CA98`, slot 5, two pages
  ahead).
* **The reserve (`margin_reserve`).** 16 extra objects in the extension's RAM (`$32A0`-`$32AF` in
  use; `$3500 + 16 k + n` field k of entry n: the slot's 22 fields `$0600 + 22 k`, then its sleep
  mark). The objects the pass ahead makes (`spawn_column`, slot 21 lent when none is free) go to
  the reserve while it has room, their slots free again, so they never take the game's slots; the
  pass ahead goes on while the reserve has room (else while 3 slots are free, as without it).
  Each frame an entry awake runs its behaviour in a free enemy slot or slot 21 lent (after the
  object loop, `$E144`, in place of `LDA #0 / STA $0420`), and each gets its animation step and
  its sprites there (bank 2 `$8022`, `$8062`, at the sprite builder's end `$FB04`/`$FB0A`, in place
  of `JMP $E1DD`). Once the game's window holds it, it goes to a free slot, awake: the game's own
  object (its cell stays alive, so the game's spawn leaves it). Past the wide view it is removed,
  its cell free again. Emptied on a camera jump of 64 pixels or more. An entry touches nothing
  (the collision pass goes over the slots). Stage 1 at margin 248 (6000 frames walking right and
  jumping): the same objects alive as without it (7 at most, 5.8 on average: the stage never
  takes 10 slots), up to 2 of them in the reserve; off and at margin 0, CPU RAM equal to the
  previous pack's on every frame.
* **`margin_freeze_slotless`.** Not provided: an asleep object made ahead is in a slot or in the
  reserve.

Not offered for this game, with the reason:

- `margin_freeze_slotless`: the objects made ahead take a game slot only while 3 enemy slots are free at least (section 3), so the game's own spawns always find room; a picture without a slot would bring nothing more.

## 6. Building

    python -I tools/build.py "<Felix the Cat (USA).nes>" --pack build/felix-usa-widescreen.zxpk
    python -I tools/build.py "<Felix the Cat (Europe).nes>" --pack build/felix-europe-widescreen.zxpk

with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools` (its `hackpack.py`) and ca65/ld65 on the PATH or
in WSL. The European build (`-D EUROPE`) is the same code and RAM, its fixed bank's places moved
(found by their bytes, the operands into the fixed bank left out: 3 bytes later around `$C9xx`, 11
earlier further on; banks 2 and 12 the same: the terrain read's `$F284`, `$E035`, `$E054` and
`$C90C` are `$F279`, `$E02A`, `$E049` and `$C90F`), its hooks whose `JSR` moved given their own
bytes.

## 7. Checks and other builds

* The decoder on 1-1 and a survey of stages 1-24 (`$33` poked before a stage starts): the margins
  show the stage on every horizontal, vertical, water, sky and space stage seen; the bonus room
  framed.
* With the default options and no slowdown off, a 3000-frame run of the game RAM equals the
  unpatched game's but for one frame of lag at the stage's start (the hooks' cycles), the same
  RAM a frame later from then on.
* Made ahead (margin 248, 1-1): previews asleep and grey, woken at the window, each cell made once.
* Portable states (`portable_pack_survey_tests`, the USA ROM, states at 900, 1800 and 3000
  frames): no load refused either way, the idle loop found at once; then the divergence the
  overclock and the objects made ahead make.
* Felix the Cat (Europe) [!]: its own pack; boots, plays, objects drawn and made ahead in the
  margins. The USA translations and hacks of a GoodNES-style set (Brazilian, French, Polish,
  Russian, Spanish, Greek, brightness and no-dim hacks, the unlicensed re-titlings on mapper 4)
  take the USA pack by its bytes: 32 of the set's 38 files take a pack (Europe its own); the 6
  left are the pirate builds on mapper 254 (`pokemon_y2k`, `pikachu_y2k`), which take none.

## 8. Limits

* An awake object's own reckoning may still use the game's 8-bit distances or the screen's
  edges (its turn, its aim): past the game's window it walks on the decoded terrain, its behaviour
  the game's.
* The asleep objects show their first animation frame (the spawn state's), not run.
* Sprites keep the game's vertical test (32 pixels above and below the screen): objects in a
  vertical margin are not drawn.
* The screen's first partial row's centre column and last column at the very top (when the PPU
  kept no row there) come from the decoder only with a vertical margin.

### A. `src/wide.s`

```asm
; Felix the Cat (USA) widescreen hack: the code the hooked places call. Felix the Cat (Europe)
; (-D EUROPE) has the same code and RAM, its fixed bank's code moved.
;
; A Zaxnes hack pack: assembled for $2000, the zone fantome, which Zaxnes shows to instruction
; fetches only from power-on, the extension unlocked (widescreen MMC5: its registers and RAM at
; $3000-$3FFF for the pack's own instructions, $5000-$5FFF left to the cartridge); the game's data
; reads at $2000-$3FFF still reach the PPU, so the code reads no data of its own. Talks to the
; Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md); the background of the margins
; comes from the emulator's Felix the Cat margin decoder (the stage's columns, from the game's ring
; in PRG-RAM and past it from PRG-ROM), the hack does the objects.
;
; The game keeps every object in 16-bit world coordinates and runs it within its window: from 12
; columns of 8 pixels left of its left cursor ($0303:$0302, the screen's left edge) to 12 right of
; its right cursor ($0301:$0300, the right edge), some 96 pixels past each edge of the screen; there
; the objects of the stage's map spawn (a column of cells at a time, $F114) and are removed
; ($E01C); its ring of terrain ($6000, 512 pixels) holds that window and a column more. Its sprite
; builder (bank 2, $8065) drops an object whose screen x is not within 32 pixels of the screen
; ($8160) and each sprite whose x is not 0-255 ($812A, its high byte). The hack:
;
;  * draws the objects within the margin, each sprite with the high byte of its x;
;  * gives the extension a fresh sprite page as the game starts building one ($FACD), so a frame
;    the game runs late keeps the high bytes of the page it shows;
;  * with "Enemies asleep in the margins", makes the map's objects of the columns past the game's
;    window, within the wide view, ahead with the game's own spawn ($F114, on the side the camera
;    goes, while 3 enemy slots are free at least): asleep, drawn but not run (the object loop
;    skips them, $E130) and touching nothing (the collision pass skips them, bank 12 $8ADD), in
;    grey with the option; woken where the game would make them (its window reaching them),
;    removed past the wide view (their cell free again for the game);
;  * sets the margin, the extents and the overclock at the end of each NMI.
;
; With the margin 0 or "Enemies in the margins" off every routine does what the code it replaces
; does.

EXT             = $3000         ; the extension's registers and RAM, in the zone fantome
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1 sprites free of the extents, bit 5 sprite pages
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
OPT_ENEMIES     = $01           ; bit 0: the objects in the margins
OPT_NO_SLOWDOWN = $04           ; bit 2: nearly a frame more of CPU time
OPT_FREEZE      = $20           ; bit 5: the map's objects past the window made ahead, asleep
OPT_TINT        = $40           ; bit 6: the asleep ones in grey
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_HI_RESERVE  = $02           ; bit 9: the reserve, extra objects for the margins' enemies
WIDE_PAGE       = EXT + $00C    ; W: the CPU page of the sprite page the game builds
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n, + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 248           ; the widest margin the extension's 8-bit registers carry
CULL            = 32            ; the game keeps an object within 32 pixels of the screen
NO_SLOWDOWN_LINES = 255
FIRST_ENEMY     = $0A           ; the map's objects take slots 10-21 ($F119)
SLOTS           = $16
MIN_FREE        = 3             ; enemy slots left free for the game's own spawns
RIGHT_EDGE      = 248           ; the screen shows the world from the camera to 248 pixels on
SLACK           = 16            ; an asleep object is removed this far past the wide view
COLUMNS_A_FRAME = 2             ; columns made ahead a frame at most

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin the objects' sprites show in (0: the option is off)
WV_RL           = EXT + $201    ; an object is drawn while its screen x is below 256 + M + 32
WV_RH           = EXT + $202
WV_LL           = EXT + $203    ; and at or above -(M + 32)
WV_LH           = EXT + $204
WV_HI           = EXT + $205    ; scratch: the high byte of a sprite's x
WV_OBJ          = EXT + $206    ; the object being drawn
WV_TINT_ON      = EXT + $207    ; 1: the asleep objects in grey
WV_AHEAD        = EXT + $208    ; non-zero: the map's objects past the window made ahead
WV_PCL          = EXT + $209    ; the camera at the last pass
WV_PCH          = EXT + $20A
WV_UL           = EXT + $20B    ; the unit (8 pixels) being worked on, 16-bit
WV_UH           = EXT + $20C
WV_EL           = EXT + $20D    ; the last unit to work on, 16-bit
WV_EH           = EXT + $20E
WV_WLL          = EXT + $20F    ; the wide view in units, with the slack: [WL, WR]
WV_WLH          = EXT + $210
WV_WRL          = EXT + $211
WV_WRH          = EXT + $212
WV_T            = EXT + $219    ; scratch (2 bytes)
WV_SIDE         = EXT + $214    ; the side made ahead: 0 right, 1 left
WV_FREE         = EXT + $215    ; enemy slots free
WV_N            = EXT + $216    ; columns left to make this frame
WV_CRL          = EXT + $221    ; the cursors: the right side's next column (unit), 16-bit,
WV_CRH          = EXT + $222
WV_CLL          = EXT + $223    ; and the left side's
WV_CLH          = EXT + $224
WV_SKIP         = EXT + $225    ; level select: non-zero, the stage being skipped is WV_SKIP_STAGE
WV_SKIP_STAGE   = EXT + $226
WV_SAVE         = EXT + $230    ; $00-$07 and $0392, kept around the game's spawn ($230-$238)
SLEEP           = EXT + $240    ; per slot: 1 asleep (made ahead), $80 free before a spawn
WV_DOZE         = EXT + $258    ; 1: the objects made ahead sleep (margin_freeze), 0: awake
; The terrain read of the objects past the game's ring (wide_cell): a column of 16 pixels decoded
; from the stage as the game decodes it, into a cache of 8 columns (24 metatiles each).
WV_CL           = EXT + $260    ; the column (16 pixels), 16-bit
WV_CH           = EXT + $261
WV_ROW          = EXT + $262    ; the caller's Y (the metatile row) and X (its object)
WV_X            = EXT + $263
WV_S0           = EXT + $264    ; $00, $01 kept
WV_S1           = EXT + $265
WV_BANKS        = EXT + $266    ; the banks the game had mapped ($2B)
WV_UNL          = EXT + $267    ; the column in units (8 pixels)
WV_UNH          = EXT + $268
WV_DL           = EXT + $269    ; the column's bytes
WV_DH           = EXT + $26A
WV_CN           = EXT + $26B    ; metatiles written
WV_GUARD        = EXT + $26C    ; bytes read (the decoder's guard of 64)
WV_CNT          = EXT + $26D    ; a pair's count
WV_TILE         = EXT + $26E    ; and its metatile
WV_END          = EXT + $26F    ; a run's end
WV_I            = EXT + $270    ; a run's index, an overlay's entry
WV_OVL          = EXT + $271    ; bit 7 clear: the column has an overlay
WV_SLOT         = EXT + $272    ; the cache's slot (its offset, 24 n)
WV_NEXTS        = EXT + $273    ; the next slot to fill (0-7)
WV_KEY          = EXT + $274    ; the stage the cache is for: $0304, $0305, $3A, $C4 ($274-$277)
WV_CKL          = EXT + $280    ; per slot: its column, low and high, and non-zero when filled
WV_CKH          = EXT + $288
WV_CV           = EXT + $290
CACHE           = EXT + $400    ; the 8 columns, 24 metatiles each ($400-$4BF)
WV_RFL          = EXT + $298    ; the ring's columns for sure, first and last, 16-bit
WV_RFH          = EXT + $299
WV_RLL          = EXT + $29A
WV_RLH          = EXT + $29B
; The reserve (margin_reserve): RS_MAX objects made ahead past the game's slots. Field k of
; entry n at RS_F + 16 k + n: k 0-21 the slot's $0600 + 22 k, 22 its SLEEP.
RS_MAX          = 16
RS_FIELDS       = 23
RS_USED         = EXT + $2A0    ; + entry: non-zero in use
WV_RES          = EXT + $2B0    ; non-zero: the reserve on (with the objects made ahead)
WV_RI           = EXT + $2B1    ; the entry at hand
WV_LENT         = EXT + $2B2    ; non-zero: slot 21 lent, its object in WV_KEEP
WV_RSLOT        = EXT + $2B3    ; the slot an entry runs in
WV_RSANY        = EXT + $2B4    ; non-zero: an entry went in since the last emptying
WV_RPCL         = EXT + $2B5    ; the camera of the last frame (the reserve emptied on a jump)
WV_RPCH         = EXT + $2B6
WV_RX           = EXT + $2B7    ; X kept
RS_F            = EXT + $500    ; 23 fields x 16 ($3500-$366F)
WV_KEEP         = EXT + $670    ; slot 21's 23 fields while lent
RS_X_LO         = RS_F + 16 * 3 ; an entry's x ($0642, $0658), its cell ($071E), asleep
RS_X_HI         = RS_F + 16 * 4
RS_CELL         = RS_F + 16 * 14
RS_SLEEP        = RS_F + 16 * 22
LAST_SLOT       = SLOTS - 1

; The game.
OAM_X           = $0203         ; the sprite page's x bytes, + 4 n
VBLANK_FLAG     = $29           ; bit 7: the NMI came (the main loop clears it, then waits)
CAMERA_HIGH     = $B7           ; the camera: the world x of the screen's x 8
CAMERA_LOW      = $B9
OBJ_STATE       = $0616         ; per slot: 0 free
OBJ_SUBPIXEL    = $062C         ; x fraction, x low, x high
OBJ_X_LO        = $0642
OBJ_X_HI        = $0658
OBJ_CELL        = $071E         ; the cell of the map that made it
CELL_ROW        = $7800         ; per cell: bit 6 seen by the window (bit 7: the column's last)
CELL_KIND       = $7900         ; per cell: bit 7 its object alive
SPAWN_SIDE      = $0392         ; the window's side the game spawns on (1 right, 0 left)
WINDOW_RIGHT    = $0393         ; the window in units, 16-bit: its right column ($0300 + 12)
WINDOW_LEFT     = $0395         ; and its left one ($0302 - 12)
SCREEN_X_LO     = $04           ; sprite builder: the object's screen x (minus 8), 16-bit
SCREEN_X_HI     = $05
SPRITE_X        = $812A         ; bank 2: a sprite's x into OAM_X,x, A = its high byte
PLACE_OBJECT    = $8160         ; bank 2: an object's screen place, or its caller dropped
ANIMATE_ONE     = $8022         ; bank 2: object X's animation step
DRAW_ONE        = $8062         ; bank 2: object X's sprites
.ifdef EUROPE
SPAWN_COLUMN    = $F109         ; (Europe: the fixed bank's code 3 bytes later around $C9xx, 11
RUN_OBJECT      = $E14B         ; earlier further on; the same RAM)
SELECT_BANK2    = $C9CB
SPRITES_END     = $E1D2
.else
SPAWN_COLUMN    = $F114         ; the map's objects of the column $01:$00 (units), facing $02/$03
RUN_OBJECT      = $E156         ; runs object X's behaviour
SELECT_BANK2    = $C9C8         ; maps banks 2 and 3 at $8000
SPRITES_END     = $E1DD         ; the sprite page's rest hidden (bank 2's $814E)
.endif
WAIT_NMI        = $C175         ; the main loop's wait for the NMI
FELIX_OFFSET    = $70           ; the camera follows Felix 112 pixels in
.ifdef EUROPE
MAP_BANKS       = $C90F         ; maps the 8 KiB banks $2B and $2B + 1 at $8000 and $A000
GONE_REMOVE     = $E049         ; the removal test's "outside the window"
.else
MAP_BANKS       = $C90C
GONE_REMOVE     = $E054
.endif
MAP_BANK        = $2B           ; the banks mapped at $8000 ($A000 the next)
STAGE_BANK      = $3A           ; the stage's banks (bit 7 aside)
CURSOR_RIGHT    = $0300         ; the ring's cursors (units), 16-bit
CURSOR_LEFT     = $0302
COLUMN_POINTERS = $0304         ; the stage's column pointers (per unit, 2 bytes)
PAIRS           = $CE           ; the pairs count, metatile
LAST_COLUMN     = $C4           ; the last column's unit, high then low ($C4, $C5)
REPEATED_COLUMN = $C2           ; the unit decoded past it, high then low ($C2, $C3)
OVERLAY_BASE    = $E2           ; the overlay map's place, 16-bit
FARTHEST_HIGH   = $BB           ; the farthest camera of the stage
FARTHEST_LOW    = $BD
RUNS            = $A617         ; the runs of the table (the stage's second bank)
OVERLAY_INDEX   = $7000         ; PRG-RAM: per 2 units, the overlay's first entry
OVERLAY_ROWS    = $6C00         ; an entry's row (bit 7: the last)
OVERLAY_TILES   = $6D00         ; and its metatile
RING_REACH      = 12            ; units past the cursors the ring holds for sure
ROWS            = 24            ; metatiles of a column

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; NMI's end ($C13A, in place of LDA $29 / ORA #$80 / STA $29): the settings for the next frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    STA      WIDE_REQ
    TAY
    LDA      WIDE_OPTIONS               ; the objects in the margins (option bit 0)
    AND      #OPT_ENEMIES
    BNE      @objects
    LDY      #$00
@objects:
    STY      WV_M
    TYA                                 ; R = 256 + (M + 32)
    CLC
    ADC      #CULL
    STA      WV_RL
    LDA      #$01
    ADC      #$00
    STA      WV_RH
    SEC                                 ; L = -(M + 32): 0 - (R - 256)
    LDA      #$00
    SBC      WV_RL
    STA      WV_LL
    LDA      #$01
    SBC      WV_RH
    STA      WV_LH
    LDA      WV_M                       ; the map's objects made ahead in a margin; asleep
    STA      WV_AHEAD                   ; with option bit 5, else awake (their terrain read
    LDA      WIDE_OPTIONS               ; past the ring, wide_cell)
    AND      #OPT_FREEZE
    BEQ      @doze
    LDA      #$01
@doze:
    STA      WV_DOZE
    LDA      WIDE_OPTIONS               ; the asleep ones in grey (option bit 6)
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
@tint:
    STA      WV_TINT_ON
    LDA      #$00                       ; the decoder draws the margins; sprites free of the
    STA      WIDE_LEFT                  ; extents, a page of high bytes per sprite page
    STA      WIDE_RIGHT
    LDA      #$22
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS               ; no slowdown (option bit 2)
    AND      #OPT_NO_SLOWDOWN
    BEQ      @overclock
    LDA      #NO_SLOWDOWN_LINES
@overclock:
    STA      WIDE_OVERCLOCK
    LDA      VBLANK_FLAG                ; the code replaced
    ORA      #$80
    STA      VBLANK_FLAG
    RTS

; ---------------------------------------------------------------------------- ;
; The gameplay sprite builder's start ($FACD, in place of JSR $C9C8): the asleep objects looked
; after and the map's objects made ahead, then the extension's high bytes and flags of page $02
; cleared for the page the game builds.
wide_page:
    LDX      #$07                       ; the game's scratch bytes, kept
@save:
    LDA      $00,x
    STA      WV_SAVE,x
    DEX
    BPL      @save
    LDA      SPAWN_SIDE
    STA      WV_SAVE + 8
    JSR      wide_view
.ifndef NOTRIM                          ; (NOTRIM: a probe build, the cache checked against the ring)
    JSR      cache_trim
.endif
    JSR      reserve_check
    JSR      wide_sleepers
    JSR      reserve_tend
    LDA      WV_AHEAD
    BEQ      @done
    JSR      wide_ahead
@done:
    LDA      WV_SAVE + 8
    STA      SPAWN_SIDE
    LDX      #$07
@restore:
    LDA      WV_SAVE,x
    STA      $00,x
    DEX
    BPL      @restore
    LDA      #$02
    STA      WIDE_PAGE
    JMP      SELECT_BANK2

; The wide view in units of 8 pixels, the slack included: WL = (camera - M - 16) / 8,
; WR = (camera + 248 + M + 16) / 8.
wide_view:
    SEC
    LDA      CAMERA_LOW
    SBC      WV_M
    STA      WV_WLL
    LDA      CAMERA_HIGH
    SBC      #$00
    STA      WV_WLH
    SEC
    LDA      WV_WLL
    SBC      #SLACK
    STA      WV_T
    LDA      WV_WLH
    SBC      #$00
    JSR      units
    STA      WV_WLH
    LDA      WV_T
    STA      WV_WLL
    CLC
    LDA      CAMERA_LOW
    ADC      WV_M
    STA      WV_WRL
    LDA      CAMERA_HIGH
    ADC      #$00
    STA      WV_WRH
    CLC
    LDA      WV_WRL
    ADC      #<(RIGHT_EDGE + SLACK)
    STA      WV_WRL
    LDA      WV_WRH
    ADC      #>(RIGHT_EDGE + SLACK)
    STA      WV_WRH
    LDA      WV_WRL
    STA      WV_T
    LDA      WV_WRH
    JSR      units
    STA      WV_WRH
    LDA      WV_T
    STA      WV_WRL
    RTS

; A:WV_T, a signed 16-bit x, divided by 8 (A the high byte, WV_T the low one).
units:
    LDY      #$03
@shift:
    CMP      #$80
    ROR      A
    ROR      WV_T
    DEY
    BNE      @shift
    RTS

; The object X's unit (x / 8), into A (high) and WV_T (low).
object_unit:
    LDA      OBJ_X_LO,x
    STA      WV_T
    LDA      OBJ_X_HI,x
    JMP      units

; Each asleep object: woken once the game's window holds it (where the game would make it),
; removed past the wide view or while no object is made ahead; a free slot not asleep. Counts the
; free enemy slots.
wide_sleepers:
    LDA      #$00
    STA      WV_FREE
    LDX      #FIRST_ENEMY
@slot:
    LDA      OBJ_STATE,x
    BNE      @used
    STA      SLEEP,x
    INC      WV_FREE
    BNE      @next
@used:
    LDA      SLEEP,x
    BEQ      @next
    LDA      WV_AHEAD
    BEQ      @remove
    JSR      object_unit                ; within the window: awake
    STA      WV_UH
    LDA      WV_T
    STA      WV_UL
    SEC
    SBC      WINDOW_LEFT
    LDA      WV_UH
    SBC      WINDOW_LEFT + 1
    BMI      @outside
    SEC
    LDA      WINDOW_RIGHT
    SBC      WV_UL
    LDA      WINDOW_RIGHT + 1
    SBC      WV_UH
    BMI      @outside
    LDA      #$00
    STA      SLEEP,x
    BEQ      @next
@outside:
    SEC                                 ; past the wide view: removed
    LDA      WV_UL
    SBC      WV_WLL
    LDA      WV_UH
    SBC      WV_WLH
    BMI      @remove
    SEC
    LDA      WV_WRL
    SBC      WV_UL
    LDA      WV_WRH
    SBC      WV_UH
    BPL      @next
@remove:
    LDA      #$00                       ; the slot free, the cell free for the game again
    STA      OBJ_STATE,x
    STA      SLEEP,x
    LDY      OBJ_CELL,x
    LDA      CELL_KIND,y
    AND      #$7F
    STA      CELL_KIND,y
    LDA      CELL_ROW,y
    AND      #$BF
    STA      CELL_ROW,y
    INC      WV_FREE
@next:
    INX
    CPX      #SLOTS
    BCS      @end
    JMP      @slot
@end:
    RTS

; The map's objects past the game's window, within the wide view (the slack left out), made
; ahead on the side the camera went (none while it stands), a column of 16 pixels at a time from
; that side's cursor (the next column not made yet, kept between the window and the wide view's
; edge), two at most a frame, while MIN_FREE enemy slots are free at least.
wide_ahead:
    SEC                                 ; the camera's move since the last pass
    LDA      CAMERA_LOW
    SBC      WV_PCL
    STA      WV_T
    LDA      CAMERA_HIGH
    SBC      WV_PCH
    TAY
    LDA      CAMERA_LOW
    STA      WV_PCL
    LDA      CAMERA_HIGH
    STA      WV_PCH
    LDA      #COLUMNS_A_FRAME
    STA      WV_N
    TYA
    BPL      @ahead
    JMP      @left
@ahead:
    ORA      WV_T
    BNE      @right
    RTS
@right:
    LDA      #$00
    STA      WV_SIDE
    SEC                                 ; E = the wide view's edge
    LDA      WV_WRL
    SBC      #SLACK / 8
    STA      WV_EL
    LDA      WV_WRH
    SBC      #$00
    STA      WV_EH
    CLC                                 ; the cursor no further than E + 2 ...
    LDA      WV_EL
    ADC      #$02
    STA      WV_UL
    LDA      WV_EH
    ADC      #$00
    STA      WV_UH
    SEC
    LDA      WV_UL
    SBC      WV_CRL
    LDA      WV_UH
    SBC      WV_CRH
    BMI      @far
    LDA      WV_CRL
    STA      WV_UL
    LDA      WV_CRH
    STA      WV_UH
@far:
    CLC                                 ; ... and no nearer than the window's next column
    LDA      WINDOW_RIGHT
    ADC      #$02
    STA      WV_T
    LDA      WINDOW_RIGHT + 1
    ADC      #$00
    TAY
    SEC
    LDA      WV_UL
    SBC      WV_T
    LDA      WV_UH
    STY      WV_T + 1
    SBC      WV_T + 1
    BPL      @rightloop
    LDA      WV_T
    STA      WV_UL
    STY      WV_UH
@rightloop:
    LDA      WV_UL                      ; even units: a column of the map
    AND      #$FE
    STA      WV_UL
@rightcolumn:
    SEC                                 ; U <= E
    LDA      WV_EL
    SBC      WV_UL
    LDA      WV_EH
    SBC      WV_UH
    BMI      @rightdone
    LDA      WV_N
    BEQ      @rightdone
    JSR      may_make
    BCC      @rightdone
    JSR      spawn_column
    DEC      WV_N
    CLC
    LDA      WV_UL
    ADC      #$02
    STA      WV_UL
    LDA      WV_UH
    ADC      #$00
    STA      WV_UH
    JMP      @rightcolumn
@rightdone:
    LDA      WV_UL
    STA      WV_CRL
    LDA      WV_UH
    STA      WV_CRH
    RTS
@left:
    LDA      #$01
    STA      WV_SIDE
    CLC                                 ; E = the wide view's edge
    LDA      WV_WLL
    ADC      #SLACK / 8
    STA      WV_EL
    LDA      WV_WLH
    ADC      #$00
    STA      WV_EH
    SEC                                 ; the cursor no further than E - 2 ...
    LDA      WV_EL
    SBC      #$02
    STA      WV_UL
    LDA      WV_EH
    SBC      #$00
    STA      WV_UH
    SEC
    LDA      WV_CLL
    SBC      WV_UL
    LDA      WV_CLH
    SBC      WV_UH
    BMI      @lfar
    LDA      WV_CLL
    STA      WV_UL
    LDA      WV_CLH
    STA      WV_UH
@lfar:
    SEC                                 ; ... and no nearer than the window's column before
    LDA      WINDOW_LEFT
    SBC      #$02
    STA      WV_T
    LDA      WINDOW_LEFT + 1
    SBC      #$00
    TAY
    STY      WV_T + 1
    SEC
    LDA      WV_T
    SBC      WV_UL
    LDA      WV_T + 1
    SBC      WV_UH
    BPL      @leftloop
    LDA      WV_T
    STA      WV_UL
    STY      WV_UH
@leftloop:
    LDA      WV_UL
    AND      #$FE
    STA      WV_UL
@leftcolumn:
    SEC                                 ; U >= E
    LDA      WV_UL
    SBC      WV_EL
    LDA      WV_UH
    SBC      WV_EH
    BMI      @leftdone
    LDA      WV_N
    BEQ      @leftdone
    JSR      may_make
    BCC      @leftdone
    JSR      spawn_column
    DEC      WV_N
    SEC
    LDA      WV_UL
    SBC      #$02
    STA      WV_UL
    LDA      WV_UH
    SBC      #$00
    STA      WV_UH
    JMP      @leftcolumn
@leftdone:
    LDA      WV_UL
    STA      WV_CLL
    LDA      WV_UH
    STA      WV_CLH
    RTS

; The game's spawn of the map's column at unit U (its free slots marked first, those it takes
; then asleep), facing as the game's spawn on that side ($EF79, $EFA7).
spawn_column:
    LDA      WV_RES                     ; the reserve on and no slot free: slot 21 lent
    BEQ      @marks
    LDA      WV_FREE
    BNE      @marks
    JSR      lend_last
@marks:
    LDX      #FIRST_ENEMY
@mark:
    LDA      OBJ_STATE,x
    BNE      @taken
    LDA      #$80
    STA      SLEEP,x
@taken:
    INX
    CPX      #SLOTS
    BCC      @mark
    LDA      WV_UL
    STA      $00
    LDA      WV_UH
    STA      $01
    LDA      WV_SIDE
    BNE      @west
    LDA      #$FF                       ; the right side: facing left
    STA      $02
    LDA      #$00
    STA      $03
    LDA      #$01
    BNE      @spawn
@west:
    LDA      #$00                       ; the left side: facing right
    STA      $02
    LDA      #$40
    STA      $03
    LDA      #$00
@spawn:
    STA      SPAWN_SIDE
    JSR      SPAWN_COLUMN
    LDX      #FIRST_ENEMY
    LDA      #$00
    STA      WV_FREE
@check:
    LDA      SLEEP,x
    BPL      @next
    LDA      OBJ_STATE,x                ; taken by the spawn: asleep (or awake, without
    BEQ      @free                      ; margin_freeze); into the reserve with it on
    LDA      WV_DOZE
    STA      SLEEP,x
    JSR      to_reserve
    BCC      @next
    LDA      #$00
    JMP      @free
@free:
    STA      SLEEP,x
    INC      WV_FREE
@next:
    INX
    CPX      #SLOTS
    BCC      @check
    LDA      WV_LENT                    ; slot 21 given back: not free
    BEQ      @rts
    DEC      WV_FREE
    JMP      back_last
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The object loop ($E130, in place of JSR $E156): an asleep object is not run.
wide_dispatch:
    LDA      SLEEP,x
    BNE      @asleep
    JMP      RUN_OBJECT
@asleep:
    RTS

; ---------------------------------------------------------------------------- ;
; Bank 12: the collision pass's target ($8ADD, in place of LDA $0616,X): an asleep object is
; none (A = 0).
wide_target:
    LDA      SLEEP,x
    BNE      @none
    LDA      OBJ_STATE,x
    RTS
@none:
    LDA      #$00
    RTS

; ---------------------------------------------------------------------------- ;
; Bank 2: an object's sprites ($8071, in place of JSR $8160): the object noted, then the game's
; placement (which drops the object by pulling its caller's return).
wide_obj:
    STX      WV_OBJ
    JMP      PLACE_OBJECT

; ---------------------------------------------------------------------------- ;
; Bank 2: an object whose screen x ($05:$04) is not 0-255 ($81A0, in place of the test of 32
; pixels): C clear when it is drawn, within M + 32 pixels of the screen.
wide_cull:
    LDA      SCREEN_X_HI
    BMI      @left
    LDA      SCREEN_X_LO                ; right: x < 256 + M + 32
    CMP      WV_RL
    LDA      SCREEN_X_HI
    SBC      WV_RH
    RTS
@left:
    LDA      SCREEN_X_LO                ; left: x >= -(M + 32)
    CMP      WV_LL
    LDA      SCREEN_X_HI
    SBC      WV_LH
    BCS      @keep
    SEC
    RTS
@keep:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; Bank 2: a sprite's x ($8085 and $80D5, in place of JSR $812A): Z set when the sprite is kept,
; as the game's; one in the margin is kept with the high byte of its x, and the grey of an
; asleep object with the option.
wide_spr_x:
    JSR      SPRITE_X
    BEQ      @done                      ; 0-255: the game's own
    STA      WV_HI
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @out
    LDA      OAM_X,x                    ; 256 + low < 256 + M
    CMP      WV_M
    BCS      @out
    BCC      @show
@left:
    LDA      OAM_X,x                    ; low - 256 >= -M
    CLC
    ADC      WV_M
    BCC      @out
@show:
    LDA      WV_HI
    STA      WIDE_SPRHI,x
    STY      WV_T
    LDY      WV_OBJ
    LDA      SLEEP,y
    AND      WV_TINT_ON
    LDY      WV_T
    STA      WIDE_SPRHI + 1,x
    LDA      #$00
@done:
    RTS
@out:
    LDA      #$01
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the aid smooth_scroll; the gameplay loop's wait, $F8DD, in place of
; JSR $C175: the frame's logic done, the camera is the one the next picture shows): the camera
; across reported to Zaxnes, with Felix's x fraction when the camera follows him.
wide_smooth:
    LDA      CAMERA_LOW
    STA      REPORT + 1
    LDA      CAMERA_HIGH
    STA      REPORT + 2
    LDY      #$01                       ; the camera alone
    LDA      OBJ_X_LO                   ; Felix x - 112 = the camera: following him
    SEC
    SBC      #FELIX_OFFSET
    CMP      CAMERA_LOW
    BNE      @report
    LDA      OBJ_X_HI
    SBC      #$00
    CMP      CAMERA_HIGH
    BNE      @report
    LDA      OBJ_SUBPIXEL
    STA      REPORT + 3
    LDY      #$03                       ; and its fraction
@report:
    STY      REPORT
    JMP      WAIT_NMI

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the pads' read ends ($C9A1, in place of STA $00 /
; RTS). Select pressed in a stage ($28 = 4 or 5) ends it: $03B7, the game's "stage over", held set
; each frame until the stage changes ($33); the game's own end of the stage follows ($FA20), then
; the next one.
wide_select:
    STA      $00
    LDA      $2E                        ; Select pressed this frame
    AND      #$04
    BEQ      @armed
    LDA      $28                        ; in a stage: 4 or 5
    AND      #$FE
    CMP      #$04
    BNE      @armed
    LDA      $33
    STA      WV_SKIP_STAGE
    LDA      #$01
    STA      WV_SKIP
@armed:
    LDA      WV_SKIP
    BEQ      @done
    LDA      $33
    CMP      WV_SKIP_STAGE
    BEQ      @hold
    LDA      #$00                       ; the next stage has started
    STA      WV_SKIP
    RTS
@hold:
    LDA      #$01
    STA      $03B7
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; The removal test of an object ($E035, in place of LDA $00 / SEC, $00:$01 its unit): outside
; the game's window or the wide view, the wider of the two (with the margins' objects), removed
; as the game removes one past its window ($E054); else kept (A = 0, as the game's RTS).
wide_gone:
    LDA      WV_M
    BEQ      @game
    SEC                                 ; left of both the window and the wide view: removed
    LDA      $00
    SBC      WINDOW_LEFT
    LDA      $01
    SBC      WINDOW_LEFT + 1
    BPL      @inside_left
    SEC
    LDA      $00
    SBC      WV_WLL
    LDA      $01
    SBC      WV_WLH
    BMI      @gone
@inside_left:
    SEC                                 ; right of both: removed
    LDA      WINDOW_RIGHT
    SBC      $00
    LDA      WINDOW_RIGHT + 1
    SBC      $01
    BPL      @kept
    SEC
    LDA      WV_WRL
    SBC      $00
    LDA      WV_WRH
    SBC      $01
    BMI      @gone
@kept:
    LDA      #$00
    RTS
@game:                                  ; the game's own test
    LDA      $00
    SEC
    SBC      WINDOW_LEFT
    LDA      $01
    SBC      WINDOW_LEFT + 1
    AND      #$50
    BNE      @gone
    LDA      WINDOW_RIGHT
    SEC
    SBC      $00
    LDA      WINDOW_RIGHT + 1
    SBC      $01
    AND      #$80
    BNE      @gone
    RTS
@gone:
    JMP      GONE_REMOVE

; ---------------------------------------------------------------------------- ;
; An object's terrain test ($F284, in place of STA $00 / LDA ($00),Y; $04:$05 its x, Y the
; metatile row, ($00) its column in the ring): the ring's metatile while the ring holds the
; column (the game's own), else the column decoded from the stage (wide_column), as the game
; would have decoded it into the ring. X kept.
wide_cell:
    STA      $00
    LDA      WV_M
    BEQ      @ring
    LDA      $04                        ; the column: x / 16
    STA      WV_CL
    LDA      $05
    CMP      #$80
    ROR      A
    ROR      WV_CL
    CMP      #$80
    ROR      A
    ROR      WV_CL
    CMP      #$80
    ROR      A
    ROR      WV_CL
    CMP      #$80
    ROR      A
    ROR      WV_CL
    STA      WV_CH
    JSR      ring_window
    SEC                                 ; left of the ring's first column: decoded
    LDA      WV_CL
    SBC      WV_RFL
    LDA      WV_CH
    SBC      WV_RFH
    BMI      @decode
    SEC                                 ; right of its last one: decoded
    LDA      WV_RLL
    SBC      WV_CL
    LDA      WV_RLH
    SBC      WV_CH
    BMI      @decode
@ring:
    LDA      ($00),y
    RTS
@decode:
    STY      WV_ROW
    STX      WV_X
    LDA      $00
    STA      WV_S0
    LDA      $01
    STA      WV_S1
    JSR      wide_column
    LDA      WV_S0
    STA      $00
    LDA      WV_S1
    STA      $01
    LDX      WV_X
    LDY      WV_ROW
    BCS      @ring                      ; not decoded: the ring's, as the game reads it
    CPY      #ROWS
    BCS      @empty
    TYA
    CLC
    ADC      WV_SLOT
    TAY
    LDA      CACHE,y
    LDY      WV_ROW
    RTS
@empty:
    LDA      #$00
    RTS


; The columns (16 pixels) the ring holds for sure: [WV_RF, WV_RL], from the cursors with 12
; units of reach (the decoder's).
ring_window:
    SEC
    LDA      CURSOR_LEFT
    SBC      #RING_REACH
    STA      WV_RFL
    LDA      CURSOR_LEFT + 1
    SBC      #$00
    CMP      #$80
    ROR      A
    ROR      WV_RFL
    STA      WV_RFH
    CLC
    LDA      CURSOR_RIGHT
    ADC      #RING_REACH
    STA      WV_RLL
    LDA      CURSOR_RIGHT + 1
    ADC      #$00
    CMP      #$80
    ROR      A
    ROR      WV_RLL
    STA      WV_RLH
    RTS

; Each frame (wide_page): the cached columns the ring holds now dropped, the ring the game's say
; on them (it changes its cells: a block hit); one out of it again is decoded afresh, as the game
; decodes it.
cache_trim:
    JSR      ring_window
    LDX      #$07
@slot:
    LDA      WV_CV,x
    BEQ      @next
    SEC
    LDA      WV_CKL,x
    SBC      WV_RFL
    LDA      WV_CKH,x
    SBC      WV_RFH
    BMI      @next
    SEC
    LDA      WV_RLL
    SBC      WV_CKL,x
    LDA      WV_RLH
    SBC      WV_CKH,x
    BMI      @next
    LDA      #$00
    STA      WV_CV,x
@next:
    DEX
    BPL      @slot
    RTS

; The column WV_CL:WV_CH's 24 metatiles, from the cache or decoded into it: WV_SLOT its offset,
; C clear; C set when it cannot be read. Uses $00, $01.
wide_column:
    LDA      COLUMN_POINTERS            ; another stage: the cache emptied
    CMP      WV_KEY
    BNE      @flush
    LDA      COLUMN_POINTERS + 1
    CMP      WV_KEY + 1
    BNE      @flush
    LDA      STAGE_BANK
    CMP      WV_KEY + 2
    BNE      @flush
    LDA      LAST_COLUMN
    CMP      WV_KEY + 3
    BEQ      @kept
@flush:
    LDA      COLUMN_POINTERS
    STA      WV_KEY
    LDA      COLUMN_POINTERS + 1
    STA      WV_KEY + 1
    LDA      STAGE_BANK
    STA      WV_KEY + 2
    LDA      LAST_COLUMN
    STA      WV_KEY + 3
    LDX      #$07
    LDA      #$00
@clear:
    STA      WV_CV,x
    DEX
    BPL      @clear
@kept:
    LDA      WV_CH                      ; past the stage's ends: its first or last column, as
    BPL      @not_left                  ; the decoder frames it
    LDA      #$00
    STA      WV_CL
    STA      WV_CH
@not_left:
    CLC                                 ; the last: (farthest + 248) / 16 - 1
    LDA      FARTHEST_LOW
    ADC      #248
    STA      WV_UNL
    LDA      FARTHEST_HIGH
    ADC      #$00
    LSR      A
    ROR      WV_UNL
    LSR      A
    ROR      WV_UNL
    LSR      A
    ROR      WV_UNL
    LSR      A
    ROR      WV_UNL
    STA      WV_UNH
    LDA      WV_UNL
    BNE      @low
    DEC      WV_UNH
@low:
    DEC      WV_UNL
    SEC
    LDA      WV_UNL
    SBC      WV_CL
    LDA      WV_UNH
    SBC      WV_CH
    BPL      @find
    LDA      WV_UNL
    STA      WV_CL
    LDA      WV_UNH
    STA      WV_CH
@find:
    LDX      #$07
@look:
    LDA      WV_CV,x
    BEQ      @miss
    LDA      WV_CKL,x
    CMP      WV_CL
    BNE      @miss
    LDA      WV_CKH,x
    CMP      WV_CH
    BEQ      @hit
@miss:
    DEX
    BPL      @look
    LDX      WV_NEXTS                   ; a new slot, in turn
    INX
    TXA
    AND      #$07
    STA      WV_NEXTS
    TAX
    LDA      #$00
    STA      WV_CV,x
    JSR      slot_offset
    LDA      MAP_BANK                   ; the stage's banks mapped for the read
    STA      WV_BANKS
    LDA      STAGE_BANK
    AND      #$7F
    STA      MAP_BANK
    JSR      MAP_BANKS
    JSR      decode_column
    PHP
    LDA      WV_BANKS                   ; the game's banks back
    STA      MAP_BANK
    JSR      MAP_BANKS
    PLP
    BCS      @fail
    LDX      WV_NEXTS
    LDA      WV_CL
    STA      WV_CKL,x
    LDA      WV_CH
    STA      WV_CKH,x
    LDA      #$01
    STA      WV_CV,x
    CLC
    RTS
@hit:
    JSR      slot_offset
    CLC
@fail:
    RTS

; WV_SLOT = 24 X.
slot_offset:
    TXA
    ASL      A
    ASL      A
    ASL      A
    STA      WV_SLOT
    ASL      A
    CLC
    ADC      WV_SLOT
    STA      WV_SLOT
    RTS

; The column's bytes as $EFB8 decodes them, into CACHE + WV_SLOT (the stage's banks mapped);
; C set when the column's pointer is not in the banks or its bytes run past 64.
decode_column:
    LDA      WV_CL                      ; the unit: 2 c
    ASL      A
    STA      WV_UNL
    LDA      WV_CH
    ROL      A
    STA      WV_UNH
    CMP      LAST_COLUMN                ; the game's own test ($F071): past the last, the
    BCC      @unit                      ; repeated column
    LDA      WV_UNL
    CMP      LAST_COLUMN + 1
    BCC      @unit
    LDA      REPEATED_COLUMN + 1
    STA      WV_UNL
    LDA      REPEATED_COLUMN
    STA      WV_UNH
@unit:
    CLC                                 ; its pointer
    LDA      COLUMN_POINTERS
    ADC      WV_UNL
    STA      $00
    LDA      COLUMN_POINTERS + 1
    ADC      WV_UNH
    STA      $01
    BMI      @in_rom
    SEC
    RTS
@in_rom:
    LDY      #$00
    LDA      ($00),y
    STA      WV_DL
    INY
    LDA      ($00),y
    STA      WV_OVL                     ; bit 7 clear: an overlay too
    ORA      #$80
    AND      #$BF
    STA      WV_DH
    LDA      #$00
    STA      WV_CN
    STA      WV_GUARD
@byte:
    LDA      WV_CN
    CMP      #ROWS
    BCC      @more
    JMP      @overlay
@more:
    INC      WV_GUARD
    LDA      WV_GUARD
    CMP      #65
    BCC      @read
    SEC
    RTS
@read:
    JSR      next_byte
    CMP      #$80
    BCS      @packed
    JSR      put_metatile
    JMP      @byte
@packed:
    CMP      #$FC                       ; a run of the table: the column's first byte only
    BCC      @pair
    LDY      WV_GUARD
    CPY      #$01
    BEQ      @run
@pair:
    AND      #$7F                       ; a pair: count, metatile at ($CE) + 2 (b & $7F)
    ASL      A
    CLC
    ADC      PAIRS
    STA      $00
    LDA      PAIRS + 1
    ADC      #$00
    STA      $01
    LDY      #$00
    LDA      ($00),y
    STA      WV_CNT
    INY
    LDA      ($00),y
    STA      WV_TILE
@repeat:
    LDA      WV_TILE                    ; at least once (DEY / BNE: 0 is 256)
    JSR      put_metatile
    DEC      WV_CNT
    BNE      @repeat
    JMP      @byte
@run:
    AND      #$03                       ; a run: the table from $00, $18, $30 or $48 (24 times
    ASL      A                          ; b & 3, worked out: a table of the zone reads the PPU),
    ASL      A                          ; the next byte its length
    ASL      A
    STA      WV_I
    ASL      A
    CLC
    ADC      WV_I
    STA      WV_I
    JSR      next_byte
    STA      WV_CNT
    CLC
    ADC      WV_I
    STA      WV_END
    LDA      WV_CNT
    BNE      @run_loop
    LDY      WV_I                       ; the game writes one byte before it tests the end
    LDA      RUNS,y
    JSR      put_metatile
    JMP      @byte
@run_loop:
    LDA      WV_I
    CMP      WV_END
    BCC      @run_put
    JMP      @byte
@run_put:
    TAY
    LDA      RUNS,y
    JSR      put_metatile
    INC      WV_I
    JMP      @run_loop
@overlay:
    LDA      WV_OVL                     ; the overlay ($F088): entries from ($7000 + (map + u) / 2)
    BMI      @done
    CLC
    LDA      OVERLAY_BASE
    ADC      WV_UNL
    STA      $00
    LDA      OVERLAY_BASE + 1
    ADC      WV_UNH
    LSR      A
    ROR      $00
    AND      #$07
    ORA      #>OVERLAY_INDEX
    STA      $01
    LDY      #$00
    LDA      ($00),y
    STA      WV_I
    LDA      #$00
    STA      WV_CNT                     ; 256 entries at most
@entry:
    LDY      WV_I
    LDA      OVERLAY_ROWS,y
    PHA
    AND      #$1F
    CMP      #ROWS
    BCS      @skip
    CLC
    ADC      WV_SLOT
    TAX
    LDA      OVERLAY_TILES,y
    STA      CACHE,x
@skip:
    PLA
    BMI      @done
    INC      WV_I
    DEC      WV_CNT
    BNE      @entry
@done:
    CLC
    RTS

; The column's next byte (WV_DL:WV_DH), in A.
next_byte:
    LDA      WV_DL
    STA      $00
    LDA      WV_DH
    STA      $01
    LDY      #$00
    LDA      ($00),y
    INC      WV_DL
    BNE      @same
    INC      WV_DH
@same:
    RTS

; A metatile into the column's next row (none past the 24th).
put_metatile:
    LDY      WV_CN
    CPY      #ROWS
    BCS      @past
    PHA
    TYA
    CLC
    ADC      WV_SLOT
    TAX
    PLA
    STA      CACHE,x
@past:
    INC      WV_CN
    RTS


; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, with the objects made ahead): the map's objects made ahead go to
; extra objects past the game's 12 enemy slots, so that they never take the slots the game's own
; spawns need (without it they wait for 3 free). Each frame each entry awake runs its behaviour
; in a free slot, or slot 21 lent (after the game's object loop), and each gets its animation
; step and sprites there (at the sprite builder's end); once the game's window holds it, it goes
; to a free slot (the game's own object from then on, as an asleep one wakes); past the wide view
; it is removed, its cell free again.

.macro RS_FIELD k, op
.if k < 22
    op      $0600 + 22 * k + LAST_SLOT
.else
    op      SLEEP + LAST_SLOT
.endif
.endmacro

; C set when the pass ahead may make a column: MIN_FREE slots free, or the reserve with room.
may_make:
    LDA      WV_FREE
    CMP      #MIN_FREE
    BCS      @rts
    JSR      reserve_room
@rts:
    RTS

; Emptied while it is off and when the camera jumps 64 pixels or more (a death, a stage).
reserve_check:
    LDA      WV_AHEAD
    BEQ      @off
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
@off:
    STA      WV_RES
    ORA      WV_RSANY
    BEQ      @rts
    LDA      WV_RES
    BEQ      @empty
    SEC
    LDA      CAMERA_LOW
    SBC      WV_RPCL
    TAY
    LDA      CAMERA_HIGH
    SBC      WV_RPCH
    BEQ      @small
    CMP      #$FF
    BNE      @empty
    CPY      #$C0
    BCS      @keep
    BCC      @empty
@small:
    CPY      #$40
    BCC      @keep
@empty:
    LDX      #RS_MAX - 1                ; each entry dropped, its cell free again (the game makes
    LDA      #$00                       ; it again)
    STA      WV_RSANY
@clear:
    LDA      RS_USED,x
    BEQ      @none
    LDA      #$00
    STA      RS_USED,x
    LDY      RS_CELL,x
    LDA      CELL_KIND,y
    AND      #$7F
    STA      CELL_KIND,y
    LDA      CELL_ROW,y
    AND      #$BF
    STA      CELL_ROW,y
@none:
    DEX
    BPL      @clear
@keep:
    LDA      CAMERA_LOW
    STA      WV_RPCL
    LDA      CAMERA_HIGH
    STA      WV_RPCH
@rts:
    RTS

; C set, Y a free entry, when the reserve is on with room.
reserve_room:
    LDA      WV_RES
    BEQ      @none
    LDY      #RS_MAX - 1
@look:
    LDA      RS_USED,y
    BEQ      @yes
    DEY
    BPL      @look
@none:
    CLC
    RTS
@yes:
    SEC
    RTS

; Slot X into entry WV_RI, entry WV_RI into slot X (X kept).
copy_out:
    LDY      WV_RI
.repeat 22, k
    LDA      $0600 + 22 * k,x
    STA      RS_F + 16 * k,y
.endrepeat
    LDA      SLEEP,x
    STA      RS_SLEEP,y
    RTS

copy_in:
    LDY      WV_RI
.repeat 22, k
    LDA      RS_F + 16 * k,y
    STA      $0600 + 22 * k,x
.endrepeat
    LDA      RS_SLEEP,y
    STA      SLEEP,x
    RTS

; Slot 21 lent (its object kept aside, the slot free), given back.
lend_last:
    LDA      WV_LENT
    BEQ      @lend
    RTS
@lend:
.repeat RS_FIELDS, k
    RS_FIELD k, LDA
    STA      WV_KEEP + k
.endrepeat
    LDA      #$00
    STA      OBJ_STATE + LAST_SLOT
    STA      SLEEP + LAST_SLOT
    LDA      #$01
    STA      WV_LENT
    RTS

back_last:
    LDA      WV_LENT
    BNE      @back
    RTS
@back:
.repeat RS_FIELDS, k
    LDA      WV_KEEP + k
    RS_FIELD k, STA
.endrepeat
    LDA      #$00
    STA      WV_LENT
    RTS

; Object X, made ahead, into the reserve while it has room (C set), its slot free (X kept).
to_reserve:
    JSR      reserve_room
    BCC      @rts
    STY      WV_RI
    LDA      #$01
    STA      RS_USED,y
    STA      WV_RSANY
    JSR      copy_out
    LDA      #$00
    STA      OBJ_STATE,x
    STA      SLEEP,x
    SEC
@rts:
    RTS

; Each entry: once the game's window holds it, to a free slot (awake, the game's object); past
; the wide view (or no objects made ahead), removed and its cell free again. WV_FREE kept.
reserve_tend:
    LDA      WV_RSANY
    BNE      @go
    RTS
@go:
    LDX      #RS_MAX - 1
@entry:
    LDA      RS_USED,x
    BNE      @used
    JMP      @next
@used:
    LDA      WV_AHEAD
    BEQ      @remove
    LDA      RS_X_LO,x                  ; its unit
    STA      WV_T
    LDA      RS_X_HI,x
    JSR      units
    STA      WV_UH
    LDA      WV_T
    STA      WV_UL
    SEC                                 ; within the game's window?
    SBC      WINDOW_LEFT
    LDA      WV_UH
    SBC      WINDOW_LEFT + 1
    BMI      @outside
    SEC
    LDA      WINDOW_RIGHT
    SBC      WV_UL
    LDA      WINDOW_RIGHT + 1
    SBC      WV_UH
    BMI      @outside
    LDA      WV_FREE                    ; to a free slot
    BEQ      @next
    STX      WV_RI
    LDX      #FIRST_ENEMY
@free:
    LDA      OBJ_STATE,x
    BEQ      @hand
    INX
    CPX      #SLOTS
    BCC      @free
    LDX      WV_RI
    JMP      @next
@hand:
    JSR      copy_in
    LDA      #$00
    STA      SLEEP,x
    DEC      WV_FREE
    LDX      WV_RI
    STA      RS_USED,x
    JMP      @next
@outside:
    SEC                                 ; past the wide view: removed
    LDA      WV_UL
    SBC      WV_WLL
    LDA      WV_UH
    SBC      WV_WLH
    BMI      @remove
    SEC
    LDA      WV_WRL
    SBC      WV_UL
    LDA      WV_WRH
    SBC      WV_UH
    BPL      @next
@remove:
    LDA      #$00
    STA      RS_USED,x
    LDY      RS_CELL,x
    LDA      CELL_KIND,y
    AND      #$7F
    STA      CELL_KIND,y
    LDA      CELL_ROW,y
    AND      #$BF
    STA      CELL_ROW,y
@next:
    DEX
    BMI      @done
    JMP      @entry
@done:
    RTS

; X a free enemy slot, else slot 21 lent: where entry WV_RI takes its turn (copied in).
turn_begin:
    LDX      #FIRST_ENEMY
@look:
    LDA      OBJ_STATE,x
    BEQ      @free
    INX
    CPX      #SLOTS
    BCC      @look
    JSR      lend_last
    LDX      #LAST_SLOT
@free:
    STX      WV_RSLOT
    JMP      copy_in

; After a turn: gone (the entry free), else back into it; the slot free again, slot 21 back.
turn_end:
    LDX      WV_RSLOT
    LDA      OBJ_STATE,x
    BNE      @alive
    LDY      WV_RI
    STA      RS_USED,y
    BEQ      @slot
@alive:
    JSR      copy_out
@slot:
    LDA      #$00
    STA      OBJ_STATE,x
    STA      SLEEP,x
    JMP      back_last

; The object loop's end ($E144, in place of LDA #0 / STA $0420): each entry awake runs its
; behaviour in its slot; then the game's code (A = 0).
wide_run:
    LDA      WV_RSANY
    BEQ      @end
    LDA      #$00
    STA      WV_RI
@entry:
    LDY      WV_RI
    LDA      RS_USED,y
    BEQ      @next
    LDA      RS_SLEEP,y
    BNE      @next
    JSR      turn_begin
    JSR      RUN_OBJECT
    JSR      turn_end
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCC      @entry
@end:
    LDA      #$00
    STA      $0420
    RTS

; The sprite builder's end ($FB04, $FB0A, in place of JMP $E1DD; bank 2 mapped): each entry's
; animation step and sprites in its slot, then the game's.
wide_spr_end:
    LDA      WV_RSANY
    BEQ      @end
    LDA      #$00
    STA      WV_RI
@entry:
    LDY      WV_RI
    LDA      RS_USED,y
    BEQ      @next
    JSR      turn_begin
    JSR      ANIMATE_ONE
    LDX      WV_RSLOT
    JSR      DRAW_ONE
    JSR      turn_end
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCC      @entry
@end:
    JMP      SPRITES_END

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the Felix the Cat (USA) widescreen hack pack.

Usage: python -I tools/build.py <Felix the Cat (USA) or (Europe).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3, each hook a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked by Zaxnes before it applies them, with checks
of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when
not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked, its registers and RAM at $3000-$3FFF (widescreen MMC5). Nothing
goes in the game's free space and the ROM keeps its size. Felix the Cat (Europe) gets its own
pack (PAL; -D EUROPE: the same code and RAM, its fixed bank's code moved, EUROPE_PLACES).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x2CAAE01C         # Felix the Cat (USA), data without the iNES header
EUROPE = 0xFBD48274             # Felix the Cat (Europe)
PRG_SIZE = 0x20000
BANK_SIZE = 0x2000              # MMC3: 8 KiB PRG banks, 14 and 15 fixed at $C000-$FFFF
PACK_START = 0x2000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA
BCC = 0x90


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


def offset_of(bank, address):
    """File offset (data without header) of `address` in 8 KiB PRG bank `bank`; the fixed banks
    14 and 15 are at $C000 and $E000 (bank None)."""
    if address >= 0xC000:
        bank = 14 if address < 0xE000 else 15
    return bank * BANK_SIZE + (address & 0x1FFF)


def pack_place(bank, address):
    """The place of format 2: the 16 KiB bank of the offset, and the address with the offset's
    place in that bank."""
    offset = offset_of(bank, address)
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def hooks(sym):
    """The widescreen's patches: (bank, address, original bytes, new bytes); bank None for the
    fixed banks."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # NMI's end (LDA $29 / ORA #$80 / STA $29): the settings for the next frame.
    put(None, 0xC13A, 'a5 29 09 80 85 29', jsr(sym['wide_nmi']))
    # The gameplay sprite builder's start (JSR $C9C8): a fresh page of high bytes.
    put(None, 0xFACD, '20 c8 c9', jsr(sym['wide_page']))
    # Bank 2: an object's placement, its test of 32 pixels, each sprite's x.
    put(2, 0x8071, '20 60 81', jsr(sym['wide_obj']))
    put(2, 0x81A0, 'a5 04 c9 20 90 d0 c9 e0 b0 cc 68 68 60',
        jsr(sym['wide_cull']) + branch(BCC, 0x81A3, 0x8176) + bytes.fromhex('68 68 60'))
    put(2, 0x8085, '20 2a 81', jsr(sym['wide_spr_x']))
    put(2, 0x80D5, '20 2a 81', jsr(sym['wide_spr_x']))
    # The object loop of the enemies' slots (JSR $E156): an asleep object is not run.
    put(None, 0xE130, '20 56 e1', jsr(sym['wide_dispatch']))
    # The reserve (margin_reserve): its entries' behaviours after the object loop, their
    # animation and sprites at the sprite builder's end.
    put(None, 0xE144, 'a9 00 8d 20 04', jsr(sym['wide_run']))
    put(None, 0xFB04, '4c dd e1', jmp(sym['wide_spr_end']))
    put(None, 0xFB0A, '4c dd e1', jmp(sym['wide_spr_end']))
    # Bank 12: the collision pass's target (LDA $0616,X): an asleep object is none.
    put(12, 0x8ADD, 'bd 16 06', jsr(sym['wide_target']))
    # The removal test of an object (LDA $00 / SEC, its unit): the wider of the game's window and
    # the wide view.
    put(None, 0xE035, 'a5 00 38', jmp(sym['wide_gone']))
    # An object's terrain test (STA $00 / LDA ($00),Y): past the ring, the column decoded.
    put(None, 0xF284, '85 00 b1 00', jsr(sym['wide_cell']))
    return out


# The game's code the hack's code relies on: (bank, address, length). The sprite builder's x of a
# sprite and the placement of an object (bank 2), the bank selection the page hook goes on to, the
# wait for the NMI the smooth scrolling goes on to;
CHECKS = [(2, 0x812A, 0x24), (2, 0x8160, 0x40), (None, 0xC9C8, 7), (None, 0xC175, 14),
          # The object run the loop goes on to, the map's spawn of a column the objects made
          # ahead come from (and the cell lookup it calls), the collision pass's next test.
          (None, 0xE156, 0x29), (None, 0xF114, 0xD4), (None, 0xF0E5, 0x2F), (12, 0x8AE0, 5),
          # The removal the wider test goes on to, the banks' mapping the terrain read uses.
          (None, 0xE054, 0x1D), (None, 0xC90C, 0x2E),
          # The reserve: the animation step and sprites of one object, the sprite page's end.
          (2, 0x8022, 0x40), (2, 0x8062, 0x0F), (2, 0x814E, 0x12), (None, 0xE1DD, 6)]

# The testing aid: Felix never hurt by a touch (the contact's test of $03CD, which a hit sets to
# $FF, reads 1: the game's "already hurt"). Pits and the timer still take a life.
INVINCIBLE = [(None, 0xDFF8, 'ad cd 03', 'a9 01 ea')]
# Level select: the pads' read ends (STA $00 / RTS) on the level select's check.
LEVEL_SELECT = (None, 0xC9A1, '85 00 60')
# Smooth scrolling: the gameplay loop's wait reports the camera first.
SMOOTH = (None, 0xF8DD, '20 75 c1')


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


# Where Felix the Cat (Europe) has the USA's places of the fixed bank the pack hooks or checks
# (found by their bytes, the operands into the fixed bank left out): its code 3 bytes later around
# $C9xx, 11 bytes earlier further on; banks 2 and 12 the same.
EUROPE_PLACES = {
    0xFACD: 0xFAC2, 0xE130: 0xE125, 0xC9C8: 0xC9CB, 0xE156: 0xE14B, 0xF114: 0xF109,
    0xF0E5: 0xF0DA, 0xDFF8: 0xDFED, 0xF8DD: 0xF8D2, 0xC9A1: 0xC9A4,
    0xE035: 0xE02A, 0xF284: 0xF279, 0xE054: 0xE049, 0xC90C: 0xC90F,
    0xE144: 0xE139, 0xFB04: 0xFAF9, 0xFB0A: 0xFAFF, 0xE1DD: 0xE1D2,
}
# Its hooks whose bytes differ (a JSR's target moved).
EUROPE_ORIGINAL = {0xFACD: '20 cb c9', 0xE130: '20 4b e1', 0xFB04: '4c d2 e1', 0xFB0A: '4c d2 e1'}


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    europe = zlib.crc32(data) == EUROPE
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble((['EUROPE'] if europe else []) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    def moved(bank, address):
        if europe and bank is None:
            return EUROPE_PLACES.get(address, address)
        return address

    def place(bank, address):
        return pack_place(bank, moved(bank, address))

    name = 'Felix the Cat (Europe) widescreen' if europe else 'Felix the Cat (USA) widescreen'
    result = hackpack.Pack(name, code[:used], region='pal' if europe else 'ntsc', mappers=(4,))
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for bank, address, length in CHECKS:
        core.check(*place(bank, address), length)
    for bank, address, original, new in hooks(sym):
        if europe and bank is None and address in EUROPE_ORIGINAL:
            original = bytes.fromhex(EUROPE_ORIGINAL[address])
        at = offset_of(bank, moved(bank, address))
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        core.hook(*place(bank, address), original, new)
    aid = result.component('invincible').group('invincible', label='Invincible',
                                               label_fr='Invincible')
    for bank, address, original, new in INVINCIBLE:
        aid.hook(*place(bank, address), original, bytes.fromhex(new))
    select = result.component('level_select').group(
        'level_select', label='Level select (Select: next stage)',
        label_fr='Sélecteur de niveau (Select : niveau suivant)')
    bank, address, original = LEVEL_SELECT
    select.hook(*place(bank, address), original, jmp(sym['wide_select']))
    smooth = result.component('smooth_scroll').group('smooth_scroll',
                                                     label='Smooth scrolling (from game RAM)',
                                                     label_fr='Défilement lissé (RAM du jeu)')
    bank, address, original = SMOOTH
    smooth.hook(*place(bank, address), original, jsr(sym['wide_smooth']))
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
    assert zlib.crc32(data) in (SOURCE_CRC, EUROPE), 'not Felix the Cat (USA) or (Europe)'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
