# Mega Man 4 (USA): the widescreen hack

This document describes completely the modification of *Mega Man 4 (USA)*, both builds, that Zaxnes
ships as a built-in patch, the advanced mode of its widescreen. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces: with them the ROM
can be rebuilt identically.

The background of the margins is not the hack's work: the emulator's Mega Man 4 margin decoder
reads the stage layout in PRG-ROM (see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md),
section 4); it widens the game on its own, the simple mode. The hack does the objects: enemies that
spawn, live and show in the margins (asleep there until the original screen with an option), the way
the Mega Man 3 hack does them, and Mega Man's weapons that fly on into the margins and hit them there.

At the screen's edges the decoder draws column 0 while the game hides it (the game keeps there the
column it is drawing) and redraws the screen's last column, which showed the colours of the column
being drawn past the right edge; its margins stay empty while the vertical scroll `$FA` is not 0,
and take no column from the nametables while both show the same 256 pixels. With the video setting
that hides the overscan, the decoder asks for the screen's top and bottom 8 lines to stay hidden
with a vertical margin too, and the vertical margin is drawn black: the game draws the rows coming
in at those edges a piece at a time while it scrolls to another section, which a television hid. The
picture then ends where it does without a vertical margin.

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *Mega Man 4 (USA)* and *Mega Man 4 (USA) (Rev 1)*, MMC3 (mapper 4), 512 KiB PRG (64 banks of 8 KiB, banks 62 and 63 fixed at `$C000` and `$E000`), CHR-RAM; the builds differ in three bytes (one in bank `$2C`, two at `$FFF0`), none of them hooked |
| Source data (iNES header excluded) | CRC-32 `2BC67AA8`; Rev 1 `18A2E74F` |
| Target data | CRC-32 `0178AF6D`; Rev 1 `745AC3F0` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | PRG grown to 544 KiB (68 banks of 8 KiB): the game's banks 0-63 where they were, the hack's code as banks 64-65 (16 KiB bank 32), the fixed banks copied to banks 66 and 67 (Zaxnes' MMC3 fixes the last two banks, whatever their count); hooks in banks `$38`, `$3A`, `$3B`, 62 and 63 (both copies of the fixed banks) |
| Patches | `megaman4-usa-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published) and `megaman4-usa-rev1-widescreen.bps`, made against the data without header; the fixed banks' copies are SourceCopy, the added banks never read from the source, no game data in the patches |

The code runs from the widescreen extension's PRG window at `$5800-$5FFF`, which Zaxnes opens on
bank 32, page 0 at power-on for this patch (`boot_window`): the game has no free room for code that
would unlock the extension. The window is not laid over `$6000-$7FFF` (`$5007` bit 4 off once the
hack has set it): the game's board may have PRG-RAM there. The game only ever selects banks below
64, so the added banks never show at `$8000` or `$A000`.

---

**Hack pack.** Zaxnes ships this hack as hack packs, format 2, written by Zaxnes' shared
builder (`hackpack.py`; `tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set to
Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md` 7.1):
`rust/crates/zax-nes/patches/megaman4-usa-widescreen.zxpk`, for both USA builds and Rockman 4
(Japan), whose code is the same where the hack hooks and calls, and the same pack built from the
European ROM, `megaman4-europe-widescreen.zxpk`, PAL. `src/wide.s` is assembled with `-D PACK`
for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches only from power-on, the
extension unlocked (the code reads no data of its own); its registers and RAM are at
`$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's). The pack leaves the
game's NMI alone: the extension's settings are made from `wide_hide_rest` (`$C42C`), in the
frame's logic, and the NMI's hook is the BPS build's only. Each hook is a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked and applied by Zaxnes; the ROM keeps its size
(no bank added, nothing moved or copied). MMC3 and MMC5. The widescreen is in two groups: "core"
(Base: the sprites, their 16-bit x, the second page, the energy bars, the collisions of the
objects off the screen, the weapons' hit test across) and "enemies" (Enemies in the margins,
needing it: the spawn window and its list entries, a list enemy's spawn, the sleeping enemies, the
behaviours' distances, aim and edges), with checks of the game's code the hack relies on: the end of
the loop hiding the rest of OAM (`$C431`, its routine's return), the weapons' hit test after its x
distance (`$FAAB`), the end of a list enemy's spawn (`$F324`), the spawner's passes done (`$8068`,
`$8033` of bank `$38`), the aim after its x distance (`$F747`) and the homing weapon's search after
a distance (`$8D0C` of bank `$3A`). Over the 279 ROMs of the game, 272 took a whole pack (counted
before the 2026-12-23 parity work). The option "Invincible" is a component of its own (`LDA #$02 /
SEC` in place of the touch test's `JSR`), applied with or without the advanced mode; so is "Smooth
scrolling" (`smooth_scroll`: `JSR wide_smooth` at the main loop's wait `$C7C6`, checked: the wait
`$FF1C`), whose code runs in the zone fantôme with the widescreen off too. The BPS patch described here is kept to compare.

## 2. What the game does, and what changes

As Mega Man 3's, the game runs as tasks under a scheduler; it waits for one to wake at
`$FEA8`-`$FEBC` (Zaxnes' idle loop for this patch). The objects are drawn every frame by `$DB44`
(one way or the other every other frame, the frame counted in `$95`), each through `$DB72`, the
energy bars by `$DF00`; the rest of OAM is hidden from `$97` by `$C421`. A frame whose work does not
fit is a lag frame: `$95` does not count it.

Objects: 24 slots, `$0300` type (0 free), `$0330`/`$0348` x pixel / screen, `$0378`/`$0390` y,
`$0438` the stage list's entry an enemy came from (`$FF` none), `$0528` drawing flags (bit 7 shown,
which the collisions take; bit 4 in the world; bit 3 kept 48 pixels off the screen). Slot 0 is Mega
Man, 1-7 his weapons and the like, 8-23 the enemies. The camera is `$F9:$FC`; the section being
played is `$2D + 1` screens, the camera on its screen `$2E`; `$2F` bit 0 the camera's last move
(right). The stage list (bank `$38`, the stage's data at `$A000`) is entries sorted by place: screen
`$B100`, x `$B180`, y `$B200`, type `$B280` (types `$C0` and up change a palette); `$9E` and `$9F`
the next entries right and left of the spawn window.

| Game routine | Original | Hack |
|---|---|---|
| spawn window (bank `$38` `$8000`) | entries between the camera and camera + 255 are taken | between camera - M and camera + 255 + M, within the section |
| an entry of the list (bank `$38` `$8082`) | a palette change (type `$C0` up) or an enemy | a palette change still waits for the original window, camera to camera + 255; until then the pass stops on it (the entries past it wait too) |
| a list enemy's spawn (bank `$38` `$8152`) | | with "Enemies asleep in the margins" (`margin_freeze`, off by default), it sleeps when its place is off the original screen; off, it lives there at once |
| object loop (bank `$3A` `$8018`, `LDY $0300,X / BEQ` next) | runs every object's routine, then an enemy's collisions | an enemy asleep is skipped while off the original screen; on it (or the option turned off), it wakes for good |
| an object's place (`$DB7C`, in `$DB72`) | an object (bit 4) whose x - camera is off the screen is removed (or, bit 3, kept unseen up to 48 pixels away; some types kept) | the same for Mega Man (slot 0); an enemy shows while its x - camera is within `[LO, HI)`, and so do Mega Man's weapons and helpers (slots 1-7) unless `megaman_attacks_4_3` keeps them to the original screen |
| an object's sprites, their flags (`$DDBF`) | | an enemy asleep, with `margin_freeze_tint`: its sprites flagged (bit 0 of `$5101 + 4 n`, `$5401 + 4 n` on the second page), drawn grey by Zaxnes; the object is the drawing loop's slot `$96` |
| an object's sprites (`$DDBF`) | x = 8-bit screen x + signed offset, the sprite hidden when it carries; the loop stops when OAM is full | 16-bit x, shown within `[-M, 256 + M)`, its high byte to `$5100 + 4 n` (or `$5400 + 4 n`); the loop goes on to the extension's second page (`$5300`) when the first is full, and stops when both are; the rest as the original (the lowest y `$00`, type `$88` hidden down to Mega Man's y + 3, sprites below `$EF` behind the background) |
| energy bars (`$DF19`) | write to OAM from `$97` | write to the page in use |
| the rest of OAM hidden (`$C42C`) | from offset X to the end | the same, then the second page and every high byte, back to the first page |
| collisions (`$F968` Mega Man against an object, `$FA50` his weapons against an enemy) | an object shown (`$0528` bit 7) | an object off the original screen never touches Mega Man; an enemy there is hit by his weapons while they live in the margins |
| a weapon's hit test across (`$FA98`, in `$FA82`: the low byte of the 16-bit difference's magnitude) | 8 bits: an object 256 pixels away would hit | within 256 pixels the game's value; farther (an object past the screen), `$FF`: no hit (the game's with the weapons kept to 4:3) |
| Mega Man's distance across (`$F6E6`, 40 callers: the enemies' behaviours) | the low byte of the magnitude, carry set when he is right | the same within 256 pixels; farther, with enemies in the margins, `$FF` (far), the carry the same |
| the aim at a target (`$F732`, in `$F71E`: 16 directions from the ratio of the x and y distances) | the x distance in 8 bits | 256 or more, with enemies in the margins: both distances halved, the ratio (the direction) kept |
| a homing weapon's search (bank `$3A` `$8CF7`) | the nearest enemy (slots 8-23, shown, flag `$40`), by the low byte of the x distance | farther than 255 pixels, `$FF` (never the nearest); kept to 4:3, an enemy off the original screen too |
| an object near its partner (bank `$38` `$8CFA`: within 20 pixels of the object `$0498,X` across and down, it goes) | the low byte of the x distance | farther than 255 pixels, with enemies in the margins, `$FF` (not near) |
| Mega Man on an object (`$F7D8`, `$F843`: platforms, lifts, Rush and the objects he stands on or is carried by, through `$F89A`) | a 16-bit distance whose high byte bit 0 must be 0 | unchanged: a shown object is at most 503 pixels across from him (`M <= 248`), never a "ghost" platform 256 pixels away; his touch (`$F95D`: enemies, pick-ups, triggers) never reaches an object off the original screen |
| an enemy that turns at the screen's edges (bank `$3A` `$9CBA`: `Y = x - camera`, turning going left below `$10`, going right from `$F0`) | the original screen's edges | with enemies in the margins, `Y = $00` within 16 pixels of `LO`, `$FF` within 16 of `HI`, `$80` between: it turns at the margins' edges (the same as the original where `LO = 0`, `HI = 256`) |
| an object's screen x (bank `$3A` `$8861`: something made only between 24 and 239) | the low byte | with enemies in the margins, `$FF` (nothing made) off the original screen |
| objects made at the screen's edges (bank `$3B` `$B929`, `$B93E`: camera + 248 going left, camera + 8 going right) | the original screen's edges | with enemies in the margins, `HI - 8` and `LO + 8` |
| the main loop's wait (`$C7C6`, `JSR $FF1C`; component `smooth_scroll`) | | the camera `$F9:$FC` reported at `$57F0`-`$57F3` (status `$03` last) while Mega Man is in play (slot 0 used); when the camera moved as far as he did, its fraction is his (`$0318`); then the game's call |
| an enemy's touch (bank `$3A` `$81C1`, `JSR $F95D`) | | none with the option "Invincible" |

`LO = max(-M, section start - camera)`, `HI = min(256 + M, section end - camera)`; M is the margin
for the enemies (`WV_MOBJ`: 0 with `margin_enemies` off), and for Mega Man's weapons and helpers
(`WV_MWEAP`: 0 with `megaman_attacks_4_3` on, or with the enemies kept to the screen); Mega Man
himself keeps the original limits. The game measures most distances in 8 bits (the low byte of a
16-bit difference of the objects' level x, `$0348:$0330`); each routine above gives the game's
value within 256 pixels and a far one past it. The behaviours and the background collisions
otherwise run in the level's coordinates (the stage layout read from PRG-ROM, `$D2FC`), so an enemy
awake in a margin moves and stands there as on the screen. An object the game keeps off
the screen is drawn with the low byte of its screen x alone, as the original (Mega Man while the
game scrolls to another section). With M = 0 every routine does exactly what
the code it replaces does.

Margin: `M = min($5002, 248)` (248: the widest the extension's 8-bit registers carry; sprites show
that far with `$5007` bit 1).

CPU time: 64 lines of overclock (`$5006`) pay for the hack's work and the enemies of the margins;
255 with the option "No slowdown" (on by default). Measured on Pharaoh Man's stage (Rev 1, 200
frames, holding right and jumping, 128-pixel margin, counted with `$95`): from its start the
original runs late no frame, the hack with 64 lines 1; further on the original 2, the hack with 64
lines 29; with 255 lines none. Measured again on 2026-12-23 (headless, 3000 frames from four stages' start, holding right,
jumping and firing, 128-pixel margin, frames in play where `$95` did not count, the READY pause
included): the original 160, 413, 166 and 286; the hack with the enemies awake in the margins (the
default) and "No slowdown" 140, 184, 0 and 31; without "No slowdown" 511, 843, 495 and 1257 (the
previous hack, enemies asleep, 248, 736, 402 and 983): more enemies awake cost more CPU time.

## 3. The extension

Set every frame the NMI updates the screen (`$C028`, `LDA $FA / STA $65` becomes `JSR wide_nmi /
NOP`, which writes `$5003 = M`, `$5004 = $5005 = 0` (the nametable columns are hidden: the decoder
draws the background), `$5007 = $0E` (sprites free of those extents, second sprite page, high bytes
kept from one page to the next: the pages and their high bytes are rebuilt together from `$C42C`
every frame), `$5006 = 64` (255 with "No slowdown"), then does the replaced instructions).

Variables (extension RAM): `WV_M $5200`, the live range `WV_LO $5201`/`$5202` and `WV_HI
$5203`/`$5204` (signed 16-bit), the object's screen x `WV_S $5205`/`$5206`, scratch `WV_T0 $5207`,
`WV_PAGE $5209` (bit 7: the second page is in use), `WV_FULL $520A` (both pages full), `WV_Y $520C`
(the sprite's y), `WV_DORMANT $5220 + slot` (the list entry of an enemy asleep, `$FF` awake: a slot
another object took since is awake), `WV_MOBJ $5240` and `WV_MWEAP $5241` (the enemies' and the
weapons' margins), `WV_FREEZE_ON $5242`, `WV_TINT_ON $5243` (the options), `WV_TINT $5244` (the
flags of the object being drawn), `WV_TINT_WAS $5245`, `WV_MC $5246` (the margin of `wide_range`),
`WV_T1 $5247`, `WV_D $5248`/`$5249` (a 16-bit distance), `WV_CAM_PREV $524A` and `WV_PX_PREV $524B`
(the smooth scrolling's last camera and Mega Man's x). In the pack these are at `$3xxx` (the zone).

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Banks 62 and
63 are the fixed ones (`$C000`, `$E000`), written into both their copies (62 and 66, 63 and 67);
banks `$38` and `$3A` run at `$8000`.

| Address | Replaces | With |
|---|---|---|
| `$C028` | `LDA $FA / STA $65` | `JSR wide_nmi` |
| `$C42C` | `LDA #$F8 / STA $0200,X` (head of the loop hiding the rest of OAM) | `JMP wide_hide_rest` |
| `$DB7C` | `LDA $0330,X / SEC / SBC $FC / STA $13 / STA $00 / LDA $0348,X / SBC $F9 / STA $01 / BEQ $DBC7` | `JSR wide_place / BEQ $DBC7` |
| `$DDBF` | `LDX $97 / BEQ $DE41` (head of an object's sprite loop) | `JMP wide_draw_loop` |
| `$DF19` | `LDX $97 / BEQ $DF56` (head of the energy bars' sprites) | `JMP wide_bars` |
| `$F968` | `LDA $0528,X` | `JSR wide_touchable` |
| `$FA50` | `LDA $0528,X` | `JSR wide_hittable` |
| `$FA98` | `LDA $00 / SEC / SBC $0330,X / PHA / LDA $01 / SBC $0348,X / PLA / BCS / EOR #$FF / ADC #1` | `JSR wide_weapon_dx / JMP $FAAB` |
| `$F6E6` | `LDA $0330` (the routine's head) | `JMP wide_mm_dx` |
| `$F732` | `LDA $01 / SEC / SBC $0330,X / PHA / LDA $02 / SBC $0348,X / PLA / BCS / EOR #$FF / ADC #1 / INY / INY` | `JSR wide_aim_dx / JMP $F747` |
| `$C7C6` (component `smooth_scroll`) | `JSR $FF1C` (the main loop's wait) | `JSR wide_smooth` |
| bank `$38` `$8000` | `CLC / LDA $FC / STA $00 / ADC #$FF / STA $02 / LDA $F9 / STA $01 / ADC #0 / STA $03` | `JSR wide_spawn_window` |
| bank `$38` `$8082` | `LDA $B280,Y / CMP #$C0 / BCC $80DB` | `JSR wide_entry / BCC $80DB` |
| bank `$38` `$8152` | `JSR $F324` | `JSR wide_spawned` |
| bank `$3A` `$8018` | `LDY $0300,X` | `JSR wide_think` |
| bank `$3A` `$81C1` | `JSR $F95D` | `JSR wide_touch` |
| bank `$3A` `$8CF7` | `LDA $0330,Y / SEC / SBC $0330,X / PHA / LDA $0348,Y / SBC $0348,X / PLA / BCS / EOR #$FF / ADC #1` | `JSR wide_target_dx / JMP $8D0C` |
| bank `$38` `$8CFA` | `LDA $0330,X / SEC / SBC $0330,Y / PHA / LDA $0348,X / SBC $0348,Y / PLA / BCS / EOR #$FF / ADC #1` | `JSR wide_pair_dx` and NOPs |
| bank `$3A` `$9CBA` | `LDA $0330,X / SEC / SBC $FC / TAY` | `JSR wide_edge_x` |
| bank `$3A` `$8861` | `LDA $0330,X / SEC / SBC $FC` | `JSR wide_screen_low` |
| bank `$3B` `$B929`, `$B93E` | `LDA $FC / CLC / ADC #$F8` (or `#$08`) `/ STA $0330,Y / LDA $F9 / ADC #0 / STA $0348,Y` | `JSR wide_edge_right` (or `wide_edge_left`) |

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` every frame, the hack reads them there (`WIDE_OPTIONS`).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, `WV_MOBJ = 0`: enemies spawn, live and are removed at the original edges, Mega Man's weapons too (the background of the margins stays); every distance routine the game's |
| 1 | `invincible` | Invincible | off | a testing aid: no enemy touch hurts Mega Man or knocks him back (pits and spikes still kill) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own (with or without the widescreen): the camera reported at the main loop's wait (`$C7C6`, section 2) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | on: an enemy that spawns in a margin sleeps until it reaches the original screen (the hack's behaviour until 2026-12-23) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | with `margin_freeze`: the sleeping enemies' sprites flagged (bit 0 at `$5101 + 4n`, `$5401 + 4n`), drawn grey |
| 7 | `megaman_attacks_4_3` | Mega Man's attacks limited to 4:3 / Attaques de Mega Man limitées au 4:3 | **off** (the common default) | off: his weapons and helpers (slots 1-7), charged shots included, live within the margins and hit the enemies there (never his touch); on, they keep the original limits (the hack until 2026-12-23) |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `MEGAMAN4_OPTIONS`); the
ROM does not depend on them being set.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Mega Man 4 (USA).nes" build/mm4wide.bps
python -I tools/build.py "Mega Man 4 (USA) (Rev 1).nes" build/mm4wide-rev1.bps
```

assembles `src/wide.s` for `$5800` (one 16 KiB bank, the code within its first 2 KiB, `-g`, labels
from `ld65 -Ln`), lays the PRG out in 68 banks of 8 KiB, writes the hooks, `build/mm4wide.nes` (or
`mm4wide-rev1.nes`) and the BPS patch (`tools/make_bps.py`: the fixed banks' copies are SourceCopy
from the player's ROM, the added banks and the hooks TargetRead). `WIDE_SKIP=<hex addresses>`
leaves hooks out, for testing.

## 7. Limits

* No sprite in the vertical margins: the extension carries a high byte for x only.
* Mega Man himself keeps the original screen (the camera follows him).
* With `margin_freeze`, an enemy asleep in a margin hangs where its entry puts it until the original
  screen reaches it.
* The aim of an enemy more than 255 pixels across from its target halves both distances: the
  direction is the game's; a homing weapon's choice ignores enemies past 255 pixels.
* Enemy code the hack does not know of that compares 8-bit screen x (none other found by searching
  every bank for `SBC $FC` and the game's distance idioms) would still take the original edges.
* Near a palette change of the stage list, the enemies past it spawn at the original edge.
* Without "No slowdown", the enemies awake in the margins make the game run late more often than
  the original (section 2).
* The overclock removes lag frames, so a replay of the original's inputs frame for frame may drift
  from the original.

---

## Appendices

### A. `src/wide.s`

```asm
; Mega Man 4 (USA), both builds: the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added to the game (PRG bank 32 of 64 in 16 KiB units: the game's
; 8 KiB banks 0-63 stay where they were and its two fixed banks are copied to banks 126 and 127,
; the ones MMC3 fixes at $C000 and $E000); the widescreen extension's PRG window shows its first
; 2 KiB at $5800-$5FFF, Zaxnes opening it at power-on (the patch's boot window: bank 32, page 0).
; The window is not laid over $6000-$7FFF ($5007 bit 4 off): the game may have PRG-RAM there. The
; game reaches the code through hooks in its own (tools/build.py); the Rev 1 build differs from the
; first in three bytes, none of them hooked, and takes the same code. The background of the
; margins is Zaxnes' margin decoder's work; the hack does the objects, the way the Mega Man 3 hack
; does them:
;
;  * an enemy of the stage's list (object slots 8-23) spawns when it comes within the margin of
;    the screen, and lives and shows until it leaves it, all within the section being played
;    (option margin_enemies, on by default; off, enemies keep the original screen);
;  * one that spawns in a margin lives there at once; with the option margin_freeze it sleeps
;    there instead: it shows (in grey with margin_freeze_tint) but does not move until it comes
;    onto the original screen; awake, it stays awake;
;  * the list's other entries (types $C0 and up: palette changes) still wait for the original
;    screen;
;  * every object's sprites get the high byte of their 16-bit x, and the sprites that no longer
;    fit in the console's 64 go on to the extension's second page instead of being dropped;
;  * an object outside the original screen never touches Mega Man; Mega Man's weapons and
;    helpers (slots 1-7) live within the margins and hit the enemies there (their hit test in 16
;    bits), unless the option megaman_attacks_4_3 keeps them to the original screen; Mega Man
;    (slot 0) keeps the original limits;
;  * the game's 8-bit distances to Mega Man, its aim, a homing weapon's target, an enemy that
;    turns at the screen's edges and the objects made at the screen's edges take the margins;
;  * the camera is reported to Zaxnes at the main loop's wait (the component smooth_scroll).
;
; With a margin of 0 every routine does exactly what the code it replaces does.
;
; In a Zaxnes hack pack (-D PACK) the code is assembled for $2000 instead: the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, and the code reads no data of its own. Its registers and RAM are
; at $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5: $5000-$5FFF stays
; the cartridge's). The game's NMI is left alone: the settings are made from wide_hide_rest, in the
; frame's logic (a hook in the NMI pushed the game's writes of the vblank later, as in Mega Man 2's
; vertical transitions). Rockman 4 (Japan) and Mega Man 4 (Europe) have the same code where the hack
; hooks and calls.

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
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 2 second sprite page,
                                ; bit 3 high bytes kept
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, for the next OAM DMA
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n

OPT_ENEMIES     = $01           ; enemies in the margins
OPT_INVINCIBLE  = $02           ; a testing aid: Mega Man takes no damage
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported (the component smooth_scroll)
OPT_FREEZE      = $20           ; an enemy that spawns in a margin sleeps until the screen
OPT_TINT        = $40           ; the sleeping enemies in grey
OPT_ATTACKS_4_3 = $80           ; Mega Man's weapons kept to the original screen
REPORT          = EXT + $7F0    ; the camera report (+1 x, +2 x high, +3 its fraction; the
                                ; status, $03, last)

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255
FIRST_ENEMY     = $08           ; the slots the stage's list spawns into

; Variables in the extension's RAM (EXT + $200 to EXT + $2FF).
WV_M            = EXT + $200    ; margin of this frame
WV_LOL          = EXT + $201    ; screen x range objects may live in: [LO, HI), signed 16-bit
WV_LOH          = EXT + $202
WV_HIL          = EXT + $203
WV_HIH          = EXT + $204
WV_SL           = EXT + $205    ; screen x of the object at hand, signed 16-bit
WV_SH           = EXT + $206
WV_T0           = EXT + $207    ; scratch
WV_PAGE         = EXT + $209    ; bit 7: the sprites being placed go to the second page
WV_FULL         = EXT + $20A    ; non-zero once both pages are full
WV_X            = EXT + $20B    ; X, kept
WV_Y            = EXT + $20C    ; the y of the sprite at hand
WV_DORMANT      = EXT + $220    ; + slot: the list entry ($0438 + slot) of an enemy asleep, $FF awake
WV_MOBJ         = EXT + $240    ; the margin enemies live in (0: option margin_enemies off)
WV_MWEAP        = EXT + $241    ; the margin Mega Man's weapons live in (0: kept to 4:3)
WV_FREEZE_ON    = EXT + $242    ; non-zero: enemies that spawn in a margin sleep (option)
WV_TINT_ON      = EXT + $243    ; non-zero: the sleeping enemies in grey (options)
WV_TINT         = EXT + $244    ; the flags of the sprites of the object being drawn
WV_TINT_WAS     = EXT + $245    ; WV_TINT_ON of the last frame (the flags to clear)
WV_MC           = EXT + $246    ; the margin wide_range takes
WV_T1           = EXT + $247    ; scratch
WV_DL           = EXT + $248    ; a distance, 16-bit
WV_DH           = EXT + $249
WV_CAM_PREV     = EXT + $24A    ; the smooth scrolling: the camera x and Mega Man's last frame
WV_PX_PREV      = EXT + $24B

; The game.
OAM             = $0200
CAM_LO          = $FC           ; the camera's x: pixel and screen
CAM_HI          = $F9
SECTION_LENGTH  = $2D           ; the section being played: $2D + 1 screens, the camera on its
SECTION_SCREEN  = $2E           ; screen $2E
DIRECTION       = $2F           ; bit 0: the camera last moved right
OBJ_TYPE        = $0300         ; + slot: 0 free
OBJ_X_FRAC      = $0318         ; + slot: x, fraction
OBJ_X           = $0330         ; + slot: x, pixel and screen
OBJ_SCREEN      = $0348
OBJ_ENTRY       = $0438         ; + slot: the stage list's entry an enemy came from ($FF none)
OBJ_DRAW        = $0528         ; + slot: bit 7 shown (the collisions take it), bit 4 in the world
OAM_NEXT        = $97           ; where the next sprite goes in OAM
LIST_SCREEN     = $B100         ; the stage list (bank $38, the stage's data at $A000): screen,
LIST_X          = $B180         ; x
LIST_TYPE       = $B280         ; and type of each entry

; The game's routines.
TOUCH_TEST      = $F95D         ; Mega Man against object X: carry clear when they touch
SPAWN_SETUP     = $F324         ; the end of a list enemy's spawn
SPAWN_RIGHT_DONE = $8068        ; bank $38: the spawner's pass going right, done
SPAWN_LEFT_DONE = $8033         ; bank $38: its pass going left, done
FRAME_WAIT      = $FF1C         ; the task's wait for the next frame
AIM_DONE        = $F747         ; the aim routine ($F71E), after its x distance
WEAPON_DX_DONE  = $FAAB         ; a weapon's hit test ($FA82), after its x distance
TARGET_DX_DONE  = $8D0C         ; bank $3A: a homing weapon's search, after a distance

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $5800
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($C028, in place of LDA $FA / STA $65, the update of a frame the game finished; the BPS
; build only): the extension's settings for the next frame.
.ifndef PACK
wide_nmi:
    JSR     wide_settings
    LDA     $FA
    STA     $65
    RTS
.endif

; The extension's settings: the margin, the extents, the layout and the overclock (A only).
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    LDA     WIDE_OPTIONS                ; enemies in the margins (option)
    AND     #OPT_ENEMIES
    BEQ     @objects
    LDA     WV_M
@objects:
    STA     WV_MOBJ
    BEQ     @weapons                    ; Mega Man's weapons in them too, unless kept to 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     @weapons
@reach:
    LDA     WV_MOBJ
@weapons:
    STA     WV_MWEAP
    LDA     WIDE_OPTIONS                ; enemies asleep in the margins, in grey
    AND     #OPT_FREEZE
    STA     WV_FREEZE_ON
    BEQ     @tint
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
@tint:
    STA     WV_TINT_ON
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #$0E                        ; sprites free of the extents, second sprite page, high
                                        ; bytes kept (every sprite placed in a margin gets one)
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS
    AND     #OPT_NO_SLOWDOWN
    BEQ     @normal
    LDA     #NO_SLOWDOWN_LINES
    BNE     @overclock
@normal:
    LDA     #OVERCLOCK_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    RTS

; ---------------------------------------------------------------------------- ;
; The screen x of object X (its x minus the camera's), into WV_SL/WV_SH.
wide_screen_x:
    SEC
    LDA     OBJ_X,x
    SBC     CAM_LO
    STA     WV_SL
    LDA     OBJ_SCREEN,x
    SBC     CAM_HI
    STA     WV_SH
    RTS

; The screen x range objects may live in, into WV_LO/WV_HI (signed 16-bit), for the margin WV_MC:
;   [max(-M, section start - camera), min(256 + M, section end - camera)).
wide_range:
    SEC                                 ; LO = section start - camera
    LDA     #$00
    SBC     CAM_LO
    STA     WV_LOL
    LDA     #$00
    SBC     SECTION_SCREEN
    STA     WV_LOH
    CLC                                 ; LO + M < 0: LO = -M
    LDA     WV_LOL
    ADC     WV_MC
    LDA     WV_LOH
    ADC     #$00
    BPL     @hi
    SEC
    LDA     #$00
    SBC     WV_MC
    STA     WV_LOL
    LDA     #$00
    SBC     #$00
    STA     WV_LOH
@hi:
    SEC                                 ; HI = section end - camera
    LDA     #$00
    SBC     CAM_LO
    STA     WV_HIL
    LDA     SECTION_LENGTH
    SBC     SECTION_SCREEN
    CLC
    ADC     #$01
    STA     WV_HIH
    SEC                                 ; HI - 256 > M: HI = 256 + M
    LDA     WV_HIL
    SBC     WV_MC
    LDA     WV_HIH
    SBC     #$01
    BMI     @rts
    BNE     @cap
    LDA     WV_HIL
    CMP     WV_MC
    BCC     @rts
    BEQ     @rts
@cap:
    LDA     WV_MC
    STA     WV_HIL
    LDA     #$01
    STA     WV_HIH
@rts:
    RTS

; Whether object X lives: carry clear when its screen x (WV_S, set) is within the range of the
; margin WV_MC (wide_range).
wide_inside:
    JSR     wide_range
    SEC                                 ; S - LO >= 0
    LDA     WV_SL
    SBC     WV_LOL
    LDA     WV_SH
    SBC     WV_LOH
    BVC     :+
    EOR     #$80
:   BMI     @outside
    SEC                                 ; S - HI < 0
    LDA     WV_SL
    SBC     WV_HIL
    LDA     WV_SH
    SBC     WV_HIH
    BVC     :+
    EOR     #$80
:   BPL     @outside
    CLC
    RTS
@outside:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; An object's place ($DB7C, in place of $13 = $00 = x - camera, $01 its high byte and "BEQ on
; the screen"; then BEQ $DBC7): Z set when it shows (the original: on the screen; an enemy within
; the margins too, and Mega Man's weapons and helpers, slots 1-7, unless kept to 4:3), carry set
; when it is right of the camera's screen (the original's test of $DB96 on an object off the
; screen).
wide_place:
    JSR     wide_screen_x
    LDA     WV_SL
    STA     $13
    STA     $00
    LDA     WV_SH
    STA     $01
    BEQ     @rts                        ; on the screen
    CPX     #FIRST_ENEMY
    BCS     @enemy
    CPX     #$01
    BCC     @off                        ; Mega Man
    LDA     WV_MWEAP
    JMP     @margin
@enemy:
    LDA     WV_MOBJ
@margin:
    BEQ     @off                        ; no margin: the original
    STA     WV_MC
    JSR     wide_inside
    BCS     @off
    LDA     #$00                        ; in a margin
@rts:
    RTS
@off:
    LDA     WV_SH                       ; off: C set when right of the camera, Z clear; drawn
    EOR     #$80                        ; (an object the game keeps) with the low byte of its
    CMP     #$80                        ; screen x alone, as the original
    LDA     #$00
    STA     WV_SH
    LDA     #$01
    RTS

; Whether object X can touch Mega Man ($F968, in place of LDA $0528,X; then BPL: no): not while
; it is off the original screen.
wide_touchable:
    JSR     wide_screen_x
    LDA     WV_SH
    BNE     @no
    LDA     OBJ_DRAW,x
    RTS
@no:
    LDA     #$00
    RTS

; Whether enemy X can be hit by Mega Man's weapons ($FA50, in place of LDA $0528,X; then BPL:
; no): off the original screen, only while his weapons live in the margins.
wide_hittable:
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @on
    LDA     WV_MWEAP
    BEQ     @no
@on:
    LDA     OBJ_DRAW,x
    RTS
@no:
    LDA     #$00
    RTS

; A weapon's hit test across ($FA98, in place of A = |$01:$00 - x of enemy X|, low byte: the
; game's 16-bit difference, its low byte's magnitude; then JMP $FAAB, CMP $E7). Within 256 pixels
; the game's value; farther (an object past the original screen), $FF: no hit, while the weapons
; live in the margins (else the game's).
wide_weapon_dx:
    SEC
    LDA     $00
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     $01
    SBC     OBJ_SCREEN,x
    STA     WV_DH
    BCS     @positive
    SEC                                 ; |d|
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
    STA     WV_DH
@positive:
    LDA     WV_DH
    BEQ     @near
    LDA     WV_MWEAP
    BEQ     @near
    LDA     #$FF
    RTS
@near:
    LDA     WV_DL
    RTS

; ---------------------------------------------------------------------------- ;
; Distances the enemies' behaviours take. The game measures them in 8 bits (the low byte of a
; 16-bit difference); in the margins an object may be farther than 255 pixels from Mega Man.
; With M = 0 each routine returns what the game's does.

; Mega Man's distance across from object X ($F6E6, the routine, in place of its first
; instruction): A = |d| (the low byte), carry set when Mega Man is right of it (d >= 0); X and Y
; kept. 256 or more, with enemies in the margins: $FF (far).
wide_mm_dx:
    LDA     OBJ_X
    SEC
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     OBJ_SCREEN
    SBC     OBJ_SCREEN,x
    BCC     @left
    BEQ     @right_near
    LDA     WV_MOBJ
    BEQ     @right_near
    LDA     #$FF
    SEC
    RTS
@right_near:
    SEC
    LDA     WV_DL
    RTS
@left:
    STA     WV_DH
    SEC                                 ; |d|
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
    BEQ     @left_near
    LDA     WV_MOBJ
    BEQ     @left_near
    LDA     #$FF
    CLC
    RTS
@left_near:
    CLC
    LDA     WV_DL
    RTS

; The aim at a target ($F732, in the routine $F71E: $00 = |dy|, Y = 0 or 4 (below), $02:$01 the
; target's x; in place of $01 = |$02:$01 - x of object X|, low byte, Y + 2 when the target is
; left; then JMP $F747, STA $01). 256 or more, with enemies in the margins: both distances halved,
; which keeps the direction the routine picks from their ratio.
wide_aim_dx:
    SEC
    LDA     $01
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     $02
    SBC     OBJ_SCREEN,x
    STA     WV_DH
    BCS     @positive
    INY
    INY
    SEC                                 ; |d|
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
    STA     WV_DH
@positive:
    LDA     WV_DH
    BEQ     @near
    LDA     WV_MOBJ
    BEQ     @near
    LSR     WV_DH
    ROR     WV_DL
    LSR     $00
    LDA     WV_DH
    BEQ     @near
    LDA     #$FF
    RTS
@near:
    LDA     WV_DL
    RTS

; A homing weapon's search for the nearest enemy (bank $3A $8CF7, in place of A = |x of enemy Y
; - x of weapon X|, low byte; then JMP $8D0C, CMP $01: nearer than the best so far). Farther than
; 255 pixels, with enemies in the margins: $FF (never the nearest); an enemy off the original
; screen while the weapons are kept to 4:3: $FF too.
wide_target_dx:
    SEC
    LDA     OBJ_X,y
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     OBJ_SCREEN,y
    SBC     OBJ_SCREEN,x
    STA     WV_DH
    BCS     @positive
    SEC                                 ; |d|
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
    STA     WV_DH
@positive:
    LDA     WV_MOBJ
    BEQ     @near                       ; no margin: the game's
    LDA     WV_DH
    BNE     @far
    LDA     WV_MWEAP
    BNE     @near
    SEC                                 ; kept to 4:3: the enemy on the original screen only
    LDA     OBJ_X,y
    SBC     CAM_LO
    LDA     OBJ_SCREEN,y
    SBC     CAM_HI
    BNE     @far
@near:
    LDA     WV_DL
    RTS
@far:
    LDA     #$FF
    RTS

; An object near its partner (bank $38 $8CFA, in place of A = |x of object X - x of object Y|,
; low byte, Y = $0498,X; then CMP #$14: within 20 pixels, it goes): farther than 255 pixels,
; with enemies in the margins, $FF (not near). The hook is a JSR and NOPs, whichever window the
; bank is seen at.
wide_pair_dx:
    SEC
    LDA     OBJ_X,x
    SBC     OBJ_X,y
    STA     WV_DL
    LDA     OBJ_SCREEN,x
    SBC     OBJ_SCREEN,y
    STA     WV_DH
    BCS     @positive
    SEC                                 ; |d|
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
    STA     WV_DH
@positive:
    LDA     WV_DH
    BEQ     @near
    LDA     WV_MOBJ
    BEQ     @near
    LDA     #$FF
    RTS
@near:
    LDA     WV_DL
    RTS

; An enemy that turns at the screen's edges (bank $3A $9CBA, in place of Y = x - camera, low
; byte; then it turns going left below $10, going right from $F0): with enemies in the margins, Y
; is $00 within 16 pixels of the left of the range it lives in, $FF within 16 of its right, $80
; between, so it turns at the edges of the margins.
wide_edge_x:
    JSR     wide_screen_x
    LDA     WV_MOBJ
    BNE     @wide
    LDY     WV_SL
    RTS
@wide:
    STA     WV_MC
    JSR     wide_range
    CLC                                 ; S < LO + 16: $00
    LDA     WV_LOL
    ADC     #$10
    STA     WV_T0
    LDA     WV_LOH
    ADC     #$00
    STA     WV_T1
    SEC
    LDA     WV_SL
    SBC     WV_T0
    LDA     WV_SH
    SBC     WV_T1
    BVC     :+
    EOR     #$80
:   BPL     @not_left
    LDY     #$00
    RTS
@not_left:
    SEC                                 ; S >= HI - 16: $FF
    LDA     WV_HIL
    SBC     #$10
    STA     WV_T0
    LDA     WV_HIH
    SBC     #$00
    STA     WV_T1
    SEC
    LDA     WV_SL
    SBC     WV_T0
    LDA     WV_SH
    SBC     WV_T1
    BVC     :+
    EOR     #$80
:   BMI     @between
    LDY     #$FF
    RTS
@between:
    LDY     #$80
    RTS

; An object's screen x, low byte (bank $3A $8861, in place of LDA $0330,X / SEC / SBC $FC; then
; CMP #$F0 and #$18: something is made there only between 24 and 239): with enemies in the
; margins, $FF (nothing made) for an object off the original screen.
wide_screen_low:
    JSR     wide_screen_x
    LDA     WV_MOBJ
    BEQ     @low
    LDA     WV_SH
    BEQ     @low
    LDA     #$FF
    RTS
@low:
    LDA     WV_SL
    RTS

; An object made at the screen's right or left edge (bank $3B $B929 and $B93E, in place of its x =
; camera + 248, or camera + 8; Y its slot; then RTS): with enemies in the margins, 8 pixels inside
; the right or left edge of the range enemies live in.
wide_edge_right:
    LDA     WV_MOBJ
    BNE     :+
    LDA     CAM_LO                      ; the original
    CLC
    ADC     #$F8
    STA     OBJ_X,y
    LDA     CAM_HI
    ADC     #$00
    STA     OBJ_SCREEN,y
    RTS
:   STA     WV_MC
    JSR     wide_range
    SEC                                 ; HI - 8
    LDA     WV_HIL
    SBC     #$08
    STA     WV_T0
    LDA     WV_HIH
    SBC     #$00
    JMP     wide_edge_at

wide_edge_left:
    LDA     WV_MOBJ
    BNE     :+
    LDA     CAM_LO                      ; the original
    CLC
    ADC     #$08
    STA     OBJ_X,y
    LDA     CAM_HI
    ADC     #$00
    STA     OBJ_SCREEN,y
    RTS
:   STA     WV_MC
    JSR     wide_range
    CLC                                 ; LO + 8
    LDA     WV_LOL
    ADC     #$08
    STA     WV_T0
    LDA     WV_LOH
    ADC     #$00

; x of object Y = camera + A:WV_T0 (signed).
wide_edge_at:
    STA     WV_T1
    CLC
    LDA     CAM_LO
    ADC     WV_T0
    STA     OBJ_X,y
    LDA     CAM_HI
    ADC     WV_T1
    STA     OBJ_SCREEN,y
    RTS

; ---------------------------------------------------------------------------- ;
; Sleeping enemies (option margin_freeze, off by default). An enemy of the stage list that spawns
; in a margin shows but does not move until it comes onto the original screen; from then on it
; lives as the original does, margins included. Off, it lives there at once.

; The end of a list enemy's spawn (bank $38 $8152, in place of JSR $F324; X the slot): it sleeps
; when it spawned off the original screen, with the option.
wide_spawned:
    JSR     SPAWN_SETUP
    LDA     WV_FREEZE_ON                ; asleep only with the option (else awake at once)
    BEQ     @awake
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @awake
    LDA     OBJ_ENTRY,x
    JMP     @set
@awake:
    LDA     #$FF
@set:
    STA     WV_DORMANT,x
    RTS

; The object loop (bank $3A $8018, in place of LDY $0300,X; then BEQ: next slot): an enemy asleep
; skips its frame (its routine and its collisions) while off the original screen; on it, it wakes.
; Y the object's type, Z set for none.
wide_think:
    CPX     #FIRST_ENEMY
    BCC     @run
    LDA     WV_DORMANT,x
    CMP     #$FF
    BEQ     @run
    CMP     OBJ_ENTRY,x                 ; another object took the slot since: awake
    BNE     @wake
    LDA     WV_FREEZE_ON                ; the option turned off: awake
    BEQ     @wake
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @wake
    LDY     #$00                        ; asleep: as if the slot were free
    RTS
@wake:
    LDA     #$FF
    STA     WV_DORMANT,x
@run:
    LDY     OBJ_TYPE,x
    RTS

; ---------------------------------------------------------------------------- ;
; The spawn window (bank $38 $8000, in place of $01:$00 = camera, $03:$02 = camera + 255): the
; stage list (entries sorted by place) spawns the enemies between camera - M and camera + 255 + M,
; within the section being played (M = WV_MOBJ: 0 with the option margin_enemies off).
wide_spawn_window:
    SEC                                 ; left = camera - M
    LDA     CAM_LO
    SBC     WV_MOBJ
    STA     $00
    LDA     CAM_HI
    SBC     #$00
    STA     $01
    BCC     @first                      ; before the level
    LDA     CAM_HI                      ; the section's first screen
    SEC
    SBC     SECTION_SCREEN
    STA     WV_T0
    LDA     $01
    CMP     WV_T0
    BCS     @right
@first:
    LDA     #$00                        ; before the section: its start
    STA     $00
    LDA     CAM_HI
    SEC
    SBC     SECTION_SCREEN
    STA     $01
@right:
    CLC                                 ; right = camera + 255 + M
    LDA     CAM_LO
    ADC     #$FF
    STA     $02
    LDA     CAM_HI
    ADC     #$00
    STA     $03
    CLC
    LDA     $02
    ADC     WV_MOBJ
    STA     $02
    LDA     $03
    ADC     #$00
    STA     $03
    LDA     CAM_HI                      ; the section's last screen
    SEC
    SBC     SECTION_SCREEN
    CLC
    ADC     SECTION_LENGTH
    STA     WV_T0
    LDA     $03
    CMP     WV_T0
    BCC     @rts
    BEQ     @rts
    LDA     #$FF                        ; past the section: its last pixel
    STA     $02
    LDA     WV_T0
    STA     $03
@rts:
    RTS

; An entry of the list (bank $38 $8082, in place of LDA $B280,Y / CMP #$C0; then BCC: an enemy;
; Y the entry): one of the other types (a palette change) still waits for the original window,
; camera to camera + 255; until then neither it nor the entries past it are taken (back to the
; end of the spawner's pass, the pass's index left on it).
wide_entry:
    LDA     LIST_TYPE,y
    CMP     #$C0
    BCC     @rts
    LDA     LIST_X,y                    ; entry - camera, 16-bit
    SEC
    SBC     CAM_LO
    LDA     LIST_SCREEN,y
    SBC     CAM_HI
    BNE     @wait                       ; not within camera to camera + 255
    LDA     LIST_TYPE,y
    SEC
@rts:
    RTS
@wait:
    PLA                                 ; out of this routine and the spawn routine ($8080)
    PLA
    PLA
    PLA
    LDA     DIRECTION
    AND     #$01
    BEQ     @left
    JMP     SPAWN_RIGHT_DONE
@left:
    JMP     SPAWN_LEFT_DONE

; ---------------------------------------------------------------------------- ;
; Sprites. The console has 64; the extension a second page of 64 at $5300, which the game's
; sprite loops move on to when the first is full, instead of stopping.

; $C42C, in place of the loop that hides the sprites from offset X: that, then the second page and
; every high byte (kept from one page to the next: the pages and their high bytes are rebuilt
; together, every frame from here), back to the first page.
wide_hide_rest:
.ifdef PACK
    JSR     wide_settings               ; the pack's settings, once a frame (X kept)
.endif
    LDA     #$F8
@game:
    STA     OAM,x
    INX
    INX
    INX
    INX
    BNE     @game
@both:
    LDA     #$00
    STA     WIDE_SPRHI,x
    STA     EXTRA_SPRHI,x
    LDA     #$F8
    STA     EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE     @both
    LDA     WV_TINT_ON                  ; the sprites' flags (grey), while they may be set
    ORA     WV_TINT_WAS
    BEQ     @flags_done
    TXA
@flags:
    STA     WIDE_SPRHI+1,x
    STA     EXTRA_SPRHI+1,x
    INX
    INX
    INX
    INX
    BNE     @flags
@flags_done:
    LDA     WV_TINT_ON
    STA     WV_TINT_WAS
    STX     WV_PAGE
    STX     WV_FULL
    RTS

; Moves on to the second page once the first is full (X wrapped to 0); sets WV_FULL once both
; are. Z clear while there is room. X the new offset.
.macro NEXT_PAGE
    BIT     WV_PAGE
    BPL     :+
    INC     WV_FULL
    JMP     :++
:   LDA     #$80
    STA     WV_PAGE
:
.endmacro

; Stores A at byte k of the sprite at offset X of the page in use (flags N and V change).
.macro PUT k
    BIT     WV_PAGE
    BMI     :+
    STA     OAM+k,x
    JMP     :++
:   STA     EXTRA_OAM+k,x
:
.endmacro

; The sprite loop of one object ($DDBF, in place of LDX $97 / BEQ: OAM full), the original's, on
; the page in use, the x in 16 bits: a sprite whose x is past the margins is hidden; one in a
; margin gets the high byte of its x. Y the index in the tile list ($02) and the position list
; ($05), $04 sprites less one, $12 the object's y, $13 and WV_SH its screen x, $10 its flip, $11
; its priority, $00 the lowest y shown (0: no limit), $01 the object's type.
wide_draw_loop:
    LDA     WV_FULL
    BEQ     :+
    RTS
:   LDA     #$00                        ; an enemy asleep in grey (options): its sprites' flags
    LDX     $96                         ; the object being drawn (the drawing loop's slot)
    CPX     #FIRST_ENEMY
    BCC     @tint
    LDA     WV_TINT_ON
    BEQ     @tint
    LDA     WV_DORMANT,x
    CMP     OBJ_ENTRY,x
    BNE     @awake
    CMP     #$FF
    BEQ     @awake
    LDA     #$01
    BNE     @tint
@awake:
    LDA     #$00
@tint:
    STA     WV_TINT
    LDX     OAM_NEXT
@sprite:
    INY
    LDA     ($02),y                     ; tile
    PUT     1
    LDA     $00
    BEQ     @plain
    LDA     $12                         ; with a lowest y
    CLC
    ADC     ($05),y
    STA     WV_Y
    BCS     @carry
    CMP     #$F8
    BCS     @far_y
    CMP     $00
    BCS     @far_y
    BCC     @y_ok
@carry:
    LDA     ($05),y
    CMP     #$C0
    BCS     @y_ok
    BCC     @far_y
@plain:
    LDA     $12
    CLC
    ADC     ($05),y
    STA     WV_Y
    LDA     ($05),y
    BMI     @up
    BCC     @y_ok
    BCS     @far_y
@up:
    BCC     @far_y
@y_ok:
    LDA     $01                         ; type $88: hidden down to Mega Man's y + 3
    CMP     #$88
    BNE     @under
    LDA     $038F
    CLC
    ADC     #$03
    CMP     WV_Y
    BCC     @under
@far_y:
    JMP     @hide_y
@under:
    LDA     WV_Y
    PUT     0
    INY
    LDA     $EF                         ; below $EF: behind the background
    BEQ     @attr
    CMP     WV_Y
    BCS     @attr
    LDA     #$20
    STA     $11
@attr:
    LDA     ($02),y
    EOR     $10
    ORA     $11
    PUT     2
    LDA     ($05),y                     ; x = S + signed offset
    CLC
    BMI     @neg
    ADC     $13
    STA     WV_T0
    LDA     WV_SH
    ADC     #$00
    JMP     @high
@neg:
    ADC     $13
    STA     WV_T0
    LDA     WV_SH
    ADC     #$FF
@high:
    BEQ     @show                       ; 0 <= x < 256
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @hide
    PHA
    LDA     WV_T0                       ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    PLA
    BCC     @hide
    BCS     @show
@right:
    PHA
    LDA     WV_T0                       ; 256 <= x: below 256 + M?
    CMP     WV_M
    PLA
    BCS     @hide
@show:
    BIT     WV_PAGE
    BMI     @x2
    STA     WIDE_SPRHI,x
    LDA     WV_TINT
    STA     WIDE_SPRHI+1,x
    LDA     WV_T0
    STA     OAM+3,x
    JMP     @next
@x2:
    STA     EXTRA_SPRHI,x
    LDA     WV_TINT
    STA     EXTRA_SPRHI+1,x
    LDA     WV_T0
    STA     EXTRA_OAM+3,x
@next:
    INX
    INX
    INX
    INX
    STX     OAM_NEXT
    BNE     @more
    NEXT_PAGE
    LDA     WV_FULL
    BNE     @rts
@more:
    DEC     $04
    BMI     @rts
    JMP     @sprite
@rts:
    RTS
@hide_y:
    INY
@hide:
    LDA     #$F8
    PUT     0
    JMP     @more

; The energy bars ($DF19, the rest of the routine, in place of LDX $97 / BEQ: OAM full): $00 the
; energy, $01 the attributes, $02 the x; on the page in use.
wide_bars:
    LDA     WV_FULL
    BNE     @rts
    LDX     OAM_NEXT
    LDA     #$48
    STA     $03
@sprite:
    BIT     WV_PAGE
    BMI     @second
    LDA     $01
    STA     OAM+2,x
    LDA     $02
    STA     OAM+3,x
    LDA     $03
    STA     OAM,x
    JSR     @tile
    STA     OAM+1,x
    JMP     @next
@second:
    LDA     $01
    STA     EXTRA_OAM+2,x
    LDA     $02
    STA     EXTRA_OAM+3,x
    LDA     $03
    STA     EXTRA_OAM,x
    JSR     @tile
    STA     EXTRA_OAM+1,x
@next:
    INX
    INX
    INX
    INX
    STX     OAM_NEXT
    BNE     @step
    NEXT_PAGE
    LDA     WV_FULL
    BNE     @rts
@step:
    LDA     $03
    SEC
    SBC     #$08
    STA     $03
    CMP     #$10
    BNE     @sprite
@rts:
    RTS
@tile:                                  ; the tile of the next 4 points of energy
    LDY     #$04
    LDA     $00
    SEC
    SBC     #$04
    BCS     :+
    LDY     $00
    LDA     #$00
:   STA     $00
    TYA
    ORA     #$80
    RTS

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1, a testing aid): Mega Man takes no damage.

; Bank $3A $81C1, in place of JSR $F95D (an enemy touches Mega Man): invincible, never.
wide_touch:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    BEQ     @test
    SEC
    RTS
@test:
    JMP     TOUCH_TEST

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): the main loop's wait ($C7C6, in place of JSR $FF1C, the frame's work done and its
; sprites drawn) reports the camera $F9:$FC to Zaxnes while Mega Man is in play (slot 0 used);
; when the camera moved as far as he did, its fraction is his ($0318). X and Y kept (the wait
; keeps them for the task).
wide_smooth:
    LDA     WIDE_OPTIONS
    AND     #OPT_SMOOTH
    BEQ     @done
    LDA     OBJ_TYPE
    BEQ     @done
    LDA     CAM_LO
    STA     REPORT + 1
    LDA     CAM_HI
    STA     REPORT + 2
    LDA     CAM_LO                      ; the camera's move this frame
    SEC
    SBC     WV_CAM_PREV
    BEQ     @still
    STA     WV_T1
    LDA     OBJ_X                       ; Mega Man's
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
@done:
    JMP     FRAME_WAIT

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $6000, error, "widescreen code past the 2 KiB window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Mega Man 4 (USA) widescreen hack (advanced mode) and its BPS patch, for either build.

Usage: python -I tools/build.py <Mega Man 4 (USA).nes or its Rev 1> [out.bps]
       python -I tools/build.py <Mega Man 4 (USA).nes or its Rev 1> --pack <out.zxpk>

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank whose first 2 KiB the widescreen extension's PRG window shows at $5800-$5FFF (Zaxnes
   opens it at power-on for this patch: bank 32, page 0).
2. Lays the PRG-ROM out as 68 banks of 8 KiB: the game's 64 where they were, the hack's 16 KiB as
   banks 64-65, and the game's fixed banks 62 and 63 again as banks 66 and 67, the ones MMC3
   fixes at $C000 and $E000 (Zaxnes' MMC3 takes the last two banks, whatever their count).
3. Writes the hooks into the game's banks, each checked against the bytes it replaces (those of
   the fixed banks into both their copies). Both builds take the same hooks: the Rev 1 build
   differs from the first in three bytes, none of them hooked.
4. Writes build/mm4wide.nes or build/mm4wide-rev1.nes (header: 34 PRG banks of 16 KiB) and, if
   asked, the BPS patch (data without iNES header; the game's banks copied come from the player's
   ROM).

With --pack, the layout and the patched ROM give way to a Zaxnes hack pack, format 2, written
by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its folder in the environment variable
ZAXNES_TOOLS): NTSC, MMC3, the code (its used part), and the hooks as a 16 KiB bank and a CPU address
each, the ROM keeping its size.
The invincibility hook is a component of its own, "invincible" (`LDA #$02 / SEC` for the `JSR` of
the touch test: no touch), applied by Zaxnes while that option is on, with or without the
widescreen; so is the smooth scrolling's, "smooth_scroll" (the main loop's wait reports the
camera); every other hook is the "widescreen" component, in two groups ("core", Base, and
"enemies", Enemies in the margins).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCES = {0x2BC67AA8: 'mm4wide', 0x18A2E74F: 'mm4wide-rev1'}
EUROPE_CRC = 0x1B932BEA         # Mega Man 4 (Europe): the same code where the hack hooks; a pack only
BANK_SIZE = 0x2000
PRG_BANKS = 64
PRG_SIZE = PRG_BANKS * BANK_SIZE
CHR_SIZE = 0
TARGET_BANKS = 68
HACK_BANK = 64
FIXED = (62, 63)
CODE_START = 0x5800
CODE_SIZE = 0x4000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def hooks(sym):
    """The patches: (bank, address, original bytes, new bytes); banks 62 and 63 are the fixed
    ones ($C000, $E000), the others are seen at $8000."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The NMI: the extension's settings.
    # (the pack has no wide_nmi: it leaves this hook out, NMI_HOOK).
    put(62, 0xC028, 'a5 fa 85 65', jsr(sym.get('wide_nmi', 0)))
    # Sprites: the rest of OAM hidden (and the second page), an object's place, its sprite loop,
    # the energy bars.
    put(62, 0xC42C, 'a9 f8 9d 00 02', jmp(sym['wide_hide_rest']))
    put(62, 0xDB7C, 'bd 30 03 38 e5 fc 85 13 85 00 bd 48 03 e5 f9 85 01 f0 38',
        jsr(sym['wide_place']) + bytes([0xF0, 0x46]))          # BEQ $DBC7
    put(62, 0xDDBF, 'a6 97 f0 7e', jmp(sym['wide_draw_loop']))
    put(62, 0xDF19, 'a6 97 f0 39', jmp(sym['wide_bars']))
    # Collisions: Mega Man's touch not with an object off the original screen; his weapons' hits
    # there while they live in the margins, their hit test across in 16 bits.
    put(63, 0xF968, 'bd 28 05', jsr(sym['wide_touchable']))
    put(63, 0xFA50, 'bd 28 05', jsr(sym['wide_hittable']))
    put(63, 0xFA98, 'a5 00 38 fd 30 03 48 a5 01 fd 48 03 68 b0 04 49 ff 69 01',
        jsr(sym['wide_weapon_dx']) + jmp(0xFAAB))
    # The enemies' behaviours in the margins: Mega Man's distance, the aim, a homing weapon's
    # target, an enemy turning at the screen's edges, an object's screen x, objects made at the
    # screen's edges.
    put(63, 0xF6E6, 'ad 30 03', jmp(sym['wide_mm_dx']))
    put(63, 0xF732, 'a5 01 38 fd 30 03 48 a5 02 fd 48 03 68 b0 06 49 ff 69 01 c8 c8',
        jsr(sym['wide_aim_dx']) + jmp(0xF747))
    put(0x3A, 0x8CF7, 'b9 30 03 38 fd 30 03 48 b9 48 03 fd 48 03 68 b0 04 49 ff 69 01',
        jsr(sym['wide_target_dx']) + jmp(0x8D0C))
    put(0x38, 0x8CFA, 'bd 30 03 38 f9 30 03 48 bd 48 03 f9 48 03 68 b0 04 49 ff 69 01',
        jsr(sym['wide_pair_dx']))
    put(0x3A, 0x9CBA, 'bd 30 03 38 e5 fc a8', jsr(sym['wide_edge_x']))
    put(0x3A, 0x8861, 'bd 30 03 38 e5 fc', jsr(sym['wide_screen_low']))
    put(0x3B, 0xB929, 'a5 fc 18 69 f8 99 30 03 a5 f9 69 00 99 48 03', jsr(sym['wide_edge_right']))
    put(0x3B, 0xB93E, 'a5 fc 18 69 08 99 30 03 a5 f9 69 00 99 48 03', jsr(sym['wide_edge_left']))
    # The main loop's wait: the camera reported (smooth scrolling, a component of its own).
    put(62, 0xC7C6, '20 1c ff', jsr(sym['wide_smooth']))
    # The spawn window, the list's other entries, a list enemy's spawn, the object loop
    # (sleeping enemies).
    put(0x38, 0x8000, '18 a5 fc 85 00 69 ff 85 02 a5 f9 85 01 69 00 85 03',
        jsr(sym['wide_spawn_window']))
    put(0x38, 0x8082, 'b9 80 b2 c9 c0 90 52', jsr(sym['wide_entry']) + bytes([0x90, 0x54]))  # BCC $80DB
    put(0x38, 0x8152, '20 24 f3', jsr(sym['wide_spawned']))
    put(0x3A, 0x8018, 'bc 00 03', jsr(sym['wide_think']))
    # Invincibility: an enemy's touch.
    put(0x3A, 0x81C1, '20 5d f9', jsr(sym['wide_touch']))
    return out


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


PACK_START = 0x2000             # the pack's code: the zone fantôme
PACK_SIZE = 0x1000              # its code half ($3000-$3FFF holds the extension)


def assemble(defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    start, size = (PACK_START, PACK_SIZE) if 'PACK' in defines else (CODE_START, CODE_SIZE)
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${start:04X}, size = ${size:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + [flag for symbol in defines for flag in ('-D', symbol)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)],
                   check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


# The hook of the option "Invincible": a component of the pack of its own.
INVINCIBLE_HOOK = (0x3a, 0x81c1)


# The NMI's hook: the BPS build's only (the pack makes its settings from wide_hide_rest).
NMI_HOOK = (62, 0xC028)

# The hooks of the group "enemies" (their spawn window and list entries, a list enemy's spawn, the
# sleeping enemies); the others but the invincibility's are the "core" (the sprites, the
# collisions).
ENEMIES = {(0x38, 0x8000), (0x38, 0x8082), (0x38, 0x8152), (0x3A, 0x8018),
           (63, 0xF6E6), (63, 0xF732), (0x3A, 0x8CF7), (0x3A, 0x9CBA), (0x3A, 0x8861),
           (0x3B, 0xB929), (0x3B, 0xB93E), (0x38, 0x8CFA)}

# The hook of the option "Smooth scrolling": a component of its own.
SMOOTH_HOOK = (62, 0xC7C6)

# The game's code the hack's code relies on, by group: (8 KiB bank, address, length), checked by
# Zaxnes to be the reference ROM's bytes. Core: the end of the loop hiding the rest of OAM (its
# routine's return: wide_hide_rest returns in its place). Enemies: the end of a list enemy's spawn,
# the spawner's passes done (going right and left).
CHECKS = {
    'core': [(62, 0xC431, 7), (63, 0xFAAB, 2)],
    'enemies': [(63, 0xF324, 8), (0x38, 0x8068, 6), (0x38, 0x8033, 6), (63, 0xF747, 2),
                (0x3A, 0x8D0C, 2)],
    'smooth_scroll': [(63, 0xFF1C, 3)],
}


def place(bank, address):
    """The format's place: a 16 KiB bank, the 8 KiB bank's half of it in the address."""
    return bank // 2, (address & ~0x2000) | ((bank & 1) << 13)


def pack(data, out, europe=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    code, sym = assemble(['PACK'])
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name = 'Mega Man 4 (Europe)' if europe else 'Mega Man 4 (USA)'
    pack = hackpack.Pack(f'{name} widescreen', code[:used], region='pal' if europe else 'ntsc',
                         mappers=(4, 5))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    core = groups['core']
    groups['smooth_scroll'] = pack.component('smooth_scroll').group(
        'smooth_scroll', label='Smooth scrolling (from game RAM)',
        label_fr='Défilement lissé (RAM du jeu)')
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    for bank, address, original, new in hooks(sym):
        if (bank, address) == NMI_HOOK:
            continue
        if (bank, address) == SMOOTH_HOOK:
            groups['smooth_scroll'].hook(*place(bank, address), original, new)
        elif (bank, address) == INVINCIBLE_HOOK:
            # LDA #$02 / SEC: A and the flags as wide_touch leaves them.
            aid.hook(*place(bank, address), original, bytes([0xA9, 0x02, 0x38]))
        else:
            group = groups['enemies' if (bank, address) in ENEMIES else 'core']
            group.hook(*place(bank, address), original, new)
    assert len(aid.hooks) == 1
    assert len(groups['smooth_scroll'].hooks) == 1
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, 32 * 0x4000)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:header + PRG_SIZE + CHR_SIZE])
    crc = zlib.crc32(data)
    name = SOURCES.get(crc)
    assert name or crc == EUROPE_CRC, 'not Mega Man 4 (USA), its Rev 1 or (Europe)'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], crc == EUROPE_CRC)
        return
    assert name, 'Mega Man 4 (Europe): a pack only (--pack)'
    code, sym = assemble()
    assert len(code) == CODE_SIZE
    banks = [bytearray(data[n * BANK_SIZE:(n + 1) * BANK_SIZE]) for n in range(PRG_BANKS)]
    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    for bank, address, original, new in hooks(sym):
        if address in skip:
            continue
        at = address & (BANK_SIZE - 1)
        assert banks[bank][at:at + len(original)] == original, \
            f'bank {bank:02X} ${address:04X}: not the expected bytes'
        banks[bank][at:at + len(new)] = new
    layout = (banks + [bytearray(code[:BANK_SIZE]), bytearray(code[BANK_SIZE:])]
              + [banks[FIXED[0]], banks[FIXED[1]]])
    assert len(layout) == TARGET_BANKS
    target = b''.join(bytes(b) for b in layout) + data[PRG_SIZE:]

    out_header = bytearray(image[:header])
    if header:
        out_header[4] = TARGET_BANKS * BANK_SIZE // 0x4000
    out = os.path.join(ROOT, 'build', name + '.nes')
    open(out, 'wb').write(bytes(out_header) + target)
    print(f'{out}: data CRC {zlib.crc32(target):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        fixed = (TARGET_BANKS - 2) * BANK_SIZE
        moved = [(fixed, fixed + 2 * BANK_SIZE, FIXED[0] * BANK_SIZE)]
        added = (PRG_SIZE, fixed)
        patch = make_bps.make(data, target, moved, [added])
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


def make(source, target, moved=(), fresh=()):
    """`moved`: (target start, target end, source start) of data the build moved; `fresh`:
    (target start, target end) of bytes the build made (the added banks), never read from the
    source even where a byte happens to match."""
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
            if any(start <= at < end for start, end in fresh):
                return False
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
