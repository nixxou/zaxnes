# Chip 'n Dale Rescue Rangers (USA): the widescreen hack

This document describes completely the modification of *Chip 'n Dale Rescue Rangers (USA)* that
Zaxnes ships as a built-in hack pack, the advanced mode of its widescreen. The appendices hold the
new code and the build script, which writes every hook after checking the bytes it replaces.

The background of the margins is not the hack's work: the emulator's Chip 'n Dale margin decoder
(`rust/crates/zax-nes/src/wide_decode/chipndale.rs`) reads the zone's map in PRG-ROM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it widens the game
on its own, the simple mode. A row of the screen is taken for the map's when three quarters of
its 32 columns show the map's tiles: a crate or an apple taken away is drawn over with the wall
behind it while the map keeps it, so a few columns may differ (with 4 columns checked, three such
places at the start of zone A refused the row, and its margins showed the ring's stale columns:
black bars under the windows, owner's movie of 2026-12-26). Where the map has no screen at all
(a cell of screen 0 or off the grid: zone A's shaft stands alone on its row of the map, a zone's
ends), the decoder goes on with the block that fills most of that row of blocks on the screen
the camera shows (sky, fence, pavement): the game's backdrop colour is black and its sky a block,
so these places were black squares (owner's movie of 2026-12-26). Option `margin_fill`. A
margin's column the nametables still hold for the place shows what the game drew there when 24
of its 30 rows show the map and the others were written later (a crate taken away), in the
nametables' sub-palette where the tile is not the map's: in the lab, the taken crates showed as
brown squares, and ring columns never drawn for the place passed on a few blank rows and showed
junk (owner's movie mv5). The map's takeable things (metatile terrain types 1, $E and $F: crates, flower
boxes) count as the map's in both checks, the game drawing a column without the ones already
taken; after a state load, whose nametable write times are unknown, a column passes only when
nothing else differs (owner's movie mv6: black bars in the diner after a roll back). The hack does the objects: the zone's enemies spawn, show and live in
the margins (asleep there until the original screen reaches them, with the option
`margin_freeze`), the crates the rangers throw fly on into the margins and hit the enemies there
(unless `chip_attacks_4_3`), and, as components of their own, the camera reported to Zaxnes for
its smooth scrolling and an invincibility.

Studied from the owner's disassembly of the ROM (`chipndalewide/disasm`, a byte-identical
rebuild; `HANDOFF.md` maps the camera, the objects, the spawns and the bounds).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Chip 'n Dale Rescue Rangers (USA)*, MMC1 (mapper 1), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM, vertical mirroring (set once at reset, `$FE48`) |
| Source data (iNES header excluded) | CRC-32 `8BF29CB6` |
| Pack | `chipndale-usa-widescreen.zxpk` (`tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`), format 2, NTSC, MMC1 |
| Other builds | *Chip 'n Dale Rescue Rangers (Europe)* (data CRC-32 `84F7FC31`, PAL): its own pack, `chipndale-europe-widescreen.zxpk`, the same hack built and checked against its ROM (its code is the USA's at the same places; banks 0-6 differ in data, bank 4's table of the spawn lists' pointers `$8000`-`$803E` too). *Chip to Dale no Daisakusen (Japan)* (`D923EB5B`) and the *Disney Afternoon Collection*'s ROM (World, `9E8A45B7`, the USA's but for 31 bytes of bank 2), NTSC, take the USA pack by its signatures; the margin decoder knows all four. *(Europe) (Beta)* (`24C5EF30`, NTSC) has other code (banks 6 and 7 moved; the core's hooks of bank 6 are not where the pack looks): no pack, the game in 4:3. |

The code is assembled for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches only
from power-on, the extension unlocked (the code reads no data of its own: every table it reads is
the game's, in PRG-ROM, or the extension's RAM); its registers and RAM are at `$3000`-`$3FFF`
(widescreen MMC5, `BuiltinPatch::zone_data`). The ROM keeps its size: each hook is a 16 KiB bank and
a CPU address with the game's bytes it replaces, checked and applied by Zaxnes. The game's NMI is
left alone: the extension's settings are made once a frame from the sprites' clear (`$C229`), in the
frame's logic.

Groups and components:

- widescreen / **core** (Base): the settings, the sprites' 16-bit x, the objects shown and removed
  within the margins, the objects the game sends away (which the wider bounds would keep in the
  left margin) (6 hooks);
- widescreen / **enemies** (Enemies in the margins, needing core): the zone list's spawn window, the
  end of a spawn, the asleep enemies' routines, the terrain past the camera's screen, a flyer's
  re-entry at the edge (5 hooks);
- **smooth_scroll**: the main loop's wait reports the camera (1 hook, its code in the zone);
- **invincible**: an enemy's touch and the hurting tiles do nothing (3 hooks, no code).

Checks (the game's code the hack's code relies on, read in the reference ROM and checked by
Zaxnes): core, bank 5 `$807A`-`$80B9` (the object loop's removal and hiding the hack jumps to);
enemies, `$EBC4`-`$EBF9` (the ring's terrain read `wide_terrain` goes on to), `$FF53` (the bank
switch), `$F31D` (the spawn's last call), `$F977` (the crates' hit test).

## 2. What the game does

**Frame.** The game runs on a small task scheduler (`$FE8D`, tasks at `$80`-`$8F`): `JSR $FF04`
yields until the next frame. The gameplay loop (`$C77B`) runs, in order: the objects' routines
(bank 6 `$8000`), the camera (`$D6A3`), the zone list's spawns (bank 4 `$8090`), the screen test,
animation and sprites of every object (bank 5 `$8000`, after the sprites' clear `$C21E` from sprite
10, `$97` = `$28`), then the wait (`$C845`). `$9A` is set while the logic runs: an NMI then only
plays the sound. Zaxnes' idle loop for this pack is the scheduler's idle pass (`$FEA3`-`$FEA5`: no
task ready).

**Zone and camera.** A zone is a grid of screens of 256 x 240, `$2E` screens across: the screen
numbers at the pointer `$32` (in the fixed bank, from `$E287`/`$E296` by zone `$31`), each cell's
flags at `$34` (bit 6: the camera may scroll right into the cell, bit 5: left out of it, bit 7: the
vertical join; the low bits a cell's event). Screen `s` is 8 x 8 blocks of 32 pixels, row first, at
`$8000 + 64 (s - 1)` of PRG bank 0 (bank 1 from the zone's tile bank `$36` = 6); block `b` is four
metatiles at `$B6E0 + 4 b` of bank `$36` (top left, top right, bottom left, bottom right); metatile
`m` is CHR tiles `$BAE0`, `$BBE0`, `$BCE0`, `$BDE0 + m` and its byte `$BEE0 + m`: the sub-palette in
bits 0-1, the terrain in the high nibble. The camera is `$FD:$FC` across (screen column, pixel) and
`$FB:$FA` down (screen row, line 0-239), the cell `$22` = `$FB` x `$2E` + `$FD`. It follows Chip
past x 136 (or under 137 going left), at most 6 pixels a frame, by the joins of the cells (`$D9F6`,
`$DA50`); vertically only while `$FC` is 0 (`$D93F`, `$DAFD`, `$DAAF`). The column and row drawers
(`$DBEC`, `$DD53`) write the nametables of the plane of two screens across (vertical mirroring) and
the terrain ring `$0600`-`$06FF` (a nibble a metatile, two screens across, the screen row in
view).

**Objects.** 16 slots: 0-1 Chip and Dale, 2-4 what they carry and throw, 5-15 the enemies (a boss
of type `$53` takes slot 2). x `$04F0`/`$0500` (pixel, screen column), y `$0510`/`$0520` (line, screen
row), flags `$0400` (bit 7: on the screen, bit 6 facing, bit 4 placed in the world, bit 3 not
drawn), type `$0420` (its sprite), status `$04D0` (bit 7 alive, bit 6 harmful, bits 0-3 its
routine's step), behaviour `$04E0` (its routine), `$0450` its screen x. Every frame bank 6 `$8000`
runs the routine of every live object 2-15 (`$80A7`/`$810C` by behaviour), on the screen or not.
Bank 5 `$802F` then makes the screen test: on the screen (bit 7 set) when x - camera's high byte
is 0 and the object is on the screen row in view; off the screen across, kept (bit 7 clear, not
drawn) up to 96 pixels past the edges and removed past them (`$80A4`; behaviours `$4B`, `$60` and
type `$25` never), removed at once on another screen row (Chip and Dale die there). Its sprites are
placed from the 8-bit screen x, each hidden when its offset wraps (`$8164`-`$81D7`). The collision
tests (`$F92B` the rangers' touch, `$F977` the thrown crates against an enemy, `$F696` the distance
across) are 16-bit and need both objects' bit 7.

**Spawns.** The zone's list (bank 4 `$8000`: x low/high `($72)`/`($74)`, y `($76)`/`($78)`, kind
`($7A)`), sorted by x, is walked from `$70` (rightwards) or `$71` (leftwards) as the camera moves
(`$8090`): an entry is made (`$80FA`, into the highest free slot of 15-6, once: `$0590` keeps the
entry of each slot) while it is on the screen (`$80D8`: x - camera's high byte 0, on the screen row
in view): at the screen's edge.

**Terrain.** `$EB3B` reads the terrain at a point of an object (world x `$03:$06`, screen row `$08`,
line `$07`) from the ring `$0600`; a point past the screen row in view reads nothing. The ring holds
the columns last drawn there: past the screen, as far as the game drew them (about 16 pixels ahead
on the side it scrolls to).

## 3. What changes

### 3.1 Settings and sprites (core)

- `$C229` (in place of the sprites' clear, `LDA #$F8 / STA $0200,X` ... `RTS`): `wide_clear_oam`
  makes the settings (`wide_settings`: the margin the host offers, 248 at most, asked for; the
  extents 0, the decoder draws the margins; `$5007` = `$0A`: sprites free of the extents, high
  bytes kept (no second page); the overclock, 64 lines, 255 with `no_slowdown`; the margins the
  enemies and the crates live in from the options), hides the game's sprites from X as the game
  does, and clears every sprite's high byte (and its flags when some were set grey).
- Bank 5 `$8039` (in place of the screen test across): `wide_visible` works out the object's screen
  x in 16 bits (its low byte in `$0450` as the game's, the high one kept for its sprites). Chip and
  Dale, an object the game sent away (3.3) and every object with `margin_enemies` off keep the
  game's own test. The others live in a margin M: the enemies the host's margin, the thrown crates
  (behaviours `$01`, `$3A`, `$60`, `$F977`'s attackers) the same unless `chip_attacks_4_3` (then
  0, the game's test). An object is on the screen (on to the game's vertical test, bit 7 set,
  drawn, in the collisions) while its screen x is within `[-M - 16, 256 + M + 16)`, kept (bit 7
  clear) up to 96 pixels past M, removed past that (the game's removal, its exceptions
  included). On the original screen an object is never asleep nor sent away.
- Bank 5 `$80BA` (an object placed on the screen, `$0400` bit 4 clear: its x is its screen x):
  `wide_fixed` does the game's copy and gives the slot a high byte 0 and the original's bounds (a
  slot keeps the last object's marks).
- Bank 5 `$81B9` (in place of a sprite's x and its wrap test): `wide_spr_x` gives the sprite its
  16-bit x (the object's screen x plus the signed offset), its high byte to `$3100 + 4n`, and with
  M 0 hides it off the screen as the game does, else past `[-M, 256 + M)`; an asleep enemy's
  sprites are grey with `margin_freeze_tint` (`$3101 + 4n` bit 0).

### 3.2 Spawns and sleep (enemies)

- Bank 4 `$80D8` (in place of the list entry's "on the screen" test across): `wide_spawn_x`, within
  `[-M, 256 + M)` (M the enemies' margin): the list's enemies are made at the wide view's edges.
- Bank 4 `$818F` (in place of the spawn's last call, `JSR $F31D`): `wide_spawned` makes the call,
  and with `margin_freeze` an enemy made off the original screen falls asleep (its behaviour and type
  kept).
- Bank 6 `$8004` (in place of the routines' "alive" test): `wide_awake` skips an asleep enemy's
  routine. It stays asleep while it is the enemy that fell asleep (its routine never ran: step 0,
  the same behaviour and type) and the option is on; a crate thrown at it (`$F977`) wakes it, its
  routine then taking the hit; on the original screen it wakes (3.1). A dead slot loses its marks.

### 3.3 The game's own off-screen tricks (core, and enemies for the flyer)

- Bank 6 `$8EA4` and `$9124` (an enemy knocked out, and another routine's end, move the object 256
  pixels left of the camera's screen, for the screen test to remove it): `wide_far_left` does the
  same and gives the object the game's bounds, else it would show in the left margin.
- Bank 6 `$959C` (behaviour `$0A`, a flyer that leaves the screen and comes back in at x = camera +
  240, line `$14`): `wide_edge_right` brings it back at camera + 240 + M with `margin_edge_spawns`.


### 3.4 The reserve (enemies, `margin_reserve`)

16 extra objects in the extension's RAM (`$3280`-`$328F` in use; `$3300 + 16 k + n` field k of
entry n: `$0400`-`$05F0`, then the hack's marks `$3220`-`$3270`), so that the margins' enemies never
take the game's 10 slots (15-6) its own spawns at the screen's edge need. Bank 4 `$8118` (the
spawn's search of a free slot, `JMP wide_free`): an entry of a margin finding fewer than two free
slots is made by the game in slot 15 lent (its object kept aside) and moved to the reserve after
`wide_spawned`, slot 15 given back; bank 4 `$80FA` (the search of a live object of the entry, in
place of `LDX #$0F / TYA`) also finds one in the reserve. After the game's objects' routines (the
gameplay loop's `JSR $8000` of bank 6 at `$C7F5`) each entry takes its turn in slot 15 (lent when
not free): bank 6 `$8004` with `$4D` 15, its routine and the rangers' touch for that slot alone; on
the original screen with a free slot of 14-6 it goes there, the game's object from then on. After
the game's screen test (the `JSR $8000` of bank 5 at `$C837`) each entry gets its own (`$802F` with
`$96` 15: its sprites, its removal past the margins). Emptied on a camera jump of 64 pixels or more
or another screen row. Zone A at margin 248 (4000 frames walking right and jumping, invincible):
17 enemies alive at once (10 before, the game's slots), 7.4 on average (4.5), Europe 7.3 (4.5);
off and at margin 0, CPU RAM equal to the previous pack's on every frame.

### 3.5 Terrain past the screen (enemies)

- `$EBC0` (in place of `LDA $03 / AND #$01`, the ring's index): `wide_terrain`, for a point on the
  camera's screen, or with a margin of 0, goes on to the game's ring read; past the screen it reads
  the zone's map as the game builds the ring from it (`wide_map_terrain`: the cell, its screen, the
  block in bank 0/1, the metatile in bank `$36`, the high nibble of `$BEE0 + m`; the banks switched
  with the game's `$FF53` and back, the zero page pointer `$0A`/`$0B` it borrows kept). An enemy
  living in a margin past the ring stands on the right ground (the ring would give the terrain 512
  pixels away). What objects write into the ring (a crate stack's solid tiles, a door) is not seen
  there.

### 3.6 Aids (components of their own)

- `smooth_scroll`, `$C845` (in place of the main loop's `JSR $FF04`): `wide_smooth` reports the
  camera across (`$37F1`/`$37F2`), with Chip's x fraction (`$0470`) when the screen moved with him
  (the same pixels as he did), status `$03`, then yields. Walking: the camera moves 1.8 pixels a
  frame (2, 2, 1, ...), the picture's camera steady steps of 1.797.
- `invincible`: bank 6 `$8046` (an enemy's touch: Chip's state 9, hurt) jumps to the next object;
  `$C961` and `$CAEE` (a hurting tile, terrain 4) go on as when he is already hurt. Falling into a
  pit still kills.
- `no_slowdown`: 255 lines of overclock instead of 64 (the settings, no hook).

### 3.7 Options

| Key | Bit | Default | |
|---|---|---|---|
| `invincible` | 1 | off | component |
| `no_slowdown` | 2 | on | overclock 255 lines |
| `smooth_scroll` | 3 | off | component |
| `level_select` | 0 | off | component: the main loop's test of Start (`$C77B`, `LDA $14 / AND #$10`); Select in the pause (`$98` set) sets `$6D` to 1, the boss's fall's countdown: the game's own end of a zone follows (`$C879`: the zone marked done in `$38`/`$39`, its scene, the map), and the pause ends (Select cleared from `$14` that frame, which the loop would take for its own use at `$C79C`) |
| `margin_enemies` | 4 | on | off: every object keeps the original screen's bounds, spawns at its edges |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until the original screen |
| `margin_freeze_tint` | 6 | off | the asleep ones in grey |
| `chip_attacks_4_3` | 7 | off | the thrown crates kept to the original screen |
| `margin_edge_spawns` | 8 (`$301D` bit 0) | on | behaviour `$0A`'s re-entry at the wide edge |
| `margin_reserve` | 9 (`$301D` bit 1) | on | the reserve (3.4): 16 extra objects for the margins' enemies; off, the game's 10 slots alone (an entry finding none is passed, as in the game) |
| `margin_fill` | 11 (host only, the ROM does not read it) | on | the margin decoder fills the places the map has no screen for with the camera's screen's blocks; off, they stay black |

Not provided: `margin_freeze_slotless` (the list's enemies made into slots, or the reserve, only).

With a margin of 0 every hook does what the code it replaces does (the overclock aside).

## 4. Checks (headless probes, `chipndalewide/probes/zz_cnd_probe.rs`)

- The decoder on zones 0-10 (states made by loading each zone): the right margins show the next
  screens of the row, the left one the backdrop at a zone's first column.
- Zone A from its start: the robot dog made at x 328 asleep in the right margin (camera 0), on the
  trash can; with `margin_freeze` off awake at once, jumping down to the ground at screen x 281
  (map terrain), y `$B0` as on the screen.
- A crate thrown at a dog held at screen x 299: hit at crate x 272 with `chip_attacks_4_3` off (the
  dog knocked out, behaviour `$1C`), no hit with it on (the crate's bit 7 cleared at 256).
- `margin_enemies` off: no sprite outside the original screen.
- `invincible`: walking into the dog, no hurt state (21 frames of state 9 without it).
- `smooth_scroll`: the reported camera is the next picture's, steady steps. Measured on
  2026-12-26 (the probe's `SMOOTHLOG`, the reported camera of each picture against the PPU's
  playfield scroll; zone A from power-on, Right held and jumping, 2700 frames): 0 off on 862 of
  862 moving frames, best lag k = +0 (860 of 860), at margin 128 and 0: the report at the main
  loop's wait is the right picture's.

## 5. Limits and open points

- Vertical scrolling: the decoder places each row on its screen row (the camera's line), the
  margins of the two screen rows in view each joined across; not checked in a vertical shaft played
  through (the probes could not drive the camera up). Objects keep the game's vertical bounds (one
  screen row).
- The sprites past the console's 64 are not moved to the second page: with more objects in view,
  the game's own flicker (it alternates the objects' order each frame) comes sooner.
- Objects with their own sprite routines (bosses: bank 2 `$883B`, `$A5B5`, fixed `$C652`) are not
  widened; their rooms are one screen.
- An enemy's 8-bit screen-x tests in its routine (bank 6 `$86A2` waits until under x 209, others)
  alias past 256 as in the game past the screen's right edge.
- An object of the reserve touches nothing but the rangers (its turn runs their touch test) and is
  not hit by a thrown crate (the crates' test goes over the slots): it is in the margins, or on
  the original screen only while no slot of 14-6 is free.
- The level start's spawn index (bank 4 `$8040`) is the game's: an entry left of the camera at a
  zone's start is not made in the left margin.
- Cost: the sprites' clear goes over the 64 high bytes (about 1000 cycles a frame, twice that
  with grey sprites); the map terrain, a few hundred cycles a point read past the screen; the
  overclock pays for it.

---

## Appendices

### A. `src/wide.s`

```asm
; Chip 'n Dale Rescue Rangers (USA): the widescreen hack (Zaxnes hack pack).
;
; The code runs from the zone fantôme ($2000-$2FFF, instruction fetches only; widescreen MMC5:
; the extension's registers and RAM at $3000-$3FFF for the code's own accesses). It reads no data
; of its own: every table it uses is the game's, in PRG-ROM, or the extension's RAM. The game
; reaches it through hooks in its own code (tools/build.py). The background of the margins is
; Zaxnes' margin decoder's work (wide_decode/chipndale.rs); the hack does the objects:
;
;  * every object's sprites get the high byte of their 16-bit x (the game's sprite loop, bank 5
;    $8164, places them from the object's 8-bit screen x);
;  * an object is "on the screen" (its $0400 bit 7: drawn, and in the game's collisions, which
;    are 16-bit) while its screen x is within the margins it lives in, and is removed 96 pixels
;    past them, the game's 96 past the screen's edges (bank 5 $8039);
;  * the zone's list of enemies spawns them as far as the margins (bank 4 $80D8);
;  * an enemy that spawns in a margin sleeps there (drawn, its routine not run, in grey with the
;    tint) until it comes onto the original screen (option margin_freeze, margin_freeze_tint);
;  * an object's terrain past the screen's columns is read from the zone's map in PRG-ROM (the
;    game keeps it in a ring of two screens, which a margin past 16 pixels aliases);
;  * the player's thrown crates (behaviours 01, 3A, 60) live and hit within the margins, unless
;    chip_attacks_4_3 keeps them to the original screen;
;  * a flyer the game sends back in at the screen's right edge (behaviour 0A) comes in at the wide
;    view's edge (margin_edge_spawns);
;  * the camera is reported at the main loop's wait (the component smooth_scroll).
;
; Chip and Dale (slots 0 and 1) keep the original screen. With a margin of 0, or with
; margin_enemies off, every routine does what the code it replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, rust/docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 3 high bytes kept
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS2   = EXT + $01D    ; R: their bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n; + 4 n + 1: its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_INVINCIBLE  = $02           ; a testing aid (a component of its own)
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported (a component of its own)
OPT_ENEMIES     = $10           ; objects in the margins (off: the original's edges)
OPT_FREEZE      = $20           ; enemies that spawn in a margin sleep there
OPT_TINT        = $40           ; the sleeping enemies in grey
OPT_ATTACKS_4_3 = $80           ; the thrown crates kept to the original screen
OPT2_EDGE       = $01           ; (bit 8) the edge spawns at the wide view's edge
OPT2_RESERVE    = $02           ; (bit 9) the reserve: extra objects for the margins' enemies

MAX_MARGIN      = 248           ; the most the extension shows sprites in
.ifdef PARITY
OVERCLOCK_LINES = 0             ; a test build: the game's own CPU time, for RAM comparisons
.else
OVERCLOCK_LINES = 64            ; pays for the hack's work and the objects of the margins
.endif
NO_SLOWDOWN_LINES = 255
DESPAWN         = 96            ; the game's: an object is removed 96 pixels past the screen
SHOW            = 16            ; an object is shown that far past its margin (its sprites)

; Variables in the extension's RAM (EXT + $200 to EXT + $2FF).
WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; the margin the enemies spawn and live in (0: the option off)
WV_MWEAP        = EXT + $202    ; the margin the thrown crates live in (0: kept to 4:3)
WV_FREEZE       = EXT + $203    ; non-zero: enemies that spawn in a margin sleep (option)
WV_TINT_ON      = EXT + $204    ; non-zero: the sleeping enemies in grey (option)
WV_EDGE         = EXT + $205    ; non-zero: edge spawns at the wide view's edge (option)
WV_T0           = EXT + $206    ; scratch
WV_T1           = EXT + $207
WV_T2           = EXT + $208
WV_T3           = EXT + $209
WV_SAVEY        = EXT + $20A
WV_ZP0          = EXT + $20B    ; the zero page pointer the terrain read borrows, kept
WV_ZP1          = EXT + $20C
WV_BANK         = EXT + $20D    ; the PRG bank the terrain read found mapped
WV_CAM_PREV     = EXT + $20E    ; the smooth scrolling: the camera x and Chip's last frame
WV_PX_PREV      = EXT + $20F
WV_TINTED       = EXT + $210    ; non-zero: sprites were flagged grey since the pages were cleared
WV_SPW_LO       = EXT + $211    ; the spawn window's width: 256 + 2 WV_MOBJ
WV_SPW_HI       = EXT + $212
WV_SCREEN       = EXT + $213    ; the terrain read: the cell's screen
WV_SAVEX        = EXT + $214
WV_RELHI        = EXT + $220    ; + slot: high byte of the object's screen x, this frame
WV_ASLEEP       = EXT + $230    ; + slot: non-zero while the enemy sleeps in a margin
WV_ASLEEPB      = EXT + $240    ; + slot: its behaviour and type when it fell asleep
WV_ASLEEPT      = EXT + $250
WV_FAR          = EXT + $260    ; + slot: the game moved it 256 pixels left to be rid of it
WV_CLASSM       = EXT + $270    ; + slot: the margin it lives in, this frame
; The reserve (margin_reserve): RS_MAX objects past the game's slots. Field k of entry n at
; RS_F + 16 k + n: k 0-31 the slot's $0400-$05F0, 32-37 the hack's marks above.
RS_MAX          = 16
RS_FIELDS       = 38
RS_USED         = EXT + $280    ; + entry: non-zero in use
WV_RES          = EXT + $290    ; non-zero: the reserve on (with the enemies' margin)
WV_RI           = EXT + $291    ; the entry at hand
WV_LENT         = EXT + $292    ; non-zero: slot 15 lent, its object in WV_SAVE
WV_TORES        = EXT + $293    ; non-zero: the spawn at hand goes to the reserve
WV_PCL          = EXT + $294    ; the camera of the last frame (across, down): the reserve
WV_PCH          = EXT + $295    ; emptied on a jump
WV_PROW         = EXT + $296
WV_RSANY        = EXT + $297    ; non-zero: an entry went in since the last emptying
WV_HAND         = EXT + $298
WV_SV4D         = EXT + $299    ; the routines' loop's and the screen test's indexes, kept
WV_SV96         = EXT + $29A
WV_SY           = EXT + $29B
RS_F            = EXT + $300    ; 38 fields x 16 ($3300-$355F)
WV_SAVE         = EXT + $560    ; slot 15's 38 fields while lent

; The game.
OAM             = $0200
CAM_LO          = $FC           ; the camera across: pixel and screen column
CAM_HI          = $FD
CAM_Y           = $FA           ; down: line (0-239) and screen row
CAM_YH          = $FB
GRID            = $32           ; the zone's map: screens of its cells (pointer)
WIDTH           = $2E           ; screens across
TILE_BANK       = $36           ; the zone's tile bank
PRG_BANK        = $F1           ; the bank the game has mapped at $8000
DRAW_SLOT       = $96           ; bank 5's object loop: the slot being drawn
OBJ_FLAGS       = $0400         ; + slot: bit 7 on the screen, bit 4 world placed
OBJ_TYPE        = $0420         ; + slot: its sprite type
OBJ_SX          = $0450         ; + slot: its screen x (8-bit)
OBJ_X_FRAC      = $0470         ; + slot: its x fraction
OBJ_STATUS      = $04D0         ; + slot: bit 7 alive, bits 0-3 its routine's step
OBJ_BEHAV       = $04E0         ; + slot: its behaviour (routine)
OBJ_X           = $04F0         ; + slot: its x, pixel and screen column
OBJ_XH          = $0500
ROUTINE_ONE     = $8004         ; bank 6: the routines' loop at slot $4D (X), on to slot 16
SCREEN_ONE      = $802F         ; bank 5: one object's screen test and sprites (X, $96)
SPAWN_INTO      = $8125         ; bank 4: an entry made into slot X (Y the entry)

; The game's routines.
BANK_SWITCH     = $FF53         ; maps PRG bank A at $8000 (keeps it in $F1)
FRAME_WAIT      = $FF04         ; the frame's wait (the main loop's call, $C845)
DESPAWN_SLOT    = $807A         ; bank 5: an object off the screen too far: removed (or kept)
HIDE_SLOT       = $80B1         ; bank 5: an object off the screen: bit 7 cleared, not drawn
TERRAIN_RING    = $EBC4         ; the terrain read from the ring ($0600)
CRATE_HIT       = $F977         ; object X hit by a thrown crate: carry clear (Y the crate)
BLOCKS          = $B6E0         ; bank $36: block b's four metatiles
METATILE_TYPE   = $BEE0         ; bank $36: metatile m's terrain (high nibble) and palette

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
    LDA     WIDE_OPTIONS                ; objects in the margins, or at the original edges
    AND     #OPT_ENEMIES
    BEQ     @objects
    LDA     WV_M
@objects:
    STA     WV_MOBJ
    BEQ     @weapons                    ; the crates in the margins, unless kept to 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     @weapons
@reach:
    LDA     WV_MOBJ
@weapons:
    STA     WV_MWEAP
    LDA     WV_MOBJ                     ; the spawn window: 256 + 2 M wide
    ASL     A
    STA     WV_SPW_LO
    LDA     #$01
    ADC     #$00
    STA     WV_SPW_HI
    LDA     WIDE_OPTIONS                ; enemies asleep in the margins, in grey
    AND     #OPT_FREEZE
    STA     WV_FREEZE
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    STA     WV_TINT_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_EDGE
    STA     WV_EDGE
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #$0A                        ; sprites free of the extents, high bytes kept (every
    STA     WIDE_LAYOUT                 ; sprite placed gets one); no second sprite page
    LDA     WIDE_OPTIONS
    AND     #OPT_NO_SLOWDOWN
    BEQ     @normal
    LDA     #NO_SLOWDOWN_LINES
    BNE     @overclock
@normal:
    LDA     #OVERCLOCK_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    JMP     reserve_check

; The sprites' clear ($C229, in place of LDA #$F8 / STA $0200,X ... RTS; X the first sprite the
; frame's objects take): the settings, once a frame, the game's sprites from X hidden, every high
; byte (and every flag, when some were set) cleared.
wide_clear_oam:
    JSR     wide_settings
    LDA     #$F8
@game:
    STA     OAM,x
    INX
    INX
    INX
    INX
    BNE     @game
    LDA     #$00
@both:
    STA     WIDE_SPRHI,x
    INX
    INX
    INX
    INX
    BNE     @both
    LDA     WV_TINTED                   ; the sprites' flags (bit 0: grey), when some were set
    BEQ     @rts
    LDA     #$00
    STA     WV_TINTED
@tinted:
    STA     WIDE_SPRHI + 1,x
    INX
    INX
    INX
    INX
    BNE     @tinted
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The margin object X lives in (A, Z when 0: the original's bounds): none for Chip and Dale and
; for an object the game sent away 256 pixels; the crates' for the thrown crates; the enemies'
; for the rest. Kept in WV_CLASSM for its sprites.
wide_class:
    CPX     #$02
    BCC     @none
    LDA     WV_FAR,x
    BNE     @none
    LDA     OBJ_BEHAV,x
    CMP     #$01
    BEQ     @weapon
    CMP     #$3A
    BEQ     @weapon
    CMP     #$60
    BEQ     @weapon
    LDA     WV_MOBJ
    STA     WV_CLASSM,x
    RTS
@weapon:
    LDA     WV_MWEAP
    STA     WV_CLASSM,x
    RTS
@none:
    LDA     #$00
    STA     WV_CLASSM,x
    RTS

; The object loop's screen test (bank 5 $8039, in place of "x - camera, its high byte not 0:
; off the screen"; X the slot): returns (on to the vertical test) when object X shows, its screen
; x low byte in $0450 as the game's; else removes it past the margin's 96 pixels or hides it, and
; returns from the object's routine.
wide_visible:
    SEC
    LDA     OBJ_X,x
    SBC     CAM_LO
    STA     OBJ_SX,x
    STA     WV_T0
    LDA     OBJ_XH,x
    SBC     CAM_HI
    STA     WV_RELHI,x
    STA     WV_T1
    BNE     @margins
    LDA     #$00                        ; on the original screen: not sent away, awake
    STA     WV_FAR,x
    STA     WV_ASLEEP,x
    JSR     wide_class
    LDA     #$00
    RTS
@margins:
    JSR     wide_class
    BNE     @wide
    LDA     WV_T1                       ; the original's: the game's own test, carry set when
    EOR     #$80                        ; the object is right of the screen
    ASL     A
    PLA
    PLA
    JMP     $80A4
@wide:
    STA     WV_T2                       ; the margin M
    CLC                                 ; S + M + SHOW >= 0
    ADC     #SHOW
    STA     WV_T3
    LDA     #$00
    ROL     A                           ; M + SHOW's high byte
    TAY
    CLC
    LDA     WV_T0
    ADC     WV_T3
    TYA
    ADC     WV_T1
    BMI     @left
    SEC                                 ; S - 256 - M - SHOW < 0
    LDA     WV_T0
    SBC     WV_T3
    LDA     WV_T1
    SBC     #$01
    STA     WV_T3
    TYA
    EOR     #$FF                        ; the high byte's borrow: S hi - 1 - (M + SHOW) hi
    SEC
    ADC     WV_T3
    BPL     @right
    LDA     #$00                        ; shown
    RTS
@left:                                  ; removed when S + M + 96 < 0
    CLC
    LDA     WV_T2
    ADC     #DESPAWN
    STA     WV_T3
    LDA     #$00
    ROL     A
    TAY
    CLC
    LDA     WV_T0
    ADC     WV_T3
    TYA
    ADC     WV_T1
    BMI     @remove
    BPL     @hide
@right:                                 ; removed when S - 256 - M - 96 >= 0
    CLC
    LDA     WV_T2
    ADC     #DESPAWN
    STA     WV_T3
    LDA     #$00
    ROL     A
    TAY
    SEC
    LDA     WV_T0
    SBC     WV_T3
    LDA     WV_T1
    SBC     #$01
    STA     WV_T3
    TYA
    EOR     #$FF
    SEC
    ADC     WV_T3
    BPL     @remove
@hide:
    PLA
    PLA
    JMP     HIDE_SLOT
@remove:
    PLA
    PLA
    JMP     DESPAWN_SLOT

; An object placed on the screen, not in the world (bank 5 $80BA, in place of LDA $04F0,X /
; STA $0450,X; X the slot): its x is its screen x, as the game's; its sprites' high byte 0 and the
; original's bounds (a slot keeps the last object's marks).
wide_fixed:
    LDA     OBJ_X,x
    STA     OBJ_SX,x
    LDA     #$00
    STA     WV_RELHI,x
    STA     WV_CLASSM,x
    STA     WV_ASLEEP,x
    RTS

; A sprite's x (bank 5 $81B9, in place of "x = screen x + offset, hidden when it wraps"; X the
; sprite in OAM, Y the offset's place, ($05),Y its offset, $13 the object's screen x, $96 the
; slot): the 16-bit x, its high byte to the extension; carry set when the sprite is past the
; object's margin (hidden by the game's code), clear when shown.
wide_spr_x:
    STY     WV_SAVEY
    LDY     DRAW_SLOT
    LDA     WV_RELHI,y
    STA     WV_T1
    LDA     WV_CLASSM,y
    STA     WV_T2
    LDA     WV_ASLEEP,y
    AND     WV_TINT_ON
    STA     WV_T3
    LDY     WV_SAVEY
    LDA     ($05),y                     ; the offset, signed
    STA     WV_T0
    CLC
    ADC     $13
    STA     OAM + 3,x
    LDA     WV_T0
    BPL     @plus
    LDA     #$FF
    BNE     @high
@plus:
    LDA     #$00
@high:
    ADC     WV_T1
    STA     WV_T1                       ; the x's high byte
    LDA     WV_T2
    BNE     @wide
    LDA     WV_T1                       ; the original's: on the screen only
    BNE     @hidden
    BEQ     @shown
@wide:
    CLC                                 ; x + M >= 0
    LDA     OAM + 3,x
    ADC     WV_T2
    LDA     WV_T1
    ADC     #$00
    BMI     @hidden
    SEC                                 ; x - 256 - M < 0
    LDA     OAM + 3,x
    SBC     WV_T2
    LDA     WV_T1
    SBC     #$01
    BPL     @hidden
@shown:
    LDA     WV_T1
    STA     WIDE_SPRHI,x
    LDA     WV_T3
    BEQ     @clear
    LDA     #$01                        ; asleep: grey
    STA     WIDE_SPRHI + 1,x
    STA     WV_TINTED
@clear:
    CLC
    RTS
@hidden:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; The zone list's spawn window (bank 4 $80D8, in place of "x - camera, its high byte not 0: not
; on the screen"; Y the entry): the entry's x into $00/$01 as the game's; Z set when it is within
; the margins (on to the vertical test), clear when not.
wide_spawn_x:
    LDA     ($72),y
    STA     $00
    LDA     ($74),y
    STA     $01
    SEC                                 ; x - camera + M
    LDA     $00
    SBC     CAM_LO
    STA     WV_T0
    LDA     $01
    SBC     CAM_HI
    STA     WV_T1
    CLC
    LDA     WV_T0
    ADC     WV_MOBJ
    STA     WV_T0
    LDA     WV_T1
    ADC     #$00
    BMI     @out
    STA     WV_T1
    LDA     WV_T0                       ; within when below 256 + 2 M
    CMP     WV_SPW_LO
    LDA     WV_T1
    SBC     WV_SPW_HI
    BCS     @out
    LDA     #$00
    RTS
@out:
    LDA     #$01
    RTS

; The end of a spawn (bank 4 $818F, in place of JSR $F31D; X the slot): the game's call, then
; the enemy asleep when it spawned off the original screen (option margin_freeze), and not sent
; away.
wide_spawned:
    JSR     wide_spawned_marks
    JMP     reserve_made
wide_spawned_marks:
    JSR     $F31D
    LDA     #$00
    STA     WV_FAR,x
    STA     WV_ASLEEP,x
    LDA     WV_FREEZE
    BEQ     @rts
    SEC
    LDA     OBJ_X,x
    SBC     CAM_LO
    LDA     OBJ_XH,x
    SBC     CAM_HI
    BEQ     @rts
    LDA     #$01
    STA     WV_ASLEEP,x
    LDA     OBJ_BEHAV,x
    STA     WV_ASLEEPB,x
    LDA     OBJ_TYPE,x
    STA     WV_ASLEEPT,x
@rts:
    RTS

; The objects' routines (bank 6 $8004, in place of LDA $04D0,X / BPL next; X the slot): carry set
; when object X does not run this frame (dead, or asleep), clear when it does. An asleep enemy
; still is the one that fell asleep (its routine never ran: its step 0, behaviour and type the
; same), else it wakes.
wide_awake:
    LDA     OBJ_STATUS,x
    BPL     @dead
    LDA     WV_ASLEEP,x
    BEQ     @run
    LDA     WV_FREEZE
    BEQ     @wake
    LDA     OBJ_STATUS,x
    AND     #$0F
    BNE     @wake
    LDA     OBJ_BEHAV,x
    CMP     WV_ASLEEPB,x
    BNE     @wake
    LDA     OBJ_TYPE,x
    CMP     WV_ASLEEPT,x
    BNE     @wake
    JSR     CRATE_HIT                   ; a crate thrown at it wakes it (its routine then takes
    BCC     @wake                       ; the hit)
    SEC
    RTS
@wake:
    LDA     #$00
    STA     WV_ASLEEP,x
@run:
    CLC
    RTS
@dead:
    LDA     #$00
    STA     WV_ASLEEP,x
    STA     WV_FAR,x
    SEC
    RTS

; An object sent away (bank 6 $8EA4 and $9124, in place of LDA $FD / STA $0500,X / DEC $0500,X /
; RTS): the game's move 256 pixels left of the camera's screen, and the object back to the
; original's bounds (else it would show in the left margin).
wide_far_left:
    LDA     CAM_HI
    STA     OBJ_XH,x
    DEC     OBJ_XH,x
    LDA     #$01
    STA     WV_FAR,x
    RTS

; A flyer sent back in at the screen's right edge (bank 6 $959C, in place of x = camera + 240):
; at the wide view's edge with the option, less its 16 pixels.
wide_edge_right:
    LDA     WV_EDGE
    BEQ     @game
    LDA     WV_MOBJ
@game:
    CLC
    ADC     #$F0
    STA     WV_T0
    LDA     #$00
    ROL     A
    STA     WV_T1
    CLC
    LDA     CAM_LO
    ADC     WV_T0
    STA     OBJ_X,x
    LDA     CAM_HI
    ADC     WV_T1
    STA     OBJ_XH,x
    RTS

; ---------------------------------------------------------------------------- ;
; An object's terrain ($EBC0, in place of LDA $03 / AND #$01; $03:$06 the world x, $08 the
; screen row and $07 the line of the point): the game's ring of two screens ($0600) for a point
; on the camera's screen; past it, with the margins, the zone's map in PRG-ROM, as the game
; builds the ring from it (the metatile's terrain, the high nibble of $BEE0 + m). Returns as the
; game's read does, A the terrain (0: none).
wide_terrain:
    LDA     WV_M
    BEQ     @ring
    SEC
    LDA     $06
    SBC     CAM_LO
    LDA     $03
    SBC     CAM_HI
    BNE     wide_map_terrain
@ring:
    LDA     $03
    AND     #$01
    JMP     TERRAIN_RING

wide_map_none:
    LDA     #$00
    RTS

wide_map_terrain:
    LDA     $03                         ; the cell: row x width + column, on the map
    CMP     WIDTH
    BCS     wide_map_none
    LDY     $08
    LDA     #$00
    CLC
@row:
    DEY
    BMI     @cell
    ADC     WIDTH
    BCC     @row
    BCS     wide_map_none
@cell:
    ADC     $03
    BCS     wide_map_none
    TAY
    LDA     (GRID),y                    ; its screen (0: none)
    BEQ     wide_map_none
    STA     WV_SCREEN
    STX     WV_SAVEX
    LDA     $0A                         ; the pointer borrowed
    STA     WV_ZP0
    LDA     $0B
    STA     WV_ZP1
    LDA     PRG_BANK
    STA     WV_BANK
    LDA     TILE_BANK                   ; the layouts: bank 0, or 1 from tile bank 6
    CMP     #$06
    LDA     #$00
    ROL     A
    CMP     PRG_BANK
    BEQ     @layout
    JSR     BANK_SWITCH
@layout:
    LDX     WV_SCREEN                   ; $8000 + 64 (screen - 1) + 8 (y / 32) + x / 32
    DEX
    TXA
    LSR     A
    LSR     A
    ORA     #$80
    STA     $0B
    TXA
    ROR     A                           ; (screen - 1) & 3, to bits 6-7
    ROR     A
    ROR     A
    AND     #$C0
    STA     $0A
    LDA     $07
    LSR     A
    LSR     A
    AND     #$38
    ORA     $0A
    STA     $0A
    LDA     $06
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    ORA     $0A
    STA     $0A
    LDY     #$00
    LDA     ($0A),y                     ; the block
    STA     WV_T0
    LDA     TILE_BANK
    CMP     PRG_BANK
    BEQ     @blocks
    JSR     BANK_SWITCH
@blocks:
    LDA     WV_T0                       ; $B6E0 + 4 block + quarter
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    CLC
    ADC     #>BLOCKS
    STA     $0B
    LDA     WV_T0
    ASL     A
    ASL     A
    CLC
    ADC     #<BLOCKS
    STA     $0A
    BCC     :+
    INC     $0B
:   LDA     $07                         ; the quarter: bottom half 2, right half 1
    AND     #$10
    LSR     A
    LSR     A
    LSR     A
    STA     WV_T1
    LDA     $06
    AND     #$10
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    ORA     WV_T1
    TAY
    LDA     ($0A),y                     ; the metatile
    TAY
    LDA     METATILE_TYPE,y
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    STA     WV_T0
    LDA     WV_ZP0
    STA     $0A
    LDA     WV_ZP1
    STA     $0B
    LDA     WV_BANK
    CMP     PRG_BANK
    BEQ     @done
    JSR     BANK_SWITCH
@done:
    LDX     WV_SAVEX
    LDA     WV_T0
    RTS

; ---------------------------------------------------------------------------- ;
; The main loop's wait ($C845, in place of JSR $FF04; the component smooth_scroll): the camera
; across reported, with Chip's x fraction when the screen moved with him.
wide_smooth:
    LDA     CAM_LO
    STA     REPORT + 1
    LDA     CAM_HI
    STA     REPORT + 2
    LDA     CAM_LO                      ; the camera's move this frame
    SEC
    SBC     WV_CAM_PREV
    BEQ     @still
    STA     WV_T1
    LDA     OBJ_X                       ; Chip's
    SEC
    SBC     WV_PX_PREV
    CMP     WV_T1
    BNE     @still
    LDA     OBJ_X_FRAC
    JMP     @fraction
@still:
    LDA     #$00
@fraction:
    STA     REPORT + 3
    LDA     #$03
    STA     REPORT
    LDA     CAM_LO
    STA     WV_CAM_PREV
    LDA     OBJ_X
    STA     WV_PX_PREV
    JMP     FRAME_WAIT

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the main loop's test of Start ($C77B, in place of
; LDA $14 / AND #$10). Select in the pause ($98 set) ends the zone as its boss's fall does ($6D
; at 1: the game's own end of a zone at $C879, the zone marked done, its scene, the map) and ends
; the pause (A as Start's).
wide_select:
    LDA     $98
    BEQ     @plain
    LDA     $14
    AND     #$20
    BEQ     @plain
    LDA     #$01
    STA     $6D
    LDA     $14                         ; Select taken: the loop's own use of it ($C79C, $8900)
    AND     #$DF                        ; does not see it this frame
    STA     $14
    LDA     #$10
    RTS
@plain:
    LDA     $14
    AND     #$10
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, with the enemies' margin): objects past the game's 11 enemy slots,
; so that the margins' enemies never take the slots the game's own spawns at the screen's edge
; need. An entry of a margin finding fewer than two free slots is made by the game in slot 15
; lent and kept in the reserve. Each frame each entry takes its turn in slot 15 (lent when not
; free): its routine and the rangers' touch (bank 6 $8004 for that slot alone), then its screen
; test and sprites (bank 5 $802F); on the original screen with a free slot it goes there.

.macro RS_FIELD k, op
.if k < 32
    op      $040F + 16 * k
.else
    op      WV_RELHI + 15 + 16 * (k - 32)
.endif
.endmacro

; Emptied while it is off, when the camera jumps 64 pixels or more across or changes its screen
; row. From wide_settings (X kept for the sprites' clear).
reserve_check:
    LDA     WV_MOBJ
    BEQ     @off
    LDA     WIDE_OPTIONS2
    AND     #OPT2_RESERVE
@off:
    STA     WV_RES
    ORA     WV_RSANY
    BEQ     @rts
    STX     WV_SAVEX
    LDA     WV_RES
    BEQ     @empty
    LDA     $FB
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
    LDA     $FB
    STA     WV_PROW
    LDX     WV_SAVEX
@rts:
    RTS

; C set, Y a free entry, when the reserve is on with room.
reserve_room:
    LDA     WV_RES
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

; Slot 15 into entry WV_RI, entry WV_RI into slot 15.
copy_out:
    LDY     WV_RI
.repeat RS_FIELDS, k
    RS_FIELD k, LDA
    STA     RS_F + 16 * k,y
.endrepeat
    RTS

copy_in:
    LDY     WV_RI
.repeat RS_FIELDS, k
    LDA     RS_F + 16 * k,y
    RS_FIELD k, STA
.endrepeat
    RTS

; Slot 15 lent: its object kept aside (the slot free), given back.
lend_fifteen:
    LDA     WV_LENT
    BEQ     @lend
    RTS
@lend:
.repeat RS_FIELDS, k
    RS_FIELD k, LDA
    STA     WV_SAVE + k
.endrepeat
    LDA     #$00
    STA     OBJ_STATUS + 15
    LDA     #$01
    STA     WV_LENT
    RTS

back_fifteen:
    LDA     WV_LENT
    BNE     @back
    RTS
@back:
.repeat RS_FIELDS, k
    LDA     WV_SAVE + k
    RS_FIELD k, STA
.endrepeat
    LDA     #$00
    STA     WV_LENT
    RTS

; The spawn's search of a live object of the entry (bank 4 $80FA, in place of LDX #$0F / TYA):
; an entry alive in the reserve is alive, nothing made (out of $80FA).
wide_dup:
    LDA     WV_RES
    BEQ     @game
    LDX     #RS_MAX - 1
@look:
    LDA     RS_USED,x
    BEQ     @next
    TYA
    CMP     RS_F + 16 * $19,x           ; its $0590 (the list entry)
    BEQ     @alive
@next:
    DEX
    BPL     @look
@game:
    LDX     #$0F
    TYA
    RTS
@alive:
    PLA
    PLA
    RTS

; The spawn's free slot (bank 4 $8118, in place of the search of slots 15-6, JMP here): an entry
; of a margin with fewer than two free slots goes to the reserve when it has room (slot 15 lent);
; else the game's search (none: out of $80FA).
wide_free:
    LDA     WV_RES
    BEQ     @game
    SEC                                 ; in a margin? ($01:$00 its x)
    LDA     $00
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @game
    LDA     #$00
    STA     WV_T0
    LDX     #$0F
@count:
    LDA     OBJ_STATUS,x
    BMI     @taken
    INC     WV_T0
@taken:
    DEX
    CPX     #$05
    BNE     @count
    LDA     WV_T0
    CMP     #$02
    BCS     @game
    STY     WV_SY
    JSR     reserve_room
    LDY     WV_SY
    BCC     @game
    JSR     lend_fifteen
    LDA     #$01
    STA     WV_TORES
    LDX     #$0F
    JMP     SPAWN_INTO
@game:
    LDX     #$0F
@look:
    LDA     OBJ_STATUS,x
    BPL     @free
    DEX
    CPX     #$05
    BNE     @look
    RTS
@free:
    JMP     SPAWN_INTO

; After wide_spawned: an entry made for the reserve goes there, slot 15 given back.
reserve_made:
    LDA     WV_TORES
    BEQ     @rts
    LDA     #$00
    STA     WV_TORES
    JSR     reserve_room
    STY     WV_RI
    LDA     #$01
    STA     RS_USED,y
    STA     WV_RSANY
    JSR     copy_out
    LDA     #$00
    STA     OBJ_STATUS + 15
    JSR     back_fifteen
    LDX     #$0F
@rts:
    RTS

; One entry's turn in slot 15 (lent when it is not free): copied in.
turn_begin:
    LDA     OBJ_STATUS + 15
    BPL     @free
    JSR     lend_fifteen
@free:
    JMP     copy_in

; After a turn: gone (the entry free), else back into it; slot 15 as it was.
turn_end:
    LDA     OBJ_STATUS + 15
    BMI     @alive
    LDY     WV_RI
    LDA     #$00
    STA     RS_USED,y
    BEQ     @slot
@alive:
    JSR     copy_out
@slot:
    LDA     #$00
    STA     OBJ_STATUS + 15
    JMP     back_fifteen

; The objects' routines (the gameplay loop's JSR $8000 of bank 6, $C7F5): the game's, then each
; entry's routine and touch in slot 15; on the original screen with a free slot it stays in one.
wide_routines:
    JSR     $8000
    LDA     WV_RES
    BNE     @on
    RTS
@on:
    LDA     $4D
    STA     WV_SV4D
    LDA     #$00
    STA     WV_RI
@entry:
    LDY     WV_RI
    LDA     RS_USED,y
    BEQ     @next
    JSR     turn_begin
    LDX     #$0F
    STX     $4D
    JSR     ROUTINE_ONE
    LDA     OBJ_STATUS + 15
    BPL     @end
    SEC                                 ; on the original screen?
    LDA     OBJ_X + 15
    SBC     CAM_LO
    LDA     OBJ_XH + 15
    SBC     CAM_HI
    BNE     @end
    LDA     WV_LENT
    BEQ     @stays
    LDX     #$0E                        ; a free slot of 14-6
@free:
    LDA     OBJ_STATUS,x
    BPL     @hand
    DEX
    CPX     #$05
    BNE     @free
    BEQ     @end
@hand:
    STX     WV_HAND
    JSR     copy_out
    LDX     WV_HAND
    JSR     entry_to
@stays:
    LDY     WV_RI
    LDA     #$00
    STA     RS_USED,y
    LDA     WV_LENT
    BEQ     @next
    JSR     back_fifteen
    JMP     @next
@end:
    JSR     turn_end
@next:
    INC     WV_RI
    LDA     WV_RI
    CMP     #RS_MAX
    BCS     @done
    JMP     @entry
@done:
    LDA     WV_SV4D
    STA     $4D
    RTS

; Entry WV_RI into slot X.
entry_to:
    LDY     WV_RI
.repeat RS_FIELDS, k
    LDA     RS_F + 16 * k,y
.if k < 32
    STA     $0400 + 16 * k,x
.else
    STA     WV_RELHI + 16 * (k - 32),x
.endif
.endrepeat
    RTS

; The objects' screen test and sprites (the gameplay loop's JSR $8000 of bank 5, $C837): the
; game's, then each entry's in slot 15 (removed past the margins as the game removes one).
wide_screen:
    JSR     $8000
    LDA     WV_RES
    BNE     @on
    RTS
@on:
    LDA     $96
    STA     WV_SV96
    LDA     #$00
    STA     WV_RI
@entry:
    LDY     WV_RI
    LDA     RS_USED,y
    BEQ     @next
    JSR     turn_begin
    LDX     #$0F
    STX     $96
    LDA     OBJ_STATUS + 15
    BPL     @end
    JSR     SCREEN_ONE
@end:
    JSR     turn_end
@next:
    INC     WV_RI
    LDA     WV_RI
    CMP     #RS_MAX
    BCC     @entry
    LDA     WV_SV96
    STA     $96
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the Chip 'n Dale Rescue Rangers (USA) widescreen hack pack.

Usage: python -I tools/build.py <Chip 'n Dale Rescue Rangers (USA) or (Europe).nes> --pack <out.zxpk>

From the European ROM, its pack, PAL: the same code at the same places (its banks differ in data
only, and in bank 4's table of the spawn lists' pointers), so the same hack built and checked
against that ROM. Chip to Dale no Daisakusen (Japan) and the Disney Afternoon Collection's ROM
(World), NTSC with the same code, take the USA pack by its signatures.

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): src/wide.s assembled for $2000 (ca65 + ld65, run
through WSL when not on the PATH), the zone fantôme, which Zaxnes shows to instruction fetches
only from power-on, the extension's registers and RAM at $3000-$3FFF (widescreen MMC5); the hooks
as a 16 KiB bank and a CPU address each, checked by Zaxnes before it applies them, the ROM keeping
its size. MMC1. The widescreen is in two groups: "core" (Base: the settings, the sprites' 16-bit
x, the objects shown and removed within the margins, the objects the game sends away) and
"enemies" (needing it: the zone list's spawn window, the enemies asleep in the margins, the terrain
past the screen, the flyers sent back at the edge), with checks of the game's code the hack relies
on.
"invincible" and "smooth_scroll" are components of their own, applied while their option is on,
with or without the widescreen.

The margins' background is Zaxnes' margin decoder's (rust/crates/zax-nes/src/wide_decode/
chipndale.rs), which needs no pack.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x8BF29CB6
EUROPE_CRC = 0x84F7FC31
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
CHR_SIZE = 16 * 0x2000
FIXED = 7
PACK_START = 0x2000             # the pack's code: the zone fantôme, below the extension at $3000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(op, at, target):
    """A branch at `at` to `target`."""
    offset = target - (at + 2)
    assert -128 <= offset < 128, hex(at)
    return bytes([op, offset & 0xFF])


BCS, BCC, BNE = 0xB0, 0x90, 0xD0


def hooks(sym):
    """The patches: (group, bank, address, original bytes, new bytes); bank 7 is the fixed one."""
    out = []

    def put(group, bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((group, bank, address, original, new))

    # Core. The sprites' clear: the settings once a frame, the high bytes and flags cleared.
    put('core', FIXED, 0xC229, 'a9 f8 9d 00 02 e8 e8 e8 e8 d0 f7 60', jmp(sym['wide_clear_oam']))
    # The object loop's screen test: shown within the margins, removed past them.
    put('core', 5, 0x8039, 'bd f0 04 38 e5 fc 9d 50 04 bd 00 05 e5 fd d0 5b',
        jsr(sym['wide_visible']))
    # An object placed on the screen: its sprites' high byte 0.
    put('core', 5, 0x80BA, 'bd f0 04 9d 50 04', jsr(sym['wide_fixed']))
    # The sprite loop: a sprite's 16-bit x.
    put('core', 5, 0x81B9, 'a5 13 18 71 05 9d 03 02 b1 05 30 04 90 04 b0 10 90 0e',
        jsr(sym['wide_spr_x']) + branch(BCS, 0x81BC, 0x81D9) + branch(BCC, 0x81BE, 0x81CB))
    # The objects the game sends 256 pixels left to be rid of them, which the core's wider bounds
    # would keep in the left margin.
    put('core', 6, 0x8EA4, 'a5 fd 9d 00 05 de 00 05 60', jmp(sym['wide_far_left']))
    put('core', 6, 0x9124, 'a5 fd 9d 00 05 de 00 05 60', jmp(sym['wide_far_left']))
    # Enemies. The zone list's spawn window, the end of a spawn.
    put('enemies', 4, 0x80D8, 'b1 72 85 00 38 e5 fc b1 74 85 01 e5 fd d0 12',
        jsr(sym['wide_spawn_x']) + branch(BNE, 0x80DB, 0x80F9))
    put('enemies', 4, 0x818F, '20 1d f3', jsr(sym['wide_spawned']))
    # The reserve (margin_reserve): the spawn's search of a live object and of a free slot, the
    # objects' routines and screen test (the gameplay loop's calls of banks 6 and 5).
    put('enemies', 4, 0x80FA, 'a2 0f 98', jsr(sym['wide_dup']))
    put('enemies', 4, 0x8118, 'a2 0f bd d0 04 10 06 ca e0 05 d0 f6 60', jmp(sym['wide_free']))
    put('enemies', FIXED, 0xC7F5, '20 00 80', jsr(sym['wide_routines']))
    put('enemies', FIXED, 0xC837, '20 00 80', jsr(sym['wide_screen']))
    # The objects' routines: an asleep enemy's not run.
    put('enemies', 6, 0x8004, 'bd d0 04 10 79', jsr(sym['wide_awake']) + branch(BCS, 0x8007, 0x8082))
    # The terrain past the camera's screen, from the map.
    put('enemies', FIXED, 0xEBC0, 'a5 03 29 01', jmp(sym['wide_terrain']))
    # A flyer sent back in at the right edge (behaviour 0A).
    put('enemies', 6, 0x959C, 'a5 fc 18 69 f0 9d f0 04 a5 fd 69 00 9d 00 05',
        jsr(sym['wide_edge_right']))
    # The main loop's wait: the camera reported (smooth scrolling, a component of its own).
    put('smooth_scroll', FIXED, 0xC845, '20 04 ff', jsr(sym['wide_smooth']))
    # Level select: the main loop's test of Start; Select in the pause ends the zone ($6D).
    put('level_select', FIXED, 0xC77B, 'a5 14 29 10', jsr(sym['wide_select']))
    # Invincibility: an enemy's touch, the hurting tiles (falling still kills).
    put('invincible', 6, 0x8046, 'a9 09 99 54 00', jmp(0x8082))
    put('invincible', FIXED, 0xC961, 'a9 09 95 54 4c 5e d0', jmp(0xC968))
    put('invincible', FIXED, 0xCAEE, 'a9 09 95 54 4c 5e d0', jmp(0xCAF5))
    return out


# The game's code the hack's code relies on, by group: (bank, address, length), checked by Zaxnes
# to be the reference ROM's bytes. Core: the object loop's removal and hiding the hack jumps to
# (bank 5 $807A-$80B9). Enemies: the ring's terrain read wide_terrain goes on to ($EBC4-$EBF9),
# the bank switch, the spawn's last call and the crates' hit test the hack makes ($FF53, $F31D,
# $F977).
CHECKS = {
    'core': [(5, 0x807A, 0x40)],
    'enemies': [(FIXED, 0xEBC4, 0x36), (FIXED, 0xFF53, 0x1D), (FIXED, 0xF31D, 0x0B),
                (FIXED, 0xF977, 0x7B), (6, 0x8009, 0x85), (5, 0x802F, 0x0A), (4, 0x8125, 0x6A)],
}


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble():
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
    defines = [flag for symbol in os.environ.get('WIDE_DEFINES', '').split(',') if symbol
               for flag in ('-D', symbol)]
    subprocess.run(tool('ca65') + ['-g'] + defines + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')),
                                   '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out, europe=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    code, sym = assemble()
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name = "Chip 'n Dale Rescue Rangers (Europe)" if europe else "Chip 'n Dale Rescue Rangers (USA)"
    pack = hackpack.Pack(f'{name} widescreen', code[:used], region='pal' if europe else 'ntsc',
                         mappers=(1,))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'smooth_scroll': pack.component('smooth_scroll').group(
            'smooth_scroll', label='Smooth scrolling (from game RAM)',
            label_fr='Défilement lissé (RAM du jeu)'),
        'invincible': pack.component('invincible').group('invincible', label='Invincible',
                                                         label_fr='Invincible'),
        'level_select': pack.component('level_select').group(
            'level_select', label='Level select (pause, then Select: the zone ends)',
            label_fr='Sélecteur de niveau (pause, puis Select : fin de la zone)'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(bank, address, length)
    for group, bank, address, original, new in hooks(sym):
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
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:header + PRG_SIZE + CHR_SIZE])
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE_CRC), "not Chip 'n Dale Rescue Rangers (USA) or (Europe)"
    assert len(sys.argv) > 3 and sys.argv[2] == '--pack', __doc__
    pack(data, sys.argv[3], crc == EUROPE_CRC)


if __name__ == '__main__':
    main()
```
