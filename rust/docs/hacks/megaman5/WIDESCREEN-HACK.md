# Mega Man 5 (USA): the widescreen hack

This document describes completely the modification of *Mega Man 5 (USA)* that Zaxnes ships as a
built-in patch, the advanced mode of its widescreen. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces: with them the ROM
can be rebuilt identically.

The background of the margins is not the hack's work: the emulator's Mega Man 5 margin decoder
reads the stage layout in PRG-ROM (see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md),
section 4); it widens the game on its own, the simple mode. The hack does the objects: enemies that
spawn, live and show in the margins (asleep there until they reach the original screen with the
option `margin_freeze`), Mega Man's weapons that fly on into the margins and hit them there, the
way the Mega Man 4 hack does them; and, a component of its own, the camera reported to Zaxnes for
its smooth scrolling.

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
| Source ROM | *Mega Man 5 (USA)*, MMC3 (mapper 4), 256 KiB PRG (32 banks of 8 KiB, banks 30 and 31 fixed at `$C000` and `$E000`), 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `3EDCF7E8` |
| Target data | CRC-32 `B1F3DB49` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | PRG grown to 288 KiB (36 banks of 8 KiB): the game's banks 0-31 where they were, the hack's code as banks 32-33 (16 KiB bank 16), the fixed banks copied to banks 34 and 35 (Zaxnes' MMC3 fixes the last two banks, whatever their count); hooks in banks `$1B`, `$1C`, 30 and 31 (both copies of the fixed banks) |
| Patch | `megaman5-usa-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header; the fixed banks' copies and the CHR-ROM are SourceCopy, the added banks never read from the source, no game data in the patch |

The code runs from the widescreen extension's PRG window at `$5800-$5FFF`, which Zaxnes opens on
bank 32, page 0 at power-on for this patch (`boot_window`): the game has no free room for code that
would unlock the extension. The window is not laid over `$6000-$7FFF` (`$5007` bit 4 off once the
hack has set it): the game's board may have PRG-RAM there. The game only ever selects banks below
32, so the added banks never show at `$8000` or `$A000`.

---

**Hack pack.** Zaxnes ships this hack as hack packs, format 2, written by Zaxnes' shared
builder (`hackpack.py`; `tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set to
Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md` 7.1):
`rust/crates/zax-nes/patches/megaman5-usa-widescreen.zxpk`, which Rockman 5 (Japan) takes too (its
code is the USA's where the hack hooks and calls), and from the European ROM
`megaman5-europe-widescreen.zxpk` (`-D EUROPE`: its fixed banks' code 2 bytes earlier from `$C100`,
`EUROPE_MOVED`, and the two banked hooks that call into it with their own bytes), PAL.
`src/wide.s` is assembled with `-D PACK` for `$2000`: the zone fantôme, which Zaxnes shows to
instruction fetches only from power-on, the extension unlocked (the code reads no data of its own);
its registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the
cartridge's). The pack leaves the game's NMI alone: the extension's settings are made from
`wide_hide_rest` (`$C391`), in the frame's logic, and the NMI's hook is the BPS build's only. Each
hook is a 16 KiB bank and a CPU address with the game's bytes it replaces, checked and applied by
Zaxnes; the ROM keeps its size (no bank added, nothing moved or copied). MMC3 and MMC5. The
widescreen is in two groups: "core" (Base: the sprites, their 16-bit x, the second page, the
energy bars, the collisions of the objects off the screen, the weapons' hits in the margins) and
"enemies" (Enemies in the margins, needing it: the spawn window and its list entries, a list
enemy's spawn, the sleeping enemies),
with checks of the game's code the hack relies on: the end of the loop hiding the rest of OAM
(`$C396`, its routine's return), the end of a list enemy's spawn (`$EA1E`) and the spawner's passes
done (`$98F2`, `$98BD` of bank `$1B`). Over the 442 ROMs of the game, 419 take a whole pack. The
option "Invincible" is a component of its own (`LDA #$02 / SEC` in place of the touch test's
`JSR`), applied with or without the advanced mode; so is "Smooth scrolling" (`smooth_scroll`: the
play loop's wait, `$DF47`, Europe `$DF45`, calls `wide_smooth` in the zone, which Zaxnes opens for
any component of the pack). The BPS patch described here is kept to
compare.

## 2. What the game does, and what changes

As Mega Man 3's and 4's, the game runs as tasks under a scheduler; it waits for one to wake at
`$FEAE`-`$FEC3` (Zaxnes' idle loop for this patch). Each frame `$DF0C` hides all of OAM (`$C38F`),
then draws the objects (`$DF9E`, each through `$DFC3`) and the energy bars (`$E27E`), the next
sprite's offset in `$9F`. The NMI only updates the screen for a frame the game finished (`$95`
clear); otherwise it is a lag frame.

Objects: 24 slots, `$0300` type (0 free), `$0330`/`$0348` x pixel / screen, `$0378`/`$0390` y,
`$0438` the stage list's entry an enemy came from (`$FF` none), `$0528` drawing flags (bit 7 shown,
which the collisions take; bit 3 kept 48 pixels off the screen). Slot 0 is Mega Man, 1-7 his
weapons and the like, 8-23 the enemies. The camera is `$F9:$FC`; the section being played is
`$2A + 1` screens, the camera on its screen `$2B`; `$AC` bit 0 the camera's last move (right).
The stage list (bank `$1B`, the stage's data at `$A000`) is entries sorted by place: screen
`$AA00`, x `$AA80`, y `$AB00`, type `$AB80` (types `$C0` and up: palettes and the like); `$AD` and
`$AE` the next entries right and left of the spawn window (`$03:$02` to `$05:$04`).

| Game routine | Original | Hack |
|---|---|---|
| spawn window (bank `$1B` `$988A`) | entries between the camera and camera + 255 are taken | between camera - M and camera + 255 + M, within the section |
| an entry of the list (bank `$1B` `$990C`) | another type (`$C0` up) or an enemy | another type still waits for the original window, camera to camera + 255; until then the pass stops on it (the entries past it wait too) |
| a list enemy's spawn (bank `$1B` `$9A12`) | | with the option `margin_freeze` (off by default, the common default), it sleeps when its place is off the original screen; without, it lives at once |
| object loop (bank `$1C` `$8004`, `LDY $0300,X / BEQ` next) | runs every object's routine, then an enemy's collisions (slots 5 up) | an enemy asleep is skipped (routine and collisions) while off the original screen; on it, it wakes for good |
| an object's place (`$DFCB`, in `$DFC3`) | an object whose x - camera is off the screen is removed (or, bit 3, kept unseen up to 48 pixels away; some types kept) | the same for slot 0 (Mega Man); an enemy shows while its x - camera is within `[LO, HI)`, Mega Man's weapons and helpers (slots 1-7) within `[LO', HI')` |
| an object's sprites (`$E19B`) | x = 8-bit screen x + signed offset (mirrored when flipped), the sprite hidden when it carries; the loop stops when OAM is full | 16-bit x, shown within `[-M, 256 + M)`, its high byte to `$5100 + 4 n` (or `$5400 + 4 n`), its flags to `$5101 + 4 n` (`$5401 + 4 n`: bit 0 for a sleeping enemy in a margin with `margin_freeze_tint`, Zaxnes draws it grey); the loop goes on to the extension's second page (`$5300`) when the first is full, and stops when both are; the flips as the original |
| energy bars (`$E2A1`) | write to OAM from `$9F` | write to the page in use |
| OAM hidden (`$C391`) | from offset X to the end | the same, then the second page and every high byte and flags byte, back to the first page |
| Mega Man's touch (`$EF95`, in the touch test `$EF87`) | an object shown (`$0528` bit 7) | an object off the original screen is not shown for it: nothing in a margin touches Mega Man |
| his weapons' hits (`$F002`, in `$EFF8`: enemy X against the weapons of slots 1-3, `$F02B`-`$F063`) | an enemy shown; the test in 16 bits (`$0330`/`$0348` apart, high byte 0, then the hit box) | an enemy (slots 8 up) shown in a margin can be hit while the weapons reach the margins (`megaman_attacks_4_3` off); the game's own test, which is already 16-bit, does the rest: the same test whether the objects are on the screen or not (no 8-bit screen x is compared, nothing to widen) |
| the play loop's wait (`$DF47`, `JSR $FF22`; component `smooth_scroll`) | | the camera `$F9:$FC` reported at `$37F0`-`$37F3` (status `$03` last) while Mega Man is in play (`$0300` not 0); when the camera moved as far as he did this frame, its fraction is his (`$0318`); then the game's call |
| an enemy's touch (bank `$1C` `$8092`, `JSR $EF87`) | | none with the option "Invincible" |

`LO = max(-M, section start - camera)`, `HI = min(256 + M, section end - camera)`; M is the margin
(`WV_MOBJ`: 0 with `margin_enemies` off); `LO'`, `HI'` the same with the weapons' margin
(`WV_MWEAP`: M, 0 with `megaman_attacks_4_3` on). Mega Man (slot 0) keeps the original limits.

Awake in a margin (the default), an enemy runs as on the screen: the game keeps every object's x
in the level (`$0330`/`$0348`), its moves (`$E8E4`, `$E90C`, `$EF15`), its background collisions
(the stage layout by level x) and its distance to Mega Man (`$EF3A`: 16-bit, `ORA` of both bytes)
work there unchanged; the few 8-bit screen x tests of the game (bank 5 `$81D1`, bank `$0A`
`$851D`/`$85DE`, bank `$1D` `$9749`, bank `$1B` `$985D`) are bosses' and Mega Man's, on the
original screen. An object the game keeps off
the screen is drawn with the low byte of its screen x alone, as the original (Mega Man while the
game scrolls to another section). With M = 0 every routine does exactly what
the code it replaces does.

Margin: `M = min($5002, 248)` (248: the widest the extension's 8-bit registers carry; sprites show
that far with `$5007` bit 1).

CPU time: 64 lines of overclock (`$5006`) pay for the hack's work and the enemies of the margins;
255 with the option "No slowdown" (on by default). Measured on Charge Man's stage (500 frames,
holding right and jumping, counted with a temporary trace of the NMI's updates): the hack at a
margin of 0 without overclock (the original's work and the hooks') runs late 50 frames; at a
128-pixel margin with 64 lines 23, with 255 none. Since 2026-12-23 (enemies awake in the margins,
weapons there), on Napalm Man's stage (stage select up-right, 4000 frames holding right, jumping
and firing, Invincible on; the frames where `$9D` did not advance while Mega Man is in play): the
original 169, the hack with "No slowdown" 38 whatever the options (frames the game does not draw
in, the same in the original's count), without it 544 (enemies awake, the default), 339 (asleep,
`margin_freeze`), the pack before 171.

The game's state depends on its CPU time: the NMI cuts into the task running (`$C12B`, where it
was kept in `$E8`/`$E9`), and the random number `$E4`-`$E7` and the palette animation (`$05F8`)
come out one step apart; so the same inputs give another game a few frames in as soon as the
hack's code is a few cycles longer (not studied further) (the
pack before with 40 `NOP`s added to its settings differs from itself after 10 frames, as this one
does). With `margin_freeze` and `megaman_attacks_4_3` on the hack does what the pack before did;
over that run the counts of enemies outside the screen and of their moves are the same within
that noise (3271 / 1703 against 3268 / 1700, and 3266 / 1698 with the `NOP`s).

## 3. The extension

Set every frame the NMI updates the screen (`$C01A`, `LDA $FA / STA $A2` becomes `JSR wide_nmi /
NOP`, which writes `$5003 = M`, `$5004 = $5005 = 0` (the nametable columns are hidden: the decoder
draws the background), `$5007 = $0E` (sprites free of those extents, second sprite page, high bytes
kept from one page to the next: the pages and their high bytes are rebuilt together from `$C391`
every frame), `$5006 = 64` (255 with "No slowdown"), then does the replaced instructions).

Variables (extension RAM, `$3200` up in the pack): `WV_M $5200`, the live range `WV_LO $5201`/`$5202` and `WV_HI
$5203`/`$5204` (signed 16-bit), the object's screen x `WV_S $5205`/`$5206`, scratch `WV_T0 $5207`,
`WV_PAGE $5209` (bit 7: the second page is in use), `WV_FULL $520A` (both pages full), `WV_Y $520C`
(the sprite's y), `WV_MOBJ $520D` and `WV_MWEAP $520E` (the margins of the enemies and of the
weapons, from the options), `WV_MS $520F` (the object's at hand), `WV_FREEZE_ON $5210`,
`WV_TINT_ON $5211` (options), `WV_TINT $5212` (the flags of the object's sprites), `WV_CAM_PREV
$5213`, `WV_PX_PREV $5214` (the camera and Mega Man last frame, the smooth scrolling),
`WV_DORMANT $5220 + slot` (the list entry of an enemy asleep, `$FF` awake: a slot another object
took since is awake).

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Banks 30 and
31 are the fixed ones (`$C000`, `$E000`), written into both their copies (30 and 34, 31 and 35);
banks `$1B` and `$1C` run at `$8000`.

| Address | Replaces | With |
|---|---|---|
| `$C01A` | `LDA $FA / STA $A2` | `JSR wide_nmi` |
| `$C391` | `LDA #$F8 / STA $0200,X` (head of the loop hiding OAM) | `JMP wide_hide_rest` |
| `$DFCB` | `LDA $0330,X / SEC / SBC $FC / STA $13 / LDA $0348,X / SBC $F9 / BEQ $DFF9` | `JSR wide_place / BEQ $DFF9` |
| `$E19B` | `LDX $9F / BEQ $E1FF` (head of an object's sprite loop) | `JMP wide_draw_loop` |
| `$E2A1` | `LDX $9F / BEQ $E2DE` (head of the energy bars' sprites) | `JMP wide_bars` |
| `$EF95` (Europe `$EF93`) | `LDA $0528,X` | `JSR wide_touchable` |
| `$F002` (Europe `$F000`) | `LDA $0528,X` | `JSR wide_hittable` |
| `$DF47` (Europe `$DF45`; component `smooth_scroll`) | `JSR $FF22` (the play loop's wait) | `JSR wide_smooth` |
| bank `$1B` `$988A` | `CLC / LDA $FC / STA $02 / ADC #$FF / STA $04 / LDA $F9 / STA $03 / ADC #0 / STA $05` | `JSR wide_spawn_window` |
| bank `$1B` `$990C` | `LDA $AB80,Y / CMP #$C0 / BCS $9916` | `JSR wide_entry / BCS $9916` |
| bank `$1B` `$9A12` | `JSR $EA1E` | `JSR wide_spawned` |
| bank `$1C` `$8004` | `LDY $0300,X` | `JSR wide_think` |
| bank `$1C` `$8092` | `JSR $EF87` | `JSR wide_touch` |

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` every frame, the hack reads them there (`WIDE_OPTIONS`).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, `MOBJ = 0`: enemies spawn, live and are removed at the original edges (the background of the margins stays), and the weapons keep the original screen |
| 1 | `invincible` | Invincible | off | a testing aid: no enemy touch hurts Mega Man or knocks him back (pits and spikes still kill) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own (with or without the widescreen): the camera reported at the play loop's wait (`$DF47`, section 2) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | on: an enemy of the list that spawns in a margin sleeps until it reaches the original screen (the hack's behaviour until 2026-12-23) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | the sleeping enemies' sprites flagged (bit 0 at `$5101 + 4n`, `$5401 + 4n` on the second page): Zaxnes draws them grey |
| 7 | `megaman_attacks_4_3` | Mega Man's attacks limited to 4:3 / Attaques de Mega Man limitées au 4:3 | **off** (the common default) | off: his weapons and helpers (slots 1-7) live within the margins and hit the enemies there (never Mega Man's touch); on, they keep the original limits |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `MEGAMAN5_OPTIONS`; the
layout of Mega Man 2's); the ROM does not depend on them being set (all 0 is the hack without
enemies in the margins, 64 lines).

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Mega Man 5 (USA).nes" build/mm5wide.bps
```

assembles `src/wide.s` for `$5800` (one 16 KiB bank, the code within its first 2 KiB, `-g`, labels
from `ld65 -Ln`), lays the PRG out in 36 banks of 8 KiB, writes the hooks, `build/mm5wide.nes` and
the BPS patch (`tools/make_bps.py`: the fixed banks' copies and the CHR-ROM are SourceCopy from the
player's ROM, the added banks and the hooks TargetRead). `WIDE_SKIP=<hex addresses>` leaves hooks
out, for testing.

## 7. Limits

* No sprite in the vertical margins: the extension carries a high byte for x only.
* With `margin_freeze`, an enemy asleep in a margin hangs where its entry puts it until the
  original screen reaches it.
* Weapons flying on into the margins live longer: the buster's three shots (slots 1-3) are in use
  longer, so Mega Man fires a little less often while they are out.
* Near another entry of the stage list (a palette change and the like), the enemies past it spawn
  at the original edge.
* The overclock removes lag frames, so a replay of the original's inputs frame for frame may drift
  from the original (any change of the CPU time does, see section 2).
* Without "No slowdown", awake enemies in the margins make the game run late more often than the
  hack before (544 frames of 4000 against 171, section 2).
* Mega Man's standing on objects (`$ED8F`, `$EDF6`, both through `$EE4F`) and his touch and his
  weapons' hits (`$EF87`, `$EFF8`) take the objects' x apart in 16 bits (its high byte must be 0),
  so an object 256 pixels away is never under him nor touching him: no 8-bit screen x test of Mega
  Man against an object was found to widen (the few `SBC $FC` of the game are bosses' and the
  camera's).

---

## Appendices

### A. `src/wide.s`

```asm
; Mega Man 5 (USA): the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added to the game (PRG bank 16 of 18 in 16 KiB units: the game's
; 8 KiB banks 0-31 stay where they were and its two fixed banks are copied to banks 34 and 35, the
; ones MMC3 fixes at $C000 and $E000); the widescreen extension's PRG window shows its first 2 KiB
; at $5800-$5FFF, Zaxnes opening it at power-on (the patch's boot window: bank 16, page 0). The
; window is not laid over $6000-$7FFF ($5007 bit 4 off): the game may have PRG-RAM there. The game
; reaches the code through hooks in its own (tools/build.py). The background of the margins is
; Zaxnes' margin decoder's work; the hack does the objects, the way the Mega Man 4 hack does them:
;
;  * an enemy of the stage's list (object slots 8-23) spawns when it comes within the margin of
;    the screen, and lives and shows until it leaves it, all within the section being played
;    (option margin_enemies, bit 0; off, enemies keep the original edges);
;  * one that spawns in a margin lives there at once; with the option margin_freeze it sleeps
;    there instead: it shows (in grey with margin_freeze_tint) but does not move until it comes
;    onto the original screen; awake, it stays awake;
;  * the list's other entries (types $C0 and up: palettes and the like) still wait for the
;    original screen;
;  * every object's sprites get the high byte of their 16-bit x, and the sprites that no longer
;    fit in the console's 64 go on to the extension's second page instead of being dropped;
;  * an object outside the original screen touches nothing and nothing touches it, but for
;    Mega Man's weapons: they (and his helpers, slots 1-7) live within the margins too and hit
;    the enemies there (the game's hit tests are 16-bit), unless the option megaman_attacks_4_3
;    keeps them to the original screen; Mega Man's touch never reaches a margin;
;  * Mega Man (slot 0) keeps the original limits;
;  * the camera is reported to Zaxnes at the end of the play loop's frame (the component
;    smooth_scroll, with or without the widescreen).
;
; With a margin of 0 every routine does exactly what the code it replaces does.
;
; In a Zaxnes hack pack (-D PACK) the code is assembled for $2000 instead: the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, and the code reads no data of its own. Its registers and RAM are
; at $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5: $5000-$5FFF stays
; the cartridge's). The game's NMI is left alone: the settings are made from wide_hide_rest, in the
; frame's logic (a hook in the NMI pushed the game's writes of the vblank later, as in Mega Man 2's
; vertical transitions). Rockman 5 (Japan) has the USA's code where the hack hooks and calls;
; Mega Man 5 (Europe) (-D EUROPE) its fixed banks' code 2 bytes earlier from $C100.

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
OPT_SMOOTH      = $08           ; smooth scrolling: the camera reported (a component)
OPT_FREEZE      = $20           ; an enemy that spawns in a margin sleeps there
OPT_TINT        = $40           ; the sleeping enemies drawn in grey
OPT_ATTACKS_4_3 = $80           ; Mega Man's weapons kept to the original screen
REPORT          = EXT + $7F0    ; the camera report (+1 x, +2 x high, +3 its fraction; status last)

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
WV_MOBJ         = EXT + $20D    ; margin the enemies live in: WV_M, 0 with margin_enemies off
WV_MWEAP        = EXT + $20E    ; margin Mega Man's weapons live in: WV_MOBJ, 0 kept to 4:3
WV_MS           = EXT + $20F    ; margin of the object at hand (wide_inside)
WV_FREEZE_ON    = EXT + $210    ; non-zero: an enemy that spawns in a margin sleeps (option)
WV_TINT_ON      = EXT + $211    ; non-zero: the sleeping enemies in grey (option)
WV_TINT         = EXT + $212    ; the flags of the sprites of the object being drawn
WV_CAM_PREV     = EXT + $213    ; smooth scrolling: the camera's x and Mega Man's, last frame
WV_PX_PREV      = EXT + $214
WV_DORMANT      = EXT + $220    ; + slot: the list entry ($0438 + slot) of an enemy asleep, $FF awake

; The game.
OAM             = $0200
CAM_LO          = $FC           ; the camera's x: pixel and screen
CAM_HI          = $F9
SECTION_LENGTH  = $2A           ; the section being played: $2A + 1 screens, the camera on its
SECTION_SCREEN  = $2B           ; screen $2B
DIRECTION       = $AC           ; bit 0: the camera last moved right
OBJ_TYPE        = $0300         ; + slot: 0 free
OBJ_X           = $0330         ; + slot: x, pixel and screen
OBJ_SCREEN      = $0348
OBJ_ENTRY       = $0438         ; + slot: the stage list's entry an enemy came from ($FF none)
OBJ_DRAW        = $0528         ; + slot: bit 7 shown (the collisions take it), bit 4 in the world
OBJ_X_FRAC      = $0318         ; + slot: x fraction
OAM_NEXT        = $9F           ; where the next sprite goes in OAM
LIST_SCREEN     = $AA00         ; the stage list (bank $1B, the stage's data at $A000): screen,
LIST_X          = $AA80         ; x
LIST_TYPE       = $AB80         ; and type of each entry
WINDOW_LEFT     = $02           ; the spawner's window: camera ($03:$02) to camera + 255 ($05:$04)
WINDOW_RIGHT    = $04

; The game's routines.
.ifdef EUROPE
TOUCH_TEST      = $EF85
SPAWN_SETUP     = $EA1C
.else
TOUCH_TEST      = $EF87         ; Mega Man against object X: carry clear when they touch
SPAWN_SETUP     = $EA1E         ; the end of a list enemy's spawn
.endif
YIELD           = $FF22         ; the task's wait for the next frame (both builds)
SPAWN_RIGHT_DONE = $98F2        ; bank $1B: the spawner's pass going right, done
SPAWN_LEFT_DONE = $98BD         ; bank $1B: its pass going left, done

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $5800
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($C01A, in place of LDA $FA / STA $A2, the update of a frame the game finished; the BPS
; build only): the extension's settings for the next frame.
.ifndef PACK
wide_nmi:
    JSR     wide_settings
    LDA     $FA
    STA     $A2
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
    BEQ     @weapons                    ; Mega Man's weapons too, unless kept to 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     @weapons
@reach:
    LDA     WV_MOBJ
@weapons:
    STA     WV_MWEAP
    LDA     WIDE_OPTIONS                ; enemies asleep in the margins, in grey (options)
    AND     #OPT_FREEZE
    STA     WV_FREEZE_ON
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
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

; Whether object X lives: carry clear when its screen x (WV_S, set) is within
;   [max(-M, section start - camera), min(256 + M, section end - camera)), M = WV_MS (set).
wide_inside:
    SEC                                 ; LO = section start - camera
    LDA     #$00
    SBC     CAM_LO
    STA     WV_LOL
    LDA     #$00
    SBC     SECTION_SCREEN
    STA     WV_LOH
    CLC                                 ; LO + M < 0: LO = -M
    LDA     WV_LOL
    ADC     WV_MS
    LDA     WV_LOH
    ADC     #$00
    BPL     @hi
    SEC
    LDA     #$00
    SBC     WV_MS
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
    SBC     WV_MS
    LDA     WV_HIH
    SBC     #$01
    BMI     @test
    BNE     @cap
    LDA     WV_HIL
    CMP     WV_MS
    BCC     @test
    BEQ     @test
@cap:
    LDA     WV_MS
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
; An object's place ($DFCB, in place of $13 = x - camera and "BEQ on the screen"; then BEQ
; $DFF9): Z set when it shows (the original: on the screen; an enemy: within the margins too),
; carry set when it is right of the camera's screen (the original's test of $DFE3 on an object
; off the screen).
wide_place:
    LDA     #$00                        ; its sprites' flags: none
    STA     WV_TINT
    JSR     wide_screen_x
    LDA     WV_SL
    STA     $13
    LDA     WV_SH
    BEQ     @rts                        ; on the screen
    CPX     #$01                        ; Mega Man: the original
    BCC     @off
    LDA     WV_MWEAP                    ; his weapons and helpers: their margin
    CPX     #FIRST_ENEMY
    BCC     @margin
    LDA     WV_MOBJ                     ; an enemy: theirs
@margin:
    STA     WV_MS
    JSR     wide_inside
    BCS     @off
    LDA     WV_TINT_ON                  ; in a margin; asleep, in grey (option)
    BEQ     @shown
    CPX     #FIRST_ENEMY
    BCC     @shown
    LDA     WV_DORMANT,x
    CMP     #$FF
    BEQ     @shown
    CMP     OBJ_ENTRY,x
    BNE     @shown
    LDA     #$01
    STA     WV_TINT
@shown:
    LDA     #$00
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

; Whether object X can touch Mega Man ($EF95, in place of LDA $0528,X; then BPL: no): not while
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

; Whether enemy X can be hit by Mega Man's weapons ($F002, in place of LDA $0528,X; then BPL: no):
; on the original screen, the game's test; off it, an enemy (slots 8-23) shown in a margin while
; the weapons reach the margins (the game's hit test, $F02B-$F063, is in 16 bits).
wide_hittable:
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @on
    LDA     WV_MWEAP
    BEQ     @no
    CPX     #FIRST_ENEMY
    BCC     @no
@on:
    LDA     OBJ_DRAW,x
    RTS
@no:
    LDA     #$00
    RTS

; ---------------------------------------------------------------------------- ;
; Sleeping enemies (option margin_freeze). An enemy of the stage list that spawns in a margin
; shows but does not move until it comes onto the original screen; from then on it lives as the
; original does, margins included. Without the option it lives at once.

; The end of a list enemy's spawn (bank $1B $9A12, in place of JSR $EA1E; X the slot): it sleeps
; when it spawned off the original screen, with the option.
wide_spawned:
    JSR     SPAWN_SETUP
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @awake
    LDA     WV_FREEZE_ON
    BEQ     @awake
    LDA     OBJ_ENTRY,x
    JMP     @set
@awake:
    LDA     #$FF
@set:
    STA     WV_DORMANT,x
    RTS

; The object loop (bank $1C $8004, in place of LDY $0300,X; then BEQ: next slot): an enemy asleep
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
; The spawn window (bank $1B $988A, in place of $03:$02 = camera, $05:$04 = camera + 255): the
; stage list (entries sorted by place) spawns the enemies between camera - M and camera + 255 + M,
; within the section being played (M = WV_MOBJ: 0 with margin_enemies off).
wide_spawn_window:
    SEC                                 ; left = camera - M
    LDA     CAM_LO
    SBC     WV_MOBJ
    STA     WINDOW_LEFT
    LDA     CAM_HI
    SBC     #$00
    STA     WINDOW_LEFT+1
    BCC     @first                      ; before the level
    LDA     CAM_HI                      ; the section's first screen
    SEC
    SBC     SECTION_SCREEN
    STA     WV_T0
    LDA     WINDOW_LEFT+1
    CMP     WV_T0
    BCS     @right
@first:
    LDA     #$00                        ; before the section: its start
    STA     WINDOW_LEFT
    LDA     CAM_HI
    SEC
    SBC     SECTION_SCREEN
    STA     WINDOW_LEFT+1
@right:
    CLC                                 ; right = camera + 255 + M
    LDA     CAM_LO
    ADC     #$FF
    STA     WINDOW_RIGHT
    LDA     CAM_HI
    ADC     #$00
    STA     WINDOW_RIGHT+1
    CLC
    LDA     WINDOW_RIGHT
    ADC     WV_MOBJ
    STA     WINDOW_RIGHT
    LDA     WINDOW_RIGHT+1
    ADC     #$00
    STA     WINDOW_RIGHT+1
    LDA     CAM_HI                      ; the section's last screen
    SEC
    SBC     SECTION_SCREEN
    CLC
    ADC     SECTION_LENGTH
    STA     WV_T0
    LDA     WINDOW_RIGHT+1
    CMP     WV_T0
    BCC     @rts
    BEQ     @rts
    LDA     #$FF                        ; past the section: its last pixel
    STA     WINDOW_RIGHT
    LDA     WV_T0
    STA     WINDOW_RIGHT+1
@rts:
    RTS

; An entry of the list (bank $1B $990C, in place of LDA $AB80,Y / CMP #$C0; then BCS: not an
; enemy; Y the entry): one of the other types (palettes and the like) still waits for the original
; window, camera to camera + 255; until then neither it nor the entries past it are taken (back
; to the end of the spawner's pass, the pass's index left on it).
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
    PLA                                 ; out of this routine and the spawn routine ($990A)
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

; $C391, in place of the loop that hides the sprites from offset X: that, then the second page and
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
    STA     WIDE_SPRHI+1,x              ; and their flags (the grey of the sleeping enemies)
    STA     EXTRA_SPRHI,x
    STA     EXTRA_SPRHI+1,x
    LDA     #$F8
    STA     EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE     @both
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

; The sprite loop of one object ($E19B, in place of LDX $9F / BEQ: OAM full), the original's, on
; the page in use, the x in 16 bits: a sprite whose x is past the margins is hidden; one in a
; margin gets the high byte of its x. Y the index in the tile list ($02) and the position list
; ($05), $04 sprites less one, $12 the object's y, $13 and WV_SH its screen x, $10 its flips
; (bit 7 vertical, bit 6 horizontal), $11 its priority.
wide_draw_loop:
    LDA     WV_FULL
    BEQ     :+
    RTS
:   LDX     OAM_NEXT
@sprite:
    INY
    LDA     ($02),y                     ; tile
    PUT     1
    LDA     ($05),y                     ; y offset, mirrored when flipped
    STA     $07
    LDA     $10
    BPL     @y
    LDA     #$F8
    SEC
    SBC     $07
    STA     $07
@y:
    LDA     $12
    CLC
    ADC     $07
    STA     WV_Y
    LDA     $07
    BMI     @up
    BCC     @y_ok
    BCS     @far_y
@up:
    BCS     @y_ok
@far_y:
    JMP     @hide_y
@y_ok:
    LDA     WV_Y
    PUT     0
    INY
    LDA     ($02),y                     ; attributes
    EOR     $10
    ORA     $11
    PUT     2
    LDA     ($05),y                     ; x offset, mirrored when flipped
    STA     $07
    LDA     $10
    AND     #$40
    BEQ     @x
    LDA     #$F8
    SEC
    SBC     $07
    STA     $07
@x:
    LDA     $07                         ; x = S + signed offset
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

; The energy bars ($E2A1, the rest of the routine, in place of LDX $9F / BEQ: OAM full): $00 the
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
    ORA     #$60
    RTS

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1, a testing aid): Mega Man takes no damage.

; Bank $1C $8092, in place of JSR $EF87 (an enemy touches Mega Man): invincible, never.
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
; widescreen): the play loop's wait for the next frame ($DF47, Europe $DF45, in place of
; JSR $FF22, the frame's work done) reports the camera $F9:$FC to Zaxnes while Mega Man is in
; play (slot 0 used); when the camera moved as far as he did, its fraction is his ($0318).
wide_smooth:
    LDA     WIDE_OPTIONS
    AND     #OPT_SMOOTH
    BEQ     @done
    LDA     OBJ_TYPE
    BEQ     @done
    LDA     CAM_LO
    STA     REPORT+1
    LDA     CAM_HI
    STA     REPORT+2
    LDA     CAM_LO                      ; the camera's move this frame
    SEC
    SBC     WV_CAM_PREV
    BEQ     @still
    STA     WV_T0
    LDA     OBJ_X                       ; Mega Man's
    SEC
    SBC     WV_PX_PREV
    CMP     WV_T0
    BNE     @still
    LDA     OBJ_X_FRAC
    JMP     @fraction
@still:
    LDA     #$00
@fraction:
    STA     REPORT+3
    LDA     #$03
    STA     REPORT
    LDA     CAM_LO
    STA     WV_CAM_PREV
    LDA     OBJ_X
    STA     WV_PX_PREV
@done:
    JMP     YIELD

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $6000, error, "widescreen code past the 2 KiB window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Mega Man 5 (USA) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Mega Man 5 (USA).nes> [out.bps]
       python -I tools/build.py <Mega Man 5 (USA).nes> --pack <out.zxpk>

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank whose first 2 KiB the widescreen extension's PRG window shows at $5800-$5FFF (Zaxnes
   opens it at power-on for this patch: bank 16, page 0).
2. Lays the PRG-ROM out as 36 banks of 8 KiB: the game's 32 where they were, the hack's 16 KiB as
   banks 32-33, and the game's fixed banks 30 and 31 again as banks 34 and 35, the ones MMC3
   fixes at $C000 and $E000 (Zaxnes' MMC3 takes the last two banks, whatever their count).
3. Writes the hooks into the game's banks, each checked against the bytes it replaces (those of
   the fixed banks into both their copies).
4. Writes build/mm5wide.nes (header: 18 PRG banks of 16 KiB) and, if asked, the BPS patch (data
   without iNES header; the game's banks copied and the CHR-ROM come from the player's ROM).

With --pack, the layout and the patched ROM give way to a Zaxnes hack pack, format 2, written
by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its folder in the environment variable
ZAXNES_TOOLS): NTSC, MMC3, the code (its used part), and the hooks as a 16 KiB bank and a CPU address
each, the ROM keeping its size.
The invincibility hook is a component of its own, "invincible" (`LDA #$02 / SEC` for the `JSR` of
the touch test: no touch), applied by Zaxnes while that option is on, with or without the
widescreen; so is the smooth scrolling's, "smooth_scroll" (the play loop's wait, $DF47); every
other hook is the "widescreen" component, in two groups ("core", Base, and "enemies").
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCES = {0x3EDCF7E8: 'mm5wide'}
EUROPE_CRC = 0xA4DCF72E         # Mega Man 5 (Europe): its fixed banks' code 2 bytes earlier; a pack only

# Mega Man 5 (Europe): where the USA's places of the fixed banks are, and the bytes of the banked
# hooks that call into them (their JSR's target moved).
EUROPE_MOVED = {0xC391: 0xC38F, 0xC396: 0xC394, 0xDFCB: 0xDFC9, 0xE19B: 0xE199, 0xE2A1: 0xE29F,
                0xEF95: 0xEF93, 0xF002: 0xF000, 0xEA1E: 0xEA1C, 0xDF47: 0xDF45}
EUROPE_ORIGINAL = {(0x1B, 0x9A12): '20 1c ea', (0x1C, 0x8092): '20 85 ef'}
BANK_SIZE = 0x2000
PRG_BANKS = 32
PRG_SIZE = PRG_BANKS * BANK_SIZE
CHR_SIZE = 0x40000
TARGET_BANKS = 36
HACK_BANK = 32
FIXED = (30, 31)
CODE_START = 0x5800
CODE_SIZE = 0x4000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def hooks(sym):
    """The patches: (bank, address, original bytes, new bytes); banks 30 and 31 are the fixed
    ones ($C000, $E000), the others are seen at $8000."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The NMI: the extension's settings.
    # (the pack has no wide_nmi: it leaves this hook out, NMI_HOOK).
    put(30, 0xC01A, 'a5 fa 85 a2', jsr(sym.get('wide_nmi', 0)))
    # Sprites: OAM hidden (and the second page), an object's place, its sprite loop, the energy
    # bars.
    put(30, 0xC391, 'a9 f8 9d 00 02', jmp(sym['wide_hide_rest']))
    put(30, 0xDFCB, 'bd 30 03 38 e5 fc 85 13 bd 48 03 e5 f9 f0 1f',
        jsr(sym['wide_place']) + bytes([0xF0, 0x29]))          # BEQ $DFF9
    put(31, 0xE19B, 'a6 9f f0 60', jmp(sym['wide_draw_loop']))
    put(31, 0xE2A1, 'a6 9f f0 39', jmp(sym['wide_bars']))
    # Collisions: Mega Man's touch not with an object off the original screen; the weapons' hits
    # in a margin while they reach it.
    put(31, 0xEF95, 'bd 28 05', jsr(sym['wide_touchable']))
    put(31, 0xF002, 'bd 28 05', jsr(sym['wide_hittable']))
    # The play loop's wait for the next frame: the camera reported (smooth scrolling, a component
    # of its own).
    put(30, 0xDF47, '20 22 ff', jsr(sym['wide_smooth']))
    # The spawn window, the list's other entries, a list enemy's spawn, the object loop
    # (sleeping enemies).
    put(0x1B, 0x988A, '18 a5 fc 85 02 69 ff 85 04 a5 f9 85 03 69 00 85 05',
        jsr(sym['wide_spawn_window']))
    put(0x1B, 0x990C, 'b9 80 ab c9 c0 b0 03', jsr(sym['wide_entry']) + bytes([0xB0, 0x05]))  # BCS $9916
    put(0x1B, 0x9A12, '20 1e ea', jsr(sym['wide_spawned']))
    put(0x1C, 0x8004, 'bc 00 03', jsr(sym['wide_think']))
    # Invincibility: an enemy's touch.
    put(0x1C, 0x8092, '20 87 ef', jsr(sym['wide_touch']))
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
INVINCIBLE_HOOK = (0x1c, 0x8092)

# The hook of the option "Smooth scrolling": a component of its own too (with or without the
# widescreen).
SMOOTH_HOOK = (30, 0xDF47)


# The NMI's hook: the BPS build's only (the pack makes its settings from wide_hide_rest).
NMI_HOOK = (30, 0xC01A)

# The hooks of the group "enemies" (their spawn window and list entries, a list enemy's spawn, the
# sleeping enemies); the others but the invincibility's are the "core" (the sprites, the
# collisions).
ENEMIES = {(0x1B, 0x988A), (0x1B, 0x990C), (0x1B, 0x9A12), (0x1C, 0x8004)}

# The game's code the hack's code relies on, by group: (8 KiB bank, address, length), checked by
# Zaxnes to be the reference ROM's bytes. Core: the end of the loop hiding the rest of OAM (its
# routine's return: wide_hide_rest returns in its place). Enemies: the end of a list enemy's spawn,
# the spawner's passes done (going right and left).
CHECKS = {
    'core': [(30, 0xC396, 7)],
    'enemies': [(31, 0xEA1E, 8), (0x1B, 0x98F2, 6), (0x1B, 0x98BD, 6)],
}


def pack(data, out, europe=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    code, sym = assemble(['PACK'] + (['EUROPE'] if europe else []))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    def place(bank, address):
        """The format's place of the build's (bank, address): a 16 KiB bank, the 8 KiB bank's
        half of it in the address."""
        if europe and bank in FIXED:
            address = EUROPE_MOVED.get(address, address)
        return bank // 2, (address & ~0x2000) | ((bank & 1) << 13)

    name = 'Mega Man 5 (Europe)' if europe else 'Mega Man 5 (USA)'
    pack = hackpack.Pack(f'{name} widescreen', code[:used], region='pal' if europe else 'ntsc',
                         mappers=(4, 5))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    core = groups['core']
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    smooth = pack.component('smooth_scroll').group('smooth_scroll',
                                                   label='Smooth scrolling (from game RAM)',
                                                   label_fr='Défilement lissé (RAM du jeu)')
    if os.environ.get('MM5_TEST_SMOOTH_IN_INVINCIBLE'):
        smooth = aid                    # a test build only: the hook applied with "Invincible"
    for bank, address, original, new in hooks(sym):
        if (bank, address) == NMI_HOOK:
            continue
        if europe and (bank, address) in EUROPE_ORIGINAL:
            original = bytes.fromhex(EUROPE_ORIGINAL[(bank, address)])
        if (bank, address) == INVINCIBLE_HOOK:
            # LDA #$02 / SEC: A and the flags as wide_touch leaves them.
            aid.hook(*place(bank, address), original, bytes([0xA9, 0x02, 0x38]))
        elif (bank, address) == SMOOTH_HOOK:
            smooth.hook(*place(bank, address), original, new)
        else:
            group = groups['enemies' if (bank, address) in ENEMIES else 'core']
            group.hook(*place(bank, address), original, new)
    assert len(aid.hooks) == (2 if smooth is aid else 1) and len(smooth.hooks) >= 1
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, 16 * 0x4000)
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
    assert name or crc == EUROPE_CRC, 'not Mega Man 5 (USA) or (Europe)'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], crc == EUROPE_CRC)
        return
    assert name, 'Mega Man 5 (Europe): a pack only (--pack)'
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
        moved = [(fixed, fixed + 2 * BANK_SIZE, FIXED[0] * BANK_SIZE),
                 (TARGET_BANKS * BANK_SIZE, TARGET_BANKS * BANK_SIZE + CHR_SIZE, PRG_SIZE)]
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
