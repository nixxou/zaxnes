# Mega Man 6 (USA): the widescreen hack

This document describes completely the modification of *Mega Man 6 (USA)* that Zaxnes ships as a
built-in patch, the advanced mode of its widescreen. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces: with them the ROM can be
rebuilt identically.

The background of the margins is not the hack's work: the emulator's Mega Man 6 margin decoder
reads the stage map in PRG-ROM through the pointers the game keeps in RAM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it widens the game on
its own, the simple mode. The hack does the objects: enemies that spawn, live (or, with the option
`margin_freeze`, sleep) and show in the margins, Mega Man's weapons and helpers that fly on into
them, the way the Mega Man 2 to 5 hacks do them, in Mega Man 6's own engine; and, a component of its
own, the camera reported to Zaxnes for the smooth scrolling.

At the screen's edges the decoder redraws the screen's first two columns and its last one: the game
draws the column coming past the right edge on a single nametable's width, over the screen's first
columns, which it hides 8 pixels of (with a fine X, part of column 1 too: a stripe of that column's
colours showed there), and the last column showed the colours of the column being drawn past the
edge. Only rows of a camera on a screen's top are decoded. With the video setting that hides the
overscan, the decoder asks for the screen's top and bottom 8 lines to stay hidden with a vertical
margin too, and the vertical margin is drawn black: the game draws the rows coming in at those edges
a piece at a time while it scrolls to another section, which a television hid. The picture then ends
where it does without a vertical margin.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Mega Man 6 (USA)*, MMC3 (mapper 4), 512 KiB PRG (64 banks of 8 KiB, banks 62 and 63 fixed at `$C000` and `$E000`), CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `988798A8` |
| Target data | CRC-32 `C86715C1` (the BPS build's; `tools/build.py` prints it). With the pack, the hack's version in savestate headers is the pack's CRC-32, which `tools/build.py --pack` prints |
| Changes | PRG grown to 544 KiB (68 banks of 8 KiB): the game's banks 0-63 where they were, the hack's code as banks 64-65 (16 KiB bank 32), the fixed banks copied to banks 66 and 67 (Zaxnes' MMC3 fixes the last two banks, whatever their count); hooks in banks `$38`, `$3A`, 62 and 63 (both copies of the fixed banks) |
| Patch | `megaman6-usa-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header; the fixed banks' copies are SourceCopy, the added banks never read from the source, no game data in the patch |
| Hack pack | `rust/crates/zax-nes/patches/megaman6-usa-widescreen.zxpk`, what Zaxnes ships now (`docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md` 7.1), and from Rockman 6 (Japan) `rockman6-japan-widescreen.zxpk` (`-D JAPAN`: its fixed banks' code 4 bytes later from `$D0D9` to `$FA8A`, `JAPAN_SHIFT`, and the banked hook that calls into it with its own bytes); the pack format 2, written by Zaxnes' shared builder (`hackpack.py`, `tools/build.py <rom> --pack <out.zxpk>`, `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`): NTSC, MMC3 and MMC5. `src/wide.s` is assembled with `-D PACK` for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches only from power-on, the extension unlocked (the code reads no data of its own); its registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's), no window. The pack leaves the game's NMI alone: the extension's settings are made from `wide_frame_start` (`$D1D4`, `$E1DD`), in the frame's logic, and the NMI's hook is the BPS build's only. Each hook is a 16 KiB bank and a CPU address with the game's bytes it replaces, checked and applied by Zaxnes; the PRG-ROM stays 512 KiB. The widescreen is in two groups: "core" (Base: the sprites, their 16-bit x, the second page, the energy bars) and "enemies" (Enemies in the margins, needing it: the test "on the screen", the sleeping enemies, the stage list's spawns, the reserve's slots, the hit test's and the aim's x, the behaviours' distances to Mega Man); the smooth scrolling is a component of its own ("smooth_scroll", the scheduler's wait `$C57D`), with checks of the game's code the hack relies on: the end of the loop hiding the rest of OAM (`$E27A`), the list's walk (`$813A` of bank `$3A`), the bank switch (`$CBC0`), a free slot (`$E590`), the loop emptying the slots (`$D6F3`), an object's sprites (`$E2A9`), and for "Invincible" the damage routine's `RTS` (`$8F95` of bank `$38`). Over the 215 ROMs of the game, 210 take a whole pack (the 5 left are one ROM hack, its sprite code reworked). The BPS above is kept to compare |

The code runs from the widescreen extension's PRG window at `$5800-$7FFF` (10 KiB), which Zaxnes
opens on bank 32, page 0 at power-on for this patch (`boot_window`): the game has no free room for
code that would unlock the extension. The window covers `$6000-$7FFF` (`$5007` bit 4, set by the
hack every frame): the game reads and writes nothing there (no PRG-RAM; checked over its code and
in play). The game only ever selects banks below
64, so the added banks never show at `$8000` or `$A000`.

---

## 2. What the game does, and what changes

The game runs as tasks under a scheduler; it waits for the NMI when none is ready (`$C57D`: `$F2 =
0`, then `LDA $F2 / BEQ` at `$C581`, Zaxnes' idle loop for this patch). The NMI updates the screen
for a frame the game finished (`$C013`); otherwise it is a lag frame. Each frame `$D1D4` starts the
sprites (`$8C`, the next one's offset, at 0), then draws the energy bars (`$CF4A`) and the objects
(`$E1E1`) one after the other, in turns every other frame (the flicker), the rest of OAM hidden at
the end (`$E26D`).

Objects: 23 slots, 23 bytes apart: `$03A0` type (0 free), `$03B7` flags (bit 0 off the screen: not
drawn; bits 6-7 the flips), `$03FC` the stage list's entry an enemy came from (`$FF` none),
`$046F`/`$0486` x screen / pixel, `$04B4`/`$04CB` y. Slot 0 is Mega Man, 1-7 his weapons and the
like, 8-21 the enemies the list spawns (`$E59B`), 22 the list's controllers (type `$80`, put
straight in that slot: what lets the camera on, and the like). Each object runs as a script (`$E434` resumes
them, slot 22 down to 0); a script removes its object when the test `$E485` finds it off the
screen. The game's collisions measure 16-bit distances between objects. The camera is `$57:$56`;
it stops at its screen's edge unless `$71` lets it on (bit 0 right, bit 1 left), which objects of
the stage set as Mega Man goes. The stage list (bank `$3A`) is entries sorted by place, one list for
each way (`$74`/`$78`/`$7C`/`$7E` screen, x, y, type going right; `$76`/`$7A` going left), `$0649`
and `$064A` the next entries right and left of the spawn window.

| Game routine | Original | Hack |
|---|---|---|
| the list's spawns (bank `$3A` `$8120`, the window, then the walk from `$813A`) | entries between camera + 8 and camera + 254 spawn, the walk keeping its place in `$0649` / `$064A` | two walks: the original's, its window and its pointers, for the controllers alone (type `$80`, all in slot 22: the stage counts on one at a time in the window; with a wider one a controller took the slot of the next, which stayed marked spawned, and the camera never went on); then one between camera + 8 - M and camera + 254 + M, within the part of the stage the camera may show (`$71`), for the enemies alone, with pointers of its own (taken from the game's whenever the game sets them); first, whether the camera moved since the last frame (if so, the enemies hidden show) |
| an entry's spawn (bank `$3A` `$81A7`) | | only the kind of the walk under way |
| the part of the stage enemies live in (`wide_part`) | | the screens beside the camera's, as far as a join of two screens that are not side by side, whatever `$71` (`wide_reach`, worked out before the walks when the camera's screen, whether it straddles the next, or the stage's list changes (`WV_RKEY $5258`-`$525A`: worked out every frame, its walk of the list cost a frame late in two), as Zaxnes' decoder does for the margins: the stage list's controllers, their actions without a screen of their own scrolling up or down from their screen, doors to a screen of their own, or doors that load the stage's other tiles (`$73` with bit 7); bank `$39` at `$8000` and the list's bank `$3A` at `$A000` through the game's `$CBC0`, its banks put back as its NMI does) |
| a list object's spawn (bank `$3A` `$81EA`) | | an enemy lives in a margin at once (the default); with `margin_freeze` it sleeps when its place is off the original screen (a controller always does). One spawned while the camera stands (the stage's start, while the game is still copying the enemies' tiles to CHR-RAM: they showed as a jumble) is not drawn in a margin until the camera moves or it reaches the original screen |
| object loop (`$E43A`, `LDA $03A0,X / BEQ` next) | resumes every object's script | a free slot: no sleep left in it (an object made there later is awake); an object asleep is skipped while off the original screen (past the margins it is removed), but an enemy runs its script's first frame, which sets up how it looks, then goes to the **reserve** (with `margin_reserve`; without, it waits asleep in its slot); on the original screen it wakes for good |
| the reserve (`margin_reserve`, on by default; after the list's spawns, before the objects run; drawn before the rest of OAM is hidden) | | enemies asleep in the margins, out of the game's 14 enemy slots: 8 entries of the 29 object tables (`$03A0`-`$0624`, 23 bytes apart, every one per slot); an entry reaching the original screen takes a free slot again and wakes (it waits at the edge while none is), one past the margins is dropped; each is drawn as the drawer draws an object, in a free slot or in slot 21 borrowed (the 11 tables the drawer reads set aside meanwhile), its animation stepping on. Asleep with `margin_freeze`; with the enemies awake, an entry is asleep only while it is in the reserve: it goes there when a spawn finds the 14 slots taken (the awake list enemy of a margin farthest from the screen's middle), and back to a slot when it reaches the original screen or when 3 enemy slots are free |
| an entry's free slot (bank `$3A` `$81C4`, `JSR $E590`) | none while a slot holds the entry | none while the reserve holds it either; awake with the reserve, when none is free, the farthest margin enemy goes to the reserve and its slot is the entry's |
| the game empties its slots (`$D6F1`, a scroll to another screen; hooked at the end of its loop, `$D6FD`) | | the reserve emptied too (also whenever the game sets its list pointers) |
| "on the screen" (`$E485`) | y on the screen, x - camera within `[4, 256)` | the same for Mega Man (slot 0) and the controller (22); an enemy also within `[LO, HI)`, Mega Man's weapons and helpers (slots 1-7) too unless `megaman_attacks_4_3` |
| an object's place (`$E24B`, in the drawer) | not drawn when flagged off the screen (`$03B7` bit 0), its y off the screen or its x - camera (low byte) below 4 | the same on the original screen; an object of slots 1-21 off it is drawn within `[LO, HI)` of its margin, unless flagged; an enemy also unless hidden (spawned while the camera stood) or on a screen whose enemies' tiles are not in CHR-RAM (`$0680`, `$FF` while loading): asleep, the screen of the tiles or the next one only (the original spawns no enemy elsewhere, and those of a further screen showed as a jumble); awake, not past the next one. An enemy asleep with `margin_freeze_tint`: its sprites' flags bit 0 (`$5101 + 4n`, `$5401 + 4n`), drawn grey |
| the hit test (`$F726`, its x at `$F761`: `LDA $01 / SBC $05 / BMI / BNE`): a weapon's against the enemies (`$ECC4`), Mega Man's against the enemies, items and the platforms he stands on | the 16-bit difference of the x, but its low byte alone when negative | the high byte tested too: `$FF` the game's, below it no hit (two objects 257 to 511 pixels apart, which only the margins hold, touched: a platform in the right margin under Mega Man, a weapon hitting a far enemy); with both on the original screen always the game's |
| the aim (`$F8AE`, its x at `$F8E4`) | the direction from an object to Mega Man on the low byte of their distance across | 255 past 255 either way; the game's under it |
| Mega Man's distance in some behaviours (banks `$29` `$913F`, `$9A7F`, `$30` `$9353`: a speed toward him; `$39` `$9687`: how near on his right; `$3B` `$999B`: on which side) | 8-bit differences of the x low bytes | the game's when both are on the original screen; otherwise in 16 bits (the speed at most `$7F`, the nearness `$FF` past 255, the side its 16-bit sign) |
| the scheduler's wait (`$C57D`, `LDA #0 / STA $F2`; component `smooth_scroll`) | | the camera `$57:$56` reported at `$37F0`-`$37F3` of the zone (status `$03` last) while Mega Man is in play (slot 0's script in bank `$38`); when the camera moved as far as he did, its fraction is his (`$049D`); then the replaced instructions |
| an object's sprites (`$E315`, the jump to one of the four loops: none, horizontal, vertical, both flips) | x = 8-bit screen x + or - the offset, the sprite hidden when it overflows; the loop stops when OAM is full | the same four loops for each page (eight), 16-bit x, shown within `[-M, 256 + M)`, its high byte to `$5100 + 4 n` (or `$5400 + 4 n`); the loops go on to the extension's second page (`$5300`) when the first is full, and stop when both are |
| the frame's sprites (`$D1D4`, `$E1DD`: `$8C = 0`) | | also the first page in use and its high bytes back to 0 (the energy bars' writer writes none); X kept, as by the code replaced (the vertical scroll's loop, `$D7CA`, counts with it through `$D701`: changed, it ran 256 frames instead of 120 and the scroll down went on and on) |
| bars and objects in turns (`$D1D8`) | the energy bars before the objects one frame, after them the next | the bars always first (nothing is left over to flicker) |
| the rest of OAM hidden (`$E26D`) | from `$8C` to the end | on the page in use, and the second page whole while the first is |
| Mega Man's damage (bank `$38` `$8F72`) | none while `$A2` or `$96` is set | nor with the option "Invincible" (in the pack, a component of its own: `JMP $8F95` while the option is on) |

`LO = max(-M, part start - camera)`, `HI = min(256 + M, part end - camera)`; M is the margin; the
part is the camera's screen, extended to the stage's start or end where `$71` lets the camera go on
(the screen it reaches and the next one on the right). M is `MOBJ` for the enemies (0 with
`margin_enemies` off: they spawn, live and go at the original edges, the background of the margins
staying), `MWEAP` for Mega Man's weapons and helpers (slots 1-7: Rush, Beat and the like; 0 with
`megaman_attacks_4_3` or the enemies off), 0 for Mega Man. With M = 0 every routine does what the code it replaces does (the sprite loops
draw an h-flipped object near the left edge partly instead of not at all only off the original
screen).

Margin: `M = min($5002, 248)` (248: the widest the extension's 8-bit registers carry; sprites show
that far with `$5007` bit 1).

CPU time: 64 lines of overclock (`$5006`) pay for the hack's work and the enemies of the margins;
255 with the option "No slowdown" (on by default). Measured on Plant Man's stage (500 frames,
holding right and jumping, counted with a temporary trace of the NMI's updates): the game with the
hooks' sprite routines left out runs late 19 frames; the hack at a margin of 0 without overclock
75; at a 128-pixel margin without overclock 148, with 64 lines 62, with 255 none. The reserve,
measured on the first stage of a movie from its start (600 frames at a 128-pixel
margin, the game's own count of the frames it finished, `$F3`): with 64 lines 64 frames late
against 54 without it, with 255 none.

## 3. The extension

Set every frame the NMI updates the screen (`$C01F`, `LDA $FB / STA $A000` becomes `JSR wide_nmi /
NOP` x 2, which writes `$5003 = M`, `$5004 = $5005 = 0` (the nametable columns are hidden: the
decoder draws the background), `$5007 = $1E` (sprites free of those extents, second sprite page,
high bytes kept from one page to the next: every sprite the hack places gets one, those of the
energy bars keep the 0 of the frame's start; the window on to `$7FFF`), `$5006 = 64` (255 with "No slowdown"), then does the
replaced instructions).

Variables (extension RAM): `WV_M $5200`, the live range `WV_LO $5201`/`$5202` and `WV_HI
$5203`/`$5204` (signed 16-bit), the object's screen x `WV_S $5205`/`$5206`, scratch `WV_T0 $5207`,
`WV_T1 $5208`, `WV_PAGE $5209` (bit 7: the second page is in use), `WV_FULL $520A` (both pages
full), the part of the stage `WV_FIRST $520B` and `WV_END $520C` (screens), the sprites' x base
`WV_X $520D`/`$520E`, `WV_YH $520F`, `WV_DORMANT $5220 + slot` (the list entry of an enemy asleep,
`$FF` awake: a slot another object took since is awake), `WV_STARTED $5240 + slot`, `WV_HIDDEN
$5260 + slot`, the camera of the last spawns `WV_CAM $5210`/`$5211`, `WV_MOVED $5212`, the walk
under way `WV_PASS $5213`, the game's list pointers as its walk left them `WV_O $5214`/`$5215`, the
enemies' walk's own `WV_E $5216`/`$5217`, `WV_RES $5218`, `WV_BORROW $5219`, where the camera stops past `$71` the first and last screens of that part `WV_LSTOP $521A` and `WV_RSTOP $521B`, the two joins `wide_reach` tests and whether they are apart `WV_JL $5238`, `WV_JR $5239`, `WV_AL $523A`, `WV_AR $523B`, the controller at hand `WV_OWN $523C`, `WV_FWD $523D`, `WV_AT $523E`, `WV_ENTRY $523F`, `WV_TILES $5257`, the game's banks while they are worked out `WV_BANKS $521C`/`$521D`; the reserve:
`RES_USED $5280 + e`, `RES_ENTRY $5288 + e`, `RES_HIDDEN $5290 + e`, its object tables at `$5500 +
8 f + e`, the borrowed slot's at `$5600 + f`; the options' settings `WV_MOBJ $5298`, `WV_MWEAP
$5299`, `WV_MR $529A` (the margin at hand), `WV_FREEZE_ON $529B`, `WV_TINT_ON $529C`, `WV_TINT
$529D`, `WV_RESERVE_ON $529E`; the smooth scrolling's `WV_CAM_PREV $529F`, `WV_PX_PREV $52A0`;
`wide_make_room`'s `WV_BESTL`/`WV_BESTH`/`WV_BESTX $52A1`-`$52A3`, `WV_SAVE_Y $52A4`, the distances
`WV_DL`/`WV_DH $52A5`/`$52A6`, `WV_FREE $52A7`; the report `REPORT $57F0`-`$57F3`. (In the pack,
`$3xxx` for every `$5xxx`.)

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Banks 62 and
63 are the fixed ones (`$C000`, `$E000`), written into both their copies (62 and 66, 63 and 67);
banks `$38` and `$3A` run at `$8000`.

| Address | Replaces | With |
|---|---|---|
| `$C01F` | `LDA $FB / STA $A000` | `JSR wide_nmi` |
| `$D1D4`, `$E1DD` | `LDA #$00 / STA $8C` | `JSR wide_frame_start` |
| `$D1D8` | `LDA $F3 / AND #$01 / BEQ $D1EC` | `JMP $D1EC` |
| `$E24B` | `LDA $03B7,X / AND #$01 / BNE / LDA $04B4,X / BNE / LDA $0486,X / SEC / SBC $F7 / CMP #$04 / BCC / STA $00` | `JSR wide_place / BCS $E269` |
| `$E315` | `LDX $8C / LDY #0 / JMP ($0008)` | `JMP wide_sprites` |
| `$E26D` | `LDX $8C / LDA #$F0` (head of the loop hiding the rest of OAM) | `JMP wide_hide_rest` |
| `$E485` | `LDA $04CB,X` (head of the test "on the screen") | `JMP wide_on_screen` |
| `$E43A` | `LDA $03A0,X` | `JSR wide_think` |
| bank `$3A` `$8120` | `$03:$02 = camera + 254`, `$01:$00 = camera + 8` (26 bytes) | `JMP wide_spawns` |
| bank `$3A` `$81A7` | `TYA / AND #$07 / TAX` | `JSR wide_spawn_filter` |
| bank `$3A` `$81C4` | `JSR $E590` | `JSR wide_free_slot` |
| `$D6FD` | `DEX / BNE $D6F3 / RTS` (the end of the loop emptying the slots; its branch comes back to `$D6F3`, so not its head) | `JMP wide_slots_cleared` |
| bank `$3A` `$81EA` | `LDA #$00 / STA $04B4,X` | `JSR wide_spawned` |
| `$F761` | `LDA $01 / SBC $05 / BMI / BNE $F7A4` (the hit test's x) | `JSR wide_hit_dx / BNE $F7A4` |
| `$F8E4` | `LDA $09 / SBC $0C / LDA $01` (the aim's x) | `JSR wide_aim_dx` |
| banks `$29` `$913F`, `$9A7F`, `$30` `$9353` | `SEC / LDA $0486 / SBC $0486,X / BPL / EOR #$FF / ADC #1` | `JSR wide_mm_adx` |
| bank `$39` `$9687` | `LDA $0486,X / SEC / SBC $0486` (then `CMP #$30`) | `JSR wide_e_near` |
| bank `$3B` `$999B` | `LDA $0486,X / SEC / SBC $0486` (then `BPL`) | `JSR wide_e_side` |
| `$C57D` (component `smooth_scroll`) | `LDA #$00 / STA $F2` (the scheduler's wait) | `JSR wide_smooth` |
| bank `$38` `$8F72` | `LDA $A2 / BNE $8F95 / LDA $96 / BNE $8F95` | `JSR wide_hurt / BNE $8F95` |

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes bits 0-7 at `$500A` and 8-15 at `$501D` every frame, the hack reads them there
(`WIDE_OPTIONS`, `WIDE_OPTIONS_HI`). With the pack, "Invincible" and the smooth scrolling are
components Zaxnes applies itself, with or without the advanced mode.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, `MOBJ = 0`: the enemies spawn, live and go at the original edges (the background of the margins stays); a hack before 2026-12-23 had them always |
| 1 | `invincible` | Invincible | off | a testing aid: Mega Man loses no health (the knockback stays; pits and spikes still kill) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own (with or without the widescreen): the camera reported at the scheduler's wait (`$C57D`, section 2) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | on: an enemy that spawns in a margin sleeps until it reaches the original screen (the hack's behaviour before 2026-12-23) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | with `margin_freeze`: the asleep enemies' sprites flagged (bit 0 at `$5101 + 4n`, `$5401 + 4n`), Zaxnes draws them grey |
| 7 | `megaman_attacks_4_3` | Mega Man's attacks limited to 4:3 / Attaques de Mega Man limitées au 4:3 | **off** (the common default) | off: his weapons and helpers (slots 1-7) live within the margins and hit the enemies there (Mega Man's touch never: he stays on the original screen); on, the original limits |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | (`$501D` bit 1) the reserve (section 2): off, an enemy asleep stays in its game slot, and awake none is set aside when the slots are full (a spawn then fails, as in the game) |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `MEGAMAN6_OPTIONS`); the
ROM does not depend on them being set (all 0 is the hack without enemies in the margins, 64 lines).

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Mega Man 6 (USA).nes" build/mm6wide.bps
python -I tools/build.py "Mega Man 6 (USA).nes" --pack build/megaman6-usa-widescreen.zxpk
```

assembles `src/wide.s` for `$5800` (one 16 KiB bank, the code within its first 10 KiB, `-g`, labels
from `ld65 -Ln`), lays the PRG out in 68 banks of 8 KiB, writes the hooks, `build/mm6wide.nes` and
the BPS patch (`tools/make_bps.py`: the fixed banks' copies are SourceCopy from the player's ROM,
the added banks and the hooks TargetRead). `WIDE_SKIP=<hex addresses>` leaves hooks out, for
testing. With `--pack` it writes the hack pack instead (Zaxnes' `tools/hackpack.py`, which refuses
two hooks on the same bytes): the code up to `wide_end` rounded up to 256 bytes, the
"invincible" component (bank `$38` `$8F72`), the "smooth_scroll" component (`$C57D`), and every
other hook as the "widescreen" component, in two groups ("core", "enemies"); every hook's original
bytes are checked against the ROM it is built from (USA and Japan).

## 7. Limits

* No sprite in the vertical margins: the extension carries a high byte for x only.
* With `margin_freeze`, an enemy asleep in a margin hangs where its entry puts it, in the pose of
  its first frame, until the original screen reaches it.
* An enemy in the reserve is drawn but neither runs nor touches anything (a weapon passes through
  it); awake, the reserve takes only list enemies (`$03FC` set), and one an enemy made itself (a
  shot, a part) that refers to its maker's slot follows whatever takes that slot.
* Behaviours that measure distances on 8-bit screen x other than those hooked (section 4) still
  do: a few objects that remove themselves within 8 pixels of the screen's edges (bank `$3B`
  `$962B`) go at the original edges; a helper's arrival test (bank `$38` `$9F26`) and two boss
  behaviours (bank `$39` `$81BF`, bank `$3B` `$991B`, in rooms without margins) are the game's.
* Weapons flying on into the margins live longer: the buster's shots are in use longer, so Mega
  Man may fire a little less often while they are out.
* The reserve holds 8 enemies; past that, an enemy asleep stays in a game slot, as before it.
* An enemy spawned in a margin at the stage's start shows only once the camera moves.
* An enemy asleep two screens or more ahead of the screen whose enemies' tiles are loaded (`$0680`)
  is not drawn until the camera reaches the screen before it.
* The part of the stage enemies live in follows the joins the stage's controllers give (as
  Zaxnes' decoder's margins): a controller of another kind of settings (a boss's) says nothing.
* The enemies awake in the margins (the default) cost CPU time: on 4000 frames of play (holding
  right, shooting and jumping, the frames the game's count `$F3` did not advance), the first stage
  misses 1182 frames at 64 lines of overclock (the original 189 there without any, its camera not as far: 280 and 275 on two other stages), 194 with the
  enemies asleep; with "No slowdown" 11 and 8. Other stages: 111 / 754 / 511 at 64 lines, 0 / 0 /
  6 with "No slowdown".
* The hack's sprite loops cost time: without overclock the game runs late more often than the
  original; "No slowdown" (on by default) leaves no lag frame.

---

## Appendices

### A. `src/wide.s`

```asm
; Mega Man 6 (USA): the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added to the game (PRG bank 32 of 34 in 16 KiB units: the game's
; 8 KiB banks 0-63 stay where they were and its two fixed banks are copied to banks 66 and 67, the
; ones MMC3 fixes at $C000 and $E000); the widescreen extension's PRG window shows its first 10 KiB
; at $5800-$7FFF, Zaxnes opening it at power-on (the patch's boot window: bank 32, page 0), the
; hack keeping it over $6000-$7FFF ($5007 bit 4): the game reads and writes nothing there. The game
; reaches the code through hooks in its own (tools/build.py). The background of the margins is
; Zaxnes' margin decoder's work; the hack does the objects, the way the Mega Man 3 to 5 hacks do
; them, in Mega Man 6's own engine (objects run as scripts, each removing itself through the test
; "on the screen" at $E485):
;
;  * an enemy of the stage's list (object slots 8-21) spawns when it comes within the margin of
;    the screen, and lives and shows until it leaves it, all within the part of the stage the
;    camera may scroll over ($71);
;  * the list's controllers (type $80, always slot 22: what lets the camera on, down a shaft...)
;    spawn there too and sleep until the original screen reaches them, then live as the original
;    does: off the original screen, they remove themselves;
;  * one that spawns in a margin lives there at once; with the option margin_freeze it sleeps
;    there instead: its script runs its first frame (which sets up how it looks), then not again
;    until it comes onto the original screen, drawn in grey with margin_freeze_tint; awake, it
;    stays awake; one that spawns while the camera stands (the stage's start: its tiles are still
;    on their way to CHR-RAM) is not drawn in a margin until the camera moves, nor one on a screen
;    whose enemies' tiles the game has not loaded yet (it loads those of the camera's screen and
;    the next one);
;  * the reserve (option margin_reserve): an enemy asleep in a margin, once set up, waits there,
;    out of the game's slots (the hack draws it), and takes a free slot again when it reaches the
;    original screen; awake, the enemy of a margin farthest from the screen goes to sleep there
;    when a spawn finds every slot taken, and comes back when slots are to spare;
;  * with the option margin_enemies off, the enemies spawn, live and go at the original edges;
;  * every object's sprites get the high byte of their 16-bit x, and the sprites that no longer
;    fit in the console's 64 go on to the extension's second page instead of being dropped;
;  * the game's collisions measure 16-bit distances (their hit test's negative x in 16 bits too,
;    and some behaviours' distance to Mega Man): an enemy in a margin only touches what is near it;
;  * Mega Man keeps the original limits; his weapons and helpers (slots 1-7) live within the
;    margins and hit the enemies there, unless the option megaman_attacks_4_3 keeps them to the
;    original screen;
;  * the camera is reported to Zaxnes at the scheduler's wait (the component smooth_scroll).
;
; With a margin of 0 every routine does exactly what the code it replaces does.
;
; In a Zaxnes hack pack (-D PACK) the code is assembled for $2000 instead: the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, and the code reads no data of its own. Its registers and RAM are
; at $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5: $5000-$5FFF stays
; the cartridge's). The game's NMI is left alone: the settings are made from wide_frame_start, in
; the frame's logic (a hook in the NMI pushed the game's writes of the vblank later, as in Mega
; Man 2's vertical transitions). Rockman 6 (Japan) (-D JAPAN) has the USA's code with its fixed
; banks' code 4 bytes later from $D0D9 to $FA8A.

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
                                ; bit 3 high bytes kept, bit 4 the window on to $7FFF
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high, +3
                                ; its fraction; the status $03 last)
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, for the next OAM DMA
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n

OPT_ENEMIES     = $01           ; enemies in the margins (off: they spawn and go at the original edges)
OPT_INVINCIBLE  = $02           ; a testing aid: Mega Man takes no damage
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported to Zaxnes (the component smooth_scroll)
OPT_FREEZE      = $20           ; an enemy that spawns in a margin asleep until the original screen
OPT_TINT        = $40           ; the asleep enemies drawn grey (with OPT_FREEZE)
OPT_ATTACKS_4_3 = $80           ; Mega Man's weapons kept to the original screen
OPT_HI_RESERVE  = $02           ; ($501D) the reserve: enemies asleep out of the game's slots

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255
FIRST_ENEMY     = $08           ; the slots the stage's list spawns into: 8-21
CONTROLLER      = $16           ; the slot of the list's type $80 entries (the stage's controllers)

; Variables in the extension's RAM (EXT + $200 to EXT + $7FF).
WV_M            = EXT + $200    ; margin of this frame
WV_LOL          = EXT + $201    ; screen x range objects may live in: [LO, HI), signed 16-bit
WV_LOH          = EXT + $202
WV_HIL          = EXT + $203
WV_HIH          = EXT + $204
WV_SL           = EXT + $205    ; screen x of the object at hand, signed 16-bit
WV_SH           = EXT + $206
WV_T0           = EXT + $207    ; scratch
WV_T1           = EXT + $208
WV_PAGE         = EXT + $209    ; bit 7: the sprites being placed go to the second page
WV_FULL         = EXT + $20A    ; non-zero once both pages are full
WV_FIRST        = EXT + $20B    ; the first screen of the part of the stage the camera may show
WV_END          = EXT + $20C    ; the screen past its last
WV_XL           = EXT + $20D    ; the sprites' x base, signed 16-bit
WV_XH           = EXT + $20E
WV_YH           = EXT + $20F    ; the high byte of the sprite's y
WV_DORMANT      = EXT + $220    ; + slot: the list entry ($03FC + slot) of an enemy asleep, $FF awake
WV_STARTED      = EXT + $240    ; + slot: non-zero once an enemy asleep has run its script's first frame
WV_HIDDEN       = EXT + $260    ; + slot: non-zero while an enemy asleep is not drawn (see wide_spawned)
WV_CAML         = EXT + $210    ; the camera of the last spawn window, to tell whether it moved
WV_CAMH         = EXT + $211
WV_MOVED        = EXT + $212    ; non-zero when the camera moved since the last spawn window
WV_PASS         = EXT + $213    ; the walk of the stage list under way: $80 controllers, 0 enemies
WV_O49          = EXT + $214    ; the game's list pointers as its walk left them
WV_O4A          = EXT + $215
WV_E49          = EXT + $216    ; the enemies' walk's list pointers
WV_E4A          = EXT + $217
WV_RES          = EXT + $218    ; the reserve entry at hand
WV_BORROW       = EXT + $219    ; non-zero while slot BORROWED holds a reserve entry being drawn
WV_LSTOP        = EXT + $21A    ; the first screen beside the camera's that enemies live in
WV_RSTOP        = EXT + $21B    ; and the last (see wide_reach)
WV_JL           = EXT + $238    ; the joins wide_reach tests: before the camera's screen ($FF: none)
WV_JR           = EXT + $239    ; and after the last it shows
WV_AL           = EXT + $23A    ; non-zero when that join's screens are not side by side
WV_AR           = EXT + $23B
WV_OWN          = EXT + $23C    ; the controller at hand: its screen, whether it scrolls to the
WV_FWD          = EXT + $23D    ; next one, where its settings are read, its entry in the list
WV_AT           = EXT + $23E
WV_ENTRY        = EXT + $23F
WV_TILES        = EXT + $257    ; non-zero when the action at hand loads the stage's other tiles
WV_RKEY         = EXT + $258    ; what wide_reach last worked out for: camera screen * 2 + whether
                                ; it straddles the next, the stage list's pointer (3 bytes)
WV_BANKS        = EXT + $21C    ; the game's banks at $8000 and $A000 ($4A, $4B) while wide_reach reads
RES_COUNT       = 8             ; the reserve: enemies asleep in the margins, out of the game's slots
RES_USED        = EXT + $280    ; + entry: non-zero when in use
RES_ENTRY       = EXT + $288    ; + entry: its stage list entry
RES_HIDDEN      = EXT + $290    ; + entry: its WV_HIDDEN
RES_DATA        = EXT + $500    ; object table f of entry e at RES_DATA + RES_COUNT f + e
SAVE_DATA       = EXT + $600    ; + f: the borrowed slot's object tables while it draws an entry
OBJ_TABLES      = 29            ; the object tables, 23 bytes apart from $03A0 (slots 0-22)
BORROWED        = $15           ; the slot borrowed to draw the reserve when none is free
WV_MOBJ         = EXT + $298    ; margin the enemies spawn and live in: WV_M, or 0 (option off)
WV_MWEAP        = EXT + $299    ; margin Mega Man's weapons live in (0: kept to 4:3)
WV_MR           = EXT + $29A    ; the margin of the object at hand (wide_inside_mr)
WV_FREEZE_ON    = EXT + $29B    ; non-zero: enemies that spawn in a margin sleep (option)
WV_TINT_ON      = EXT + $29C    ; non-zero: the asleep enemies in grey (option, with the freeze)
WV_TINT         = EXT + $29D    ; the flags of the sprites of the object being drawn
WV_RESERVE_ON   = EXT + $29E    ; non-zero: the reserve is used (option)
WV_CAM_PREV     = EXT + $29F    ; the smooth scrolling: the camera x and Mega Man's last frame
WV_PX_PREV      = EXT + $2A0
WV_BESTL        = EXT + $2A1    ; wide_make_room: the farthest enemy's distance, its slot
WV_BESTH        = EXT + $2A2
WV_BESTX        = EXT + $2A3
WV_SAVE_Y       = EXT + $2A4    ; Y kept
WV_DL           = EXT + $2A5    ; a distance across, 16-bit
WV_DH           = EXT + $2A6
WV_FREE         = EXT + $2A7    ; free enemy slots counted
SPARE_SLOTS     = 3             ; awake: a reserve entry comes back to the game's slots in a margin
                                ; when at least this many enemy slots are free

; The game.
OAM             = $0200
CAM_LO          = $56           ; the camera's x: pixel and screen
LIST_RIGHT      = $0649         ; the stage list's next entries right and left of the spawn window
LIST_LEFT       = $064A
LIST_TYPE       = $7E           ; pointer to the stage list's entry types
LIST_SCREENS    = $74           ; pointers to the stage list's screens, x and y (the controllers'
LIST_XS         = $78           ; settings), in bank $3A at $8000
LIST_YS         = $7C
CONTROLLER_BANK = $39           ; the controllers' script and settings ($824D, $82EB / $836B)
SETTINGS_LO     = $82EB         ; + setting (the entry's y): the controller's settings, low and high
SETTINGS_HI     = $836B
BANK_8000       = $4A           ; the game's banks at $8000 and $A000 and its bank register, as it
BANK_A000       = $4B           ; keeps them (its NMI puts them back)
BANK_SELECT     = $4C
MMC3_SELECT     = $8000
MMC3_BANK       = $8001
LIST_WALK       = $813A         ; bank $3A: the walk of the list, through the window $00-$03, to an RTS
SET_BANK        = $CBC0         ; the 8 KiB banks Y at $8000 and Y + 1 at $A000
.ifdef JAPAN
SLOTS_CLEAR_LOOP = $D6F7
FREE_SLOT       = $E594
FIND_FREE       = $E59F
DRAW_SPRITES    = $E2AD
.else
SLOTS_CLEAR_LOOP = $D6F3        ; the game's loop emptying slots 21 to 1
FREE_SLOT       = $E590         ; a free enemy slot for list entry Y in X, carry clear; set: none
FIND_FREE       = $E59B         ; a free enemy slot in X, carry clear; set: none (X only)
DRAW_SPRITES    = $E2A9         ; an object's sprites, X the slot, $00 its screen x
.endif
OBJ_ANIM_BANK   = $0458         ; + slot: its animation's bank
OBJ_ANIM_END    = $04F9         ; + slot: its animation's length (steps of 2)
OBJ_ANIM_STEP   = $0510         ; + slot: its animation's step
OBJ_ANIM_LO     = $053E         ; + slot: its animation's data, low and high
OBJ_ANIM_HI     = $0527
OBJ_ANIM_TIME   = $0555         ; + slot: frames left of its animation's step
CHR_SCREEN      = $0680         ; the screen whose enemies' tiles the game loaded to CHR-RAM ($FF: loading)
CAM_HI          = $57
SCROLL          = $71           ; bit 0: the camera may go on right of its screen, bit 1 left
OBJ_TYPE        = $03A0         ; + slot: 0 free
OBJ_FLAGS       = $03B7         ; + slot: bit 0 off the screen (not drawn), bits 6-7 flips
OBJ_ENTRY       = $03FC         ; + slot: the stage list's entry an enemy came from ($FF none)
OBJ_HEALTH      = $03E5
OBJ_XH          = $046F         ; + slot: x, screen and pixel
OBJ_X           = $0486
OBJ_X_FRAC      = $049D         ; + slot: x fraction
OBJ_BANK        = $0441         ; + slot: its script's bank
MEGAMAN_BANK    = $38           ; Mega Man's script's bank: in play
OBJ_YH          = $04B4         ; + slot: y, screen and pixel
OBJ_Y           = $04CB
OAM_NEXT        = $8C           ; where the next sprite goes in OAM
FRAME_DONE      = $F2           ; 0: the frame's work done (the scheduler's wait)
FLIPS           = $8D           ; the object's attributes: bit 6 horizontal flip, bit 7 vertical

; The game's routines.
.ifdef JAPAN
HIDE_REST_DONE  = $E27E
.else
HIDE_REST_DONE  = $E27A         ; after the loop hiding the rest of OAM
.endif
HURT_SKIP       = $8F95         ; bank $38: the damage routine's RTS

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $5800
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($C01F, in place of LDA $FB / STA $A000, the update of a frame the game finished; the BPS
; build only): the extension's settings for the next frame.
.ifndef PACK
wide_nmi:
    JSR     wide_settings
    LDA     $FB
    STA     $A000
    RTS
.endif

; The extension's settings: the margin, the extents, the layout and the overclock, and the
; options the hack reads (A only).
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    LDA     WIDE_OPTIONS            ; the enemies' margin: M, or 0 with the option off
    AND     #OPT_ENEMIES
    BEQ     @enemies
    LDA     WV_M
@enemies:
    STA     WV_MOBJ
    BEQ     @weapons                    ; Mega Man's weapons in the margins, unless kept to 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BNE     @kept
    LDA     WV_MOBJ
    BNE     @weapons
@kept:
    LDA     #$00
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
    LDA     WIDE_OPTIONS_HI             ; the reserve
    AND     #OPT_HI_RESERVE
    STA     WV_RESERVE_ON
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
.ifdef PACK
    LDA     #$0E                        ; sprites free of the extents, second sprite page, high
                                        ; bytes kept (every sprite placed gets one)
.else
    LDA     #$1E                        ; the same, and the window on to $7FFF (the hack's code;
                                        ; the game has no PRG-RAM)
.endif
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
    LDA     OBJ_XH,x
    SBC     CAM_HI
    STA     WV_SH
    RTS

; The part of the stage enemies live in, in screens: [WV_FIRST, WV_END), the screens side by side
; with the camera's that wide_reach found (whatever $71, which says where the camera may go now).
wide_part:
    LDA     WV_LSTOP
    STA     WV_FIRST
    LDA     WV_RSTOP
    CLC
    ADC     #$01
    STA     WV_END
    RTS

; The margin object X lives in, in A and WV_MR (Z set when 0): WV_MOBJ for the enemies (and the
; controller), WV_MWEAP for Mega Man's weapons and helpers (slots 1-7), 0 for Mega Man.
wide_margin_x:
    LDA     WV_MOBJ
    CPX     #FIRST_ENEMY
    BCS     @set
    LDA     WV_MWEAP
    CPX     #$01
    BCS     @set
    LDA     #$00
@set:
    STA     WV_MR
    CMP     #$00
    RTS

; Whether object X lives: carry clear when its screen x (WV_S, set) is within
;   [max(-MR, part start - camera), min(256 + MR, part end - camera)),
; MR its margin (wide_margin_x; wide_inside_mr: WV_MR set by the caller).
wide_inside:
    JSR     wide_margin_x
wide_inside_mr:
    JSR     wide_part
    SEC                                 ; LO = part start - camera
    LDA     #$00
    SBC     CAM_LO
    STA     WV_LOL
    LDA     WV_FIRST
    SBC     CAM_HI
    STA     WV_LOH
    CLC                                 ; LO + M < 0: LO = -M
    LDA     WV_LOL
    ADC     WV_MR
    LDA     WV_LOH
    ADC     #$00
    BPL     @hi
    SEC
    LDA     #$00
    SBC     WV_MR
    STA     WV_LOL
    LDA     #$00
    SBC     #$00
    STA     WV_LOH
@hi:
    SEC                                 ; HI = part end - camera
    LDA     #$00
    SBC     CAM_LO
    STA     WV_HIL
    LDA     WV_END
    SBC     CAM_HI
    STA     WV_HIH
    SEC                                 ; HI - 256 > M: HI = 256 + M
    LDA     WV_HIL
    SBC     WV_MR
    LDA     WV_HIH
    SBC     #$01
    BMI     @test
    BNE     @cap
    LDA     WV_HIL
    CMP     WV_MR
    BCC     @test
    BEQ     @test
@cap:
    LDA     WV_MR
    STA     WV_HIL
    LDA     #$01
    STA     WV_HIH
@test:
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
; Whether object X is on the screen ($E485, the whole routine; the scripts remove an object it
; finds off): carry clear when it is. The original: its y within the screen, its x - camera within
; [4, 256). An enemy: also its x within the margins (not a controller: slot 22), and Mega Man's
; weapons and helpers (slots 1-7) within theirs (wide_margin_x; 0: the original's test).
wide_on_screen:
    LDA     OBJ_Y,x
    CMP     #$F8
    BCS     @off
    LDA     OBJ_YH,x
    BNE     @off
    JSR     wide_screen_x
    LDA     WV_SH
    BNE     @margin
    LDA     WV_SL
    CMP     #$04
    BCS     @on
@margin:
    CPX     #CONTROLLER
    BCS     @off
    JSR     wide_margin_x
    BEQ     @off
    JMP     wide_inside_mr
@on:
    CLC
    RTS
@off:
    SEC
    RTS

; An object's place on the screen ($E24B, in place of the tests of the drawer and $00 = x -
; camera; then BCS: not drawn): carry clear when it is drawn, $00 the low byte of its screen x.
; The original: not flagged off the screen ($03B7 bit 0), y on the screen, x - camera (low byte)
; at least 4. An object whose x is off the original screen, within its margin (wide_margin_x):
; within it, unless flagged (an object the game never draws) or, an enemy, hidden (spawned while
; the camera stood), or on a screen whose tiles are not loaded: asleep, the screen of the tiles
; ($0680) or the next one, awake, not past the next one. Also the tint of its sprites (WV_TINT):
; an enemy asleep, with the option.
wide_place:
    LDA     #$00
    STA     WV_TINT
    CPX     #FIRST_ENEMY
    BCC     @tinted
    CPX     #CONTROLLER
    BCS     @tinted
    LDA     WV_TINT_ON
    BEQ     @tinted
    LDA     WV_DORMANT,x
    CMP     #$FF
    BEQ     @tinted
    INC     WV_TINT
@tinted:
    JSR     wide_screen_x
    LDA     WV_SL
    STA     $00
    LDA     WV_SH
    BEQ     @original
    CPX     #CONTROLLER
    BCS     @original
    JSR     wide_margin_x
    BEQ     @original
    LDA     OBJ_YH,x
    BNE     @hidden
    LDA     OBJ_FLAGS,x                 ; an object the game does not draw (the game never sets
    AND     #$01                        ; it for one off the screen: those it removes)
    BNE     @hidden
    CPX     #FIRST_ENEMY                ; Mega Man's weapons and helpers
    BCC     @inside
    LDA     WV_HIDDEN,x                 ; spawned while the camera stood: not yet
    BNE     @hidden
    LDA     CHR_SCREEN                  ; its tiles: $FF loading
    CMP     #$FF
    BEQ     @hidden
    LDA     WV_DORMANT,x
    CMP     #$FF
    BNE     @asleep
    SEC                                 ; awake: not past the screen after the tiles'
    LDA     OBJ_XH,x
    SBC     CHR_SCREEN
    BCC     @inside
    CMP     #$02
    BCS     @hidden
    BCC     @inside
@asleep:
    LDA     CHR_SCREEN                  ; asleep: its tiles are in CHR-RAM only on the screen
    CMP     OBJ_XH,x                    ; whose graphics the game loaded or the next one (the
    BEQ     @inside                     ; original spawns no enemy elsewhere)
    CLC
    ADC     #$01
    CMP     OBJ_XH,x
    BNE     @hidden
@inside:
    JMP     wide_inside_mr
@original:
    LDA     #$00                        ; the low byte alone, as the original
    STA     WV_SH
    STA     WV_HIDDEN,x                 ; on the original screen: no longer hidden in a margin
    LDA     OBJ_FLAGS,x
    AND     #$01
    BNE     @hidden
    LDA     OBJ_YH,x
    BNE     @hidden
    LDA     $00
    CMP     #$04
    BCC     @hidden
    CLC
    RTS
@hidden:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; Sleeping enemies. An enemy of the stage list that spawns in a margin shows but its script does
; not run until it comes onto the original screen, but for its first frame: the script sets up the
; object's look there (shown before, it was a jumble of the tiles in place); from then on it lives
; as the original does, margins included.

; The end of a list enemy's spawn (bank $3A $81EA, in place of LDA #0 / STA $04B4,X; X the slot):
; it sleeps when it spawned off the original screen, with the option margin_freeze (a controller
; always).
wide_spawned:
    LDA     #$00
    STA     OBJ_YH,x
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @awake
    CPX     #CONTROLLER
    BCS     @asleep
    LDA     WV_FREEZE_ON
    BEQ     @awake
@asleep:
    LDA     OBJ_ENTRY,x
    JMP     @set
@awake:
    LDA     #$FF
@set:
    STA     WV_DORMANT,x
    LDA     #$00
    STA     WV_STARTED,x
    LDA     WV_MOVED                    ; spawned while the camera stands: hidden
    EOR     #$01
    STA     WV_HIDDEN,x
    RTS

; The object loop ($E43A, in place of LDA $03A0,X; then BEQ: next slot): an enemy asleep skips
; its script while off the original screen (past the margins it is removed, as its script would),
; but for its first frame; on it, it wakes.
wide_think:
    CPX     #FIRST_ENEMY
    BCC     @run
    LDA     OBJ_TYPE,x                  ; a free slot: no sleep of an object gone left in it (an
    BNE     @object                     ; object made there later is not asleep)
    LDA     #$FF
    STA     WV_DORMANT,x
    LDA     #$00
    RTS
@object:
    LDA     WV_DORMANT,x
    CMP     #$FF
    BEQ     @run
    CMP     OBJ_ENTRY,x                 ; another object took the slot since: awake
    BNE     @wake
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @wake
    JSR     wide_inside
    BCC     @first
    LDA     #$00                        ; past the margins: removed ($E456)
    STA     OBJ_TYPE,x
    LDA     #$FF
    STA     WV_DORMANT,x
    STA     OBJ_ENTRY,x
    STA     OBJ_HEALTH,x
@asleep:
    LDA     #$00                        ; as if the slot were free
    RTS
@first:
    CPX     #CONTROLLER                 ; a controller does nothing before its time
    BCS     @asleep
    LDA     WV_STARTED,x
    BNE     @park
    INC     WV_STARTED,x                ; its first frame: the script runs, the enemy still asleep
    BNE     @run
@park:
    LDA     WV_RESERVE_ON               ; then into the reserve, its slot freed, if there is room
    BEQ     @asleep                     ; (and the option on)
    JSR     wide_park
    LDA     #$00
    RTS
@wake:
    LDA     #$FF
    STA     WV_DORMANT,x
@run:
    LDA     OBJ_TYPE,x
    RTS

; ---------------------------------------------------------------------------- ;
; The stage list's spawns (bank $3A $8120, the routine's start, jumped to: it sets $03:$02 =
; camera + 254, $01:$00 = camera + 8, then walks the list from $813A to an RTS). The list (entries
; sorted by place, one list for each way, $0649 / $064A the next entries right and left of the
; window) is walked twice, each walk with its own pointers:
;  * the original's, with its window, for the controllers (type $80) alone: they all share slot 22
;    and the stage counts on one at a time in the window (a wider one let one take the slot of the
;    next, which stayed marked spawned: the camera never went on, $71);
;  * the hack's, between camera + 8 - M and camera + 254 + M within the part of the stage the
;    camera may show, for the enemies alone, its pointers kept in WV_E49 / WV_E4A (taken from the
;    game's whenever the game set its own: a new stage, a restart, a scroll to another screen).
; wide_spawn_filter, at the spawn of each entry, keeps the walk's own kind. Whether the camera
; moved since the last call is kept first: if it did, the enemies hidden show.
wide_spawns:
    LDA     #$00                        ; whether the camera moved: the hidden enemies show
    STA     WV_MOVED
    LDA     CAM_LO
    CMP     WV_CAML
    BNE     @moved
    LDA     CAM_HI
    CMP     WV_CAMH
    BEQ     @window
@moved:
    INC     WV_MOVED
    LDA     CAM_LO
    STA     WV_CAML
    LDA     CAM_HI
    STA     WV_CAMH
    TXA                                 ; X kept, as by the code replaced
    PHA
    LDX     #CONTROLLER - 1
    LDA     #$00
@show:
    STA     WV_HIDDEN,x
    DEX
    CPX     #FIRST_ENEMY
    BCS     @show
    PLA
    TAX
@window:
    JSR     wide_reach
    LDA     LIST_RIGHT                  ; the game set its pointers: the enemies' walk starts there
    CMP     WV_O49
    BNE     @reset
    LDA     LIST_LEFT
    CMP     WV_O4A
    BEQ     @controllers
@reset:
    JSR     wide_reserve_clear          ; a new start: the reserve's enemies are gone
    LDA     LIST_RIGHT
    STA     WV_E49
    LDA     LIST_LEFT
    STA     WV_E4A
@controllers:
    CLC                                 ; the original window: camera + 8, camera + 254
    LDA     CAM_LO
    ADC     #$FE
    STA     $02
    LDA     CAM_HI
    ADC     #$00
    STA     $03
    CLC
    LDA     CAM_LO
    ADC     #$08
    STA     $00
    LDA     CAM_HI
    ADC     #$00
    STA     $01
    LDA     #$80
    STA     WV_PASS
    JSR     LIST_WALK
    LDA     LIST_RIGHT
    STA     WV_O49
    LDA     LIST_LEFT
    STA     WV_O4A
    LDA     WV_E49                      ; the enemies' walk, with its own pointers
    STA     LIST_RIGHT
    LDA     WV_E4A
    STA     LIST_LEFT
    JSR     wide_enemy_window
    LDA     #$00
    STA     WV_PASS
    JSR     LIST_WALK
    LDA     LIST_RIGHT
    STA     WV_E49
    LDA     LIST_LEFT
    STA     WV_E4A
    LDA     WV_O49                      ; the game's pointers back
    STA     LIST_RIGHT
    LDA     WV_O4A
    STA     LIST_LEFT
    JMP     wide_reserve_frame

; The enemies' window: $01:$00 = camera + 8 - M, $03:$02 = camera + 254 + M, within the part (M
; WV_MOBJ: 0 with the option margin_enemies off, the original window).
wide_enemy_window:
    JSR     wide_part
    CLC                                 ; left = camera + 8 - M
    LDA     CAM_LO
    ADC     #$08
    STA     $00
    LDA     CAM_HI
    ADC     #$00
    STA     $01
    SEC
    LDA     $00
    SBC     WV_MOBJ
    STA     $00
    LDA     $01
    SBC     #$00
    STA     $01
    BCC     @first                      ; before the stage
    CMP     WV_FIRST
    BCS     @right
@first:
    LDA     #$00                        ; before the part: its start
    STA     $00
    LDA     WV_FIRST
    STA     $01
@right:
    CLC                                 ; right = camera + 254 + M
    LDA     CAM_LO
    ADC     #$FE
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
    CMP     WV_END
    BCC     @rts
    LDA     #$FF                        ; past the part: its last pixel
    STA     $02
    LDA     WV_END
    SEC
    SBC     #$01
    STA     $03
@rts:
    RTS

; An entry's spawn (bank $3A $81A7, in place of TYA / AND #$07 / TAX; Y the entry): only the walk's
; own kind, controllers (type $80) or enemies; another returns from $81A7 at once, unspawned.
wide_spawn_filter:
    LDA     (LIST_TYPE),y
    AND     #$80
    CMP     WV_PASS
    BNE     @other
    TYA                                 ; the code replaced
    AND     #$07
    TAX
    RTS
@other:
    PLA                                 ; out of $81A7 too
    PLA
    RTS

; ---------------------------------------------------------------------------- ;
; Sprites. The console has 64; the extension a second page of 64 at $5300, which the game's
; sprite loop moves on to when the first is full, instead of stopping.

; The frame's sprites begin ($D1D4 and $E1DD, in place of LDA #0 / STA $8C): on the first page,
; its high bytes back to 0 (the energy bars' writer, $CF4A, writes none). X is kept, as by the
; code replaced. In the pack, the extension's settings first.
wide_frame_start:
.ifdef PACK
    JSR     wide_settings
.endif
    TXA                                 ; X kept: $E1DD's callers count with it (the
    PHA                                 ; vertical scroll's loop, $D7CA, through $D701)
    LDA     #$00
    STA     OAM_NEXT
    STA     WV_PAGE
    STA     WV_FULL
    TAX
@clear:
    STA     WIDE_SPRHI,x
    STA     WIDE_SPRHI + 1,x            ; and their flags (the tint)
    INX
    INX
    INX
    INX
    BNE     @clear
    PLA
    TAX
    LDA     #$00                        ; A = 0, as the code replaced leaves it
    RTS

; The rest of OAM hidden ($E26D, in place of LDX $8C / LDA #$F0 and the loop): on the page in
; use, and the second page whole while the first is.
wide_hide_rest:
    JSR     wide_reserve_draw
    LDX     OAM_NEXT
    LDA     #$F0
    BIT     WV_PAGE
    BMI     @second
@first:
    STA     OAM,x
    INX
    INX
    INX
    INX
    BNE     @first
@second:
    LDY     WV_FULL
    BNE     @done
@hide:
    STA     EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE     @hide
@done:
    JMP     HIDE_REST_DONE

; The sprite loop of one object ($E315, in place of LDX $8C / LDY #0 / JMP ($0008), the jump to
; one of the four loops: none, horizontal, vertical, both flips): the original's, on the page in
; use, the x in 16 bits: a sprite whose x is past the margins is hidden; every sprite placed gets
; the high byte of its x. $00 and WV_SH the object's screen x, $01 its y, $02 sprites less one,
; ($0C) the tiles and attributes, ($0E) the offsets, $8D its attributes and flips. Back to the
; drawer with X 0 once both pages are full (non-zero otherwise).
wide_sprites:
    LDA     $00
    STA     WV_XL
    LDA     WV_SH
    STA     WV_XH
    BIT     FLIPS
    BVC     @vertical
    LDA     WV_XH                       ; flipped: the base 8 pixels left
    BNE     @shift
    LDA     $00                         ; on the screen and within 8 pixels of its left edge:
    CMP     #$08                        ; nothing, as the original
    BCC     @nothing
@shift:
    SEC
    LDA     WV_XL
    SBC     #$08
    STA     WV_XL
    LDA     WV_XH
    SBC     #$00
    STA     WV_XH
@vertical:
    BIT     FLIPS
    BPL     @start
    LDA     $01                         ; flipped: the base 8 pixels up, nothing above the screen
    SEC
    SBC     #$08
    STA     $01
    BCS     @start
@nothing:
    LDX     #$01
    RTS
@start:
    LDX     #$00
    LDA     WV_FULL
    BEQ     :+
    RTS
:   LDX     OAM_NEXT
    LDY     #$00
    BIT     WV_PAGE
    BMI     @second
    BIT     FLIPS
    BMI     @first_v
    BVS     :+
    JMP     wide_s1n
:   JMP     wide_s1h
@first_v:
    BVS     :+
    JMP     wide_s1v
:   JMP     wide_s1b
@second:
    BIT     FLIPS
    BMI     @second_v
    BVS     :+
    JMP     wide_s2n
:   JMP     wide_s2h
@second_v:
    BVS     :+
    JMP     wide_s2v
:   JMP     wide_s2b

; One of the loops: base and high the page's OAM and high bytes, vflip and hflip 0 or 1, sprite
; and skip its labels, wrap where to go once the page is full (the second page's same loop, at its
; skip; or wide_sprites_full).
.macro SPRITE_LOOP base, high, vflip, hflip, sprite, skip, wrap
.local nx, hx, far, right, show, next
sprite:
    LDA     ($0C),y                     ; tile
    STA     base+1,x
.if vflip
    LDA     $01                         ; y = $01 - offset, on the screen only
    SEC
    SBC     ($0E),y
    STA     base,x
    ROR
    EOR     ($0E),y
    ASL
    INY
    BCC     skip
.else
    LDA     ($0E),y                     ; y = $01 + offset, on the screen only
    CLC
    ADC     $01
    STA     base,x
    ROR
    EOR     ($0E),y
    INY
    ASL
    BCS     skip
.endif
.if hflip
    LDA     WV_XL                       ; x = base - offset
    SEC
    SBC     ($0E),y
    STA     base+3,x
    LDA     ($0E),y
    BMI     nx
    LDA     WV_XH
    SBC     #$00
    JMP     hx
nx:
    LDA     WV_XH
    SBC     #$FF
.else
    LDA     ($0E),y                     ; x = base + offset
    BMI     nx
    CLC
    ADC     WV_XL
    STA     base+3,x
    LDA     WV_XH
    ADC     #$00
    JMP     hx
nx:
    CLC
    ADC     WV_XL
    STA     base+3,x
    LDA     WV_XH
    ADC     #$FF
.endif
hx:
    BNE     far
show:
    STA     high,x
    LDA     WV_TINT                     ; its flags: bit 0, grey (an enemy asleep, the option on)
    STA     high+1,x
    LDA     ($0C),y                     ; attributes: with the object's, or flipped by them
.if vflip || hflip
    EOR     FLIPS
.else
    ORA     FLIPS
.endif
    STA     base+2,x
    INX
    INX
    INX
    INX
    BNE     skip
    JMP     wrap
skip:
    INY
    DEC     $02
    BMI     next
    JMP     sprite
next:
    STX     OAM_NEXT
    LDX     #$01
    RTS
far:
    CMP     #$01
    BEQ     right
    CMP     #$FF
    BNE     skip
    PHA
    LDA     base+3,x                    ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    PLA
    BCC     skip
    BCS     show
right:
    PHA
    LDA     base+3,x                    ; 256 <= x: below 256 + M?
    CMP     WV_M
    PLA
    BCS     skip
    BCC     show
.endmacro

; The first page full: on to the second, the same loop.
.macro TO_SECOND skip
    LDA     #$80
    STA     WV_PAGE
    JMP     skip
.endmacro

    SPRITE_LOOP OAM, WIDE_SPRHI, 0, 0, wide_s1n, wide_s1n_skip, wide_s1n_wrap
wide_s1n_wrap:
    TO_SECOND wide_s2n_skip
    SPRITE_LOOP OAM, WIDE_SPRHI, 0, 1, wide_s1h, wide_s1h_skip, wide_s1h_wrap
wide_s1h_wrap:
    TO_SECOND wide_s2h_skip
    SPRITE_LOOP OAM, WIDE_SPRHI, 1, 0, wide_s1v, wide_s1v_skip, wide_s1v_wrap
wide_s1v_wrap:
    TO_SECOND wide_s2v_skip
    SPRITE_LOOP OAM, WIDE_SPRHI, 1, 1, wide_s1b, wide_s1b_skip, wide_s1b_wrap
wide_s1b_wrap:
    TO_SECOND wide_s2b_skip
    SPRITE_LOOP EXTRA_OAM, EXTRA_SPRHI, 0, 0, wide_s2n, wide_s2n_skip, wide_sprites_full
    SPRITE_LOOP EXTRA_OAM, EXTRA_SPRHI, 0, 1, wide_s2h, wide_s2h_skip, wide_sprites_full
    SPRITE_LOOP EXTRA_OAM, EXTRA_SPRHI, 1, 0, wide_s2v, wide_s2v_skip, wide_sprites_full
    SPRITE_LOOP EXTRA_OAM, EXTRA_SPRHI, 1, 1, wide_s2b, wide_s2b_skip, wide_sprites_full

; Both pages full: out, as the original with OAM full.
wide_sprites_full:
    INC     WV_FULL
    STX     OAM_NEXT
    RTS

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1, a testing aid): Mega Man takes no damage.

; Bank $38 $8F72, in place of LDA $A2 / BNE / LDA $96 / BNE (no damage while either is set; then
; BNE $8F95): invincible, no damage either.
wide_hurt:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    ORA     $A2
    ORA     $96
    RTS

; ---------------------------------------------------------------------------- ;
; The part of the stage the enemies live in: the screens beside the camera's, as far as a join of
; two screens that are not side by side, as Zaxnes' decoder draws the margins (the margins show at
; most one screen past the two the camera may straddle: the join before its screen, and the one
; after the last it shows). A stage is a straight list of screens; its controllers (type $80)
; say which joins are not side by side: their settings (entry y of $82EB / $836B in bank $39) are
; $71 (or, after bit 7, a routine's address then $71), two bytes, then actions of three bytes
; (kind, $73, $72) and a screen of their own with bit 7, up to a 0 or a byte with bit 7: 1 and 3 a
; scroll down to the next or previous screen, 2 and 4 up, 5 and 6 a door right or left to a
; screen. Without a screen of their own they act from the controller's screen (x's), a controller
; that scrolls to the next one (1, 2) taking its scroll back (3, 4) from that next one; with one,
; a door leaves the join after (5) or before (6) its screen apart; without, a door does too when
; it loads the stage's other tiles ($73 with bit 7, which the game stores in $064F: the two sides
; do not show together, a machine room's tiles swapped for the stage's at its door out). Settings with $71 past 3 or a
; kind past 6 (a boss's) say nothing. The list (bank $3A) is read at $A000, bank $39 at $8000
; ($CBC0 maps both), the game's banks put back after.

; A byte of the list whose pointer is at X (zero page), entry Y: $A000 + its offset in bank $3A.
wide_list_byte:
    LDA     $00,x
    STA     $00
    LDA     $01,x
    CLC
    ADC     #$20
    STA     $01
    LDA     ($00),y
    RTS

wide_reach:
    LDA     CAM_LO                      ; worked out again only when the camera's screen, whether
    CMP     #$01                        ; it straddles the next, or the stage's list changes
    LDA     CAM_HI
    ROL
    CMP     WV_RKEY
    BNE     @work
    LDA     LIST_SCREENS
    CMP     WV_RKEY + 1
    BNE     @work
    LDA     LIST_SCREENS + 1
    CMP     WV_RKEY + 2
    BNE     @work
    RTS
@work:
    STA     WV_RKEY + 2                 ; (A: the list's high byte when it differs there; the key
    LDA     CAM_LO                      ; is stored whole below)
    CMP     #$01
    LDA     CAM_HI
    ROL
    STA     WV_RKEY
    LDA     LIST_SCREENS
    STA     WV_RKEY + 1
    LDA     LIST_SCREENS + 1
    STA     WV_RKEY + 2
    TXA                                 ; X kept, and the game's scratch $00 / $01
    PHA
    LDA     $00
    PHA
    LDA     $01
    PHA
    LDA     BANK_8000
    STA     WV_BANKS
    LDA     BANK_A000
    STA     WV_BANKS + 1
    LDY     #CONTROLLER_BANK
    JSR     SET_BANK
    LDA     CAM_HI                      ; the joins: before the camera's screen, after the last
    SEC                                 ; it shows (its screen, or the next it straddles)
    SBC     #$01
    STA     WV_JL
    LDA     CAM_LO
    CMP     #$01
    LDA     CAM_HI
    ADC     #$00
    STA     WV_JR
    LDA     #$00
    STA     WV_AL
    STA     WV_AR
    TAY
@entry:
    STY     WV_ENTRY
    LDX     #LIST_SCREENS
    JSR     wide_list_byte
    CMP     #$FF
    BEQ     @done
    STA     WV_OWN
    LDX     #LIST_TYPE
    JSR     wide_list_byte
    CMP     #$80
    BNE     @next
    LDX     #LIST_XS                    ; on its screen: its x's low byte within [4, $FE]
    JSR     wide_list_byte
    CMP     #$04
    BCC     @next
    CMP     #$FF
    BEQ     @next
    LDX     #LIST_YS
    JSR     wide_list_byte
    JSR     wide_controller
@next:
    LDY     WV_ENTRY
    INY
    BNE     @entry
@done:
    LDA     CAM_HI                      ; the first screen: the one before the camera's, beside it
    BEQ     @first
    LDY     WV_AL
    BNE     @first
    SEC
    SBC     #$01
@first:
    STA     WV_LSTOP
    LDA     WV_JR                       ; the last: the one after, beside it
    LDY     WV_AR
    BNE     @last
    CLC
    ADC     #$01
@last:
    STA     WV_RSTOP
    LDA     #$06                        ; the game's banks back, as its NMI puts them back
    STA     BANK_SELECT
    STA     MMC3_SELECT
    LDA     WV_BANKS
    STA     BANK_8000
    STA     MMC3_BANK
    LDA     #$07
    STA     BANK_SELECT
    STA     MMC3_SELECT
    LDA     WV_BANKS + 1
    STA     BANK_A000
    STA     MMC3_BANK
    PLA
    STA     $01
    PLA
    STA     $00
    PLA
    TAX
    RTS

; The joins the controller of settings A on screen WV_OWN leaves apart: WV_AL / WV_AR set for
; WV_JL / WV_JR. Two walks of its actions: whether it is a scroll controller's and scrolls to the
; next screen, then the joins.
wide_controller:
    TAY
    LDA     SETTINGS_LO,y
    STA     $00
    LDA     SETTINGS_HI,y
    STA     $01
    LDY     #$00
    LDA     ($00),y
    BPL     @plain
    LDY     #$02                        ; a routine's address first
    LDA     ($00),y
    LDY     #$05
    BNE     @scroll
@plain:
    LDY     #$03
@scroll:
    CMP     #$04                        ; $71 past 3: not a scroll controller's
    BCC     :+
    RTS
:   STY     WV_AT
    LDA     #$00
    STA     WV_FWD
@check:
    LDA     ($00),y
    BEQ     @apply
    BMI     @apply
    CMP     #$07                        ; a kind past 6: not a scroll controller's
    BCC     :+
    RTS
:   TAX
    INY
    INY
    INY
    LDA     ($00),y
    BPL     :+
    INY                                 ; a screen of its own
    BNE     @check
:   CPX     #$03                        ; 1, 2: it scrolls to the next screen
    BCS     @check
    INC     WV_FWD
    BNE     @check
@apply:
    LDY     WV_AT
@action:
    LDA     ($00),y
    BEQ     @rts
    BMI     @rts
    TAX
    INY
    LDA     ($00),y                     ; its $73: bit 7, the stage's other tiles loaded
    AND     #$80
    STA     WV_TILES
    INY
    INY
    LDA     ($00),y
    BPL     @own
    INY                                 ; with a screen of its own: a door leaves a join apart
    LDA     WV_OWN
    CPX     #$05
    BEQ     @mark
    CPX     #$06
    BNE     @action
    SEC
    SBC     #$01
    JMP     @mark
@own:
    LDA     WV_OWN                      ; without: 1, 2 the join after its screen; 3, 4 that one
    CPX     #$03                        ; too when it scrolls to the next, else the one before
    BCC     @mark
    CPX     #$05
    BCS     @door
    LDX     WV_FWD
    BNE     @mark
    SEC
    SBC     #$01
@door:
    LDA     WV_TILES                    ; 5, 6: a door across the join after or before its
    BEQ     @action                     ; screen, apart only when it loads the stage's other
    LDA     WV_OWN                      ; tiles (the screens do not show together)
    CPX     #$05
    BEQ     @mark
    SEC
    SBC     #$01
@mark:
    CMP     WV_JL
    BNE     :+
    INC     WV_AL
:   CMP     WV_JR
    BNE     @action
    INC     WV_AR
    JMP     @action
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve. An enemy asleep in a margin, once its script's first frame has set it up, leaves
; the game's slots: its object tables wait in the reserve, which the hack draws, until it reaches
; the original screen and takes a free slot again (or leaves the margins and is dropped, as the
; game removes an enemy off the screen). The game's 14 enemy slots are for the enemies awake.

.macro SLOT_TO_RES                      ; slot X to reserve entry Y
.repeat OBJ_TABLES, f
    LDA     OBJ_TYPE + 23 * f,x
    STA     RES_DATA + RES_COUNT * f,y
.endrep
.endmacro

.macro RES_TO_SLOT                      ; reserve entry Y to slot X
.repeat OBJ_TABLES, f
    LDA     RES_DATA + RES_COUNT * f,y
    STA     OBJ_TYPE + 23 * f,x
.endrep
.endmacro

; Entry Y's screen x, from its tables, in WV_SL / WV_SH.
.macro RES_SCREEN_X
    SEC
    LDA     RES_DATA + RES_COUNT * ((OBJ_X - OBJ_TYPE) / 23),y
    SBC     CAM_LO
    STA     WV_SL
    LDA     RES_DATA + RES_COUNT * ((OBJ_XH - OBJ_TYPE) / 23),y
    SBC     CAM_HI
    STA     WV_SH
.endmacro

; Enemy X (asleep, set up) into the reserve, its slot freed; it stays when the reserve is full.
wide_park:
    LDY     #RES_COUNT - 1
@find:
    LDA     RES_USED,y
    BEQ     @free
    DEY
    BPL     @find
    RTS
@free:
    SLOT_TO_RES
    LDA     #$01
    STA     RES_USED,y
    LDA     OBJ_ENTRY,x
    STA     RES_ENTRY,y
    LDA     WV_HIDDEN,x
    STA     RES_HIDDEN,y
    LDA     #$00
    STA     OBJ_TYPE,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    STA     WV_DORMANT,x
    RTS

; The reserve emptied (a new start, or the game emptying its slots).
wide_reserve_clear:
    LDA     #$00
    LDY     #RES_COUNT - 1
@clear:
    STA     RES_USED,y
    DEY
    BPL     @clear
    RTS

; The game empties its object slots ($D6F1, a scroll to another screen): the reserve too, at the
; end of its loop ($D6FD, in place of DEX / BNE $D6F3 / RTS; the loop's branch comes back to $D6F3,
; so the hook cannot be at its head). Back with X 0, A $FF and Y as the original leaves them.
wide_slots_cleared:
    DEX
    BEQ     @done
    JMP     SLOTS_CLEAR_LOOP
@done:
    TYA
    PHA
    JSR     wide_reserve_clear
    PLA
    TAY
    LDX     #$00
    LDA     #$FF
    RTS

; A list entry's free slot ($81C4, in place of JSR $E590; Y the entry): none while the entry waits
; in the reserve (the game's own test: none while a slot holds it). The enemies awake (no
; margin_freeze) with the reserve: when every enemy slot is taken, the awake enemy farthest from
; the original screen in a margin goes to sleep in the reserve and its slot is the entry's.
wide_free_slot:
    LDX     #RES_COUNT - 1
@entry:
    LDA     RES_USED,x
    BEQ     @next
    TYA
    CMP     RES_ENTRY,x
    BNE     @next
    SEC
    RTS
@next:
    DEX
    BPL     @entry
    JSR     FREE_SLOT
    BCC     @rts
    LDA     WV_FREEZE_ON
    BNE     @none
    LDA     WV_RESERVE_ON
    BEQ     @none
    LDA     WV_MOBJ
    BEQ     @none
    JSR     FIND_FREE                   ; a slot free: the entry is in one already
    BCC     @none
    JSR     wide_make_room
    BCS     @rts
    JMP     FREE_SLOT
@none:
    SEC
@rts:
    RTS

; Room made for a list entry (Y kept): the awake list enemy of a margin farthest from the
; screen's middle into the reserve (wide_park). Carry clear when a slot was freed.
wide_make_room:
    STY     WV_SAVE_Y
    LDA     #$00
    STA     WV_BESTL
    STA     WV_BESTH
    LDA     #$FF
    STA     WV_BESTX
    LDX     #CONTROLLER - 1
@slot:
    LDA     OBJ_TYPE,x
    BEQ     @next
    LDA     OBJ_ENTRY,x                 ; a list enemy (one it made itself has none)
    CMP     #$FF
    BEQ     @next
    LDA     WV_DORMANT,x
    CMP     #$FF
    BNE     @next
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @next
    SEC                                 ; |S - 128|
    LDA     WV_SL
    SBC     #$80
    STA     WV_T0
    LDA     WV_SH
    SBC     #$00
    STA     WV_T1
    BPL     @positive
    SEC
    LDA     #$00
    SBC     WV_T0
    STA     WV_T0
    LDA     #$00
    SBC     WV_T1
@positive:
    CMP     WV_BESTH                    ; farther than the best so far?
    BCC     @next
    BNE     @best
    LDY     WV_T0
    CPY     WV_BESTL
    BCC     @next
@best:
    STA     WV_BESTH
    LDA     WV_T0
    STA     WV_BESTL
    STX     WV_BESTX
@next:
    DEX
    CPX     #FIRST_ENEMY
    BCS     @slot
    LDX     WV_BESTX
    BMI     @fail
    JSR     wide_park
    LDY     WV_SAVE_Y
    LDA     OBJ_TYPE,x                  ; parked (the reserve had room)?
    BNE     @failed
    CLC
    RTS
@fail:
    LDY     WV_SAVE_Y
@failed:
    SEC
    RTS

; The reserve's frame (after the list's spawns, before the objects run): an entry on the original
; screen wakes in a free slot (it waits at the edge while none is), one past the margins is
; dropped; the camera moving shows those hidden. The enemies awake (no margin_freeze): an entry in
; a margin wakes there too when SPARE_SLOTS enemy slots are free.
wide_reserve_frame:
    LDY     #RES_COUNT - 1
@entry:
    STY     WV_RES
    LDA     RES_USED,y
    BNE     @used
    JMP     @next
@used:
    LDA     WV_MOVED
    BEQ     @where
    LDA     #$00
    STA     RES_HIDDEN,y
@where:
    RES_SCREEN_X
    LDA     WV_SH
    BEQ     @screen
    JMP     @margin
@screen:
    LDX     #CONTROLLER - 1             ; on the original screen: a free slot
@slot:
    LDA     OBJ_TYPE,x
    BEQ     @wake
    DEX
    CPX     #FIRST_ENEMY
    BCS     @slot
    JMP     @next
@wake:
    RES_TO_SLOT
    LDA     #$FF
    STA     WV_DORMANT,x
    LDA     #$01
    STA     WV_STARTED,x
    LDA     #$00
    STA     WV_HIDDEN,x
    STA     RES_USED,y
    JMP     @next
@margin:
    LDA     WV_MOBJ
    STA     WV_MR
    JSR     wide_inside_mr
    BCS     @drop
    LDA     WV_FREEZE_ON                ; asleep in the margins: it waits
    BNE     @next
    LDA     #$00                        ; awake: back when slots are to spare
    STA     WV_FREE
    LDX     #CONTROLLER - 1
@count:
    LDA     OBJ_TYPE,x
    BNE     :+
    INC     WV_FREE
:   DEX
    CPX     #FIRST_ENEMY
    BCS     @count
    LDA     WV_FREE
    CMP     #SPARE_SLOTS
    BCC     @next
    JMP     @screen
@drop:
    LDY     WV_RES                      ; past the margins: dropped
    LDA     #$00
    STA     RES_USED,y
@next:
    LDY     WV_RES
    DEY
    BMI     @rts
    JMP     @entry
@rts:
    RTS

; The object tables the drawer reads ($E213-$E266, wide_place, $E2A9), and those it writes (the
; animation's step and time): a reserve entry is drawn in a game slot with these alone.
.macro DRAWN op
    op      OBJ_FLAGS
    op      OBJ_ANIM_BANK
    op      OBJ_ANIM_TIME
    op      OBJ_ANIM_STEP
    op      OBJ_ANIM_END
    op      OBJ_ANIM_LO
    op      OBJ_ANIM_HI
    op      OBJ_YH
    op      OBJ_X
    op      OBJ_XH
    op      OBJ_Y
.endmacro

.macro SAVE_ONE t                       ; slot X's table t to SAVE_DATA
    LDA     t,x
    STA     SAVE_DATA + (t - OBJ_TYPE) / 23
.endmacro

.macro RESTORE_ONE t                    ; and back
    LDA     SAVE_DATA + (t - OBJ_TYPE) / 23
    STA     t,x
.endmacro

.macro LOAD_ONE t                       ; reserve entry Y's table t to slot X
    LDA     RES_DATA + RES_COUNT * ((t - OBJ_TYPE) / 23),y
    STA     t,x
.endmacro

.macro STORE_ONE t                      ; slot X's table t to reserve entry Y
    LDA     t,x
    STA     RES_DATA + RES_COUNT * ((t - OBJ_TYPE) / 23),y
.endmacro

; The reserve drawn (before the rest of OAM is hidden, $E26D): each entry in a free slot, or in
; slot BORROWED, whose own tables wait in SAVE_DATA meanwhile, drawn as the drawer draws an
; object; its animation's progress goes back to the reserve.
wide_reserve_draw:
    LDY     #RES_COUNT - 1
@entry:
    STY     WV_RES
    LDA     RES_USED,y
    BNE     @used
    JMP     @next
@used:
    LDA     #$00
    STA     WV_BORROW
    LDX     #CONTROLLER - 1
@slot:
    LDA     OBJ_TYPE,x
    BEQ     @load
    DEX
    CPX     #FIRST_ENEMY
    BCS     @slot
    LDX     #BORROWED                   ; none free: borrowed
    INC     WV_BORROW
    DRAWN   SAVE_ONE
    LDA     WV_DORMANT,x
    STA     SAVE_DATA + OBJ_TABLES
    LDA     WV_HIDDEN,x
    STA     SAVE_DATA + OBJ_TABLES + 1
@load:
    DRAWN   LOAD_ONE
    LDA     RES_ENTRY,y
    STA     WV_DORMANT,x
    LDA     RES_HIDDEN,y
    STA     WV_HIDDEN,x
    JSR     wide_draw_one
    LDY     WV_RES
    STORE_ONE OBJ_ANIM_TIME
    STORE_ONE OBJ_ANIM_STEP
    LDA     WV_BORROW
    BEQ     @free
    DRAWN   RESTORE_ONE
    LDA     SAVE_DATA + OBJ_TABLES
    STA     WV_DORMANT,x
    LDA     SAVE_DATA + OBJ_TABLES + 1
    STA     WV_HIDDEN,x
    JMP     @next
@free:
    LDA     #$FF                        ; the free slot: no sleep left in it
    STA     WV_DORMANT,x
@next:
    LDY     WV_RES
    DEY
    BMI     @rts
    JMP     @entry
@rts:
    RTS

; One object drawn, X its slot (kept: $E2A9 leaves in X whether OAM is full), as the drawer's
; loop does it ($E213-$E266): its animation's step counted down and stepped, its place
; (wide_place), its sprites ($E2A9).
wide_draw_one:
    TXA
    PHA
    JSR     @draw
    PLA
    TAX
    RTS
@draw:
    LDA     OBJ_FLAGS,x
    AND     #$02
    BNE     @rts
    LDA     OBJ_ANIM_BANK,x
    TAY
    JSR     SET_BANK
    DEC     OBJ_ANIM_TIME,x
    BNE     @place
    INC     OBJ_ANIM_STEP,x
    INC     OBJ_ANIM_STEP,x
    LDA     OBJ_ANIM_STEP,x
    CMP     OBJ_ANIM_END,x
    BCC     @step
    LDA     #$00
    STA     OBJ_ANIM_STEP,x
@step:
    TAY
    INY
    INY
    LDA     OBJ_ANIM_LO,x
    STA     $08
    LDA     OBJ_ANIM_HI,x
    STA     $09
    LDA     ($08),y
    STA     OBJ_ANIM_TIME,x
@place:
    JSR     wide_place
    BCS     @rts
    JSR     DRAW_SPRITES
@rts:
    RTS
;
; ---------------------------------------------------------------------------- ;
; Distances across. The game's hit test ($F726, a weapon's against the enemies, an enemy's
; against Mega Man) takes the 16-bit difference of the two objects' x, but when it is negative
; it uses its low byte alone: two objects 257 to 511 pixels apart, which only the margins hold,
; could touch. Some behaviours measure the distance to Mega Man on the low bytes alone.

; The hit test's x ($F761, in place of LDA $01 / SBC $05 / BMI / BNE $F7A4; then BNE $F7A4, no
; hit): the high byte of the difference (carry from its low byte's SBC). 0: on, the low byte
; tested ($F769); $FF: its low byte negated, then the same; else no hit. With both objects on
; the original screen it is always 0 or $FF: the game's test.
wide_hit_dx:
    LDA     $01
    SBC     $05
    BPL     @rts
    CMP     #$FF
    BNE     @rts
    LDA     $04
    EOR     #$FF
    STA     $04
    INC     $04
    LDA     #$00
@rts:
    RTS

; The aim's x ($F8E4, in place of LDA $09 / SBC $0C / LDA $01; then BCS: the low byte of the
; distance across, negated when negative): the direction from object X to object Y (Mega Man)
; for a shot or a move takes the low byte alone. Its high byte 0 or $FF (both always on the
; original screen): the game's; past 255 either way, 255 (C its sign).
wide_aim_dx:
    LDA     $09
    SBC     $0C
    BMI     @left
    BNE     @far
    LDA     $01                         ; C set
    RTS
@far:
    LDA     #$FF                        ; C set
    RTS
@left:
    CMP     #$FF
    BEQ     @near
    LDA     #$01                        ; C clear: negated, 255
    CLC
    RTS
@near:
    CLC                                 ; (the CMP set it)
    LDA     $01
    RTS

; Whether object X or Mega Man is off the original screen: carry set, WV_DL / WV_DH = Mega
; Man's x - object X's, in 16 bits; clear when both are on it.
wide_mm_apart:
    JSR     wide_screen_x
    LDA     WV_SH
    BNE     @apart
    SEC
    LDA     OBJ_X
    SBC     CAM_LO
    LDA     OBJ_XH
    SBC     CAM_HI
    BNE     @apart
    CLC
    RTS
@apart:
    SEC
    LDA     OBJ_X
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     OBJ_XH
    SBC     OBJ_XH,x
    STA     WV_DH
    SEC
    RTS

; Mega Man's distance across from object X, for its speed (banks $29 $913F, $9A7F, $30 $9353, in
; place of SEC / LDA $0486 / SBC $0486,X / BPL / EOR #$FF / ADC #1): both on the original screen,
; the game's; otherwise in 16 bits, at most $7F (the game's at most $80).
wide_mm_adx:
    JSR     wide_mm_apart
    BCS     @wide
    SEC
    LDA     OBJ_X
    SBC     OBJ_X,x
    BPL     @rts
    EOR     #$FF
    ADC     #$01
@rts:
    RTS
@wide:
    LDA     WV_DH
    BPL     @positive
    SEC
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
@positive:
    BNE     @far
    LDA     WV_DL
    BPL     @rts
@far:
    LDA     #$7F
    RTS

; Object X's x - Mega Man's, how near on his right (bank $39 $9687, in place of LDA $0486,X /
; SEC / SBC $0486; then CMP): both on the original screen, the game's low byte; otherwise in 16
; bits, its low byte when below 256, else $FF.
wide_e_near:
    JSR     wide_mm_apart
    BCS     @wide
    LDA     OBJ_X,x
    SEC
    SBC     OBJ_X
    RTS
@wide:
    SEC                                 ; - (Mega Man's - X's)
    LDA     #$00
    SBC     WV_DL
    STA     WV_DL
    LDA     #$00
    SBC     WV_DH
    BNE     @far
    LDA     WV_DL
    RTS
@far:
    LDA     #$FF
    RTS

; On which side of Mega Man object X is (bank $3B $999B, in place of LDA $0486,X / SEC / SBC
; $0486; then BPL): both on the original screen, the game's low byte; otherwise N the sign of
; the 16-bit difference.
wide_e_side:
    JSR     wide_mm_apart
    BCS     @wide
    LDA     OBJ_X,x
    SEC
    SBC     OBJ_X
    RTS
@wide:
    SEC
    LDA     OBJ_X,x
    SBC     OBJ_X
    LDA     OBJ_XH,x
    SBC     OBJ_XH
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): the scheduler's wait ($C57D, in place of LDA #0 / STA $F2, the frame's work done)
; reports the camera $57:$56 to Zaxnes while Mega Man is in play (slot 0 running his script, bank
; $38); when the camera moved as far as he did, its fraction is his ($049D).
wide_smooth:
    LDA     WIDE_OPTIONS
    AND     #OPT_SMOOTH
    BEQ     @done
    LDA     OBJ_BANK
    CMP     #MEGAMAN_BANK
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
    LDA     #$00
    STA     FRAME_DONE
    RTS

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $8000, error, "widescreen code past the 10 KiB window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Mega Man 6 (USA) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Mega Man 6 (USA).nes> [out.bps]
       python -I tools/build.py <Mega Man 6 (USA).nes> --pack <out.zxpk>

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank whose first 10 KiB the widescreen extension's PRG window shows at $5800-$7FFF (Zaxnes
   opens it at power-on for this patch: bank 32, page 0; the hack keeps it over $6000-$7FFF).
2. Lays the PRG-ROM out as 68 banks of 8 KiB: the game's 64 where they were, the hack's 16 KiB as
   banks 64-65, and the game's fixed banks 62 and 63 again as banks 66 and 67, the ones MMC3
   fixes at $C000 and $E000 (Zaxnes' MMC3 takes the last two banks, whatever their count).
3. Writes the hooks into the game's banks, each checked against the bytes it replaces (those of
   the fixed banks into both their copies).
4. Writes build/mm6wide.nes (header: 34 PRG banks of 16 KiB) and, if asked, the BPS patch (data
   without iNES header; the game's banks copied come from the player's ROM).

With --pack, steps 2 to 4 give way to a Zaxnes hack pack, format 2, written by Zaxnes'
shared builder (tools/hackpack.py of Zaxnes, its folder in the environment variable
ZAXNES_TOOLS): NTSC, MMC3 and MMC5, the code assembled with -D PACK for $2000 (the zone fantôme,
the extension at $3000-$3FFF; its used part), and the hooks as a 16 KiB bank and a CPU address
each, the ROM keeping its size; the NMI's hook left out (the settings are made from
wide_frame_start). The damage hook is a component of its own, "invincible" (`JMP $8F95`), applied
by Zaxnes while that option is on, with or without the widescreen; every other hook is the
"widescreen" component, in two groups, "core" (Base: the sprites) and "enemies" (Enemies in the
margins: their spawns, sleep, reserve and life in the margins), each with checks of the game's
code the hack relies on. Rockman 6 (Japan) gets a pack of its own (-D JAPAN: its fixed banks'
code 4 bytes later from $D0D9 to $FA8A).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCES = {0x988798A8: 'mm6wide'}
JAPAN_CRC = 0x2D664D99          # Rockman 6 (Japan): its fixed banks' code moved; a pack only
# Rockman 6 (Japan): its fixed banks' code 4 bytes later from $D0D9 to $FA8A (and 6 bytes earlier
# from $CD2B to $D0D9: none of the hack's places), and the bytes of the banked hook that calls into
# it (its JSR's target moved).
JAPAN_SHIFT = (0xD0D9, 0xFA8A, 4)
JAPAN_ORIGINAL = {(0x3A, 0x81C4): '20 94 e5'}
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


def japan(address):
    """Where Rockman 6 (Japan) has the USA's place of its fixed banks."""
    start, end, delta = JAPAN_SHIFT
    return address + delta if start <= address < end else address


def hooks(sym, moved=lambda address: address):
    """The patches: (bank, address, original bytes, new bytes); banks 62 and 63 are the fixed
    ones ($C000, $E000), the others are seen at $8000. moved: where the build has a place of the
    fixed banks the hooks jump to."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The NMI: the extension's settings (the pack has no wide_nmi: it leaves this hook out,
    # NMI_HOOK).
    put(62, 0xC01F, 'a5 fb 8d 00 a0', jsr(sym.get('wide_nmi', 0)))
    # Sprites: the frame's first, an object's place, its sprite loop, the rest of OAM hidden.
    put(63, 0xE1DD, 'a9 00 85 8c', jsr(sym['wide_frame_start']))
    put(62, 0xD1D4, 'a9 00 85 8c', jsr(sym['wide_frame_start']))
    # The energy bars always before the objects (the game takes turns, to flicker when OAM is
    # full; with the second page nothing is left over).
    put(62, 0xD1D8, 'a5 f3 29 01 f0 0e', jmp(moved(0xD1EC)))
    put(63, 0xE24B, 'bd b7 03 29 01 d0 17 bd b4 04 d0 12 bd 86 04 38 e5 f7 c9 04 90 08 85 00',
        jsr(sym['wide_place']) + bytes([0xB0, 0x19]))          # BCS $E269
    put(63, 0xE315, 'a6 8c a0 00 6c 08 00', jmp(sym['wide_sprites']))
    put(63, 0xE26D, 'a6 8c a9 f0', jmp(sym['wide_hide_rest']))
    # The test "on the screen" the scripts remove objects with, the object loop (sleeping
    # enemies).
    put(63, 0xE485, 'bd cb 04', jmp(sym['wide_on_screen']))
    put(63, 0xE43A, 'bd a0 03', jsr(sym['wide_think']))
    # The stage list's spawns (two walks), an entry's spawn (each walk its kind), a list enemy's
    # spawn. The window's last STA $01 ($8138) stays: bank $3B calls it (JSR $8138: $01 = A, then
    # the original's walk).
    put(0x3A, 0x8120, 'a5 56 18 69 fe 85 02 a5 57 69 00 85 03 a5 56 18 69 08 85 00 a5 57 69 00',
        jmp(sym['wide_spawns']))
    put(0x3A, 0x81A7, '98 29 07 aa', jsr(sym['wide_spawn_filter']))
    put(0x3A, 0x81EA, 'a9 00 9d b4 04', jsr(sym['wide_spawned']))
    # The reserve: a list entry waiting there gets no slot; the game emptying its slots empties it.
    put(0x3A, 0x81C4, '20 90 e5', jsr(sym['wide_free_slot']))
    put(62, 0xD6FD, 'ca d0 f3 60', jmp(sym['wide_slots_cleared']))
    # The hit test's x in 16 bits (two objects 257 to 511 pixels apart, which only the margins
    # hold, touched), then BNE $F7A4 (no hit).
    put(63, 0xF761, 'a5 01 e5 05 30 08 d0 3b', jsr(sym['wide_hit_dx']) + bytes([0xD0, 0x3E]))
    # The aim (direction from an object to Mega Man) on the distance's low byte: 255 past it.
    put(63, 0xF8E4, 'a5 09 e5 0c a5 01', jsr(sym['wide_aim_dx']))
    # Behaviours measuring Mega Man's distance on the low bytes: in 16 bits off the original
    # screen.
    for bank, address in ((0x29, 0x913F), (0x29, 0x9A7F), (0x30, 0x9353)):
        put(bank, address, '38 ad 86 04 fd 86 04 10 04 49 ff 69 01', jsr(sym['wide_mm_adx']))
    put(0x39, 0x9687, 'bd 86 04 38 ed 86 04', jsr(sym['wide_e_near']))
    put(0x3B, 0x999B, 'bd 86 04 38 ed 86 04', jsr(sym['wide_e_side']))
    # Smooth scrolling (a component of its own): the camera reported at the scheduler's wait.
    put(62, 0xC57D, 'a9 00 85 f2', jsr(sym['wide_smooth']))
    # Invincibility: Mega Man's damage.
    put(0x38, 0x8F72, 'a5 a2 d0 1f a5 96 d0 1b', jsr(sym['wide_hurt']) + bytes([0xD0, 0x1E]))  # BNE $8F95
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


# The pack (--pack): the hooks at their one place (no bank added, the fixed banks where the game
# has them), by component; the damage test is the "invincible" component's, a jump past the
# damage that needs none of the hack's code.
INVINCIBLE_HOOK = (0x38, 0x8F72)


# The NMI's hook: the BPS build's only (the pack makes its settings from wide_frame_start).
NMI_HOOK = (62, 0xC01F)

# The hooks of the group "enemies" (the test "on the screen", the object loop's sleep, the stage
# list's spawns and an entry's, the reserve's slots); the others but the invincibility's are the
# "core" (the sprites).
ENEMIES = {(63, 0xE485), (63, 0xE43A), (0x3A, 0x8120), (0x3A, 0x81A7), (0x3A, 0x81EA),
           (0x3A, 0x81C4), (62, 0xD6FD), (63, 0xF761), (63, 0xF8E4), (0x29, 0x913F), (0x29, 0x9A7F),
           (0x30, 0x9353), (0x39, 0x9687), (0x3B, 0x999B)}

# The smooth scrolling's hook: a component of its own ("smooth_scroll"), with or without the
# widescreen.
SMOOTH_HOOK = (62, 0xC57D)

# The game's code the hack's code relies on, by group: (8 KiB bank, address, length), checked by
# Zaxnes to be the reference ROM's bytes. Core: the end of the loop hiding the rest of OAM (what
# wide_hide_rest returns to). Enemies: the list's walk, the bank switch, a free slot, the loop
# emptying the slots, an object's sprites (the reserve's). Invincible: the damage routine's RTS.
CHECKS = {
    'core': [(63, 0xE27A, 9)],
    'enemies': [(0x3A, 0x813A, 6), (62, 0xCBC0, 15), (63, 0xE590, 8), (62, 0xD6F3, 10),
                (63, 0xE2A9, 8)],
    'invincible': [(0x38, 0x8F95, 1)],
}


def pack(data, out, japanese=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    code, sym = assemble(['PACK'] + (['JAPAN'] if japanese else []))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    moved = japan if japanese else (lambda address: address)

    def place(bank, address):
        """The format's place of the build's (bank, address): a 16 KiB bank, the 8 KiB bank's
        half of it in the address."""
        if bank in FIXED:
            address = moved(address)
        return bank // 2, (address & ~0x2000) | ((bank & 1) << 13)

    name = 'Rockman 6 (Japan)' if japanese else 'Mega Man 6 (USA)'
    pack = hackpack.Pack(f'{name} widescreen', code[:used], region='ntsc', mappers=(4, 5))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'invincible': pack.component('invincible').group('invincible', label='Invincible',
                                                         label_fr='Invincible'),
        'smooth_scroll': pack.component('smooth_scroll').group(
            'smooth_scroll', label='Smooth scrolling (from game RAM)',
            label_fr='Défilement lissé (RAM du jeu)'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    for bank, address, original, new in hooks(sym, moved):
        if (bank, address) == NMI_HOOK:
            continue
        if japanese and (bank, address) in JAPAN_ORIGINAL:
            original = bytes.fromhex(JAPAN_ORIGINAL[(bank, address)])
        at = bank * BANK_SIZE + ((moved(address) if bank in FIXED else address) & (BANK_SIZE - 1))
        assert data[at:at + len(original)] == original, \
            f'bank {bank:02X} ${address:04X}: not the expected bytes in {name}'
        if (bank, address) == INVINCIBLE_HOOK:
            # JMP $8F95: past the damage.
            groups['invincible'].hook(*place(bank, address), original, jmp(0x8F95))
        elif (bank, address) == SMOOTH_HOOK:
            groups['smooth_scroll'].hook(*place(bank, address), original, new)
        else:
            group = groups['enemies' if (bank, address) in ENEMIES else 'core']
            group.hook(*place(bank, address), original, new)
    assert len(groups['invincible'].hooks) == 1
    assert len(groups['smooth_scroll'].hooks) == 1
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, 32 * 0x4000)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, {len(groups["core"].hooks)} + '
          f'{len(groups["enemies"].hooks)} hooks), pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:header + PRG_SIZE + CHR_SIZE])
    crc = zlib.crc32(data)
    name = SOURCES.get(crc)
    assert name or crc == JAPAN_CRC, 'not Mega Man 6 (USA) or Rockman 6 (Japan)'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], crc == JAPAN_CRC)
        return
    assert name, 'Rockman 6 (Japan): a pack only (--pack)'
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
