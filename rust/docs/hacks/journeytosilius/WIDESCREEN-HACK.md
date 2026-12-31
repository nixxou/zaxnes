# Journey to Silius (USA): the widescreen hack

This document describes completely the modification of *Journey to Silius (USA)* that Zaxnes ships
as a built-in hack pack, the advanced mode of its widescreen. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

The background of the margins is not the hack's work: the emulator's Journey to Silius margin
decoder (`zax-nes/src/wide_decode/journeytosilius.rs`) reads the level's map in PRG-ROM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it widens the game on
its own, the simple mode. The hack does the objects: enemies, shots and spawns in the margins, the
game staying the original's on the original screen.

The study was made on the owner's disassembly of the ROM (`journeytosiliuswide/disasm`, with its
`HANDOFF.md` map of the game; rebuilt byte for byte by `tools/rebuild_disasm.py`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Journey to Silius (USA)*, MMC1 (SxROM), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM, NTSC |
| Source data (iNES header excluded) | CRC-32 `E2C4EDCE` |
| Pack | `journeytosilius-usa-widescreen.zxpk` (`tools/build.py <rom> --pack <out>`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`), format 2, Zaxnes' shared builder (`hackpack.py`): NTSC, MMC1; the ROM keeps its size, nothing moved |

Two more packs come from the same source: `journeytosilius-europe-widescreen.zxpk` for Journey to
Silius (Europe) (data CRC-32 `AB671224`, PAL; `-D EUROPE`): the USA's code and RAM, its fixed bank
laid out otherwise (the same routines 24 to 51 bytes on; its banks 4-5, the sound, and a few
hundred bytes of bank 6 differ), the places found by their bytes (`probes/find_places.py`, one
match each, `PLACES` in `tools/build.py`); `rafworld-japan-widescreen.zxpk` for Raf World (Japan)
(`9EFF96D2`): the USA's code at the USA's places, its banks 1 and 2 differing in data only (the
title and story, the sprites), the USA's pack built from its ROM.

The code (`src/wide.s`) is assembled for `$2000`: the zone fantôme, which Zaxnes shows to
instruction fetches only, from power-on, the extension unlocked; its registers and RAM are at
`$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's). The game's data reads at
`$2000`-`$3FFF` still reach the PPU, so the code reads no data of its own: no table, immediates
only. The widescreen is one group, "core" (Base); the aids "invincible" and "smooth_scroll" are
components of their own, applied while their option is on, with or without the widescreen. Checks
of the game's code the hack relies on go with them (section 3).

## 2. What the game does, and what changes

### 2.1 The level and the camera

A level is a grid of screens of 256 x 240 pixels (16 across and down at most): the screen map
(`$3A`) names each screen's 8 x 8 blocks of 32 pixels (`$D9`), each block four metatiles of 16
(`$3E`), each metatile four tiles (`$40`) and a sub-palette (`$42`), all in the PRG bank `$D8`.
Each screen has a nibble of ways out (`$54`): right, left, down, up (`$F` a transition); the camera
leaves a screen only through them, and scrolls across only on a screen's row, down or up only on a
screen's column (bank 6 `$8213`-`$8281`). The camera is `$30:$31` across and `$32:$33` down, in
sixteenths of a pixel, high byte first (`$30` the world's column of 16 pixels; `$32` the screen row
in its high nibble, the row of 16 pixels, 0-14, in its low one). The PPU shows two nametables side
by side: a ring of 512 x 240 pixels.

The decoder draws the margins from that map, the screens shown those the camera's screens reach
through their ways out (a screen counts as shown from 8 of its pixels on: scrolling down, the
camera stands up to 7 pixels into a screen); a row whose centre does not show what the map gives
(the title, the story, the weapon screen, a transition) is left to the nametables.

### 2.2 Objects

Jay's object is `$0500`; the shots and the enemies are two tables of 16 slots of 16 bytes,
`$0300` and `$0400` (Jay's shots slots 10-15 of `$0300`, `$A0`-`$F0`). The object at hand is copied
to `$10`-`$1F` (`$10:$11` x, `$12:$13` y, in sixteenths of a pixel, high byte first; `$16`/`$17` its
screen x and y; `$18` its type; `$19` its flags) while its routine runs, `$0168` its slot. The
object loop (`$C49E`) runs the shots then the enemies through `$C4DE` (by type, bank 6; bank 1 for
an object's start, `$19` bit 7).

An object's routine calls `$CD88` for its place on the screen: `$16`/`$17`, and `$0171` 0 on the
screen, `$7F` within 96 pixels past it across (64 down), `$FF` past that; `$CE18` then skips the
rest of the routine off the screen (the object waits, unseen) and removes it past the band. Its
sprites are drawn by `$E46C` (`$E47F` in bank 2: rows of sprites from its sprite set, x = `$16` +
offsets in 8 bits, a sprite whose x wraps not drawn).

The spawn lists (bank 2 `$9000`, every frame): when the camera crosses a column of 16 pixels going
across, the list of the screen of the column at the screen's edge (`$30` + 16 going right, `$30`
going left) makes the enemies whose entry names that column (an entry: the column, x, y, type and
facing), in the first free slot; they are made some 32 pixels past the edge, waiting unseen.

### 2.3 The changes

| Place | Was | Now |
|---|---|---|
| `$C117` (frame's wait) | `JSR $C8B2` | `wide_frame`: the margin (at most 248, a multiple of 8), the options, the enemies' and shots' margins, the spawn push, the overclock (64 lines, 255 with no_slowdown), then the wait |
| `$CD88` (an object's place) | the whole routine | `wide_position`: the same, the screen x also kept in 16 bits; an enemy's band moved out by its margin (in the margin, then waiting 95 / 96 pixels past it, removed past that); an object awake in a margin as on the screen, its `$16` held to the screen's edge (0 or 255) for the game's 8-bit tests |
| `$E47F` (its sprites) | the whole routine | `wide_draw`: each sprite's x in 16 bits from the object's (plus what its routine moved `$16` by since its place), drawn within the screen or, an object of the margins, within the margins (a sprite of a margin only before OAM's last 16 places, kept for the original screen and the gauges); its high byte and grey flag in a shadow of OAM; an enemy's sprite set kept for its sleep |
| `$C0E3` (the frame's sprites) | `JSR $C302` | `wide_oam_start`: the same, the shadow cleared (unless paused), then the reserve's turns while it holds an entry (`reserve_turns`, below) |
| `$C10D` (the frame's sprites done) | `JSR $C283` | `wide_oam_end`: the game's flicker (the order reversed every other frame) moving the shadow with the sprites, the rest hidden, the high bytes and flags to the extension (`$3100 + 4n`) |
| `$C4AE` (a shot's routine) | `JSR $C4DE` | `wide_dispatch_shot`: the object at hand is a shot, awake |
| `$C4BF` (an enemy's routine) | `JSR $C4DE` | `wide_dispatch`: an enemy in a margin with margin_freeze, its look known (its first frame there runs), sleeps: drawn with its last sprite set (grey with margin_freeze_tint), not run, until it reaches the original screen or a shot of Jay's touches it (it wakes for good) |
| `$E75E`, `$E7B6`, `$E8A2`, bank 6 `$AD55`, `$ADAF` | `JSR $E72A` | `wide_box_shot`: the collision test's x half in 16 bits against the shot of slot X (its place's x while its `$0306` is the one the place gave it) |
| `$E80B` | `JSR $E72A` | `wide_box_jay`: the same against Jay |
| `$E8DE` (Jay on an object) | `LDA $0171` | `wide_platform`: no platform awake in a margin |
| bank 2 `$9020`-`$902D` | the column at the screen's edge, `JMP $9052` | `wide_spawn`: the lists read at the wide picture's edge, `ceil(M / 16)` columns past the game's; the columns between caught up once each way (at a level's start, and as the camera goes); a column past the game's waits while its entries would leave no slot free for the game's own (with margin_reserve: no slot and no entry of the reserve) |
| bank 2 `$90C0` (a list entry's slot search) | the whole loop | `wide_free`: with margin_reserve, an entry of a column past the game's takes a slot only while two are free (the last kept for the game's own entries), one of the game's own column the last free slot; past that it goes to the reserve (`reserve_add`) |
| `$DDFD` (the tables cleared: a stage's start, a life's) | `JSR $CE32` | `wide_clear`: the reserve emptied too |
| `$C0FB` (smooth_scroll) | `JSR $C5C4` | `wide_smooth`: the camera reported (`$37F0`: x and y in pixels, their fractions, from `$30:$31`, `$32:$33`; 240 pixels a screen down) |
| `$EA36` (invincible) | `LDA $B0 / SEC / SBC $00` | `wide_hurt`: the life kept |
| bank 6 `$AD35`, `$A332` (invincible) | a boss's damage, touch | `wide_hurt_3`, `wide_lose_2`: the life kept |

With a margin of 0 every routine does what the code it replaces does: over the first 844 frames of
a scripted run (the first lag frame of the plain game, which the overclock removes) the game's RAM
is the plain game's, OAM included.

## 3. Checks

Core: the frame's wait `$C8B2`, the sprites' start `$C302`, an object's routine `$C4DE`, the
drawing's entry `$E46C`, the collision test's y half `$E738` (fixed bank); the spawn list of a
column `$9052` and the sprite sets' pointers `$8082`/`$8182` (bank 2); for the reserve, a slot's copies
in and out `$E356`/`$E407` and the tables' clearing `$CE32` (fixed bank), the slot's filling `$90CF`
(bank 2). Smooth scrolling: `$C5C4`.

## 4. Options

| Key | Bit | Default | What it does |
|---|---|---|---|
| `level_select` | 0 | off | testing aid (a component of its own: also without the widescreen): the game pauses on Select or Start; Select in the pause, seen at the pause's read of the buttons (`$C1E2`, Europe `$C1FA`, `JSR $C86E`, held `$0162` bit 5 against its last read), sets `$DB`, the game's "stage cleared" (`$C21F`): the next stage follows |
| `invincible` | 1 | off | testing aid: Jay takes no damage (enemies, bosses, spikes); the pits still kill (held there, Jay would fall for ever) |
| `no_slowdown` | 2 | on | the extension's overclock at 255 lines: no lag frames |
| `smooth_scroll` | 3 | off | the camera reported for Zaxnes' smooth scrolling (a component of its own: also without the widescreen). Checked 2026-12-26 (probe `SMOOTHLOG`, stage 1 walking right, 2400 frames): on the 522 frames the camera moved (margin 128 and 0) the camera reported across is the playfield's scroll the PPU drew, 0 pixels off, lag 0: the next picture's; y is reported at the same place (not measured by the probe, which reads x) |
| `margin_enemies` | 4 | on | the enemies (and their shots) live and show in the margins; off, the game's bounds |
| `margin_freeze` | 5 | off | an enemy in a margin sleeps until it reaches the original screen; off, it is awake there |
| `margin_freeze_tint` | 6 | off | the asleep enemies drawn in grey |
| `jay_attacks_4_3` | 7 | off | Jay's shots keep to the original screen, as in the game; off, they fly on into the margins and hit (and wake) the enemies there |
| `margin_reserve` | 9 | on | extra slots for the margins' enemies: 16 more in the extension's RAM (the reserve); off, a column of the lists past the screen's edge spawns only when a slot stays free for the game's own |

Not offered for this game, with the reason:

- `margin_edge_spawns`: no generator makes enemies at the screen's edge; every enemy comes from the column spawn lists (bank 2 `$9052`), which the hack already reads at the wide edge.
- `margin_freeze_slotless`: the reserve's entries already sleep in the margins without a game slot (section 7), handed to a free slot only on the original screen.

## 5. The extension's RAM

`$3200`-`$322E` the hack's variables (margins, options, the object at hand's 16-bit place, the
drawing's bounds, the spawn lists' last columns); `$3300 + n` / `$3400 + n` the shadow of the
sprites' high bytes and flags by OAM offset; `$3500 + slot` (enemies) and `$3600 + slot` (shots)
per slot: the sleeping look (sprite set, type), the woken mark, the 16-bit place and the `$16` it
gave. `$3230`-`$3239` the reserve's variables, `$3240 + n` its entries in use, `$3260`-`$326F` the
object at hand kept across its turns, `$3800 + 16 k + n` field k of entry n (0-15 the slot's 16
bytes, 16-21 its `$3500` bytes), `$3980` slot 15 kept while lent.

## 6. Verification (headless, Zaxnes' core)

- Margin 128 and 248, stage 1 played to its vertical shaft: enemies made at 256 + M + 30 (414 at 128,
  542 at 248) with the spawn lists read at the wide edge, 286 without (an earlier option, since part of margin_enemies); kept from -224 to 479 at 128; up to 24 grey
  sprites; no crash over 6000 frames with every option set (asleep, awake, no margin enemies).
- `jay_attacks_4_3` off: Jay's shots from -128 to 383 at margin 128 (0-255 on), enemies in the
  right margin hit (their flash) and woken.
- Smooth scrolling: at margin 128 the camera reported is the scroll the PPU draws on every frame
  (1454 frames, 1.4 px steps with their fractions).
- Stages 2-5 entered (the stage poked at the start): the decoder draws them; scrolling down (stage
  2's shaft) the margins show only the screens the shaft opens to.
- The other builds (Hackset dumps): Journey to Silius (Europe) [!] and Raf World (Japan) [!!] take
  their packs and play as the USA's (the same enemies and places over 3000 scripted frames, the
  margins drawn); five ROM hacks and translations of the USA build (font change, Spanish, Brazilian,
  Arabic, Journey to Silius Plus) take the USA pack by its signatures and play.

## 7. The reserve (margin_reserve)

The game's 16 enemy slots fill only in its busiest places; the lists read ahead for the margins take
slots sooner. With margin_reserve on, an entry that finds no slot left (a column past the game's:
fewer than two free, the last kept for the game's own entries; the game's own column: none) goes to
the reserve, 16 more enemies in the extension's RAM. Each frame, at the start of the frame's sprites
(not paused) and before the game's objects, each entry runs as the game's loop runs a slot
(`$C4B7`-`$C4D2`: copied in, `wide_dispatch` and the game's routine, its hit flash, copied out): in
a free slot, where it stays, the game's from then on, once it is on the original screen; or, none
free, in slot 15 lent, its own object kept aside and put back. The reserve is emptied on a jump of
the camera of 64 pixels or more (a stage's rebasing of the coordinates included) and when the game
clears its tables (`$DDFD`). Off, the rule above (a column waits while its entries would leave no
slot free) keeps the game's own entries their slot. With a margin of 0 or margin_enemies off nothing
of it runs.

Measured (stage 1, margin 248, scripted run right): the game's slots never all taken (15 at most,
4.39 alive on average, the same with the option on or off: the reserve is not needed there); a test
build of 8 slots (`-D FEW_SLOTS`) uses the reserve on 4788 of 6000 frames (up to 7 entries, 16
enemies at once), its entries drawn asleep in the margins and handed to free slots on the screen.
Option off and margin 0 against the previous pack: a few frames differ by a byte (the code's timing),
and once in the European build a frame runs late (the reserve's test, 7 cycles a frame) and the
scripted run drifts from there.

## 8. Limits

- Objects of a screen the room does not open to (beside a shaft) are still drawn in the margins,
  over the backdrop the decoder leaves there.
- Scrolling down or up the lists are the game's (its rows at the screen's edges): the enemies of
  the neighbouring screens shown in the margins come only when the camera goes across.
- No vertical margin.
- An enemy awake in a margin (margin_freeze off, or woken) sees its screen x held to the screen's
  edge in its own 8-bit tests (aim, approach windows): it acts as if at the edge.
- The one object that writes its sprites itself (bank 6 `$B011`, a beam drawn sprite by sprite) keeps
  the original screen: in a margin it shows at the screen's edge.

## Appendices

### A. `src/wide.s`

```asm
; Journey to Silius (USA): the widescreen hack (Zaxnes, advanced mode).
;
; A Zaxnes hack pack (tools/build.py): this code is assembled for $2000, the zone fantome, which
; Zaxnes shows to instruction fetches only, from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, so the code reads no data of its own (no tables: immediates
; only). The extension's registers and RAM are at $3000-$3FFF, which the zone holds for its own
; instructions. The game reaches the code through hooks in its own code (tools/build.py), each
; checked against the bytes it replaces.
;
; The background of the margins is Zaxnes' margin decoder's work (wide_decode/journeytosilius.rs);
; the hack does the objects:
;
;  * every object's screen place (the game's $CD88) is worked out in 16 bits; its sprites
;    (the game's $E47F, rewritten) get the high byte of their x and show within the margins;
;  * an enemy (table $0400) lives within the margins (margin_enemies): the game's band of 96
;    pixels where an object off the screen waits, and past which it is removed, moved out by the
;    margin; one in a margin sleeps there (margin_freeze), drawn as it last looked, in grey
;    (margin_freeze_tint), until it reaches the original screen or a shot of Jay's hits it;
;    awake (margin_freeze off) it runs with its screen x held to the screen's edge for its AI;
;  * the game's spawn lists are read at the wide picture's edge (with margin_enemies) instead of
;    the screen's, the columns between caught up, a column past the screen's edge taking slots
;    only when one stays free for the game's own (margin_reserve);
;  * Jay's shots ($0300 slots 10-15) keep to the original screen (jay_attacks_4_3) or fly on
;    into the margins; the enemies' shots live within the margins;
;  * the collision tests the game makes in 8 bits of screen x made in 16 bits;
;  * the aids: invincible, no slowdown (the extension's overclock), the camera reported for the
;    smooth scrolling (a component of its own).
;
; With a margin of 0 every routine does what the code it replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantome

WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS_HI = EXT + $01D    ; R: and 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; Options (WIDE_OPTIONS, bits 8-15 at WIDE_OPTIONS_HI).
OPT_INVINCIBLE  = $02           ; a testing aid: Jay takes no damage
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported (the aid smooth_scroll)
OPT_ENEMIES     = $10           ; the enemies live and show in the margins
OPT_FREEZE      = $20           ; the enemies asleep in the margins until they reach the screen
OPT_TINT        = $40           ; the asleep enemies drawn in grey
OPT_ATTACKS_4_3 = $80           ; Jay's shots kept to the original screen, as in the game
OPT_RESERVE     = $02           ; extra slots for the margins' enemies (the reserve)

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255
WIDE_LAYOUT_SET = $02           ; sprites free of the extents
MARGIN_OAM_END  = $C0           ; the sprites of the margins go before this OAM offset

; Variables in the extension's RAM (EXT + $200 on).
WV_M            = EXT + $200    ; margin of this frame
WV_ME           = EXT + $201    ; the enemies' margin (0 with margin_enemies off)
WV_MA           = EXT + $202    ; the margin Jay's shots live in (0 with jay_attacks_4_3 on)
WV_KE           = EXT + $203    ; the spawn lists' push, columns of 16 pixels
WV_OPTS         = EXT + $204    ; the options of this frame
WV_OPTS_HI      = EXT + $205
WV_KIND         = EXT + $206    ; the object at hand: 0 Jay (or none), 1 an enemy, 2 a shot
WV_AWAKE        = EXT + $207    ; non-zero: the object at hand runs in a margin
WV_VALID        = EXT + $208    ; non-zero: the object at hand's place was worked out (WV_R)
WV_RL           = EXT + $209    ; its 16-bit screen x (signed)
WV_RH           = EXT + $20A
WV_SET          = EXT + $20B    ; the screen x ($16) the place gave it (held to an edge awake)
WV_DM           = EXT + $20C    ; the margin its sprites show in (0: the original screen)
WV_TINTF        = EXT + $20D    ; the flags of the sprites drawn now (bit 0 grey)
WV_MC           = EXT + $20E    ; the margin the object at hand lives in
WV_INMARGIN     = EXT + $20F    ; non-zero: it is awake in a margin (no platform for Jay)
WV_T0           = EXT + $210    ; scratch
WV_T1           = EXT + $211
WV_T2           = EXT + $212
WV_T3           = EXT + $213
WV_DL           = EXT + $214
WV_DH           = EXT + $215
WV_PL           = EXT + $216    ; wide_px: an object's 16-bit screen x
WV_PH           = EXT + $217
WV_BL           = EXT + $218    ; the drawing: the base x, the sprite's, the bounds
WV_BH           = EXT + $219
WV_CL           = EXT + $21A
WV_CH           = EXT + $21B
WV_LOL          = EXT + $21C
WV_LOH          = EXT + $21D
WV_HIL          = EXT + $21E
WV_HIH          = EXT + $21F
WV_STEP         = EXT + $220
WV_SX           = EXT + $221    ; X kept across the place
WV_LASTR        = EXT + $222    ; the spawn lists: the last column read going right, left
WV_LASTL        = EXT + $223
WV_CAMR         = EXT + $224    ; the camera's column at the last read
WV_C0           = EXT + $225    ; the game's column, the wide one, the column at hand
WV_C1           = EXT + $226
WV_CC           = EXT + $227
WV_N            = EXT + $228    ; entries of the column, free slots
WV_F            = EXT + $229
WV_OL           = EXT + $22A    ; the other object of a collision test: its 16-bit x
WV_OH           = EXT + $22B
WV_SL           = EXT + $22C    ; the object at hand's
WV_SH8          = EXT + $22D
WV_YS           = EXT + $22E    ; the sleeping enemy's screen y
WV_SELECT       = EXT + $22F    ; level select: Select as held at the last pause test
WV_MREAD        = EXT + $230    ; non-zero: the spawn list read is a column past the game's
WV_FS           = EXT + $231    ; the first free slot (offset)
WV_RSANY        = EXT + $232    ; non-zero: the reserve holds an entry
WV_RSCX         = EXT + $233    ; the camera at the reserve's last look (emptied on a jump)
WV_RSCY         = EXT + $234
WV_RN           = EXT + $235    ; the reserve's entry at hand
WV_RT0          = EXT + $236    ; scratch
WV_RSLOT        = EXT + $237    ; the slot it runs in (offset)
WV_S168         = EXT + $238    ; the game's $0168, $0169 kept across the reserve's turns
WV_S169         = EXT + $239
RS_USED         = EXT + $240    ; the reserve: 16 entries, non-zero in use
WV_ZP           = EXT + $260    ; the object at hand ($10-$1F) kept across the reserve's turns
RS_F            = EXT + $800    ; + 16 k + n: field k of entry n (0-15 the $0400 slot, 16-21 WV_DEF4-WV_S4)
KEEP            = EXT + $980    ; slot 15 ($04F0, 16 bytes, then $35F0, 6) while lent
WV_SH           = EXT + $300    ; + OAM offset: the sprite's x high byte (the shadow of
WV_SF           = EXT + $400    ; WIDE_SPRHI, moved with the game's flicker) and its flags
WV_DEF4         = EXT + $500    ; + slot offset of table $0400: its last look (sprite set)
WV_DRAWN4       = EXT + $501    ; its type + 1 when that look was recorded
WV_WOKE4        = EXT + $502    ; its type + 1 when a shot woke it
WV_L4           = EXT + $503    ; its 16-bit screen x, and the $16 it was given
WV_H4           = EXT + $504
WV_S4           = EXT + $505
WV_L3           = EXT + $600    ; + slot offset of table $0300: the same for the shots
WV_H3           = EXT + $601
WV_S3           = EXT + $602

; The game.
OBJ_XH          = $10           ; the object at hand: x, sixteenths of a pixel, high byte first
OBJ_XL          = $11
OBJ_YH          = $12
OBJ_YL          = $13
SCREEN_X        = $16
SCREEN_Y        = $17
OBJ_TYPE        = $18
OBJ_FLAGS       = $19           ; bit 1 facing left, bit 4 hit flash, bit 5 off the screen,
                                ; bit 7 its start to run
OBJ_TIMER       = $1E
CAM_XH          = $30           ; the camera, the same
CAM_XL          = $31
CAM_YH          = $32           ; screen row in the high nibble, row of 16 pixels in the low
CAM_YL          = $33
CAM_DX          = $34           ; its move across this frame
OFFSCREEN       = $0171         ; 0 on the screen, $7F waiting near it, $FF to remove
SLOT            = $0168         ; the slot at hand (offset in its table)
SPRITE_NEXT     = $0166         ; the next sprite's offset in OAM
FLICKER_FIRST   = $016B
FRAME_COUNT     = $0167
PAUSED          = $F8
LIFE            = $B0
LISTS           = $46           ; the spawn lists' pointers, per screen
OAM             = $0200

; The fixed bank's routines the code calls: Journey to Silius (Europe) (-D EUROPE) has the USA's
; code and RAM, its fixed bank laid out otherwise (the same routines 24 to 51 bytes on); Raf World
; (Japan) has the USA's code at the USA's places.
.ifdef EUROPE
FRAME_WAIT      = $C8CA
OAM_START       = $C31A
DISPATCH        = $C4F6
DRAW            = $E49F
BOX_Y           = $E76B
FRAME_HUD       = $C5DC
PADS_PRESSED    = $C886
COPY_IN         = $E389
COPY_OUT        = $E43A
CLEAR_TABLES    = $CE65
.else
FRAME_WAIT      = $C8B2         ; the frame's wait
OAM_START       = $C302         ; the frame's sprites start (and the pause)
DISPATCH        = $C4DE         ; an object's routine, by its type
DRAW            = $E46C         ; an object's sprites, A its sprite set
BOX_Y           = $E738         ; the collision test's y half
FRAME_HUD       = $C5C4         ; a routine of the frame, after the camera moved
PADS_PRESSED    = $C86E         ; the buttons pressed this frame (the pause's test)
COPY_IN         = $E356         ; an enemy's slot X copied to $10-$1F (Y kept at $0169)
COPY_OUT        = $E407         ; and back
CLEAR_TABLES    = $CE32         ; the object tables cleared (a stage's start, a life's)
.endif
SPAWN_INTO      = $90CF         ; bank 2: a list entry (at ($0D),Y) into the free slot X
SPAWN_COLUMN    = $9052         ; bank 2: the spawn list of column $00 (row $02)
SPRITE_SETS     = $8082         ; bank 2: the sprite sets' pointers (and $8182 past $7F)
SPRITE_SETS_HI  = $8182

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The frame's wait ($C117, in place of JSR $C8B2): the extension's settings for the next frame.
wide_frame:
    LDA     WIDE_OPTIONS
    STA     WV_OPTS
    LDA     WIDE_OPTIONS_HI
    STA     WV_OPTS_HI
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    AND     #$F8
    STA     WV_M
    STA     WIDE_REQ
    STA     WV_ME
    STA     WV_MA
    LDA     WV_OPTS
    AND     #OPT_ENEMIES
    BNE     @enemies
    STA     WV_ME
@enemies:
    LDA     WV_OPTS
    AND     #OPT_ATTACKS_4_3
    BEQ     @attacks
    LDA     #$00
    STA     WV_MA
@attacks:
    LDA     WV_ME                       ; the spawn push: ceil(M / 16) columns
    CLC
    ADC     #$0F
    ROR
    LSR
    LSR
    LSR
    STA     WV_KE
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    STA     WV_KIND                     ; Jay's turn comes first
    STA     WV_VALID
    LDA     #WIDE_LAYOUT_SET
    STA     WIDE_LAYOUT
    LDA     WV_OPTS
    AND     #OPT_NO_SLOWDOWN
    BEQ     @normal
    LDA     #NO_SLOWDOWN_LINES
    BNE     @overclock
@normal:
    LDA     #OVERCLOCK_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    JMP     FRAME_WAIT

; ---------------------------------------------------------------------------- ;
; The object loop's call of an enemy's routine ($C4BF, in place of JSR $C4DE; X its slot): one in a
; margin with margin_freeze sleeps (drawn, not run) once its look is known, unless a shot of Jay's
; woke it; awake, it runs in the margin.
wide_dispatch:
    LDA     #$01
    STA     WV_KIND
    LDA     #$00
    STA     WV_VALID
    STA     WV_AWAKE
    STA     WV_TINTF
    STA     WV_INMARGIN
    LDA     WV_ME
    BEQ     @run
    LDA     OBJ_FLAGS                   ; its start runs as the game has it
    BMI     @run
    JSR     wide_px
    LDA     WV_PH
    BEQ     @run                        ; on the original screen
    BMI     @left
    CMP     #$01
    BNE     @run
    LDA     WV_PL
    CMP     WV_ME
    BCS     @run                        ; past the margin: the game's own waiting
    BCC     @margin
@left:
    CMP     #$FF
    BNE     @run
    LDA     WV_PL
    EOR     #$FF
    CMP     WV_ME
    BCS     @run
@margin:
    LDA     WV_OPTS
    AND     #OPT_FREEZE
    BEQ     @awake
    LDA     OBJ_TYPE
    CLC
    ADC     #$01
    CMP     WV_WOKE4,X
    BEQ     @awake
    CMP     WV_DRAWN4,X
    BNE     @awake                      ; its look not known yet: it runs a frame
    JSR     wide_py
    BNE     @hidden                     ; above or below the screen: not drawn
    JSR     wide_shot_hits
    BCC     @sleep
    LDA     OBJ_TYPE
    CLC
    ADC     #$01
    STA     WV_WOKE4,X
@awake:
    LDA     #$01
    STA     WV_AWAKE
@run:
    JMP     DISPATCH
@sleep:
    LDA     WV_PL                       ; its place, then its last look
    STA     SCREEN_X
    STA     WV_SET
    STA     WV_RL
    LDA     WV_PH
    STA     WV_RH
    LDA     WV_YS
    STA     SCREEN_Y
    LDA     WV_M
    STA     WV_DM
    LDA     #$01
    STA     WV_VALID
    LDA     WV_OPTS
    AND     #OPT_TINT
    BEQ     @tint
    LDA     #$01
@tint:
    STA     WV_TINTF
    LDA     #$7F
    STA     OFFSCREEN
    LDA     WV_DEF4,X
    JSR     DRAW
    LDA     #$00
    STA     WV_TINTF
    STA     WV_VALID
@hidden:
    RTS

; The object loop's call of a shot's routine ($C4AE, in place of JSR $C4DE).
wide_dispatch_shot:
    LDA     #$02
    STA     WV_KIND
    LDA     #$01
    STA     WV_AWAKE
    LDA     #$00
    STA     WV_VALID
    STA     WV_TINTF
    STA     WV_INMARGIN
    JMP     DISPATCH

; WV_PH:WV_PL = the 16-bit screen x of the object at hand ($10/$11 less the camera, pixels).
wide_px:
    LDA     OBJ_XL
    SEC
    SBC     CAM_XL
    STA     WV_PL
    LDA     OBJ_XH
    SBC     CAM_XH
    LSR
    ROR     WV_PL
    LSR
    ROR     WV_PL
    LSR
    ROR     WV_PL
    LSR
    ROR     WV_PL
    CMP     #$08
    BCC     @positive
    ORA     #$F0
@positive:
    STA     WV_PH
    RTS

; WV_YS = the screen y of the object at hand, as the game works it out; Z set when on the screen.
wide_py:
    LDA     OBJ_YL
    SEC
    SBC     CAM_YL
    STA     WV_YS
    LDA     OBJ_YH
    SBC     CAM_YH
    LSR
    ROR     WV_YS
    LSR
    ROR     WV_YS
    LSR
    ROR     WV_YS
    LSR
    ROR     WV_YS
    CMP     #$00
    RTS

; Whether a shot of Jay's (slots $A0-$F0 of table $0300) in the margins touches the sleeping enemy
; at WV_PH:WV_PL, WV_YS (12 pixels each way): carry set when one does. X kept.
wide_shot_hits:
    LDA     WV_MA
    BEQ     @none
    STX     WV_SX
    LDX     #$A0
@shot:
    LDA     $0309,X
    BEQ     @next
    JSR     wide_other_shot             ; its 16-bit x
    LDA     WV_OL
    SEC
    SBC     WV_PL
    STA     WV_T0
    LDA     WV_OH
    SBC     WV_PH
    BPL     @right
    EOR     #$FF                        ; |dx| = -(dx), here dx < 0
    STA     WV_T1
    LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
    STA     WV_T0
    LDA     WV_T1
    ADC     #$00
@right:
    BNE     @next
    LDA     WV_T0
    CMP     #12
    BCS     @next
    LDA     $0307,X
    SEC
    SBC     WV_YS
    BCS     @below
    EOR     #$FF
    ADC     #$01
@below:
    CMP     #12
    BCC     @hit
@next:
    TXA
    CLC
    ADC     #$10
    TAX
    BNE     @shot
    LDX     WV_SX
@none:
    CLC
    RTS
@hit:
    LDX     WV_SX
    SEC
    RTS

; WV_OH:WV_OL = the 16-bit screen x of the shot of slot X ($0300 table): the one its place gave it
; while its $0306 is still what the place set, else $0306 on the original screen.
wide_other_shot:
    LDA     $0306,X
    STA     WV_OL
    LDA     #$00
    STA     WV_OH
    LDA     WV_S3,X
    CMP     $0306,X
    BNE     @plain
    LDA     WV_L3,X
    STA     WV_OL
    LDA     WV_H3,X
    STA     WV_OH
@plain:
    RTS

; ---------------------------------------------------------------------------- ;
; An object's place on the screen ($CD88, the whole routine, X and Y kept): $16/$17 its screen x and
; y, $0171 0 on the screen, $7F waiting near it (and $19 bit 5), $FF to remove. The game's band of
; 96 pixels (64 down) past the screen's edges; an object of the margins (an enemy, a shot) has the
; band moved out by its margin, and shows in the margin: awake (WV_AWAKE) as on the screen with its
; $16 held to the screen's edge, else waiting.
wide_position:
    STX     WV_SX
    LDA     #$00
    STA     OFFSCREEN
    STA     WV_INMARGIN
    LDA     OBJ_FLAGS
    AND     #$DF
    STA     OBJ_FLAGS
    LDA     OBJ_XL                      ; the game's own computation
    SEC
    SBC     CAM_XL
    STA     SCREEN_X
    LDA     OBJ_XH
    SBC     CAM_XH
    LSR
    ROR     SCREEN_X
    LSR
    ROR     SCREEN_X
    LSR
    ROR     SCREEN_X
    LSR
    ROR     SCREEN_X
    STA     WV_T0                       ; the high nibble: 0 on the screen
    CMP     #$08
    BCC     @positive
    ORA     #$F0
@positive:
    STA     WV_RH
    LDA     SCREEN_X
    STA     WV_RL
    STA     WV_SET
    LDA     #$01
    STA     WV_VALID
    JSR     wide_margin_of              ; WV_MC, WV_DM
    LDA     WV_MC
    BNE     @wide
    LDA     WV_T0                       ; the game's bounds
    BEQ     @y
    CMP     #$01
    BEQ     @right
    CMP     #$0F
    BNE     @far
    LDA     SCREEN_X
    CMP     #$A0
    BCC     @far
    BCS     @near
@right:
    LDA     SCREEN_X
    CMP     #$5F
    BCS     @far
@near:
    LDA     #$7F
    STA     OFFSCREEN
    LDA     OBJ_FLAGS
    ORA     #$20
    STA     OBJ_FLAGS
@y:
    LDA     OBJ_YL
    SEC
    SBC     CAM_YL
    STA     SCREEN_Y
    LDA     OBJ_YH
    SBC     CAM_YH
    LSR
    ROR     SCREEN_Y
    LSR
    ROR     SCREEN_Y
    LSR
    ROR     SCREEN_Y
    LSR
    ROR     SCREEN_Y
    CMP     #$00
    BEQ     @done
    CMP     #$01
    BEQ     @down
    CMP     #$0F
    BNE     @far
    LDA     SCREEN_Y
    CMP     #$C0
    BCC     @far
    BCS     @near_y
@down:
    LDA     SCREEN_Y
    CMP     #$3F
    BCS     @far
@near_y:
    LDA     #$7F
    STA     OFFSCREEN
    LDA     OBJ_FLAGS
    ORA     #$20
    STA     OBJ_FLAGS
    JMP     @done
@far:
    LDA     #$FF
    STA     OFFSCREEN
    LDA     OBJ_FLAGS
    ORA     #$20
    STA     OBJ_FLAGS
@done:
    JMP     wide_keep_place

; The bounds moved out by the margin WV_MC (1-248): d the distance past the screen's edge (px - 256
; on the right, -1 - px on the left), in the margin below WV_MC, waiting below WV_MC + 95 (96 on the
; left, as the game's), removed past.
@wide:
    LDA     WV_RH
    BEQ     @y
    BMI     @left
    SEC
    SBC     #$01
    STA     WV_DH
    LDA     WV_RL
    STA     WV_DL
    LDA     #$5F
    BNE     @bands
@left:
    EOR     #$FF
    STA     WV_DH
    LDA     WV_RL
    EOR     #$FF
    STA     WV_DL
    LDA     #$60
@bands:
    STA     WV_T1
    LDA     WV_DH
    BNE     @past_margin
    LDA     WV_DL
    CMP     WV_MC
    BCC     @in_margin
@past_margin:
    LDA     WV_MC
    CLC
    ADC     WV_T1
    STA     WV_T2
    LDA     #$00
    ADC     #$00
    STA     WV_T3
    LDA     WV_DL
    CMP     WV_T2
    LDA     WV_DH
    SBC     WV_T3
    BCC     @near_far
    JMP     @far
@near_far:
    JMP     @near
@in_margin:
    LDA     WV_AWAKE
    BEQ     @near_far
    LDA     #$01
    STA     WV_INMARGIN
    LDA     WV_RH                       ; held to the screen's edge for the game's 8-bit tests
    BMI     @hold_left
    LDA     #$FF
    BNE     @hold
@hold_left:
    LDA     #$00
@hold:
    STA     SCREEN_X
    STA     WV_SET
    JMP     @y

; The place kept for the collisions and the sprites: the object's 16-bit x and the $16 it got, in
; its table's row (enemies, shots).
wide_keep_place:
    LDX     SLOT
    LDA     WV_KIND
    CMP     #$01
    BEQ     @enemy
    CMP     #$02
    BNE     @out
    LDA     WV_RL
    STA     WV_L3,X
    LDA     WV_RH
    STA     WV_H3,X
    LDA     WV_SET
    STA     WV_S3,X
    JMP     @out
@enemy:
    LDA     WV_RL
    STA     WV_L4,X
    LDA     WV_RH
    STA     WV_H4,X
    LDA     WV_SET
    STA     WV_S4,X
@out:
    LDX     WV_SX
    RTS

; WV_MC = the margin the object at hand lives in: an enemy WV_ME, Jay's shots WV_MA, the
; enemies' WV_ME, Jay 0; WV_DM = the margin its sprites show in (WV_M when it lives in one).
wide_margin_of:
    LDA     WV_KIND
    BEQ     @none
    CMP     #$01
    BEQ     @enemy
    LDA     SLOT
    CMP     #$A0
    BCC     @enemy
    LDA     WV_MA
    JMP     @set
@enemy:
    LDA     WV_ME
    JMP     @set
@none:
    LDA     #$00
@set:
    STA     WV_MC
    BEQ     @dm
    LDA     WV_M
@dm:
    STA     WV_DM
    RTS

; ---------------------------------------------------------------------------- ;
; An object's sprites ($E47F, the whole routine, in bank 2; $00 its sprite set): each sprite's x
; worked out in 16 bits from the object's (the place's, plus what its routine moved $16 by since),
; drawn when within the screen or, for an object of the margins, within the margins, its high byte
; and flags in the shadow. The look of an enemy is kept for its sleep.
wide_draw:
    LDA     WV_VALID
    BEQ     @plain
    LDA     WV_KIND
    CMP     #$01
    BNE     @base
    LDX     SLOT
    LDA     $00
    STA     WV_DEF4,X
    LDA     OBJ_TYPE
    CLC
    ADC     #$01
    STA     WV_DRAWN4,X
@base:
    LDA     SCREEN_X                    ; base = R + ($16 - set), the difference signed
    SEC
    SBC     WV_SET
    STA     WV_T0
    LDA     #$00
    BIT     WV_T0
    BPL     @plus
    LDA     #$FF
@plus:
    STA     WV_T1
    LDA     WV_T0
    CLC
    ADC     WV_RL
    STA     WV_BL
    LDA     WV_T1
    ADC     WV_RH
    STA     WV_BH
    LDA     WV_DM
    JMP     @bounds
@plain:
    LDA     SCREEN_X
    STA     WV_BL
    LDA     #$00
    STA     WV_BH
@bounds:
    STA     WV_T0                       ; LO = 0 or -(DM + 7), HI = 255 + DM
    CLC
    ADC     #$FF
    STA     WV_HIL
    LDA     #$00
    ADC     #$00
    STA     WV_HIH
    LDA     WV_T0
    BEQ     @screen
    CLC
    ADC     #$07
    EOR     #$FF
    CLC
    ADC     #$01
    STA     WV_LOL
    LDA     #$FF
    STA     WV_LOH
    BNE     @set
@screen:
    STA     WV_LOL
    STA     WV_LOH
@set:
    LDA     $00                         ; the sprite set's pointer
    ASL
    TAY
    BCS     @high_sets
    LDA     SPRITE_SETS,Y
    STA     $00
    LDA     SPRITE_SETS + 1,Y
    JMP     @pointer
@high_sets:
    LDA     SPRITE_SETS_HI,Y
    STA     $00
    LDA     SPRITE_SETS_HI + 1,Y
@pointer:
    STA     $01
    LDX     SPRITE_NEXT
    LDY     #$00
    LDA     ($00),Y
    STA     $0F                         ; rows
    INY
@row:
    LDA     ($00),Y                     ; the row: sprites, x offset, y offset, attributes
    STA     $02
    INY
    LDA     ($00),Y
    STA     $04
    INY
    LDA     ($00),Y
    CLC
    ADC     SCREEN_Y
    STA     $03
    INY
    LDA     ($00),Y
    STA     $05
    INY
    LDA     OBJ_FLAGS                   ; the hit flash
    AND     #$10
    BEQ     @colour
    LDA     OBJ_TIMER
    AND     #$02
    BNE     @colour
    LDA     $05
    AND     #$F0
    ORA     #$02
    STA     $05
@colour:
    LDA     #$08
    STA     WV_STEP
    LDA     OBJ_FLAGS                   ; facing left: mirrored
    AND     #$02
    BEQ     @facing
    LDA     $04
    CLC
    ADC     #$08
    EOR     #$FF
    CLC
    ADC     #$01
    STA     $04
    LDA     $05
    EOR     #$40
    STA     $05
    LDA     #$F8
    STA     WV_STEP
@facing:
    LDA     #$00                        ; C = B + the offset, signed
    BIT     $04
    BPL     @offset
    LDA     #$FF
@offset:
    STA     WV_T1
    LDA     $04
    CLC
    ADC     WV_BL
    STA     WV_CL
    LDA     WV_T1
    ADC     WV_BH
    STA     WV_CH
@sprite:
    LDA     WV_CL                       ; C >= LO
    CMP     WV_LOL
    LDA     WV_CH
    SBC     WV_LOH
    BVC     @lo
    EOR     #$80
@lo:
    BMI     @skip
    LDA     WV_HIL                      ; HI >= C
    CMP     WV_CL
    LDA     WV_HIH
    SBC     WV_CH
    BVC     @hi
    EOR     #$80
@hi:
    BMI     @skip
    LDA     WV_CH                       ; a sprite of a margin leaves OAM's last 16 places to
    BEQ     @store                      ; the original screen's (and the gauges drawn last)
    CPX     #MARGIN_OAM_END
    BCS     @skip
@store:
    LDA     $03
    STA     OAM,X
    LDA     ($00),Y
    STA     OAM + 1,X
    LDA     $05
    STA     OAM + 2,X
    LDA     WV_CL
    STA     OAM + 3,X
    LDA     WV_CH
    STA     WV_SH,X
    LDA     WV_TINTF
    STA     WV_SF,X
    TXA
    CLC
    ADC     #$04
    TAX
@skip:
    INY
    LDA     WV_STEP                     ; the next sprite of the row, 8 pixels on
    BMI     @back
    CLC
    ADC     WV_CL
    STA     WV_CL
    LDA     WV_CH
    ADC     #$00
    STA     WV_CH
    JMP     @stepped
@back:
    CLC
    ADC     WV_CL
    STA     WV_CL
    LDA     WV_CH
    ADC     #$FF
    STA     WV_CH
@stepped:
    DEC     $02
    BNE     @sprite
    DEC     $0F
    BEQ     @full
    JMP     @row
@full:
    STX     SPRITE_NEXT
    LDA     WV_CL                       ; as the game leaves them
    STA     $04
    LDA     WV_STEP
    STA     $06
    RTS

; ---------------------------------------------------------------------------- ;
; The frame's sprites ($C0E3, in place of JSR $C302): the game's start, then the shadow cleared
; (while the game runs: paused, OAM stays as it was).
wide_oam_start:
    JSR     OAM_START
    LDA     PAUSED
    BNE     @kept
    LDA     #$00
    TAX
@clear:
    STA     WV_SH,X
    STA     WV_SF,X
    INX
    INX
    INX
    INX
    BNE     @clear
    LDA     WV_RSANY                    ; the reserve's turns (nothing while it is empty)
    BEQ     @kept
    JMP     reserve_turns
@kept:
    RTS

; The frame's sprites done ($C10D, in place of JSR $C283, the whole routine): the game's flicker
; (the order of the sprites reversed every other frame) moving the shadow with them, the rest of OAM
; hidden, then every sprite's high byte and flags to the extension.
wide_oam_end:
    LDA     PAUSED
    BNE     @paused
    LDA     FRAME_COUNT
    AND     #$01
    BEQ     @fill
    JSR     wide_flicker
@fill:
    LDA     #$F8
    LDY     SPRITE_NEXT
    BEQ     @copy
@hide:
    STA     OAM,Y
    INY
    INY
    INY
    INY
    BNE     @hide
    BEQ     @copy
@paused:
    JSR     wide_flicker
@copy:
    LDX     #$00
@sprite:
    LDA     WV_SH,X
    STA     WIDE_SPRHI,X
    LDA     WV_SF,X
    STA     WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    BNE     @sprite
    RTS

; The game's flicker ($C2A2): sprites $016B to $0166 - 4 in reverse order.
wide_flicker:
    LDY     FLICKER_FIRST
    CPY     SPRITE_NEXT
    BEQ     @done
    LDA     SPRITE_NEXT
    SEC
    SBC     #$04
    TAX
@swap:
    LDA     OAM,X
    PHA
    LDA     OAM,Y
    STA     OAM,X
    PLA
    STA     OAM,Y
    LDA     OAM + 1,X
    PHA
    LDA     OAM + 1,Y
    STA     OAM + 1,X
    PLA
    STA     OAM + 1,Y
    LDA     OAM + 2,X
    PHA
    LDA     OAM + 2,Y
    STA     OAM + 2,X
    PLA
    STA     OAM + 2,Y
    LDA     OAM + 3,X
    PHA
    LDA     OAM + 3,Y
    STA     OAM + 3,X
    PLA
    STA     OAM + 3,Y
    LDA     WV_SH,X
    PHA
    LDA     WV_SH,Y
    STA     WV_SH,X
    PLA
    STA     WV_SH,Y
    LDA     WV_SF,X
    PHA
    LDA     WV_SF,Y
    STA     WV_SF,X
    PLA
    STA     WV_SF,Y
    TXA
    SEC
    SBC     #$04
    TAX
    TYA
    CLC
    ADC     #$04
    TAY
    STA     $00
    CPX     $00
    BCS     @swap
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; The collision tests in 16 bits of screen x, in place of JSR $E72A (A the other's $16, $00/$01
; the half sizes, $02 its y): the x half on the 16-bit places, the game's y half.

; The other is the shot of slot X ($E75E, $E7B6, $E8A2, bank 6 $AD55, $ADAF).
wide_box_shot:
    JSR     wide_other_shot
    JMP     wide_box

; The other is Jay ($E80B): on the original screen.
wide_box_jay:
    STA     WV_OL
    LDA     #$00
    STA     WV_OH
wide_box:
    LDA     SCREEN_X                    ; the object at hand: its place, as wide_draw's base
    STA     WV_SL
    LDA     #$00
    STA     WV_SH8
    LDA     WV_VALID
    BEQ     @self
    LDA     SCREEN_X
    SEC
    SBC     WV_SET
    STA     WV_T0
    LDA     #$00
    BIT     WV_T0
    BPL     @plus
    LDA     #$FF
@plus:
    STA     WV_T1
    LDA     WV_T0
    CLC
    ADC     WV_RL
    STA     WV_SL
    LDA     WV_T1
    ADC     WV_RH
    STA     WV_SH8
@self:
    LDA     WV_OL                       ; d = other - self, |d|
    SEC
    SBC     WV_SL
    STA     WV_T0
    LDA     WV_OH
    SBC     WV_SH8
    BPL     @positive
    STA     WV_T1
    LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
    STA     WV_T0
    LDA     WV_T1
    EOR     #$FF
    ADC     #$00
@positive:
    BNE     @apart
    LDA     WV_T0
    CMP     $00
    BCS     @apart2
    JMP     BOX_Y
@apart:
    SEC
@apart2:
    RTS

; Jay standing on an object ($E8DE, in place of LDA $0171): none of an object awake in a margin.
wide_platform:
    LDA     OFFSCREEN
    ORA     WV_INMARGIN
    RTS

; ---------------------------------------------------------------------------- ;
; The spawn lists going across (bank 2 $9020, in place of the game's choice of the column at the
; screen's edge and its JMP $9052; $00 the camera's column, $02 its row): read at the wide
; picture's edge, WV_KE columns past the game's, the columns between caught up once each way.
wide_spawn:
    LDA     CAM_XH                      ; a jump of the camera: nothing read yet
    SEC
    SBC     WV_CAMR
    CLC
    ADC     #$02
    CMP     #$05
    BCC     @steady
    LDA     #$00
    STA     WV_LASTR
    LDA     #$FF
    STA     WV_LASTL
@steady:
    LDA     CAM_XH
    STA     WV_CAMR
    LDA     CAM_DX
    BMI     @left
    LDA     $00                         ; the game's column, at the screen's right edge
    CLC
    ADC     #$10
    STA     WV_C0
    CLC
    ADC     WV_KE
    BCC     @right_end
    LDA     #$FF
@right_end:
    STA     WV_C1
    LDA     WV_LASTR                    ; the first column to read
    CMP     WV_C0
    BCC     @from_game
    CMP     WV_C1
    BCS     @from_wide
    ADC     #$01
    BNE     @right_from
@from_game:
    LDA     WV_C0
    BNE     @right_from
@from_wide:
    LDA     WV_C1
@right_from:
    STA     WV_CC
@right_column:
    JSR     wide_spawn_column
    BCS     @done
    LDA     WV_CC
    STA     WV_LASTR
    CMP     WV_C1
    BCS     @done
    INC     WV_CC
    BNE     @right_column
@done:
    RTS
@left:
    LDA     $00                         ; the game's column, at the screen's left edge
    STA     WV_C0
    SEC
    SBC     WV_KE
    BCS     @left_end
    LDA     #$00
@left_end:
    STA     WV_C1
    LDA     WV_C0                       ; the first column to read
    CMP     WV_LASTL
    BCC     @from_game_l                ; LASTL > C0
    LDA     WV_C1
    CMP     WV_LASTL
    BCS     @from_wide_l                ; LASTL <= C1
    LDA     WV_LASTL
    SEC
    SBC     #$01
    BCS     @left_from
@from_game_l:
    LDA     WV_C0
    JMP     @left_from
@from_wide_l:
    LDA     WV_C1
@left_from:
    STA     WV_CC
@left_column:
    JSR     wide_spawn_column
    BCS     @done
    LDA     WV_CC
    STA     WV_LASTL
    CMP     WV_C1
    BEQ     @done
    BCC     @done
    DEC     WV_CC
    JMP     @left_column

; The list of column WV_CC read (the game's $9052): carry set when it waits instead. A column past
; the game's takes slots only while one stays free for the game's own entries: with margin_reserve
; off it waits while its entries would leave none; on, its entries past that go to the reserve
; (wide_free), and it waits only while the reserve too is short of room.
wide_spawn_column:
    LDA     WV_CC
    CMP     WV_C0
    BEQ     @game
    JSR     wide_column_entries
    LDA     WV_N
    BEQ     @read
    LDX     #$00                        ; the free slots
    STX     WV_F
@slot:
    LDA     $0409,X
    BNE     @taken
    INC     WV_F
@taken:
    TXA
    CLC
    ADC     #$10
    TAX
    BNE     @slot
    LDA     WV_OPTS_HI
    AND     #OPT_RESERVE
    BEQ     @rule
    LDX     #$0F                        ; and the reserve's free entries
@entry:
    LDA     RS_USED,X
    BNE     @used
    INC     WV_F
@used:
    DEX
    BPL     @entry
@rule:
    LDA     WV_N
    CMP     WV_F
    BCC     @read                       ; N < F: one left free
    SEC
    RTS
@read:
    LDA     #$01                        ; a column past the game's
    STA     WV_MREAD
    LDA     WV_CC
    STA     $00
    LDA     #$00
    STA     $0C
    JSR     SPAWN_COLUMN
    LDA     #$00
    STA     WV_MREAD
    CLC
    RTS
@game:
    STA     $00
    LDA     #$00
    STA     $0C
    JSR     SPAWN_COLUMN
    CLC
    RTS

; WV_N = the entries of column WV_CC in its screen's spawn list (as $9052 finds them).
wide_column_entries:
    LDA     WV_CC                       ; the screen: row $02, column WV_CC
    LSR
    LSR
    LSR
    LSR
    STA     WV_T0
    LDA     $02
    AND     #$F0
    ORA     WV_T0
    ASL                                 ; its pointer at ($46) + 2 s
    STA     WV_T0
    LDA     #$00
    ROL
    STA     WV_T1
    LDA     LISTS
    CLC
    ADC     WV_T0
    STA     $0D
    LDA     LISTS + 1
    ADC     WV_T1
    STA     $0E
    LDY     #$00
    LDA     ($0D),Y
    TAX
    INY
    LDA     ($0D),Y
    STA     $0E
    STX     $0D
    LDY     #$00
    STY     WV_N
    LDA     ($0D),Y                     ; entries: the column, x, y, type
    BEQ     @done
    TAX
    LDY     #$01
@entry:
    LDA     ($0D),Y
    CMP     WV_CC
    BNE     @other
    INC     WV_N
@other:
    INY
    INY
    INY
    INY
    DEX
    BNE     @entry
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, option bit 9): 16 enemies more, kept in the extension's RAM (RS_F)
; when the game's 16 slots of table $0400 are short. An entry of the spawn lists finds no slot left
; (a column past the game's: fewer than two free, one kept for the game's own entries; the game's
; own column: none) and goes to the reserve. Each frame, at the start of the frame's sprites and
; before the game's own objects, an entry runs in a free slot (and stays in it, the game's from
; then on, once on the original screen) or, none free, in slot 15 lent (its own object kept aside
; and put back). The reserve is emptied on a jump of the camera of 64 pixels or more and when the
; game clears its tables (a stage's start, a life's). With margin_reserve off, a margin of 0 or
; margin_enemies off, nothing of it runs.

; The list entry's slot search (bank 2 $90C0, the whole loop; ($0D),Y the entry's x).
wide_free:
    LDA     WV_ME
    BEQ     @game
    LDA     WV_OPTS_HI
    AND     #OPT_RESERVE
    BEQ     @game
    LDX     #$00                        ; the free slots, the first
    STX     WV_F
@count:
.ifdef FEW_SLOTS
    CPX     #$80                        ; (a test build: the reserve with 8 slots only)
    BCS     @taken
.endif
    LDA     $0409,X
    BNE     @taken
    LDA     WV_F
    BNE     @counted
    STX     WV_FS
@counted:
    INC     WV_F
@taken:
    TXA
    CLC
    ADC     #$10
    TAX
    BNE     @count
    LDA     WV_F
    BEQ     @reserve
    CMP     #$02
    BCS     @slot
    LDA     WV_MREAD
    BNE     @reserve                    ; the last free slot is the game's
@slot:
    LDX     WV_FS
    JMP     SPAWN_INTO
@reserve:
    JSR     reserve_add
    BCC     @done
    LDA     WV_F                        ; the reserve full: a slot if one is free
    BNE     @slot
@done:
    RTS
@game:
    LDX     #$00
@search:
    LDA     $0409,X
    BEQ     @into
    TXA
    CLC
    ADC     #$10
    TAX
    BNE     @search
    RTS
@into:
    JMP     SPAWN_INTO

; The entry at ($0D),Y into a free entry of the reserve, as $90CF puts it in a slot (its other
; fields 0): carry set when the reserve is full.
reserve_add:
    LDX     #$00
@find:
    LDA     RS_USED,X
    BEQ     @found
    INX
    CPX     #$10
    BNE     @find
    SEC
    RTS
@found:
    LDA     #$01
    STA     RS_USED,X
    LDA     #$00
.repeat 22, K
    STA     RS_F + 16 * K,X
.endrepeat
    LDA     ($0D),Y
    STA     RS_F + 16 * 0,X
    INY
    LDA     ($0D),Y
    STA     RS_F + 16 * 2,X
    INY
    LDA     ($0D),Y
    AND     #$7F
    STA     RS_F + 16 * 8,X
    LDA     ($0D),Y
    BPL     @plain
    LDA     #$83
    BNE     @flags
@plain:
    LDA     #$81
@flags:
    STA     RS_F + 16 * 9,X
    LDA     WV_RSANY
    BNE     @any
    LDA     CAM_XH                      ; the camera its entries go with
    STA     WV_RSCX
    LDA     CAM_YH
    STA     WV_RSCY
    LDA     #$01
    STA     WV_RSANY
@any:
    CLC
    RTS

; The tables cleared ($DDFD, in place of JSR $CE32): the reserve too.
wide_clear:
    LDA     WV_RSANY
    BEQ     @game
    JSR     reserve_clear
@game:
    JMP     CLEAR_TABLES

reserve_clear:
    LDA     #$00
    LDX     #$0F
@entry:
    STA     RS_USED,X
    DEX
    BPL     @entry
    STA     WV_RSANY
    RTS

; The reserve's turns, at the start of the frame's sprites (wide_oam_start, the game not paused),
; before the game's objects run.
reserve_turns:
    LDA     CAM_XH                      ; a jump of the camera (64 pixels): emptied
    SEC
    SBC     WV_RSCX
    CLC
    ADC     #$04
    CMP     #$09
    BCS     @empty
    LDA     CAM_YH
    SEC
    SBC     WV_RSCY
    CLC
    ADC     #$04
    CMP     #$09
    BCS     @empty
    LDA     CAM_XH
    STA     WV_RSCX
    LDA     CAM_YH
    STA     WV_RSCY
    LDX     #$0F                        ; the game's object at hand kept
@keep:
    LDA     $10,X
    STA     WV_ZP,X
    DEX
    BPL     @keep
    LDA     SLOT
    STA     WV_S168
    LDA     SLOT + 1
    STA     WV_S169
    LDA     #$00
    STA     WV_RN
@turn:
    LDX     WV_RN
    LDA     RS_USED,X
    BEQ     @next
    JSR     reserve_turn
@next:
    INC     WV_RN
    LDA     WV_RN
    CMP     #$10
    BNE     @turn
    LDA     #$00                        ; any left
    LDX     #$0F
@any:
    ORA     RS_USED,X
    DEX
    BPL     @any
    STA     WV_RSANY
    LDX     #$0F
@back:
    LDA     WV_ZP,X
    STA     $10,X
    DEX
    BPL     @back
    LDA     WV_S168
    STA     SLOT
    LDA     WV_S169
    STA     SLOT + 1
    RTS
@empty:
    JMP     reserve_clear

; Entry WV_RN's turn: in a free slot (staying there once on the original screen), or in slot 15
; lent.
reserve_turn:
    LDX     #$00
@find:
.ifdef FEW_SLOTS
    CPX     #$80
    BCS     @lend
.endif
    LDA     $0409,X
    BEQ     @free
    TXA
    CLC
    ADC     #$10
    TAX
    BNE     @find
@lend:
    LDX     #$F0                        ; slot 15 lent
    STX     WV_RSLOT
@save:
    LDA     $0400,X
    STA     KEEP - $F0,X
    INX
    BNE     @save
    LDX     #$05
@save_wide:
    LDA     WV_DEF4 + $F0,X
    STA     KEEP + 16,X
    DEX
    BPL     @save_wide
    JSR     reserve_load
    JSR     reserve_run
    JSR     reserve_store
    LDX     #$F0
@restore:
    LDA     KEEP - $F0,X
    STA     $0400,X
    INX
    BNE     @restore
    LDX     #$05
@restore_wide:
    LDA     KEEP + 16,X
    STA     WV_DEF4 + $F0,X
    DEX
    BPL     @restore_wide
    RTS
@free:
    STX     WV_RSLOT
    JSR     reserve_load
    JSR     reserve_run
    LDX     WV_RSLOT
    LDA     $0409,X
    BEQ     @gone
    JSR     wide_px                     ; on the original screen: the game's
    LDA     WV_PH
    BNE     @keep
@gone:
    LDX     WV_RN
    LDA     #$00
    STA     RS_USED,X
    RTS
@keep:
    JSR     reserve_store
    LDX     WV_RSLOT
    LDA     #$00
    STA     $0409,X
    RTS

; Entry WV_RN into slot WV_RSLOT (its 16 bytes, its WV_DEF4-WV_S4).
reserve_load:
    LDA     #$10
    STA     WV_RT0
    LDY     WV_RN
    LDX     WV_RSLOT
@field:
    LDA     RS_F,Y
    STA     $0400,X
    INX
    TYA
    CLC
    ADC     #$10
    TAY
    DEC     WV_RT0
    BNE     @field
    LDA     #$06
    STA     WV_RT0
    LDX     WV_RSLOT
@wide:
    LDA     RS_F + $100,Y
    STA     WV_DEF4,X
    INX
    TYA
    CLC
    ADC     #$10
    TAY
    DEC     WV_RT0
    BNE     @wide
    RTS

; Slot WV_RSLOT back into entry WV_RN, or the entry freed when the object is gone.
reserve_store:
    LDX     WV_RSLOT
    LDA     $0409,X
    BNE     @alive
    LDX     WV_RN
    STA     RS_USED,X
    RTS
@alive:
    LDA     #$10
    STA     WV_RT0
    LDY     WV_RN
@field:
    LDA     $0400,X
    STA     RS_F,Y
    INX
    TYA
    CLC
    ADC     #$10
    TAY
    DEC     WV_RT0
    BNE     @field
    LDA     #$06
    STA     WV_RT0
    LDX     WV_RSLOT
@wide:
    LDA     WV_DEF4,X
    STA     RS_F + $100,Y
    INX
    TYA
    CLC
    ADC     #$10
    TAY
    DEC     WV_RT0
    BNE     @wide
    RTS

; Slot WV_RSLOT's turn, as the game's loop has it ($C4B7-$C4D2; Y its loop count, 15 - slot).
reserve_run:
    LDA     WV_RSLOT
    LSR
    LSR
    LSR
    LSR
    EOR     #$0F
    TAY
    LDX     WV_RSLOT
    JSR     COPY_IN
    JSR     wide_dispatch
    LDA     OBJ_FLAGS
    AND     #$10
    BEQ     @flash
    DEC     OBJ_TIMER
    BNE     @flash
    LDA     OBJ_FLAGS
    AND     #$EF
    STA     OBJ_FLAGS
@flash:
    JMP     COPY_OUT

; ---------------------------------------------------------------------------- ;
; The smooth scrolling (option bit 3, a component of its own: $C0FB, in place of JSR $C5C4, after
; the frame's camera move): the camera reported, across and down, with their fractions.
wide_smooth:
    LDA     WIDE_OPTIONS
    AND     #OPT_SMOOTH
    BEQ     @go
    LDA     CAM_XH                      ; across: $30:$31 sixteenths
    LSR
    LSR
    LSR
    LSR
    STA     REPORT + 2
    LDA     CAM_XH
    ASL
    ASL
    ASL
    ASL
    STA     WV_T0
    LDA     CAM_XL
    LSR
    LSR
    LSR
    LSR
    ORA     WV_T0
    STA     REPORT + 1
    LDA     CAM_XL
    ASL
    ASL
    ASL
    ASL
    STA     REPORT + 3
    LDA     CAM_YH                      ; down: 240 a screen, 16 a row, then the sixteenths
    ASL
    ASL
    ASL
    ASL
    STA     WV_T0                       ; the row's pixels (row < 15)
    LDA     CAM_YL
    LSR
    LSR
    LSR
    LSR
    ORA     WV_T0
    STA     WV_T0
    LDA     CAM_YH
    AND     #$F0
    STA     WV_T1                       ; the screen x 16
    LSR
    LSR
    LSR
    LSR
    STA     WV_T2                       ; the screen
    LDA     WV_T0
    SEC
    SBC     WV_T1
    STA     REPORT + 4
    LDA     WV_T2
    SBC     #$00
    STA     REPORT + 5
    LDA     CAM_YL
    ASL
    ASL
    ASL
    ASL
    STA     REPORT + 6
    LDA     #$0F
    STA     REPORT
@go:
    JMP     FRAME_HUD

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1).

; Damage ($EA36, in place of LDA $B0 / SEC / SBC $00): the life kept.
wide_hurt:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BNE     @kept
    LDA     LIFE
    SEC
    SBC     $00
    RTS
@kept:
    LDA     LIFE
    RTS

; A boss's damage (bank 6 $AD35, in place of LDA $B0 / SEC / SBC $03).
wide_hurt_3:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BNE     @kept
    LDA     LIFE
    SEC
    SBC     $03
    RTS
@kept:
    LDA     LIFE
    RTS

; A boss's touch (bank 6 $A332, in place of DEC $B0 / DEC $B0).
wide_lose_2:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BNE     @kept
    DEC     LIFE
    DEC     LIFE
@kept:
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the pause's read of the buttons pressed ($C1E2,
; Europe $C1FA, in place of JSR PADS_PRESSED). The game pauses on Select (or Start); Select in the
; pause ends it, and the hack, seeing it pressed there, sets $DB, the game's "stage cleared"
; ($C21F): the next stage follows. The game's routine is run last, its A kept.
wide_select:
    LDA     $0162                       ; Select held now and not at the last test (the NMI reads
    AND     #$20                        ; the pads: a lag frame would lose a one-frame press)
    CMP     WV_SELECT
    STA     WV_SELECT
    BEQ     @plain
    CMP     #$20
    BNE     @plain
    LDA     #$01
    STA     $DB
@plain:
    JMP     PADS_PRESSED

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Journey to Silius widescreen hack pack (advanced mode).

Usage: python -I tools/build.py "<Journey to Silius (USA).nes>" --pack <out.zxpk>
       python -I tools/build.py "<Journey to Silius (Europe).nes>" --pack <out.zxpk>
       python -I tools/build.py "<Raf World (Japan).nes>" --pack <out.zxpk>

Journey to Silius (Europe) (-D EUROPE, PAL) has the USA's code and RAM, its fixed bank laid out
otherwise (PLACES); Raf World (Japan) has the USA's code at the USA's places (its banks 1 and 2
differ in data only: the title, the sprites), its pack the USA's built from its ROM.

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
   fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked (its
   registers and RAM at $3000-$3FFF for the zone's own instructions).
2. Writes a Zaxnes hack pack, format 2, with Zaxnes' shared builder (tools/hackpack.py of Zaxnes,
   its folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1, the widescreen in one group
   ("core": the objects' places, their sprites, the enemies of the margins, the spawn lists, the
   collisions) with checks of the game's code the hack relies on; the aids "invincible",
   "smooth_scroll" and "level_select" components of their own (their code in the zone, applied
   while their option is on, with or without the widescreen). The hooks are places in the PRG-ROM, the ROM keeping its
   size; each is checked against the bytes it replaces.

WIDE_DEFINES=<names, comma-separated> assembles the pack with those defines too (test builds).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xE2C4EDCE
EUROPE = 0xAB671224             # Journey to Silius (Europe)
JAPAN = 0x9EFF96D2              # Raf World (Japan)
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
CHR_SIZE = 0x20000
FIXED = 7
PACK_START = 0x2000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def hooks(sym):
    """The patches: (group, bank, address, original bytes, new bytes); bank 7 is the fixed one."""
    out = []

    def put(group, bank, address, original, new):
        out.append((group, bank, address, bytes.fromhex(original), bytes(new)))

    # The frame's wait: the extension's settings.
    put('core', 7, 0xC117, '20 b2 c8', jsr(sym['wide_frame']))
    # An object's place on the screen (the whole routine), its sprites (the whole routine).
    put('core', 7, 0xCD88, 'a9 00 8d 71 01', jmp(sym['wide_position']))
    put('core', 7, 0xE47F, 'ad 71 01 85 07', jmp(sym['wide_draw']))
    # The frame's sprites: started (the shadow cleared), done (the flicker, the high bytes out).
    put('core', 7, 0xC0E3, '20 02 c3', jsr(sym['wide_oam_start']))
    put('core', 7, 0xC10D, '20 83 c2', jsr(sym['wide_oam_end']))
    # The object loop: a shot's routine, an enemy's (asleep in a margin).
    put('core', 7, 0xC4AE, '20 de c4', jsr(sym['wide_dispatch_shot']))
    put('core', 7, 0xC4BF, '20 de c4', jsr(sym['wide_dispatch']))
    # The collision tests in 16 bits: against Jay's shots, Jay, the enemies' shots; a boss's.
    for address in (0xE75E, 0xE7B6, 0xE8A2):
        put('core', 7, address, '20 2a e7', jsr(sym['wide_box_shot']))
    put('core', 7, 0xE80B, '20 2a e7', jsr(sym['wide_box_jay']))
    for address in (0xAD55, 0xADAF):
        put('core', 6, address, '20 2a e7', jsr(sym['wide_box_shot']))
    # Jay on an object: none awake in a margin.
    put('core', 7, 0xE8DE, 'ad 71 01', jsr(sym['wide_platform']))
    # The spawn lists across, read at the wide picture's edge.
    put('core', 2, 0x9020, 'a5 34 30 07 a5 00 18 69 10 85 00 4c 52 90', jmp(sym['wide_spawn']))
    # The reserve (margin_reserve): a list entry's slot search, the tables cleared (its turns run
    # in wide_oam_start).
    put('core', 2, 0x90C0, 'a2 00 bd 09 04', jmp(sym['wide_free']))
    put('core', 7, 0xDDFD, '20 32 ce', jsr(sym['wide_clear']))
    # The smooth scrolling: the camera reported after the frame's move.
    put('smooth scroll', 7, 0xC0FB, '20 c4 c5', jsr(sym['wide_smooth']))
    # Level select (a component): the pause's read of the buttons; Select ends the stage ($DB).
    put('level select', 7, 0xC1E2, '20 6e c8', jsr(sym['wide_select']))
    # Invincibility: damage (spikes included), a boss's damage and touch. Not the pits ($CFA9: a
    # tile that kills at once): held there, Jay would fall for ever.
    put('invincible', 7, 0xEA36, 'a5 b0 38 e5 00', jsr(sym['wide_hurt']))
    put('invincible', 6, 0xAD35, 'a5 b0 38 e5 03', jsr(sym['wide_hurt_3']))
    put('invincible', 6, 0xA332, 'c6 b0 c6 b0', jsr(sym['wide_lose_2']))
    return out


# The game's code and data the hack's code relies on, by group: (bank, address, length). Core: the
# frame's wait, the sprites' start, an object's routine call, the drawing's entry, the collision
# test's y half, the spawn list of a column (bank 2) and the sprite sets' pointers (bank 2).
CHECKS = {
    'core': [(7, 0xC8B2, 3), (7, 0xC302, 3), (7, 0xC4DE, 3), (7, 0xE46C, 3), (7, 0xE738, 3),
             (2, 0x9052, 5), (2, 0x8082, 4), (2, 0x8182, 4),
             (7, 0xE356, 3), (7, 0xE407, 3), (7, 0xCE32, 3), (2, 0x90CF, 3)],
    'smooth scroll': [(7, 0xC5C4, 3)],
}


# Where Journey to Silius (Europe) has the USA's places the pack hooks or checks: (bank, address)
# of the USA's, then its (found by tools' probes/find_places.py: the bytes around, the operands of
# the addresses of $8000 up left out; one match each). The places not listed are the same.
PLACES = {
    'europe': {(7, 0xC117): (7, 0xC11C), (7, 0xCD88): (7, 0xCDBB), (7, 0xE47F): (7, 0xE4B2),
               (7, 0xC10D): (7, 0xC112), (7, 0xC4AE): (7, 0xC4C6), (7, 0xC4BF): (7, 0xC4D7),
               (7, 0xE75E): (7, 0xE791), (7, 0xE7B6): (7, 0xE7E9), (7, 0xE8A2): (7, 0xE8D5),
               (7, 0xE80B): (7, 0xE83E), (7, 0xE8DE): (7, 0xE911), (7, 0xC0FB): (7, 0xC100),
               (7, 0xEA36): (7, 0xEA69), (7, 0xC8B2): (7, 0xC8CA), (7, 0xC302): (7, 0xC31A),
               (7, 0xC4DE): (7, 0xC4F6), (7, 0xE46C): (7, 0xE49F), (7, 0xE738): (7, 0xE76B),
               (7, 0xC5C4): (7, 0xC5DC), (7, 0xC1E2): (7, 0xC1FA),
               (7, 0xDDFD): (7, 0xDE30),
               (7, 0xE356): (7, 0xE389), (7, 0xE407): (7, 0xE43A), (7, 0xCE32): (7, 0xCE65)},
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


def offset(bank, address):
    return bank * BANK_SIZE + (address & 0x3FFF)


def pack(data, crc, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    build = {EUROPE: 'europe', JAPAN: 'japan'}.get(crc)
    defines = (['EUROPE'] if build == 'europe' else []) + [
        d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(defines)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name = {'europe': 'Journey to Silius (Europe)', 'japan': 'Raf World (Japan)'}.get(
        build, 'Journey to Silius (USA)')
    pack = hackpack.Pack(name + ' widescreen', code[:used],
                         region='pal' if build == 'europe' else 'ntsc', mappers=(1,))
    widescreen = pack.component('widescreen')
    groups = {'core': widescreen.group('core', label='Base', label_fr='Base')}
    for group, label, label_fr in (('invincible', 'Invincible', 'Invincible'),
                                   ('smooth scroll', 'Smooth scrolling (from game RAM)',
                                    'Défilement lissé (RAM du jeu)'),
                                   ('level select', 'Level select (pause, then Select: next stage)',
                                    'Sélecteur de niveau (pause, puis Select : niveau suivant)')):
        key = group.replace(' ', '_')
        groups[group] = pack.component(key).group(key, label=label, label_fr=label_fr)
    places = PLACES.get(build, {})
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*places.get((bank, address), (bank, address)), length)
    for group, bank, address, original, new in hooks(sym):
        bank, address = places.get((bank, address), (bank, address))
        at = offset(bank, address)
        theirs = data[at:at + len(original)]
        if original[0] in (0x20, 0x4C) and len(original) == 3:
            # A JSR or JMP: the target moves with the build's layout.
            original = original[:1] + theirs[1:]
        assert theirs == original, f'${address:04X}: not the expected bytes'
        groups[group].hook(bank, address, original, new)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(group.hooks)) for group in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:header + PRG_SIZE + CHR_SIZE])
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE, JAPAN), 'not a known build of Journey to Silius'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, crc, sys.argv[3])
        return
    sys.exit(__doc__)


if __name__ == '__main__':
    main()
```
