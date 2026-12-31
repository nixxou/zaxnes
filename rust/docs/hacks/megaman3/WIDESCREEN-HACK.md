# Mega Man 3 (USA): the widescreen hack

This document describes completely the modification of *Mega Man 3 (USA)* that Zaxnes ships as a
built-in patch, the advanced mode of its widescreen. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces: with them the ROM can be
rebuilt identically.

The background of the margins is not the hack's work: the emulator's Mega Man 3 margin decoder
reads the stage layout in PRG-ROM (see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md),
section 4); it widens the game on its own, the simple mode. The hack does the objects: enemies that
spawn, live and show in the margins (asleep there with an option), Mega Man's weapons that fly on
into them and hit what is there, the way the Mega Man and Mega Man 2 hacks do them; and, a component
of its own, the camera reported for Zaxnes' smooth scrolling.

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
| Source ROM | *Mega Man 3 (USA)*, MMC3 (mapper 4), 256 KiB PRG (32 banks of 8 KiB, banks 30 and 31 fixed at `$C000` and `$E000`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `603AAA57` |
| Target data | CRC-32 `03B61A1F` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | PRG grown to 512 KiB (64 banks of 8 KiB): the game's banks 0-31 where they were, the hack's code as banks 32-33 (16 KiB bank 16), banks 34-61 of `$FF`, the fixed banks copied to banks 62 and 63 (the ones MMC3 fixes); hooks in banks `$1A`, `$1C`, `$1D`, 30 and 31 (both copies of the fixed banks) |
| Patch | `megaman3-usa-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header; the fixed banks' copies and the CHR-ROM are SourceCopy, the added banks never read from the source, no game data in the patch |

The code runs from the widescreen extension's PRG window at `$5800-$5FFF`, which Zaxnes opens on
bank 16, page 0 at power-on for this patch (`boot_window`): the game has no free room for code that
would unlock the extension. The window is not laid over `$6000-$7FFF` (`$5007` bit 4 off once the
hack has set it): the game's board may have PRG-RAM there. The game only ever selects banks below
32, so the added banks never show at `$8000` or `$A000`.

---

**Hack pack.** Zaxnes ships this hack as hack packs, format 2, written by Zaxnes' shared
builder (`hackpack.py`; `tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set to
Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md` 7.1):
`rust/crates/zax-nes/patches/megaman3-usa-widescreen.zxpk`, `rockman3-japan-widescreen.zxpk`
(`-D JAPAN`), and from the European ROM and its Rev 1 `megaman3-europe-widescreen.zxpk`
(`-D EUROPE`) and `megaman3-europe-rev1-widescreen.zxpk` (`-D EUROPE_REV1`), PAL, with their NTSC
twins (`--ntsc`, for the ROMs of that code whose header says NTSC). The other builds have the same
RAM and routines; their fixed banks' sprite code is elsewhere (the Rev 1's hiding of the rest of OAM
too, `$38` bytes further), which `MOVED` gives, and the energy bars' tiles 64 bytes past their
routine (`BAR_TILES`). `src/wide.s` is assembled with `-D PACK` for `$2000`: the zone fantôme,
which Zaxnes shows to instruction fetches only from power-on, the extension unlocked (the code reads
no data of its own); its registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5:
`$5000`-`$5FFF` stays the cartridge's). The pack leaves the game's NMI alone: the extension's
settings are made from `wide_hide_rest` (`$C60A`), in the frame's logic, and the NMI's hook is the
BPS build's only. Each hook is a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked and applied by Zaxnes; the ROM keeps its size (no bank added, nothing moved or copied).
MMC3 and MMC5. The widescreen is in two groups: "core" (Base: the sprites, their 16-bit x, the
second page, the energy bars, the collisions of the objects off the screen, the weapons' hit test
and Mega Man against solid objects in 16 bits) and "enemies" (Enemies in the margins, needing it:
the spawn window, a list enemy's spawn, the sleeping enemies, Mega Man's distance and aim, the
spawner of bank `$1D`), with checks of the game's code the hack relies on: where the hiding of the
rest of OAM goes on (`$C615`), the energy bars' tiles (`$F313`), the end of the weapons' distance
(`$FBEC`), the end of a list enemy's spawn (`$F81B`) and of the aim's distance (`$F905`). The
smooth scrolling is a component of its own, "smooth_scroll" (the play loop's last call, `$CB3A`,
Rev 1 `$CB72`, checked `$FF57`), applied with or without the advanced mode. The Japanese build's
banked hooks of banks `$1C`/`$1D` are elsewhere too (`$85E8` at `$85C6`, `$880C` at `$87EA`,
`$AC2E` at `$ABEC`). Over the
494 ROMs of the game, 268 take a whole pack; the 512 KiB ROM hacks (193 of them, their code
reworked where the hack hooks) take none. The option "Invincible" is a component of its own (`LDA
#$02 / SEC` in place of the touch test's `JSR`), applied with or without the advanced mode. The BPS
patch described here is kept to compare.

## 2. What the game does, and what changes

The game runs as four tasks under a scheduler (`$FEAA`): a task gives the frame back with `$FF21`,
the NMI wakes it the next frame, and the scheduler waits for one to wake (`$FEAD`-`$FEC2`, Zaxnes'
idle loop for this patch). The main task's frame ends with the sprites (`$FF57`: `$97 = 4`, the rest
of OAM hidden, `$C5E9`; then `$F034`, which counts the frame in `$95`, draws the objects one way or
the other every other frame and the energy bars). A frame whose work does not fit is a lag frame:
`$95` does not count it.

Objects: 32 slots, `$0300` flags (bit 7 active), `$0320` routine, `$0360`/`$0380` x pixel /
screen, `$03C0`/`$03E0` y, `$04C0` the stage list's entry an enemy came from (`$FF` none), `$0580`
drawing flags (bit 7 shown, which the collisions take; bit 4 in the world; bit 3 kept 72 pixels off
the screen). Slot 0 is Mega Man, 1-15 his weapons and the like, `$10`-`$1F` the enemies. The camera
is `$F9:$FC`; the section being played is `$2C + 1` screens, the camera on its screen `$2D`. The
stage list (in the stage's bank at `$A000`) is entries sorted by place: screen `$AB00`, x `$AC00`,
y `$AD00`, type `$AE00`; `$9E` and `$9F` the next entries right and left of the spawn window.

| Game routine | Original | Hack |
|---|---|---|
| spawn window (bank `$1A` `$9C00`) | entries between the camera and camera + 255 spawn | between camera - M and camera + 255 + M, within the section |
| a list enemy's spawn (bank `$1A` `$9D07`) | | with "Enemies asleep in the margins" (`margin_freeze`, off by default) it sleeps when its place is off the original screen; off, it lives there at once (the game keeps every object's x in the level, `$0360`/`$0380`, and reads its background there, `$E8D6`) |
| object loop (bank `$1C` `$801F`, `LDA $0300,X / BPL` next) | runs every active object's routine, then an enemy's collisions | an enemy asleep is skipped while off the original screen; on it, it wakes for good. With `margin_freeze_tint`, its sprites are flagged (bit 0 at `$5101 + 4n` / `$5401 + 4n`, from `wide_draw_loop`): Zaxnes draws them grey |
| an object's place (`$F072`, in the sprite routine `$F06B`) | an object (bit 4) whose x - camera is off the screen is removed (or, bit 3, kept unseen up to 72 pixels away) | the same for Mega Man (slot 0); an enemy shows while its x - camera is within `[LO, HI)` (M = `MOBJ`), his weapons and helpers (slots `$01`-`$0F`, Rush included) within it with M = `MWEAP` |
| an object's sprites (`$F22C`) | x = 8-bit screen x + signed offset, the sprite hidden when it carries; the loop stops when OAM is full | 16-bit x, shown within `[-M, 256 + M)`, its high byte to `$5100 + 4 n` (or `$5400 + 4 n`); the loop goes on to the extension's second page (`$5300`) when the first is full, and stops when both are |
| energy bars (`$F2D3`) | write to OAM from `$97` | write to the page in use |
| the rest of OAM hidden (`$C60A`) | from offset X to the end | the same, then the second page and every high byte, back to the first page |
| collisions (`$FAEC` Mega Man against an object) | an object shown (`$0580` bit 7) | an object off the original screen never touches Mega Man |
| his weapons against an enemy (`$FBAF`, shown; `$FBD9` the distance across) | an enemy shown; `|dx|` from the 16-bit difference's sign and its low byte alone | an enemy off the original screen is hit only while the weapons reach the margins (`megaman_attacks_4_3` off); the distance the game's when both are on the original screen (below 256 there), otherwise `$FF` (no hit) at 256 or more |
| a weapon breaking a block of type `$70` (bank `$1C` `$85E8`) | only at a screen x within `[16, 240)` (8-bit) | off the original screen, with the weapons in the margins, never |
| Mega Man's distance across (`$F8C2`, 57 callers) and the aim at him (`$F8D9`) | `|dx|` from the sign and the low byte alone | with enemies in the margins, `$FF` at 256 or more (an enemy of a margin would see him close) |
| Mega Man against solid objects (`$FA53`: standing on platforms, lifts, Rush, ridden enemies, `$F97E`; blocked sideways, `$FA00`) | `$10 = |dx|`, low byte alone | `$FF` (no object is that wide) at 256 or more: a platform of a margin 256 pixels away is no "ghost" under him |
| object X against the objects of `$0480` bit 6 (bank `$1C` `$880C`) | `|dx| < 8` on the low byte | 16 bits, `$FF` at 256 or more |
| the spawner of bank `$1D` `$AC27` (removed in the screen's left half, spawns objects `$30` in the right) | its low byte of screen x | in the right margin, with enemies there, as in the right half (it would remove itself before reaching the screen) |
| the play loop's last call (`$CB3A`, `JSR $FF57`; component `smooth_scroll`) | | the camera `$F9:$FC` reported at `$57F0`-`$57F3` (status `$03` last) while Mega Man is in play (slot 0 active); when the camera moved as far as he did, its fraction is his (`$0340`); then the game's call |
| an enemy's touch (bank `$1C` `$80BE`, `JSR $FAE2`) | | none with the option "Invincible" |

`LO = max(-M, section start - camera)`, `HI = min(256 + M, section end - camera)`; M is `MOBJ`
for the enemies (the margin, 0 with `margin_enemies` off), `MWEAP` for Mega Man's weapons and
helpers (`MOBJ`, 0 with `megaman_attacks_4_3`), 0 for Mega Man. An object the game keeps off
the screen is drawn with the low byte of its screen x alone, as the original (Mega Man while the
game scrolls to another section). With M = 0 every routine does
exactly what the code it replaces does.

Margin: `M = min($5002, 248)` (248: the widest the extension's 8-bit registers carry; sprites show
that far with `$5007` bit 1).

CPU time: 64 lines of overclock (`$5006`) pay for the hack's work and the enemies of the margins;
255 with the option "No slowdown" (on by default). Measured on Snake Man's stage (200 frames,
holding right and jumping, 128-pixel margin, counted with `$95`): from its start the original runs
late 11 frames, the hack with 64 lines 26, with 255 none; further on (many flying enemies) the
original 33, the hack with 64 lines 99, with 255 none. With the enemies awake in the margins and
the weapons there (the defaults since 2026-12-23), 3000 frames of Snake Man's stage (same inputs):
frames `$95` did not count, the original 150, the hack with 64 lines 805 (asleep and 4:3, the old
behaviour, 200), with 255 lines 0; Hard Man's 563, 1241, 16 to 54 (those of 255 lines are the
game's own pauses, the same with the enemies off).

## 3. The extension

Set every frame at the start of the NMI (`$C006`, `LDA $2002 / LDA $FF / AND #$7F / STA $2000`
becomes `JSR wide_nmi / NOP` x 7, which writes `$5003 = M`, `$5004 = $5005 = 0` (the nametable
columns are hidden: the decoder draws the background), `$5007 = $0E` (sprites free of those
extents, second sprite page, high bytes kept from one page to the next: the pages and their high
bytes are rebuilt together from `$C60A` every frame), `$5006 = 64` (255 with "No slowdown"), then
does the replaced instructions).

Variables (extension RAM): `WV_M $5200`, the live range `WV_LO $5201`/`$5202` and `WV_HI
$5203`/`$5204` (signed 16-bit), the object's screen x `WV_S $5205`/`$5206`, scratch `WV_T0 $5207`,
`WV_PAGE $5209` (bit 7: the second page is in use), `WV_FULL $520A` (both pages full),
`WV_DORMANT $5220 + slot` (the list entry of an enemy asleep, `$FF` awake: a slot another object
took since is awake), `WV_MOBJ $5240`, `WV_MWEAP $5241`, `WV_MC $5242` (the margin of the object
at hand), `WV_FREEZE_ON $5243`, `WV_TINT_ON $5244`, `WV_TINT $5245`, the distance `WV_D
$5246`/`$5247`, the smooth scrolling's last camera and Mega Man x `$5248`, `$5249`. The camera
report: `$57F0` (status `$03`, written last), `$57F1`/`$57F2` x, `$57F3` its fraction.

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Banks 30 and
31 are the fixed ones (`$C000`, `$E000`), written into both their copies (30 and 62, 31 and 63);
banks `$1A` and `$1C` run at `$8000`, bank `$1D` at `$A000`.

| Address | Replaces | With |
|---|---|---|
| `$C006` | `LDA $2002 / LDA $FF / AND #$7F / STA $2000` | `JSR wide_nmi` |
| `$C60A` | `LDA #$F8 / STA $0200,X` (head of the loop hiding the rest of OAM) | `JMP wide_hide_rest` |
| `$F072` | `LDA $0360,X / SEC / SBC $FC / STA $13 / LDA $0380,X / SBC $F9 / BNE $F091` | `JSR wide_place / BNE $F091` |
| `$F22C` | `LDX $97 / BEQ $F28F` (head of an object's sprite loop) | `JMP wide_draw_loop` |
| `$F2D3` | `LDX $97 / BEQ $F310` (head of the energy bars' sprites) | `JMP wide_bars` |
| `$FAEC` | `SEC / LDA $0580,X` | `JSR wide_touchable` |
| `$FBAF` | `LDA $0580,X` | `JSR wide_hittable` |
| `$FBD9` | `LDA $00 / SEC / SBC $0360,X / PHA / LDA $01 / SBC $0380,X / PLA / BCS / EOR #$FF / ADC #1` | `JSR wide_weapon_dx / JMP $FBEC` |
| `$F8C2` | `LDA $0360 / SEC / SBC $0360,X` (head of the distance to Mega Man) | `JMP wide_mm_dx` |
| `$F8EE` | the aim's `|dx|` and its `INY / INY` (23 bytes) | `JSR wide_aim_dx / JMP $F905` |
| `$FA53` | `LDA $0360 / SEC / SBC $0360,Y` (head of Mega Man's distance to a solid object) | `JMP wide_solid_dx` |
| `$CB3A` (Rev 1 `$CB72`; component `smooth_scroll`) | `JSR $FF57` | `JSR wide_smooth` |
| bank `$1C` `$85E8` (Japan `$85C6`) | `LDA $0360,X / SEC / SBC $FC` | `JSR wide_weapon_sx` |
| bank `$1C` `$880C` (Japan `$87EA`) | the 21-byte `|dx|` of objects X and Y | `JSR wide_pair_dx / BCS $8821` |
| bank `$1D` `$AC2E` (Japan `$ABEC`) | `LDA $0360,X / SEC / SBC $FC / STA $00 / LDA $0380,X / SBC $F9 / BCC $AC79` | `JSR wide_spawner_x / BCC $AC79 / BCS $AC3D` |
| bank `$1A` `$9C00` | `CLC / LDA $FC / STA $00 / ADC #$FF / STA $02 / LDA $F9 / STA $01 / ADC #0 / STA $03` | `JSR wide_spawn_window` |
| bank `$1A` `$9D07` | `JSR $F81B` | `JSR wide_spawned` |
| bank `$1C` `$801F` | `LDA $0300,X` | `JSR wide_think` |
| bank `$1C` `$80BE` | `JSR $FAE2` | `JSR wide_touch` |

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` every frame, the hack reads them there (`WIDE_OPTIONS`).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, `MOBJ = 0`: enemies spawn, live and are removed at the original edges (the background of the margins stays); Mega Man's weapons too |
| 1 | `invincible` | Invincible | off | a testing aid: no enemy touch hurts Mega Man or knocks him back (pits and spikes still kill) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own (with or without the widescreen): the camera reported at the play loop's last call (`$CB3A`, section 2) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | on: an enemy that spawns in a margin sleeps until it reaches the original screen (the hack's behaviour until 2026-12-23) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | the sleeping enemies' sprites flagged (bit 0 at `$5101 + 4n`, `$5401 + 4n`): Zaxnes draws them grey |
| 7 | `megaman_attacks_4_3` | Mega Man's attacks limited to 4:3 / Attaques de Mega Man limitées au 4:3 | **off** (the common default) | off: his weapons and helpers live within the margins and hit the enemies there (never Mega Man's touch); on, they keep the original limits |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `CATALOGUE`); the ROM does
not depend on them being set.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Mega Man 3 (USA).nes" build/mm3wide.bps
```

assembles `src/wide.s` for `$5800` (one 16 KiB bank, the code within its first 2 KiB, `-g`, labels
from `ld65 -Ln`), lays the PRG out in 64 banks of 8 KiB, writes the hooks, `build/mm3wide.nes` and
the BPS patch (`tools/make_bps.py`: the fixed banks' copies and the CHR-ROM are SourceCopy from the
player's ROM, the added banks and the hooks TargetRead). `WIDE_SKIP=<hex addresses>` leaves hooks
out, for testing.

## 7. Limits

* No sprite in the vertical margins: the extension carries a high byte for x only.
* Mega Man never touches an object off the original screen (no pick-up, no damage there).
* With "Enemies asleep in the margins", an enemy asleep in a margin hangs where its entry puts it
  until the original screen reaches it, and the weapons do not hit it (its collisions are part of
  the frame it skips).
* Weapons flying on into the margins live longer, so Mega Man may fire a little less often.
* More objects alive cost CPU time: with 64 lines of overclock ("No slowdown" off) the game misses
  more frames than the original (see the measures of section 2); with 255 lines, none.
* Enemy code that compares 8-bit screen x other than through the routines above keeps doing so;
  the ones found (`$F8C2`, `$F8D9`, `$FA53`, bank `$1C` `$85E8`/`$880C`, bank `$1D` `$AC2E`) are
  handled; two small ones are left: bank `$1C` `$8796` (a speed clamped to 3 from `|dx|`) and bank
  `$1D` `$ABEA` (a step toward Mega Man from the sign of `dx` and its low byte).
* The overclock removes lag frames, so a replay of the original's inputs frame for frame may drift
  from the original.

---

## Appendices

### A. `src/wide.s`

```asm
; Mega Man 3 (USA): the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added to the game (PRG bank 16 of 32 in 16 KiB units: the game's
; 8 KiB banks 0-31 stay where they were and its two fixed banks are copied to banks 62 and 63, the
; ones MMC3 fixes at $C000 and $E000); the widescreen extension's PRG window shows its first 2 KiB
; at $5800-$5FFF, Zaxnes opening it at power-on (the patch's boot window: bank 16, page 0). The
; window is not laid over $6000-$7FFF ($5007 bit 4 off): the game may have PRG-RAM there. The game
; reaches the code through hooks in its own (tools/build.py). The background of the margins is
; Zaxnes' margin decoder's work; the hack does the objects, the way the Mega Man 2 hack does them:
;
;  * an enemy of the stage's list (object slots $10-$1F) spawns when it comes within the margin of
;    the screen, and lives and shows until it leaves it, all within the section being played
;    (option margin_enemies: off, enemies keep the original edges, the background margins stay);
;  * one that spawns in a margin lives there at once; with the option margin_freeze it sleeps
;    there instead (shown, in grey with margin_freeze_tint, but not run) until it comes onto the
;    original screen; awake, it stays awake;
;  * every object's sprites get the high byte of their 16-bit x, and the sprites that no longer
;    fit in the console's 64 go on to the extension's second page instead of being dropped;
;  * an object outside the original screen never touches Mega Man; Mega Man's weapons and
;    helpers (slots $01-$0F) live within the margins and hit the enemies there, unless the option
;    megaman_attacks_4_3 keeps them to the original screen (their hit test in 16 bits when one of
;    the two is past it); the distance and the aim to Mega Man ($F8C2, $F8D9) in 16 bits too;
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
; vertical transitions). The other builds (-D JAPAN, EUROPE, EUROPE_REV1) have the same RAM and
; code, some of their fixed banks' routines elsewhere (tools/build.py moves the hooks).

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

REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high,
                                ; +3 its fraction; the status $03 last)

OPT_ENEMIES     = $01           ; enemies in the margins
OPT_INVINCIBLE  = $02           ; a testing aid: Mega Man takes no damage
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_FREEZE      = $20           ; an enemy that spawns in a margin sleeps until it is on screen
OPT_TINT        = $40           ; the sleeping enemies drawn in grey
OPT_ATTACKS_4_3 = $80           ; Mega Man's weapons kept to the original screen

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255
FIRST_ENEMY     = $10           ; the slots the stage's list spawns into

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
WV_DORMANT      = EXT + $220    ; + slot: the list entry ($04C0 + slot) of an enemy asleep, $FF awake
WV_MOBJ         = EXT + $240    ; margin the enemies spawn and live in: WV_M, 0 with the option off
WV_MWEAP        = EXT + $241    ; margin Mega Man's weapons live in: WV_MOBJ, 0 kept to 4:3
WV_MC           = EXT + $242    ; the margin of the object at hand (wide_inside)
WV_FREEZE_ON    = EXT + $243    ; non-zero: an enemy that spawns in a margin sleeps (option)
WV_TINT_ON      = EXT + $244    ; non-zero: the sleeping enemies in grey (option)
WV_TINT         = EXT + $245    ; the flags of the sprites of the object being drawn
WV_DL           = EXT + $246    ; a distance across, 16-bit
WV_DH           = EXT + $247
WV_CAM_PREV     = EXT + $248    ; the smooth scrolling: the camera x and Mega Man's, last frame
WV_PX_PREV      = EXT + $249

; The game.
OAM             = $0200
CAM_LO          = $FC           ; the camera's x: pixel and screen
CAM_HI          = $F9
SECTION_LENGTH  = $2C           ; the section being played: $2C + 1 screens, the camera on its
SECTION_SCREEN  = $2D           ; screen $2D
STAGE           = $22
OBJ_FLAGS       = $0300         ; + slot: bit 7 active
OBJ_X_FRAC      = $0340         ; + slot: x fraction
OBJ_X           = $0360         ; + slot: x, pixel and screen
OBJ_SCREEN      = $0380
OBJ_ENTRY       = $04C0         ; + slot: the stage list's entry an enemy came from ($FF none)
OBJ_DRAW        = $0580         ; + slot: bit 7 shown (the collisions take it), bit 4 in the world
OAM_NEXT        = $97           ; where the next sprite goes in OAM
DRAW_SLOT       = $96           ; the slot being drawn

; The game's routines and tables (the same in every build but where said).
.ifdef EUROPE_REV1
HIDE_REST_DONE  = $C64D
.else
HIDE_REST_DONE  = $C615         ; after the loop hiding the rest of OAM
.endif
TOUCH_TEST      = $FAE2         ; Mega Man against object X: carry clear when they touch
DRAW_AND_YIELD  = $FF57         ; the frame's sprites, then the frame given back (the play loop's
                                ; last call, $CB3A)
SPAWN_SETUP     = $F81B         ; the end of a list enemy's spawn
.if .defined(JAPAN)
BAR_TILES       = $F30B
.elseif .defined(EUROPE)
BAR_TILES       = $F2F5
.elseif .defined(EUROPE_REV1)
BAR_TILES       = $F315
.else
BAR_TILES       = $F313         ; the energy bars' tiles, by points left in a sprite
.endif

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $5800
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($C006, in place of LDA $2002 / LDA $FF / AND #$7F / STA $2000; the BPS build only): the
; extension's settings
; for the next frame.
.ifndef PACK
wide_nmi:
    JSR     wide_settings
    LDA     $2002
    LDA     $FF
    AND     #$7F
    STA     $2000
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
    LDA     WIDE_OPTIONS                ; the enemies' margin: none with the option off
    AND     #OPT_ENEMIES
    BEQ     @objects
    LDA     WV_M
@objects:
    STA     WV_MOBJ
    BEQ     @weapons                    ; Mega Man's weapons in the margins, unless kept to 4:3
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
;   [max(-M, section start - camera), min(256 + M, section end - camera)), M = WV_MC (set).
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
    BMI     @test
    BNE     @cap
    LDA     WV_HIL
    CMP     WV_MC
    BCC     @test
    BEQ     @test
@cap:
    LDA     WV_MC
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
; An object's place ($F072, in place of $13 = x - camera and "BNE off the screen"; then BNE
; $F091): $13 the low byte of its screen x, Z set when it shows (the original: on the screen; an
; enemy: within the margins too, WV_MOBJ; Mega Man's weapons and helpers, slots $01-$0F, within
; WV_MWEAP), carry set when it is right of the camera's screen (the original's test of $F098 on an
; object off the screen).
wide_place:
    JSR     wide_screen_x
    LDA     WV_SL
    STA     $13
    LDA     WV_SH
    BEQ     @rts                        ; on the screen
    CPX     #FIRST_ENEMY
    BCS     @enemy
    CPX     #$01
    BCC     @off                        ; Mega Man: the original limits
    LDA     WV_MWEAP
    JMP     @margin
@enemy:
    LDA     WV_MOBJ
@margin:
    BEQ     @off                        ; no margin for it: as the original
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

; Whether object X can touch Mega Man ($FAEC, in place of SEC / LDA $0580,X; then BPL: no): not
; while it is off the original screen.
wide_touchable:
    JSR     wide_screen_x
    LDA     WV_SH
    BNE     @no
    SEC
    LDA     OBJ_DRAW,x
    RTS
@no:
    SEC
    LDA     #$00
    RTS

; Whether enemy X can be hit by Mega Man's weapons ($FBAF, in place of LDA $0580,X; then BPL: no):
; off the original screen, only while his weapons reach the margins (WV_MWEAP). Y kept.
wide_hittable:
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @shown
    LDA     WV_MWEAP
    BEQ     @rts                        ; A = 0: not shown for the weapons
@shown:
    LDA     OBJ_DRAW,x
@rts:
    RTS

; A weapon's hit test across ($FBD9, in place of LDA $00 / SEC / SBC $0360,X / PHA / LDA $01 /
; SBC $0380,X / PLA / BCS / EOR #$FF / ADC #1: A = |weapon x - enemy x|, low byte; then CMP with
; the enemy's width): the game's when both are on the original screen (their distance is below
; 256 there); otherwise, the weapons reaching the margins, $FF (no hit) when it is 256 or more.
; Y kept.
wide_weapon_dx:
    LDA     $00
    SEC
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     $01
    SBC     OBJ_SCREEN,x
    STA     WV_DH
    BCS     @positive
    SEC                                 ; |d|, 16-bit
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
    LDA     WV_DL                       ; the game's low byte (-low when negative)
    RTS

; A weapon's screen x, bank $1C $85E8 (a weapon breaking a block of type $70: only within [16, 240)
; of the screen; in place of LDA $0360,X / SEC / SBC $FC, then CMP #$10): off the original screen,
; with the weapons in the margins, 0 (never there).
wide_weapon_sx:
    JSR     wide_screen_x
    LDA     WV_SH
    BEQ     @low
    LDA     WV_MWEAP
    BEQ     @low
    LDA     #$00
    RTS
@low:
    LDA     WV_SL
    RTS

; Mega Man's distance across from object X ($F8C2, the routine, in place of its LDA $0360 / SEC /
; SBC $0360,X; 57 callers): A = |dx|, carry set when Mega Man is right of it (or level), as the
; game's; but with enemies in the margins, $FF when it is 256 or more (the game's low byte alone
; would make an enemy of a margin see Mega Man close). X and Y kept.
wide_mm_dx:
    LDA     OBJ_X
    SEC
    SBC     OBJ_X,x
    STA     WV_DL
    LDA     OBJ_SCREEN
    SBC     OBJ_SCREEN,x
    STA     WV_DH
    BCC     @left
    LDA     WV_DH                       ; d >= 0: far when its high byte is not 0
    BEQ     @right_near
    LDA     WV_MOBJ
    BEQ     @right_near
    LDA     #$FF
    SEC
    RTS
@right_near:
    LDA     WV_DL
    SEC
    RTS
@left:
    LDA     WV_DH                       ; d < 0: near when d >= -255
    CMP     #$FF
    BNE     @left_far
    LDA     WV_DL
    BEQ     @left_far
@left_near:
    LDA     WV_DL                       ; the game's: -low, carry clear
    EOR     #$FF
    CLC
    ADC     #$01
    CLC
    RTS
@left_far:
    LDA     WV_MOBJ
    BEQ     @left_near
    LDA     #$FF
    CLC
    RTS

; The aim at Mega Man ($F8EE in $F8D9, in place of the |dx| and its INY / INY when Mega Man is
; left; then JMP $F905): the same distance as wide_mm_dx.
wide_aim_dx:
    JSR     wide_mm_dx
    BCS     @rts
    INY
    INY
@rts:
    RTS

; Mega Man against a solid object Y ($FA53, the routine, in place of its LDA $0360 / SEC /
; SBC $0360,Y; called by $F97E, Mega Man standing on a platform, a lift, Rush or an enemy he
; rides, and by $FA00, the objects blocking him sideways): $10 = |dx| and carry as the game's;
; with objects in the margins, $FF (no object is that wide) when it is 256 or more: the game's
; low byte alone would put a platform of a margin 256 pixels away under him (a "ghost"
; platform, the real one taking him as on it). X and Y kept.
wide_solid_dx:
    LDA     OBJ_X
    SEC
    SBC     OBJ_X,y
    STA     WV_DL
    LDA     OBJ_SCREEN
    SBC     OBJ_SCREEN,y
    STA     WV_DH
    BCC     @left
    LDA     WV_DH
    BEQ     @right_near
    LDA     WV_MOBJ
    BEQ     @right_near
    LDA     #$FF
    BNE     @right
@right_near:
    LDA     WV_DL
@right:
    SEC
    STA     $10
    RTS
@left:
    LDA     WV_DH                       ; d < 0: near when d >= -255
    CMP     #$FF
    BNE     @left_far
    LDA     WV_DL
    BEQ     @left_far
@left_near:
    LDA     WV_DL                       ; the game's: -low, carry clear
    EOR     #$FF
    CLC
    ADC     #$01
    CLC
    STA     $10
    RTS
@left_far:
    LDA     WV_MOBJ
    BEQ     @left_near
    LDA     #$FF
    CLC
    STA     $10
    RTS

; Object X against the objects Y of $0480 bit 6 (bank $1C $880C, Japan $87EA: |dx| < 8 turns X
; round; in place of the |dx| of their x, then BCS $8821, its CMP #$08): the same, $FF when 256
; or more apart with objects in the margins. X and Y kept; carry set.
wide_pair_dx:
    LDA     OBJ_X,x
    SEC
    SBC     OBJ_X,y
    STA     WV_DL
    LDA     OBJ_SCREEN,x
    SBC     OBJ_SCREEN,y
    STA     WV_DH
    BCS     @positive
    SEC                                 ; |d|, 16-bit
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
    SEC
    RTS
@near:
    LDA     WV_DL                       ; the game's low byte (-low when negative)
    SEC
    RTS

; The spawner of bank $1D $AC27 (in place of $00 = the low byte of its screen x and BCC: removed
; when left of the camera's screen; then removed in the screen's left half, else it spawns up to
; three objects $30 near Mega Man): in the right margin, with enemies there, as in the right half
; ($00 = $FF) instead of the low byte alone (which would remove it before it reaches the screen).
wide_spawner_x:
    JSR     wide_screen_x
    LDA     WV_SL
    STA     $00
    LDA     WV_SH
    BMI     @left
    BEQ     @on
    LDA     WV_MOBJ
    BEQ     @on
    LDA     #$FF
    STA     $00
@on:
    SEC
    RTS
@left:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; Sleeping enemies (option margin_freeze; off, the default, an enemy lives in the margin at once:
; the game keeps every object's x in the level, $0360/$0380, and its background there). An enemy
; of the stage list that spawns in a margin shows but does not move until it comes onto the
; original screen; from then on it lives as the original does, margins included.

; The end of a list enemy's spawn (bank $1A $9D07, in place of JSR $F81B; X the slot): it sleeps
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

; The object loop (bank $1C $801F, in place of LDA $0300,X; then BPL: next slot): an enemy asleep
; skips its frame (its routine and its collisions) while off the original screen; on it, it wakes.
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
    LDA     #$00                        ; asleep: as if the slot were free
    RTS
@wake:
    LDA     #$FF
    STA     WV_DORMANT,x
@run:
    LDA     OBJ_FLAGS,x
    RTS

; ---------------------------------------------------------------------------- ;
; The spawn window (bank $1A $9C00, in place of $01:$00 = camera, $03:$02 = camera + 255): the
; stage list (entries sorted by place) spawns the enemies between camera - M and camera + 255 + M,
; within the section being played.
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

; ---------------------------------------------------------------------------- ;
; Sprites. The console has 64; the extension a second page of 64 at $5300, which the game's
; sprite loops move on to when the first is full, instead of stopping.

; $C60A, in place of the loop that hides the sprites from offset X: that, then the second page and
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
    STA     WIDE_SPRHI + 1,x            ; the sprite's flags (bit 0: grey)
    STA     EXTRA_SPRHI,x
    STA     EXTRA_SPRHI + 1,x
    LDA     #$F8
    STA     EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE     @both
    STX     WV_PAGE
    STX     WV_FULL
    JMP     HIDE_REST_DONE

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

; The sprite loop of one object ($F22C, in place of LDX $97 / BEQ: OAM full), the original's, on
; the page in use, the x in 16 bits: a sprite whose x is past the margins is hidden; one in a
; margin gets the high byte of its x. Y the index in the tile list ($02) and the position list
; ($05), $04 sprites less one, $12 the object's y, $13 and WV_SH its screen x, $10 its flip, $11
; its priority.
wide_draw_loop:
    LDA     WV_FULL
    BEQ     :+
    RTS
:   LDX     DRAW_SLOT                   ; a sleeping enemy in grey (option): its sprites' flags
    LDA     #$00
    CPX     #FIRST_ENEMY
    BCC     @tint
    LDA     WV_TINT_ON
    BEQ     @tint
    LDA     WV_DORMANT,x
    CMP     #$FF
    BEQ     @awake
    CMP     OBJ_ENTRY,x
    BNE     @awake
    LDA     #$01
    BNE     @tint
@awake:
    LDA     #$00
@tint:
    STA     WV_TINT
    LDX     OAM_NEXT
@sprite:
    LDA     #$F0                        ; the lowest y shown
    STA     $00
    LDA     STAGE
    CMP     #$08
    BNE     @tile
    LDA     CAM_HI
    CMP     #$15
    BEQ     @low
    CMP     #$1A
    BNE     @tile
@low:
    LDA     #$B0
    STA     $00
@tile:
    INY
    LDA     ($02),y
    BIT     WV_PAGE
    BMI     @tile2
    STA     OAM+1,x
    BPL     @y
@tile2:
    STA     EXTRA_OAM+1,x
@y:
    LDA     $12
    CLC
    ADC     ($05),y
    STA     WV_T0
    LDA     ($05),y
    BMI     @up
    BCC     @y_ok
    BCS     @far_y
@up:
    BCC     @far_y
@y_ok:
    LDA     WV_T0
    CMP     $00
    BCC     @y_in
@far_y:
    JMP     @hide_y
@y_in:
    BIT     WV_PAGE
    BMI     @y2
    STA     OAM,x
    BPL     @attr
@y2:
    STA     EXTRA_OAM,x
@attr:
    INY
    LDA     ($02),y
    EOR     $10
    ORA     $11
    BIT     WV_PAGE
    BMI     @attr2
    STA     OAM+2,x
    BPL     @x
@attr2:
    STA     EXTRA_OAM+2,x
@x:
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
    STA     WIDE_SPRHI + 1,x
    LDA     WV_T0
    STA     OAM+3,x
    JMP     @next
@x2:
    STA     EXTRA_SPRHI,x
    LDA     WV_TINT
    STA     EXTRA_SPRHI + 1,x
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
    BIT     WV_PAGE
    BMI     @hide2
    STA     OAM,x
    BPL     @more
@hide2:
    STA     EXTRA_OAM,x
    BNE     @more

; The energy bars ($F2D3, the rest of the routine, in place of LDX $97 / BEQ: OAM full): $00 the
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
    LDA     BAR_TILES,y
    RTS

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1, a testing aid): Mega Man takes no damage.

; Bank $1C $80BE, in place of JSR $FAE2 (an enemy touches Mega Man): invincible, never.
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
; widescreen): the play loop's last call ($CB3A, Rev 1 $CB72, in place of JSR $FF57: the frame's
; sprites, then the frame given back, the camera final) reports the camera $F9:$FC to Zaxnes while
; Mega Man is in play (slot 0 active); when the camera moved as far as he did, its fraction is his
; ($0340). Then the game's call.
wide_smooth:
    LDA     OBJ_FLAGS
    BPL     @done
    LDA     CAM_LO
    STA     REPORT + 1
    LDA     CAM_HI
    STA     REPORT + 2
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
    STA     REPORT + 3
    LDA     #$03
    STA     REPORT
    LDA     CAM_LO
    STA     WV_CAM_PREV
    LDA     OBJ_X
    STA     WV_PX_PREV
@done:
    JMP     DRAW_AND_YIELD

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $6000, error, "widescreen code past the 2 KiB window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Mega Man 3 (USA) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Mega Man 3 (USA).nes> [out.bps]
       python -I tools/build.py <Mega Man 3 (USA), Rockman 3 (Japan), (Europe) or its Rev 1>
           --pack <out.zxpk> [--ntsc]

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank whose first 2 KiB the widescreen extension's PRG window shows at $5800-$5FFF (Zaxnes
   opens it at power-on for this patch: bank 16, page 0).
2. Lays the PRG-ROM out as 64 banks of 8 KiB: the game's 32 where they were, the hack's 16 KiB as
   banks 32-33, banks 34-61 of $FF, and the game's fixed banks 30 and 31 again as banks 62 and 63,
   the ones MMC3 fixes at $C000 and $E000.
3. Writes the hooks into the game's banks, each checked against the bytes it replaces (those of
   the fixed banks into both their copies).
4. Writes build/mm3wide.nes (header: 32 PRG banks of 16 KiB) and, if asked, the BPS patch (data
   without iNES header; the game's banks moved or copied come from the player's ROM).

With --pack, the layout and the patched ROM give way to a Zaxnes hack pack, format 2, written
by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its folder in the environment variable
ZAXNES_TOOLS): src/wide.s assembled with PACK for $2000, the zone fantôme Zaxnes shows to
instruction fetches only from power-on (the code reads no data of its own), the extension's
registers and RAM at $3000-$3FFF (widescreen MMC5: $5000-$5FFF left to the cartridge); the hooks
as a 16 KiB bank and a CPU address each, but for the NMI's (the pack makes its settings from
wide_hide_rest), checked by Zaxnes before it applies them; the ROM keeping its size. MMC3 and MMC5.
The widescreen is in two groups: "core" (Base: the sprites, their 16-bit x, the second page, the
collisions of the objects off the screen) and "enemies" (needing it: their spawn window and sleep
in the margins), with checks of the game's code the hack relies on (CHECKS). From Rockman 3
(Japan), Mega Man 3 (Europe) and its Rev 1, their packs (-D JAPAN, EUROPE, EUROPE_REV1: some of
their fixed banks' routines elsewhere, MOVED); the European ones PAL, and with --ntsc the same for
the ROMs of that code whose header says NTSC.
The invincibility hook is a component of its own, "invincible" (`LDA #$02 / SEC` for the `JSR` of
the touch test: no touch), applied by Zaxnes while that option is on, with or without the
widescreen; so is the smooth scrolling's, "smooth_scroll" (the play loop's last call reports the
camera, SMOOTH_HOOK). The hooks of banks $1C and $1D are elsewhere in the Japanese build (MOVED
holds them with the fixed banks' places).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x603AAA57
JAPAN_CRC = 0xD9F1E47C          # Rockman 3 (Japan): a pack only
EUROPE_CRC = 0x837A3D8A         # Mega Man 3 (Europe): a pack only
EUROPE_REV1_CRC = 0x001388B3    # Mega Man 3 (Europe) (Rev 1): a pack only
BUILDS = {SOURCE_CRC: ('Mega Man 3 (USA)', None), JAPAN_CRC: ('Rockman 3 (Japan)', 'JAPAN'),
          EUROPE_CRC: ('Mega Man 3 (Europe)', 'EUROPE'),
          EUROPE_REV1_CRC: ('Mega Man 3 (Europe) (Rev 1)', 'EUROPE_REV1')}

# Where the USA build's places of the fixed banks are in the other builds (their sprite code and
# the hiding of the rest of OAM moved; a hook's relative branches move with it).
MOVED = {
    JAPAN_CRC: {0xF072: 0xF06A, 0xF22C: 0xF224, 0xF2D3: 0xF2CB, 0xF313: 0xF30B,
                0x85E8: 0x85C6, 0xAC2E: 0xABEC, 0x880C: 0x87EA},       # banks $1C and $1D too
    EUROPE_CRC: {0xF072: 0xF06C, 0xF22C: 0xF20E, 0xF2D3: 0xF2B5, 0xF313: 0xF2F5},
    EUROPE_REV1_CRC: {0xC60A: 0xC642, 0xC615: 0xC64D, 0xF072: 0xF0A1, 0xF22C: 0xF22E,
                      0xF2D3: 0xF2D5, 0xF313: 0xF315, 0xCB3A: 0xCB72},
}
# The hooks whose new bytes jump back to an absolute address of the fixed bank: the same place
# in every build (asserted).
NOT_MOVED = (0xF8EE, 0xFBD9, 0xF905, 0xFBEC, 0xFF57)
BANK_SIZE = 0x2000
PRG_BANKS = 32
PRG_SIZE = PRG_BANKS * BANK_SIZE
CHR_SIZE = 0x20000
TARGET_BANKS = 64
HACK_BANK = 32
FIXED = (30, 31)
CODE_START = 0x5800
CODE_SIZE = 0x4000
PACK_START = 0x2000             # the pack's code: the zone fantôme
PACK_SIZE = 0x1000              # its code half ($3000-$3FFF holds the extension)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


BCC, BCS = 0x90, 0xB0


def branch(opcode, at, target):
    """A relative branch at `at` to `target`."""
    offset = target - (at + 2)
    assert -128 <= offset < 128, hex(at)
    return bytes([opcode, offset & 0xFF])


def hooks(sym):
    """The patches: (bank, address, original bytes, new bytes); banks 30 and 31 are the fixed
    ones ($C000, $E000), the others are seen at $8000."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The NMI: the extension's settings (the pack has no wide_nmi: it leaves this hook out,
    # NMI_HOOK).
    put(30, 0xC006, 'ad 02 20 a5 ff 29 7f 8d 00 20', jsr(sym.get('wide_nmi', 0)))
    # Sprites: the rest of OAM hidden (and the second page), an object's place, its sprite loop,
    # the energy bars.
    put(30, 0xC60A, 'a9 f8 9d 00 02', jmp(sym['wide_hide_rest']))
    put(31, 0xF072, 'bd 60 03 38 e5 fc 85 13 bd 80 03 e5 f9 d0 10',
        jsr(sym['wide_place']) + bytes([0xD0, 0x1A]))          # BNE $F091
    put(31, 0xF22C, 'a6 97 f0 5f', jmp(sym['wide_draw_loop']))
    put(31, 0xF2D3, 'a6 97 f0 39', jmp(sym['wide_bars']))
    # Collisions: not with an object off the original screen.
    put(31, 0xFAEC, '38 bd 80 05', jsr(sym['wide_touchable']))
    # Mega Man's weapons against an enemy: in the margins too (option megaman_attacks_4_3 off),
    # the hit test across in 16 bits there; a weapon breaking a block, only on the screen.
    put(31, 0xFBAF, 'bd 80 05', jsr(sym['wide_hittable']))
    put(31, 0xFBD9, 'a5 00 38 fd 60 03 48 a5 01 fd 80 03 68 b0 04 49 ff 69 01',
        jsr(sym['wide_weapon_dx']) + jmp(0xFBEC))
    put(0x1C, 0x85E8, 'bd 60 03 38 e5 fc', jsr(sym['wide_weapon_sx']))
    # Mega Man's distance across ($F8C2) and the aim at him ($F8D9), in 16 bits; the spawner of
    # bank $1D $AC27 in the right margin.
    put(31, 0xF8C2, 'ad 60 03 38 fd 60 03', jmp(sym['wide_mm_dx']))
    put(31, 0xF8EE, 'ad 60 03 38 fd 60 03 48 ad 80 03 fd 80 03 68 b0 06 49 ff 69 01 c8 c8',
        jsr(sym['wide_aim_dx']) + jmp(0xF905))
    put(0x1D, 0xAC2E, 'bd 60 03 38 e5 fc 85 00 bd 80 03 e5 f9 90 3c',
        jsr(sym['wide_spawner_x']) + branch(BCC, 0xAC31, 0xAC79) + branch(BCS, 0xAC33, 0xAC3D))
    # Mega Man against solid objects (standing on them, blocked by them), object X against the
    # objects of $0480 bit 6: in 16 bits.
    put(31, 0xFA53, 'ad 60 03 38 f9 60 03', jmp(sym['wide_solid_dx']))
    put(0x1C, 0x880C, 'bd 60 03 38 f9 60 03 48 bd 80 03 f9 80 03 68 b0 04 49 ff 69 01',
        jsr(sym['wide_pair_dx']) + branch(BCS, 0x880F, 0x8821))
    # The play loop's last call: the camera reported (smooth scrolling, a component of its own).
    put(30, 0xCB3A, '20 57 ff', jsr(sym['wide_smooth']))
    # The spawn window, a list enemy's spawn, the object loop (sleeping enemies).
    put(0x1A, 0x9C00, '18 a5 fc 85 00 69 ff 85 02 a5 f9 85 01 69 00 85 03',
        jsr(sym['wide_spawn_window']))
    put(0x1A, 0x9D07, '20 1b f8', jsr(sym['wide_spawned']))
    put(0x1C, 0x801F, 'bd 00 03', jsr(sym['wide_think']))
    # Invincibility: an enemy's touch.
    put(0x1C, 0x80BE, '20 e2 fa', jsr(sym['wide_touch']))
    return out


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
INVINCIBLE_HOOK = (0x1c, 0x80be)


# The NMI's hook: the BPS build's only (the pack makes its settings from wide_hide_rest).
NMI_HOOK = (30, 0xC006)

# The hooks of the group "enemies" (their spawn window, a list enemy's spawn, the sleeping
# enemies); the others but the invincibility's are the "core" (the sprites, the collisions).
ENEMIES = {(0x1A, 0x9C00), (0x1A, 0x9D07), (0x1C, 0x801F), (31, 0xF8C2), (31, 0xF8EE),
           (0x1D, 0xAC2E)}

# The hook of the component "smooth_scroll" (the camera reported at the play loop's last call).
SMOOTH_HOOK = (30, 0xCB3A)

# The game's code and data the hack's code relies on, by group: (8 KiB bank, address, length),
# checked by Zaxnes to be the reference ROM's bytes. Core: where the hiding of the rest of OAM goes
# on (wide_hide_rest jumps there), the energy bars' tiles. Enemies: the end of a list enemy's spawn
# (wide_spawned calls it).
CHECKS = {
    'core': [(30, 0xC615, 6), (31, 0xF313, 5), (31, 0xFBEC, 3)],
    'enemies': [(31, 0xF81B, 8), (31, 0xF905, 4)],
    'smooth_scroll': [(31, 0xFF57, 4)],
}


def pack(data, out, crc=SOURCE_CRC, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    name, define = BUILDS[crc]
    code, sym = assemble(['PACK'] + ([define] if define else []))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    moved = MOVED.get(crc, {})
    europe = crc in (EUROPE_CRC, EUROPE_REV1_CRC)

    def place(bank, address):
        """The format's place of the build's (bank, address): a 16 KiB bank, the 8 KiB bank's
        half of it in the address."""
        address = moved.get(address, address)
        return bank // 2, (address & ~0x2000) | ((bank & 1) << 13)

    pack = hackpack.Pack(f'{name}{" (NTSC)" if ntsc else ""} widescreen', code[:used],
                         region='pal' if europe and not ntsc else 'ntsc', mappers=(4, 5))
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
    assert not any(address in moved for address in NOT_MOVED)
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    for bank, address, original, new in hooks(sym):
        if (bank, address) == NMI_HOOK:
            continue
        if (bank, address) == INVINCIBLE_HOOK:
            # LDA #$02 / SEC: A and the flags as wide_touch leaves them.
            aid.hook(*place(bank, address), original, bytes([0xA9, 0x02, 0x38]))
        elif (bank, address) == SMOOTH_HOOK:
            groups['smooth_scroll'].hook(*place(bank, address), original, new)
        else:
            group = groups['enemies' if (bank, address) in ENEMIES else 'core']
            group.hook(*place(bank, address), original, new)
    assert len(aid.hooks) == 1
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
    assert crc in BUILDS, 'not Mega Man 3 (USA), Rockman 3 (Japan), (Europe) or its Rev 1'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], crc, '--ntsc' in sys.argv[4:])
        return
    assert crc == SOURCE_CRC, 'Rockman 3 and Mega Man 3 (Europe): a pack only (--pack)'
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
    fill = bytes([0xFF]) * BANK_SIZE
    layout = (banks + [bytearray(code[:BANK_SIZE]), bytearray(code[BANK_SIZE:])]
              + [bytearray(fill)] * (TARGET_BANKS - PRG_BANKS - 4) + [banks[FIXED[0]], banks[FIXED[1]]])
    target = b''.join(bytes(b) for b in layout) + data[PRG_SIZE:]

    out_header = bytearray(image[:header])
    if header:
        out_header[4] = TARGET_BANKS * BANK_SIZE // 0x4000
    out = os.path.join(ROOT, 'build', 'mm3wide.nes')
    open(out, 'wb').write(bytes(out_header) + target)
    print(f'{out}: data CRC {zlib.crc32(target):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        fixed = (TARGET_BANKS - 2) * BANK_SIZE
        moved = [(fixed, fixed + 2 * BANK_SIZE, FIXED[0] * BANK_SIZE),
                 (TARGET_BANKS * BANK_SIZE, TARGET_BANKS * BANK_SIZE + CHR_SIZE, PRG_SIZE)]
        added = (PRG_BANKS * BANK_SIZE, fixed)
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
