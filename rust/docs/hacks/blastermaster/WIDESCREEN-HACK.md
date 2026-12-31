# Blaster Master (USA): the widescreen hack

This document describes completely the modification of *Blaster Master (USA)* that Zaxnes ships as
a built-in patch, the advanced mode of its widescreen. The appendices hold the new code and the
build script, which writes every hook after checking the bytes it replaces: with them the ROM can
be rebuilt identically.

The background of the margins is not the hack's work: the emulator's Blaster Master margin decoder
reads the area's map in PRG-ROM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it widens the game on
its own, the simple mode. The hack does the objects: enemies that spawn, sleep, live and show in
the margins, the way the Mega Man 2 and Metal Force hacks do them (owner request: the game stays
the original's on the original screen).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Blaster Master (USA)*, MMC1 (SxROM), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `3F0FD764` |
| Target data | CRC-32 `7F7D164F` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | PRG grown to 256 KiB (16 banks): the game's banks 0-7 where they were, the hack's code as bank 8, banks 9-14 of `$FF`, the fixed bank copied to bank 15 (Zaxnes' MMC1 fixes bank 15 modulo the bank count); hooks in banks 4, 6 and 7 (both copies of the fixed bank) |
| Patch | `blastermaster-usa-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header; the game's banks moved or copied are SourceCopy, no game data in the patch |

The code runs from the widescreen extension's PRG window at `$5800-$7FFF` (`$5007` bit 4), which
Zaxnes opens on bank 8, page 0 at power-on for this patch (`boot_window`): the game has no free
room for code that would unlock the extension.

---

**Hack pack.** Zaxnes ships this hack as hack packs (`tools/build.py <rom> --pack <out.zxpk>`,
with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md`
7.1), all from this source: `blastermaster-usa-widescreen.zxpk`, NTSC;
`blastermaster-japan-widescreen.zxpk` for Chou-Wakusei Senki MetaFight (Japan) (data CRC-32
`039B4A9C`, `-D JAPAN`); `blastermaster-europe-widescreen.zxpk` for Blaster Master (Europe)
(`8106E694`, `-D EUROPE`), PAL, with `blastermaster-europe-ntsc-widescreen.zxpk` for the ROMs of the
European code whose header says NTSC (`--ntsc`). The Japanese and European builds have the same
RAM and routines, their code laid out otherwise (the USA's bank 4 is their bank 3, and 5; their
fixed banks moved by up to 3 KiB); they start a game otherwise, so their packs have no level
selector. The packs are format 2, written by Zaxnes' shared builder (`hackpack.py`): MMC1 (and
MMC3, for the ROM hacks that put the game on it), each hook a 16 KiB bank and a CPU address with
the game's bytes it replaces, checked and applied by Zaxnes; the ROM keeps its size (no bank
added, nothing moved or copied). `src/wide.s` is assembled with `-D PACK` for `$2000`: the zone
fantôme, which Zaxnes shows to instruction fetches only from power-on, the extension unlocked;
its registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the
cartridge's), no window (`$5007` = `$02`). The code reads no data of its own (the game's data
reads at `$2000`-`$3FFF` reach the PPU). The widescreen is in groups: "core" (Base: the settings,
the position test and the sprites' copy to OAM), "enemies" (the enemies of the margins, sleeping
ones included, the hit boxes in 16 bits, the edge spawns and the slots kept), and three
components of their own, the testing aids "invincible" and "level select" and the aid
"smooth_scroll", applied while their option is on, with or without the widescreen. Checks of the
game's code the hack relies on go with them: the position test's tail and the byte that keeps the
sprites moving in OAM; an object's routine, the slot search, the sound request where the hooks go
on, the bank switch, the areas' banks and the terrain ring's base; the game's area select and a
new game's start. The hooks and options of 2026-12-24 (16-bit hit boxes, terrain window, aim,
edge spawns, slots kept, grey, the shots' option, the smooth scrolling) are the USA build's: the
Japanese and European packs keep their hooks and options as before (enemies in the margins,
asleep, the shots on the original screen). The margin decoder reads each build's area tables at their places. Over a pool of 33 ROMs
of the game (the dumps, the ROM hacks that are not combined with a translation; it has no French
translation), 26 take a whole pack and 3 all but the level selector; the others are the beta
builds, a conversion to MMC5 and a bad dump. 3000 frames of each with scripted inputs play as
without the pack. The BPS patch described here is kept to compare.

## 2. What the game does, and what changes

The game's frame ends in a wait (`$E936`: `LDA #$80 / STA $12`, then `BIT $12 / BMI` until the NMI
clears it, `$E93A`; Zaxnes' idle loop for this patch). A frame whose work does not fit misses the
next NMI's update: a lag frame.

Objects: 18 slots (`$57` the slot at hand), 0 the player (the tank, or Jason on foot), 1-7 the
shots and the like, 8-17 the enemies the area's list spawns. The object at hand is copied to
`$46-$53` (`$46` type, `$48/$49` x, `$4A/$4B` y in sixteenths of a pixel, `$53` health) while its
routine runs (`$C9A4`, by its type, called by the object loop at `$C987`). The camera is
`$1D:$1C`, `$1F:$1E`, in sixteenths of a pixel. An enemy of the list waits hidden (type 1, its
real type at `$0150 + slot`) until its place comes on the screen, then comes out (bank 6 `$8124`
in the side view, bank 4 `$8AF1` in the overhead view); one that leaves the screen hides again
(type 2) and is removed when far enough.

| Game routine | Original | Hack |
|---|---|---|
| position (`$EF2B`, also `$C0FF`) | `$3E/$3F` the screen x and y; showing when the object (`$40` x `$41`) is wholly on the screen, y within 12-227 | the same for slots 0-7; an enemy (slot 8 up) also shows with its x within `[w/2 - M, 256 - w/2 + M)`; the 16-bit screen x is kept for its sprites |
| sprites to OAM (`$EC73`) | copies the object's sprites from `$0600` to OAM from `$3D`, moving on or back every other frame (the flicker) | the same, and each sprite's high x byte to `$5100 + OAM offset`: the 16-bit x nearest the object's whose low byte is the sprite's; 0 for sprites no position test placed (the power gauges) |
| an enemy comes out (bank 6 `$8134`, bank 4 `$8B01`) | its hidden type becomes its type | in a margin, the first time (type 1), it runs `INIT_FRAMES` (4) frames to set itself up (most types change type and draw nothing at first), then sleeps: it shows, as its own routine draws it, but neither moves nor makes anything until its x reaches the original screen; awake, it stays awake |
| object loop (`$C987`) | runs the object's routine | a sleeping enemy's routine runs (it draws itself) and its 14 bytes are put back as they were; no new object (the slot search `$D7CF` finds none) and no sound (`$DECC`) meanwhile; a slot that holds another object than the one asleep there is awake |
| spawn window (`$CAA4`) | an entry of the area's list spawns within `[0, 22)` 16-pixel units of the screen's left edge, the difference masked to 7 bits | `[-K, 22 + K)`, `K = ceil(M / 16)` on each side (`K = 0` with `margin_enemies` off; the Japanese and European builds `[0, 22 + K)`) |
| a list entry's slot (`$CAD5`) | the first of slots 8-17 free; none free, the entry is marked as made (`$CAF0`) and is made no more for a while | with `margin_reserve`: an entry past `[0, 22)` takes one only when two are free (else it waits, unmarked); one within it that finds none takes the slot of a hidden enemy past the window, put back in the list (`$F8 + slot = $FF`) |
| hit boxes (`$D7A0`, `$D7A7`: slots 0-5 register theirs at `$7C + 3 slot`: x, y on the screen, the damage) | the screen x, 8-bit | the same, with the high byte of the 16-bit screen x kept (`WV_ENTH`) |
| hit tests (`$D6CD`: the object's box against every hit box; `$D71F`: against the player's) | 8-bit differences of screen x: an enemy at x 440 in a margin took the shots at x 179 | with the enemies in the margins, the x difference in 16 bits too; a sleeping enemy hit wakes (its routine goes on awake), one asleep touches nothing |
| an awake object's routine (`$C987`) | the terrain it reads is the ring at `$0500`: 17 columns of 16 pixels from the camera's (`$D2B9`: row x 17 + column masked to 5 bits), the other columns reading other cells | out of columns 1-15 (within -16 to 32), the ring's cells of the 3 x 3 blocks around it that are out of 0-16 are written from the area's map (`wide_cell`: map, block, metatile, `($27)[m]` as `$DA15` stores them, read with the area's bank `$C9F4[$14] >> 4` in place; a cache of 64 cells per area) for its routine, then put back |
| an awake enemy's aim | from the player's hit box x `$7C` less its own `$3E`, 8-bit: at x 300 the player at 144 looked to its right | while it runs, `$7C` is its `$3E` plus their 16-bit distance held to -128..127 (the hit tests use the real one) |
| the side view's insect generators (`$A29E`, x high = camera + 1 or + 15: 16 pixels in from an edge) and the overhead view's (`$B50B`) | at the screen's edges | with `margin_edge_spawns`, 16 pixels in from the wide picture's edges (`K` units out) |
| the game loop's frame wait (`$C3D5`) | | with `smooth_scroll`, the camera reported to Zaxnes: `$1D:$1C`, whole pixels (the game rounds it); when it moved as far as the player (slot 0) did, the player's fraction |
| hidden enemy's removal (bank 6 `$8141`, bank 4 `$8B0E`) | outside `[-8, 24)` 16-pixel units | outside `[-8 - K, 24 + K)` |
| damage (`$D6A2`, `$53 - $45`), hazards (bank 6 `$8605`, `$89A7`, bank 4 `$8DE6`: the health less A), overhead hit (bank 4 `$8C94`, 32 points), fall (bank 6 `$82C8`, 64 points, all past a speed of `$40`) | | none for the player (slot 0) when the option "Invincible" is on |
| new game (`$C2BC`, `LDA #$08 / STA $14`, area 1) | | with the option "Level select", the game's own area select (`$F465`: "SELECT START AREA AND PRESS START", up / down the area, Start), then the new game goes on past its opening scene (`$CDBA`, then `$C2C6`; the scene `$F5D9`, made for area 1, is skipped) |

The player (slot 0) keeps the original screen; the shots (slots 1-7) too with
`jason_attacks_4_3` on (owner request): a shot leaving it is removed as in the original. With the
option off, they show and live within the margins as the enemies do (removed at the wide
picture's edge, walls from the terrain window) and hit the enemies there. A sleeping enemy's state
is put back every frame, unless a hit box reached it.

Margin: `M = min($5002, 248)`. With `M = 0` every routine does exactly what the code it replaces
does: `K = 0`, the windows are the game's, no enemy shows or comes out off the original screen, the
hit tests are 8-bit, no terrain window. With `margin_enemies` off the same holds for the enemies
(`WV_ME = 0`), the shots' margin being `jason_attacks_4_3`'s.

Fixed on 2026-12-24 in what the hack did before (the first in every build, the others in the
USA's): the position test's right bound was compared unsigned, so an enemy left of the screen by more than `M - w/2` never showed (the left margin
showed no enemy); the 8-bit hit tests above (shots eaten on the original screen by enemies of
the right margin); awake enemies that walked into a margin read the terrain of other columns.

CPU time: 64 lines of overclock (`$5006`) pay for the hack's work and the enemies of the margins;
255 with the option "No slowdown". Measured over 1500 frames of area 1 (88-pixel margin, holding
right, before 2026-12-24): the original runs late 13 frames; the hack with 64 lines 18; with "No
slowdown" none. Since the enemies of both margins live (the left one was empty), with their
terrain window and aim: over 6000 frames of area 1 at a 128-pixel margin (right, jumping, firing),
"No slowdown" on, 29 late frames with the defaults, 93 with the enemies awake and the shots in
the margins, 1 with the enemies off (the pack before: 0; without the terrain window 11 and 1).

## 3. The extension

Set every frame at the end of the game's work (`$E936`, `LDA #$80 / STA $12` becomes
`JSR wide_frame / NOP`, which writes `$5003 = M`, `$5004 = $5005 = 0` (the nametable columns are
hidden: the decoder draws the background), `$5007 = $12` (sprites free of those extents, the
window kept to `$7FFF`), `$5006 = 64` (255 with "No slowdown"), works out `K`, then sets `$12`).

Variables (extension RAM): `WV_M $5200`, `WV_K $5201`, `WV_ORIG $5202` (the last position test
found the object on the original screen), `WV_VALID $5203` / `WV_BASEL`, `WV_BASEH $5204/$5205`
(the 16-bit x of the object being drawn, less 4 as `$EFD7` makes `$3E`), `WV_PLACED $520D` (that
base, for the copy under way), `WV_FROZEN $5209` (a sleeping enemy's routine runs), `WV_X $520A`
(X kept across the position test), scratch `WV_T0-T3`, `WV_HALF`, `WV_SAVE $5210-$521D` (the
sleeping enemy's `$46-$53`), `WV_DORM $5220 + slot` (0 awake, 1 asleep, `$80 + n` coming out, `n`
frames left), `WV_DTYPE $5240 + slot` (the type it sleeps as); `WV_OPTS`, `WV_OPTS_HI` `$5260-$5261`
(the options of the frame), `WV_ME`, `WV_MA` `$5262-$5263` (the enemies' and the shots' margins),
`WV_TINT $5264` (the next copy's sprite flags), `WV_WOKE $5265`, the terrain window's
`WV_WIN_N $5266`, `WV_BX`, `WV_BY`, `WV_COL`, `WV_ROW`, `WV_Z0-Z1` (`$00/$01` kept), `WV_C0`,
`WV_WIN_IDX $5290 + n`, `WV_WIN_OLD $52B0 + n` (32 cells at most), `WV_MCUR $526D` (the margin of the
object placed), `WV_KE $526E` (the edge spawns' push), `WV_ENTH $5270 + entry` (the hit boxes' high
bytes), `WV_LEFTL/H $5282-$5283`, `WV_CAM_PREV`, `WV_PX_PREV $5286-$5287` (the smooth scrolling),
`WV_SWAP`, `WV_REAL`, `WV_AIMED` (the aim), `WV_BANKED`, `WV_CACHE_AREA` and the cache
`$5500-$55BF`; the camera report at `$57F0` (status 3: x and its fraction).

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Bank 7 is
the fixed bank (`$C000-$FFFF`), written into both its copies (7 and 15).

| Address | Replaces | With |
|---|---|---|
| `$E936` | `LDA #$80 / STA $12` | `JSR wide_frame / NOP` |
| `$EF2B` | `LDA $48 / SEC` (the position routine) | `JMP wide_position` |
| `$EC73` | `LDA $3C / BEQ` (the sprite copy) | `JMP wide_copy` |
| bank 6 `$8134`, bank 4 `$8B01` | `LDX $57 / LDA $0150,X` | `JSR wide_come_out / NOP / NOP` |
| `$C987` | `JSR $C9A4` | `JSR wide_run` |
| `$D7CF` | `LDA $0400,X` | `JMP wide_slot_search` |
| `$DECC` | `STA $E1 / TXA` | `JMP wide_sound` |
| `$CAA4` | `AND #$7F / CLC / ADC #$06 / CMP #$1C` | `JSR wide_spawn_window / NOP` x 4 |
| bank 6 `$8141`, bank 4 `$8B0E` | `CLC / ADC #$08 / AND #$7F / CMP #$20` | `JSR wide_hidden_far / NOP` x 4 |
| `$D6A2` | `LDA $53 / SEC / SBC $45` | `JSR wide_hurt / NOP / NOP` |
| bank 6 `$8605`, `$89A7`, bank 4 `$8DE6` | `EOR #$FF / CLC / ADC #$01 / CLC / ADC $53` | `JSR wide_lose / NOP` x 5 |
| bank 4 `$8C94` | `LDA $53 / SEC / SBC #$20` | `JSR wide_hurt_32 / NOP / NOP` |
| bank 6 `$82C8` | `LDA $4D / CMP #$40 / BCS / LDA $53 / SEC / SBC #$40 / BCS / LDA #$00 / STA $53` | `JSR wide_fall / NOP` x 14 |
| `$C2BC` | `LDA #$08 / STA $14` | `JSR wide_new_game / NOP` |
| `$D7A7` | `LDA $3E / STA $7C,X` | `JSR wide_register / NOP` |
| `$D6CD` | `STA $44 / LDA $40 / LSR A` | `JMP wide_hit_scan / NOP / NOP` |
| `$D71F` | `STA $44 / LDA $40 / LSR A` | `JMP wide_hit_player / NOP / NOP` |
| `$CAD5` | `LDX #$70 / LDA #$08 / STA $57` | `JSR wide_spawn_slot / NOP` x 3 |
| bank 6 `$A2BC` | `CLC / ADC $1D` | `JSR wide_edge_side` |
| bank 4 `$B526` | `INC $0403,X` | `JSR wide_edge_left` |
| bank 4 `$B534` | `CLC / ADC #$0F` | `JSR wide_edge_right` |
| `$C3D5` | `JSR $E936` | `JSR wide_smooth` (the component smooth_scroll) |

The last eight are the USA build's (`tools/build.py` adds them when the code has their routines).

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` every frame, the hack reads them there (`WIDE_OPTIONS`).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `level_select` | Level select (at a new game) / Sélecteur de niveau (en début de partie) | off | a testing aid: a new game starts on the game's area select (01-08 the areas, 09-16 their overhead sections) |
| 1 | `invincible` | Invincible | off | a testing aid: the player loses no health (enemies, hazards, falls) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | an aid: the camera reported at the game loop's frame wait (a component of its own, with or without the widescreen); checked: steady 1.5-pixel steps running, the drawn scroll following frame for frame |
| 4 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, the enemies keep to the original screen and the game's windows |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | off, an enemy that comes out in a margin is awake at once (terrain window, aim) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the asleep enemies' sprites grey (`$5101 + 4n` bit 0) |
| 7 | `jason_attacks_4_3` | Jason's attacks limited to 4:3 / Attaques de Jason limitées au 4:3 | off | off, the shots (slots 1-7) live in the margins and hit the enemies there |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the generators' insects made 16 pixels in from the wide picture's edges |
| 9 | `margin_reserve` | A slot kept for the game's enemies / Une case gardée pour les ennemis du jeu | on | the list's slots kept for the entries of the game's window (see `$CAD5`) |

The Japanese and European packs have bits 1 and 2 only.

Checks (probes in `probes/`, area 1, margin 128 unless said): asleep enemies grey, 12 sprites at
the start (0 with the option off); with `jason_attacks_4_3` off a shot reaches x 360, one meets
the map's wall at 291 (the ring's cell there aliased a wall at 259 before the terrain window); an
enemy held at x 440 (margin 200) is hit only with the option off (the old pack: the 4:3 shots
ended at 179, eaten by its 8-bit ghost); the insects born at -112 and 368 (at 16 and 240 with the
option off) cross the wide picture, 231 frames against 145; with `margin_freeze` off the area's
first two crawlers come in from x 326 and 268, on the floors; the ten enemy slots, full 724 frames
of 6000 at margin 128 and 2388 at 248 before `margin_reserve`, then 86 and 460, the list's
enemies seen on the original screen 21 (margin 0), 21 (128), 19 at 248 (14 without the option).

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `CATALOGUE`); the ROM does
not depend on them being set.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Blaster Master (USA).nes" build/blastermasterwide.bps
```

assembles `src/wide.s` for `$5800` (one 16 KiB bank, `-g`, labels from `ld65 -Ln`), lays the PRG
out in 16 banks, writes the hooks, `build/blastermasterwide.nes` and the BPS patch
(`tools/make_bps.py`: the fixed bank's copy and the CHR-ROM are SourceCopy from the player's ROM,
the hooks and the code TargetRead). `WIDE_SKIP=<hex addresses>` leaves hooks out, for testing.

## 7. Limits

* No sprite in the vertical margins: the extension carries a high byte for x only.
* Only the objects of slots 8-17 (the area's list, what they and the generators make) live in the
  margins, and the shots with `jason_attacks_4_3` off; what the enemies fire is of those slots.
* The terrain window gives an object the area's map, not the blocks the game changed (a block
  shot away in a margin is still there for it; a shot breaking a block out of the ring changes a
  cell of the ring and the nametable at the other cell's place).
* The aim is right on the side and, within 128 pixels, on the distance: an awake enemy farther
  sees the player 127 pixels away. Code that compares other screen positions of objects in 8 bits
  (two enemies, an enemy and a shot by their `$3E`) was not audited.
* Nothing found falls from above or is timed to the screen's edge (a ceiling generator) besides
  the insects: the list's enemies asleep in the margins wake at the original screen.
* The sprites of the margins share the console's 64 sprites with the screen's: more flicker when
  many enemies show.
* The overclock removes lag frames (the intro included), so a replay of the original's inputs frame
  for frame drifts from the original.
* The overhead sections (Jason on foot) and the vertical shafts were checked less than the side
  view of area 1.

---

## Appendices

### A. `src/wide.s`

```asm
; Blaster Master (USA): the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added to the game (PRG bank 8 of 16: the game's banks 0-7 stay
; where they were and its fixed bank is copied to bank 15, the one MMC1 fixes at $C000); the
; widescreen extension's PRG window shows it at $5800-$7FFF ($5007 bit 4), Zaxnes opening it at
; power-on (the patch's boot window: bank 8, page 0). The game reaches it through hooks in its own
; code (tools/build.py). The background of the margins is Zaxnes' margin decoder's work; the hack
; does the enemies, the way the Mega Man 2 and Metal Force hacks do them:
;
;  * an enemy of the area's list (object slots 8-17) lives, shows and is drawn within the
;    margins instead of the original screen;
;  * one the game makes come out of its hiding place (types 1 and 2, $8124 / $8AF1) in a margin
;    sleeps there (margin_freeze): it shows, as its own routine draws it, but neither moves nor
;    makes anything until it reaches the original screen or is hit; awake, it stays awake;
;  * every sprite of an object gets the high byte of its 16-bit x (and grey for the asleep
;    ones, margin_freeze_tint);
;  * the player (slot 0) keeps the original screen; the shots (slots 1-7) too unless
;    jason_attacks_4_3 is off;
;  * the hit boxes in 16 bits, an awake object of a margin given the area map's terrain around it
;    and the player at his real side for its aim; the generators' insects made at the wide
;    picture's edges; slots kept for the game's window's enemies; the camera reported for the
;    smooth scrolling (the options of 2026-12-24, the USA build only).
;
; In a Zaxnes hack pack (-D PACK) the code is assembled for $2000 instead: the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, so the code reads no data of its own. Its registers and RAM are
; at $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5: $5000-$5FFF stays
; the cartridge's), and no window is opened. Chou-Wakusei Senki MetaFight (Japan) (-D JAPAN) and
; Blaster Master (Europe) (-D EUROPE) have the same RAM and routines, their code laid out otherwise
; (the USA's bank 4 is their bank 3, and 5).
;
; With a margin of 0 every routine does exactly what the code it replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

.ifdef PACK
EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
.else
EXT             = $5000
.endif

WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 4 window to $7FFF
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, for the next OAM DMA

WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high, +3
                                ; its fraction; the status, written last)

; Options (WIDE_OPTIONS, bits 8-15 at WIDE_OPTIONS_HI).
OPT_LEVEL_SELECT = $01          ; a testing aid: the game's own area select at a new game
OPT_INVINCIBLE  = $02           ; a testing aid: the player takes no damage
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported at the frame's wait (the aid smooth_scroll)
OPT_ENEMIES     = $10           ; the enemies live and show in the margins
OPT_FREEZE      = $20           ; the enemies asleep in the margins until they reach the screen
OPT_TINT        = $40           ; the asleep enemies drawn in grey
OPT_ATTACKS_4_3 = $80           ; Jason's shots kept to the original screen, as in the game
OPT_EDGE_SPAWNS = $01           ; (bits 8-15) what the game makes at its screen's edge made at
                                ; the wide picture's
OPT_RESERVE     = $02           ; an enemy past the game's spawn window takes a slot only when
                                ; two are free
; The Japanese and European packs have none of the options of 2026-12-24 (their hooks and the
; game's routines the new code calls are the USA's): the enemies in the margins and the shots
; kept to 4:3 always, no grey, no edge spawns, the collisions and terrain as before.
.if .defined(JAPAN) .or .defined(EUROPE)
OTHER_BUILD     = 1
FORCED_OPTIONS  = OPT_ENEMIES | OPT_FREEZE | OPT_ATTACKS_4_3
.endif

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255
; The layout: sprites free of the extents; in the BPS build the window kept to $7FFF too.
.ifdef PACK
WIDE_LAYOUT_SET = $02
.else
WIDE_LAYOUT_SET = $12
.endif
FIRST_ENEMY     = 8             ; the slots the area's list spawns into: 8-17
INIT_FRAMES     = 4             ; frames a sleeping enemy runs for its start before it sleeps

; Variables in the extension's RAM (EXT + $200 to EXT + $7FF).
WV_M            = EXT + $200    ; margin of this frame
WV_K            = EXT + $201    ; ceil(M / 16): the spawn and removal windows grow by that many
                                ; 16-pixel units on each side
WV_ORIG         = EXT + $202    ; the last position test: non-zero when on the original screen
WV_VALID        = EXT + $203    ; non-zero while WV_BASE is the object being drawn
WV_BASEL        = EXT + $204    ; the 16-bit screen x of that object (as $3E, after $EFD7)
WV_BASEH        = EXT + $205
WV_T0           = EXT + $206    ; scratch
WV_T1           = EXT + $207
WV_HALF         = EXT + $208    ; half the object's width
WV_X            = EXT + $20A    ; X, kept across the position test
WV_T2           = EXT + $20B    ; scratch
WV_T3           = EXT + $20C
WV_PLACED       = EXT + $20D    ; WV_VALID for the copy under way (WV_VALID is cleared at once)
WV_FROZEN       = EXT + $209    ; non-zero while a sleeping enemy's routine runs
WV_SAVE         = EXT + $210    ; its $46-$53 (14 bytes)
WV_DORM         = EXT + $220    ; + slot (0-17): 0 awake, 1 asleep, $80 + n: coming out, n
                                ; frames left for the routine's own start (it runs)
WV_DTYPE        = EXT + $240    ; + slot: the type it fell asleep as
WV_OPTS         = EXT + $260    ; the options of this frame (bits 0-7)
WV_OPTS_HI      = EXT + $261    ; and 8-15
WV_ME           = EXT + $262    ; the margin the enemies live in (0 with margin_enemies off)
WV_MA           = EXT + $263    ; the margin Jason's shots live in (0 with jason_attacks_4_3 on)
WV_TINT         = EXT + $264    ; the flags of the sprites of the object copied next (bit 0 grey)
WV_WOKE         = EXT + $265    ; a sleeping enemy was hit while its routine ran: it wakes
WV_WIN_N        = EXT + $266    ; the terrain window: cells written (their place and old value)
WV_BX           = EXT + $267    ; the cell decoded: its world column and row (16-pixel blocks)
WV_BY           = EXT + $268
WV_COL          = EXT + $269    ; the window's column and row, from the camera's block
WV_ROW          = EXT + $26A
WV_Z0           = EXT + $26B    ; $00/$01 kept while the window is decoded
WV_Z1           = EXT + $26C
WV_MCUR         = EXT + $26D    ; the margin of the object the position test places
WV_KE           = EXT + $26E    ; the edge spawns' push, 16-pixel units (0: the game's edges)
WV_C0           = EXT + $26F    ; the object's column, from the camera's block
WV_ENTH         = EXT + $270    ; + entry (0-17, 3 per slot 0-5): the high byte of the screen x
                                ; of the hit box the object registered ($7C,X)
WV_CAM_PREV     = EXT + $286    ; the smooth scrolling: the camera's and the player's pixels
WV_PX_PREV      = EXT + $287    ; (low bytes) at the last frame's wait
PLAYER_XL       = $0402         ; the player's x (slot 0), sixteenths of a pixel
PLAYER_XH       = $0403
WV_SWAP         = EXT + $288    ; non-zero: the player's hit box x ($7C) shows an awake enemy of
WV_REAL         = EXT + $289    ; a margin where he is from it (wide_aim); its real value
WV_AIMED        = EXT + $28C    ; the value shown, while a hit test has the real one
WV_LEFTL        = EXT + $282    ; the hit test: the object's box left edge, 16-bit
WV_LEFTH        = EXT + $283
WV_DR           = EXT + $284    ; the window's rows and columns left to do
WV_DC           = EXT + $285
WV_BANKED       = EXT + $28A    ; the window: the area's bank switched to
WV_CACHE_AREA   = EXT + $28B    ; the area + 1 the cache holds the cells of
WV_CACHE_X      = EXT + $500    ; the cache of the area's terrain cells: their column, row and
WV_CACHE_Y      = EXT + $540    ; byte (wide_cached_cell)
WV_CACHE_V      = EXT + $580
CACHE_SIZE      = 64
WV_WIN_IDX      = EXT + $290    ; + n (32): the ring cell written
WV_WIN_OLD      = EXT + $2B0    ; + n: its value before
WIN_MAX         = 32

; The game.
OBJ             = $46           ; the object at hand, 14 bytes ($46-$53): type, ...
OBJ_TYPE        = $46
OBJ_XL          = $48           ; x, y: sixteenths of a pixel
OBJ_XH          = $49
OBJ_WIDTH       = $40           ; the size the position test uses
SLOT            = $57           ; the slot at hand, 0-17
CAM_XL          = $1C           ; the camera: sixteenths of a pixel
CAM_XH          = $1D
SCREEN_X        = $3E           ; the object's screen x and y, 8-bit
HIDDEN_TYPE     = $0150         ; + slot: the type a hidden enemy comes out as
HEALTH          = $53           ; the object at hand's health
DAMAGE          = $45
FALL_SPEED      = $4D
FRAME_FLAG      = $12           ; bit 7: the frame's work is done (the NMI then updates the screen)
AREA            = $14
SPRITE_BUFFER   = $0600
CAM_YH          = $1F           ; the camera's row of 16-pixel blocks
RING            = $0500         ; the terrain around the screen: 16 rows of 17 blocks of 16 x 16
RING_BASE       = $3A           ; the ring's place of the camera's block ($D2B9)
OBJ_YH          = $4B
BANK            = $DB           ; the PRG bank at $8000
PALETTES        = $27           ; the area's metatile bytes (sub-palette and terrain), its
METATILES       = $2B           ; metatiles, its blocks of 32 x 32 and its map of 64 x 64, in
BLOCKS          = $2D           ; the area's bank ($C9F4[$14] >> 4), as the column drawer $DA15
MAP             = $2F           ; reads them
HITBOXES        = $7C           ; the hit boxes of slots 0-5: x, y on the screen, damage
SPRITE_COUNT    = $3C           ; bytes in the buffer
SPRITE_NEXT     = $3D           ; where the next object's sprites go in OAM (the flicker)
FRAME_COUNT     = $11
OAM             = $0200
.if .defined(JAPAN)
NO_FLICKER      = $F03B         ; a ROM byte, 0: the sprites move in OAM every other frame
.elseif .defined(EUROPE)
NO_FLICKER      = $F1B7
.else
NO_FLICKER      = $E6BE
.endif

; The game's routines.
SWITCH_BANK     = $E61B         ; A: the PRG bank at $8000 ($DB)
AREA_BANKS      = $C9F4         ; + area: its bank (high nibble)
FRAME_WAIT      = $E936         ; the frame's wait (the game's work done)
AREA_SELECT     = $F465         ; the game's own area select (SELECT START AREA / PRESS START)
NEW_GAME_INIT   = $CDBA         ; a new game's first call, after the area is set
NEW_GAME_GO     = $C2C6         ; a new game, past its opening scene ($F5D9); the USA build only:
                                ; the others start a game otherwise (no level selector)
.if .defined(JAPAN)
POSITION_TAIL   = $F8A5         ; $3E -= 4, $3F -= 5 or 9
RUN_OBJECT      = $C8EC         ; the object's routine (by its type)
SLOT_SEARCH_GO  = $D6AC         ; the free slot search, after its LDA $0400,X
SOUND_GO        = $EC29         ; a sound request, after its STA $E1 / TXA
.elseif .defined(EUROPE)
POSITION_TAIL   = $FB45
RUN_OBJECT      = $C95C
SLOT_SEARCH_GO  = $D6FD
SOUND_GO        = $E011
.else
POSITION_TAIL   = $EFD7
RUN_OBJECT      = $C9A4
SLOT_SEARCH_GO  = $D7D2
SOUND_GO        = $DECF
.endif

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $5800
.endif

; ---------------------------------------------------------------------------- ;
; The frame's wait ($E936, in place of LDA #$80 / STA $12, the game's work for the frame done):
; the extension's settings for the next frame.
wide_frame:
.ifdef OTHER_BUILD
    LDA     WIDE_OPTIONS
    ORA     #FORCED_OPTIONS
    AND     #<~OPT_TINT
    STA     WV_OPTS
    LDA     #$00
    STA     WV_OPTS_HI
.else
    LDA     WIDE_OPTIONS
    STA     WV_OPTS
    LDA     WIDE_OPTIONS_HI
    STA     WV_OPTS_HI
.endif
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    STA     WV_ME                       ; the enemies' margin: M, or 0 with margin_enemies off
    STA     WV_MA                       ; the shots': M, or 0 with jason_attacks_4_3 on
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
    LDA     WV_ME                       ; K = ceil(M / 16), from the enemies' margin
    CLC
    ADC     #$0F
    ROR
    LSR
    LSR
    LSR
    STA     WV_K
    STA     WV_KE                       ; the edge spawns' push: K with margin_edge_spawns
    LDA     WV_OPTS_HI
    AND     #OPT_EDGE_SPAWNS
    BNE     @edges
    STA     WV_KE
@edges:
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #WIDE_LAYOUT_SET            ; sprites free of the extents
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
    LDA     #$80
    STA     FRAME_FLAG
    RTS

; ---------------------------------------------------------------------------- ;
; An object's place on the screen ($EF2B, the whole routine; also reached by $C0FF): $3E/$3F its
; screen x and y, A = 0 (Z set) when it shows, $FF otherwise. The original test (the object, of
; the size $40 x $41, wholly on the screen, y within 12-227) is kept in WV_ORIG; an enemy (slot 8
; up) also shows within the margins (margin_enemies) (its x within [w/2 - M, 256 - w/2 + M)).
; The 16-bit x is kept for its sprites and its hit tests (WV_BASE). Jason's shots (slots 1-7) show
; within the margins too with jason_attacks_4_3 off; the player (slot 0) never.
wide_position:
    STX     WV_X
    LDA     OBJ_XL                      ; the game's own computation
    SEC
    SBC     CAM_XL
    STA     $3E
    STA     WV_T0
    LDA     OBJ_XH
    SBC     CAM_XH
    STA     WV_T1
    LSR
    ROR     $3E
    LSR
    ROR     $3E
    LSR
    ROR     $3E
    LSR
    ROR     $3E
    STA     $00
    LDA     $4A
    SEC
    SBC     $1E
    STA     $3F
    LDA     $4B
    SBC     $1F
    LSR
    ROR     $3F
    LSR
    ROR     $3F
    LSR
    ROR     $3F
    LSR
    ROR     $3F
    JSR     wide_y_off                  ; y: on the screen, between 12 and 227
    BCC     @y_on
    JMP     @off
@y_on:
    LDX     #$04                        ; x on 16 bits: the difference shifted, signed
@shift:
    LDA     WV_T1
    CMP     #$80
    ROR     WV_T1
    ROR     WV_T0
    DEX
    BNE     @shift
    LDA     OBJ_WIDTH
    LSR
    STA     WV_HALF
    LDA     $00                         ; x: the original test
    AND     #$07
    BNE     @margins
    LDA     WV_HALF
    CLC
    ADC     $3E
    CMP     OBJ_WIDTH
    BCC     @margins
    LDA     #$01
    STA     WV_ORIG
    BNE     @on
@margins:
    LDA     #$00
    STA     WV_ORIG
    LDA     WV_ME                       ; the margin of this slot: the enemies' (8 up), the
    LDX     SLOT                        ; shots' (1-7), none for the player (0)
    CPX     #FIRST_ENEMY
    BCS     @margin
    LDA     WV_MA
    CPX     #$00
    BNE     @margin
    LDA     #$00
@margin:
    STA     WV_MCUR
    BEQ     @off_x
    ; x >= half - M: x - half + M >= 0 (signed 16-bit)
    LDA     WV_T0
    SEC
    SBC     WV_HALF
    STA     WV_T2
    LDA     WV_T1
    SBC     #$00
    STA     WV_T3
    LDA     WV_T2
    CLC
    ADC     WV_MCUR
    LDA     WV_T3
    ADC     #$00
    BMI     @off_x
    ; x < 256 - half + M: x + half - M < 256
    LDA     WV_T0
    CLC
    ADC     WV_HALF
    STA     WV_T2
    LDA     WV_T1
    ADC     #$00
    STA     WV_T3
    LDA     WV_T2
    SEC
    SBC     WV_MCUR
    LDA     WV_T3
    SBC     #$00
    BEQ     @on                         ; (signed: below 0 is on too; until 2026-12-24 the
    BPL     @off_x                      ; test was unsigned, the left margin showed nothing)
@on:
    JSR     wide_keep_base
    JSR     POSITION_TAIL
.ifndef OTHER_BUILD
    JSR     wide_aim
.endif
    LDX     WV_X
    LDA     #$00
    RTS
@off:
    LDA     #$00
    STA     WV_ORIG
    LDX     #$04
@shift_off:
    LDA     WV_T1
    CMP     #$80
    ROR     WV_T1
    ROR     WV_T0
    DEX
    BNE     @shift_off
@off_x:
    JSR     wide_keep_base
    JSR     POSITION_TAIL
    LDX     WV_X
    LDA     #$FF
    RTS

; The game's vertical test ($EF4F-$EF83; A the y difference's high part shifted, $3F the y):
; carry set when the object is not wholly between 12 and 227.
wide_y_off:
    AND     #$07
    BNE     @off
    LDA     $41
    LSR
    EOR     #$FF
    CLC
    ADC     #$01
    CLC
    ADC     $3F
    BCC     @off
    CMP     #$0C
    BCC     @off
    CLC
    ADC     $41
    BCS     @off
    CMP     #$E4
    BCS     @off
    CLC
    RTS
@off:
    SEC
    RTS

; WV_BASE = the 16-bit x (WV_T1:WV_T0) - 4, as $3E becomes in $EFD7.
wide_keep_base:
    LDA     WV_T0
    SEC
    SBC     #$04
    STA     WV_BASEL
    LDA     WV_T1
    SBC     #$00
    STA     WV_BASEH
    LDA     #$01
    STA     WV_VALID
    RTS

; ---------------------------------------------------------------------------- ;
; The object's sprites to OAM ($EC73, the whole routine): the game's copy of the buffer at $0600
; ($3C bytes) to OAM from $3D, moving on or back every other frame for the flicker; each sprite's
; high byte goes with it to WIDE_SPRHI: the 16-bit x nearest the object's (WV_BASE) whose low
; byte is the sprite's, 0 for sprites no position test placed (the power gauges); its flags at
; WIDE_SPRHI + 1: bit 0 (grey) for an asleep enemy's with margin_freeze_tint (WV_TINT).
wide_copy:
.ifndef OTHER_BUILD
    LDA     WV_SWAP                     ; the player's hit box back as it is
    BEQ     @swapped
    LDA     WV_REAL
    STA     HITBOXES
    LDA     #$00
    STA     WV_SWAP
@swapped:
.endif
    LDA     WV_VALID                    ; the base serves this copy only, whichever way it ends
    STA     WV_PLACED
    LDA     #$00
    STA     WV_VALID
    LDA     SPRITE_COUNT
    BEQ     @done
    LDA     NO_FLICKER
    BNE     @forward
    LDA     FRAME_COUNT
    LSR
    BCS     @backward
@forward:
    LDA     SPRITE_NEXT
    TAY
    CLC
    ADC     SPRITE_COUNT
    BCC     @start
@done:
    LDA     #$00                        ; the grey serves this copy only
    STA     WV_TINT
    RTS
@backward:
    LDA     SPRITE_NEXT
    SEC
    SBC     SPRITE_COUNT
    BCS     @from
    LDA     #$00
    SEC
    SBC     SPRITE_COUNT
@from:
    TAY
@start:
    STA     SPRITE_NEXT
    LDX     #$00
@sprite:
    LDA     SPRITE_BUFFER,x             ; y, tile
    STA     OAM,y
    INX
    INY
    LDA     SPRITE_BUFFER,x
    STA     OAM,y
    INX
    INY
    LDA     SPRITE_BUFFER,x             ; attributes, x
    STA     OAM,y
    INX
    INY
    LDA     SPRITE_BUFFER,x
    STA     OAM,y
    JSR     wide_high_byte
    STA     WIDE_SPRHI,y
    LDA     WV_TINT                     ; its flags: bit 0 grey (an asleep enemy's)
    STA     WIDE_SPRHI - 2,y            ; (y is at the sprite's x, its 4th byte)
    INX
    INY
    CPX     SPRITE_COUNT
    BNE     @sprite
    LDA     #$00
    STA     SPRITE_COUNT
    STA     WV_TINT
    RTS

; The high byte of a sprite whose x is A (X and Y kept).
wide_high_byte:
    PHA
    LDA     WV_PLACED
    BNE     @placed
    PLA
    LDA     #$00
    RTS
@placed:
    PLA
    SEC
    SBC     WV_BASEL
    BCC     @below
    CMP     #$80                        ; at or right of the base's low byte
    LDA     WV_BASEH
    BCC     @rts
    SEC                                 ; 128 or more right: the page before
    SBC     #$01
    RTS
@below:
    CMP     #$80                        ; left of it: 128 or more back, the same page
    LDA     WV_BASEH
    BCS     @rts
    CLC                                 ; less: the next page
    ADC     #$01
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; Sleeping enemies.

; A hidden enemy comes out ($8134 in bank 6, $8B01 in bank 4, in place of LDX $57 / LDA $0150,X;
; the position test just found it showing): an enemy coming out for the first time (type 1) in a
; margin will sleep, once its routine has started it (most types first set themselves up and
; change type, drawing nothing); one that hid after it was out (type 2), or one coming out on the
; original screen, is awake. X = the slot, A = the type it comes out as.
wide_come_out:
    LDX     SLOT
    LDA     OBJ_TYPE
    CMP     #$01
    BNE     @awake
    LDA     WV_ORIG
    BNE     @awake
    LDA     WV_OPTS                     ; margin_freeze off: awake at once
    AND     #OPT_FREEZE
    BEQ     @awake
    LDA     #$80 + INIT_FRAMES
    STA     WV_DORM,x
    LDA     HIDDEN_TYPE,x
    STA     WV_DTYPE,x
    RTS
@awake:
    LDA     #$00
    STA     WV_DORM,x
    LDA     HIDDEN_TYPE,x
    RTS

; The object loop ($C987, in place of JSR $C9A4, the object's routine): a sleeping enemy whose x
; is on the original screen wakes for good; otherwise its routine runs (it draws itself) and its
; 14 bytes are put back as they were, the routine making nothing meanwhile (no new object, no
; sound), its sprites grey with margin_freeze_tint. One hit while its routine runs (the hit tests,
; wide_hit_scan) wakes, the frame's work kept. A slot that holds another object than the one that
; fell asleep there is awake. An awake object out of the terrain ring's 17 columns runs with the
; ring's cells around it written from the area's map (wide_window).
wide_run:
    LDX     SLOT
    LDA     WV_DORM,x
    BEQ     @run
    LDA     OBJ_TYPE
    CMP     WV_DTYPE,x
    BNE     @wake
    LDA     OBJ_XL                      ; on the original screen: x - camera within 0-4095
    SEC                                 ; (sixteenths of a pixel, 0-255 pixels)
    SBC     CAM_XL
    LDA     OBJ_XH
    SBC     CAM_XH
    AND     #$F0
    BEQ     @wake
    LDA     WV_DORM,x
    BPL     @asleep
    JSR     RUN_OBJECT                  ; coming out: its routine starts it
    LDX     SLOT
    LDA     OBJ_TYPE
    CMP     WV_DTYPE,x
    BNE     @started
    DEC     WV_DORM,x
    LDA     WV_DORM,x
    CMP     #$80
    BNE     @rts
@started:
    LDA     OBJ_TYPE                    ; asleep as it is now
    STA     WV_DTYPE,x
    LDA     #$01
    STA     WV_DORM,x
@rts:
    RTS
@asleep:
    LDX     #$0D
@save:
    LDA     OBJ,x
    STA     WV_SAVE,x
    DEX
    BPL     @save
    LDA     #$00
    STA     WV_WOKE
    INC     WV_FROZEN
    JSR     RUN_OBJECT
    LDA     #$00
    STA     WV_FROZEN
    LDA     WV_WOKE                     ; hit: awake, as the routine left it
    BNE     @woke
    LDX     #$0D
@restore:
    LDA     WV_SAVE,x
    STA     OBJ,x
    DEX
    BPL     @restore
    LDA     WV_OPTS                     ; its sprites grey
    AND     #OPT_TINT
    BEQ     @gray
    LDA     #$01
@gray:
    STA     WV_TINT
    RTS
@woke:
    LDX     SLOT
    LDA     #$00
    STA     WV_DORM,x
    RTS
@wake:
    LDX     SLOT
    LDA     #$00
    STA     WV_DORM,x
@run:
.ifdef OTHER_BUILD
    JMP     RUN_OBJECT
.else
    JMP     wide_window
.endif

.ifndef OTHER_BUILD
; The terrain window (wide_run, an awake object): the game keeps the terrain of 17 columns of 16
; pixels from the camera's (the ring at $0500, $D2B9: row * 17 + column, the column masked to 5
; bits, from RING_BASE); an object in a margin reads other cells of the ring there. When the
; object's column (from the camera's block) or one next to it is out of 0-16, the object within
; -16 to 32, the cells of the 3 x 3 blocks around it that are out of 0-16 (and within -15 to 31)
; are written from the area's map before its routine runs, and put back after: its walls and
; floors are the map's. With no margin the game's.
wide_window:
.ifdef NO_WINDOW                        ; a test build (WIDE_DEFINES=NO_WINDOW): the game's terrain
    JMP     RUN_OBJECT
.endif
    LDA     OBJ_TYPE                    ; a hidden enemy (types 1 and 2) reads no terrain
    CMP     #$03
    BCC     @plain
    LDA     WV_ME                       ; the margin of its slot: the enemies' (8 up), the
    LDX     SLOT                        ; shots' (1-7), none for the player
    CPX     #FIRST_ENEMY
    BCS     @margin
    LDA     WV_MA
    CPX     #$00
    BNE     @margin
    LDA     #$00
@margin:
    TAX
    BEQ     @plain
    LDA     OBJ_XH
    SEC
    SBC     CAM_XH
    STA     WV_C0
    SEC                                 ; it and its neighbours in the ring: columns 1-15
    SBC     #$01
    CMP     #15
    BCC     @plain
    LDA     WV_C0                       ; past -16 or 32: the ring's own columns again
    CLC
    ADC     #16
    CMP     #49
    BCS     @plain
    JSR     wide_window_fill
    JSR     RUN_OBJECT
    LDX     WV_WIN_N                    ; the ring as it was
@put_back:
    DEX
    BMI     @done
    LDY     WV_WIN_IDX,x
    LDA     WV_WIN_OLD,x
    STA     RING,y
    JMP     @put_back
@done:
    LDA     #$00
    STA     WV_WIN_N
    RTS
@plain:
    JMP     RUN_OBJECT

; The cells of the window, decoded with the area's bank in place (the object's routine switches
; to its own bank first, $C9A4).
wide_window_fill:
    LDA     #$00
    STA     WV_WIN_N
    LDA     $00
    STA     WV_Z0
    LDA     $01
    STA     WV_Z1
    LDA     #$00                        ; the area's bank: switched to at the first cell the
    STA     WV_BANKED                   ; cache does not hold
    LDX     AREA                        ; the cache holds the area's cells only
    INX
    CPX     WV_CACHE_AREA
    BEQ     @cached
    STX     WV_CACHE_AREA
    LDX     #CACHE_SIZE - 1
    LDA     #$FF
@clear:
    STA     WV_CACHE_X,x
    DEX
    BPL     @clear
@cached:
    LDA     #$FF                        ; rows -1 to +1
    STA     WV_ROW
@row:
    LDA     #$FF                        ; columns -1 to +1
    STA     WV_COL
@column:
    LDA     WV_C0
    CLC
    ADC     WV_COL
    STA     WV_T2                       ; c, the cell's column from the camera's
    CMP     #17
    BCC     @next                       ; the ring's own
    CLC
    ADC     #15
    CMP     #47
    BCS     @next
    LDA     CAM_XH                      ; its world column and row: within the area's 128
    CLC
    ADC     WV_T2
    BMI     @next
    STA     WV_BX
    LDA     OBJ_YH
    CLC
    ADC     WV_ROW
    BMI     @next
    STA     WV_BY
    SEC                                 ; its place in the ring: row * 17 + (c & 31) + base
    SBC     CAM_YH
    AND     #$0F
    STA     WV_T3
    ASL
    ASL
    ASL
    ASL
    CLC
    ADC     WV_T3
    STA     WV_T3
    LDA     WV_T2
    AND     #$1F
    CLC
    ADC     WV_T3
    CLC
    ADC     RING_BASE
    LDX     WV_WIN_N
    CPX     #WIN_MAX
    BCS     @next
    STA     WV_WIN_IDX,x
    TAY
    LDA     RING,y
    STA     WV_WIN_OLD,x
    INC     WV_WIN_N
    JSR     wide_cached_cell
    LDX     WV_WIN_N
    LDY     WV_WIN_IDX - 1,x
    STA     RING,y
@next:
    INC     WV_COL
    LDA     WV_COL
    CMP     #$02
    BNE     @column
    INC     WV_ROW
    LDA     WV_ROW
    CMP     #$02
    BEQ     @rows_done
    JMP     @row
@rows_done:
    LDA     WV_Z0
    STA     $00
    LDA     WV_Z1
    STA     $01
    RTS

; A = the terrain byte of the area's block (WV_BX, WV_BY), from the cache (the 8 x 8 blocks of the
; same low three bits of column and row share its 64 places) or decoded and kept there.
wide_cached_cell:
    LDA     WV_BY
    AND     #$07
    ASL
    ASL
    ASL
    STA     WV_T0
    LDA     WV_BX
    AND     #$07
    ORA     WV_T0
    TAX
    LDA     WV_CACHE_X,x
    CMP     WV_BX
    BNE     @miss
    LDA     WV_CACHE_Y,x
    CMP     WV_BY
    BNE     @miss
    LDA     WV_CACHE_V,x
    RTS
@miss:
    STX     WV_T3
    LDA     WV_BANKED
    BNE     @banked
    INC     WV_BANKED
    LDX     AREA
    LDA     AREA_BANKS,x
    LSR
    LSR
    LSR
    LSR
    JSR     SWITCH_BANK
@banked:
    JSR     wide_cell
    LDX     WV_T3
    STA     WV_CACHE_V,x
    LDA     WV_BX
    STA     WV_CACHE_X,x
    LDA     WV_BY
    STA     WV_CACHE_Y,x
    LDA     WV_CACHE_V,x
    RTS

; A = the terrain byte of the area's block (WV_BX, WV_BY), as the column drawer ($DA15) stores it
; in the ring: map (64 x 64) -> block of 32 x 32 -> metatile -> ($27)[metatile]. $00/$01 a pointer.
wide_cell:
    LDA     WV_BY                       ; the map: (row >> 2) * 32 + (column >> 2)
    LSR
    LSR
    PHA
    LSR
    LSR
    LSR
    STA     WV_T1
    PLA
    AND     #$07
    ASL
    ASL
    ASL
    ASL
    ASL
    STA     WV_T0
    LDA     WV_BX
    LSR
    LSR
    ORA     WV_T0
    CLC
    ADC     MAP
    STA     $00
    LDA     WV_T1
    ADC     MAP + 1
    STA     $01
    LDY     #$00
    LDA     ($00),y                     ; the 64 x 64 block
    LDX     #BLOCKS
    JSR     wide_quarter
    LDY     #$00
    LDA     ($00),y                     ; the 32 x 32 block
    LDX     #METATILES
    PHA
    LDA     WV_BX                       ; its quarter: by the blocks' bit 0 this time
    ASL
    STA     WV_T0
    LDA     WV_BY
    ASL
    ASL
    STA     WV_T1
    PLA
    JSR     wide_quarter_of
    LDY     #$00
    LDA     ($00),y                     ; the metatile
    TAY
    LDA     (PALETTES),y
    RTS

; $00/$01 = the table at zero page X + 4 A + the quarter of (WV_BX, WV_BY) by their bit 1 (top
; left, top right, bottom left, bottom right); wide_quarter_of with WV_T0 / WV_T1 holding the
; column's and the row's bit at bit 1 and bit 2.
wide_quarter:
    PHA
    LDA     WV_BX
    STA     WV_T0
    LDA     WV_BY
    ASL
    STA     WV_T1
    PLA
wide_quarter_of:
    PHA
    LDA     #$00
    STA     $01
    PLA
    ASL
    ROL     $01
    ASL
    ROL     $01
    STA     $00
    LDA     WV_T0                       ; + column bit 1 >> 1
    LSR
    AND     #$01
    ORA     $00
    STA     $00
    LDA     WV_T1                       ; + row bit 1 (at bit 2 of WV_T1) >> 1
    LSR
    AND     #$02
    ORA     $00
    CLC
    ADC     $00,x
    STA     $00
    LDA     $01
    ADC     $01,x
    STA     $01
    RTS
.endif

; The free slot search ($D7CF, in place of LDA $0400,X): none while a sleeping enemy runs.
wide_slot_search:
    LDA     WV_FROZEN
    BEQ     @search
    LDA     #$00                        ; Z set: no slot
    RTS
@search:
    LDA     $0400,x
    JMP     SLOT_SEARCH_GO

; A sound request ($DECC, in place of STA $E1 / TXA): none while a sleeping enemy runs.
wide_sound:
    PHA
    LDA     WV_FROZEN
    BEQ     @play
    PLA
    RTS
@play:
    PLA
    STA     $E1
    TXA
    JMP     SOUND_GO

; ---------------------------------------------------------------------------- ;
; The hit boxes in 16 bits. The game's are on the screen, 8-bit: slots 0-5 register theirs at
; $7C + 3 slot (x, y, the damage; $D7A0), an object tests its box against them ($D6CD, all; $D71F,
; the player's), each x the low byte only: in the margins an enemy at x 300 met a shot at 44.
.ifndef OTHER_BUILD

; A hit box registered ($D7A7, in place of LDA $3E / STA $7C,X): its x's high byte kept too, from
; the object's position test (0 without one).
wide_register:
    LDA     WV_VALID
    BEQ     @high
    LDA     WV_BASEH
@high:
    STA     WV_ENTH,x
    LDA     SCREEN_X
    STA     HITBOXES,x
    RTS

; The object's box against all the hit boxes ($D6CD, the whole routine, from $D697 / $D711): as
; the game's, the x in 16 bits when the enemies show in the margins. A hit: X the box, $45 its
; damage, back to the caller; none: back to the caller's caller with A = $FF. A sleeping enemy hit
; wakes (WV_WOKE), its routine going on awake (sounds, new objects).
wide_hit_scan:
    STA     $44
    JSR     wide_box_left
    JSR     wide_real_player
    LDX     #$0F
@entry:
    LDA     HITBOXES + 2,x
    BMI     @next
    BEQ     @next
    STA     $45
    LDA     HITBOXES,x                  ; the game's 8-bit test
    SEC
    SBC     $00
    CMP     OBJ_WIDTH
    BEQ     @x
    BCS     @next
@x:
    LDA     WV_ME                       ; and in 16 bits with the enemies in the margins
    BEQ     @y
    JSR     wide_box_x16
    BNE     @next
@y:
    LDA     HITBOXES + 1,x
    SEC
    SBC     $01
    CMP     $41
    BEQ     @hit
    BCC     @hit
@next:
    DEX
    DEX
    DEX
    BPL     @entry
    JSR     wide_aimed_player
    PLA
    PLA
    LDA     #$FF
    RTS
@hit:
    JSR     wide_aimed_player
    LDA     WV_FROZEN
    BEQ     @rts
    LDA     #$00
    STA     WV_FROZEN
    INC     WV_WOKE
@rts:
    RTS

; The object's box against the player's ($D71F, the whole routine): A = 0 and the player's box
; marked hit ($44, bit 7), else A = $FF. A sleeping enemy touches nothing (the game's wait: its
; state is put back).
wide_hit_player:
    STA     $44
    JSR     wide_box_left
    LDA     HITBOXES + 2
    BMI     @miss
    BEQ     @miss
    LDA     WV_FROZEN
    BNE     @miss
    LDA     HITBOXES + 2
    STA     $45
    JSR     wide_real_player
    LDA     HITBOXES
    SEC
    SBC     $00
    CMP     OBJ_WIDTH
    BEQ     @x
    BCS     @miss_aimed
@x:
    LDA     WV_ME
    BEQ     @y
    LDX     #$00
    JSR     wide_box_x16
    BNE     @miss_aimed
@y:
    JSR     wide_aimed_player
    LDA     HITBOXES + 1
    SEC
    SBC     $01
    CMP     $41
    BEQ     @hit
    BCS     @miss
@hit:
    LDA     $44
    ORA     #$80
    STA     HITBOXES + 2
    LDA     #$00
    RTS
@miss_aimed:
    JSR     wide_aimed_player
@miss:
    LDA     #$FF
    RTS

; While wide_aim shows the player's box x to an enemy, the real one for a hit test, and back.
wide_real_player:
    LDA     WV_SWAP
    BEQ     @rts
    LDA     HITBOXES
    STA     WV_AIMED
    LDA     WV_REAL
    STA     HITBOXES
@rts:
    RTS
wide_aimed_player:
    LDA     WV_SWAP
    BEQ     @rts
    LDA     WV_AIMED
    STA     HITBOXES
@rts:
    RTS

; $00, $01: the box's left and top edges on the screen ($3E - w/2, $3F - h/2), as the game's;
; WV_LEFT the left edge in 16 bits (the high byte the position test's).
wide_box_left:
    LDA     OBJ_WIDTH
    LSR
    STA     $00
    LDA     SCREEN_X
    SEC
    SBC     $00
    STA     $00
    STA     WV_LEFTL
    LDA     WV_VALID
    BEQ     @high
    LDA     WV_BASEH
@high:
    SBC     #$00
    STA     WV_LEFTH
    LDA     $41
    LSR
    STA     $01
    LDA     $3F
    SEC
    SBC     $01
    STA     $01
    RTS

; Z set when hit box X's x is within 0-255 of the box's left edge in 16 bits (the 8-bit test
; passed): the difference's high byte 0.
wide_box_x16:
    LDA     HITBOXES,x
    SEC
    SBC     WV_LEFTL
    LDA     WV_ENTH,x
    SBC     WV_LEFTH
    RTS
.endif

; Hit box X's x: the player's real one while wide_aim shows another.
wide_entry_x:
    CPX     #$00
    BNE     @box
    LDA     WV_SWAP
    BEQ     @box
    LDA     WV_REAL
    RTS
@box:
    LDA     HITBOXES,x
    RTS

; An awake enemy shown in a margin (its position test, slot 8 up, its 16-bit x out of 0-255):
; its routine aims at the player from the screen x of both, 8-bit ($7C - $3E: at x 300 the player
; at 144 looked to its right). Until its sprites are copied (wide_copy) the player's hit box x is
; the enemy's $3E plus their 16-bit distance, held within -128 to 127: the right side and, near,
; the right distance.
wide_aim:
    LDA     WV_MCUR
    BEQ     @rts
    LDA     WV_FROZEN
    BNE     @rts
    LDA     SLOT
    CMP     #FIRST_ENEMY
    BCC     @rts
    LDA     WV_BASEH
    BEQ     @rts
    LDX     #$00
    JSR     wide_entry_x                ; the player's 16-bit x less the enemy's
    STA     WV_T2
    SEC
    SBC     SCREEN_X
    STA     WV_T0
    LDA     WV_ENTH
    SBC     WV_BASEH
    BMI     @left
    BNE     @far_right
    LDA     WV_T0
    BPL     @set
@far_right:
    LDA     #$7F
    BNE     @set
@left:
    CMP     #$FF
    BNE     @far_left
    LDA     WV_T0
    BMI     @set
@far_left:
    LDA     #$80
@set:
    CLC
    ADC     SCREEN_X
    PHA
    LDA     WV_SWAP
    BNE     @kept
    LDA     WV_T2
    STA     WV_REAL
    INC     WV_SWAP
@kept:
    PLA
    STA     HITBOXES
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The windows that grow with the margin (16-pixel units, the difference masked to 7 bits).

; The area list's spawn window ($CAA4, in place of AND #$7F / CLC / ADC #$06 / CMP #$1C; A = the
; entry's column of 16 pixels less the camera's): an enemy spawns within [-K, 22 + K) of the
; screen's left edge (the game's [0, 22): it masks the difference before adding 6).
wide_spawn_window:
.ifndef OTHER_BUILD                     ; (the Japanese and European builds: [0, 22 + K), no
    CLC                                 ; slots kept for them)
    ADC     WV_K
.endif
    AND     #$7F
    CLC
    ADC     #$06
    STA     WV_T0
    LDA     WV_K
    ASL
    ADC     #$1C
    STA     WV_T1
    LDA     WV_T0
    CMP     WV_T1
    RTS

.ifndef OTHER_BUILD
; The list's enemy gets a slot ($CAD5, in place of LDX #$70 / LDA #$08 / STA $57), with
; margin_reserve: one past the game's window ([0, 22), the entry's column $49) takes one only when
; two of the ten are free, otherwise it is not made this time, nor marked as made (the game marks
; an entry it finds no slot for, $CAF0, and makes it no more for a while), the list going on; one
; within the game's window that finds none takes the slot of a hidden enemy (type 1, not out yet)
; past that window, which is unmarked ($F8 + slot = $FF, as the game's removal $D823) and made
; again later.
wide_spawn_slot:
    LDA     WV_OPTS_HI
    AND     #OPT_RESERVE
    BEQ     @game
    JSR     wide_free_slots
    LDA     $49
    SEC
    SBC     CAM_XH
    AND     #$7F
    CMP     #22
    BCC     @window
    CPY     #$02
    BCS     @game
    PLA                                 ; not now: back to the game's caller
    PLA
    INC     $8E
    RTS
@window:
    CPY     #$00
    BNE     @game
    LDX     #$70                        ; a hidden enemy past the window
    LDY     #FIRST_ENEMY
@hidden:
    LDA     $0400,x
    CMP     #$01
    BNE     @next
    LDA     $0403,x
    SEC
    SBC     CAM_XH
    AND     #$7F
    CMP     #22
    BCC     @next
    LDA     #$00                        ; parked: back in the list
    STA     $0400,x
    LDA     #$FF
    STA     $00F8,y
    BNE     @game
@next:
    TXA
    CLC
    ADC     #$0E
    TAX
    INY
    CPY     #FIRST_ENEMY + 10
    BNE     @hidden
@game:
    LDX     #$70
    LDA     #$08
    STA     SLOT
    RTS

; Y = the free enemy slots (8-17).
wide_free_slots:
    LDX     #$70
    LDY     #$00
@slot:
    LDA     $0400,x
    BNE     @busy
    INY
@busy:
    TXA
    CLC
    ADC     #$0E
    TAX
    CPX     #$70 + 10 * $0E
    BNE     @slot
    RTS
.endif

; A hidden enemy's removal ($8141 in bank 6, $8B0E in bank 4, in place of CLC / ADC #$08 /
; AND #$7F / CMP #$20): removed outside [-8 - K, 24 + K).
wide_hidden_far:
    CLC
    ADC     #$08
    CLC
    ADC     WV_K
    AND     #$7F
    STA     WV_T0
    LDA     WV_K
    ASL
    ADC     #$20
    STA     WV_T1
    LDA     WV_T0
    CMP     WV_T1
    RTS

; ---------------------------------------------------------------------------- ;
; What the game makes at its screen's edge, made at the wide picture's with margin_edge_spawns
; (WV_KE = K, else 0): the side view's insects of the generators ($A29E: 16 pixels in from the
; left or right edge, x high = camera + 1 or + 15) and the overhead view's ($B50B: + 1 by
; INC $0403,X, or + 15).
.ifndef OTHER_BUILD

; The side view ($A2BC, in place of CLC / ADC $1D; A = 1 or $0F).
wide_edge_side:
    CMP     #$01
    BNE     @right
    SEC
    SBC     WV_KE
    JMP     @camera
@right:
    CLC
    ADC     WV_KE
@camera:
    CLC
    ADC     CAM_XH
    RTS

; The overhead view, from the left ($B526, in place of INC $0403,X).
wide_edge_left:
    LDA     $0403,x
    CLC
    ADC     #$01
    SEC
    SBC     WV_KE
    STA     $0403,x
    RTS

; From the right ($B534, in place of CLC / ADC #$0F).
wide_edge_right:
    CLC
    ADC     #$0F
    CLC
    ADC     WV_KE
    RTS
.endif

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; with or without the widescreen):
; the game's loop waits for the frame ($C3D5, in place of JSR $E936) with the camera of the
; picture the NMI is about to show set; it is reported to Zaxnes: $1D:$1C in sixteenths of a
; pixel, a whole number of pixels (the game rounds it); when it moved as far as the player (slot
; 0, $0403:$0402) did, its fraction is the player's (the camera follows him a fixed distance
; behind: 1.5 pixels a frame running, the camera 2 and 1 in turn).
.ifndef OTHER_BUILD
wide_smooth:
    LDA     WIDE_OPTIONS
    AND     #OPT_SMOOTH
    BEQ     @wait
    LDA     CAM_XH                      ; the camera's pixels
    STA     REPORT + 2
    LDA     CAM_XL
    LSR     REPORT + 2
    ROR
    LSR     REPORT + 2
    ROR
    LSR     REPORT + 2
    ROR
    LSR     REPORT + 2
    ROR
    STA     REPORT + 1
    SEC                                 ; its move this frame
    SBC     WV_CAM_PREV
    STA     WV_T0
    LDA     REPORT + 1
    STA     WV_CAM_PREV
    LDA     PLAYER_XH                   ; the player's pixels (low byte)
    STA     WV_T1
    LDA     PLAYER_XL
    LSR     WV_T1
    ROR
    LSR     WV_T1
    ROR
    LSR     WV_T1
    ROR
    LSR     WV_T1
    ROR
    TAX
    SEC
    SBC     WV_PX_PREV
    STX     WV_PX_PREV
    CMP     WV_T0
    BNE     @still
    LDA     WV_T0
    BEQ     @still
    LDA     PLAYER_XL                   ; his fraction
    ASL
    ASL
    ASL
    ASL
    JMP     @fraction
@still:
    LDA     #$00
@fraction:
    STA     REPORT + 3
    LDA     #$03
    STA     REPORT
@wait:
    JMP     FRAME_WAIT
.endif

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1).

; Damage ($D6A2, in place of LDA $53 / SEC / SBC $45): the player (slot 0) keeps its health,
; carry set as when the damage leaves some.
wide_hurt:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BEQ     @hurt
    LDA     SLOT
    BNE     @hurt
    LDA     HEALTH
    SEC
    RTS
@hurt:
    LDA     HEALTH
    SEC
    SBC     DAMAGE
    RTS

; Damage the side view's and the overhead view's hazards take away (bank 6 $8605 and $89A7,
; bank 4 $8DE6, in place of EOR #$FF / CLC / ADC #$01 / CLC / ADC $53: the health less A): the
; player keeps its health, carry set as when the damage leaves some.
wide_lose:
    PHA
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BEQ     @lose
    LDA     SLOT
    BNE     @lose
    PLA
    LDA     HEALTH
    SEC
    RTS
@lose:
    PLA
    EOR     #$FF
    CLC
    ADC     #$01
    CLC
    ADC     HEALTH
    RTS

; A hit in the overhead view (bank 4 $8C94, in place of LDA $53 / SEC / SBC #$20): none for the
; player.
wide_hurt_32:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BEQ     @hurt
    LDA     SLOT
    BNE     @hurt
    LDA     HEALTH
    SEC
    RTS
@hurt:
    LDA     HEALTH
    SEC
    SBC     #$20
    RTS

; A fall (bank 6 $82C8, in place of the 17 bytes that take 64 from the health, or all of it past
; a speed of $40): none for the player.
wide_fall:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BEQ     @fall
    LDA     SLOT
    BEQ     @rts
@fall:
    LDA     FALL_SPEED
    CMP     #$40
    BCS     @dead
    LDA     HEALTH
    SEC
    SBC     #$40
    BCS     @set
@dead:
    LDA     #$00
@set:
    STA     HEALTH
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (option bit 0): a new game ($C2BC, in place of LDA #$08 / STA $14, area 1) starts
; with the game's own area select (up / down the area: 01-08 the areas, 09-16 their dungeons;
; Start), then goes on as a new game does past its opening scene (made for area 1: $C2C0
; JSR $CDBA is done here, JSR $F5D9 skipped, back at $C2C6).
wide_new_game:
    LDA     WIDE_OPTIONS
    AND     #OPT_LEVEL_SELECT
    BEQ     @first
    JSR     AREA_SELECT
    JSR     NEW_GAME_INIT
    PLA                                 ; not back to $C2C0
    PLA
    JMP     NEW_GAME_GO
@first:
    LDA     #$08
    STA     AREA
    RTS

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $8000, error, "widescreen code past the window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Blaster Master (USA) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Blaster Master (USA).nes> [out.bps]
       python -I tools/build.py <Blaster Master (USA), (Europe) or Chou-Wakusei Senki MetaFight
                                (Japan).nes> --pack <out.zxpk> [--ntsc]

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank the widescreen extension's PRG window shows at $5800-$7FFF (Zaxnes opens it at
   power-on for this patch: bank 8, page 0).
2. Lays the PRG-ROM out as 16 banks: the game's 8 where they were, the hack's bank 8, banks
   9-14 of $FF, and the game's fixed bank again as bank 15, the one MMC1 fixes at $C000 (Zaxnes'
   MMC1 fixes bank 15 modulo the bank count).
3. Writes the hooks into the game's banks, each checked against the bytes it replaces (those of
   the fixed bank into both its copies).
4. Writes build/blastermasterwide.nes (header: 16 PRG banks) and, if asked, the BPS patch (data
   without iNES header; the game's banks moved or copied come from the player's ROM).

With --pack, a Zaxnes hack pack, format 2, instead, written by Zaxnes' shared builder
(tools/hackpack.py of Zaxnes, its folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (and
the ROM hacks that put the game on MMC3), each hook a 16 KiB bank and a CPU address, the
widescreen in groups ("core", Base: the settings and the sprites in the margins; "enemies": the
enemies of the margins, sleeping ones included) with checks of the game's code the hack relies
on; the aids, "invincible" and "level_select", components of their own (their code in the zone,
applied while their option is on, with or without the widescreen); src/wide.s assembled with
PACK for $2000, the zone fantôme, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked; the hooks as offsets in the PRG-ROM, the ROM keeping its size. Chou-Wakusei
Senki MetaFight (Japan) (-D JAPAN) and Blaster Master (Europe) (-D EUROPE, PAL, with an NTSC twin
for the ROMs of its code whose header says NTSC: --ntsc) get packs of their own, without the
level selector (they start a game otherwise): the same RAM and routines, their code laid out
otherwise.

WIDE_DEFINES=<names, comma-separated> assembles the pack with those defines too (test builds:
NO_WINDOW leaves the terrain of the margins' objects as the game's).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x3F0FD764
JAPAN = 0x039B4A9C              # Chou-Wakusei Senki MetaFight (Japan)
EUROPE = 0x8106E694
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
CHR_SIZE = 0x20000
TARGET_BANKS = 16
HACK_BANK = 8
FIXED = 7
CODE_START = 0x5800
PACK_START = 0x2000             # the pack's code: the zone fantôme, below the extension at $3000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def hooks(sym):
    """The patches: (bank, address, original bytes, new bytes); bank 7 is the fixed one."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The frame's wait: the extension's settings.
    put(7, 0xE936, 'a9 80 85 12', jsr(sym['wide_frame']))
    # An object's place on the screen, and its sprites to OAM.
    put(7, 0xEF2B, 'a5 48 38', jmp(sym['wide_position']))
    put(7, 0xEC73, 'a5 3c f0', jmp(sym['wide_copy']))
    # Sleeping enemies: coming out of hiding (side view, overhead), the object loop, no new
    # object or sound while one runs.
    put(6, 0x8134, 'a6 57 bd 50 01', jsr(sym['wide_come_out']))
    put(4, 0x8B01, 'a6 57 bd 50 01', jsr(sym['wide_come_out']))
    put(7, 0xC987, '20 a4 c9', jsr(sym['wide_run']))
    put(7, 0xD7CF, 'bd 00 04', jmp(sym['wide_slot_search']))
    put(7, 0xDECC, '85 e1 8a', jmp(sym['wide_sound']))
    # The windows that grow with the margin: the list's spawning, a hidden enemy's removal.
    put(7, 0xCAA4, '29 7f 18 69 06 c9 1c', jsr(sym['wide_spawn_window']))
    put(6, 0x8141, '18 69 08 29 7f c9 20', jsr(sym['wide_hidden_far']))
    put(4, 0x8B0E, '18 69 08 29 7f c9 20', jsr(sym['wide_hidden_far']))
    # Invincibility: damage, a fall.
    put(7, 0xD6A2, 'a5 53 38 e5 45', jsr(sym['wide_hurt']))
    put(6, 0x82C8, 'a5 4d c9 40 b0 07 a5 53 38 e9 40 b0 02 a9 00 85 53', jsr(sym['wide_fall']))
    for bank, address in ((6, 0x8605), (6, 0x89A7), (4, 0x8DE6)):
        put(bank, address, '49 ff 18 69 01 18 65 53', jsr(sym['wide_lose']))
    put(4, 0x8C94, 'a5 53 38 e9 20', jsr(sym['wide_hurt_32']))
    # Level select: a new game.
    put(7, 0xC2BC, 'a9 08 85 14', jsr(sym['wide_new_game']))
    # The USA build only (2026-12-24): the hit boxes in 16 bits (registered, tested against all,
    # against the player's), what the game makes at its screen's edge, the camera reported.
    if 'wide_register' in sym:
        put(7, 0xD7A7, 'a5 3e 95 7c', jsr(sym['wide_register']))
        put(7, 0xD6CD, '85 44 a5 40 4a', jmp(sym['wide_hit_scan']))
        put(7, 0xD71F, '85 44 a5 40 4a', jmp(sym['wide_hit_player']))
        put(6, 0xA2BC, '18 65 1d', jsr(sym['wide_edge_side']))
        put(4, 0xB526, 'fe 03 04', jsr(sym['wide_edge_left']))
        put(4, 0xB534, '18 69 0f', jsr(sym['wide_edge_right']))
        put(7, 0xC3D5, '20 36 e9', jsr(sym['wide_smooth']))
        put(7, 0xCAD5, 'a2 70 a9 08 85 57', jsr(sym['wide_spawn_slot']))
    return out


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(pack=False, defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    start, size = (PACK_START, PACK_SIZE) if pack else (CODE_START, BANK_SIZE)
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${start:04X}, size = ${size:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + (['-D', 'PACK'] if pack else [])
                   + [a for d in defines for a in ('-D', d)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack_place(offset, address):
    """The place of format 2 for `offset` in the PRG-ROM, run at `address`: its 16 KiB bank, and
    the address with the offset's place in that bank (an 8 KiB bank's half of it)."""
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


# Where the Japanese and European builds have the USA's places the pack hooks or checks: (bank,
# address) of the USA's, then theirs (the same instructions and RAM; the USA's bank 4 is their bank 3
# and 5).
PLACES = {
    'japan': {(7, 0xE936): (7, 0xF2B5), (7, 0xEF2B): (7, 0xF7F9), (7, 0xEC73): (7, 0xF541),
              (7, 0xC987): (7, 0xC8CF), (7, 0xD7CF): (7, 0xD6A9), (7, 0xDECC): (7, 0xEC26),
              (7, 0xCAA4): (7, 0xCA24), (7, 0xD6A2): (7, 0xD57C), (6, 0x8134): (6, 0x8134),
              (4, 0x8B01): (3, 0x81AA), (6, 0x8141): (6, 0x8141), (4, 0x8B0E): (3, 0x81B7),
              (6, 0x82C8): (6, 0x82C8), (6, 0x8605): (6, 0x8603), (6, 0x89A7): (6, 0x89A5),
              (4, 0x8DE6): (3, 0x8492), (4, 0x8C94): (3, 0x833D),
              (7, 0xEFD7): (7, 0xF8A5), (7, 0xE6BE): (7, 0xF03B), (7, 0xC9A4): (7, 0xC8EC),
              (7, 0xD7D2): (7, 0xD6AC), (7, 0xDECF): (7, 0xEC29)},
    'europe': {(7, 0xE936): (7, 0xF66A), (7, 0xEF2B): (7, 0xFA99), (7, 0xEC73): (7, 0xF787),
               (7, 0xC987): (7, 0xC93F), (7, 0xD7CF): (7, 0xD6FA), (7, 0xDECC): (7, 0xE00E),
               (7, 0xCAA4): (7, 0xCA3F), (7, 0xD6A2): (7, 0xD5B5), (6, 0x8134): (6, 0x8134),
               (4, 0x8B01): (5, 0x8B11), (6, 0x8141): (6, 0x8141), (4, 0x8B0E): (5, 0x8B1E),
               (6, 0x82C8): (6, 0x82E5), (6, 0x8605): (6, 0x862D), (6, 0x89A7): (6, 0x89D5),
               (4, 0x8DE6): (5, 0x8E19), (4, 0x8C94): (5, 0x8CA9),
               (7, 0xEFD7): (7, 0xFB45), (7, 0xE6BE): (7, 0xF1B7), (7, 0xC9A4): (7, 0xC95C),
               (7, 0xD7D2): (7, 0xD6FD), (7, 0xDECF): (7, 0xE011)},
}
# Their hooks whose bytes differ (the JSR's target moved).
ORIGINAL = {'japan': {0xC987: '20 ec c8'}, 'europe': {0xC987: '20 5c c9'}}

# The groups past the core: (address of the hook).
GROUPS = {
    'enemies': {0x8134, 0x8B01, 0xC987, 0xD7CF, 0xDECC, 0xCAA4, 0x8141, 0x8B0E,
                0xD7A7, 0xD6CD, 0xD71F, 0xA2BC, 0xB526, 0xB534, 0xCAD5},
    'smooth scroll': {0xC3D5},
    'invincible': {0xD6A2, 0x82C8, 0x8605, 0x89A7, 0x8DE6, 0x8C94},
    'level select': {0xC2BC},
}

# The game's code the hack's code relies on, by group: (address, length) in the fixed bank,
# checked by Zaxnes to be the reference ROM's bytes. Core: the position test's tail, the byte that
# keeps the sprites moving in OAM. Enemies: an object's routine, the slot search and the sound
# request where the hooks go on. Level select: the game's area select and a new game's start.
CHECKS = {
    'core': [(0xEFD7, 3), (0xE6BE, 1)],
    'enemies': [(0xC9A4, 3), (0xD7D2, 3), (0xDECF, 3)],
    # The USA build's (2026-12-24): the bank switch and the area's banks the terrain window
    # reads the map with, the terrain ring's base.
    'enemies usa': [(0xE61B, 3), (0xC9F4, 16), (0xD2D6, 2)],
    'level select': [(0xF465, 3), (0xCDBA, 3), (0xC2C6, 3)],
}


def pack(data, crc, out, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    build = {JAPAN: 'japan', EUROPE: 'europe'}.get(crc)
    code, sym = assemble(pack=True, defines=([build.upper()] if build else []) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d])
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name = {'japan': 'Chou-Wakusei Senki MetaFight (Japan)', 'europe': 'Blaster Master (Europe)'}.get(
        build, 'Blaster Master (USA)') + (' (NTSC)' if build == 'europe' and ntsc else '')
    region = 'pal' if build == 'europe' and not ntsc else 'ntsc'
    pack = hackpack.Pack(name + ' widescreen', code[:used], region=region, mappers=(1, 4))
    widescreen = pack.component('widescreen')
    groups = {'core': widescreen.group('core', label='Base', label_fr='Base')}
    groups['enemies'] = widescreen.group('enemies', requires=['core'],
                                         label='Enemies in the margins',
                                         label_fr='Ennemis dans les marges')
    # The aids: components of their own, applied while their option is on, with or without the
    # widescreen (their code in the zone, their hooks their own).
    for group, label, label_fr in (('invincible', 'Invincible', 'Invincible'),
                                   ('level select', 'Level select', 'Sélecteur de niveau'),
                                   ('smooth scroll', 'Smooth scrolling (from game RAM)',
                                    'Défilement lissé (RAM du jeu)')):
        if not (build and group in ('level select', 'smooth scroll')):
            key = group.replace(' ', '_')
            groups[group] = pack.component(key).group(key, label=label, label_fr=label_fr)

    def place(bank, address):
        """The build's bank and address for the USA's, and its offset in the PRG-ROM."""
        if build:
            bank, address = PLACES[build][(bank, address)]
        return bank, address, bank * BANK_SIZE + address - (0xC000 if bank == FIXED else 0x8000)

    for group, checks in CHECKS.items():
        if group == 'enemies usa':
            if build:
                continue
            group = 'enemies'
        for address, length in checks:
            if group in groups:
                bank, at_address, at = place(FIXED, address)
                groups[group].check(*pack_place(at, at_address), length)
    for bank, address, original, new in hooks(sym):
        group = next((g for g, hooked in GROUPS.items() if address in hooked), 'core')
        if group not in groups:
            continue
        if build and address in ORIGINAL[build]:
            original = bytes.fromhex(ORIGINAL[build][address])
        bank, at_address, at = place(bank, address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        groups[group].hook(*pack_place(at, at_address), original, bytes(new))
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
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        assert crc in (SOURCE_CRC, JAPAN, EUROPE), 'not a known build of Blaster Master'
        pack(data, crc, sys.argv[3], ntsc='--ntsc' in sys.argv[4:])
        return
    assert crc == SOURCE_CRC, 'not Blaster Master (USA)'
    code, sym = assemble()
    assert len(code) == BANK_SIZE
    banks = [bytearray(data[n * BANK_SIZE:(n + 1) * BANK_SIZE]) for n in range(PRG_BANKS)]
    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    for bank, address, original, new in hooks(sym):
        if address in skip:
            continue
        at = address - (0xC000 if bank == FIXED else 0x8000)
        assert banks[bank][at:at + len(original)] == original, \
            f'bank {bank} ${address:04X}: not the expected bytes'
        banks[bank][at:at + len(new)] = new
    fill = bytes([0xFF]) * BANK_SIZE
    layout = banks + [bytearray(code)] + [bytearray(fill)] * (TARGET_BANKS - PRG_BANKS - 2) + [banks[FIXED]]
    target = b''.join(bytes(b) for b in layout) + data[PRG_SIZE:]

    out_header = bytearray(image[:header])
    if header:
        out_header[4] = TARGET_BANKS
    out = os.path.join(ROOT, 'build', 'blastermasterwide.nes')
    open(out, 'wb').write(bytes(out_header) + target)
    print(f'{out}: data CRC {zlib.crc32(target):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        last = (TARGET_BANKS - 1) * BANK_SIZE
        moved = [(last, last + BANK_SIZE, FIXED * BANK_SIZE),
                 (TARGET_BANKS * BANK_SIZE, TARGET_BANKS * BANK_SIZE + CHR_SIZE, PRG_SIZE)]
        patch = make_bps.make(data, target, moved)
        open(sys.argv[2], 'wb').write(patch)
        print(f'{sys.argv[2]}: {len(patch)} bytes')


if __name__ == '__main__':
    main()
```

### C. `tools/make_bps.py`

```python
"""Writes a BPS patch from an original ROM's data to the widescreen build's, both without their
iNES header.

Only the bytes the hack writes travel in the patch (TargetRead); everything else is copied from the
player's own ROM: SourceRead where a byte sits where it was, SourceCopy for data the build moved
(the CHR-ROM, after the PRG bank the hack adds). The patch carries no data of the game.
"""

import zlib


def number(value):
    out = bytearray()
    while True:
        low = value & 0x7F
        value >>= 7
        if value == 0:
            out.append(0x80 | low)
            return bytes(out)
        out.append(low)
        value -= 1


def make(source, target, moved=()):
    """`moved`: (target start, target end, source start) of data the build moved."""
    patch = bytearray(b'BPS1')
    patch += number(len(source)) + number(len(target)) + number(0)
    source_relative = 0
    target_relative = 0

    def origin(position):
        """Where target byte `position` comes from in the source, when it may come from there."""
        for start, end, from_ in moved:
            if start <= position < end:
                return from_ + position - start
        return position

    position = 0
    while position < len(target):
        def same(at):
            at_source = origin(at)
            return at_source < len(source) and source[at_source] == target[at]

        copied = same(position)
        shifted = origin(position) != position
        end = position
        while end < len(target) and same(end) == copied and (origin(end) != end) == shifted:
            end += 1
        length = end - position
        pending_start = position
        if not copied:
            # Bytes of the hack; a run of one value (the bank's $FF fill) as its first byte, then
            # a TargetCopy of it.
            run = position
            while position < end:
                run = position + 1
                while run < end and target[run] == target[position]:
                    run += 1
                if run - position >= 8:
                    if pending_start < position:
                        patch += number(((position - pending_start - 1) << 2) | 1) + target[pending_start:position]
                    patch += number(1) + target[position:position + 1]
                    delta = position - target_relative
                    patch += number(((run - position - 2) << 2) | 3)
                    patch += number((abs(delta) << 1) | (1 if delta < 0 else 0))
                    target_relative = position + (run - position - 1)
                    pending_start = run
                position = run
            if pending_start < end:
                patch += number(((end - pending_start - 1) << 2) | 1) + target[pending_start:end]
        elif not shifted:
            patch += number(((length - 1) << 2) | 0)
        else:
            start = origin(position)
            delta = start - source_relative
            patch += number(((length - 1) << 2) | 2)
            patch += number((abs(delta) << 1) | (1 if delta < 0 else 0))
            source_relative = start + length
        position = end
    patch += zlib.crc32(source).to_bytes(4, 'little')
    patch += zlib.crc32(target).to_bytes(4, 'little')
    patch += zlib.crc32(bytes(patch)).to_bytes(4, 'little')
    return bytes(patch)
```
