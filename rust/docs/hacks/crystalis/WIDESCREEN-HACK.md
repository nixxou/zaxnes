# Crystalis (USA): the widescreen hack

This document describes completely the modification of *Crystalis (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `crystaliswide/disasm` (`SOURCE.txt`): the crystalisdisassembly
project's, which rebuilds the ROM bank by bank (16 KiB PRG banks, the fixed code in
`crystalis_prg_0xF.asm`), with the game's area data checked against the nametables.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Crystalis (USA)*, MMC3, 256 KiB PRG, 128 KiB CHR-ROM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `1335CB05` |
| Pack | `crystalis-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in the fixed bank (`$E000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC3: 8 KiB banks, `$C000`-`$FFFF` fixed (the code of `crystalis_prg_0xF.asm`).
- An area (`$6C`) is a grid of screens. Its header is at the address of the area table (PRG
  `$14300`, two bytes an area; the addresses are of the bank pair at PRG `$14000`, CPU
  `$8000`-`$BFFF`). Its first word leads to the layout: music, width less one, height less one,
  animation, extended screens (the houses' single screens), then the screens row by row. Its
  second word leads to the graphics: three palettes, the tileset (`$80`-`$AC`, the tileset index
  bits 2-6) and its effects page. Its fifth word lists its flags, pairs of a flag and a screen.
- The game keeps the area's screens at `$6300` (8 a row) and, a byte a row and a bit a column,
  the screens whose flag of `$64C0` is set at `$62F0`.
- A screen is 16 x 15 metatiles of 16 x 16 pixels at PRG `screen * $100` (bank `screen >> 5` at
  `$A000`, page `screen & $1F`, `$9A55` in PRG bank `$0D`). A metatile's four tiles are in the
  tileset's four tables of `$100` bytes (PRG `$10000 + index * $400`: top left, top right,
  bottom left, bottom right), its palette two bits of the tileset's attribute table (PRG
  `$13000 + index * $40`, four metatiles a byte, the first in the low bits).
- On a screen whose bit is set, a metatile whose effects byte (PRG bank 9 at `$A000`, the
  effects byte the page) has bit 3 shows the tileset's alternate instead (PRG
  `$13E00 + index * $20`; bank `$0D` `$9A99`-`$9AB7`): a wall gone, a door opened.
- The NMI (`$F3B6`) copies the camera to `$07D8`-`$07DB` (x in pixels, y in screens of 240
  lines and the line in the screen) for the frame, and ends with `JSR $F6AD` at `$F417`; the main
  loop waits for it at `$C900`.
- The game scrolls one nametable 32 tiles wide (horizontal mirroring) that holds the area's tile
  row `r` at row `r` mod 30 and column `c` at column `c` mod 32; the status bar is in the other
  one (`$2B00`), shown from a raster split. The game hides the leftmost 8 pixels, where it keeps
  the column it draws next.

## 3. The hack

- **The margins** are not the nametables' (they would repeat the screen): Zaxnes' margin decoder
  for this game (`rust/crates/zax-nes/src/wide_decode/crystalis.rs`) gives every tile of the
  margins from the area's data as the game draws it: its screens (`$6300`), their metatiles, the
  alternates of the swapped screens, the tileset's tiles and palettes. A row is placed by its
  nametable row against the camera, and checked against the centre: a row too little of which
  shows the map (the title, a change of area) keeps empty margins; a row under a dialog keeps the
  map in its margins when a row 8 or 12 tiles away shows it. The status bar keeps empty margins.
  Past the area's edges there is nothing: the margins show the backdrop, as do the houses' single
  screens. The masked leftmost column is decoded too (the status bar's is the backdrop).
- **The columns beside the seam** (`redrawn_left_columns` 4, `redrawn_right_columns` 3): the
  metatile the game draws next (hidden at the left, or past the right edge with a fine x) shares
  its attribute byte with the metatile beside it, and the game writes the whole byte for the
  incoming one: screen columns 1-3 at the left, 29-31 at the right as the camera's column modulo
  4 has it, show their own tiles in the incoming metatile's colours, a band of the wrong palette
  at the 4:3 edge (a red band down a yellow path in the owner's movies of 2026-12-30 and
  2026-12-31, Leaf). The decoder redraws those columns: the map's tile and palette where the game
  shows the map's tile, else the game's own tile in its own colours (a dialog, the status bar,
  past the area's edge). The nametable being 32 columns wide, the metatile the NMI's write queue
  (`$C67D`, a `$6200` entry with bit 6 of its address' high byte: a column, `$2000` bit 2) puts
  in past one edge lands in the ring's columns at the other edge, which show it: columns 1-2 at
  the left show columns 33-34 (scrolling right), columns 30-31 at the right show columns -2 to -1
  (scrolling left). Where those columns show the map's tile of the column 32 away, the decoder
  gives the map's own tile.
- **The camera's x** (`$07D8`) is signed: it stops at -1 (`$FFFF`) at an area's left edge.
- **The status bar's split** (`decodes_split_strips`, `ends_rows_at_splits`): the IRQ on line 191
  (`$F55B`, `$2006` = `$2B00`) shows the status bar's first row from its fine Y 2, six lines
  (191-196, the box's top frame) of which the PPU keeps no row (it keeps a row on its fine Y 1
  line). The core notes the split (a second `$2006` write of a visible line changing the scroll
  down) and, for this decoder, ends the playfield's rows at it: the strip under the playfield's
  last row (1 to 7 lines, as the camera's height has it) gets its margins down to the split line
  and no further; the six lines of the box's first row keep the PPU's centre whole (no redrawn
  columns) and empty margins, as the screen's top lines above the first row kept.
- **The frame's settings** (`wide_nmi`, `$F417` in place of `JSR $F6AD`): the margin asked for
  (the host's, whole tiles), the objects' margin (below), the CPU time (`no_slowdown`), then the
  game's call. The extents stay as Zaxnes powers them on.
- **The objects in the margins** (`margin_enemies`). The game makes every object of an area's
  spawn list when the area is entered (slots `$0D`-`$1C`, one each) and keeps them all: off the
  screen they still move, they are only not drawn. The sprites' build (bank `$1C`, `$8036`) draws
  an object whose x less the camera's has a high byte of 0 and marks the others not drawn (bit 7
  of `$0380,X`), which also keeps them out of the collisions (bank `$1A` `$95FA` and `$A8C5`:
  screen coordinates of 8 bits, objects not drawn skipped). The hack:
  - `wide_vis` (`$8041`, in place of `LDA $90,X / SBC $03` before the `BNE`): an object whose
    high byte is `$FF` with its x from `256 - M - 32`, or 1 with its x below `M + 32`, is drawn,
    while 16 sprites at least are left for the screen's objects (the sprite page's index below
    `$C0`);
  - `wide_flag` (`$806D`, in place of `LDA $0380,X / AND #$7F / STA $0380,X`): such an object
    stays marked not drawn, out of the collisions as the original's off the screen; it acts as
    the original's;
  - `wide_sxn` and `wide_sxf` (`$8337` and `$838D`, in place of `CLC / ADC $12 / STA $0203,X /
    ROR A / EOR` of the sprite's offset, before its `BMI`): a sprite's x on 16 bits, its high byte
    to the second sprite page (`$3100 + 4n`); a sprite in no margin is not written, as the game's
    past the screen's edge;
  - `wide_draw_start` (`$801A`, in place of `DEC $07FF`): the high bytes of the last frame
    cleared;
  - `wide_respawn` (`$E113`, in place of `JSR $E12B`): a killed object comes back every 16 frames
    at its spawn place when that place is off the screen (`$E0B8`); the test is the wide view's,
    so nothing appears in a margin. It comes back once its place leaves the wide view.

  Not here, for this game: asleep enemies (nothing is made ahead, the game's objects act off the
  screen already), edge spawns (no generators: the respawn is the one above), extra slots (every
  spawn has its own slot from the area's start: the margins make no new object), the hero's
  attacks into the margins (the collisions are of 8-bit screen coordinates between drawn objects;
  an object in a margin stays out of them as in the original).
- **Invincible** (component `invincible`): a monster's hit (bank `$1A` `$9403`, `LDA $0421 /
  CMP #$11` before a `BEQ`) skips the damage as the game does for a hero of level `$11`
  (`LDA #$11 / CMP #$11`); the swamp's and the poison's loss (`$EF95`, `SBC #$04`) is none
  (`SBC #$00`). The knockback stays the game's.
- **Smooth scrolling** (component `smooth_scroll`): the main loop's end of its frame (bank `$1E`
  `$C919`, in place of `LDA #$00 / STA $09`, the flag that lets the next NMI copy the camera)
  reports the camera that NMI will copy for its picture across (`$03:$02`, or the object's
  `$A3:$83` in the modes `$51` = 7 and 9, as the NMI does at `$F3EC`; the game moves its camera
  by whole pixels), then clears the flag as the game does. A lag frame reports nothing. Reported
  first at the NMI's copy (`$F40A`), it was one picture late: Zaxnes reads the report at the
  frame's end, for the next picture, and that NMI had already begun the picture it copied for.
- **Level select** (component `level_select`): the playing frame's test of Select, which opens
  the game's menu (`$CBB4`, in place of `LDA $4B / AND #$20`): Left or Right held when Select is
  pressed takes the hero to the previous or next town (Leaf, Brynmaer, Oak, Nadare's, Portoa,
  Amazones, Joel, Zombie Town, Swan, Shyron, Goa, Sahara), entrance 0, by the game's own change of
  area (`$6C`, `$6D`, the mode `$41` = 1, as an exit does at `$EB55`); the menu stays shut. The
  game's story flags are not changed: a town reached early is as the game has it then.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the area's objects drawn in the margins; a killed one comes back out of the wide view |
| `invincible` | 1 | off | no damage from monsters, the swamp or the poison |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | in play, Left or Right held and Select pressed: the previous or next town |

With a margin of 0, or `margin_enemies` off, the game is the original (RAM, PRG-RAM and
nametables the same after a played run, but for the hooks' return addresses on the stack).
## 5. Checks

- The model against the nametables (the game's own drawing): Leaf (area 2, 2 x 2 screens) and the
  Valley of Wind (area 3, 5 x 7) at their cameras, every tile of the rows the game had drawn the
  same; the attribute bits of 13 metatile rows of Leaf the same as the tileset's table.
- Played (M = 128): Leaf walked up and right, the Valley of Wind walked up and left: the margins
  go on from the centre, mountains, forests, the village's houses and walls; past Leaf's right
  edge the backdrop. The title keeps plain margins.
- The objects (M = 128): an object of the Valley of Wind put in the right margin (slot `$19`)
  drawn there at its place; the centre the same as without the hack but for the masked column and
  one line where a margin sprite takes one of the eight of the line; margin 0 against no pack
  after a played run: RAM, PRG-RAM and nametables the same but the stack; with the objects on,
  the game's RAM the same but the sprite page and the screen x (`$05C0`) of objects not drawn,
  which the game reads only for drawn ones.
- Invincible: a monster put on the hero takes 20 of 48 life points without, none with.
- Level select: Right held and Select from the Valley of Wind: Brynmaer (area `$18`); Left held
  and Select there: Leaf; the menu stays shut.
- Smooth scrolling (the probe's `SMOOTHLOG`, the reported camera of each picture against the
  PPU's playfield scroll, walking right then left in two areas): at the NMI's copy one picture
  late (offsets -2 / -1 moving right at 1.5 pixels a frame, +2 moving left; best lag k = -1, 208
  of 208); at the main loop's end 0 off on 208 of 208 moving frames walking right, 106 of 106
  walking left, best k = +0, at margin 128 and 0. The game the same with the option on and off
  (RAM, PRG-RAM and nametables after 600 frames).
- The camera's screen down is signed (`$FF` above an area's first screen, Brynmaer): the decoder
  reads it so.
- Crystalis (USA, Europe) (SNK 40th Anniversary Collection): one byte differs from the USA build
  (bank `$17`), nowhere the hack or the decoder reads: the USA pack; started with every hook found.

- Owner's movie of 2026-12-31 (mv1, margin 128), three notes, all in the core's margin decoder
  (`wide_decode/crystalis.rs`), none in the pack:
  - Frame 1481, a red band down the yellow path at the 4:3 edge: the game writes the whole
    attribute byte of the metatile it draws next, which recolours its neighbour, screen columns
    1-3 at the left and 29-31 at the right as the camera's column modulo 4 has it (camera x 239:
    column 2). The decoder redraws 4 columns at the left and 3 at the right now (were 2 and 1).
    Checked on the replayed frame: the band is gone.
  - Frame 2120, a band beside the status bar that filled and emptied: the 1-7 lines between the
    playfield's last kept row and the status split had no margins; the decoder decodes those
    strips now (as Kirby's). Checked on the replayed frame: the margins reach the status bar.
  - Frame 304, the dialog box's rows have empty margins: NOT fixed. The dialog (mode `$51` = 1,
    IRQ `$F4E5`, the other nametable's rows 0-8) leaves the map going on row for row under it,
    but a first try drawing the map's tiles there showed wrong pictures (the dialog's rows use
    other pattern tiles), so the margins stay empty beside the dialog.

- Owner's movie of 2026-12-31, the status bar (frames 304, 1481, 2120 and the towns), in the core
  (`ppu/mod.rs`, `ppu/tiles.rs`, `wide_decode/crystalis.rs`; Zaxnes commit `ecfd0325`), none in
  the pack (rebuilt, byte for byte the same): the box's top
  frame and the top of LIFE and LV covered by the map, its left and right frame sides missing.
  Cause: the split to `$2B00` at fine Y 2 on line 191 leaves the box's first row uncaptured; the
  playfield's last row and its strip went on down to the box's second row (line 197), and the
  redrawn columns of that band (1-3 and 29-31, from the strip's map tiles) were painted over the
  box's corners and sides (before the redrawn columns became 4 and 3, column 1 and 31 showed
  nothing there). Fixed: the rows end at the split, its six lines keep the PPU's centre and empty
  margins; the same for the dialog box's first rows (split on line 9 or 10, fine Y 2) and for the
  lines above the first row kept at the screen's top. The redrawn columns 4 and 3 and the strips
  are kept: with the rows ending at the split they never reach the status rows, whose redrawn
  columns are their own nametable tiles in their own colours. Checked:
  - the wide picture (`-2d.png`, margins 128, 64 and 24) against the original's (the same state,
    widescreen 0) line by line at frames 304, 1481 and 2120: lines 191-196 the same in the
    centre (were 34 to 48 pixels off in columns 1-3 and 29-31), the box whole with its frame,
    its margins empty (the backdrop); every other centre pixel the same but for the redrawn seam
    columns and the margin sprites' line; at frame 304 the dialog's top lines (10-15) and the
    screen's top lines (0-2) the same as the original now too (were off in the redrawn columns);
  - frame 1481: no red band down the path, the margins reach the split line; frame 2120: the
    margins go down to the split line, no band beside the box;
  - the movie replayed whole (2357 frames, margin 128): CPU RAM after every frame the same as
    with the core before the fix (the split note changes no emulation);
  - margin 0 (from the frame-1481 state, 700 frames walking down, right, up, left, options 0 and
    1) against the ROM without the patches: CPU RAM the same every frame but the stack and one
    byte, `$0243`, the x of a hidden sprite (y 240) the hack does not write (as before the fix:
    the core before it gives the same trace);
  - the other decoders (Kirby, Ninja Gaiden III, Super Mario Bros. 3) are not touched: the rows
    end at the splits only for a decoder that asks; the core's library tests and the tile,
    rendering, smooth scrolling and state tests pass.

- Owner's movie of 2026-12-31 (mv5, margin 128, options 13, Leaf), four notes at frames 676,
  680, 684 and 708: a wrong band at the left 4:3 edge, a stripe of orange path and tree trunk down
  the grass, then brick and roof pieces cutting through a house's roof, following the camera. In
  the core's decoder (`wide_decode/crystalis.rs`; Zaxnes commit `768d20e7`), none in the pack
  (rebuilt, byte for byte the same).
  - Cause: the nametable is 32 columns wide, so screen column 1 and column 33 are one nametable
    column. Walking right, the NMI's write queue (`$C67D`, a column entry of `$6200`) puts in the
    metatile of columns 32-33, the path and the tree beside Leaf's right edge, which column 1
    then shows at the left (the original game shows it too, in the overscan; column 0 is masked).
    Column 1 is one of the redrawn columns (4 at the left since the attribute fix): the map's
    tile there was not the shown one, so the decoder kept the game's own tile, the stripe. The
    same at the right walking left: columns 30-31 show the incoming columns -2 to -1.
  - Fixed: a redrawn column 1-2 that shows the map's tile of the column 32 to its right (30-31:
    32 to its left) gets the map's own tile and palette. The other cases keep the game's tile
    (a dialog, the status bar, past the area's edge).
  - Found on the way, walking left to Leaf's left edge: the camera's x stops at -1 (`$FFFF`); the
    decoder read it unsigned and the margins went empty on both sides until the camera left the
    edge (from the frame the camera reached -1). Read signed now, as its screen down already was.
  - Checked, the wide flat picture (`--png-nes`) against the original's (the same state, margin
    0) at the notes' frames: the centre the same in columns 3-28 but for the sprites' lines;
    columns 1-2 differ only where the original shows the incoming column (and the attribute fix's
    colours); the margins and columns 0-3 go on with the map (the roof whole at frame 708, no
    stripe at 676-684). mv1 frame 1481: no red band down the path (kept); frames 304 and 2120: the
    status bar and the dialog the same as before.
  - Checked, the margins' continuity: each wide picture against the next (2 frames later, aligned
    by the camera's shift), mismatches counted at the left edge (-16 to 24) and the right edge
    (232 to 272) against the inside: mv5 whole, left edge 37690 pixels before, 12991 after (the
    rest an NPC walking at the left edge); Leaf (from mv1's frame 1480, 150 frames left then 150
    right) right edge 5793 before (the empty margins at the camera's -1), 0 after; the Valley of
    Wind (mv1's frame 2300, right, left, right) right edge 2230 before, 396 after (a slime walking
    there). mv1 every 6th frame: only the overscan's last lines differ (237-239, the same ring
    columns).
  - Checked, the game: CPU RAM after every frame the same with the decoder before and after the
    fix (mv5 whole, 776 frames; Leaf 700 frames, margin 128). Margin 0 from mv1's frame 1480,
    700 frames walking down, right, up, left, against the ROM without the patches: the same every
    frame but the stack and two bytes, `$0243` and `$0247`, the x of hidden sprites (y 240) the
    hack does not write (as documented above). The core's library tests pass; no clippy warning.

### A. `src/wide.s`

```asm
; Crystalis (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': the game scrolls one nametable 32 tiles wide (horizontal
; mirroring), so they would repeat the screen. Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/crystalis.rs) builds them from the game's own map data:
; the area's screens, their metatiles, the tileset's tiles and palettes.
;
; The objects. The game makes every object of an area's spawn list when the area is entered (the
; slots $0D-$1C, one each) and keeps them all, on the screen or not: those off the screen still
; move, they are only not drawn. The sprites' build (bank $1C, $8036) tells an object on the
; screen by the high byte of its x less the camera's ($90,X - $03 = 0) and marks the others not
; drawn (bit 7 of $0380,X), which also keeps them out of the collisions (bank $1A, $95FA and
; $A8C5: screen coordinates of 8 bits, objects not drawn skipped). Here (margin_enemies) an
; object in a margin is drawn there, with its sprites' x on 16 bits (the second sprite page's
; high bytes), and stays marked not drawn: it acts and collides as the original's off the
; screen. A killed object comes back every 16 frames at its spawn place when that place is off
; the screen ($E0B8, test $E12B); the test is the wide view's here, so nothing appears in a
; margin.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M: a sprite left of the screen is shown from it
WV_BASEH        = EXT + $203    ; the high byte of the x of the object being drawn
WV_DIRTY        = EXT + $204    ; a sprite's high byte was set (cleared at the next build)
WV_T            = EXT + $205    ; a sprite's x, low byte
WV_H            = EXT + $206    ; its high byte
WV_LEFT         = EXT + $207    ; an object left of the screen is drawn from this x (256 - M - 32)
WV_RIGHT        = EXT + $208    ; one right of it below this x (M + 32)
WV_TOWN         = EXT + $20A    ; the level select's town, 0-11
OBJECT_LINES    = 8             ; the time the objects' extra code takes
OAM_KEPT        = $C0           ; an object in a margin is drawn only while 16 sprites are left

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
FRAME_END       = $F6AD         ; the NMI's last call
FRAME_DONE      = $09           ; 0: the main loop's frame is done, the NMI copies the camera
NMI_MODE        = $51           ; in the modes 7 and 9 the NMI copies the object's x instead
OBJECT_CAM      = $83           ; that object's x, + $20 its high byte
ON_SCREEN       = $E12B         ; the game's test of an object on the screen (carry clear)
CAMERA_X        = $02           ; the camera, $03:$02 across, $05:$04 down
CAMERA_XH       = $03
CAMERA_Y        = $04
CAMERA_YH       = $05
OBJ_XL          = $70           ; an object's x, + $20 its high byte
OBJ_XH          = $90
OBJ_YL          = $B0
OBJ_YH          = $D0
OBJ_FLAGS       = $0380         ; bit 7: not drawn
DRAW_X          = $12           ; the drawn object's x on the screen
SPRITE_DATA     = $15           ; the drawn object's sprite list (a pointer)
FLIPPED_OFFSET  = $1C           ; the offset of a sprite of an object facing the other way
OAM_INDEX       = $10           ; the sprite page's next entry while the sprites are built
OAM             = $0200
MODE            = $41           ; 8: playing, 1: an area to load
AREA            = $6C           ; the area to load, $6D its entrance
ENTRANCE        = $6D
PAD_HELD        = $43           ; the buttons held
PAD_NEW         = $4B           ; the buttons pressed this frame (the cross: and its repeat)
BTN_SELECT      = $20
BTN_LEFT        = $02
BTN_RIGHT       = $01

.segment "CODE"
.org $2000

; The NMI's last call ($F417, in place of JSR $F6AD): the settings of the frame.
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
    ; The objects' margin (margin_enemies): drawn up to 32 pixels past the margin (their sprites
    ; reach that far from their x), its sprites cut at the margin's edge.
    LDA      #$00
    STA      WV_MO
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    STA      WV_MO
    CLC
    ADC      #32
    BCC      @right
    LDA      #$FF
@right:
    STA      WV_RIGHT
    LDA      WV_LOL
    SEC
    SBC      #32
    BCS      @left
    LDA      #$00
@left:
    STA      WV_LEFT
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

; Smooth scrolling (the component smooth_scroll): the main loop's end of its frame ($C919, in
; place of LDA #$00 / STA $09, the flag that lets the next NMI copy the camera): the camera the
; next NMI copies for its picture reported (across, $03:$02, or the object's $A3:$83 in the
; modes 7 and 9, as the NMI does at $F3EC; the game moves its camera by whole pixels). Reported
; at the NMI's copy ($F40A) it was one picture late: Zaxnes reads the report when the frame
; ends, for the next picture, which that NMI has already begun. A lag frame reports nothing,
; its NMI copying nothing. Ends with A = 0, Z set, $09 = 0, as the game's two instructions.
wide_smooth:
    LDA      NMI_MODE
    CMP      #$09
    BEQ      @object
    CMP      #$07
    BEQ      @object
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_XH
    STA      REPORT + 2
    JMP      @done
@object:
    LDA      OBJECT_CAM
    STA      REPORT + 1
    LDA      OBJECT_CAM + $20
    STA      REPORT + 2
@done:
    LDA      #$01
    STA      REPORT
    LDA      #$00
    STA      FRAME_DONE
    RTS

; Level select (the component level_select): the playing frame's test of Select, which opens the
; game's menu ($CBB4, in place of LDA $4B / AND #$20; Z set: no menu). Left or Right held when
; Select is pressed takes the hero to the previous or next town instead, by the game's own way
; to another area (the area at $6C, its entrance 0 at $6D, the mode 1 that loads it, as an exit
; does at $EB55); the menu stays shut.
wide_level:
    LDA      PAD_NEW
    AND      #BTN_SELECT
    BEQ      @done
    LDA      PAD_HELD
    AND      #(BTN_LEFT | BTN_RIGHT)
    BEQ      @menu
    LDX      WV_TOWN
    AND      #BTN_RIGHT
    BEQ      @previous
    INX
    CPX      #12
    BCC      @town
    LDX      #$00
    BEQ      @town
@previous:
    DEX
    BPL      @town
    LDX      #11
@town:
    STX      WV_TOWN
    JSR      wide_town              ; A: the town's area
    STA      AREA
    LDA      #$00
    STA      ENTRANCE
    LDA      #$01
    STA      MODE
    LDA      #$00                   ; Z set: no menu
@done:
    RTS
@menu:
    LDA      #BTN_SELECT            ; Z clear: the game's menu
    RTS

; The towns, in the game's order (X: 0-11): Leaf, Brynmaer, Oak, Nadare's, Portoa, Amazones,
; Joel, Zombie Town, Swan, Shyron, Goa, Sahara. (Immediates: a table here would read the PPU.)
wide_town:
    LDA      #$02
    DEX
    BMI      @done
    LDA      #$18
    DEX
    BMI      @done
    LDA      #$1C
    DEX
    BMI      @done
    LDA      #$D5
    DEX
    BMI      @done
    LDA      #$50
    DEX
    BMI      @done
    LDA      #$1B
    DEX
    BMI      @done
    LDA      #$71
    DEX
    BMI      @done
    LDA      #$65
    DEX
    BMI      @done
    LDA      #$72
    DEX
    BMI      @done
    LDA      #$8C
    DEX
    BMI      @done
    LDA      #$8E
    DEX
    BMI      @done
    LDA      #$93
@done:
    RTS

; A killed object's return ($E113, in place of JSR $E12B): carry clear, its spawn place is in
; view and it does not come back this time. The view is the wide one.
wide_respawn:
    LDA      WV_MO
    BNE      @wide
    JMP      ON_SCREEN
@wide:
    LDA      OBJ_XL,X
    SEC
    SBC      CAMERA_X
    TAY
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    BEQ      @down
    CMP      #$FF
    BEQ      @leftside
    CMP      #$01
    BNE      @out
    CPY      WV_RIGHT
    BCS      @out
    BCC      @down
@leftside:
    CPY      WV_LEFT
    BCC      @out
@down:
    LDA      OBJ_YL,X               ; the game's test down
    CMP      CAMERA_Y
    LDA      OBJ_YH,X
    SBC      CAMERA_YH
    BNE      @out
    CLC
    RTS
@out:
    SEC
    RTS

; The sprites' build's start (bank $1C $801A, in place of DEC $07FF): the sprites' high bytes of
; the last frame cleared.
wide_draw_start:
    DEC      $07FF
    LDA      WV_DIRTY
    BEQ      @clean
    LDX      #$00
    TXA
@clear:
    STA      WIDE_SPRHI,X
    INX
    INX
    INX
    INX
    BNE      @clear
    STA      WV_DIRTY
@clean:
    RTS

; An object drawn (bank $1C $8041, in place of LDA $90,X / SBC $03; the BNE after it): Z set,
; it is drawn. Y holds its x on the screen, low byte (kept); the carry is the low byte's.
wide_vis:
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    BEQ      @screen
    STA      WV_H
    LDA      WV_MO
    BEQ      @not
    LDA      OAM_INDEX              ; the sprites left for the screen's objects
    CMP      #OAM_KEPT
    BCS      @not
    LDA      WV_H
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @not
    CPY      WV_LEFT
    BCC      @not
    BCS      @base
@right:
    CPY      WV_RIGHT
    BCS      @not
@base:
    STA      WV_BASEH
    LDA      #$00                   ; Z set: drawn
    RTS
@screen:
    STA      WV_BASEH               ; 0
    RTS
@not:
    LDA      #$01                   ; Z clear: not drawn
    RTS

; The object's flags when it is drawn (bank $1C $806D, in place of LDA $0380,X / AND #$7F /
; STA $0380,X): one in a margin stays marked not drawn (bit 7), out of the collisions as the
; original's off the screen; A as the game's (bit 7 clear).
wide_flag:
    LDA      OBJ_FLAGS,X
    AND      #$7F
    LDY      WV_BASEH
    BEQ      @store
    ORA      #$80
@store:
    STA      OBJ_FLAGS,X
    AND      #$7F
    RTS

; A sprite's x (bank $1C $8337, in place of CLC / ADC $12 / STA $0203,X / ROR A / EOR ($15),Y;
; the BMI after it): the object's x plus the sprite's signed offset (A), on 16 bits. N set: the
; sprite is not shown.
wide_sxn:
    JMP      wide_sx

; The same, the object facing the other way ($838D, in place of CLC / ADC $12 / STA $0203,X /
; ROR A / EOR $1C): the offset is $1C.
wide_sxf:
    LDA      FLIPPED_OFFSET
wide_sx:
    CMP      #$80                  ; the offset's sign (the flags are the game's CMP's)
    BCS      @negative
    CLC
    ADC      DRAW_X
    STA      WV_T
    LDA      WV_BASEH
    ADC      #$00
    JMP      @place
@negative:
    CLC
    ADC      DRAW_X
    STA      WV_T
    LDA      WV_BASEH
    ADC      #$FF
@place:
    BEQ      @screen
    STA      WV_H
    LDA      WV_M
    BEQ      @hide
    LDA      WV_H
    CMP      #$01
    BEQ      @rightm
    CMP      #$FF
    BNE      @hide
    LDA      WV_T                    ; the left margin: from 256 - M
    CMP      WV_LOL
    BCC      @hide
    LDA      #$FF
    BNE      @high
@rightm:
    LDA      WV_T                    ; the right margin: below M
    CMP      WV_M
    BCS      @hide
    LDA      #$01
@high:
    STA      WIDE_SPRHI,X
    LDA      #$01
    STA      WV_DIRTY
@screen:
    LDA      WV_T
    STA      OAM + 3,X
    LDA      #$00                   ; N clear: shown
    RTS
@hide:
    LDA      #$80                   ; N set: not shown
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Crystalis (USA) widescreen hack pack.

Usage: python -I tools/build.py <Crystalis (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, the
last fixed at $E000). A hook's place is written here as an 8 KiB bank and a CPU address; the pack
counts in 16 KiB banks, of which only the low 14 bits of the address are the offset, so an 8 KiB
bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its
size. The margins are the decoder's (Zaxnes, wide_decode/crystalis.rs), from the game's map data.
"""

NAME = 'Crystalis (USA) widescreen'
SOURCE_CRC = 0x1335CB05         # Crystalis (USA), data without the header
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's last call (JSR $F6AD): the frame's
# settings.
HOOKS = [
    (0xF417, '20 ad f6', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code): a killed object's
    # return tested against the wide view; the sprites' build (bank $1C): its start, an object
    # drawn, its flags kept "not drawn" in a margin, a sprite's x (both facings).
    (0xE113, '20 2b e1', lambda s: jsr(s['wide_respawn'])),
    ((0x1C, 0x801A), 'ce ff 07', lambda s: jsr(s['wide_draw_start'])),
    ((0x1C, 0x8041), 'b5 90 e5 03 d0 53', lambda s: jsr(s['wide_vis']) + bytes([0xD0, 0x54])),
    ((0x1C, 0x806D), 'bd 80 03 29 7f 9d 80 03', lambda s: jsr(s['wide_flag']) + jmp(0x8075)),
    ((0x1C, 0x8337), '18 65 12 9d 03 02 6a 51 15', lambda s: jsr(s['wide_sxn']) + jmp(0x8340)),
    ((0x1C, 0x838D), '18 65 12 9d 03 02 6a 45 1c', lambda s: jsr(s['wide_sxf']) + jmp(0x8396)),
]
# The game's code the hack relies on: (place, length): the routine the NMI's hook goes on to,
# the game's on-screen test and what follows its call, the sprites' build after each hook.
CHECKS = [(0xF6AD, 0x04), (0xE12B, 0x19), (0xE116, 0x08), ((0x1C, 0x8047), 0x08),
          ((0x1C, 0x8075), 0x06), ((0x1C, 0x8340), 0x03), ((0x1C, 0x8396), 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: a monster's hit (bank $1A $9403) skips the damage as the game does for a hero
    # of level $11 (LDA #$11 / CMP #$11 for LDA $0421 / CMP #$11); the swamp's and the poison's
    # loss ($EF95, SBC #$04) is none. The knockback stays the game's.
    ('invincible', 'Invincible', 'Invincible', [
        ((0x1A, 0x9403), 'ad 21 04 c9 11', 'a9 11 c9 11 ea'),
        (0xEF95, '38 e9 04', '38 e9 00'),
    ]),
    # Smooth scrolling: the main loop's end of its frame (LDA #$00 / STA $09, bank $1E), the
    # camera the next NMI copies reported (at the NMI's copy, $F40A, it was one picture late).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((0x1E, 0xC919), 'a9 00 85 09', lambda s: jsr(s['wide_smooth']) + bytes([NOP])),
    ]),
    # Level select: the playing frame's test of Select (LDA $4B / AND #$20, bank $1E).
    ('level_select', 'Level select (in play: hold Left / Right, press Select: previous / next town)',
     'Sélecteur de niveau (en jeu : gauche / droite maintenu, Select : ville précédente / suivante)', [
         ((0x1E, 0xCBB4), 'a5 4b 29 20', lambda s: jsr(s['wide_level'])),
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
    result = hackpack.Pack(NAME, code[:used], region='ntsc', mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(place), length)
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
    assert zlib.crc32(data) == SOURCE_CRC, f'not {NAME[:-11]}'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
