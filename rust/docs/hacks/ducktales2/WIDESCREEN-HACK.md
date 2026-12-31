# DuckTales 2 (USA): the widescreen hack

This document describes completely the modification of *DuckTales 2 (USA)* that Zaxnes ships as a
built-in hack pack, the advanced mode of its widescreen. The appendices hold the new code and the
build script, which writes every hook after checking the bytes it replaces.

The background of the margins is not the hack's work: the emulator's DuckTales 2 margin decoder
(`rust/crates/zax-nes/src/wide_decode/ducktales2.rs`) reads the level's layout straight from the
ROM, as the game itself does (see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md),
section 4); it widens the game on its own, the simple mode. The hack does the objects: every
sprite placed in 16 bits, enemies that spawn, live and show in the margins (asleep and in grey
there with those options on, off by default, until the original's window reaches them), the flyers the game sends from the
screen's edge sent from the margin's edge, and, as components of their own, the camera reported to
Zaxnes for its smooth scrolling and the invincibility.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *DuckTales 2 (USA)*, UxROM (mapper 2), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `73C7FCF4` |
| Pack | `ducktales2-usa-widescreen.zxpk` (pack CRC-32 `2FA0FD68`, `tools/build.py` prints it) |
| Changes | hooks in bank 6 and the fixed bank 7, the ROM keeping its size; the code in the extension's zone fantôme |
| Other builds | their own packs from the same source: (Europe) `096D8364`, (France) `30C5E6CF`, (Germany) `0D14285A` (PAL), (Japan) `EDDCC468`; the Disney Afternoon Collection's (World) (Unl) `57085979`, the Spanish translation, the sprite fix and the UNROM to MMC3 conversion take the USA pack by its signatures |

**The other builds.** The builds before the USA one (Europe, France, Germany, Japan) have 10 object
slots instead of 16: an object's 19 fields 10 bytes apart (`$03FE + 10 k`), the RAM after them
114 bytes lower (`$052E` → `$04BC`), the code the same but moved by a few bytes (the fixed bank's
text and tables: Europe -26, France -26/-10, Germany -26/-11, Japan -28/-3, bank 6's `$AC9F` -4
in the European ones). `tools/port.py` finds each place by the bytes from it on (opcodes, RAM
operands through that layout, relative branches; immediates and ROM addresses left out), each
match unique; `tools/build.py` takes the build's own bytes there as the hooks' originals, maps
the hooks' jumps and the routines `src/wide.s` calls, and assembles it with `-D SLOTS10`. The bank
switch is checked up to its write only (`$D391`, 7 bytes): the UNROM to MMC3 conversion writes its
register otherwise and takes the USA pack. Not taken: the (Europe) (Beta) (its code otherwise).
"DuckTales 2 Deluxe" (a hack, its PRG grown to 256 KiB, `F825B2A3`) takes the USA pack by its
signatures. Its levels have their own format, which Zaxnes' decoder reads too (it knows the hack
by its size and its room read at `$C92D`): 12 rows of screens down, room `8 r + s + 1` for
screen `s` of row `r` (no room table), the rooms' bytes in bank `7 + ($C8)`; the offsets' base
and the tables stay the USA's (bank 4).

**Hack pack.** Zaxnes ships this hack as a hack pack, format 2, written by Zaxnes' shared builder
(`hackpack.py`; `python -I tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set to
Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`). `src/wide.s` is assembled for `$2000`: the zone
fantôme, which Zaxnes shows to instruction fetches only from power-on (`boot_zone`), the extension
unlocked (the code reads no data of its own there); its registers and RAM are at `$3000`-`$3FFF`
(`zone_data`). Each hook is a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked and applied by Zaxnes. UxROM (the game's board), MMC3 and MMC5 (conversions). The
widescreen is in three groups: "core" (Base: the settings, the sprites), "enemies" (Enemies in
the margins, needing it) and "edge spawns" (needing the enemies), with checks of the game's code
the hack relies on (`CHECKS` in `tools/build.py`). The aids are components of their own, applied
with or without the advanced mode: "Smooth scrolling" (`smooth_scroll`: the gameplay loop's frame,
`$C250`, reports the camera; its code in the zone) and "Invincible" (no code: the damage routine
`$F211` returns at once). No BPS patch is made for this game.

## 2. What the game does

The disassembly (`ducktales2wide/disasm`, the owner's, byte-identical) gives:

- **Level.** Read straight from the ROM, PRG banks 4 and 5 (`$C925`, a metatile at a world place;
  `$CA57`, the column drawer): a grid of 8 screens across (256 pixels) by 6 down (240 lines: a
  line past `$EF` carries into the row, `$F106`). The pointers copied at the level's start
  (`$C1B6`, 20 bytes at `$4B`): the room map `($4B)[8 row + screen]` (0: no screen), the room's
  64 bytes at `[$8000] + 64 room` (bit 14: bank 5) as 8 rows of 8 structures of 32 x 32 pixels,
  the structures' four metatiles `$4D/$4F/$51/$53`, the metatiles' four tiles `$55/$57/$59/$5B`,
  their sub-palettes `$5D`. The nametables hold a room's line `y` at tile row `y / 8`, the screens
  side by side.
- **Camera.** `$18:$17` = Scrooge's x - `$80`, kept to `[0, $700]` and snapped to a screen's edge
  where the room map has no screen next (`$EA97`); `$1B:$1A` down, `$1A` 0 but in the scrolls
  between screens, when the objects stop (`$C25E`). The status bar covers the picture's top 48
  lines (sprite 0, then a `$2006` split, `$C6EC`-`$C75F`).
- **Frame.** The gameplay loop (`$C250`) calls the frame's wait (`$C000`, `$C025`: `LDA $88 / BNE`
  at `$C055` until the NMI clears it; Zaxnes' idle loop), clears the sprites (`$D204`), runs Scrooge
  (`$E00F`, the camera with him) and the objects (`$F221`).
- **Objects.** 16 slots, 19 fields at `$03FE + 16 k + slot`: type `$03FE` (0 free), state `$040E`,
  list entry `$041E`, x `$04AE/$04BE`, y `$04DE/$04EE`, home x `$04FE/$050E`... The object loop
  (`$F244`) removes an object whose x is outside `[max(camera - 16, 0), +288)` (types `$70`,
  `$73`, `$86`, `$96` kept) and dispatches the others (bank 5 `$8E51`, handlers in bank 6); each
  draws itself through the metasprite routine (`$D0E6`), which works out each sprite's screen
  place in 16 bits and drew it only when both high bytes were 0. Collisions with Scrooge (`$F2D9`)
  and with the terrain (`$C925`, the whole level) are in world coordinates.
- **Spawns.** The list of the level and screen row (`$F430`, bank 6 `$9424`): entries of a column
  (x / 8), a line and a type, sorted by column. Moving right, a 16-pixel strip past the right edge
  (`$F395`, `[camera + 256, camera + 272)`); left, past the left edge (`$F3B7`); a room's start,
  the whole window (`$F3DB`). An entry alive (`$041E`) is not made again; one killed is flagged in
  the list (bank 6 `$8D44`).
- **Edge flyers.** Bank 6 `$93ED`: an object at screen x 76-179 sends one from camera + 268 or
  camera - 12 (by Scrooge's facing); `$AC9F`: one from camera + 264.

## 3. What changes

M is the margin the host offers, at most 248; the objects' margin is M with `margin_enemies` on,
0 off. With M = 0 every routine does exactly what the code it replaces does.

| Game routine | Original | Hack |
|---|---|---|
| sprites' clear (`$D204`) | the frame's sprites hidden from offset X | the extension's settings first (margin, layout `$0A`: sprites free of the extents, high bytes kept; overclock 64 lines, 255 with "No slowdown") |
| a sprite's test (`$D178`) | drawn when both screen high bytes are 0 | drawn within `[-M, 256 + M)` across (y as before); every sprite drawn gets its x high byte at `$3100 + 4n` (`$5100`) and its flags (grey or not) at `+1` |
| the object loop's test (`$F264`) | kept within `[max(camera - 16, 0), +288)` | within `[max(camera - 16 - M, 0), +288 + 2M)`; with `scrooge_attacks_4_3`, a thing Scrooge can send flying (type `$8D` up) once away from its home place keeps the original's window |
| the list's strips (`$F395`, `$F3B7`) | 16 pixels past the edge moved towards | the same strip past the margin first (flagged for the reserve), then the game's |
| a room's start (`$F3EF`, `$F401`) | `[camera - 16, camera + 272)` | `[camera - 16 - M, camera + 272 + M)` |
| a list entry made (`$F4BC`) | its entry kept | with `margin_freeze`, it sleeps when made outside the original's window |
| a slot asked for (`$F348`) | the first free one | refused to an object a sleeping one makes; refused to a list entry past the margin while fewer than two slots are free (with `margin_reserve` and room in the reserve: the last slot lent instead, the entry made there for the reserve) |
| the reserve (`margin_reserve`) | none | 16 extra objects in the extension's RAM (`$3260`-`$326F` in use; `$3300 + 16 k + n` field k of entry n: the slot's 19 fields, then `WV_DORMANT`). An entry made for it leaves the last slot at `$F4BC` (the slot given back); the list's search of a live object of an entry (`$F493`, in place of `LDY $07 / LDA ($00),Y`) also finds one in the reserve. At the object loop's end (`wide_next`) each entry runs in the last slot (lent when not free): the loop from `$F25D` for that slot alone (its window test, its frame, its sprites, asleep as the game's); within the original's window with a free slot it goes there, the game's object. Emptied on another screen row or a camera jump of 64 pixels or more |
| the dispatch (`$F29B`) and the next slot (`$F292`) | the object's frame | a sleeping one wakes in the original's window; until then, once started (state past 0), its frame is run and undone (its 19 fields written back), its sprites flagged grey with `margin_freeze_tint` |
| distance to Scrooge (bank 6 `$8E98`) | the low byte of the difference (aliases past 255) | 255 when 256 or more away |
| edge flyers (bank 6 `$93F1`, `$9401`, `$AC9F`) | camera + 268 / - 12 / + 264 | with `margin_edge_spawns`, M further (left: not before the level) |
| gameplay loop's frame (`$C250`, component `smooth_scroll`) | | the camera `$18:$17` reported at `$37F0`-`$37F3`; its fraction Scrooge's (`$95`) when it moved as far as he did; none while the camera scrolls down or up |
| damage (`$F211`, component `invincible`) | HP `$CF` less 8 | nothing (the knockback stays; pits still kill) |

## 4. Options

| Key | Bit | Default | What |
|---|---|---|---|
| `margin_enemies` | 0 | on | enemies spawn, live and go as far as the margins |
| `invincible` | 1 | off | no damage (component) |
| `no_slowdown` | 2 | on | 255 lines of overclock |
| `smooth_scroll` | 3 | off | the camera reported (component); timing checked, below |
| `margin_freeze` | 5 | off | an enemy made in a margin asleep there |
| `margin_freeze_tint` | 6 | off | asleep enemies in grey |
| `scrooge_attacks_4_3` | 7 | off | what Scrooge sends flying removed at the original's edges |
| `margin_edge_spawns` | 8 | on | the edge flyers from the margin's edge |
| `margin_reserve` | 9 | on | the reserve: 16 extra objects for the margins' enemies; off, a margin spawn leaves a slot free |

Not offered for this game, with the reason:

- `level_select`: the game has its own stage select (the level map after the title); the owner judged it enough (2026-12-25).
- `margin_freeze_slotless`: an asleep enemy is the game's object in its slot, or an entry of the reserve when none is free; a picture without a slot would be a second reserve.

The smooth scrolling's timing, measured on 2026-12-26 (the probe's `SMOOTHLOG`, the reported
camera of each picture against the PPU's playfield scroll; Niagara from power-on, Right held and
jumping, 3600 frames): 0 off on 1025 of 1025 moving frames, best lag k = +0 (1023 of 1025), at
margin 128 and 0: the report at the gameplay loop's frame is the right picture's.

## 5. Limits

- The vertical scrolls between screens: the decoder follows the camera's line (each row placed
  by the camera and its tile row), the objects stop there as in the game; no vertical margin.
- An object of the reserve touches nothing and is not hit (the game's collisions go over its
  slots): it is in the reserve in the margins, and in the original's window only while no slot is
  free. Checked on the first level at margin 248 (3000 frames walking right): the 10-slot builds
  reach the USA's 16-slot counts (12 objects at most, 7.94 on average; 10 and 7.57 without the
  reserve); off and at margin 0, CPU RAM as the previous pack's but for one frame (timing).
- A sleeping enemy's frame is run and undone: what it changes outside its own fields (a sound, a
  shared counter) is not undone; the objects it would make are refused.
- Other 8-bit distances of the enemies' behaviours than `$8E88` are left as they are.
- No second sprite page: the game's own flicker (its order turned every other frame) shares the
  64 sprites.

## Appendices

### A. `src/wide.s`

```asm
; DuckTales 2 (USA): the widescreen hack (Zaxnes hack pack).
;
; The code is assembled for $2000: the extension's zone fantôme, which Zaxnes shows to
; instruction fetches only, from power-on (the pack's boot_zone); the game's data reads there
; still reach the PPU, and this code reads no data of its own there. The extension's registers
; and RAM are at $3000-$3FFF for the zone's own instructions (zone_data). The game reaches the
; code through hooks in its own code (tools/build.py). The background of the margins is Zaxnes'
; margin decoder's work (wide_decode/ducktales2.rs: the game reads its levels straight from the
; ROM); the hack does the objects:
;
;  * every sprite of the game's metasprite routine ($D0E6) is placed in 16 bits: one in a margin
;    gets the high byte of its x (the game drew a sprite only on the screen, both high bytes 0);
;  * the objects (16 slots, $03FE + slot the type) live from 16 pixels left of the screen's left
;    edge to 16 right of its right edge in the original ($F25D); with the option margin_enemies,
;    as far as the margins go (the original's window widened by the margin each side);
;  * the stage's list spawns its enemies from a 16-pixel strip just past the screen's edge the
;    camera moves towards ($F395 right, $F3B7 left; the whole window when a room starts, $F3EF):
;    with margin_enemies the same strip past the margin is scanned too, then the original's (a
;    list entry already alive is skipped by the game itself);
;  * an enemy that spawns in a margin sleeps there with the option margin_freeze (on by default):
;    once it has run its first frame (its state past 0), its frame is run and undone (its 19
;    fields kept and written back, the objects it would make refused), so it shows still, and in
;    grey with margin_freeze_tint, until it comes into the original's window; awake, it stays so;
;  * margin_reserve: an enemy of the list spawning in a margin takes a slot only while two are
;    free (the original's strip still spawns it when it comes to the screen's edge);
;  * margin_edge_spawns: the flyers the game makes 8 or 12 pixels past the screen's edge (bank 6
;    $93ED, $AC9F) are made past the margin instead;
;  * scrooge_attacks_4_3 (on by default): a thing Scrooge sent flying with his cane (types $8D
;    up, away from where they were made) is removed at the original's edges, as in the game;
;    off, it flies on into the margins and hits what is there (the game's collisions are in
;    world coordinates);
;  * an object's distance across to Scrooge ($8E88) saturates at 255 (the game's 8-bit result
;    would alias across the margins: an enemy 270 pixels away acted as if 14 away);
;  * the camera is reported to Zaxnes at the gameplay loop's wait (the component smooth_scroll).
;
; With a margin of 0, or margin_enemies off, every routine does what the code it replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 3 high bytes kept
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on ($500A)
WIDE_OPTIONS2   = EXT + $01D    ; R: their second byte ($501D)
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; enemies in the margins (off: the original's edges)
OPT_INVINCIBLE  = $02           ; a testing aid: Scrooge takes no damage (a component)
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported (the component smooth_scroll)
OPT_FREEZE      = $20           ; enemies that spawn in a margin sleep there
OPT_TINT        = $40           ; the sleeping enemies in grey
OPT_ATTACKS_4_3 = $80           ; Scrooge's attacks kept to the original screen
OPT2_EDGE       = $01           ; ($501D) margin_edge_spawns: the edge flyers past the margin
OPT2_RESERVE    = $02           ; ($501D) margin_reserve: the reserve, extra objects for the margins

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255

; Variables in the extension's RAM (EXT + $200 to EXT + $2FF).
WV_M            = EXT + $200    ; margin of this frame (the sprites')
WV_MOBJ         = EXT + $201    ; the margin objects spawn and live in: WV_M, 0 with the option off
WV_WL           = EXT + $202    ; the objects' window: 288 + 2 WV_MOBJ wide
WV_WH           = EXT + $203
WV_T0           = EXT + $204    ; scratch
WV_T1           = EXT + $205
WV_T2           = EXT + $206
WV_T3           = EXT + $207
WV_FREEZE_ON    = EXT + $208    ; non-zero: enemies that spawn in a margin sleep (option)
WV_TINT_ON      = EXT + $209    ; non-zero: the sleeping enemies in grey (option)
WV_FROZEN       = EXT + $20A    ; non-zero: the object at hand runs a frame that is undone
WV_SPRFLAG      = EXT + $20B    ; the flags of the sprites being placed (bit 0: grey)
WV_WIDESCAN     = EXT + $20C    ; non-zero: the list's strip past the margin is being scanned
WV_EDGE_ON      = EXT + $20D    ; non-zero: the edge flyers past the margin (option)
WV_RESERVE_ON   = EXT + $20E    ; non-zero: the reserve on (option, with the objects' margin)
WV_CAM_PREV     = EXT + $20F    ; the smooth scrolling: the camera x and Scrooge's last frame
WV_PX_PREV      = EXT + $210
WV_EDGE_D       = EXT + $211    ; an edge flyer's distance past the screen
WV_ATTACKS_4_3  = EXT + $212    ; non-zero: what Scrooge sends flying kept to the original (option)
WV_DORMANT      = EXT + $220    ; + slot: the list entry of an enemy asleep, $FF awake
WV_SNAP         = EXT + $240    ; the fields of the object running a frame that is undone
; The reserve (margin_reserve): RS_MAX objects past the game's slots, field k of entry n at
; RS_F + 16 k + n (k 0-18 the slot's fields, 19 WV_DORMANT).
RS_MAX          = 16
RS_USED         = EXT + $260    ; + entry: non-zero in use
WV_RI           = EXT + $270    ; the entry at hand
WV_LENT         = EXT + $271    ; non-zero: the last slot lent, its object in WV_SAVE
WV_TORES        = EXT + $272    ; non-zero: the list entry at hand goes to the reserve
WV_PCL          = EXT + $273    ; the camera of the last frame (x, y's screen row): the reserve
WV_PCH          = EXT + $274    ; emptied on a jump
WV_PROW         = EXT + $275
WV_RSANY        = EXT + $276    ; non-zero: an entry went in since the last emptying
WV_HAND         = EXT + $277    ; a free slot for an entry handed to the game
WV_SVX          = EXT + $278    ; X, Y and the loop's slot kept
WV_SVY          = EXT + $279
WV_SVSLOT       = EXT + $27A
WV_INRES        = EXT + $27B    ; non-zero: the reserve's turns are running
RS_F            = EXT + $300    ; 20 fields x 16 ($3300-$343F)
WV_SAVE         = EXT + $440    ; the last slot's 20 fields while lent
LAST            = SLOTS - 1     ; the slot an entry runs in (the object loop's last)

; The game.
CAM_LO          = $17           ; the camera's x: pixel and screen
CAM_HI          = $18
CAM_Y_LO        = $1A           ; its y: line (0-239) and screen row
; The objects: 16 slots, an object's 19 fields at $03FE + 16 k + slot (-D SLOTS10, the builds
; before the USA one: 10 slots, its fields at $03FE + 10 k + slot).
.ifdef SLOTS10
SLOTS           = 10
.else
SLOTS           = 16
.endif
OBJ_TYPE        = $03FE         ; + slot: an object's type (0: the slot is free)
OBJ_STATE       = OBJ_TYPE + SLOTS      ; + slot: its state (0: not yet started)
OBJ_ENTRY       = OBJ_TYPE + 2 * SLOTS  ; + slot: the stage list's entry it came from ($FF none)
OBJ_X           = OBJ_TYPE + 11 * SLOTS ; + slot: its x, pixel and screen ($04AE / $04BE)
OBJ_SCREEN      = OBJ_TYPE + 12 * SLOTS
OBJ_HOME_X      = OBJ_TYPE + 16 * SLOTS ; + slot: where it was made, pixel and screen
OBJ_HOME_SCREEN = OBJ_TYPE + 17 * SLOTS
GOLFED          = $8D           ; the first type Scrooge's cane can send flying ($E466)
FIELDS          = 19            ; an object's fields: OBJ_TYPE + SLOTS k, k 0-18
SLOT            = $B1           ; the object loop's slot
PLAYER_X_FRAC   = $95           ; Scrooge's x: fraction, pixel, screen
PLAYER_X        = $96
PLAYER_SCREEN   = $97
LIST_ENTRY      = $06           ; the list scan's entry at hand

; The game's routines, at the USA build's places (tools/build.py gives each build's: -D).
.ifndef SELECT_BANK
SELECT_BANK     = $D391         ; switches PRG bank A in
FREE_SLOT       = $F33A         ; finds a slot of type A (0: a free one): carry clear, X
COLUMN          = $F416         ; $0B:$0A into a list column (x / 8; 0 before, $FE past the level)
LIST_SCAN       = $F430         ; spawns the list's entries of columns [$04, $05) of row Y
FRAME           = $C000         ; the gameplay loop's frame (its wait included)
LOOP_SLOT       = $F25D         ; the object loop from slot $B1 on (its test, its dispatch)
LIST_NEXT       = $F4C1         ; the list scan's next entry
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The extension's settings: the margin, the extents, the layout and the overclock (A only).
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    LDA     WIDE_OPTIONS                ; enemies in the margins, or at the original edges
    AND     #OPT_ENEMIES
    BEQ     @objects
    LDA     WV_M
@objects:
    STA     WV_MOBJ
    ASL     A                           ; their window: 288 + 2 M
    STA     WV_WL
    LDA     #$00
    ROL     A
    STA     WV_WH
    CLC
    LDA     WV_WL
    ADC     #$20
    STA     WV_WL
    LDA     WV_WH
    ADC     #$01
    STA     WV_WH
    LDA     WIDE_OPTIONS                ; enemies asleep in the margins, in grey
    AND     #OPT_FREEZE
    STA     WV_FREEZE_ON
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    STA     WV_TINT_ON
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    STA     WV_ATTACKS_4_3
    LDA     WIDE_OPTIONS2
    AND     #OPT2_EDGE
    STA     WV_EDGE_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_RESERVE
    STA     WV_RESERVE_ON
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #$0A                        ; sprites free of the extents, high bytes kept (every
    STA     WIDE_LAYOUT                 ; sprite placed gets one, with its flags)
    LDA     WIDE_OPTIONS
    AND     #OPT_NO_SLOWDOWN
    BEQ     @normal
    LDA     #NO_SLOWDOWN_LINES
    BNE     @overclock
@normal:
    LDA     #OVERCLOCK_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    LDA     WV_MOBJ                     ; the reserve: the option with the objects' margin
    BNE     @reserve
    STA     WV_RESERVE_ON
@reserve:
    JMP     reserve_check

; The sprites' clear ($D204, in place of STX $89 / LDA #$F0: the frame's sprites from offset X
; on): the settings, once a frame or so, then the game's.
wide_clear:
    JSR     wide_settings
    STX     $89
    LDA     #$F0
    RTS

; ---------------------------------------------------------------------------- ;
; Sprites. The metasprite routine places each sprite at $07:$06 across, $09:$08 down (screen
; pixels, 16-bit) and drew it only when both high bytes were 0 ($D178, in place of LDA $07 / ORA
; $09 / BNE skip): carry set to skip it. One in a margin is placed, with the high byte of its x;
; every sprite placed gets its high byte and flags (X its OAM offset).
wide_sprite:
    LDA     $09
    BNE     @skip
    LDA     $07
    BEQ     @put
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @skip
    LDA     $06                         ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    BCC     @skip
    LDA     #$FF
    BNE     @put
@right:
    LDA     $06                         ; 256 <= x: below 256 + M?
    CMP     WV_M
    BCS     @skip
    LDA     #$01
@put:
    STA     WIDE_SPRHI,x
    LDA     WV_SPRFLAG
    STA     WIDE_SPRHI + 1,x
    CLC
    RTS
@skip:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; The objects' window: from max(camera - 16 - M, 0), 288 + 2 M wide (the original's: M = 0, the
; game's $13:$14 then); WV_T1:WV_T0 its start.
wide_window:
    SEC
    LDA     CAM_LO
    SBC     #$10
    STA     WV_T0
    LDA     CAM_HI
    SBC     #$00
    STA     WV_T1
    SEC
    LDA     WV_T0
    SBC     WV_MOBJ
    STA     WV_T0
    LDA     WV_T1
    SBC     #$00
    STA     WV_T1
    BPL     @rts
    LDA     #$00
    STA     WV_T0
    STA     WV_T1
@rts:
    RTS

; Whether object X lives on ($F264, in place of its x - $13:$14 within [0, 288)): carry clear
; when its x is within the objects' window. With scrooge_attacks_4_3, a thing Scrooge can hit
; with his cane (types $8D up: rocks, chests...) once it left its place (sent flying) keeps the
; original's window.
wide_keep:
    LDA     WV_ATTACKS_4_3
    BEQ     @wide
    LDA     OBJ_TYPE,x
    CMP     #GOLFED
    BCC     @wide
    LDA     OBJ_X,x
    CMP     OBJ_HOME_X,x
    BNE     @flying
    LDA     OBJ_SCREEN,x
    CMP     OBJ_HOME_SCREEN,x
    BEQ     @wide
@flying:
    JMP     wide_original
@wide:
    JSR     wide_window
    SEC                                 ; d = x - start
    LDA     OBJ_X,x
    SBC     WV_T0
    STA     WV_T2
    LDA     OBJ_SCREEN,x
    SBC     WV_T1
    BCC     @out                        ; before the window
    STA     WV_T3
    LDA     WV_T2                       ; d < width: carry clear
    CMP     WV_WL
    LDA     WV_T3
    SBC     WV_WH
    RTS
@out:
    SEC
    RTS

; Whether object X is within the original's window: carry clear when it is (the game's own
; test, $13:$14 = max(camera - 16, 0), 288 wide).
wide_original:
    SEC
    LDA     CAM_LO
    SBC     #$10
    STA     WV_T0
    LDA     CAM_HI
    SBC     #$00
    STA     WV_T1
    BPL     @inside
    LDA     #$00
    STA     WV_T0
    STA     WV_T1
@inside:
    SEC
    LDA     OBJ_X,x
    SBC     WV_T0
    STA     WV_T2
    LDA     OBJ_SCREEN,x
    SBC     WV_T1
    BCC     @out
    BNE     @far
    CLC                                 ; d < 256
    RTS
@far:
    CMP     #$01                        ; 256 <= d < 288
    BNE     @out
    LDA     WV_T2
    CMP     #$20
    RTS
@out:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; The stage list's spawns. $0B:$0A = the camera plus A (signed 8-bit) plus or minus the margin.

; $0B:$0A = camera + 256 + A + M (A 0 to 255).
wide_right_of:
    CLC
    ADC     CAM_LO
    STA     $0A
    LDA     CAM_HI
    ADC     #$01
    STA     $0B
    CLC
    LDA     $0A
    ADC     WV_MOBJ
    STA     $0A
    LDA     $0B
    ADC     #$00
    STA     $0B
    RTS

; $0B:$0A = camera - A - M.
wide_left_of:
    STA     WV_T0
    SEC
    LDA     CAM_LO
    SBC     WV_T0
    STA     $0A
    LDA     CAM_HI
    SBC     #$00
    STA     $0B
    SEC
    LDA     $0A
    SBC     WV_MOBJ
    STA     $0A
    LDA     $0B
    SBC     #$00
    STA     $0B
    RTS

; Scans the list's columns [$04, $05) past the margin (the camera's row), WV_WIDESCAN set.
wide_scan:
    LDA     $04
    CMP     $05
    BCS     @rts
    LDA     #$01
    STA     WV_WIDESCAN
    LDY     $1B
    JSR     LIST_SCAN
    LDA     #$00
    STA     WV_WIDESCAN
@rts:
    RTS

; $F395 (moving right), in place of $0B:$0A = camera + 256: the strip [camera + 256 + M,
; camera + 272 + M) scanned first, then the game's from that place.
wide_strip_right:
    LDA     WV_MOBJ
    BEQ     @game
    LDA     #$00
    JSR     wide_right_of
    JSR     COLUMN
    STA     $04
    LDA     #$10
    JSR     wide_right_of
    JSR     COLUMN
    STA     $05
    JSR     wide_scan
@game:
    CLC
    LDA     CAM_LO
    STA     $0A
    LDA     CAM_HI
    ADC     #$01
    STA     $0B
    RTS

; $F3B7 (moving left), in place of $0B:$0A = camera - 16: the strip [camera - 16 - M,
; camera - M) scanned first, then the game's from that place.
wide_strip_left:
    LDA     WV_MOBJ
    BEQ     @game
    LDA     #$10
    JSR     wide_left_of
    JSR     COLUMN
    STA     $04
    LDA     #$00
    JSR     wide_left_of
    JSR     COLUMN
    STA     $05
    JSR     wide_scan
@game:
    SEC
    LDA     CAM_LO
    SBC     #$10
    STA     $0A
    LDA     CAM_HI
    SBC     #$00
    STA     $0B
    RTS

; A room's start ($F3EF and $F401, in place of camera - 16 and camera + 272): the whole window.
wide_room_left:
    LDA     #$10
    JMP     wide_left_of

wide_room_right:
    LDA     #$10
    JMP     wide_right_of

; A list entry spawned ($F4BC, in place of LDA $06 / STA $041E,X; X the slot): its entry kept,
; and it sleeps when it spawned outside the original's window, with the option.
wide_spawned:
    LDA     LIST_ENTRY
    STA     OBJ_ENTRY,x
    LDA     WV_FREEZE_ON
    BEQ     @awake
    LDA     WV_MOBJ
    BEQ     @awake
    JSR     wide_original
    BCC     @awake
    LDA     LIST_ENTRY
    STA     WV_DORMANT,x
    JMP     @reserve
@awake:
    LDA     #$FF
    STA     WV_DORMANT,x
@reserve:
    LDA     WV_TORES                    ; made for the reserve: into it, the last slot given back
    BEQ     @rts
    LDA     #$00
    STA     WV_TORES
    STY     WV_SVY
    JSR     reserve_room
    STY     WV_RI
    LDA     #$01
    STA     RS_USED,y
    STA     WV_RSANY
    LDX     #LAST
    JSR     copy_out
    LDA     #$00
    STA     OBJ_TYPE + LAST
    JSR     back_last
    LDY     WV_SVY
    LDX     #LAST
@rts:
    RTS

; A slot asked for ($F348, in place of LDA #0 / JSR $F33A): refused (carry set, back to the
; spawn's caller) for an object a sleeping one would make, and for a list entry past the margin
; while fewer than two slots are free (option margin_reserve).
wide_gate:
    LDA     WV_FROZEN
    BNE     @refuse
    LDA     WV_WIDESCAN
    BEQ     @game
    STX     WV_T0
    STY     WV_T1                       ; Y: the type to spawn
    LDY     #$00                        ; free slots, up to 2
    LDX     #SLOTS - 1
@count:
    LDA     OBJ_TYPE,x
    BNE     @next
    INY
    CPY     #$02
    BCS     @enough
@next:
    DEX
    BPL     @count
    JSR     reserve_room                ; the reserve with room: made in the last slot lent,
    BCC     @none                       ; then kept in the reserve (wide_spawned)
    JSR     lend_last
    LDA     #$01
    STA     WV_TORES
    LDX     WV_T0
    LDY     WV_T1
    LDA     #$00
    JMP     FREE_SLOT
@none:
    LDX     WV_T0
    LDY     WV_T1
@refuse:
    PLA
    PLA
    SEC
    RTS
@enough:
    LDX     WV_T0
    LDY     WV_T1
@game:
    LDA     #$00
    JMP     FREE_SLOT

; ---------------------------------------------------------------------------- ;
; Sleeping enemies.

; The object loop's dispatch ($F29B, in place of LDA #5 / JSR $D391; X the slot): an enemy
; asleep wakes in the original's window; otherwise, once started, its frame is undone.
wide_think:
    LDA     WV_FREEZE_ON
    BEQ     @run
    LDA     WV_DORMANT,x
    CMP     #$FF
    BEQ     @run
    CMP     OBJ_ENTRY,x                 ; another object took the slot since: awake
    BNE     @wake
    JSR     wide_original
    BCC     @wake
    LDA     OBJ_STATE,x                 ; its first frame runs (it starts)
    BEQ     @run
    JSR     wide_freeze
    JMP     @run
@wake:
    LDA     #$FF
    STA     WV_DORMANT,x
@run:
    LDA     #$05
    JMP     SELECT_BANK

; Object X's frame to be undone: its fields kept, its sprites flagged (grey with the option).
wide_freeze:
    LDA     #$01
    STA     WV_FROZEN
    LDA     WV_TINT_ON
    BEQ     :+
    LDA     #$01
:   STA     WV_SPRFLAG
.repeat FIELDS, k
    LDA     OBJ_TYPE + k * SLOTS,x
    STA     WV_SNAP + k
.endrepeat
    RTS

; The object loop's next slot ($F292, in place of INC $B1 / LDA $B1 / CMP #$10): a frame to undo
; is undone first.
wide_next:
    LDA     WV_FROZEN
    BNE     @undo
@next:
    INC     SLOT
    LDA     SLOT
    CMP     #SLOTS
    BCS     @end
    RTS
@end:
    LDA     WV_RESERVE_ON               ; the loop's end: the reserve's turns (not in one)
    BEQ     @done
    LDA     WV_INRES
    BNE     @done
    JSR     reserve_turns
@done:
    LDA     SLOT
    CMP     #SLOTS
    RTS
@undo:
    LDX     SLOT
.repeat FIELDS, k
    LDA     WV_SNAP + k
    STA     OBJ_TYPE + k * SLOTS,x
.endrepeat
    LDA     #$00
    STA     WV_FROZEN
    STA     WV_SPRFLAG
    JMP     @next

; ---------------------------------------------------------------------------- ;
; The flyers the game makes past the screen's edge (bank 6): past the margin with the option.

; $93F1, in place of $0B:$0A = camera + $10C (A = $0B after it).
wide_edge_right_12:
    LDA     #$0C
    BNE     wide_edge_right
; $AC9F, in place of $0B:$0A = camera + $108.
wide_edge_right_8:
    LDA     #$08
wide_edge_right:
    STA     WV_EDGE_D
    CLC
    LDA     CAM_LO
    ADC     WV_EDGE_D
    STA     $0A
    LDA     CAM_HI
    ADC     #$01
    STA     $0B
    LDA     WV_EDGE_ON
    BEQ     @rts
    CLC
    LDA     $0A
    ADC     WV_MOBJ
    STA     $0A
    LDA     $0B
    ADC     #$00
    STA     $0B
@rts:
    LDA     $0B
    RTS

; $9401, in place of $0B:$0A = camera - $0C (A = $0B after it): past the margin, unless that is
; before the level (the original's place then).
wide_edge_left_12:
    SEC
    LDA     CAM_LO
    SBC     #$0C
    STA     $0A
    LDA     CAM_HI
    SBC     #$00
    STA     $0B
    LDA     WV_EDGE_ON
    BEQ     @rts
    SEC
    LDA     $0A
    SBC     WV_MOBJ
    STA     WV_T0
    LDA     $0B
    SBC     #$00
    BMI     @rts
    STA     $0B
    LDA     WV_T0
    STA     $0A
@rts:
    LDA     $0B
    RTS

; ---------------------------------------------------------------------------- ;
; An object's distance across to Scrooge (bank 6 $8E98, in place of $0B:$0A -= Scrooge's x / BPL
; positive): the game keeps the low byte, complemented when negative; past 255 pixels it aliased.
; Now N as the sign, and the low byte $FF (or 0, complemented to $FF) when 256 or more away.
wide_distance:
    SEC
    LDA     $0A
    SBC     PLAYER_X
    STA     $0A
    LDA     $0B
    SBC     PLAYER_SCREEN
    STA     $0B
    BMI     @negative
    BEQ     @rts
    LDA     #$FF                        ; 256 or more to the right
    STA     $0A
    LDA     $0B
    RTS
@negative:
    CMP     #$FF
    BEQ     @near
    LDA     #$00                        ; 257 or more to the left: complemented to $FF
    STA     $0A
@near:
    LDA     $0B
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): the gameplay loop's frame ($C250, in place of JSR $C000, the frame's work done)
; reports the camera $18:$17 to Zaxnes; when it moved as far as Scrooge did, its fraction is his
; ($95). A only.
wide_smooth:
    LDA     CAM_Y_LO                    ; a vertical scroll between screens: no report
    BNE     @done
    LDA     CAM_LO
    STA     REPORT + 1
    LDA     CAM_HI
    STA     REPORT + 2
    LDA     CAM_LO                      ; the camera's move this frame
    SEC
    SBC     WV_CAM_PREV
    BEQ     @still
    STA     WV_T1
    LDA     PLAYER_X                    ; Scrooge's
    SEC
    SBC     WV_PX_PREV
    CMP     WV_T1
    BNE     @still
    LDA     PLAYER_X_FRAC
    JMP     @fraction
@still:
    LDA     #$00
@fraction:
    STA     REPORT + 3
    LDA     #$03
    STA     REPORT
@done:
    LDA     CAM_LO
    STA     WV_CAM_PREV
    LDA     PLAYER_X
    STA     WV_PX_PREV
    JMP     FRAME

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, with the objects' margin): objects past the game's slots, so that
; the margins' enemies never take the slots the game's own spawns need. A list entry past the
; margin finding fewer than two free slots is made by the game in the last slot lent and kept in
; the reserve. After the game's object loop each entry takes its turn in the last slot (lent when
; it is not free): the loop for that slot alone (its window test, its frame and sprites); within
; the original's window with a free slot it goes there, the game's object from then on.

; Emptied while it is off, when the camera jumps 64 pixels or more across, or to another screen
; row (a room, a death). From wide_settings, every frame (X and Y kept).
reserve_check:
    LDA     WV_RESERVE_ON
    ORA     WV_RSANY
    BEQ     @rts
    STX     WV_SVX
    STY     WV_SVY
    LDA     WV_RESERVE_ON
    BEQ     @empty
    LDA     CAM_Y_LO + 1
    CMP     WV_PROW
    BNE     @empty
    SEC
    LDA     CAM_LO
    SBC     WV_PCL
    TAY
    LDA     CAM_HI
    SBC     WV_PCH
    BEQ     @small
    CMP     #$FF
    BNE     @empty
    CPY     #$C0
    BCS     @keep
    BCC     @empty
@small:
    CPY     #$40
    BCC     @keep
@empty:
    LDX     #RS_MAX - 1
    LDA     #$00
    STA     WV_RSANY
@clear:
    STA     RS_USED,x
    DEX
    BPL     @clear
@keep:
    LDA     CAM_LO
    STA     WV_PCL
    LDA     CAM_HI
    STA     WV_PCH
    LDA     CAM_Y_LO + 1
    STA     WV_PROW
    LDX     WV_SVX
    LDY     WV_SVY
@rts:
    RTS

; C set, Y a free entry, when the reserve is on with room.
reserve_room:
    LDA     WV_RESERVE_ON
    BEQ     @none
    LDY     #RS_MAX - 1
@look:
    LDA     RS_USED,y
    BEQ     @yes
    DEY
    BPL     @look
@none:
    CLC
    RTS
@yes:
    SEC
    RTS

; Slot X into entry WV_RI, entry WV_RI into slot X.
copy_out:
    LDY     WV_RI
.repeat FIELDS, k
    LDA     OBJ_TYPE + k * SLOTS,x
    STA     RS_F + 16 * k,y
.endrepeat
    LDA     WV_DORMANT,x
    STA     RS_F + 16 * FIELDS,y
    RTS

copy_in:
    LDY     WV_RI
.repeat FIELDS, k
    LDA     RS_F + 16 * k,y
    STA     OBJ_TYPE + k * SLOTS,x
.endrepeat
    LDA     RS_F + 16 * FIELDS,y
    STA     WV_DORMANT,x
    RTS

; The last slot lent: its object kept aside (the slot free), given back.
lend_last:
    LDA     WV_LENT
    BEQ     @lend
    RTS
@lend:
.repeat FIELDS, k
    LDA     OBJ_TYPE + k * SLOTS + LAST
    STA     WV_SAVE + k
.endrepeat
    LDA     WV_DORMANT + LAST
    STA     WV_SAVE + FIELDS
    LDA     #$00
    STA     OBJ_TYPE + LAST
    LDA     #$01
    STA     WV_LENT
    RTS

back_last:
    LDA     WV_LENT
    BNE     @back
    RTS
@back:
.repeat FIELDS, k
    LDA     WV_SAVE + k
    STA     OBJ_TYPE + k * SLOTS + LAST
.endrepeat
    LDA     WV_SAVE + FIELDS
    STA     WV_DORMANT + LAST
    LDA     #$00
    STA     WV_LENT
    RTS

; The list's search of a live object of the entry ($F493, in place of LDY $07 / LDA ($00),Y,
; after it): an entry alive in the reserve is alive, not made again (on to $F4C1).
wide_dup:
    LDA     WV_RESERVE_ON
    BEQ     @game
    LDX     #RS_MAX - 1
@look:
    LDA     RS_USED,x
    BEQ     @next
    LDA     RS_F + 16 * 2,x             ; its list entry
    CMP     LIST_ENTRY
    BEQ     @alive
@next:
    DEX
    BPL     @look
@game:
    LDY     $07
    LDA     ($00),y
    RTS
@alive:
    PLA
    PLA
    JMP     LIST_NEXT

; The object loop's end (from wide_next): each entry of the reserve in the last slot, the object
; loop for that slot alone; within the original's window with a free slot it stays in one.
reserve_turns:
    LDA     #$01
    STA     WV_INRES
    LDA     SLOT
    STA     WV_SVSLOT
    LDA     #$00
    STA     WV_RI
@entry:
    LDY     WV_RI
    LDA     RS_USED,y
    BEQ     @next
    LDA     OBJ_TYPE + LAST
    BEQ     @free
    JSR     lend_last
@free:
    LDX     #LAST
    JSR     copy_in
    LDA     #LAST
    STA     SLOT
    JSR     LOOP_SLOT
    LDX     #LAST
    LDA     OBJ_TYPE,x
    BEQ     @gone                       ; removed or done: the entry free
    JSR     wide_original
    BCS     @back                       ; outside the original's window
    LDA     WV_LENT
    BEQ     @stays                      ; in a free slot already
    JSR     free_other
    BCC     @back
    LDX     #LAST                       ; the last slot's column into slot WV_HAND
    JSR     copy_out
    LDX     WV_HAND
    JSR     copy_in
@stays:
    LDY     WV_RI
    LDA     #$00
    STA     RS_USED,y
    LDA     WV_LENT
    BEQ     @next
    JSR     back_last
    JMP     @next
@gone:
    LDY     WV_RI
    STA     RS_USED,y
    JMP     @slot
@back:
    LDX     #LAST
    JSR     copy_out
@slot:
    LDA     #$00
    STA     OBJ_TYPE + LAST
    JSR     back_last
@next:
    INC     WV_RI
    LDA     WV_RI
    CMP     #RS_MAX
    BCS     @done
    JMP     @entry
@done:
    LDA     WV_SVSLOT
    STA     SLOT
    LDA     #$00
    STA     WV_INRES
    RTS

; C set, WV_HAND a free slot but the last, when there is one.
free_other:
    LDX     #LAST - 1
@look:
    LDA     OBJ_TYPE,x
    BEQ     @free
    DEX
    BPL     @look
    CLC
    RTS
@free:
    STX     WV_HAND
    SEC
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the DuckTales 2 (USA) widescreen hack pack.

Usage: python -I tools/build.py <DuckTales 2 (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): src/wide.s assembled (ca65 + ld65, run through
WSL when not on the PATH) for $2000, the zone fantôme Zaxnes shows to instruction fetches only
from power-on (the code reads no data of its own), the extension's registers and RAM at
$3000-$3FFF (zone_data); the hooks as a 16 KiB bank and a CPU address each, checked by Zaxnes
before it applies them; the ROM keeping its size. UxROM (the game's own board), MMC3 and MMC5
(conversions).

The widescreen is in groups: "core" (Base: the settings, the sprites placed in 16 bits), "enemies"
(needing it: the objects' window, the list's strips past the margin, sleeping enemies, the distance
to Scrooge) and "edge spawns" (needing the enemies: the flyers made past the margin). The aids are
components of their own, applied with or without the widescreen: "smooth_scroll" (the gameplay
loop's frame: the camera reported, its code in the zone) and "invincible" (no code).
No BPS patch is made for this game.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x73C7FCF4
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
FIXED = 7
PACK_START = 0x2000             # the pack's code: the zone fantôme
PACK_SIZE = 0x1000              # its code half ($3000-$3FFF holds the extension)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    """A relative branch at `at` to `target`."""
    offset = target - (at + 2)
    assert -128 <= offset <= 127, hex(at)
    return bytes([opcode, offset & 0xFF])


BCC, BCS, BPL = 0x90, 0xB0, 0x10


def hooks(sym, m=lambda bank, address: address):
    """The patches: (group, bank, address, original bytes, new bytes) at the USA build's places
    (bank 7 is the fixed one); `m` gives a place's address in the build at hand, for the hooks'
    jumps and branches into the game."""
    out = []

    def put(group, bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((group, bank, address, original, new))

    def at(address, bank=FIXED):
        return m(bank, address)

    # The settings, at the frame's clear of the sprites; the sprites placed in 16 bits.
    put('core', FIXED, 0xD204, '86 89 a9 f0', jsr(sym['wide_clear']))
    put('core', FIXED, 0xD178, 'a5 07 05 09 d0 25',
        jsr(sym['wide_sprite']) + branch(BCS, at(0xD178) + 3, at(0xD1A3)))
    # The objects' window (the despawn test of the object loop).
    put('enemies', FIXED, 0xF264, '38 bd ae 04 e5 13 a8 bd be 04 e5 14 f0 29 c9 01 d0 04 c0 20 90 21',
        jsr(sym['wide_keep']) + branch(BCC, at(0xF264) + 3, at(0xF29B)) + jmp(at(0xF27A)))
    # The list's strips: moving right, left; a room's start.
    put('enemies', FIXED, 0xF395, '18 a5 17 69 00 85 0a a5 18 69 01 85 0b',
        jsr(sym['wide_strip_right']) + jmp(at(0xF3A2)))
    put('enemies', FIXED, 0xF3B7, '38 a5 17 e9 10 85 0a a5 18 e9 00 85 0b',
        jsr(sym['wide_strip_left']) + jmp(at(0xF3C4)))
    put('enemies', FIXED, 0xF3EF, '38 a5 17 e9 10 85 0a a5 18 e9 00 85 0b',
        jsr(sym['wide_room_left']) + jmp(at(0xF3FC)))
    put('enemies', FIXED, 0xF401, '18 a5 17 69 10 85 0a a5 18 69 01 85 0b',
        jsr(sym['wide_room_right']) + jmp(at(0xF40E)))
    # A list entry spawned; a slot asked for; the dispatch and the next slot (sleeping enemies).
    put('enemies', FIXED, 0xF4BC, 'a5 06 9d 1e 04', jsr(sym['wide_spawned']))
    put('enemies', FIXED, 0xF348, 'a9 00 20 3a f3', jsr(sym['wide_gate']))
    put('enemies', FIXED, 0xF29B, 'a9 05 20 91 d3', jsr(sym['wide_think']))
    put('enemies', FIXED, 0xF292, 'e6 b1 a5 b1 c9 10', jsr(sym['wide_next']))
    # The reserve (margin_reserve): the list's search of a live object (its turns at the object
    # loop's end, wide_next).
    put('enemies', FIXED, 0xF493, 'a4 07 b1 00', jsr(sym['wide_dup']))
    # An object's distance across to Scrooge (bank 6).
    put('enemies', 6, 0x8E98, '38 a5 0a e5 96 85 0a a5 0b e5 97 85 0b 10 08',
        jsr(sym['wide_distance']) + branch(BPL, at(0x8E98, 6) + 3, at(0x8EAF, 6))
        + jmp(at(0x8EA7, 6)))
    # The flyers made past the screen's edge (bank 6).
    put('edge', 6, 0x93F1, '18 a5 17 69 0c 85 0a a5 18 69 01 85 0b', jsr(sym['wide_edge_right_12']))
    put('edge', 6, 0x9401, '38 a5 17 e9 0c 85 0a a5 18 e9 00 85 0b', jsr(sym['wide_edge_left_12']))
    put('edge', 6, 0xAC9F, '18 a5 17 69 08 85 0a a5 18 69 01 85 0b', jsr(sym['wide_edge_right_8']))
    # The gameplay loop's frame: the camera reported (smooth scrolling, a component of its own).
    put('smooth', FIXED, 0xC250, '20 00 c0', jsr(sym['wide_smooth']))
    return out


# The game's routines src/wide.s calls, by its names (fixed bank), found in each build.
ROUTINES = {'SELECT_BANK': 0xD391, 'FREE_SLOT': 0xF33A, 'COLUMN': 0xF416, 'LIST_SCAN': 0xF430,
            'LOOP_SLOT': 0xF25D, 'LIST_NEXT': 0xF4C1,
            'FRAME': 0xC000}

# The builds: data CRC-32, region, pack name and file.
# The builds: data CRC-32, region, pack name and file, object slots (the earlier builds have 10).
BUILDS = {
    SOURCE_CRC: ('ntsc', 'DuckTales 2 (USA)', 'ducktales2-usa-widescreen.zxpk', 16),
    0x096D8364: ('pal', 'DuckTales 2 (Europe)', 'ducktales2-europe-widescreen.zxpk', 10),
    0x30C5E6CF: ('pal', 'DuckTales 2 (France)', 'ducktales2-france-widescreen.zxpk', 10),
    0x0D14285A: ('pal', 'DuckTales 2 (Germany)', 'ducktales2-germany-widescreen.zxpk', 10),
    0xEDDCC468: ('ntsc', 'DuckTales 2 (Japan)', 'ducktales2-japan-widescreen.zxpk', 10),
}


# The game's code the hack's code relies on, by group: (bank, address, length), checked by Zaxnes
# to be the reference ROM's bytes. Core: the metasprite routine around its test (the x and y it
# worked out, the skip, the OAM offset) and the bank switch up to its write (an MMC3
# conversion writes its register otherwise). Enemies: the routines the hack calls
# (a free slot, a list column, the list's scan) and the object loop around its hooks.
CHECKS = {
    'core': [(FIXED, 0xD14B, 0x2D), (FIXED, 0xD17E, 0x25), (FIXED, 0xD391, 0x07)],
    'enemies': [(FIXED, 0xF33A, 0x0E), (FIXED, 0xF416, 0x1A), (FIXED, 0xF430, 0x63), (FIXED, 0xF497, 0x25),
                (FIXED, 0xF221, 0x3C),
                (FIXED, 0xF25D, 0x07), (FIXED, 0xF27A, 0x18), (FIXED, 0xF2A0, 0x2E),
                (FIXED, 0xF350, 0x45), (6, 0x8E88, 0x10), (6, 0x8EA7, 0x0D)],
    'edge': [(6, 0x93BF, 0x2E), (6, 0x940E, 0x15), (6, 0xACAC, 0x10)],
}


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
    subprocess.run(tool('ca65') + ['-g'] + [flag for symbol in defines for flag in ('-D', symbol)]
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


# The hook of the option "Invincible": a component of its own, no code: the damage routine
# ($F211, $CF less 8) returns at once (the knockback stays; pits still kill).
INVINCIBLE = (FIXED, 0xF211, 'a5 d8', b'\x60')


def reference_rom():
    """The USA build's data, the reference of the places (beside this folder or in DT2_USA)."""
    path = os.environ.get('DT2_USA') or os.path.join(ROOT, 'DuckTales 2 (USA).nes')
    image = open(path, 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE]
    assert zlib.crc32(data) == SOURCE_CRC, f'{path}: not DuckTales 2 (USA)'
    return data


def pack(data, out, crc=SOURCE_CRC):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    sys.path.insert(0, os.path.join(ROOT, 'tools'))
    import hackpack
    import port
    region, name, _, slots = BUILDS[crc]
    if crc == SOURCE_CRC:
        def m(bank, address):
            return address
    else:
        usa = reference_rom()
        found = {}

        def m(bank, address):
            if (bank, address) not in found:
                found[(bank, address)] = port.find(usa, data, bank, address,
                                                   ram=port.ram10 if slots == 10 else
                                                   (lambda a: a))
            return found[(bank, address)]
    defines = [f'{routine}=${m(FIXED, address):04X}' for routine, address in ROUTINES.items()]
    if slots == 10:
        defines.append('SLOTS10')
    code, sym = assemble(defines)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    pk = hackpack.Pack(f'{name} widescreen', code[:used], region=region, mappers=(2, 4, 5))
    widescreen = pk.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'edge': widescreen.group('edge spawns', requires=['enemies'],
                                 label='Edge spawns at the widescreen edge',
                                 label_fr="Apparitions au bord de l'écran élargi"),
    }

    def original(bank, address, usa_bytes):
        """The build's bytes at the place, as long as the USA build's."""
        at = bank * BANK_SIZE + m(bank, address) - (0xC000 if bank == FIXED else 0x8000)
        return data[at:at + len(usa_bytes)]

    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(bank, m(bank, address), length)
    smooth = pk.component('smooth_scroll').group('smooth_scroll',
                                                 label='Smooth scrolling (from game RAM)',
                                                 label_fr='Défilement lissé (RAM du jeu)')
    aid = pk.component('invincible').group('invincible', label='Invincible', label_fr='Invincible')
    bank, address, usa_bytes, new = INVINCIBLE
    usa_bytes = bytes.fromhex(usa_bytes)
    aid.hook(bank, m(bank, address), original(bank, address, usa_bytes), new)
    for group, bank, address, usa_bytes, new in hooks(sym, m):
        target = smooth if group == 'smooth' else groups[group]
        target.hook(bank, m(bank, address), original(bank, address, usa_bytes), new)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pk.states(to_off=True, to_on=True)
    result = pk.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code), pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:header + PRG_SIZE])
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a DuckTales 2 build this hack knows'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], crc)
        return
    sys.exit(__doc__)


if __name__ == '__main__':
    main()
```

### C. `tools/port.py`

```python
"""Finds the places of the USA build's code in another build of DuckTales 2.

The other builds (Europe, France, Germany, Japan) have the same routines, their code moved by a
few bytes (the fixed bank's text and tables). A place is found by the bytes from it on: the
opcodes, the RAM operands (translated by the build's RAM layout) and the relative branches
exactly, the immediate operands and the absolute operands into the ROM ($8000 up) left out (they
move with the code; a loop's count follows the slots). Each place's match must be unique within
256 bytes of the USA one.

The builds before the USA one have 10 object slots, not 16: an object's 19 fields at $03FE + 10 k
(USA $03FE + 16 k), and the RAM after them ($052E on) 114 bytes lower. `ram10` translates.
"""


def ram10(address):
    """A USA RAM address in the 10-slot builds' layout."""
    if 0x03FE <= address < 0x052E:
        field, slot = divmod(address - 0x03FE, 16)
        return 0x03FE + 10 * field + slot
    if 0x052E <= address < 0x0600:
        return address - 0x72
    return address

OPS = {}
TABLE = """
00 imp|01 izx|05 zp|06 zp|08 imp|09 imm|0A acc|0D abs|0E abs|10 rel|11 izy|15 zpx|16 zpx|18 imp
19 aby|1D abx|1E abx|20 abs|21 izx|24 zp|25 zp|26 zp|28 imp|29 imm|2A acc|2C abs|2D abs|2E abs
30 rel|31 izy|35 zpx|36 zpx|38 imp|39 aby|3D abx|3E abx|40 imp|41 izx|45 zp|46 zp|48 imp|49 imm
4A acc|4C abs|4D abs|4E abs|50 rel|51 izy|55 zpx|56 zpx|58 imp|59 aby|5D abx|5E abx|60 imp|61 izx
65 zp|66 zp|68 imp|69 imm|6A acc|6C ind|6D abs|6E abs|70 rel|71 izy|75 zpx|76 zpx|78 imp|79 aby
7D abx|7E abx|81 izx|84 zp|85 zp|86 zp|88 imp|8A imp|8C abs|8D abs|8E abs|90 rel|91 izy|94 zpx
95 zpx|96 zpy|98 imp|99 aby|9A imp|9D abx|A0 imm|A1 izx|A2 imm|A4 zp|A5 zp|A6 zp|A8 imp|A9 imm
AA imp|AC abs|AD abs|AE abs|B0 rel|B1 izy|B4 zpx|B5 zpx|B6 zpy|B8 imp|B9 aby|BA imp|BC abx|BD abx
BE aby|C0 imm|C1 izx|C4 zp|C5 zp|C6 zp|C8 imp|C9 imm|CA imp|CC abs|CD abs|CE abs|D0 rel|D1 izy
D5 zpx|D6 zpx|D8 imp|D9 aby|DD abx|DE abx|E0 imm|E1 izx|E4 zp|E5 zp|E6 zp|E8 imp|E9 imm|EA imp
EC abs|ED abs|EE abs|F0 rel|F1 izy|F5 zpx|F6 zpx|F8 imp|F9 aby|FD abx|FE abx
"""
SIZE = {'imp': 1, 'acc': 1, 'imm': 2, 'zp': 2, 'zpx': 2, 'zpy': 2, 'izx': 2, 'izy': 2, 'rel': 2,
        'abs': 3, 'abx': 3, 'aby': 3, 'ind': 3}
for _line in TABLE.split('\n'):
    for _item in _line.split('|'):
        if _item.strip():
            _op, _mode = _item.split()
            OPS[int(_op, 16)] = _mode

BANK = 0x4000
FIXED = 7
WINDOW = 24


def base(bank):
    return 0xC000 if bank == FIXED else 0x8000


def pattern(data, bank, address, length=WINDOW, ram=lambda a: a):
    """The bytes from `address` on as (value, exact) pairs, instructions decoded, the RAM operands
    through `ram`."""
    start = bank * BANK + address - base(bank)
    out = []
    at = start
    while len(out) < length and at < (bank + 1) * BANK:
        op = data[at]
        mode = OPS.get(op)
        if mode is None:
            out.append((op, True))
            at += 1
            continue
        size = SIZE[mode]
        out.append((op, True))
        if size == 3:
            value = data[at + 1] | (data[at + 2] << 8)
            exact = value < 0x8000
            if exact:
                value = ram(value)
            out += [(value & 0xFF, exact), (value >> 8, exact)]
        elif size == 2:
            if mode == 'imm':
                out.append((data[at + 1], False))
            elif mode == 'rel':
                out.append((data[at + 1], True))
            else:
                out.append((ram(data[at + 1]), True))
        at += size
    return out[:length]


def find(reference, data, bank, address, length=WINDOW, reach=256, ram=lambda a: a):
    """The address in `data` of the code at `address` of bank `bank` in `reference`."""
    want = pattern(reference, bank, address, length, ram)
    first = bank * BANK
    hits = []
    for delta in range(-reach, reach + 1):
        at = first + address - base(bank) + delta
        if at < first or at + len(want) > first + BANK:
            continue
        if all(not exact or data[at + k] == value for k, (value, exact) in enumerate(want)):
            hits.append(address + delta)
    if len(hits) != 1:
        raise LookupError(f'bank {bank} ${address:04X}: {len(hits)} matches')
    return hits[0]
```
