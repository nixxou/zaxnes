# Jackie Chan's Action Kung Fu (USA): the widescreen hack

This document describes completely the modification of *Jackie Chan's Action Kung Fu (USA)* that
Zaxnes ships as a built-in hack pack for the game's **advanced** widescreen mode. The appendices
hold the new code and the build script, which writes every hook after checking the bytes it
replaces: with them the pack can be rebuilt identically.

The background of the margins is not the hack's work: Zaxnes' Jackie Chan margin decoder
(`zax-nes/src/wide_decode/jackiechan.rs`) lays the section out from its map in PRG-ROM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4). In the **simple**
mode the ROM is not patched at all and the decoder alone widens the game; the advanced mode adds
this pack: the sprites and objects of the margins, the section's enemies made at the wide view's
edges (asleep there until where the game would have made them, in grey), Jackie's attacks to
4:3, the camera for the smooth scrolling, and the options.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Jackie Chan's Action Kung Fu (USA)*, MMC3 (mapper 4), 128 KiB PRG (16 banks of 8 KiB, the last two fixed at `$C000`-`$FFFF`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `45A41784` (the whole file with its header: `6F371F16`) |
| Pack | `jackiechan-usa-widescreen.zxpk`, format 2, NTSC, MMC3 (`tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`); the ROM keeps its size, nothing is written in its free space |
| Zaxnes declaration | `builtin_patches.rs` `JACKIECHAN_USA`: `advanced: true`, `boot_zone: true`, `zone_data: true` (widescreen MMC5), `idle_loop: Some((0xE090, 0xE093))` (the main loop's wait, `LDA $5B / BEQ`) |
| Disassembly | the owner's byte-identical ca65 disassembly, in the private sources repository (`jackiechanwide/disasm`, `SOURCE.txt`; `assemble.py` rebuilds the ROM) |

**Other builds.** All from this source, `tools/build.py <rom> --pack <out>` taking the build by
its CRC: `jackiechan-europe-widescreen.zxpk` for *Jackie Chan's Action Kung Fu (Europe)* (data
CRC-32 `7AE5C002`, PAL): the USA's code at the same places, every hook and check found byte for byte,
the same pack built from the European ROM for PAL; `jackiechan-japan-widescreen.zxpk` for *Jackie
Chan (Japan)* (`59280BEC`): the same code and RAM, some of it moved, only jump targets differing
(`JAPAN_PLACES`: bank 11's scroll from `$B400` on 21 bytes earlier, the damage 9 bytes later, the
enemies' making from `$F400` on 9 earlier). The margin decoder reads all three the same way.

`src/wide.s` is assembled with `-D PACK` for `$2000`: the zone fantôme, which Zaxnes shows to
instruction fetches only from power-on, the extension unlocked; its registers and RAM are at
`$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's), no window. The code reads
no data of its own (the game's data reads at `$2000`-`$3FFF` reach the PPU). The widescreen is in
two groups: "core" (Base: the settings, the sprites in the margins, the removal bounds) and
"enemies" (needing core: the section's enemies made ahead, asleep); "invincible" and
"smooth_scroll" are components of their own, applied while their option is on, with or without
the widescreen. Checks of the game's code the hack relies on go with them (section 4).

## 2. What the game does, and what changes

**Banks.** Each 8 KiB bank holds its number at offset 2 and is mapped at `$8000` or `$A000`
(`$C26E`, `$C27C`); bank 11 runs at `$A000` (the disassembly assembles every bank at `$8000`, so
its labels read `$2000` low). The main loop (`$E090`) waits for the NMI's flag `$5B`, then runs
the joypad, the frame's logic (`JSR $CEB7`) and the objects' sprites (`JSR $C2C6`). The NMI copies
the sprites (OAM DMA from `$0200`) only when the frame's logic is done.

**Objects.** 16 slots: 0 is Jackie, 1-6 his objects and the game's, 7-15 the enemies (the free
slot search `$F6B7` / `$F695`). `$0610,X` is the screen x, `$0620,X` the y (the disassembly's
notes swap them). The x is 9-bit: `$0600,X` bit 6 means x + 256, bit 7 x - 256 (bits 4 and 5 the
same for y); bit 0 the object scrolls with the screen, bit 3 it is fixed on it, bits 0 and 1 both
set it is drawn. As the screen scrolls the game moves every object (`$C474`, then `$C4DD` and
`$C52D` for each), and removes one in page - 256 below `$C0` (x < -64) or in page + 256 from `$40`
(x >= 320): `$C509`, `$C559`, the removal `$C603`. So the game already keeps objects 64 pixels
past the screen. **The hack moves those bounds 64 pixels past the wide view's edges**, at most
-255 and 511 (`WV_LB = 256 - min(M + 64, 255)`, `WV_RB = min(M + 64, 255)`), and removes an object
that went past them by its own move the same way each frame (its 9-bit x would wrap).

**Sprites.** The sprite builder (`$C353` per object, `$C394` per sprite) hides a sprite past the
screen and one at x 248-255 (`$C426`-`$C447`). The hack's `wide_sprite_x` works the sprite's x out
on 16 bits (page + x + offset), shows it on `[-M - 8, 256 + M)` and writes its high byte at
`$3100 + 4 n`, and the "asleep" flag (grey) at `$3101 + 4 n` for an enemy asleep in a margin.

**The section's enemies.** A section has a list of entries, one per column of 32 pixels
(`$8A:$8B`, an entry index or 0; entries two bytes at `$AC`: place, kind). As the screen scrolls
the game reads the column at its edge (`$B0` on the right, `$B2` on the left, their pages in
`$C3`) and makes the entry at its 8-pixel step of the column, 13 pixels past the right edge
(x = 256 + 13 - fine scroll) or 3 past the left one (`$F42D`, through bank 11's `$A03F`, called
from `$B490`). The game makes no second object of an entry alive (`$05B0,X`, `$F695`); kinds
`$FD`-`$FF` are the section's events (the scroll's end, a lock). **The hack makes the entry
K = M / 32 columns ahead** (M pixels farther), through the game's own routine with `$B0`/`$B2`
and `$C3` moved K columns, then moves the new object's x by 32 K. It leaves the events alone,
stays within the section (its last screen `$78`), and needs two free enemy slots, so that the
game's own making at the screen's edge always finds one (with `margin_reserve`, the reserve
below takes it instead). A memo of 24 places
holds the entries made ahead with their column: when the game's edge reaches that column, an
entry made ahead that died (killed in a margin) is not made again; one that left the bounds
leaves the memo (the game may make it again, as the original would). A new section clears it.

**The reserve** (`margin_reserve`, with margins): 16 extra objects in the extension's RAM
(`$3300`-`$330F` in use; `$3400 + 16 k + n`: field k of entry n, the column of `$0600`-`$06F0`,
`$0740`-`$0790`, `$01A0`, `$01B0`, `$01C0`, `$05B0` and the hack's `AHEAD`, `MADE`, `MADE_C`), so
that the enemies made ahead never take the game's nine slots. The pass ahead makes its entry with
one free slot (none: slot 7 lent, its object kept aside with `$83`/`$84`), then moves it to the
reserve and frees the slot. Each entry takes its turn in slot 7 lent: the scroll's moves (bank 11
`$B4AD`, the far call to `$C474`, and `$D660`; `wide_scroll`, the move `$C4DD`/`$C52D`/`$C57B`/
`$C5CC` by `$06`), the enemies' routine (bank 8's far call table at `$8009`, `wide_ai`: the game's
loop over slots 15-7, then the loop entered at `$802F` for slot 7 alone), woken and kept to the
bounds as the slots' objects are; and the sprite builder's end (`$C33B`, `wide_spr_more`: drawn
by `$C353` in slot 7). Woken (within 16 pixels of the screen) with two enemy slots free, it goes
to one of them: the game's object from then on. The free slot search's end (`$F6B1`, `wide_dup`)
also finds an entry alive in the reserve, so the game's own making at the screen's edge does not
make it twice. The reserve is emptied out of play and when the camera jumps 64 pixels or more (a
death, a new section). Off: the two-slots rule alone.

**Asleep.** With `margin_freeze` an enemy made ahead runs no behaviour (bank 8's enemy loop at
`$8033`) once it has its first picture, until it comes within 16 pixels of the screen
(x in `[-16, 272)`), where the game would have made it; the scroll still moves it. With
`margin_freeze_tint` its sprites are grey. Off, it lives at once in the margin.

**Background.** The decoder reads the section's map: column-first 32 x 32 metatiles in the level
bank `$87` (seen at `$8000`), `$5A` metatiles a column, `$7D:$7E` the entry under the camera's
left edge, the tiles 16 a metatile at `$7F:$80` (four rows of four), the attribute bytes at
`$81:$82`; camera `$7A:$62`, last screen `$78`, the section's top at the nametable row `$63 / 8`.
Rows that do not match the nametables (status bar, title, transitions) keep their margins empty.
While the game draws no columns (`$EA` bit 6: the bonus stage's endless sky) the margins repeat
the two nametables. Vertical sections (`$AB` bit 7) are one screen wide: their margins are empty.

## 3. Variables (extension RAM)

At `$3200` up: `WV_M $3200` (this frame's margin), `WV_MOBJ $3201` (the objects' margin: 0 with
the option off or in a vertical section), `WV_K $3202`, `WV_LB $3203`, `WV_RB $3204`,
`WV_FREEZE $3205`, `WV_TINT_ON $3206`, `WV_TINT $3207` (the flags of the object being drawn),
`WV_OFF $3208`, `WV_HI $3209`, `WV_NEED $320A`, `WV_E $320B`, `WV_SECL/H $320C-$320D` (the list the
memo is for), `WV_SVB $3210`, `WV_SVB2 $3211`, `WV_SVC3 $3212`, `WV_SV00/01 $3213-$3214`,
`WV_T0/T1 $3215-$3216`, `WV_DIR $3217`, `WV_MEMO_I $3218`, `WV_C $3219`, `WV_ATK $321A`;
per slot: `AHEAD $3220` (made ahead, not yet where the game makes it), `BEFORE $3240` (flags
before a making), `MADE $3250` / `MADE_C $3260` (its entry and column); the memo `MEMO_E $3230`
and `MEMO_C $3238` now `$3310` / `$3328` (24 places); the reserve: `RS_USED $3300`, `RS_F $3400`,
`WV_RES $3270`, `WV_INRES $3271`, `WV_RI $3272` (the entry at hand), `WV_LENT $3273`,
`WV_S83/S84 $3274-$3275`, `WV_PCL/PCH $3276-$3277` (the last camera), `WV_HAND $3278`,
`WV_DY $3279`, `WV_RSANY $327A`, `WV_DA $327B`, `WV_SAVE7 $3340` (slot 7's column while lent);
`$37F0`-`$37F7` the camera report.

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length.

| Group | Address | Replaces | With |
|---|---|---|---|
| core | `$E09C` | `JSR $C2C6` (main loop, the objects' sprites) | `JSR wide_frame` |
| core | `$C353` | `LDA $0620,X` (an object's sprites start) | `JSR wide_obj_begin` |
| core | `$C424` | `BMI $C439 / BIT $02` (a sprite's x) | `JMP wide_sprite_x` |
| core | `$C509` | `CMP #$C0 / BCS / JMP $C603` (removal, left) | `JMP wide_left_bound` |
| core | `$C559` | `CMP #$40 / BCC / JMP $C603` (removal, right) | `JMP wide_right_bound` |
| enemies | bank 11 `$B490` | `JSR $A03F` (the list's enemies at the edge) | `JSR wide_spawn` |
| enemies | bank 8 `$8033` | `LDA $0650,X` (the enemies' behaviours) | `JSR wide_ai_gate` |
| invincible | `$DBE7` | `LDA #$FF` (the damage: life - 1) | `LDA #$00` |
| enemies | bank 11 `$B4AD` | `JSR $A062` (the scroll's far call to `$C474`) | `JSR wide_scroll_far` |
| enemies | `$D660` | `JSR $C474` (a 4-pixel push of the objects) | `JSR wide_scroll` |
| enemies | bank 8 `$8009` | `$8026` (the enemies' routine in the far call table) | `wide_ai` |
| enemies | `$C33B` | `LDX $0F / LDY $17` (the sprite builder's end) | `JMP wide_spr_more` |
| enemies | `$F6B1` | `LDX $15 / RTS` (the free slot search's end) | `JMP wide_dup` |
| smooth_scroll | `$E099` | `JSR $CEB7` (the frame's logic) | `JSR wide_smooth` |

Checks: core, the removal `$C603`, where the sprite builder goes on (`$C44C`), the objects' scroll
moves (`$C4DD`, `$C52D`); enemies, bank 11's `$A03F` and the dispatch `$C003`, the routine making
an entry (`$F42D`, `$F4C9`), the free slot search `$F695`, the column steps the pass ahead copies
(bank 11 `$B7CA`, `$B801`), the scroll's moves `$C474`-`$C5FB`, bank 8's enemy loop `$8026`-`$805A`,
the sprite builder's slot and end (`$C31E`, `$C33F`).

## 5. Options

Zaxnes writes their bits at `$300A` (bits 8-15 at `$301D`) every frame.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, the objects as the original: the game's bounds, sprites on the screen only, nothing made ahead |
| 1 | `invincible` | Invincible | off | a component: the damage routine takes nothing from the life `$0702`; pits still kill |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$3006 = 255` (32 lines off, for the hack's work): no lag frame; with Zaxnes' yield (`idle_loop`), a frame that does not need it costs nothing more |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component: after the frame's logic, while playing (`$71 = 2`) a horizontal section, the camera `$7A:$62` reported, and the status bar's top (`$5A` x 32) under a section of fewer than 8 rows; the fraction is Jackie's sub-pixel (`$8C` / 32, behind him when he walks left, `$8F`) while he keeps his place on the screen (`$0610`), so the camera glides at his speed (1.5 px a frame walking). Checked 2026-12-26 (probe `SMOOTHLOG`, scene 1 walking right, 1800 frames): on the 650 frames the camera moved (651 at margin 0) the camera reported is the playfield's scroll the PPU drew less a constant 256 (the page, harmless), whole pixels equal at 1.5 px a frame with the fraction, lag 0: the next picture's |
| 4 | `level_select` | Level select (pause, then Select: next scene) / Sélecteur de niveau (pause, puis Select : scène suivante) | off | a component: the pause's test of Start (`$F251`, Japan `$F248`, `LDA $65 / AND #$10`); Select in the pause (`$6A` set) does what the game's end of a scene does (bank 10 `$9EFF`): `$073A`-`$073F` and `$07ED` cleared, `$C5` + 1 past the scenes it skips (`$0D`, `$15`, `$17`), `$070C` the same, `$0707` 2 (1 and `$0702` 6 for the scenes `$02`, `$0A`, `$0E`, `$11`, `$18`), `$0708` and `$72` 0, `$71` 3 (the scene's load); then the pause ends. Scene `$1D` is the last: it stays |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | the enemies made ahead asleep until where the game makes them; off, alive at once |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the asleep enemies grey |
| 7 | `jackie_attacks_4_3` | Jackie's attacks limited to 4:3 / Attaques de Jackie limitées au 4:3 | off | Jackie's objects (slots 1-6) keep the game's bounds (-64, 320); off, the wide ones |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | the reserve: 16 extra objects for the enemies made ahead; off, they take the game's slots while two of the nine are free |

The defaults are the common ones of every pack. Not offered, with the reason:
`margin_edge_spawns` (every enemy comes from the section's list, which the pass ahead already makes
at the wide edges; no other object is made at the screen's edge), `margin_freeze_slotless` (an
asleep enemy is the game's object in its slot).

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, Zaxnes'
`rust/tools` (`hackpack.py`), the source ROM.

```
python -I tools/build.py "Jackie Chan's Action Kung Fu (USA).nes" --pack build/jackiechan-usa-widescreen.zxpk
python -I tools/make_doc.py <zaxnes_zxpksources>/docs/hacks/jackiechan/WIDESCREEN-HACK.md
```

`WIDE_DEFINES=OVERCLOCK_LINES=0,NO_SLOWDOWN_LINES=0` builds a pack without overclock, to compare
with the game (with a margin of 0 every routine does what the code it replaces does: 3000 frames of
play give the game's RAM but for 19 frames of scratch bytes at section loads, converging).
`WIDE_DEFINES=KEEP_RESERVE` never hands an entry of the reserve to the game (probes: the reserve's
own run of the enemies; stage 1 at margin 248, their behaviours and moves as in slots). Stage 1 at
margin 248 (4000 frames, walking right): the enemies alive as before (6 at most, 2.75 on average,
2.86 asleep), the nine slots never all taken there; the reserve holds up to 5 entries asleep.

## 7. Limits

* An entry of the reserve touches nothing and is not hit (the game's collisions go over its slots):
  it is in the reserve in the margins, and on the screen only while fewer than two enemy slots
  are free (the original would not have made it at all).
* Vertical sections (falling through a shaft) are one screen wide: their margins are empty, and
  the objects keep the game's bounds there.
* An enemy alive in a margin moves and acts earlier than in the original (with the enemies awake);
  a flyer may cross the whole wide view. With the enemies asleep it is still, its first picture.
* The game's collisions compare the 9-bit x (an enemy in page + 256 is not hit at its low x:
  checked with an enemy put over Jackie in page + 256, neither hit nor hitting).
* Entries share their index between columns (the same kind and place): the memo is by entry and
  column, but the game's own rule (no second object of an entry alive) still applies, as in the
  original.
* More objects on the screen, more sprites: the game still turns which ones are left out each
  frame, so a crowded screen flickers more than on the console.
* Jackie's special attacks (Up + B with the power `$0706`) were not followed into the margins;
  `jackie_attacks_4_3` only gives his objects the game's or the wide bounds.

## Appendices

### A. `src/wide.s`

```asm
; Jackie Chan's Action Kung Fu (USA): the widescreen hack (Zaxnes, advanced mode).
;
; Assembled for $2000 (-D PACK): the zone fantôme, which Zaxnes shows to instruction fetches only
; from power-on, the extension unlocked; the game's data reads there still reach the PPU, so the
; code reads no data of its own. Its registers and RAM are at $3000-$3FFF, which the zone holds
; for its own instructions (widescreen MMC5: $5000-$5FFF stays the cartridge's). The background
; of the margins is not the hack's work: Zaxnes' margin decoder for the game draws it from the
; sections' maps. The hack does the objects:
;
;  * the game keeps an object's screen x on 9 bits: $0610,X and the page in $0600,X bit 6 (x +
;    256) or bit 7 (x - 256); it removes an object past 64 pixels left or right of the screen
;    as the screen scrolls ($C509, $C559). The hack moves those bounds 64 pixels past the wide
;    view's edges (at most -255 and 511);
;  * every sprite of an object within the wide view shows, with the high byte of its x (the game
;    hides a sprite past the screen, and one at x 248-255);
;  * the enemies of a section's list appear at the wide view's edges: as the screen scrolls the
;    game makes an entry when its column comes 13 pixels past the screen's edge ($F42D); the hack
;    makes it K = M / 32 columns ahead, M pixels farther, through the game's own routine. A memo
;    of the entries made ahead keeps the game from making them again when their column comes;
;  * with margin_freeze an enemy made ahead is asleep (drawn, its behaviour not run, grey with
;    margin_freeze_tint) until it comes within 16 pixels of the screen, where the game would have
;    made it; off, it lives at once;
;  * with margin_reserve the pass ahead takes a slot only when two of the nine enemy slots are
;    free, so that the game's own making at the screen's edge always finds one;
;  * an object that moved past those bounds by itself is removed as the scrolling would remove it
;    (its 9-bit x would wrap past -256 or 511);
;  * with jackie_attacks_4_3 (on) Jackie's objects (slots 1-6) keep the game's bounds;
;  * margin_enemies off, or a vertical section (one screen wide): the objects as the original;
;  * aids, components of their own: smooth scrolling (the camera reported after the frame's
;    logic), invincibility (in tools/build.py, no code).
;
; With a margin of 0 every routine does what the code it replaces does.

.ifdef PACK
EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
.else
EXT             = $5000
.endif
WIDE_HOST       = EXT + $002    ; R: the margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1, sprites free of the background extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
OPT_ENEMIES     = $01           ; bit 0: enemies in the margins
OPT_NO_SLOWDOWN = $04           ; bit 2: no slowdown
OPT_FREEZE      = $20           ; bit 5: enemies made ahead asleep until the game's place
OPT_TINT        = $40           ; bit 6: the asleep enemies in grey
OPT_ATTACKS_4_3 = $80           ; bit 7: Jackie's attacks kept to the original screen
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_HI_RESERVE  = $02           ; bit 9: a slot kept free for the game's own making
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n (+ 1: bit 0 grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 248           ; the widest margin the extension's 8-bit registers carry
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 32            ; pays for the hack's work and the margins' enemies
NO_SLOWDOWN_LINES = 255         ; with the option "No slowdown": the game never runs late
.endif
MEMO            = 24            ; entries made ahead the game has not reached yet, at most

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; margin objects live in (0: the option off, a vertical section)
WV_K            = EXT + $202    ; columns of 32 pixels the list's enemies are made ahead
WV_LB           = EXT + $203    ; the removal bounds: page -256 below LB, page +256 from RB
WV_RB           = EXT + $204
WV_FREEZE       = EXT + $205    ; non-zero: the enemies made ahead asleep
WV_TINT_ON      = EXT + $206    ; non-zero: the asleep enemies grey
WV_TINT         = EXT + $207    ; the flags of the sprites of the object being drawn
WV_OFF          = EXT + $208    ; a sprite's x offset
WV_HI           = EXT + $209    ; its x high byte
WV_NEED         = EXT + $20A    ; free enemy slots a pass ahead needs
WV_E            = EXT + $20B    ; an entry of the section's list
WV_SECL         = EXT + $20C    ; the list the memo is for ($8A:$8B)
WV_SECH         = EXT + $20D
WV_SVB          = EXT + $210    ; $B0, $B2 and $C3 kept around a pass ahead
WV_SVB2         = EXT + $211
WV_SVC3         = EXT + $212
WV_SV00         = EXT + $213    ; $00, $01 kept while the list is read
WV_SV01         = EXT + $214
WV_T0           = EXT + $215    ; scratch
WV_T1           = EXT + $216
WV_DIR          = EXT + $217    ; 0: the screen scrolls right, 1: left
WV_MEMO_I       = EXT + $218    ; the memo's next place
AHEAD           = EXT + $220    ; per slot: non-zero while an enemy made ahead is not yet where
                                ; the game would have made it
MEMO_E          = EXT + $310    ; the memo: entries made ahead (0: a free place),
MEMO_C          = EXT + $328    ; and the list's column they were made from (low byte)
WV_C            = EXT + $219    ; a list's column (low byte)
WV_ATK          = EXT + $21A    ; bit 7: Jackie's objects keep the game's bounds (attacks 4:3)
WV_PXP          = EXT + $21B    ; the smooth scrolling: Jackie's screen x at the last report
MADE            = EXT + $250    ; per slot: non-zero for an enemy made ahead (its entry),
MADE_C          = EXT + $260    ; and its column
BEFORE          = EXT + $240    ; per slot: its flags before a making
; The reserve (option margin_reserve, with margins): the enemies made ahead kept here, not in the
; game's nine enemy slots; each frame each takes its turn in slot 7, lent to it.
RS_MAX          = 16
RS_USED         = EXT + $300    ; per entry: non-zero in use
RS_F            = EXT + $400    ; field k of entry n at + 16 k + n: the object's column
WV_RES          = EXT + $270    ; non-zero: the reserve on
WV_INRES        = EXT + $271    ; non-zero: the enemies' loop runs an entry of the reserve
WV_RI           = EXT + $272    ; the entry at hand
WV_LENT         = EXT + $273    ; non-zero: slot 7 lent, its own object in WV_SAVE7
WV_S83          = EXT + $274    ; $83, $84 kept while slot 7 is lent
WV_S84          = EXT + $275
WV_PCL          = EXT + $276    ; the camera of the last frame (the reserve emptied on a jump)
WV_PCH          = EXT + $277
WV_HAND         = EXT + $278    ; a free slot for an entry handed to the game
WV_RSANY        = EXT + $27A    ; non-zero: an entry went in since the last emptying
WV_DA           = EXT + $27B    ; A kept through the free slot search's end
WV_DY           = EXT + $279    ; Y kept through the free slot search's end (its caller reads it)
WV_SAVE7        = EXT + $340    ; slot 7's column while lent ($340-$35C)

; The game.
OBJ_TO_OAM      = $C2C6         ; the objects' sprites, each frame
FRAME_LOGIC     = $CEB7         ; the frame's logic (the main loop's state machine)
REMOVE          = $C603         ; removes object X (it left the bounds)
SPRITE_NEXT     = $C44C         ; the sprite builder after a sprite's x
SPAWN           = $A03F         ; bank 11 at $A000: the list's enemies at the scrolling edge
SCROLL_FAR      = $A062         ; bank 11: the far call to $C474 the scrolling makes
SCROLL_OBJECTS  = $C474         ; the scroll's moves of every object ($06 the direction, $07 by)
MOVE_LEFT       = $C4DD         ; one object's moves ($C474's, X the slot)
MOVE_RIGHT      = $C52D
MOVE_DOWN       = $C57B
MOVE_UP         = $C5CC
AI_SLOT         = $802F         ; bank 8: the enemies' loop from slot X down (to slot 7)
AI_ROUTINE      = $8026         ; bank 8: the enemies' routine (its far call's entry)
SPRITE_OBJECT   = $C353
SPRITE_END      = $C33F
OBJ_FLAGS       = $0600         ; per slot: bit 0 scrolls with the screen, bit 6 x + 256,
                                ; bit 7 x - 256 (bits 4, 5: y), 0 a free slot
OBJ_X           = $0610
OBJ_ENTRY       = $05B0         ; the list's entry that made it
LIST            = $8A           ; pointer: the section's list, an entry a column of 32 pixels
ENTRIES         = $AC           ; pointer: two bytes an entry (place, kind)
COLUMN_R        = $B0           ; the list's columns at the screen's right and left edges,
COLUMN_L        = $B2           ; their pages in $C3 (bits 7, 6: right before 0, + 256;
PAGES           = $C3           ; bits 5, 4: left)
CAMERA_X        = $62
CAMERA_SCREEN   = $7A
LAST_SCREEN     = $78
SECTION_FLAGS   = $AB           ; bit 7: a vertical section
SCROLL_DIR      = $06           ; while the screen scrolls: bit 6 across, bit 1 left
NEW_CAMERA_X    = $08
GAME_STATE      = $71           ; 2 while playing
MAP_ROWS        = $5A
SPEED_FRAC      = $8C           ; Jackie's sub-pixel accumulator (32ths, $EBA4)
JACKIE_SCREEN_X = $0610         ; his x on the screen
JACKIE_DIR      = $8F           ; 0: he walks right, 1: left

.segment "CODE"

; ---------------------------------------------------------------------------------------------
; Each frame, before the objects' sprites (main loop, $E09C): the settings and the asleep enemies.
wide_frame:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    STA      WV_M
    STA      WIDE_REQ
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$02                       ; sprites free of the extents
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @late
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@late:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    LDA      WIDE_OPTIONS               ; the objects' margin: the option on, a horizontal section
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      SECTION_FLAGS
    BMI      @none
    LDA      WV_M
    JMP      @objects
@none:
    LDA      #$00
@objects:
    STA      WV_MOBJ
    LSR      A                          ; K = M / 32
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_K
    LDA      WV_MOBJ                    ; the bounds: 64 pixels past the view's edge, -255 / 511
    BNE      @wide
    LDA      #$C0                       ; the game's: -64, 320
    STA      WV_LB
    LDA      #$40
    STA      WV_RB
    BNE      @bounds
@wide:
    CLC
    ADC      #64
    BCC      @bound
    LDA      #$FF
@bound:
    STA      WV_RB
    EOR      #$FF                       ; LB = 256 - RB
    CLC
    ADC      #$01
    STA      WV_LB
@bounds:
    LDA      WV_MOBJ                    ; asleep and grey (options), with objects in the margins
    BEQ      @awake
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
@awake:
    STA      WV_FREEZE
    BEQ      @tint
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
@tint:
    STA      WV_TINT_ON
    LDA      #$00                       ; Jackie's attacks to 4:3 (option), with the margins
    LDX      WV_MOBJ
    BEQ      @attacks
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
@attacks:
    STA      WV_ATK
    LDA      #$02                       ; slots a pass ahead needs free: two, one kept for the
    STA      WV_NEED                    ; game's own making (with the reserve: made through it)
    LDA      WV_MOBJ
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
@reserve:
    STA      WV_RES
    ORA      WV_RSANY                   ; off and empty: nothing to do
    BEQ      @kept_out
    JSR      reserve_check
@kept_out:

    ; An enemy made ahead wakes within 16 pixels of the screen: x in [-16, 272).
    LDX      #$0F
@slot:
    LDA      OBJ_FLAGS,X                ; a free slot: no enemy made ahead (one that died stays in
    BNE      @live                      ; the memo: the game does not make it again)
    STA      MADE,X
    STA      AHEAD,X
    BEQ      @next
@live:
    LDA      AHEAD,X
    BEQ      @next
    LDA      OBJ_FLAGS,X
    ASL      A
    BMI      @right                     ; bit 6: x + 256
    BCC      @wake                      ; page 0
    LDA      OBJ_X,X                    ; bit 7: x - 256
    CMP      #$F0
    BCS      @wake
    BCC      @next
@right:
    LDA      OBJ_X,X
    CMP      #$10
    BCS      @next
@wake:
    LDA      #$00
    STA      AHEAD,X
@next:
    DEX
    BNE      @slot
    ; An object that moved past the bounds by itself goes as the scrolling would take it (its
    ; 9-bit x would wrap past -256 or 511).
    LDA      WV_MOBJ
    BEQ      @done
    LDX      #$0F
@limit:
    LDA      OBJ_FLAGS,X
    LSR      A                          ; bit 0: the object scrolls with the screen
    BCC      @kept
    AND      #$04                       ; bit 3: fixed on the screen
    BNE      @kept
    LDA      OBJ_FLAGS,X
    BPL      @plus
    LDA      OBJ_X,X
    JSR      wide_left_bound
    JMP      @kept
@plus:
    ASL      A
    BPL      @kept
    LDA      OBJ_X,X
    JSR      wide_right_bound
@kept:
    DEX
    BNE      @limit
@done:
    JMP      OBJ_TO_OAM

; ---------------------------------------------------------------------------------------------
; The sprite builder, an object's start ($C353): the flags of its sprites (grey when asleep).
wide_obj_begin:
    LDA      WV_TINT_ON
    BEQ      @flags
    LDA      AHEAD,X
    BEQ      @flags
    LDA      #$01
@flags:
    STA      WV_TINT
    LDA      $0620,X
    RTS

; ---------------------------------------------------------------------------------------------
; The sprite builder, a sprite's x ($C424): A its offset (signed), $03 the object's x, $02 its
; flags (bit 6 page + 256, bit 7 page - 256), X the sprite's OAM offset. Goes on at $C44C.
wide_sprite_x:
    STA      WV_OFF
    LDA      WV_MOBJ
    BNE      @wide
    ; The game's code: shown on [0, 248) (some cases [0, 256)).
    LDA      WV_OFF
    BMI      @neg
    BIT      $02
    BVS      @hide
    BMI      @carry
    BPL      @check
@neg:
    BIT      $02
    BVS      @check
    BMI      @hide
@carry:
    LDA      WV_OFF
    CLC
    ADC      $03
    STA      $0203,X
    BCS      @done
    BCC      @hide
@check:
    LDA      WV_OFF
    CLC
    ADC      $03
    BCS      @hide
    CMP      #$F8
    BCS      @hide
    STA      $0203,X
    BCC      @done
@hide:
    LDA      #$F4
    STA      $0200,X
@done:
    JMP      SPRITE_NEXT
@wide:
    ; x = page + object's x + offset, shown on [-M - 8, 256 + M).
    LDA      #$00
    BIT      $02
    BVC      @low
    LDA      #$01
    BNE      @page
@low:
    BPL      @page
    LDA      #$FF
@page:
    STA      WV_HI
    LDA      WV_OFF
    BPL      @add
    DEC      WV_HI
@add:
    CLC
    ADC      $03
    STA      $0203,X
    BCC      @range
    INC      WV_HI
@range:
    LDA      WV_HI
    BEQ      @show
    CMP      #$01
    BEQ      @past
    CMP      #$FF
    BNE      @hide
    LDA      WV_MOBJ                    ; left: x low + M + 8 >= 256
    CLC
    ADC      #$08
    BCS      @show
    ADC      $0203,X
    BCS      @show
    BCC      @hide
@past:
    LDA      $0203,X                    ; right: x low < M
    CMP      WV_MOBJ
    BCS      @hide
@show:
    LDA      WV_HI
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,X
    JMP      SPRITE_NEXT

; ---------------------------------------------------------------------------------------------
; The removal as the screen scrolls: an object in page - 256 below LB ($C509), in page + 256
; from RB ($C559), A its x. Removed objects leave the memo.
wide_left_bound:
    CPX      #$07                       ; Jackie's objects (slots 1-6) with his attacks to 4:3:
    BCS      @enemy                     ; the game's bound
    BIT      WV_ATK
    BPL      @enemy
    CMP      #$C0
    BCS      bound_keep
    BCC      bound_remove
@enemy:
    CMP      WV_LB
    BCS      bound_keep
    BCC      bound_remove
wide_right_bound:
    CPX      #$07
    BCS      @enemy
    BIT      WV_ATK
    BPL      @enemy
    CMP      #$40
    BCC      bound_keep
    BCS      bound_remove
@enemy:
    CMP      WV_RB
    BCC      bound_keep
bound_remove:
    JSR      forget_slot
    JMP      REMOVE
bound_keep:
    RTS

; Slot X leaves the hack's records (an enemy made ahead leaves the memo: the game may make it
; again when its column comes).
forget_slot:
    PHA
    TYA
    PHA
    LDA      #$00
    STA      AHEAD,X
    LDA      MADE_C,X                   ; an enemy made ahead leaves the memo: the game may make
    STA      WV_C                       ; it again when its column comes
    LDA      MADE,X
    JSR      memo_forget
    LDA      #$00
    STA      MADE,X
    PLA
    TAY
    PLA
    RTS

; A = an entry, WV_C its column: it leaves the memo (Z set when it was there).
memo_forget:
    BEQ      @out
    JSR      memo_has
    BNE      @out
    LDA      #$00
    STA      MEMO_E,Y
@out:
    RTS

; A = an entry, WV_C its column: Z set (Y its place) when the memo holds it.
memo_has:
    LDY      #MEMO - 1
@find:
    CMP      MEMO_E,Y
    BNE      @next
    PHA
    LDA      MEMO_C,Y
    CMP      WV_C
    BEQ      @found
    PLA
@next:
    DEY
    BPL      @find
    LDY      #$00                       ; Z clear
    INY
    RTS
@found:
    PLA                                 ; Z set (A non-zero: restore Z after the pull)
    LDA      #$00
    RTS

; ---------------------------------------------------------------------------------------------
; The list's enemies as the screen scrolls (bank 11, $B490: JSR $A03F).
wide_spawn:
    LDA      WV_K
    BNE      @wide
    JMP      SPAWN
@wide:
    LDA      LIST                       ; another section: a new memo
    CMP      WV_SECL
    BNE      @section
    LDA      LIST + 1
    CMP      WV_SECH
    BEQ      @same
@section:
    JSR      reserve_clear
    LDA      LIST
    STA      WV_SECL
    LDA      LIST + 1
    STA      WV_SECH
    LDA      #$00
    LDY      #MEMO - 1
@clear:
    STA      MEMO_E,Y
    DEY
    BPL      @clear
@same:
    BIT      SCROLL_DIR                 ; across only
    BVS      @across
    JMP      SPAWN
@across:
    LDA      SCROLL_DIR
    LSR      A
    LSR      A
    AND      #$01
    STA      WV_DIR
    ; The game's own column: an entry made ahead is not made again (it died in the margins).
    LDA      $00
    STA      WV_SV00
    LDA      $01
    STA      WV_SV01
    JSR      game_entry
    STA      WV_E
    BEQ      @game
    JSR      substep                    ; the game makes it now
    BNE      @mine
    LDA      WV_E
    JSR      memo_forget
    BEQ      @game
@mine:
    LDA      #$00                       ; not made ahead: the game's making as it is
    STA      WV_E
@game:
    LDA      WV_SV00
    STA      $00
    LDA      WV_SV01
    STA      $01
    JSR      slots_in_use
    JSR      SPAWN
    LDA      WV_E
    BEQ      @ahead
    JSR      new_slot
    BMI      @ahead
    LDA      #$00                       ; the one made ahead died: nothing
    STA      OBJ_FLAGS,X
    STA      $0650,X
@ahead:
    JSR      make_ahead
    RTS

; The enemy slots 7-15 in use, kept in BEFORE.
slots_in_use:
    LDX      #$0F
@slot:
    LDA      OBJ_FLAGS,X
    STA      BEFORE,X
    DEX
    CPX      #$06
    BNE      @slot
    RTS

; X = an enemy slot made since slots_in_use (N clear), or N set: none.
new_slot:
    LDX      #$07
@slot:
    LDA      OBJ_FLAGS,X
    BEQ      @next
    LDA      BEFORE,X
    BNE      @next
    LDA      #$00                       ; N clear
    RTS
@next:
    INX
    CPX      #$10
    BNE      @slot
    LDA      #$FF
    RTS

; Z set when this step of the scrolling is the one the game makes entry A at (its place's bits
; 0-1: which 8 pixels of its column of 32).
substep:
    ASL      A
    TAY
    LDA      (ENTRIES),Y
    AND      #$03
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T1
    LDA      NEW_CAMERA_X
    AND      #$18
    CMP      WV_T1
    RTS

; A = the entry the game reads at its column of the scrolling edge ($B0 or $B2 with their pages),
; 0 for none. Uses $00/$01.
game_entry:
    LDA      WV_DIR
    BNE      @left
    LDY      COLUMN_R
    STY      WV_C
    LDA      PAGES                      ; bit 7: before the list, bit 6: + 256
    JMP      list_entry
@left:
    LDY      COLUMN_L
    STY      WV_C
    LDA      PAGES
    ASL      A
    ASL      A
list_entry:
    BMI      @none
    ASL      A                          ; C = the page
    LDA      LIST
    STA      $00
    LDA      LIST + 1
    ADC      #$00
    STA      $01
    LDA      ($00),Y
    RTS
@none:
    LDA      #$00
    RTS

; The pass ahead: the list's entry K columns past the scrolling edge, made through the game's
; routine (its x moved by 32 K pixels), when the section goes on that far and slots are free.
make_ahead:
    LDA      CAMERA_SCREEN              ; T0 = the screen's left column (32 pixels)
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T0
    LDA      CAMERA_X
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_T0
    STA      WV_T0
    LDA      WV_DIR
    BNE      @left
    LDA      WV_T0                      ; right: column T0 + 8 + K within the section
    CLC
    ADC      #$08
    BCS      @out
    ADC      WV_K
    BCS      @out
    STA      WV_T0
    LDA      LAST_SCREEN
    ASL      A
    ASL      A
    ASL      A
    ORA      #$07
    CMP      WV_T0
    BCS      @slots
@out:
    RTS
@left:
    LDA      WV_T0                      ; left: column T0 - K at least 0
    SEC
    SBC      WV_K
    BCC      @out
@slots:
    LDX      #$07                       ; free enemy slots
    LDY      #$00
@free:
    LDA      OBJ_FLAGS,X
    BNE      @used
    INY
@used:
    INX
    CPX      #$10
    BNE      @free
    LDA      WV_RES                     ; the reserve with room: one free slot, else slot 7 lent
    BEQ      @rule
    STY      WV_T1
    JSR      reserve_room
    LDY      WV_T1
    BCC      @rule
    CPY      #$01
    BCS      @go
    JSR      lend_empty
    JMP      @go
@rule:
    CPY      WV_NEED
    BCC      @out
@go:
    LDA      COLUMN_R                   ; the game's columns K further
    STA      WV_SVB
    LDA      COLUMN_L
    STA      WV_SVB2
    LDA      PAGES
    STA      WV_SVC3
    LDX      WV_K
@step:
    LDA      WV_DIR
    BNE      @back
    INC      COLUMN_R                   ; as the game's $B7D3
    BNE      @stepped
    LDA      PAGES
    BPL      @plus
    AND      #$3F
    JMP      @pages
@plus:
    ORA      #$40
    JMP      @pages
@back:
    LDA      COLUMN_L                   ; as the game's $B81F
    DEC      COLUMN_L
    CMP      #$00
    BNE      @stepped
    LDA      PAGES
    AND      #$10
    BEQ      @minus
    LDA      PAGES
    AND      #$CF
    JMP      @pages
@minus:
    LDA      PAGES
    ORA      #$20
@pages:
    STA      PAGES
@stepped:
    DEX
    BNE      @step
    LDA      $00
    STA      WV_SV00
    LDA      $01
    STA      WV_SV01
    JSR      game_entry                 ; the entry there: none, made ahead already, or a marker
    STA      WV_E                       ; (kinds $FD-$FF: the section's events) left alone
    BEQ      @skip
    JSR      memo_has
    BNE      @entry
@skip:
    JMP      @restore
@entry:
    LDA      WV_E
    ASL      A
    TAY
    INY
    LDA      (ENTRIES),Y
    CMP      #$FD
    BCS      @skip
    LDA      WV_SV00
    STA      $00
    LDA      WV_SV01
    STA      $01
    JSR      slots_in_use
    JSR      SPAWN
    JSR      @restore
    JSR      new_slot
    BMI      @done
    LDA      #$01
    STA      AHEAD,X
    LDA      WV_E
    STA      MADE,X
    LDA      WV_C
    STA      MADE_C,X
    LDA      WV_K                       ; x moved by 32 K
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T1
    LDA      WV_DIR
    BNE      @leftx
    LDA      OBJ_X,X
    CLC
    ADC      WV_T1
    STA      OBJ_X,X
    JMP      @memo
@leftx:
    LDA      OBJ_X,X
    SEC
    SBC      WV_T1
    STA      OBJ_X,X
@memo:
    LDY      #MEMO - 1                  ; into the memo
@place:
    LDA      MEMO_E,Y
    BEQ      @put
    DEY
    BPL      @place
    LDY      WV_MEMO_I                  ; full: over the oldest place
    INY
    CPY      #MEMO
    BCC      @put
    LDY      #$00
@put:
    LDA      WV_E
    STA      MEMO_E,Y
    LDA      WV_C
    STA      MEMO_C,Y
    STY      WV_MEMO_I
    JSR      to_reserve                 ; with the reserve: out of the game's slots
@done:
    LDA      WV_LENT
    BEQ      @kept
    JSR      back_seven
@kept:
    RTS
@restore:
    LDA      WV_SVB
    STA      COLUMN_R
    LDA      WV_SVB2
    STA      COLUMN_L
    LDA      WV_SVC3
    STA      PAGES
    LDA      WV_SV00
    STA      $00
    LDA      WV_SV01
    STA      $01
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve. Emptied while it is off, out of play, in a vertical section or when the camera
; jumps (a death, a new section).
reserve_check:
    LDA      WV_RES
    BEQ      @empty
    LDA      GAME_STATE
    CMP      #$02
    BNE      @empty
    SEC
    LDA      CAMERA_X
    SBC      WV_PCL
    TAY
    LDA      CAMERA_SCREEN
    SBC      WV_PCH
    BEQ      @small
    CMP      #$FF
    BNE      @empty
    CPY      #$C0
    BCS      @keep
    BCC      @empty
@small:
    CPY      #$40
    BCC      @keep
@empty:
    JSR      reserve_clear
@keep:
    LDA      CAMERA_X
    STA      WV_PCL
    LDA      CAMERA_SCREEN
    STA      WV_PCH
    RTS

reserve_clear:
    LDA      WV_RSANY                   ; nothing to empty: the game's time as it was
    BEQ      @rts
    LDX      #RS_MAX - 1
    LDA      #$00
    STA      WV_RSANY
@clear:
    STA      RS_USED,x
    DEX
    BPL      @clear
@rts:
    RTS

; Entry WV_RI (Y) into slot X, slot X into it.
copy_in:
    LDY      WV_RI
    LDA      RS_F + 0,y
    STA      $0600,x
    LDA      RS_F + 16,y
    STA      $0610,x
    LDA      RS_F + 32,y
    STA      $0620,x
    LDA      RS_F + 48,y
    STA      $0630,x
    LDA      RS_F + 64,y
    STA      $0640,x
    LDA      RS_F + 80,y
    STA      $0650,x
    LDA      RS_F + 96,y
    STA      $0660,x
    LDA      RS_F + 112,y
    STA      $0670,x
    LDA      RS_F + 128,y
    STA      $0680,x
    LDA      RS_F + 144,y
    STA      $0690,x
    LDA      RS_F + 160,y
    STA      $06A0,x
    LDA      RS_F + 176,y
    STA      $06B0,x
    LDA      RS_F + 192,y
    STA      $06C0,x
    LDA      RS_F + 208,y
    STA      $06D0,x
    LDA      RS_F + 224,y
    STA      $06E0,x
    LDA      RS_F + 240,y
    STA      $06F0,x
    LDA      RS_F + 256,y
    STA      $0740,x
    LDA      RS_F + 272,y
    STA      $0750,x
    LDA      RS_F + 288,y
    STA      $0760,x
    LDA      RS_F + 304,y
    STA      $0770,x
    LDA      RS_F + 320,y
    STA      $0780,x
    LDA      RS_F + 336,y
    STA      $0790,x
    LDA      RS_F + 352,y
    STA      $01A0,x
    LDA      RS_F + 368,y
    STA      $01B0,x
    LDA      RS_F + 384,y
    STA      $01C0,x
    LDA      RS_F + 400,y
    STA      $05B0,x
    LDA      RS_F + 416,y
    STA      AHEAD,x
    LDA      RS_F + 432,y
    STA      MADE,x
    LDA      RS_F + 448,y
    STA      MADE_C,x
    RTS

copy_out:
    LDY      WV_RI
    LDA      $0600,x
    STA      RS_F + 0,y
    LDA      $0610,x
    STA      RS_F + 16,y
    LDA      $0620,x
    STA      RS_F + 32,y
    LDA      $0630,x
    STA      RS_F + 48,y
    LDA      $0640,x
    STA      RS_F + 64,y
    LDA      $0650,x
    STA      RS_F + 80,y
    LDA      $0660,x
    STA      RS_F + 96,y
    LDA      $0670,x
    STA      RS_F + 112,y
    LDA      $0680,x
    STA      RS_F + 128,y
    LDA      $0690,x
    STA      RS_F + 144,y
    LDA      $06A0,x
    STA      RS_F + 160,y
    LDA      $06B0,x
    STA      RS_F + 176,y
    LDA      $06C0,x
    STA      RS_F + 192,y
    LDA      $06D0,x
    STA      RS_F + 208,y
    LDA      $06E0,x
    STA      RS_F + 224,y
    LDA      $06F0,x
    STA      RS_F + 240,y
    LDA      $0740,x
    STA      RS_F + 256,y
    LDA      $0750,x
    STA      RS_F + 272,y
    LDA      $0760,x
    STA      RS_F + 288,y
    LDA      $0770,x
    STA      RS_F + 304,y
    LDA      $0780,x
    STA      RS_F + 320,y
    LDA      $0790,x
    STA      RS_F + 336,y
    LDA      $01A0,x
    STA      RS_F + 352,y
    LDA      $01B0,x
    STA      RS_F + 368,y
    LDA      $01C0,x
    STA      RS_F + 384,y
    LDA      $05B0,x
    STA      RS_F + 400,y
    LDA      AHEAD,x
    STA      RS_F + 416,y
    LDA      MADE,x
    STA      RS_F + 432,y
    LDA      MADE_C,x
    STA      RS_F + 448,y
    RTS

; Slot X emptied (its column and the hack's records).
slot_clear:
    LDA      #$00
    STA      $0600,x
    STA      $0610,x
    STA      $0620,x
    STA      $0630,x
    STA      $0640,x
    STA      $0650,x
    STA      $0660,x
    STA      $0670,x
    STA      $0680,x
    STA      $0690,x
    STA      $06A0,x
    STA      $06B0,x
    STA      $06C0,x
    STA      $06D0,x
    STA      $06E0,x
    STA      $06F0,x
    STA      $0740,x
    STA      $0750,x
    STA      $0760,x
    STA      $0770,x
    STA      $0780,x
    STA      $0790,x
    STA      $01A0,x
    STA      $01B0,x
    STA      $01C0,x
    STA      $05B0,x
    STA      AHEAD,x
    STA      MADE,x
    STA      MADE_C,x
    RTS

; Slot 7 lent: its object kept aside (and $83, $84), entry WV_RI put in; given back.
lend_seven:
    LDA      $0600 + 7
    STA      WV_SAVE7 + 0
    LDA      $0610 + 7
    STA      WV_SAVE7 + 1
    LDA      $0620 + 7
    STA      WV_SAVE7 + 2
    LDA      $0630 + 7
    STA      WV_SAVE7 + 3
    LDA      $0640 + 7
    STA      WV_SAVE7 + 4
    LDA      $0650 + 7
    STA      WV_SAVE7 + 5
    LDA      $0660 + 7
    STA      WV_SAVE7 + 6
    LDA      $0670 + 7
    STA      WV_SAVE7 + 7
    LDA      $0680 + 7
    STA      WV_SAVE7 + 8
    LDA      $0690 + 7
    STA      WV_SAVE7 + 9
    LDA      $06A0 + 7
    STA      WV_SAVE7 + 10
    LDA      $06B0 + 7
    STA      WV_SAVE7 + 11
    LDA      $06C0 + 7
    STA      WV_SAVE7 + 12
    LDA      $06D0 + 7
    STA      WV_SAVE7 + 13
    LDA      $06E0 + 7
    STA      WV_SAVE7 + 14
    LDA      $06F0 + 7
    STA      WV_SAVE7 + 15
    LDA      $0740 + 7
    STA      WV_SAVE7 + 16
    LDA      $0750 + 7
    STA      WV_SAVE7 + 17
    LDA      $0760 + 7
    STA      WV_SAVE7 + 18
    LDA      $0770 + 7
    STA      WV_SAVE7 + 19
    LDA      $0780 + 7
    STA      WV_SAVE7 + 20
    LDA      $0790 + 7
    STA      WV_SAVE7 + 21
    LDA      $01A0 + 7
    STA      WV_SAVE7 + 22
    LDA      $01B0 + 7
    STA      WV_SAVE7 + 23
    LDA      $01C0 + 7
    STA      WV_SAVE7 + 24
    LDA      $05B0 + 7
    STA      WV_SAVE7 + 25
    LDA      AHEAD + 7
    STA      WV_SAVE7 + 26
    LDA      MADE + 7
    STA      WV_SAVE7 + 27
    LDA      MADE_C + 7
    STA      WV_SAVE7 + 28
    LDA      $83
    STA      WV_S83
    LDA      $84
    STA      WV_S84
    LDA      #$01
    STA      WV_LENT
    LDX      #$07
    JMP      copy_in

back_seven:
    LDA      WV_SAVE7 + 0
    STA      $0600 + 7
    LDA      WV_SAVE7 + 1
    STA      $0610 + 7
    LDA      WV_SAVE7 + 2
    STA      $0620 + 7
    LDA      WV_SAVE7 + 3
    STA      $0630 + 7
    LDA      WV_SAVE7 + 4
    STA      $0640 + 7
    LDA      WV_SAVE7 + 5
    STA      $0650 + 7
    LDA      WV_SAVE7 + 6
    STA      $0660 + 7
    LDA      WV_SAVE7 + 7
    STA      $0670 + 7
    LDA      WV_SAVE7 + 8
    STA      $0680 + 7
    LDA      WV_SAVE7 + 9
    STA      $0690 + 7
    LDA      WV_SAVE7 + 10
    STA      $06A0 + 7
    LDA      WV_SAVE7 + 11
    STA      $06B0 + 7
    LDA      WV_SAVE7 + 12
    STA      $06C0 + 7
    LDA      WV_SAVE7 + 13
    STA      $06D0 + 7
    LDA      WV_SAVE7 + 14
    STA      $06E0 + 7
    LDA      WV_SAVE7 + 15
    STA      $06F0 + 7
    LDA      WV_SAVE7 + 16
    STA      $0740 + 7
    LDA      WV_SAVE7 + 17
    STA      $0750 + 7
    LDA      WV_SAVE7 + 18
    STA      $0760 + 7
    LDA      WV_SAVE7 + 19
    STA      $0770 + 7
    LDA      WV_SAVE7 + 20
    STA      $0780 + 7
    LDA      WV_SAVE7 + 21
    STA      $0790 + 7
    LDA      WV_SAVE7 + 22
    STA      $01A0 + 7
    LDA      WV_SAVE7 + 23
    STA      $01B0 + 7
    LDA      WV_SAVE7 + 24
    STA      $01C0 + 7
    LDA      WV_SAVE7 + 25
    STA      $05B0 + 7
    LDA      WV_SAVE7 + 26
    STA      AHEAD + 7
    LDA      WV_SAVE7 + 27
    STA      MADE + 7
    LDA      WV_SAVE7 + 28
    STA      MADE_C + 7
    LDA      WV_S83
    STA      $83
    LDA      WV_S84
    STA      $84
    LDA      #$00
    STA      WV_LENT
    RTS

; After a turn in slot 7: gone (removed: the entry free), else back into the entry.
turn_end:
    LDX      #$07
    LDA      OBJ_FLAGS,x
    BNE      @alive
    LDY      WV_RI
    STA      RS_USED,y
    JMP      back_seven
@alive:
    JSR      copy_out
    JMP      back_seven

; Slot 7 lent empty, for a making (its object, $83 and $84 kept aside).
lend_empty:
    LDA      #$00
    STA      WV_RI
    JSR      lend_seven
    LDX      #$07
    JSR      slot_clear
    LDX      #$07
    RTS

; C set when the reserve has room.
reserve_room:
    LDX      #RS_MAX - 1
@look:
    LDA      RS_USED,x
    BEQ      @yes
    DEX
    BPL      @look
    CLC
    RTS
@yes:
    SEC
    RTS

; Object X woken within 16 pixels of the screen, x in [-16, 272) (as wide_frame wakes a slot's).
wake_check:
    LDA      AHEAD,x
    BEQ      @no
    LDA      OBJ_FLAGS,x
    ASL      A
    BMI      @right
    BCC      @wake
    LDA      OBJ_X,x
    CMP      #$F0
    BCS      @wake
    RTS
@right:
    LDA      OBJ_X,x
    CMP      #$10
    BCS      @no
@wake:
    LDA      #$00
    STA      AHEAD,x
@no:
    RTS

; Object X past the bounds by its own move: removed as the scrolling would (as wide_frame does).
limit_check:
    LDA      OBJ_FLAGS,x
    LSR      A
    BCC      @kept
    AND      #$04
    BNE      @kept
    LDA      OBJ_FLAGS,x
    BPL      @plus
    LDA      OBJ_X,x
    JMP      wide_left_bound
@plus:
    ASL      A
    BPL      @kept
    LDA      OBJ_X,x
    JMP      wide_right_bound
@kept:
    RTS

; ---------------------------------------------------------------------------------------------
; The scroll's moves of the objects: the game's, then each entry of the reserve in slot 7 moved
; the same way (its removal past the bounds the game's). The scrolling calls them through bank
; 11's far call ($B4AD, in place of JSR $A062); a 4-pixel push through $D660 (JSR $C474).
wide_scroll_far:
    JSR      SCROLL_FAR
    JMP      reserve_scroll
wide_scroll:
    JSR      SCROLL_OBJECTS
reserve_scroll:
    PHA
    LDA      WV_RES
    BEQ      @done
    LDA      #$00
    STA      WV_RI
@entry:
    LDY      WV_RI
    LDA      RS_USED,y
    BEQ      @next
    JSR      lend_seven
    LDX      #$07
    LDA      OBJ_FLAGS,x
    LSR      A
    BCC      @still
    JSR      scroll_one
@still:
    JSR      turn_end
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCC      @entry
@done:
    PLA
    RTS

; Object X moved as $C474 moves one, by the direction $06 and the distance $07.
scroll_one:
    LDA      SCROLL_DIR
    LSR      A
    BCC      @right
    JMP      MOVE_LEFT
@right:
    LSR      A
    BCC      @down
    JMP      MOVE_RIGHT
@down:
    LSR      A
    BCC      @up
    JMP      MOVE_DOWN
@up:
    JMP      MOVE_UP

; ---------------------------------------------------------------------------------------------
; The enemies' routine (bank 8 $8026, through its far call's table at $8009): the game's loop
; over slots 15-7, then each entry of the reserve runs in slot 7 (the loop entered for that slot
; alone), woken and kept to the bounds as the game's in wide_frame; woken with two slots free,
; it goes to one: the game's own.
wide_ai:
    JSR      AI_ROUTINE
    LDA      WV_INRES
    BNE      @rts
    LDA      WV_RES
    BEQ      @rts
    LDA      #$01
    STA      WV_INRES
    LDA      #$00
    STA      WV_RI
@entry:
    LDY      WV_RI
    LDA      RS_USED,y
    BEQ      @next
    JSR      lend_seven
    JSR      ai_seven
    LDX      #$07
    LDA      OBJ_FLAGS,x
    BEQ      @gone
    JSR      wake_check
    JSR      limit_check
    LDX      #$07
    LDA      OBJ_FLAGS,x
    BEQ      @gone
    LDA      AHEAD,x
    BNE      @gone
    JSR      two_free
    BCC      @gone
    LDY      WV_RI                      ; to slot WV_HAND: the game's object from then on
    LDA      #$00
    STA      RS_USED,y
    LDX      WV_HAND
    JSR      copy_out_seven
    JSR      back_seven
    JMP      @next
@gone:
    JSR      turn_end
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCC      @entry
    LDA      #$00
    STA      WV_INRES
    LDX      #$06                       ; as the loop leaves it
@rts:
    RTS

ai_seven:
    LDX      #$07
    JMP      AI_SLOT

; Slot 7's column into slot X (a hand-over).
copy_out_seven:
    LDA      $0600 + 7
    STA      $0600,x
    LDA      $0610 + 7
    STA      $0610,x
    LDA      $0620 + 7
    STA      $0620,x
    LDA      $0630 + 7
    STA      $0630,x
    LDA      $0640 + 7
    STA      $0640,x
    LDA      $0650 + 7
    STA      $0650,x
    LDA      $0660 + 7
    STA      $0660,x
    LDA      $0670 + 7
    STA      $0670,x
    LDA      $0680 + 7
    STA      $0680,x
    LDA      $0690 + 7
    STA      $0690,x
    LDA      $06A0 + 7
    STA      $06A0,x
    LDA      $06B0 + 7
    STA      $06B0,x
    LDA      $06C0 + 7
    STA      $06C0,x
    LDA      $06D0 + 7
    STA      $06D0,x
    LDA      $06E0 + 7
    STA      $06E0,x
    LDA      $06F0 + 7
    STA      $06F0,x
    LDA      $0740 + 7
    STA      $0740,x
    LDA      $0750 + 7
    STA      $0750,x
    LDA      $0760 + 7
    STA      $0760,x
    LDA      $0770 + 7
    STA      $0770,x
    LDA      $0780 + 7
    STA      $0780,x
    LDA      $0790 + 7
    STA      $0790,x
    LDA      $01A0 + 7
    STA      $01A0,x
    LDA      $01B0 + 7
    STA      $01B0,x
    LDA      $01C0 + 7
    STA      $01C0,x
    LDA      $05B0 + 7
    STA      $05B0,x
    LDA      AHEAD + 7
    STA      AHEAD,x
    LDA      MADE + 7
    STA      MADE,x
    LDA      MADE_C + 7
    STA      MADE_C,x
    RTS

; Carry set, WV_HAND a free enemy slot (8-15), when two of them are free.
two_free:
    LDY      #$00
    LDX      #$0F
@look:
    LDA      OBJ_FLAGS,x
    BNE      @used
    STX      WV_HAND
    INY
@used:
    DEX
    CPX      #$07
    BNE      @look
.ifdef KEEP_RESERVE
    CPY      #$0A                       ; probes: never handed over, the reserve's own run
.else
    CPY      #$02
.endif
    RTS

; ---------------------------------------------------------------------------------------------
; The objects' sprites, past the last slot ($C33B, in place of LDX $0F / LDY $17): each entry
; of the reserve drawn in slot 7 lent, as the builder draws a slot, then the builder's end.
wide_spr_more:
    LDA      WV_RES
    BEQ      @done
    LDA      #$00
    STA      WV_RI
@entry:
    LDY      WV_RI
    LDA      RS_USED,y
    BEQ      @next
    JSR      lend_seven
    LDX      #$07
    LDA      OBJ_FLAGS,x
    STA      $02
    ASL      A
    ASL      A
    STA      $00
    AND      #$0C
    CMP      #$0C
    BNE      @hidden
    JSR      SPRITE_OBJECT
@hidden:
    JSR      back_seven
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCC      @entry
@done:
    LDX      $0F
    LDY      $17
    JMP      SPRITE_END

; ---------------------------------------------------------------------------------------------
; The free slot search's end ($F6B1, in place of LDX $15 / RTS: $13 the entry): an entry alive in
; the reserve is alive, none made (X = 0).
wide_dup:
    STA      WV_DA                      ; A, Y as the search leaves them (its caller reads them)
    LDA      WV_RES
    BEQ      @free
    STY      WV_DY
    LDY      #RS_MAX - 1
@look:
    LDA      RS_USED,y
    BEQ      @next
    LDA      RS_F + 400,y
    CMP      $13
    BEQ      @alive
@next:
    DEY
    BPL      @look
    LDY      WV_DY
@free:
    LDA      WV_DA
    LDX      $15
    RTS
@alive:
    LDY      WV_DY
    LDA      $13                        ; as the game's own find leaves A
    LDX      #$00
    RTS

; An enemy made ahead (slot X, by make_ahead) into the reserve, while it has room (C set).
to_reserve:
    LDA      WV_RES
    BEQ      @no
    LDY      #RS_MAX - 1
@room:
    LDA      RS_USED,y
    BEQ      @put
    DEY
    BPL      @room
@no:
    CLC
    RTS
@put:
    STY      WV_RI
    LDA      #$01
    STA      RS_USED,y
    STA      WV_RSANY
    JSR      copy_out
    JSR      slot_clear
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The enemies' behaviours (bank 8, $8033: LDA $0650,X / BEQ none): an asleep enemy has none
; (once its behaviour gave it a picture).
wide_ai_gate:
    LDA      WV_FREEZE
    BEQ      @run
    LDA      AHEAD,X
    BEQ      @run
    LDA      $0630,X                    ; until it has a picture ($FE: none yet), it runs
    CMP      #$FE
    BEQ      @run
    LDA      #$00
    RTS
@run:
    LDA      $0650,X
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (aid): the frame's logic, then the camera the next picture shows, while
; playing a horizontal section.
wide_smooth:
    JSR      FRAME_LOGIC
    LDA      GAME_STATE
    CMP      #$02
    BNE      @none
    LDA      SECTION_FLAGS
    BMI      @none
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_SCREEN
    STA      REPORT + 2
    JSR      wide_fraction
    LDA      MAP_ROWS                   ; the status bar under 6 rows of 32 pixels
    CMP      #$08
    BCS      @across
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      REPORT + 7
    LDA      #$10
    BNE      @report
@across:
    LDA      #$00
@report:
    ORA      WV_T0                      ; across, with its fraction when there is one
    STA      REPORT
@none:
    RTS

; The fraction of the camera across: the camera follows Jackie, whose x is its pixels plus
; $8C / 32 (the game's accumulator of his speed, $EBA4), the fraction behind him when he walks
; left ($8F). Taken while Jackie keeps his place on the screen ($0610), the camera following
; him or both still; when he walks in a still screen (a wall, the section's end, his own
; space) the camera shows its whole pixel. Out: WV_T0 the status's across bits.
wide_fraction:
    LDX      JACKIE_SCREEN_X
    LDA      #$01
    STA      WV_T0
    CPX      WV_PXP
    STX      WV_PXP
    BNE      @whole
    LDA      SPEED_FRAC
    AND      #$1F
    BEQ      @whole
    ASL      A
    ASL      A
    ASL      A
    LDX      JACKIE_DIR
    BEQ      @right
    EOR      #$FF                       ; left: the camera's pixel less the fraction
    CLC
    ADC      #$01
    PHA
    LDA      REPORT + 1
    BNE      @low
    DEC      REPORT + 2
@low:
    DEC      REPORT + 1
    PLA
@right:
    STA      REPORT + 3
    LDA      #$03
    STA      WV_T0
@whole:
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the pause's test of Start ($F251, Japan $F248, in
; place of LDA $65 / AND #$10). Select in the pause ($6A set) goes to the next scene as the game's
; end of a scene does (bank 10 $9EFF: its counters cleared, $C5 + 1 past the scenes it skips, the
; scene's set-up $0707, the state $71 to the scene's load) and ends the pause (A as Start's).
LAST_SCENE      = $1D

wide_pause:
    LDA     $6A
    BEQ     @plain
    LDA     $65
    AND     #$20
    BEQ     @plain
    LDX     $C5
    CPX     #LAST_SCENE
    BCS     @unpause
    LDY     #$05
    LDA     #$00
@clear:
    STA     $073A,y
    DEY
    BPL     @clear
    STA     $07ED
    INX
    CPX     #$15
    BNE     :+
    INX
:   CPX     #$17
    BNE     :+
    INX
:   CPX     #$0D
    BNE     :+
    INX
:   STX     $C5
    STX     $070C
    LDA     #$02
    CPX     #$02
    BEQ     @boss
    CPX     #$18
    BEQ     @boss
    CPX     #$0A
    BEQ     @boss
    CPX     #$11
    BEQ     @boss
    CPX     #$0E
    BNE     @set
@boss:
    LDA     #$06
    STA     $0702
    LDA     #$01
@set:
    STA     $0707
    LDA     #$00
    STA     $0708
    STA     $72
    LDA     #$03
    STA     $71
@unpause:
    LDA     #$10
    RTS
@plain:
    LDA     $65
    AND     #$10
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Jackie Chan's Action Kung Fu (USA) widescreen hack pack.

Usage: python -I tools/build.py <Jackie Chan's Action Kung Fu (USA), (Europe) or Jackie Chan (Japan)
       .nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3, each hook a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked by Zaxnes before it applies them; the
widescreen in two groups ("core", Base: the settings, the sprites in the margins, the removal
bounds; "enemies", needing it: the section's enemies made ahead and asleep), with checks of the
game's code the hack relies on; "invincible" and "smooth_scroll" components of their own.
src/wide.s is assembled with PACK for $2000, the zone fantôme, which Zaxnes shows to instruction
fetches from power-on, the extension unlocked (its registers and RAM at $3000). Nothing goes in
the game's free space and the ROM keeps its size. WIDE_DEFINES (comma separated) adds ca65
defines, e.g. OVERCLOCK_LINES=0,NO_SLOWDOWN_LINES=0 to compare with the game.

Jackie Chan's Action Kung Fu (Europe) has the USA's code at the same places: the same pack, PAL.
Jackie Chan (Japan) has the same code and RAM, some of it moved (JAPAN_PLACES): its own pack.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x45A41784
EUROPE = 0x7AE5C002             # Jackie Chan's Action Kung Fu (Europe), PAL
JAPAN = 0x59280BEC              # Jackie Chan (Japan)
NAMES = {SOURCE_CRC: "Jackie Chan's Action Kung Fu (USA)",
         EUROPE: "Jackie Chan's Action Kung Fu (Europe)", JAPAN: 'Jackie Chan (Japan)'}
# Where Jackie Chan (Japan) has the USA's places the pack hooks or checks (the same instructions
# and RAM, only jump targets moved): bank 11's scroll from $B400 on 21 bytes earlier, the damage
# 9 bytes later, the enemies' making from $F400 on 9 earlier.
JAPAN_PLACES = {0xF251: 0xF248, 0xB490: 0xB47B, 0xDBE7: 0xDBF0, 0xF42D: 0xF424, 0xF4C9: 0xF4C0, 0xF695: 0xF68C,
                0xB7CA: 0xB7B5, 0xB801: 0xB7EC, 0xD660: 0xD679, 0xF6B1: 0xF6A8,
                0xB4AD: 0xB498}
BANK_SIZE = 0x2000
PACK_START = 0x2000
PACK_SIZE = 0x1000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def offset_of(bank, address):
    if address >= 0xC000:
        bank = 14 if address < 0xE000 else 15
    return bank * BANK_SIZE + (address & 0x1FFF)


def pack_place(offset, address):
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def hooks(sym):
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([0xEA]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    # The main loop: the settings and the asleep enemies, before the objects' sprites.
    put(None, 0xE09C, '20 c6 c2', jsr(sym['wide_frame']))
    # The sprite builder: an object's start (its sprites' flags), each sprite's x.
    put(None, 0xC353, 'bd 20 06', jsr(sym['wide_obj_begin']))
    put(None, 0xC424, '30 13 24 02', jmp(sym['wide_sprite_x']))
    # The removal of an object as the screen scrolls, left and right.
    put(None, 0xC509, 'c9 c0 b0 03 4c 03 c6', jmp(sym['wide_left_bound']))
    put(None, 0xC559, 'c9 40 90 03 4c 03 c6', jmp(sym['wide_right_bound']))
    # Bank 11 (at $A000): the list's enemies as the screen scrolls.
    put(11, 0xB490, '20 3f a0', jsr(sym['wide_spawn']))
    # Bank 8: the enemies' behaviours (an asleep one has none).
    put(8, 0x8033, 'bd 50 06', jsr(sym['wide_ai_gate']))
    # The reserve (margin_reserve): the scroll's moves, the enemies' loop's end, the sprite
    # builder past the last slot, and the free slot search (an entry alive in the reserve).
    put(11, 0xB4AD, '20 62 a0', jsr(sym['wide_scroll_far']))
    put(None, 0xD660, '20 74 c4', jsr(sym['wide_scroll']))
    put(8, 0x8009, '26 80', bytes([sym['wide_ai'] & 0xFF, sym['wide_ai'] >> 8]))
    put(None, 0xC33B, 'a6 0f a4 17', jmp(sym['wide_spr_more']))
    put(None, 0xF6B1, 'a6 15 60', jmp(sym['wide_dup']))
    return out


# The enemies group: the list's enemies made ahead and asleep.
ENEMIES = {0xB490, 0x8033, 0xB4AD, 0xD660, 0x8009, 0xC33B, 0xF6B1}

# The game's code the hack relies on: (bank, address, length). Core: the removal it jumps to,
# where the sprite builder goes on, the scroll's moves of the objects it hooks. Enemies: the
# routine making the list's enemies (bank 11's entry, the fixed bank's body), the column steps the
# pass ahead copies, the free-slot search.
CHECKS = {
    'core': [(None, 0xC603, 3), (None, 0xC44C, 3), (None, 0xC4DD, 0x2C), (None, 0xC52D, 0x2C)],
    'enemies': [(11, 0xA03F, 5), (None, 0xC003, 3), (None, 0xF42D, 0x9C), (None, 0xF4C9, 0x77),
                (None, 0xF695, 0x1C), (11, 0xB7CA, 0x37), (11, 0xB801, 0x3D),
                (None, 0xC474, 0x4D), (8, 0x802F, 0x2C), (None, 0xC31E, 0x1D), (None, 0xC33F, 0x14), (8, 0x8026, 0x09),
                (None, 0xC57B, 0x30), (None, 0xC5CC, 0x30)],
}

# The aids, components of their own: no damage (the damage routine adds 0 to the life instead
# of -1; pits still kill); the smooth scrolling (the frame's logic, then the camera reported).
INVINCIBLE = [(None, 0xDBE7, 'a9 ff', 'a9 00')]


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
    # WSL started from some processes does not see every Windows drive: the source and the
    # build go through a folder of the temporary directory (on C:).
    import tempfile
    work = tempfile.mkdtemp()
    try:
        src = os.path.join(work, 'wide.s')
        shutil.copy(os.path.join(ROOT, 'src', 'wide.s'), src)
        cfg = os.path.join(work, 'wide.cfg')
        open(cfg, 'w', newline='\n').write(
            f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
            'fill = yes, fillval = $FF, file = %O; }\n'
            'SEGMENTS { CODE: load = CODE, type = ro; }\n')
        obj = os.path.join(work, 'wide.o')
        binary = os.path.join(work, 'wide.bin')
        labels = os.path.join(work, 'wide.labels')
        subprocess.run(tool('ca65') + ['-g'] + [a for d in defines for a in ('-D', d)]
                       + [wsl_path(src), '-o', wsl_path(obj)], check=True)
        subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                       wsl_path(labels), wsl_path(obj)], check=True)
        for name in ('wide.bin', 'wide.labels'):
            shutil.copy(os.path.join(work, name), os.path.join(build, name))
        code = open(binary, 'rb').read()
        sym = {}
        for line in open(labels):
            parts = line.split()
            if len(parts) >= 3 and parts[0] == 'al':
                sym[parts[2].lstrip('.')] = int(parts[1], 16)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return code, sym


def pack(data, crc, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(['PACK'] + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    japan = crc == JAPAN

    def moved(address):
        return JAPAN_PLACES.get(address, address) if japan else address

    def place(bank, address):
        address = moved(address)
        return pack_place(offset_of(bank, address), address)

    pack = hackpack.Pack(NAMES[crc] + ' widescreen', code[:used],
                         region='pal' if crc == EUROPE else 'ntsc', mappers=(4,))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    for bank, address, original, new in hooks(sym):
        at = offset_of(bank, moved(address))
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        group = 'enemies' if address in ENEMIES else 'core'
        groups[group].hook(*place(bank, address), bytes(original), bytes(new))
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    for bank, address, original, new in INVINCIBLE:
        at = offset_of(bank, moved(address))
        assert data[at:at + 2] == bytes.fromhex(original), f'${address:04X}: not the expected bytes'
        aid.hook(*place(bank, address), original, bytes.fromhex(new))
    # Level select: the pause's test of Start; Select in the pause goes to the next scene.
    at = offset_of(None, moved(0xF251))
    assert data[at:at + 4] == bytes.fromhex('a5 65 29 10'), 'the pause\'s test of Start'
    pack.component('level_select').group(
        'level_select', label='Level select (pause, then Select: next scene)',
        label_fr='Sélecteur de niveau (pause, puis Select : scène suivante)').hook(
        *place(None, 0xF251), 'a5 65 29 10', jsr(sym['wide_pause']))
    smooth = pack.component('smooth_scroll').group('smooth_scroll',
                                                   label='Smooth scrolling (from game RAM)',
                                                   label_fr='Défilement lissé (RAM du jeu)')
    smooth.hook(*place(None, 0xE099), '20 b7 ce', jsr(sym['wide_smooth']))
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, 0x20000)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(g.hooks)) for g in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in NAMES, "not Jackie Chan's Action Kung Fu (USA), (Europe) or Jackie Chan (Japan)"
    assert len(sys.argv) > 3 and sys.argv[2] == '--pack', __doc__
    pack(data, crc, sys.argv[3])


if __name__ == '__main__':
    main()
```
