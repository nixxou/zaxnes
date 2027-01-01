# Former Dawn: the widescreen hack

This document describes completely the modification of *Former Dawn* (Something Nerdy Studios,
demo v3.2, the MesenMXM build) that Zaxnes ships as a built-in hack pack. The appendices hold the
new code and the build script, which writes every hook after checking the bytes it replaces.

No disassembly of the game was published. One was made for this hack from code-data logs of the
game's own runs (`formerdawnwide/disasm`, `SOURCE.txt`: how, the banks, the RAM found); the places
studied are labelled there.

---

## 1. Identity

| | |
|---|---|
| Source ROM | `former_dawn_demo_v3_2_mesen.nes`: NES 2.0, mapper 800 (Something Nerdy MXM-1), 4 MiB PRG, 19 MiB CHR-ROM, battery, four-screen |
| Source data (iNES header excluded) | CRC-32 `6A927AE7` (file `70B813AE`, 23 674 896 bytes) |
| Pack | `formerdawn-widescreen.zxpk`, format 2 (places in the board's 16 KiB banks, those past bank 127 counted from the end) |
| Changes | the new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`, *zone data*: `$5000`-`$5FFF` stays the board's); hooks in the fixed bank (511 at `$E000`) and in banks 494, 496 and 498; the reset vector; nothing else, the ROM keeps its size |
| Zaxnes declaration | `builtin_patches.rs`, `FORMER_DAWN`: `boot_zone: true`, `zone_data: true`, `idle_loop: Some((0xF77C, 0xF77F))` |
| Core | `cartridges/mappers/mxm.rs` (`captured_background_rows`) and `ppu/tiles.rs`: the board's own background rows in the margins (section 3) |

| Other builds | the N8 Pro build of the same demo (`former_dawn.nes`, data CRC-32 `54EF47AC`, 8 MiB, its world read from the SD card's `worlds/` at each map): `formerdawn-n8-widescreen.zxpk`, the same code built with `-D N8` (section 2, *The builds*) |

## 2. The game

- **The board.** MXM-1 (`$5000`-`$50FF` its registers, its sound at `$4200`-`$42FF` and
  `$5120`-`$5125`) maps 8 KiB PRG banks at `$6000`, `$8000`, `$A000`, `$C000`, bank 511 fixed at
  `$E000`, and WorkRAM banks. The game runs it in *descriptor* mode (`$5040` = `$82`): each
  background tile has a descriptor (pattern bank, palette per pixel row, packed in attribute mode 2)
  and the nametable and descriptor *windows* point straight into the CHR-ROM, where the whole world
  is laid out screen after screen. As the camera crosses a screen the game moves the windows; the
  nametables of the PPU are not what the picture shows.
- **The frame.** The main loop runs the frame and waits at `$F77C` for the NMI (`$E72D`). The NMI
  tests `$070F` (`$E73E`): set, the main loop is still busy, the NMI skips its work (a lag frame).
  It writes the scroll from `$85`-`$87` (bank 493 `$C953`) and the sprites by OAM DMA from a page
  of the alternate RAM bank (`$E7A0`).
- **The camera.** `$8A`/`$8B` across (pixels, screens), `$8C`/`$8D` down; the culling's copy at
  `$90`/`$91` and `$92`/`$93`. Walking, the camera moves 2 pixels every 3 frames, as the beat
  `$05E4` goes 0, 2, 1; running (B), 3 pixels every 2 frames. The map is `$0302` screens wide.
- **The entities.** Every entity of a map is a 256-byte record in WorkRAM, made when the map loads
  (bank 510 `$CA6F`): there are no spawners. Their pages are listed at `$056B`, `$0526` of them.
  +0/+1 world x, +2/+3 world y, +$0A/+$0B the handler and +$0C/+$0D its bank, +$0E active, +$7E the
  life of the player's record. Each frame the culling (bank 498 `$AAF8`, loop `$AAC5`) works out
  the screen place: off the screen, +$B5 = 1; on it, +$B5 = 0 and the screen x and y (8 bits) at
  +$89/+$8A. Only entities with +$B5 = 0 run their handler (`$FA67`, the game's own sleep off the
  screen), take part in the collisions (bank 496 `$C395` the attacks, `$C835` the contacts, 8-bit
  screen coordinates) and are drawn (draw list `$058B` built at `$ABAA`, drawing `$AC11`, sprite
  writer `$AE49` and `$B01E`, two sprite pages for the alternate palette of the two-colour
  sprites).
- **The fights.** Two engines: the real-time combat in the field (damage bank 496 `$C503` from
  `$C4CF` and `$C521`, another subtraction bank 494 `$A206`, life +$7E, at most `$A8`), and the
  turn-based battles of the encounters (actors' +$90, banks 467/492, the life copied to `$077E` at
  `$F4B3` and back at `$C744`).
- **The places.** The town `$1D` (7 x 4 screens), the world map `$33`, the west forest `$20`,
  the east forest `$34`, interiors `$1C`, `$28`, `$2D`, `$22`, `$27`, `$26`; the current map
  `$0335`. A way out of a map is a 13-byte record; taking it (bank 496 `$CA44`) sets
  `$032A`-`$0331` and `$05F4`-`$05F9`.
- **The builds.** The N8 Pro build is the same demo for a cartridge on a console: 29 of its 512
  8 KiB PRG banks differ from the MesenMXM build's, and its world is not in CHR-ROM (4 MiB there
  against 19 MiB) but loaded from the SD card into the board's CHR memory when a map loads (the
  EverDrive's file reads, `docs/progress/MXM.md`). Where the hack reads or hooks, the fixed bank
  511, bank 494 and the RAM are the same; bank 498's code is 16 bytes lower (`$AB2A` at `$AB1A`,
  the culling, drawing and sprite writer all moved alike) and bank 496's damage 4 bytes higher
  (`$C503` at `$C507`). `tools/build.py` lists those places for the build and assembles the code
  with `-D N8`, which moves the code's own targets in those banks (`B498`, `B496` in `wide.s`).
  Its world in CHR memory reads for the margins as the MesenMXM build's (section 5).
- **The pads.** One byte per button, this frame `$42`-`$49` (A, B, Select, Start, Up, Down, Left,
  Right), the frame before `$4E`-`$55`.

## 3. The hack

- **The margins** are the world's, read the way the board reads it. Zaxnes' core asks the MXM-1
  board for the rows of each background tile it captures (`captured_background_rows`): the
  pattern rows and the palette of each pixel row from the descriptors, as the board fetches them
  for the picture. A tile of the margins past the two screens the windows show (its *lap*, one
  plane of 512 pixels further) is read from the next screens of the world in CHR-ROM, the windows'
  step extrapolated (`here + 2 * (other - here)`); a tile with more than one palette in its rows is
  captured as one part per palette. The margins stop at the map's edges: the hack gives the
  extents each frame (`$5004`/`$5005`) from the camera and the map's width. Out of the field (the
  main loop's mode `$0615` not 0: the menu `$0D`, the turn-based battles `$0B` then `$01`, the
  other modes) and while a dialog box is open (`$04F2`, set at bank 497 `$C029`, the field's mode
  kept) the extents are 0: the windows then show the menu, the battle's picture or the split of
  the dialog, not the world, and the margins stay empty; rooms and the title are one screen wide.
  The board's registers and sound are untouched: the pack's registers and RAM are at
  `$3000`-`$3FFF`.
- **The reset and the NMI.** The reset vector points to `wide_boot` (the zone made timeless, the
  margin asked for); the NMI's first instructions (`$E72D`) call `wide_nmi`: the margin asked for
  every frame (128), the sprites' high bytes kept across pages, the overclock back to 0, the
  extents, the objects' margin of the frame (OM, 0 with `margin_enemies` off, out of the field or in
  a dialog) and the state of the margins' entities (awake, asleep, greyed). Out of the field or in
  a dialog it also clears the sprites' high bytes and tint flags the field's last sprite build left
  (menus, dialogs and battles draw their own sprites in the same slots, and `$AC2C` is not reached
  there).
- **The entities in the margins** (`margin_enemies`): the culling's x test (`$AB2A`, `wide_cull`)
  keeps, for an entity off the screen but inside a margin with its y on the screen, its margin and
  its screen place in the hack's RAM. It keeps +$B5 = 1: for the game it is off the screen as in
  the original. After the game's own drawing (`$AC68`, `wide_loop`) a second pass draws those
  entities (`$AC6D` the game's drawing of one, `$AC6F` and `$AC95` give it the margin place,
  `$B065` writes each sprite at its 16-bit x with its high byte in `WIDE_SPRHI`); `$AC2C` clears the
  high bytes set the frame before. That pass is held (the original draws nothing for them).
- **Awake or asleep.** With `margin_freeze` off, the handlers' loop (`$FA91`, `wide_awake`) runs
  the handler of a margin entity too, held, its screen place given as the edge it is past (x 0 or
  255) and the game's random number (`$05CE`/`$05CF`) kept around the call. The handlers test the
  player from both records' 8-bit screen x (bank 494 `$A54C`, `$A583`, `$A9C4`-`$AA1C` with the
  probe points x - $10, x + $08, x + $20 through `$FA49` and the attack started at `$AA43`, `$B34A`-
  `$B36E`, `$B5E8`-`$B60C`; bank 509 `$AE30`): for the call the player's own +$89 is kept between
  `$60` and `$A0` (`player_far`, put back after), so every such test sees him on the right side and
  at least 95 pixels away; no probe point wraps round onto him. A margin entity therefore walks and
  turns, and the close-range attack test of `$A91B` does not fire from the margin. With `margin_freeze` on it sleeps as the game's off the screen, drawn
  still; `margin_freeze_tint` greys it (the tint flag of `WIDE_SPRHI`).
- **Not here, for this game.**
  - *Attacks limited to 4:3 or reaching the margins* (`former_dawn_attacks_4_3`, bit 7): not made.
    Both collision loops (bank 496 `$C395`, `$C835`) take only entities with +$B5 = 0 and compare
    8-bit screen coordinates (+$89/+$8A, and `$FA49` for the overlap); an entity in a margin is off
    the screen for them in any case. The player's attacks therefore stop at the 4:3 edge (the
    option's "on" behaviour, always); reaching the margins, its default, would need a 16-bit
    collision loop of the hack's own for both routines, and the entities' contacts with the player
    there too, left undone.
  - *Edge spawns* (`margin_edge_spawns`, bit 8): the game has no generators. The entities of a map
    get their records at the map's load (bank 510 `$CA6F`); those made at run time (bank 494 `$AAF9`
    and `$B5A1` when an enemy dies, bank 509 `$AE90` screen-fixed ones, bank 492 `$B532`) come from
    an event of the game, none from a timer, a page of the map or the camera's move: nothing to
    push to the wide edge.
  - *Reserve and slotless* (`margin_reserve`, bit 9; `margin_freeze_slotless`, bit 10): no entity
    waits for a slot because of the margins: the map's own have their records from its load, the
    ones made at run time are made where the game makes them, and the margins' entities take none
    (the hack only draws them and runs their handlers).
  - The turn-based battles are not made invincible (their own engine, section 2): `invincible`
    covers the real-time combat of the field.

## 4. Options and aids

| Bit | Option | Default | What it does |
|---|---|---|---|
| 0 | `margin_enemies` | on | people and enemies: the map's entities drawn and alive in the margins (section 3) |
| 5 | `margin_freeze` | off | the margins' entities asleep, as the game's off the screen |
| 6 | `margin_freeze_tint` | off | and greyed |
| 1 | `invincible` | off | the damage of a hit taken (`$C503`, `wide_hurt`) and the other subtraction (`$A206`, `wide_hurt2`) leave the player's life alone; his knock-back stays, the enemies' damage runs |
| 2 | `no_slowdown` | on | the NMI's test of `$070F` (`$E73E`, `wide_clock`) asks for an overclock of 255 scanlines, written after the NMI's own 0 |
| 3 | `smooth_scroll` | off | the camera reported at the culling's start (`$AAD8`, `wide_smooth`, where the next picture's camera is final), in the field: walking, its third of a pixel from the beat `$05E4` (moving right x + 2/3 at 0, + 1/3 at 2, x at 1; left the same backwards); running (a step of 2 in the last two), a half pixel after a step of 1 right or of 2 left, so the 3 pixels in 2 frames go 1.5 a frame; the report's bit 5 tells Zaxnes the fraction is the beat's own |
| 4 | `level_select` | off | the demo has no stages: in the field, Up held and Select pressed takes the player to the next of its outdoor places (town, world map, west forest, east forest), through the game's own way out of a map (`$F79A`, `wide_level`, the exit's record from the maps' own exits); the press is eaten (no weapon change) |

The story flags are not changed: a place reached by the level select is as walked to.

## 5. Checks

All on the MesenMXM build with the Zaxnes probe (`formerdawnwide/probes`), the pictures looked at.

- **Margins** at 128: the town, the world map and the west forest across and down, continuous with
  the centre on both sides past the two screens of the windows, blank past the map's edges; the
  title and rooms plain. Out of the field and in dialogs, plain margins (pictures): the menu
  (Start in the field, `$0615` = `$0D`, with the options off and with `$61`), a town dialog (the
  old lady by the house, `$04F2` = 1, 900 frames through its pages), a turn-based battle (the
  map `$1E` reached through the game's own way out of a map, modes `$0B` then `$01`). A row drawn
  with a fine horizontal scroll (the battle's and the dialog's lower split) shows the PPU's
  partial 33rd column: up to 7 pixels of it just past each 4:3 edge. That is the core's general
  behaviour for every game (the app's strict edges option clips it), not the hack's.
- **Sprites out of the field**: an entity put in the right margin with `$61` (asleep, grey), then
  Start: the menu shows no sprite of it in the margins.
- **`margin_enemies`**: an entity put at world x `$037D`, y `$02A0` drawn in the right margin
  (about x 424 of the wide picture), its handler running (x `$38C` to `$3AA`); with
  `margin_freeze` it stays still, with the tint greyed. The player's sprites untouched by it.
- **`invincible`**: the player's life +$7E stayed 168 for 300 frames of hits in the forest; off,
  168 to 138.
- **`no_slowdown`**: the overclock register reads 255 with it on, 0 off. No lag frame was found in
  the scenes tried (forest, world map, 900 frames each, the program counter at the idle loop at
  every frame's end, with and without the pack).
- **`smooth_scroll`**: 500 frames from the town (walk right, left, run right, run left, up-right
  diagonal): the reported camera less the picture's scroll 0 on all 475 moving frames; walking
  steps of 2/3, running steps of 1.5, the diagonal walk 2/3. Pushing into a wall the game itself
  moves its camera back by a pixel: a 2/3 flick there.
- **`level_select`**: town `$1D` to the world map `$33` to the west forest `$20` (`$0335`).
- **Off**: from the town and from the world map, 6000 frames of a scripted walk (every direction,
  running, attacks, Select, crossing to the town and back): the internal RAM, `$6000`-`$7FFF` and
  128 KiB of PRG-RAM the same as the game without the pack at frames 1000 to 6000, with a margin of
  0 and of 128, every option off.

- **Handlers of margin entities**: with the player's x kept away, the entity of the test above
  (handler `$A91B`) still walks in the right margin (x `$386` to `$3CA` in 200 frames). The wrap
  that made an entity at x 255 look beside a player near x 16-31 is closed by construction (the
  probe points `$EF`, `$07`, `$1F` or `$F0`, `$08`, `$20` never reach a box from `$60` to `$B0`); no
  scene with the player at the left edge and an entity in the right margin was played.
- **The asleep tint** is the NES greys (`$00`, `$10`, `$20`, `$30` with the opacity bit in the
  wide picture's bytes): an earlier probe converter had a shifted palette table, which made them
  look yellow; the core's tint path needed no change for the MXM-1.

**The N8 Pro build** (`54EF47AC`), with its SD card (the `worlds/` folder of its archive, a copy)
served by Zaxnes' EverDrive: the warning, the title, the start room; the town through the game's
own way out of a map; then with the pack:

- the margins of the town and of the world map at 128, continuous with the centre, blank past the
  map's edges (pictures, walking right, left and down);
- an entity put in the left margin drawn there, grey with `$61`;
- `level_select` from the town to the world map;
- `smooth_scroll` on the world map: camera less picture 0 on all 370 moving frames, steps of 2/3;
- off: 6000 frames of the scripted walk from the world map, internal RAM, `$6000`-`$7FFF` and
  PRG-RAM the same as the game without the pack at frames 1000 to 6000, margins 0 and 128.

Not checked on the N8 build: `invincible` (its hooks' bytes are the MesenMXM build's, checked by
the build script, the fight not played), the forests, the dialogs and battles' pictures.

The *Hoverboots* demo is another game (mapper 801): not served.

---

## Appendices

### A. `src/wide.s`

```asm
; Former Dawn (demo v3.2, MesenMXM build) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF (zone data: $5000-$5FFF stays the MXM-1 board's). Talks to the Zaxnes widescreen
; extension (rust/docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; the background's extent left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 6: the zone's code takes no time
TIMELESS        = $40
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
WIDE_WRITE      = EXT + $023    ; W: write cycles of a game instruction, its end
WIDE_GOES_ON    = EXT + $024    ; W: cycles of a game instruction that goes on
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_CHARGE     = EXT + $01E    ; W: read cycles of a game instruction, its end
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the machine held through the game's code
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n
KEEP_HIGH       = $08           ; $5007 bit 3: the high bytes kept from one page to the next
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint

; The hack's RAM (the extension's, $5200 up, at $3200 for its code).
WV_OM           = EXT + $200    ; the objects' margin of the frame (0: the original)
WV_WIDE         = EXT + $201    ; the entity being drawn: its screen x's high byte (0 on the screen)
WV_XLO          = EXT + $202    ; and that x's low byte
WV_T            = EXT + $203    ; scratch
WV_SX           = EXT + $204    ; a saved X
WV_DIRTY        = EXT + $205    ; a sprite's high byte was set since the last sprite build
WV_I            = EXT + $206    ; the second drawing pass's index
WV_SY           = EXT + $207    ; a saved Y
WV_AWAKE        = EXT + $208    ; margin entities run their handlers (margin_freeze off, OM > 0)
WV_TINT         = EXT + $209    ; margin entities greyed (margin_freeze and its tint on, OM > 0)
WV_RNG          = EXT + $20A    ; the game's random number kept around a held handler (2 bytes)
WV_FRAC         = EXT + $20C    ; the smooth scrolling's fraction of x
WV_CAM1         = EXT + $20D    ; the camera's pixels at its last read, and the one before
WV_CAM2         = EXT + $20E
WV_WARP         = EXT + $20F    ; the level select's place (0-3)
WV_NY           = EXT + $210    ; the game's Y kept by the NMI's clearing of the high bytes
WV_PX           = EXT + $211    ; the player's screen x kept around a margin entity's handler
WV_Z0           = EXT + $212    ; the game's $00/$01 kept meanwhile
WV_Z1           = EXT + $213
WV_MF           = EXT + $220    ; per entity (its page less $80): the margin it is in ($FF left,
                                ; 1 right, 0 none), set by the culling each frame
WV_MX           = EXT + $240    ; its screen x's low byte there
WV_MY           = EXT + $260    ; its screen y there

.ifndef MAX_MARGIN
MAX_MARGIN      = 128           ; the four nametables hold 512 x 480: 128 a side
.endif

; The builds: the N8 Pro build of the demo (-D N8) has the code of bank 498 16 bytes lower
; and that of bank 496 around the damage 4 bytes higher; the fixed bank, bank 494 and the RAM
; are where the MesenMXM build has them (tools/build.py, BUILDS).
.ifdef N8
B498            = -16
B496            = 4
.else
B498            = 0
B496            = 0
.endif

; The game.
RESET_GO        = $E6F8         ; the reset after its SEI / LDX #$FF / TXS
NMI_GO          = $E731         ; the NMI after its STA $BB / STX $BC
CAMERA_X        = $8A           ; the camera across: pixels, high byte (screens)
CAMERA_X_HIGH   = $8B
CULL_CAM_X      = $90           ; the culling's camera across, pixels and high byte
MAP_WIDTH       = $0302         ; the map's width in screens of 256
CAMERA_Y        = $92           ; the camera down (the culling's), high byte
CAMERA_Y_HIGH   = $93
ENTITY_COUNT    = $0526         ; the entities of the map
ENTITY_PAGES    = $056B         ; their pages (each entity a 256-byte record at $8000 + page)
CULL_OFF        = $AB2E + B498  ; bank 498: the culling's off-screen path (+$B5 = 1)
CULL_ON         = $AB35 + B498  ; bank 498: the culling's y test (x on the screen)
DRAW_ORA        = $AC73 + B498  ; bank 498: the drawing's test of +$A7
DRAW_POS_GO     = $AC9E + B498  ; bank 498: the drawing after its screen x and y
DRAW_LOOP       = $AC5A + B498  ; bank 498: the drawing loop's next entity
DRAW_ONE        = $AC6D + B498  ; bank 498: one entity drawn (its page in $19)
SX_PLUS         = $B069 + B498  ; bank 498: the sprite writer's x, a positive offset
SX_MINUS        = $B071 + B498  ; a negative one
SX_STORE        = $B07F + B498  ; the x stored in both sprite pages
SX_SKIP         = $B08C + B498  ; the sprite left out (past the screen)
BUILD_GO        = $AC31 + B498  ; bank 498: the sprite build after its count's reset
HANDLER_RUN     = $FA95         ; the handlers' loop: the entity's handler called
HANDLER_NEXT    = $FAC5         ; the handlers' loop: the next entity
NMI_TEST_GO     = $E741         ; the NMI after its LDA $070F
SMOOTH_GO       = $AADB + B498  ; bank 498: the culling after its LDX $0526
SELECT_TEST_GO  = $F79E         ; the main loop's BCS after its Select test
SELECT_NONE     = $F7C7         ; its target: no Select pressed
FIELD_MODE      = $0615         ; the main loop's mode: 0 in the field
DIALOG          = $04F2         ; a dialog box open (bank 497 $C029), in the field's mode
CAMERA_YS       = $8C           ; the camera down: pixels, high byte
CAMERA_YS_HIGH  = $8D
BEAT            = $05E4         ; goes 0, 2, 1 every frame: the walk's two pixels in three frames
PAD_SELECT      = $44           ; the pad, a byte a button ($42 A ... $49 Right), this frame
PAD_UP          = $46
HELD_LEFT       = $48
HELD_RIGHT      = $49
PAD_SELECT_LAST = $50           ; Select the frame before (the game's copy, $CB13)
EXIT_PENDING    = $032A         ; a way out of the map taken (bank 496 $CA44)
EXIT_RUNNING    = $05F4
CURRENT_MAP     = $0335
WARP_COUNT      = 4
RNG_LO          = $05CE         ; the game's random number ($E717)
RNG_HI          = $05CF

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $E6F4): the zone made timeless first
; (LDA / STA: 6 cycles, the time of the game's SEI, LDX #$FF and TXS), then those three, the margin
; asked for, and the game's reset at its fourth instruction, on its own cycle.
wide_boot:
    LDA      #TIMELESS
    STA      WIDE_MODE
    SEI
    LDX      #$FF
    TXS
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; The NMI's entry ($E72D, in place of STA $BB / STX $BC; the JMP's 3 cycles stand for the
; STA's): the frame's settings, every NMI. The game's two stores run here, the STX charged its 3
; cycles (2 going on, then its write); the rest takes no time. A state made without the pack
; reaches this first with the zone's time not held yet ($5007 bit 6 clear): the hold is set and
; the cycles that ran unheld past the STA's (BIT 4, BVS 2, LDA 2, STA 4, and the STA's own 3 over
; the JMP's) given back as a debt.
wide_nmi:
    STA      $BB
    BIT      WIDE_MODE
    BVS      @held
    LDA      #TIMELESS
    STA      WIDE_MODE
    LDA      #15
    STA      WIDE_DEBT
@held:
    LDA      #$02
    STA      WIDE_GOES_ON
    LDA      #$01
    STA      WIDE_WRITE
    STX      $BC
    LDA      #(TIMELESS | KEEP_HIGH)
    STA      WIDE_MODE
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      WIDE_OVERCLOCK
    JSR      extents
    JSR      objects_margin
    STA      WV_OM
    LDA      FIELD_MODE             ; out of the field (menus, battles) or in a dialog: no margin
    ORA      DIALOG                 ; entities, and the high bytes and tint flags left by the
    BEQ      :+                     ; field's last sprite build cleared (menus, dialogs and battles
    STY      WV_NY                  ; draw their own sprites in the same slots)
    JSR      clear_high
    LDY      WV_NY
    LDA      #$00
    STA      WV_OM
:   LDA      WV_OM
    LDX      #$00                   ; awake (margin_freeze off) or asleep and maybe grey
    STX      WV_AWAKE
    STX      WV_TINT
    CMP      #$00
    BEQ      @frame_done
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @asleep
    INC      WV_AWAKE
    BNE      @frame_done
@asleep:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @frame_done
    INC      WV_TINT
@frame_done:
    LDX      $BC
    JMP      NMI_GO

; OM, the objects' margin: the host's margin, at most MAX_MARGIN (the background's), rounded to 8;
; 0 with margin_enemies off or no margin: the original.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @done
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
@done:
    RTS

; The background's extents of the picture the NMI is about to show: the margins stop at the map's
; edges (left: the camera's x; right: the map's width less a screen, less the camera's x), the
; camera ($8B:$8A, the scroll the NMI writes from $85 at $C953) and the map's width in screens
; ($0302) the game's own.
extents:
    LDA      FIELD_MODE             ; out of the field (menus, battles) or in a dialog: no margins
    ORA      DIALOG
    BEQ      :+
    LDA      #$00
    STA      WIDE_LEFT
    BEQ      @right                 ; (always)
:   LDA      CAMERA_X_HIGH
    BNE      @left_max
    LDA      CAMERA_X
    CMP      #MAX_MARGIN
    BCC      @left
@left_max:
    LDA      #MAX_MARGIN
@left:
    STA      WIDE_LEFT
    LDA      MAP_WIDTH              ; (width - 1 - camera's high byte) screens, less its low byte
    SEC
    SBC      #$01
    BCC      @right_zero
    SEC
    SBC      CAMERA_X_HIGH
    BCC      @right_zero
    BEQ      @right_zero
    CMP      #$02
    BCS      @right_max
    LDA      #$00
    SEC
    SBC      CAMERA_X
    BEQ      @right_max
    CMP      #MAX_MARGIN
    BCC      @right
@right_max:
    LDA      #MAX_MARGIN
    BNE      @right
@right_zero:
    LDA      #$00
@right:
    STA      WIDE_RIGHT
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies; OM 0 gives the game's own results, its
; replaced instructions run and charged one by one).
;
; Every entity of the map is a 256-byte record at $8000 + its page (bank 498 maps them), its
; world position at +0 (x) and +2 (y), 16 bits each. Each frame the culling (bank 498 $AAF8)
; works out its place on the screen: off it (x or y less the camera with a high byte), +$B5 = 1;
; on it, +$B5 = 0 and the screen x and y at +$89/+$8A. Only entities with +$B5 = 0 run their
; handler ($FA67), take part in the collisions (bank 496 $C395, $C835: 8-bit screen
; coordinates) and go into the drawing list ($ABAA). An entity in a margin keeps +$B5 = 1: it
; acts and collides as the original's off the screen. The hack keeps its place in WV_MF/MX/MY and
; draws it after the game's own (a second pass at the drawing loop's end, held: the original
; draws nothing for it), its sprites' high bytes in WIDE_SPRHI.

; The culling's x test (bank 498 $AB2A, in place of LDA $05 / BEQ LAB35; the JMP's 3 cycles are
; the LDA's): an x off the screen inside a margin, with a y on it, makes a margin entity.
wide_cull:
    STX      WV_SX
    LDA      $01                    ; the entity's page
    AND      #$1F
    TAX
    LDA      #$00
    STA      WV_MF,X
    LDA      $05
    BEQ      @on
    LDY      WV_OM
    BEQ      @off
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @off
    LDA      $04                    ; right: x - 256 below OM
    CMP      WV_OM
    BCS      @off
    BCC      @y
@left:
    LDA      $04                    ; left: x + OM past 0
    CLC
    ADC      WV_OM
    BCC      @off
@y:
    LDY      #$02                   ; the game's y test: y less the camera's, high byte 0
    LDA      ($00),Y
    SEC
    SBC      CAMERA_Y
    STA      WV_T
    INY
    LDA      ($00),Y
    SBC      CAMERA_Y_HIGH
    BNE      @off
    LDA      WV_T
    STA      WV_MY,X
    LDA      $04
    STA      WV_MX,X
    LDA      $05
    STA      WV_MF,X
@off:
    LDA      #$02                   ; BEQ not taken
    STA      WIDE_CHARGE
    LDX      WV_SX
    JMP      CULL_OFF
@on:
    LDA      #$03                   ; BEQ taken
    STA      WIDE_CHARGE
    LDX      WV_SX
    JMP      CULL_ON

; The drawing's test of +$B5 (bank 498 $AC6F, in place of LDA ($18),Y / LDY #$A7; the JMP's 3
; cycles are the LDA's first 3): a margin entity (only the second pass draws one) is drawn as on
; the screen.
wide_draw:
    STX      WV_SX
    LDA      $19
    AND      #$1F
    TAX
    LDA      WV_MF,X
    LDX      WV_SX
    CMP      #$00
    BEQ      @game
    LDA      #$00
    LDY      #$A7
    JMP      DRAW_ORA
@game:
    LDA      #$02                   ; LDA ($18),Y: its last 2 cycles (+$B5: no page crossed)
    STA      WIDE_CHARGE
    LDA      #$02                   ; LDY #$A7
    STA      WIDE_CHARGE
    LDA      ($18),Y
    LDY      #$A7
    JMP      DRAW_ORA

; The drawing's screen x and y (bank 498 $AC95, in place of LDA ($18),Y / STA $10 / INY /
; LDA ($18),Y / STA $11, Y = $89): a margin entity's from the culling's record, its x's high
; byte kept for the sprite writer.
wide_pos:
    STX      WV_SX
    LDA      $19
    AND      #$1F
    TAX
    LDA      WV_MF,X
    STA      WV_WIDE
    BEQ      @game
    LDA      WV_MX,X
    STA      $10
    STA      WV_XLO
    LDA      WV_MY,X
    STA      $11
    LDX      WV_SX
    LDY      #$8A
    JMP      DRAW_POS_GO
@game:
    LDX      WV_SX
    LDA      #$02                   ; LDA ($18),Y: its last 2 cycles
    STA      WIDE_CHARGE
    LDA      ($18),Y
    STA      $10
    LDA      #$02                   ; STA $10
    STA      WIDE_GOES_ON
    LDA      #$01
    STA      WIDE_WRITE
    INY
    LDA      #$02                   ; INY
    STA      WIDE_CHARGE
    LDA      #$05                   ; LDA ($18),Y
    STA      WIDE_CHARGE
    LDA      ($18),Y
    STA      $11
    LDA      #$02                   ; STA $11
    STA      WIDE_GOES_ON
    LDA      #$01
    STA      WIDE_WRITE
    LDA      $11
    JMP      DRAW_POS_GO

; The sprite writer's x (bank 498 $B065, in place of LDA ($0C),Y / BMI LB071; the JMP's 3 cycles
; are the LDA's first 3): a margin entity's sprite at its 16-bit x, its high byte in WIDE_SPRHI
; (the sprite's slot from the page pointer $32 and Y, at the sprite's x byte), left out past
; the margins.
wide_sx:
    LDA      WV_WIDE
    BNE      @wide
    TYA                             ; the game's: LDA ($0C),Y, a page crossed or not
    CLC
    ADC      $0C
    LDA      #$02
    ADC      #$00
    STA      WIDE_CHARGE
    LDA      ($0C),Y
    BMI      @minus
    LDA      #$02                   ; BMI not taken
    STA      WIDE_CHARGE
    LDA      ($0C),Y
    JMP      SX_PLUS
@minus:
    LDA      #$03                   ; BMI taken
    STA      WIDE_CHARGE
    LDA      ($0C),Y
    JMP      SX_MINUS
@wide:
    STX      WV_SX
    LDA      ($0C),Y                ; the sprite's offset, signed
    STA      WV_T
    CLC
    ADC      WV_XLO
    TAX                             ; the x's low byte
    LDA      WV_T
    AND      #$80
    BEQ      :+
    LDA      #$FF
:   ADC      WV_WIDE                ; the high byte
    BEQ      @screen
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @skip
    CPX      WV_OM                  ; right: within OM past 255
    BCS      @skip
    BCC      @high
@left:
    TXA                             ; left: within OM before 0
    CLC
    ADC      WV_OM
    BCC      @skip
    LDA      #$FF
    BNE      @high
@screen:
    LDA      #$00
@high:
    STA      WV_T
    STY      WV_SY
    TYA                             ; the slot: ($32 + Y - 3) & $FC
    CLC
    ADC      $32
    SEC
    SBC      #$03
    AND      #$FC
    TAY
    LDA      WV_T
    STA      WIDE_SPRHI,Y
    LDA      WV_TINT                ; asleep and greyed: the tint flag
    STA      WIDE_SPRHI + 1,Y
    LDA      #$01
    STA      WV_DIRTY
    LDY      WV_SY
    TXA
    LDX      WV_SX
    JMP      SX_STORE
@skip:
    LDX      WV_SX
    JMP      SX_SKIP

; The sprite build's start (bank 498 $AC2C, in place of STA $0523 / LDA #$81; the JMP's 3 cycles
; are the STA's reads): the high bytes set last frame cleared ($5007 bit 3 keeps them across
; pages, so a frame the game does not finish shows them still).
wide_build:
    STA      $0523
    LDA      #$01                   ; STA $0523: its write
    STA      WIDE_WRITE
    LDA      #$02                   ; LDA #$81
    STA      WIDE_CHARGE
    JSR      clear_high
    LDA      #$81
    JMP      BUILD_GO

; The sprites' high bytes and tint flags set since the last clearing, cleared (A and Y lost).
clear_high:
    LDA      WV_DIRTY
    BEQ      @done
    LDA      #$00
    STA      WV_DIRTY
    LDY      #$00
:   STA      WIDE_SPRHI,Y
    STA      WIDE_SPRHI + 1,Y
    INY
    INY
    INY
    INY
    BNE      :-
@done:
    RTS

; The drawing loop's end test (bank 498 $AC68, in place of LDA $1A / BPL LAC5A; the JMP's 3
; cycles are the LDA's): at the loop's end, the margin entities drawn, held, after the game's
; own (their sprites never push the screen's out of the page), then the loop's RTS.
wide_loop:
    LDA      $1A
    BMI      @end
    LDA      #$03                   ; BPL taken
    STA      WIDE_CHARGE
    LDA      $1A
    JMP      DRAW_LOOP
@end:
    LDA      #$02                   ; BPL not taken, then the RTS ($AC6C)
    STA      WIDE_CHARGE
    LDA      #$06
    STA      WIDE_CHARGE
    LDA      WV_OM
    BEQ      @done
    LDA      #$01
    STA      WIDE_HOLD
    LDA      #$00
    STA      WV_I
@next:
    LDX      WV_I
    CPX      ENTITY_COUNT
    BCS      @held
    INC      WV_I
    LDA      ENTITY_PAGES,X
    STA      $19
    AND      #$1F
    TAX
    LDA      WV_MF,X
    BEQ      @next
    LDA      #$00
    STA      $18
    JSR      DRAW_ONE
    JMP      @next
@held:
    LDA      #$00
    STA      WV_WIDE
    STA      WIDE_HOLD
@done:
    LDA      $1A
    RTS

; The handlers' loop test of +$B5 (fixed bank $FA91, in place of LDA ($3E),Y / BNE LFAC5; the
; JMP's 3 cycles are the LDA's first 3; Y = $B5, the record page-aligned): with margin_freeze off a
; margin entity runs its handler too, held (the original runs nothing for it) and the game's
; random number ($05CE/$05CF) kept, its screen place given as the game's edge (x 0 or 255) so that
; what it measures against the player points the right way; then the loop goes on as for an
; entity off the screen. With margin_freeze on it sleeps, as the game's own off the screen.
wide_awake:
    LDA      ($3E),Y
    BNE      @off
    LDA      #$02                   ; the LDA's last 2 cycles, BNE not taken
    STA      WIDE_CHARGE
    LDA      #$02
    STA      WIDE_CHARGE
    LDA      ($3E),Y
    JMP      HANDLER_RUN
@off:
    LDA      WV_AWAKE
    BEQ      @skip
    LDA      $3F
    AND      #$1F
    TAX
    LDA      WV_MF,X
    BEQ      @skip
    STA      WV_T
    LDA      #$01
    STA      WIDE_HOLD
    LDA      RNG_LO
    STA      WV_RNG
    LDA      RNG_HI
    STA      WV_RNG + 1
    LDY      #$8A                   ; its screen place: y the culling's, x the edge it is past
    LDA      WV_MY,X
    STA      ($3E),Y
    DEY
    LDA      WV_T
    BMI      :+
    LDA      #$FF
    BNE      :++
:   LDA      #$00
:   STA      ($3E),Y
    LDY      #$0C                   ; the game's call ($FA95): its bank at $A000, its address
    LDA      ($3E),Y
    STA      $3C
    INY
    LDA      ($3E),Y
    STA      $3D
    LDA      #$02
    STA      $5011
    LDA      $3D
    STA      $5012
    LDA      $3C
    STA      $5013
    LDY      #$0A
    LDA      ($3E),Y
    STA      $3C
    INY
    LDA      ($3E),Y
    STA      $3D
    JSR      player_far             ; the player's screen x moved away for the handler's 8-bit tests
    JSR      @call
    JSR      player_back
    LDA      WV_RNG
    STA      RNG_LO
    LDA      WV_RNG + 1
    STA      RNG_HI
    LDA      #$00
    STA      WIDE_HOLD
@skip:
    LDA      #$02                   ; the LDA's last 2 cycles, BNE taken
    STA      WIDE_CHARGE
    LDA      #$03
    STA      WIDE_CHARGE
    LDA      #$01
    JMP      HANDLER_NEXT
@call:
    LDA      #$C4                   ; the registers the game's call leaves ($FABD-$FAC0)
    TAX
    LDY      #$0B
    JMP      ($003C)

; The handlers (bank 494 $A91B and the others of the entities) test the player from the 8-bit
; screen x of both records: probe points at x - $10, x + $08 and x + $20 against the player's box
; ($A9C4-$AA1C through $FA49, the attack started at $AA43), and the chase's and facing's
; comparisons. A margin entity is given the edge it is past (x 0 or 255); for its handler the
; player's screen x (+$89 of his record, $052B:$052C) is kept between $60 and $A0, so that every
; such test sees him on the right side and at least 95 pixels away (none of the probe points
; wrapping round can reach him); his own x put back after the call. The game's zero page $00/$01
; is kept around the pointer.
player_far:
    JSR      player_pointer
    LDA      ($00),Y
    STA      WV_PX
    CMP      #$60
    BCS      :+
    LDA      #$60
:   CMP      #$A1
    BCC      :+
    LDA      #$A0
:   STA      ($00),Y
    JMP      zero_back
player_back:
    JSR      player_pointer
    LDA      WV_PX
    STA      ($00),Y
zero_back:
    LDA      WV_Z0
    STA      $00
    LDA      WV_Z1
    STA      $01
    RTS
player_pointer:
    LDA      $00
    STA      WV_Z0
    LDA      $01
    STA      WV_Z1
    LDA      $052B
    STA      $00
    LDA      $052C
    STA      $01
    LDY      #$89
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (each a component, its code run only while its option is on).

; A state made without the pack may reach an aid's hook before the NMI's: the zone's time is held
; there first, the cycles that ran unheld (BIT 4, BVS 2, PHA 3, LDA 2, STA 4) given back.
.macro HOLD_IN
    BIT      WIDE_MODE
    BVS      :+
    PHA
    LDA      #(TIMELESS | KEEP_HIGH)
    STA      WIDE_MODE
    LDA      #15
    STA      WIDE_DEBT
    PLA
:
.endmacro

PLAYER_PAGE     = $052C         ; the player's record's page (his pointer $052B:$052C)
DAMAGE_GO       = $C507 + B496  ; bank 496: the damage's compare with the life (+$7E)
DAMAGE2_GO      = $A20B         ; bank 494: the other damage's BMI

; Invincible (component invincible): the damage of a hit taken (bank 496 $C503, in place of
; LDA $00 / LDY #$7E; reached from both hit routines, $C4CF and $C521) leaves the player's life
; (+$7E of his record) as it is; his knock-back stays. The enemies' own damage runs.
wide_hurt:
    HOLD_IN
    LDA      $3F
    CMP      PLAYER_PAGE
    BNE      @game
    RTS                             ; the damage's own RTS, its subtraction left out
@game:
    LDA      #$02                   ; LDY #$7E
    STA      WIDE_CHARGE
    LDA      $00
    LDY      #$7E
    JMP      DAMAGE_GO

; The other subtraction from the life (bank 494 $A206, in place of LDA ($3E),Y / SEC / SBC $00,
; Y = $7E): the same for the player.
wide_hurt2:
    HOLD_IN
    LDA      $3F
    CMP      PLAYER_PAGE
    BNE      @game
    RTS
@game:
    LDA      #$02                   ; the LDA's last 2 cycles, SEC, SBC $00
    STA      WIDE_CHARGE
    LDA      #$02
    STA      WIDE_CHARGE
    LDA      #$03
    STA      WIDE_CHARGE
    LDA      ($3E),Y
    SEC
    SBC      $00
    JMP      DAMAGE2_GO

; No slowdown (component no_slowdown): the NMI's test of $070F ($E73E, in place of LDA $070F;
; the JMP's 3 cycles are its first 3): nearly a frame more of CPU time (overclock 255), written
; after the NMI's own 0.
wide_clock:
    HOLD_IN
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$01                   ; LDA $070F: its last cycle
    STA      WIDE_CHARGE
    LDA      $070F
    JMP      NMI_TEST_GO

; Smooth scrolling (component smooth_scroll): the culling's start (bank 498 $AAD8, in place of
; LDX $0526; the JMP's 3 cycles are its first 3), where the camera of the next picture is final
; (the entities' screen places are worked out from it): in the field only ($0615 = 0), across
; $91:$90 (the scroll the NMI then writes from $85), its fraction from the game's beat (the camera
; walks 2 pixels every 3 frames: the frame counter $05E4 goes 0, 2, 1; moving right a read is
; x + 2/3 at 0, x + 1/3 at 2, x at 1, left the same backwards), while a direction across is held
; ($48 left, $49 right) and the camera moved on one of its last two reads; down $93:$92 (y,
; without its fraction).
wide_smooth:
    HOLD_IN
    LDA      FIELD_MODE
    BEQ      :+
    JMP      @none
:   LDA      CULL_CAM_X
    STA      REPORT + 1
    LDA      CULL_CAM_X + 1
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    STA      REPORT + 5
    LDA      #$00
    STA      WV_FRAC
    LDA      HELD_LEFT
    ORA      HELD_RIGHT
    BEQ      @report
    LDA      CULL_CAM_X             ; moved on one of the last two reads
    CMP      WV_CAM1
    BNE      @moving
    CMP      WV_CAM2
    BEQ      @report
@moving:
    LDA      CULL_CAM_X             ; running: steps of 2 and 1 (3 pixels in 2 frames), the
    SEC                             ; camera half a pixel on after a step of 1 right or of 2
    SBC      WV_CAM1                ; left
    STA      WV_T
    CMP      #$02
    BEQ      @running
    CMP      #$FE
    BEQ      @running
    LDA      WV_CAM1
    SEC
    SBC      WV_CAM2
    CMP      #$02
    BEQ      @running
    CMP      #$FE
    BNE      @walking
@running:
    LDA      WV_T
    CMP      #$01
    BEQ      @half
    CMP      #$FE
    BNE      @report
@half:
    LDA      #$80
    BNE      :++
@walking:
    LDX      BEAT
    CPX      #$02
    BEQ      @third
    LDA      HELD_RIGHT
    BEQ      @left
    CPX      #$00
    BEQ      @two_thirds
    BNE      @report
@left:
    CPX      #$01
    BNE      @report
@two_thirds:
    LDA      #171
    BNE      :+
@third:
    LDA      #85
:
:   STA      WV_FRAC
@report:
    LDA      WV_FRAC
    STA      REPORT + 3
    LDA      #$27                   ; x, its fraction, y; x with its whole pixels (bit 5: every
                                    ; fraction the beat's own, none held)
    STA      REPORT
@none:
    LDA      WV_CAM1
    STA      WV_CAM2
    LDA      CULL_CAM_X
    STA      WV_CAM1
    LDA      #$01                   ; LDX $0526: its last cycle
    STA      WIDE_CHARGE
    LDX      ENTITY_COUNT
    JMP      SMOOTH_GO

; Level select (component level_select): the main loop's test of Select ($F79A, in place of
; LDA $50 / CMP $44; the JMP's 3 cycles are the LDA's): Up held and Select pressed in the field
; ($0615 = 0, no change of map under way) takes the player to the next of the demo's outdoor
; places, the game's own way out of a map (bank 496 $CA44: $032A-$0331, $05F4-$05F9, as an
; exit's record gives them, its destination and entry from the maps' own exits); the press is
; eaten (no weapon change). Otherwise the game's two instructions, their flags kept for its BCS.
wide_level:
    HOLD_IN
    LDA      PAD_SELECT
    BEQ      @game
    LDA      PAD_SELECT_LAST
    BNE      @game
    LDA      PAD_UP
    BEQ      @game
    LDA      FIELD_MODE
    ORA      EXIT_PENDING
    ORA      EXIT_RUNNING
    BNE      @game
    LDX      WV_WARP
    INX
    CPX      #WARP_COUNT
    BCC      :+
    LDX      #$00
:   STX      WV_WARP
    JSR      warp_entry
    LDA      #$01
    STA      EXIT_PENDING
    STA      EXIT_RUNNING
    LDA      #$00
    STA      $032C
    STA      $05F6
    STA      $05F7
    STA      $05F9
    LDA      CURRENT_MAP
    STA      $05F8
    LDA      #$01                   ; as the game's Select test found no press: its BCS
    CMP      #$00
    JMP      SELECT_NONE
@game:
    LDA      #$03                   ; CMP $44
    STA      WIDE_CHARGE
    LDA      PAD_SELECT_LAST
    CMP      PAD_SELECT
    JMP      SELECT_TEST_GO

; The destination X of the warp list into $032B (the map) and $032D-$0331 (the entry's x, y and
; facing), from immediates (no table in the zone): the exits' records of the town ($1D), the world
; map ($33) and the maps $20 and $34.
warp_entry:
    CPX      #$01
    BEQ      @world
    CPX      #$02
    BEQ      @west
    CPX      #$03
    BEQ      @east
    LDA      #$1D                   ; the town, from the world map's exit 0
    LDX      #$AA
    LDY      #$06
    JSR      @xy
    LDA      #$1B
    LDX      #$02
    LDY      #$02
    BNE      @y
@world:
    LDA      #$33                   ; the world map, from the town's exits 10-13
    LDX      #$BC
    LDY      #$00
    JSR      @xy
    LDA      #$D8
    LDX      #$03
    LDY      #$01
    BNE      @y
@west:
    LDA      #$20                   ; the map west of the town, from its exits 4, 7-9
    LDX      #$A8
    LDY      #$02
    JSR      @xy
    LDA      #$1F
    LDX      #$02
    LDY      #$02
    BNE      @y
@east:
    LDA      #$34                   ; the map past the world map, from its exit 1
    LDX      #$9B
    LDY      #$00
    JSR      @xy
    LDA      #$13
    LDX      #$01
    LDY      #$00
@y:
    STA      $032F
    STX      $0330
    STY      $0331
    RTS
@xy:
    STA      $032B
    STX      $032D
    STY      $032E
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Former Dawn (demo v3.2, MesenMXM build) widescreen hack pack.

Usage: python -I tools/build.py <former_dawn_demo_v3_2_mesen.nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, NES 2.0 mapper 800 (Something Nerdy
Studios' MXM-1: 4 MiB of PRG-ROM in 8 KiB banks, five CPU windows $6000-$FFFF, the file's last
bank, 511, fixed at $E000). A hook's place is written here as an 8 KiB bank of the file and a CPU
address, or a CPU address of the fixed bank; the pack counts in 16 KiB banks, of which only the
low 14 bits of the address are the offset. The game's code lies in the file's last megabyte
(16 KiB banks 192-255), which the pack writes counted from the end of the PRG-ROM (bit 7 of the
place's bank, `$80` the last; the format's reader takes `$80 | n` as the n-th from the end, while
the shared builder only writes `$80` itself: this script widens its `place`). Each hook carries
the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the
game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not
on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked, its registers and RAM at $3000-$3FFF (zone data: $5000-$5FFF
stays the board's, whose registers are $5000-$50FF and $5120-$5125). Nothing goes in the game's
free space and the ROM keeps its size.
"""

NAME = 'Former Dawn (demo v3.2) widescreen'
SOURCE_CRC = 0x6A927AE7         # former_dawn_demo_v3_2_mesen.nes, data without the header
# The builds: (name, region, places moved from the MesenMXM build's).
# (name, region, places moved, assembler defines)
BUILDS = {
    0x6A927AE7: (NAME, 'ntsc', {}, []),
    # former_dawn.nes of the N8 Pro build (its world read from the SD card at each map): bank 498's
    # code 16 bytes lower, bank 496's damage 4 bytes higher; the fixed bank, bank 494 and the RAM
    # as the MesenMXM build's.
    0x54EF47AC: ('Former Dawn (demo v3.2, N8 Pro) widescreen', 'ntsc', {
        (498, 0xAB2A): (498, 0xAB1A),
        (498, 0xAC6F): (498, 0xAC5F),
        (498, 0xAC95): (498, 0xAC85),
        (498, 0xB065): (498, 0xB055),
        (498, 0xAC2C): (498, 0xAC1C),
        (498, 0xAC68): (498, 0xAC58),
        (498, 0xAAD8): (498, 0xAAC8),
        (496, 0xC503): (496, 0xC507),
    }, ['N8']),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (800,)
PRG_BANKS = 256                 # of 16 KiB
FIXED = 511                     # the last 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes). The reset vector: the reset
# goes through the hack's code first (the margin asked for, the zone's code made timeless, the
# game's first three instructions run there in their own six cycles).
HOOKS = [
    (0xFFFC, 'f4 e6', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The NMI's entry: the frame's settings (the margin, the overclock), every NMI.
    (0xE72D, '85 bb 86 bc', lambda s: jmp(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the reset and the NMI it goes on to.
CHECKS = [(0xE6F4, 0x0E), (0xE731, 0x02)]
# The widescreen's options applied as components (their hooks only with the option on; the core
# shows them with the widescreen options): (component, label, label_fr, hooks).
WIDE_COMPONENTS = [
    # Enemies in the margins: the culling's x test, the drawing's test of +$B5 and its screen
    # place, the sprite writer's x, the sprite build's start, the drawing loop's end (bank 498).
    ('margin_enemies', 'People and enemies in the margins', 'Personnages et ennemis dans les marges', [
        ((498, 0xAB2A), 'a5 05 f0 07', lambda s: jmp(s['wide_cull'])),
        ((498, 0xAC6F), 'b1 18 a0 a7', lambda s: jmp(s['wide_draw'])),
        ((498, 0xAC95), 'b1 18 85 10 c8 b1 18 85 11', lambda s: jmp(s['wide_pos'])),
        ((498, 0xB065), 'b1 0c 30 08', lambda s: jmp(s['wide_sx'])),
        ((498, 0xAC2C), '8d 23 05 a9 81', lambda s: jmp(s['wide_build'])),
        ((498, 0xAC68), 'a5 1a 10 ee', lambda s: jmp(s['wide_loop'])),
        # The handlers' loop test of +$B5 (fixed bank): margin entities awake with margin_freeze
        # off, asleep as the game's own off the screen with it on (its bit read by the code).
        (0xFA91, 'b1 3e d0 30', lambda s: jmp(s['wide_awake'])),
    ]),
]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the damage of a hit taken (bank 496 $C503, from both hit routines) and the other
    # subtraction from the life (bank 494 $A206) leave the player's life alone.
    ('invincible', 'Invincible (real-time combat)', 'Invincible (combat en temps réel)', [
        ((496, 0xC503), 'a5 00 a0 7e', lambda s: jmp(s['wide_hurt'])),
        ((494, 0xA206), 'b1 3e 38 e5 00', lambda s: jmp(s['wide_hurt2'])),
    ]),
    # No slowdown: the NMI's test of $070F, after the NMI's own overclock of 0.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE73E, 'ad 0f 07', lambda s: jmp(s['wide_clock'])),
    ]),
    # Smooth scrolling: the culling's start (bank 498), the next picture's camera final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((498, 0xAAD8), 'ae 26 05', lambda s: jmp(s['wide_smooth'])),
    ]),
    # Level select: the main loop's test of Select ($F79A).
    ('level_select', 'Level select (hold Up, press Select in the field: next place)',
     'Choix du niveau (Haut tenu, Select sur le terrain : lieu suivant)', [
        (0xF79A, 'a5 50 c5 44', lambda s: jmp(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (places in 8 KiB banks of the file, the pack's in 16 KiB ones).

import os
import shutil
import subprocess
import sys
import struct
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
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed bank ($E000)."""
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


def place_from_end(bank, address, banks):
    """The format's place, its bank counted from the end of the PRG-ROM past the first 128
    (Zaxnes' reader: bit 7 set, the low bits the bank from the end, 0 the last)."""
    assert 0 <= bank < banks, bank
    spec = bank if bank < 0x80 and bank != banks - 1 else 0x80 | (banks - 1 - bank)
    assert spec < 0x80 or (spec & 0x7F) == banks - 1 - bank
    return bytes([spec]) + struct.pack('<H', address)


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    hackpack.place = place_from_end
    name, region, moved, defines = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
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

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in WIDE_COMPONENTS + AIDS:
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
