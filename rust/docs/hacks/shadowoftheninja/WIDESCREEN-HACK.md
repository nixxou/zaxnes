# Shadow of the Ninja (USA): the widescreen hack

This document describes completely the modification of *Shadow of the Ninja (USA)* (Natsume,
MMC3) that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces: with them the pack can be
rebuilt identically.

The background of the margins is not the hack's work: the emulator's Shadow of the Ninja margin
decoder (`rust/crates/zax-nes/src/wide_decode/shadow_of_the_ninja.rs`, see section 2) reads the
stage's map in PRG-ROM and widens the unpatched game on its own. The hack is the game's
**advanced mode**: the objects, which live and show in the margins.

Studied from the owner's byte-identical disassembly (`shadowoftheninjawide/disasm`, its
`SOURCE.txt`; note that the listing puts every switchable bank at `$8000` and the fixed pair at
`$C000`, while the game runs MMC3 PRG mode 1: bank 14 at `$8000`, bank 15 at `$E000`, R7 at `$A000`
and R6 at `$C000`; the addresses below are the ones the CPU runs, `tools/dis.py` lists them).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Shadow of the Ninja (USA)*, MMC3, 128 KiB PRG (16 banks of 8 KiB), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `DDD90C39` (the whole file with its header: CRC-32 `F74A04AB`) |
| Pack | `shadow-of-the-ninja-usa-widescreen.zxpk` (`tools/build.py <rom> --pack <out>`, `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`) |
| Changes | no byte of the ROM: the hooks are applied in memory by Zaxnes, the code runs in the zone fantôme |

The pack is format 2, written by Zaxnes' shared builder (`hackpack.py`): NTSC, MMC3, each hook a
16 KiB bank and a CPU address with the game's bytes it replaces, checked and applied by Zaxnes;
the ROM keeps its size. `src/wide.s` is assembled for `$2000`: the zone fantôme, which Zaxnes
shows to instruction fetches only, from power-on, the extension unlocked (no reset hook); its
registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the
cartridge's). The code reads no data of its own (the game's data reads at `$2000`-`$3FFF` reach
the PPU). Components: `widescreen` (one group, "Base"), and the aids `invincible`,
`smooth_scroll` and `level_select`, each applied while its option is on, with or without the widescreen.

## 2. The margins: the margin decoder

The game draws a stage's columns and rows (bank 4 `$A0C3`, `$A118`) from four pointers the stage's
descriptor sets (bank 8 `$A0A3`, 28 bytes per stage from `$A153`), into the stage's bank of
tables, which `$F44A` maps at `$C000` (the byte of `$F470 + stage`, `$40`: banks 11, 7, 6, 5):

* the map `($5C)`: a byte per screen of 256 x 256 pixels, 16 screens a row;
* screen `s`: 64 bytes at `($34) + 64 s`, 8 rows of 8 blocks of 32 x 32 pixels, row first;
* block `m`: 4 bytes at `($32) + 4 m`, its 16 x 16 pieces column first, each its sub-palette in
  bits 6-7 and the piece in bits 0-5;
* piece `b`: CHR tiles `($30) + 4 b` to `+ 3`, column first.

The camera is `$37:$36` across and `$39:$38` down, in 16ths of a pixel; objects keep their places
the same way. The nametables hold the world y modulo 240 (`$A28A`): the decoder places a row by
the PPU's address and the camera, a row whose centre matches the map at 20 of its 32 columns is
decoded (a row past the 30 the game keeps, at the screen's bottom, holds the instance 240 pixels
up: the centre says which). The margins show the map within the part of the stage the camera may
show (its limits `$27:$26`-`$29:$28`, which the stage's scripts move, the right one the screen's
left edge); past it the map holds another part of the stage (the end of the first part, `$40` =
0, left of the second) and the margins show the backdrop. Rows the map does not explain (a boss drawn into the background, the
stage cards) keep the nametables, which the hack hides (extents 0): their margins stay empty. The
whole of a stage scrolls both ways; the decoder follows the vertical scroll (no vertical margin).

## 3. What the game does, and what changes

The main loop (`$E0BD`) waits for the NMI (`$E109`), plays the sound, then runs the game's state
(`$E5B8`, `$02`; 0 the play, `$FED5`): the pad, the sprite page's reset (`$E4E2`), the stage's
scripts (bank 8 `$A5AE`), the scroll (`$A03A`), the objects of slots 0-7 (bank 4 `$AB69`), the
enemies of slots 8-15 (`$8F88`), the effects (bank 4 `$B049`), the enemy list (bank 6 `$C000`),
the camera's follow and the columns and rows the scroll needs.

| Game routine | Original | Hack |
|---|---|---|
| state dispatch (`$E0D6`, `JSR $E5B8`) | | `wide_frame`: the extension's settings for the frame (section 4), then the state |
| sprite builder's loops (bank 14 `$85EA`, `$85FC`: `JSR $8602`, `JSR $86C6`) | a picture's origin is its place minus the camera, 12-bit pixels; each sprite's 8-bit x (origin + offset) kept when it does not carry, the screen only | `wide_spr_fwd`, `wide_spr_bwd`: the same loops (forward from `$8E`, backward from `$8F`, the frame's rotation), each sprite's 16-bit x kept within `[-M, 256 + M)`, its high byte at `$3100` + its OAM offset; an asleep enemy's flagged grey (`$3101` + 4 n) |
| one-sprite and two-sprite pictures (bank 14 `$8399`, `$8427`) | drawn when the 12-bit place's high nibble is 0 (on the screen) | `wide_single`, `wide_double`: within the wide view, high bytes written |
| an enemy's zone (bank 14 `$8FAB`, `JSR $EFBF`) | the 12 x 12 table `$F024` of 64-pixel zones around the screen: kept within 64 pixels of the screen, removed past (its list entry freed, `$0540`) | `wide_enemy_zone`: the margin counts as the screen, the zones past it move out by M: kept within 64 pixels of the wide view; asleep outside the game's own window (option, below) |
| the list's spawn test (bank 6 `$CFF1`, `JSR $EF8A`) | an entry is made in the ring 64 pixels wide around the screen | `wide_spawn_zone`: made from the ring 64 pixels past the wide view's edges to the game's own ring (option `margin_edge_spawns`; off: the game's ring), the rest as the game |
| the objects of slots 0-7 (bank 4 `$B001`) and the effects (bank 4 `$B54F`) | removed when their place leaves the screen across (`[0, 256)`) | removed when it leaves `[-M, 256 + M)`; their y test as the game's |
| the ninjas' attacks on an enemy (bank 14 `$90AF`, `$90E1`: `JSR $A19D`, `JSR $A319`) | the boxes in 16-bit places | with `ninja_attacks_4_3` (on), only an enemy within the game's own window (64 pixels each side of the screen) |

M is the margin of the frame (`$3002`, at most 248); for the objects it is 0 with the option
"Enemies in the margins" off: they then keep the game's window, the sprites the wide view (an
object is drawn only within the game's window anyway).

**Asleep enemies.** With "Enemies asleep in the margins" (on), an enemy outside the game's own
window (x below -64 or from 320 on, from the screen's left edge) is drawn and nothing more: the
enemy loop's step for it ends after its zone (`wide_enemy_zone` drops the loop's return and calls
the game's drawing, `$8826`), its behaviour, its collisions with the ninjas and its counters wait
until it comes within the window, the very place the game would have made it. An enemy that never
leaves (bit 7 of its slot's byte) stays awake. With the tint option (on) its sprites are grey.
Off, the enemies outside the window behave there as on the screen (their behaviours compare their
16-bit places with the ninjas' and the camera's).

**Spawns.** The list (bank 6 `$CF94`, every fourth frame without a column or a row to draw) tries
each entry of the screen under the camera's centre, and makes it in a free slot of 8-15 (12-15
while `$64` bit 3 is set) when the test says the ring (1). With the edge spawns, an entry from the
wide view's ring to the game's own is in the ring: one that finds no free slot is tried again
further in, until the game's own ring. An entry past the game's ring needs two free slots (one
stays for the game's own enemies), else it waits for the next test; with `margin_reserve` (on) it
goes to the reserve instead.

**The reserve** (`margin_reserve`, with the objects' margin): 16 extra enemies in the extension's
RAM (`$3240`-`$324F` in use; `$3300 + 16 k + n` field k of entry n: the slot's `$0600 + 16 k`, k
0-31). The zone test (`wide_spawn_zone`) sends an entry past the game's ring that finds fewer than
two free slots to it; bank 6 `$D000` (the list's making, in place of `TYA / PHA / LDX #$08`,
`wide_make`) makes it in slot 15 lent as the game makes one (its list mark `$0540` set, its place,
`$D047`'s fields) and keeps it in the reserve; else the game's search (its loop at `$D004`). The
enemy loop's call (bank 15 `$FF3E`, Europe `$FEF8`, Japan `$FF4A`, `wide_enemies`): after the game's
loop each entry takes its step in a free slot of 8-15 or slot 15 lent (the loop's own `$8FA6`,
Europe `$8FC1`, Japan `$8F4B`: its zone, asleep outside the game's window, its behaviour, its
drawing); removed past the wide view as the game removes one (its mark cleared); on the original
screen in a free slot it stays there, the game's enemy. Emptied (the entries' marks cleared, the
list makes them again) when the camera jumps 64 pixels or more across or changes its row down.
With nothing in it, it costs no time. Checked on 1-1 at margin 248 (walking right, attacking and
jumping): the slots ran short only on the game's own ring there, so the counts are the game's (8
at most); a probe build sending every entry past the ring to it (`RESERVE_BELOW=9`) shows its
enemies acting and drawn; off and at margin 0, CPU RAM as the previous pack's but for 10 single
frames of 6000 (timing).

Checked (local probes, `probes/zz_sotn_probe.rs`): from the same state at 1-1's start, inputs held,
the pack at M = 0 (and at M = 128 with the enemies in the margins off, the sprite page left
aside) gives the plain game's RAM, its sprite page included, on every frame of 12050, but the
scratch bytes (`$8C`-`$9F`, `$B4`-`$B7`) and the stack page's top; with changing inputs the only
differences are the pad bytes on a few frames (the DPCM's conflict with the pad's reads, which
the hack's cycles move). The game's spawns: made at 318 (62 pixels past the screen) in the plain
game, at 447 with M = 128. In 1-1, M = 128: up to 2 enemies past the game's window, 6 grey
sprites, 8 sprites in the margins.

CPU time: the hack asks for 64 lines of overclock (`$3006`), 255 with "No slowdown"; Zaxnes ends
it at the game's wait (`idle_loop` `$E109`-`$E10D`). 6000 frames of 1-1 walking and attacking:
the plain game lags one frame, the pack none (either setting).

## 4. The extension

Each frame (`wide_frame`): `$3003 = M` (`min($3002, 248)`), `$3004 = $3005 = 0` (the nametable
columns are hidden: the decoder draws the background), `$3007 = $02` (sprites free of those
extents), `$3006 = 64` (255 with "No slowdown"), and the frame's margins and options in the
extension's RAM. X and Y are left as the game had them (its dispatch keeps them).

Variables (extension RAM, `$3200` up): `WV_M` (sprites' margin), `WV_MOBJ` (objects'), `WV_MSPAWN`
(the spawns'), `WV_SPANL/H` (256 + 2 M), `WV_FREEZE`, `WV_TINTON`, `WV_TINT` (set while an asleep
enemy is drawn), `WV_REACH`, `WV_RESERVE`, the sprite origin `WV_BX`/`WV_BY`, a sprite's place
`WV_XL/XH/YL`, a zone's x `WV_ZL/ZH` and margin `WV_ZM`, its x for the game's table `WV_OL/OH`,
the objects' range `WV_OLO`/`WV_OHI` (in 16ths of a pixel), `WV_RING`, `WV_ROW`, scratch.

## 5. Options

The options the player can turn on or off (the game's hacks screen; their defaults are the
common ones of the options' Widescreen & Hacks page); Zaxnes writes their bits at `$300A` and
`$301D` every frame.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off: the objects' margin 0, the game's window (the background and the sprites stay wide) |
| 1 | `invincible` | Invincible | off | a component of its own: an enemy's contact (bank 12 `$AC67`, `SBC $9D`), a hit (bank 14 `$9CD6`, `SBC $CC`) and a hazard (bank 4 `$B6F6`, `SBC #8`) take 0 from the ninja's life (`$06F0`); falling past the screen's bottom still costs 4 |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off (the common default of the hacks' smooth scrolling applies) | a component of its own: the play's scroll (`$FF33`, `JSR $A03A`) becomes `JSR wide_smooth`, which makes the scroll then reports the camera it was made from (`$37:$36` / 16, its fraction `($36 & 15) x 16`) at `$37F1`-`$37F3`, status 3: the next picture's. Checked: the camera reported is the scroll the PPU draws on every play frame (1040 frames, margin 128 and 0) |
| 4 | `level_select` | Level select (pause, then Select: next part) / Sélecteur de niveau (pause, puis Select : partie suivante) | off | a component of its own: the pause's wait for Start (`$E0F1`, Japan `$E0F3`, `LDA $04 / AND #$10`); Select there ends the pause and starts the next part: `$40` + 1 (the last, 18, stays), its first state `$02` from the table a password start reads (`$F963`, Europe `$F918`, Japan `$EBEA`) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | on | section 3 |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | on | the asleep enemies' sprites flagged grey |
| 7 | `ninja_attacks_4_3` | The ninja's attacks limited to 4:3 / Attaques du ninja limitées au 4:3 | on | off: the ninjas' attacks hit an awake enemy wherever it is |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the list's enemies made 64 pixels past the wide view instead of the screen |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | the reserve: 16 extra enemies for the spawns past the game's ring; off, such a spawn needs two free slots |

Not done: `margin_freeze_slotless` (an asleep enemy is in a slot or in the reserve).

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM,
Zaxnes' `rust/tools` in `ZAXNES_TOOLS`.

```
python -I tools/build.py "Shadow of the Ninja (USA).nes" --pack build/shadow-of-the-ninja-usa-widescreen.zxpk
```

assembles `src/wide.s` for `$2000` (`-g`, labels from `ld65 -Ln`), checks every hook's bytes and
the game's code the hack relies on (the enemy's drawing `$8826`, the zone table `$F024`, the state
dispatch, the two attack tests) and writes the pack. `WIDE_DEFINES=OVERCLOCK_LINES=0,...` builds a
test pack (the probes' parity runs). `tools/check_disasm.py <rom>` assembles the disassembly
with ca65 and compares it with the ROM.

## 7. The other builds

`tools/build.py` builds the pack of the build its ROM is (its data CRC): the same `src/wide.s`
and the same hooks, the places that moved taken from the build's table (`BUILDS`), each moved
hook's original bytes read from the build's own ROM (the `JSR` operands differ).

| Build | Data CRC-32 | Region | Pack | Moved |
|---|---|---|---|---|
| Shadow of the Ninja (USA) | `DDD90C39` | NTSC | `shadow-of-the-ninja-usa-widescreen.zxpk` | (the reference) |
| Shadow of the Ninja (USA, Europe) (Virtual Console) | `29A12BEA` | NTSC | the USA pack, taken by its signatures | one byte of bank 15 (`$E9DD`), outside the hooks |
| Yami no Shigotonin Kage (Japan) | `98977591` | NTSC | `yami-no-shigotonin-kage-japan-widescreen.zxpk` | the state dispatch `$E0D8`, the enemies' loop `$8F50`, the attack tests `$9054`/`$9086`, invincible `$9C73`/`$AC5F`, smooth `$FF3F`, the zone table `$F228`, the stages' banks `$F691`, the frame's wait `$E10B` |
| Blue Shadow (Europe) | `C92B814B` | PAL | `blue-shadow-europe-widescreen.zxpk` | the enemies' loop `$8FC6`, the attack tests `$90CA`/`$90FC`, invincible `$9CED`, smooth `$FEED`, the zone table `$F033`, the state dispatch's target `$E5B5`, the stages' banks `$F47F` |

The replaced routines (the sprite builder's loops and its single and double sprites, the objects'
and effects' bounds, the enemy's drawing, the zones' code) are byte for byte the USA's in both
builds but for the operands that point at moved code; the margin decoder takes each build's
stages' banks table (`wide_decode/shadow_of_the_ninja.rs`, `USA`, `JAPAN`, `EUROPE`).
Translations and other ROM hacks of these builds are not covered (a hack whose hooked code is the
same takes a pack by its signatures).

## 8. Limits

* Vertical margins: none (the decoder draws the sides only); the stages' vertical scrolling is
  followed by the sides.
* Rows the map does not explain keep empty margins: the bosses drawn into the background (the
  tank of the part `$40` = 6), animated rows (a grass line of part 10), the stage cards; a boss
  room whose camera is locked (part 9: its limits cross) shows the backdrop in its margins.
* With the enemies awake (asleep option off), an enemy's behaviour sees the camera where it is: a
  behaviour turning at the screen's edge turns at the 4:3 edge.
* Only the enemy list's spawns are moved to the wide edges; the stages' scripts make some objects
  at fixed places or at the screen's middle (bank 4 `$B947`), unchanged.
* The objects of slots 0-7 and the effects are never asleep (shots, items).

## Appendices

### A. `src/wide.s`

```asm
; Shadow of the Ninja (USA) widescreen hack: the code the hooks call.
;
; A Zaxnes hack pack (tools/build.py): assembled for $2000, the zone fantôme, which Zaxnes shows to
; instruction fetches only from power-on, the extension unlocked; the game's data reads there
; still reach the PPU, so the code reads no data of its own. Its registers and RAM are at
; $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5: $5000-$5FFF stays
; the cartridge's). Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md);
; the background of the margins comes from the emulator's Shadow of the Ninja margin decoder, the
; hack does the objects.
;
; The game keeps every object's place in the stage, 16-bit in 16ths of a pixel ($0710/$0720 x,
; $0730/$0740 y for the objects of $0700, the enemies in slots 8-15). Its sprite builder
; ($857A, bank 14) draws an object from its place minus the camera, 12 bits of pixels, and drops
; a sprite whose x is not 0-255; its enemies ($8F88) are made from the stage's list when they come
; within 64 pixels of the screen ($EF8A, the ring of the table $F024) and removed past 64 more;
; its other objects ($AB69, slots 0-7, and the effects of $0500) leave as they leave the screen.
; The hack:
;
;  * gives every sprite the high byte of its 16-bit x and keeps it within [-M, 256 + M);
;  * makes the enemies of the list as they come within 64 pixels of the wide view's edges, and
;    keeps them alive within 64 more (the margin counted as the screen, M = 0 the game's own);
;  * keeps the other objects and the effects within the wide view;
;  * with "Enemies asleep in the margins", an enemy outside the game's own window (64 pixels
;    each side of the screen) is drawn only, its behaviour and collisions left until it comes in,
;    the very place the game would have made it; in grey with the tint option.

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1, sprites free of the background extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
OPT_ENEMIES     = $01           ; enemies in the margins
OPT_NO_SLOWDOWN = $04
OPT_FREEZE      = $20           ; the enemies outside the game's window asleep
OPT_TINT        = $40           ; and in grey
OPT_ATTACKS_4_3 = $80           ; the ninja's attacks kept to the original screen
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_HI_EDGE     = $01           ; (bit 8) the enemies made at the wide view's edges
OPT_HI_RESERVE  = $02           ; (bit 9) the reserve: extra objects for the margins' enemies
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1, its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 248
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 64            ; pays for the hack's work and the objects of the margins
NO_SLOWDOWN_LINES = 255         ; with the option "No slowdown": the game never runs late
.endif

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites)
WV_MOBJ         = EXT + $201    ; margin the objects live in (0: option off)
WV_MSPAWN       = EXT + $202    ; margin past which the enemies are made (0: the game's ring)
WV_SPANL        = EXT + $203    ; 256 + 2 M: the sprites' range, from -M
WV_SPANH        = EXT + $204
WV_FREEZE       = EXT + $205    ; non-zero: the enemies outside the game's window asleep
WV_TINTON       = EXT + $206    ; non-zero: asleep enemies in grey
WV_TINT         = EXT + $207    ; non-zero while an asleep enemy is drawn
WV_REACH        = EXT + $208    ; non-zero: the ninja's attacks reach the margins
WV_RESERVE      = EXT + $209    ; non-zero: the reserve on (option, with the objects' margin)
WV_BXL          = EXT + $20A    ; the sprite origin: x + M, y (signed 16-bit pixels)
WV_BXH          = EXT + $20B
WV_BYL          = EXT + $20C
WV_BYH          = EXT + $20D
WV_T0           = EXT + $20E    ; scratch
WV_TL           = EXT + $20F
WV_TH           = EXT + $210
WV_XL           = EXT + $211    ; a sprite's x (16-bit) and y
WV_XH           = EXT + $212
WV_YL           = EXT + $213
WV_ZL           = EXT + $214    ; an object's x from the screen's left edge, signed pixels
WV_ZH           = EXT + $215
WV_ZM           = EXT + $216    ; the margin its zone is worked out with
WV_OL           = EXT + $217    ; that x as the game's own zone table sees it
WV_OH           = EXT + $218
WV_OLOL         = EXT + $219    ; the objects' range in 16ths of a pixel: [-16 M, 4096 + 16 M)
WV_OLOH         = EXT + $21A
WV_OHIL         = EXT + $21B
WV_OHIH         = EXT + $21C
WV_RING         = EXT + $21D    ; the zone's ring column: 1 the game's own, 0 past it
WV_ROW          = EXT + $21E    ; the zone table's row (12 x the game's row)
; The reserve (margin_reserve): RS_MAX enemies past the game's 8 slots. Field k of entry n at
; RS_F + 16 k + n: the slot's $0600 + 16 k (k 0-31).
RS_MAX          = 16
.ifndef RESERVE_BELOW
RESERVE_BELOW   = 2             ; free slots under which a spawn past the game's ring waits
.endif                          ; (probes: 9, every such spawn to the reserve)
RS_USED         = EXT + $240    ; + entry: non-zero in use
WV_RI           = EXT + $250    ; the entry at hand
WV_LENT         = EXT + $251    ; non-zero: slot 15 lent, its enemy in WV_KEEP
WV_RSLOT        = EXT + $252    ; the slot an entry runs in
WV_RSANY        = EXT + $253    ; non-zero: an entry went in since the last emptying
WV_TORES        = EXT + $254    ; non-zero: the list's entry at hand goes to the reserve
WV_RPCH         = EXT + $255    ; the camera of the last frame (across, down: high bytes, 16 px)
WV_RPCY         = EXT + $256
WV_RSX          = EXT + $257
WV_RSY          = EXT + $258
RS_F            = EXT + $300    ; 32 fields x 16 ($3300-$34FF)
WV_KEEP         = EXT + $500    ; slot 15's 32 fields while lent

; The game.
; The places of the USA build; tools/build.py gives the Japanese and European builds' own (-D, the
; same code moved).
.ifndef ORIGINAL_FRAME
ORIGINAL_FRAME  = $E5B8         ; the main loop's dispatch of the game's state ($02)
.endif
DRAW_ENEMY      = $8826         ; bank 14: draws enemy X from $65-$68
HIT_P1          = $A19D         ; bank 12: the first player's attack against enemy X
HIT_P2          = $A319         ; and the second's
.ifndef PART_STATES
PART_STATES     = $F963         ; the first state ($02) of each part ($40), as a password starts it
.endif
.ifndef ZONES
ZONES           = $F024         ; 12 x 12 zones of 64 pixels around the screen
.endif
.ifndef ENEMY_LOOP
ENEMY_LOOP      = $8F88         ; bank 14: the enemy loop over slots 15-8
.endif
.ifndef ENEMY_ONE
ENEMY_ONE       = $8FA6         ; bank 14: enemy X's step (zone, behaviour, drawing)
.endif
SPAWN_LOOP      = $D004         ; bank 6: the list's search of a free slot (X)
SPAWN_INIT      = $D047         ; bank 6: an enemy made in slot X, the rest of its fields
SPAWN_DONE      = $D044         ; bank 6: the making's end (PLA / TAY / RTS)
ENEMY_ENTRIES   = $0540         ; per entry of the stage's list: bit 7 made
SCROLL_CAMERA   = $A03A         ; bank 4: the scroll of the picture from the camera
CAMERA_X        = $36           ; 16-bit, 16ths of a pixel
CAMERA_Y        = $38
SPR_FWD         = $8E           ; the sprite builder's forward slot,
SPR_BWD         = $8F           ; its backward slot,
SPR_COUNT       = $8C           ; the sprites placed,
SPR_PARITY      = $8D           ; and the frame's parity
SPR_FLIP        = $9E           ; the attributes' flip
SPR_LEFT        = $9C           ; sprites left in the picture
SPR_OFFSETS     = $9A           ; pointer: y and x offsets of the picture's sprites
SPR_TILES       = $96           ; pointer: their tiles and attributes

; The main loop's dispatch: the extension's settings for the frame, then the game's state.
wide_frame:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    STA      WV_M
    STA      WIDE_REQ
    ASL      A                          ; the sprites' span: 256 + 2 M
    STA      WV_SPANL
    LDA      #$01
    ADC      #$00
    STA      WV_SPANH
    LDA      WIDE_OPTIONS               ; enemies in the margins (option bit 0)
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    ; the objects' range: [-16 M, 4096 + 16 M) in 16ths of a pixel
    LDA      #$00
    STA      WV_T0
    LDA      WV_MOBJ
    ASL      A
    ROL      WV_T0
    ASL      A
    ROL      WV_T0
    ASL      A
    ROL      WV_T0
    ASL      A
    ROL      WV_T0
    STA      WV_OHIL
    SEC
    LDA      #$00
    SBC      WV_OHIL
    STA      WV_OLOL
    LDA      #$00
    SBC      WV_T0
    STA      WV_OLOH
    CLC
    LDA      WV_T0
    ADC      #$10
    STA      WV_OHIH
    LDA      WIDE_OPTIONS_HI            ; the enemies made past the margins (option bit 8)
    AND      #OPT_HI_EDGE
    BEQ      @spawn
    LDA      WV_MOBJ
@spawn:
    STA      WV_MSPAWN
    LDA      WV_MOBJ                    ; asleep in the margins (option bit 5)
    BEQ      @freeze
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
@freeze:
    STA      WV_FREEZE
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    STA      WV_TINTON
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    EOR      #OPT_ATTACKS_4_3
    STA      WV_REACH
    LDA      WV_MOBJ                    ; the reserve: the option, with the objects' margin
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
@reserve:
    STA      WV_RESERVE
    JSR      reserve_check
    LDA      #$00
    STA      WV_TINT
    STA      WIDE_LEFT                  ; the nametables hidden: the decoder draws the margins
    STA      WIDE_RIGHT
    LDA      #$02                       ; sprites free of the extents
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @slow
    LDA      #NO_SLOWDOWN_LINES
    JMP      @clock
@slow:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      ORIGINAL_FRAME             ; (X and Y as the game left them: its dispatch keeps them)

; ---------------------------------------------------------------------------------------------
; Sprites. The origin of the picture: $91:$90 and $93:$92, 12-bit signed pixels from the
; screen's top left corner, as the builder shifted them.
wide_origin:
    LDA      $91
    AND      #$0F
    CMP      #$08
    BCC      @x
    ORA      #$F0
@x:
    STA      WV_BXH
    CLC
    LDA      $90
    ADC      WV_M
    STA      WV_BXL
    LDA      WV_BXH
    ADC      #$00
    STA      WV_BXH
    LDA      $93
    AND      #$0F
    CMP      #$08
    BCC      @y
    ORA      #$F0
@y:
    STA      WV_BYH
    LDA      $92
    STA      WV_BYL
    RTS

; A sprite's x, offset A from the origin, in WV_XL/WV_XH: carry set when it is within
; [-M, 256 + M). X and Y kept.
wide_x:
    STA      WV_T0
    CLC
    ADC      WV_BXL
    STA      WV_TL
    LDA      WV_T0
    AND      #$80
    BEQ      @positive
    LDA      #$FF
@positive:
    ADC      WV_BXH
    STA      WV_TH
    SEC
    LDA      WV_TL
    SBC      WV_M
    STA      WV_XL
    LDA      WV_TH
    SBC      #$00
    STA      WV_XH
    LDA      WV_TH
    BMI      @out
    LDA      WV_TL
    CMP      WV_SPANL
    LDA      WV_TH
    SBC      WV_SPANH
    BCS      @out
    SEC
    RTS
@out:
    CLC
    RTS

; A sprite's y, offset A from the origin: carry set when it is within 0-255, its y then in WV_YL.
; X and Y kept.
wide_y:
    STA      WV_T0
    CLC
    ADC      WV_BYL
    STA      WV_YL
    LDA      WV_T0
    AND      #$80
    BEQ      @positive
    LDA      #$FF
@positive:
    ADC      WV_BYH
    BNE      @out
    SEC
    RTS
@out:
    CLC
    RTS

; The builder's forward loop ($8602): X the slot (byte 0), Y the first sprite's y offset.
wide_spr_fwd:
    JSR      wide_origin
@loop:
    LDA      (SPR_OFFSETS),Y
    JSR      wide_y
    BCC      @skip2
    INY
    LDA      (SPR_OFFSETS),Y
    JSR      wide_x
    BCC      @skip1
    LDA      WV_XL
    STA      $0203,X
    LDA      WV_YL
    STA      $0200,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    BEQ      @tiles
    LDA      #$01
    STA      WIDE_SPRHI + 1,X
@tiles:
    DEY
    LDA      (SPR_TILES),Y
    STA      $0201,X
    INY
    LDA      (SPR_TILES),Y
    EOR      SPR_FLIP
    STA      $0202,X
    INC      SPR_COUNT
    INY
    INX
    INX
    INX
    INX
    BNE      @next
    LDX      #$30
@next:
    DEC      SPR_LEFT
    BNE      @loop
    RTS
@skip2:
    INY
@skip1:
    INY
    DEC      SPR_LEFT
    BNE      @loop
    RTS

; The builder's backward loop ($86C6): X the slot's byte 3, Y the last sprite's x offset.
wide_spr_bwd:
    JSR      wide_origin
@loop:
    LDA      (SPR_OFFSETS),Y
    JSR      wide_x
    BCC      @skip2
    DEY
    LDA      (SPR_OFFSETS),Y
    JSR      wide_y
    BCC      @skip1
    LDA      WV_YL
    STA      $01FD,X
    LDA      WV_XL
    STA      $0200,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    BEQ      @tiles
    LDA      #$01
    STA      WIDE_SPRHI - 2,X           ; the flags of sprite n: $101 + 4 n, X = 4 n + 3
@tiles:
    INY
    LDA      (SPR_TILES),Y
    EOR      SPR_FLIP
    STA      $01FF,X
    DEY
    LDA      (SPR_TILES),Y
    STA      $01FE,X
    INC      SPR_COUNT
    DEY
    DEX
    DEX
    DEX
    DEX
    CPX      #$20
    BCS      @next
    LDX      #$FF
@next:
    DEC      SPR_LEFT
    BNE      @loop
    RTS
@skip2:
    DEY
@skip1:
    DEY
    DEC      SPR_LEFT
    BNE      @loop
    RTS

; One sprite ($8378, from $8399): Y its tile, its attributes on the stack.
wide_single:
    JSR      wide_origin
    LDA      #$00
    JSR      wide_y
    BCC      @skip
    LDA      #$00
    JSR      wide_x
    BCC      @skip
    INC      SPR_PARITY
    LDA      SPR_PARITY
    ROR      A
    BCC      @backward
    LDX      SPR_FWD
    LDA      WV_XL
    STA      $0203,X
    LDA      WV_YL
    STA      $0200,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    TYA
    STA      $0201,X
    PLA
    STA      $0202,X
    INX
    INX
    INX
    INX
    BNE      @forward
    LDX      #$30
@forward:
    STX      SPR_FWD
    RTS
@backward:
    LDA      SPR_COUNT
    CMP      #$3A
    BCS      @skip
    LDX      SPR_BWD
    LDA      WV_XL
    STA      $0200,X
    LDA      WV_YL
    STA      $01FD,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    TYA
    STA      $01FE,X
    PLA
    STA      $01FF,X
    DEX
    DEX
    DEX
    DEX
    CPX      #$30
    BCS      @back
    LDX      #$FF
@back:
    STX      SPR_BWD
    RTS
@skip:
    PLA
    RTS

; Two sprites side by side ($83F0, from $8427): tiles $9E and $9F, the first's attributes on the
; stack, the second's in Y.
wide_double:
    JSR      wide_origin
    LDA      #$00
    JSR      wide_y
    BCC      @drop
    LDA      #$00
    JSR      wide_x
    BCS      @shown
@drop:
    PLA
    RTS
@shown:
    INC      SPR_PARITY
    LDA      SPR_PARITY
    ROR      A
    BCC      @backward
    LDX      SPR_FWD
    LDA      WV_XL
    STA      $0203,X
    LDA      WV_YL
    STA      $0200,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    LDA      $9E
    STA      $0201,X
    PLA
    STA      $0202,X
    INX
    INX
    INX
    INX
    BNE      @second
    LDX      #$30
@second:
    LDA      #$08
    JSR      wide_x
    LDA      WV_XL
    STA      $0203,X
    LDA      WV_YL
    STA      $0200,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    LDA      $9F
    STA      $0201,X
    TYA
    STA      $0202,X
    INX
    INX
    INX
    INX
    BNE      @forward
    LDX      #$30
@forward:
    STX      SPR_FWD
    RTS
@backward:
    LDA      SPR_COUNT
    CMP      #$3A
    BCC      @room
    PLA
    RTS
@room:
    LDX      SPR_BWD
    LDA      WV_XL
    STA      $0200,X
    LDA      WV_YL
    STA      $01FD,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    LDA      $9E
    STA      $01FE,X
    PLA
    STA      $01FF,X
    DEX
    DEX
    DEX
    DEX
    CPX      #$20
    BCS      @second_back
    LDX      #$FF
@second_back:
    LDA      #$08
    JSR      wide_x
    LDA      WV_XL
    STA      $0200,X
    LDA      WV_YL
    STA      $01FD,X
    LDA      WV_XH
    STA      WIDE_SPRHI,X
    LDA      $9F
    STA      $01FE,X
    TYA
    STA      $01FF,X
    DEX
    DEX
    DEX
    DEX
    CPX      #$20
    BCS      @back
    LDX      #$FF
@back:
    STX      SPR_BWD
    RTS

; ---------------------------------------------------------------------------------------------
; Zones. WV_ZH:WV_ZL, an object's x from the screen's left edge in pixels (signed), with margin
; WV_ZM: the margin counts as the screen, the zones of 64 pixels past it move out with it; A the
; column of the game's zone table (0-11), $FF outside it. A only.
wide_column:
    LDA      WV_ZH
    BMI      @left
    BEQ      @inside                    ; 0-255
    LDA      WV_ZL                      ; 256 and past: within the margin the screen's last
    CMP      WV_ZM                      ; pixel, past it M closer
    LDA      WV_ZH
    SBC      #$01
    BCS      @past_right
    LDA      #$FF
    STA      WV_OL
    LDA      #$00
    STA      WV_OH
    BEQ      @table
@past_right:
    SEC
    LDA      WV_ZL
    SBC      WV_ZM
    STA      WV_OL
    LDA      WV_ZH
    SBC      #$00
    STA      WV_OH
    JMP      @table
@left:
    CLC                                 ; below 0: within the margin the screen's first pixel,
    LDA      WV_ZL                      ; past it M closer
    ADC      WV_ZM
    STA      WV_OL
    LDA      WV_ZH
    ADC      #$00
    STA      WV_OH
    BMI      @table
    LDA      #$00
    STA      WV_OL
    STA      WV_OH
    BEQ      @table
@inside:
    LDA      WV_ZL
    STA      WV_OL
    LDA      #$00
    STA      WV_OH
@table:
    CLC                                 ; the column: (x + 256) / 64, within 0-767
    LDA      WV_OH
    ADC      #$01
    BMI      @far
    CMP      #$03
    BCS      @far
    STA      WV_T0
    LDA      WV_OL
    ASL      A
    ROL      WV_T0
    ASL      A
    ROL      WV_T0
    LDA      WV_T0
    RTS
@far:
    LDA      #$FF
    RTS

; X's pixels from the screen's left edge, from the 16-bit difference in 16ths A (high) and WV_TL
; (low): WV_ZH:WV_ZL, rounded down. A only.
wide_pixels:
    STA      WV_ZH
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_ZL
    LDA      WV_TL
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_ZL
    STA      WV_ZL
    LDA      WV_ZH
    CMP      #$80
    ROR      A
    CMP      #$80
    ROR      A
    CMP      #$80
    ROR      A
    CMP      #$80
    ROR      A
    STA      WV_ZH
    RTS

; The enemy loop's zone of enemy X ($8FAB, JSR $EFBF): $65-$68 its place from the camera, A its
; zone (N set: it is gone or out of play), the enemy removed past the zones kept. Outside the
; game's own window and asleep, it is drawn and nothing more: the loop's step for it ends here.
wide_enemy_zone:
    LDA      #$00
    STA      WV_TINT
    SEC
    LDA      $0710,X
    SBC      CAMERA_X
    STA      $65
    STA      WV_TL
    LDA      $0720,X
    SBC      CAMERA_X + 1
    STA      $66
    JSR      wide_pixels
    SEC
    LDA      $0730,X
    SBC      CAMERA_Y
    STA      $67
    LDA      $0740,X
    SBC      CAMERA_Y + 1
    STA      $68
    CLC                                 ; the game's row: (y + 256) / 64, within 0-767
    ADC      #$10
    CMP      #$30
    BCS      @far
    AND      #$FC
    STA      WV_ROW
    ASL      A
    ADC      WV_ROW
    STA      WV_ROW
    LDA      WV_MOBJ
    STA      WV_ZM
    JSR      wide_column
    BMI      @far
    CLC
    ADC      WV_ROW
    TAY
    LDA      ZONES,Y
    BPL      @kept
    CMP      #$FE
    BNE      @gone
    LDA      $0700,X
    CMP      #$7F
    BEQ      @done
@gone:
    LDA      $0700,X
    BMI      @lasting
    TAY
    LDA      ENEMY_ENTRIES,Y
    AND      #$7F
    STA      ENEMY_ENTRIES,Y
    LDA      #$00
    STA      $0700,X
@far:
    LDA      #$FF
@done:
    RTS
@lasting:
    LDA      #$00                       ; one that never leaves (bit 7): as the game, awake
    RTS
@kept:
    PHA
    LDA      WV_FREEZE                  ; asleep outside the game's window: x < -64 or >= 320
    BEQ      @awake
    LDA      WV_ZH
    BMI      @left
    CMP      #$01
    BCC      @awake
    BNE      @asleep
    LDA      WV_ZL
    CMP      #$40
    BCC      @awake
    BCS      @asleep
@left:
    CMP      #$FF
    BNE      @asleep
    LDA      WV_ZL
    CMP      #$C0
    BCS      @awake
@asleep:
    PLA
    PLA                                 ; the loop's step for this enemy ends here: drawn only
    PLA
    LDA      WV_TINTON
    STA      WV_TINT
    JSR      DRAW_ENEMY
    LDA      #$00
    STA      WV_TINT
    RTS
@awake:
    PLA
    RTS

; The list's spawn test (bank 6 $CFF1, JSR $EF8A): $93:$92, $91:$90 the entry's place; A its
; zone, 1 the ring where it is made. With the edge spawns, from the wide view's edge to the game's
; own ring, both included (an entry that finds no free slot is tried again further in). A spawn
; past the game's ring, with the reserve option, needs two free slots. Y kept.
wide_spawn_zone:
    SEC
    LDA      $90
    SBC      CAMERA_X
    STA      WV_TL
    LDA      $91
    SBC      CAMERA_X + 1
    JSR      wide_pixels
    LDA      $92                        ; the game's row
    CMP      CAMERA_Y
    LDA      $93
    SBC      CAMERA_Y + 1
    CLC
    ADC      #$10
    CMP      #$30
    BCC      @row
    JMP      @far
@row:
    AND      #$FC
    STA      $94
    ASL      A
    ADC      $94
    STA      $94
    LDA      #$01                       ; the game's ring: within 64 pixels of the screen
    STA      WV_RING
    LDA      WV_ZH
    BMI      @left
    BEQ      @plain                     ; 0-255: the screen
    CMP      #$01
    BNE      @past
    LDA      WV_ZL                      ; 256-319: the game's ring
    CMP      #$40
    BCC      @plain
@past:
    LDA      #$00                       ; 320 and past: M closer, the game's ring up to there
    STA      WV_RING
    SEC
    LDA      WV_ZL
    SBC      WV_MSPAWN
    STA      WV_ZL
    LDA      WV_ZH
    SBC      #$00
    STA      WV_ZH
    BEQ      @right_ring                ; below 256: within the wide ring
    CMP      #$01
    BNE      @plain
    LDA      WV_ZL
    CMP      #$40
    BCS      @plain
@right_ring:
    LDA      #$01                       ; the ring's first pixel, 256
    STA      WV_ZH
    LDA      #$00
    STA      WV_ZL
    BEQ      @plain
@left:
    CMP      #$FF                       ; -64 to -1: the game's ring
    BNE      @past_left
    LDA      WV_ZL
    CMP      #$C0
    BCS      @plain
@past_left:
    LDA      #$00                       ; below -64: M closer, the game's ring up to there
    STA      WV_RING
    CLC
    LDA      WV_ZL
    ADC      WV_MSPAWN
    STA      WV_ZL
    LDA      WV_ZH
    ADC      #$00
    STA      WV_ZH
    BPL      @left_ring                 ; 0 and past: within the wide ring
    CMP      #$FF
    BNE      @plain
    LDA      WV_ZL
    CMP      #$C0
    BCC      @plain
@left_ring:
    LDA      #$FF                       ; the ring's last pixel, -1
    STA      WV_ZH
    STA      WV_ZL
@plain:
    LDA      #$00                       ; the game's own columns from here on
    STA      WV_ZM
    JSR      wide_column
    BMI      @far
    CLC
    ADC      $94
    TAX
    LDA      ZONES,X
    CMP      #$01
    BNE      @done
    LDX      WV_RING                    ; the game's own ring: as the game
    BNE      @done
    JSR      wide_free_slots            ; past it: two free slots (one kept for the game's own
    CMP      #RESERVE_BELOW             ; enemies), else the reserve when it has room
    BCS      @made
    JSR      reserve_room
    BCC      @wait
    LDA      #$01
    STA      WV_TORES
    RTS
@wait:
    LDA      #$00                       ; not now: tried again next time
    RTS
@made:
    LDA      #$01
@done:
    RTS
@far:
    LDA      #$FF
    RTS

; A = the enemy slots free (8-15, or 12-15 while $64 bit 3 is set, as the list's spawner). Y kept.
wide_free_slots:
    LDA      #$00
    STA      WV_T0
    LDX      #$08
    LDA      $64
    AND      #$08
    BEQ      @loop
    LDX      #$0C
@loop:
    LDA      $0700,X
    BNE      @taken
    INC      WV_T0
@taken:
    INX
    CPX      #$10
    BCC      @loop
    LDA      WV_T0
    RTS

; The ninja's attacks on enemy X (bank 14 $90AF and $90E1, JSR $A19D and $A319, the first and
; second player's): with "attacks limited to 4:3" only within the game's own window (64 pixels each
; side of the screen); without it, anywhere. X kept.
wide_hit_p1:
    JSR      wide_reach
    BCC      @no
    JMP      HIT_P1
@no:
    RTS

wide_hit_p2:
    JSR      wide_reach
    BCC      @no
    JMP      HIT_P2
@no:
    RTS

; Carry set when the ninja's attacks may reach enemy X.
wide_reach:
    LDA      WV_REACH
    BNE      @yes
    SEC
    LDA      $0710,X
    SBC      CAMERA_X
    STA      WV_TL
    LDA      $0720,X
    SBC      CAMERA_X + 1
    JSR      wide_pixels
    LDA      WV_ZH                      ; within -64 to 319
    BMI      @left
    CMP      #$01
    BCC      @yes
    BNE      @no
    LDA      WV_ZL
    CMP      #$40
    BCC      @yes
@no:
    CLC
    RTS
@left:
    CMP      #$FF
    BNE      @no
    LDA      WV_ZL
    CMP      #$C0
    BCC      @no
@yes:
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The objects of slots 0-7 (bank 4 $B001, called with the carry as the game leaves it): $90-$93
; their place from the camera; A = 0 (and the object removed) past the wide view, $FF within.
wide_obj_bounds:
    LDA      $0710,X
    SBC      CAMERA_X
    STA      $90
    LDA      $0720,X
    SBC      CAMERA_X + 1
    STA      $91
    LDA      $90                        ; within [-16 M, 4096 + 16 M)
    CMP      WV_OLOL
    LDA      $91
    SBC      WV_OLOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @out
    LDA      $90
    CMP      WV_OHIL
    LDA      $91
    SBC      WV_OHIH
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @out
    CLC                                 ; the game's y test (its carry clear there)
    LDA      $0730,X
    SBC      CAMERA_Y
    STA      $92
    LDA      $0740,X
    SBC      CAMERA_Y + 1
    STA      $93
    BCC      @out
    CMP      #$10
    BCC      @in
@out:
    LDA      $0700,X
    AND      #$40
    BNE      @in
    STA      $0700,X
    RTS
@in:
    LDA      #$FF
    RTS

; The effects of $0500 (bank 4 $B54F): the same, from their place at $0501-$0504,X.
wide_fx_bounds:
    SEC
    LDA      $0501,X
    SBC      CAMERA_X
    STA      $90
    LDA      $0502,X
    SBC      CAMERA_X + 1
    STA      $91
    LDA      $90
    CMP      WV_OLOL
    LDA      $91
    SBC      WV_OLOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @out
    LDA      $90
    CMP      WV_OHIL
    LDA      $91
    SBC      WV_OHIH
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @out
    SEC
    LDA      $0503,X
    SBC      CAMERA_Y
    STA      $92
    LDA      $0504,X
    SBC      CAMERA_Y + 1
    STA      $93
    BCC      @out
    CMP      #$10
    BCC      @in
@out:
    LDA      #$00
    STA      $0500,X
    RTS
@in:
    LDA      #$FF
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (aid): the frame's scroll from the camera ($FF33, JSR $A03A), then the camera
; it was made from reported: the picture's, in pixels and 256ths.
wide_smooth:
    JSR      SCROLL_CAMERA
    LDA      CAMERA_X + 1
    STA      WV_TH
    LDA      CAMERA_X
    STA      WV_TL
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      REPORT + 3
    LDA      #$04
    STA      WV_T0
@shift:
    LSR      WV_TH
    ROR      WV_TL
    DEC      WV_T0
    BNE      @shift
    LDA      WV_TL
    STA      REPORT + 1
    LDA      WV_TH
    STA      REPORT + 2
    LDA      #$03
    STA      REPORT
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the pause's wait for Start ($E0F1, Japan $E0F3, in
; place of LDA $04 / AND #$10). Select in the pause ends it and starts the next part ($40 + 1, its
; first state from PART_STATES, as a password starts a part; the last part stays the last).
LAST_PART       = 18

wide_pause:
    LDA      $04
    AND      #$20      ; Select (Start is $10)
    BEQ      @plain
    LDY      $40
    CPY      #LAST_PART
    BCS      @start
    INY
    STY      $40
@start:
    LDA      PART_STATES,y
    STA      $02
    LDA      #$10
    RTS
@plain:
    LDA      $04
    AND      #$10
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, with the objects' margin): enemies past the game's 8 slots, so that
; the margins' enemies never take the slots the game's own enemies need. An entry past the game's
; ring finding fewer than two free slots is made by the game in slot 15 lent and kept in the
; reserve (its list entry marked made, $0540, as the game marks it). After the enemy loop each
; entry takes its step in a free slot of 8-15, or slot 15 lent (the loop's own step: its zone,
; asleep outside the game's window, its behaviour, its drawing); on the original screen in a
; free slot it stays there, the game's enemy.

; Emptied while it is off and when the camera jumps 64 pixels or more across or down (a death, a
; room): the entries' list marks cleared, so that the list makes them again. From wide_frame.
reserve_check:
    LDA      WV_RSANY                   ; nothing in it: nothing to do (the game's time as it was)
    BEQ      @rts
    STX      WV_RSX                     ; X and Y kept (the game's dispatch keeps them)
    STY      WV_RSY
    LDA      WV_RESERVE
    BEQ      @empty
    LDA      CAMERA_Y + 1
    CMP      WV_RPCY
    BNE      @empty
    SEC
    LDA      CAMERA_X + 1               ; 16ths of a pixel: 64 pixels are 4 in the high byte
    SBC      WV_RPCH
    CLC
    ADC      #$03
    CMP      #$07
    BCC      @keep
@empty:
    LDX      #RS_MAX - 1
    LDA      #$00
    STA      WV_RSANY
@clear:
    LDA      RS_USED,x
    BEQ      @none
    LDA      #$00
    STA      RS_USED,x
    LDY      RS_F + 16 * 16,x           ; its $0700: its list entry
    LDA      ENEMY_ENTRIES,y
    AND      #$7F
    STA      ENEMY_ENTRIES,y
@none:
    DEX
    BPL      @clear
@keep:
    LDA      CAMERA_X + 1
    STA      WV_RPCH
    LDA      CAMERA_Y + 1
    STA      WV_RPCY
    LDX      WV_RSX
    LDY      WV_RSY
@rts:
    RTS

; C set, Y a free entry, when the reserve is on with room.
reserve_room:
    LDA      WV_RESERVE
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
.repeat 32, k
    LDA      $0600 + 16 * k,x
    STA      RS_F + 16 * k,y
.endrepeat
    RTS

copy_in:
    LDY      WV_RI
.repeat 32, k
    LDA      RS_F + 16 * k,y
    STA      $0600 + 16 * k,x
.endrepeat
    RTS

; Slot 15 lent (its enemy kept aside, the slot free), given back.
lend_last:
    LDA      WV_LENT
    BEQ      @lend
    RTS
@lend:
.repeat 32, k
    LDA      $060F + 16 * k
    STA      WV_KEEP + k
.endrepeat
    LDA      #$00
    STA      $070F
    LDA      #$01
    STA      WV_LENT
    RTS

back_last:
    LDA      WV_LENT
    BNE      @back
    RTS
@back:
.repeat 32, k
    LDA      WV_KEEP + k
    STA      $060F + 16 * k
.endrepeat
    LDA      #$00
    STA      WV_LENT
    RTS

; The list's making of an entry (bank 6 $D000, in place of TYA / PHA / LDX #$08): one the zone
; test sent to the reserve is made in slot 15 lent (when its mark lets the game make it), as the
; game makes it, then kept in the reserve; else the game's search (its loop at $D004).
wide_make:
    TYA
    PHA
    LDA      WV_TORES
    BNE      @reserve
    LDX      #$08
    JMP      SPAWN_LOOP
@reserve:
    LDA      #$00
    STA      WV_TORES
    LDY      $9C
    LDA      ENEMY_ENTRIES,y
    BEQ      @done
    BMI      @done
    ORA      #$80
    STA      ENEMY_ENTRIES,y
    JSR      lend_last
    LDX      #$0F
    TYA
    STA      $0700,x
    LDA      $90
    STA      $0710,x
    LDA      $91
    STA      $0720,x
    LDA      $92
    STA      $0730,x
    LDA      $93
    STA      $0740,x
    JSR      SPAWN_INIT
    LDA      WV_RSANY                   ; the reserve's first entry: the camera it starts from
    BNE      @kept
    LDA      CAMERA_X + 1
    STA      WV_RPCH
    LDA      CAMERA_Y + 1
    STA      WV_RPCY
@kept:
    JSR      reserve_room
    STY      WV_RI
    LDA      #$01
    STA      RS_USED,y
    STA      WV_RSANY
    LDX      #$0F
    JSR      copy_out
    LDA      #$00
    STA      $070F
    JSR      back_last
@done:
    JMP      SPAWN_DONE

; The enemy loop (bank 15 $FF3E, in place of JSR $8F88): the game's, then each entry's step.
wide_enemies:
    JSR      ENEMY_LOOP
    LDA      WV_RSANY
    BNE      @go
    RTS
@go:
    LDA      #$00
    STA      WV_RI
@entry:
    LDY      WV_RI
    LDA      RS_USED,y
    BEQ      @next
    LDX      #$0F                       ; a free slot of 8-15, else slot 15 lent
@look:
    LDA      $0700,x
    BEQ      @free
    DEX
    CPX      #$08
    BCS      @look
    JSR      lend_last
    LDX      #$0F
@free:
    STX      WV_RSLOT
    JSR      copy_in
    JSR      ENEMY_ONE
    LDX      WV_RSLOT
    LDA      $0700,x
    BEQ      @gone                      ; removed (its list mark cleared by the game)
    SEC                                 ; on the original screen?
    LDA      $0710,x
    SBC      CAMERA_X
    LDA      $0720,x
    SBC      CAMERA_X + 1
    CMP      #$10
    BCS      @back
    LDA      WV_LENT
    BNE      @back
    LDY      WV_RI                      ; it stays in its free slot, the game's
    LDA      #$00
    STA      RS_USED,y
    BEQ      @next
@gone:
    LDY      WV_RI
    STA      RS_USED,y
    BEQ      @slot
@back:
    JSR      copy_out
@slot:
    LDX      WV_RSLOT
    LDA      #$00
    STA      $0700,x
    JSR      back_last
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCS      @done
    JMP      @entry
@done:
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the Shadow of the Ninja widescreen hack packs.

Usage: python -I tools/build.py "<Shadow of the Ninja (USA).nes>" --pack <out.zxpk>
       (or Yami no Shigotonin Kage (Japan), Blue Shadow (Europe): each its own pack)

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3, each hook a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of
the game's code and data the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL
when not on the PATH) for $2000, the zone fantôme, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked; its registers and RAM at $3000 (widescreen MMC5). Nothing goes in
the game's free space and the ROM keeps its size. The background of the margins is the emulator's
margin decoder's (rust/crates/zax-nes/src/wide_decode/shadow_of_the_ninja.rs).

MMC3 here runs PRG mode 1: bank 14 at $8000, bank 15 at $E000, R7 at $A000 (bank 4 for the
objects, bank 8 for the stage's scripts) and R6 at $C000 (the stage's tables; bank 6 for the
enemies' list).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xDDD90C39         # Shadow of the Ninja (USA), data without the iNES header
JAPAN = 0x98977591              # Yami no Shigotonin Kage (Japan)
EUROPE = 0xC92B814B             # Blue Shadow (Europe), PAL

# The Japanese and European builds: the same code, some of it moved. Each place of the USA build
# that moved (8 KiB bank, USA address) -> its address there (tools/find_places.py), and the
# region of the pack.
BUILDS = {
    SOURCE_CRC: ('Shadow of the Ninja (USA)', 'ntsc', {}),
    JAPAN: ('Yami no Shigotonin Kage (Japan)', 'ntsc', {
        (15, 0xE0D6): 0xE0D8, (14, 0x8FAB): 0x8F50, (14, 0x90AF): 0x9054, (14, 0x90E1): 0x9086,
        (14, 0x9CD2): 0x9C73, (12, 0xAC63): 0xAC5F, (15, 0xFF33): 0xFF3F, (15, 0xF024): 0xF228,
        (15, 0xE5B8): 0xE5BA, (15, 0xE0F1): 0xE0F3, (15, 0xF963): 0xEBEA,
        (15, 0xFF3E): 0xFF4A, (14, 0x8F88): 0x8F2D, (14, 0x8FA6): 0x8F4B}),
    EUROPE: ('Blue Shadow (Europe)', 'pal', {
        (14, 0x8FAB): 0x8FC6, (14, 0x90AF): 0x90CA, (14, 0x90E1): 0x90FC, (14, 0x9CD2): 0x9CED,
        (15, 0xFF33): 0xFEED, (15, 0xF024): 0xF033, (15, 0xE5B8): 0xE5B5, (15, 0xF963): 0xF918,
        (15, 0xFF3E): 0xFEF8, (14, 0x8F88): 0x8FA3, (14, 0x8FA6): 0x8FC1}),
}
BANK_SIZE = 0x2000              # MMC3: 8 KiB PRG banks
PACK_START = 0x2000             # the pack's code: the zone fantôme, below the extension at $3000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def offset_of(bank, address):
    """File offset (data without header) of `address` in the 8 KiB PRG bank `bank`."""
    return bank * BANK_SIZE + (address & 0x1FFF)


def pack_place(bank, address):
    """The place of format 2: its 16 KiB bank, and the address with the offset's place in that
    bank (an 8 KiB bank's half of it)."""
    offset = offset_of(bank, address)
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def hooks(sym, data, moved):
    """The widescreen's hooks: (8 KiB bank, CPU address, original bytes, new bytes), at the
    build's own places; a hook's bytes are the USA's, but for a moved JSR's or JMP's target,
    which are the build's own."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        address = moved.get((bank, address), address)
        own = data[offset_of(bank, address):offset_of(bank, address) + len(original)]
        if original[0] in (0x20, 0x4C) and len(original) == 3:
            assert own[0] == original[0], f'${address:04X}: not the expected instruction'
            original = own
        new = bytes(new) + bytes([0xEA]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The main loop's dispatch of the game's state: the extension's settings first.
    put(15, 0xE0D6, '20 b8 e5', jsr(sym['wide_frame']))
    # The sprite builder (bank 14): its two loops over a picture's sprites, the one-sprite and
    # two-sprite pictures past their 8-bit tests.
    put(14, 0x85EA, '20 02 86', jsr(sym['wide_spr_fwd']))
    put(14, 0x85FC, '20 c6 86', jsr(sym['wide_spr_bwd']))
    put(14, 0x8399, 'a5 91 d0 51', jmp(sym['wide_single']))
    put(14, 0x8427, 'a5 91 d0 49', jmp(sym['wide_double']))
    # The enemy loop's zone of an enemy (bank 14), the list's spawn test (bank 6 at $C000).
    put(14, 0x8FAB, '20 bf ef', jsr(sym['wide_enemy_zone']))
    put(6, 0xCFF1, '20 8a ef', jsr(sym['wide_spawn_zone']))
    # The reserve (margin_reserve): the list's making of an entry (bank 6), the enemy loop's call.
    put(6, 0xD000, '98 48 a2 08', jmp(sym['wide_make']))
    put(15, 0xFF3E, '20 88 8f', jsr(sym['wide_enemies']))
    # Bank 4 at $A000: the bounds of the objects of slots 0-7 and of the effects.
    put(4, 0xB001, 'bd 10 07', jmp(sym['wide_obj_bounds']))
    put(4, 0xB54F, '38 bd 01', jmp(sym['wide_fx_bounds']))
    # The enemy loop's tests of the ninjas' attacks against an enemy (bank 14; bank 12 at $A000).
    put(14, 0x90AF, '20 9d a1', jsr(sym['wide_hit_p1']))
    put(14, 0x90E1, '20 19 a3', jsr(sym['wide_hit_p2']))
    return out


# The game's code and data the hack's code relies on: (8 KiB bank, address, length). The enemy's
# drawing (bank 14 $8826) the asleep enemies get, the zone table (bank 15 $F024), the scroll the
# smooth scrolling's hook calls (bank 4 $A03A).
CHECKS = [(14, 0x8826, 0x20), (15, 0xF024, 144), (15, 0xE5B8, 3), (12, 0xA19D, 8),
          (12, 0xA319, 8), (6, 0xD004, 0x43), (6, 0xD047, 0x10), (14, 0x8FA6, 5)]

# Invincible: the three damage routines take 0 from the ninja's life ($06F0,X) instead of the
# damage: an enemy's contact (bank 12 $AC67, SBC $9D), a hit (bank 14 $9CD6, SBC $CC), a hazard
# (bank 4 $B6F6, SBC #8). Each follows a SEC. Falling past the screen's bottom still costs 4.
INVINCIBLE = [(12, 0xAC63, '38 bd f0 06 e5 9d', '38 bd f0 06 e9 00'),
              (14, 0x9CD2, '38 bd f0 06 e5 cc', '38 bd f0 06 e9 00'),
              (4, 0xB6F2, '38 bd f0 06 e9 08', '38 bd f0 06 e9 00')]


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
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def target(data, bank, address):
    """The address a JSR or JMP at `address` of bank `bank` goes to."""
    at = offset_of(bank, address)
    assert data[at] in (0x20, 0x4C), hex(address)
    return data[at + 1] | data[at + 2] << 8


def pack(data, crc, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    name, region, moved = BUILDS[crc]
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    # The build's own places of the game's routines and table the code calls or reads.
    places = [f'ORIGINAL_FRAME={target(data, 15, moved.get((15, 0xE0D6), 0xE0D6))}',
              f'ZONES={moved.get((15, 0xF024), 0xF024)}',
              f'PART_STATES={moved.get((15, 0xF963), 0xF963)}',
              f'ENEMY_LOOP={moved.get((14, 0x8F88), 0x8F88)}', f'ENEMY_ONE={moved.get((14, 0x8FA6), 0x8FA6)}']
    # The table of the parts' first states the password start reads (LDY $40 / LDA table,Y).
    at = offset_of(15, moved.get((15, 0xF963), 0xF963))
    assert data[at:at + 8] == bytes.fromhex('01 0a 0d 12 45 48 4b 4e'), 'the parts\' states'
    assert target(data, 15, moved.get((15, 0xE0D6), 0xE0D6)) == moved.get((15, 0xE5B8), 0xE5B8)
    assert target(data, 15, moved.get((15, 0xFF33), 0xFF33)) == 0xA03A
    code, sym = assemble(places + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name + ' widescreen', code[:used], region=region, mappers=(4,))
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for bank, address, length in CHECKS:
        core.check(*pack_place(bank, moved.get((bank, address), address)), length)
    for bank, address, original, new in hooks(sym, data, moved):
        at = offset_of(bank, address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        core.hook(*pack_place(bank, address), original, new)
    aid = result.component('invincible').group('invincible', label='Invincible',
                                               label_fr='Invincible')
    for bank, address, original, new in INVINCIBLE:
        aid.hook(*pack_place(bank, moved.get((bank, address), address)), original,
                 bytes.fromhex(new))
    # Level select: the pause's wait for Start (bank 15 $E0F1); Select there starts the next part.
    select = result.component('level_select').group(
        'level_select', label='Level select (pause, then Select: next part)',
        label_fr='Sélecteur de niveau (pause, puis Select : partie suivante)')
    select.hook(*pack_place(15, moved.get((15, 0xE0F1), 0xE0F1)), 'a5 04 29 10',
                jsr(sym['wide_pause']))
    # Smooth scrolling: the camera the frame's scroll is made from, reported (bank 15 $FF33).
    smooth = result.component('smooth_scroll').group('smooth_scroll',
                                                     label='Smooth scrolling (from game RAM)',
                                                     label_fr='Défilement lissé (RAM du jeu)')
    smooth.hook(*pack_place(15, moved.get((15, 0xFF33), 0xFF33)), '20 3a a0', jsr(sym['wide_smooth']))
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, 0x20000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not Shadow of the Ninja (USA), Yami no Shigotonin Kage (Japan) or Blue Shadow (Europe)'
    assert len(sys.argv) > 3 and sys.argv[2] == '--pack', __doc__
    pack(data, crc, sys.argv[3])


if __name__ == '__main__':
    main()
```
