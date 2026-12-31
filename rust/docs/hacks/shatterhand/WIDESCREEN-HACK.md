# Shatterhand (USA): the widescreen hack

This document describes completely the modification of *Shatterhand (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

The background of the margins is not the hack's work: the emulator's Shatterhand margin decoder
(`zax-nes/src/wide_decode/shatterhand.rs`) reads the stage's map in PRG-ROM and widens the
unpatched game on its own. The hack is the game's **advanced mode**: the sprites, and the objects,
which are kept, made and shown in the margins.

The game was studied from the owner's disassembly (`shatterhandwide/disasm`, a byte-identical
rebuild, `disasm/SOURCE.txt`; a linear listing at the runtime addresses in `disasm/linear`, made by
`tools/disasm.py`). Caution: the owner's files show every switchable bank at `$8000`; the game maps
bank n at `$8000` and n + 1 at `$A000`, so an odd bank's `L_8xxx` runs at `$Axxx`.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Shatterhand (USA)*, MMC3, 128 KiB PRG (16 banks of 8 KiB, banks 14 and 15 fixed at `$C000`-`$FFFF`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `AA20F73D` (the whole file with its header: CRC-32 `80B3FFAF`) |
| Pack | `shatterhand-usa-widescreen.zxpk` (`tools/build.py <rom> --pack <out>`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`) |
| Changes | new code in the zone fantôme (`$2000`), hooks in banks 3, 8, 9, 13, 14 and 15; nothing written in the game's free space, the ROM keeps its size |

The pack is format 2, written by Zaxnes' shared builder (`hackpack.py`): NTSC, MMC3, each hook a 16
KiB bank and a CPU address with the game's bytes it replaces, checked and applied by Zaxnes.
`src/wide.s` is assembled for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches
only from power-on, the extension unlocked (no reset hook); its registers and RAM are at
`$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's). The code reads no data of
its own (the game's data reads at `$2000`-`$3FFF` reach the PPU). The widescreen is in three groups:
"core" (Base: the sprites in the margins, the frame's settings), "enemies" (Enemies in the margins,
needing it: the objects' window, their sleep and grey, the stage's enemy list, the wrapping
objects) and "attacks" (needing it: the player's shots past the screen's sides), with checks of the
game's code the hack relies on. The aids `invincible` and `smooth_scroll` are components of their
own. Portable states: both ways (a state made with or without the pack loads in the other mode).

## 2. What the game does, and what changes

**Positions.** Every position is 12.4 fixed point (16 units a pixel): the camera `$31:$30` (x) and
`$33:$32` (y), the player `$81:$80`, `$83:$82`, the objects `$B0,X:$A0,X` and `$D0,X:$C0,X`. The
stage's camera bounds are `$38`-`$3F`. The game is horizontal with vertical stretches (shafts) where
the camera's x is held.

**Objects.** 12 slots (0-11): `$0600,X` non-zero in use (bit 6: never removed; bits 0-5 the
stage's entry that made it, its live flag at `$0560 + entry`), `$0650` its behaviour, `$0660` /
`$0670` its picture, `$0680` facing, `$06E0` its age. The object loop (`$C97C`, fixed bank) runs
each slot: `$C9A3` places it (`$5C`-`$5F` = its position minus the camera) and, unless bit 6,
removes it outside a 12 x 12 grid of 64-pixel cells around the camera (`$C9D3`, table `$CA19`):
kept from 64 pixels left of the screen to 64 pixels past its right edge (and from 64 above to 320
below), the cell's code returned; then `$CA85` draws it (metasprite `$F16C` from `$5C`-`$5F`), then
its behaviour runs (bank 2 `$8004` = `$81A9`: the dispatch on `$0650`, the hit tests `$C02A` /
`$C02D` of bank 8, in 16-bit world coordinates). The player's shots (and the satellite robot's) are
another table, `$0700` (bank 13), removed as soon as they leave the screen (`$B5A1`).

**Spawning.** At each strip of background drawn (`$05EC`, set by the NMI), the stage's enemy list
(bank 9 `$AE1D`) reads the group of entries of the screen the camera's centre is in (`$05EB`, map
screen index; table `$AF61 + 4 x stage`), each entry an x and a y (12.4), a kind and a side; an
entry is made (`$AED4`, a free slot of 11-0) when the cell test `$8059` (bank 8, table `$8072`)
puts it in the 64-pixel band around the screen (code 1 left, 2 right or below, 3 above) and its side
allows it.

**Sprites.** Every sprite goes through four routines of the fixed bank: the pair of 8 x 16 sprites
`$E281` (from 12.4, minus 8 pixels) / `$E2B9` (from pixels), the single sprite `$E73B`, and the
metasprite `$F16C` (from 12.4) / `$F18E` (pixels), whose two loops `$F20F` (forward) and `$F30E`
(backward) clip each sprite. The 12.4 entries shift the position right by 4 with a logical shift,
which leaves the screen x in `$90` and an unsigned "page" nibble in `$91` (`$92`/`$93` for y); the
routines draw page 0 only (with the pages around it for the metasprite's offsets). The OAM is
rebuilt every frame (`$C310` hides sprites 8-63, the start rotating), forward from `$6C` or backward
from `$6D` on alternate frames (`$6B`), the HUD at sprites 1-5 written directly.

| Game routine | Original | Hack |
|---|---|---|
| pair `$E2BA`, single `$E772`, metasprite loops (`JSR $F20F` at `$F1F7`, `JSR $F30E` at `$F209`) | x = the 12-bit page:x, drawn within [0, 256) | the page sign-extended: a signed 16-bit x, drawn within [-M - 7, 256 + M), its high byte written to `$3100 + 4n` (and the grey flag to `$3101 + 4n`); with M = 0 the original (the pair: both sprites or none, the second at (x + 8) & 255) |
| object window `$C9E6` (`ADC #$10 / CMP #$30 / BCS remove / LSR / LSR / TAY`) | removed past 64 px from the original edges | kept as far as 64 px past the wide view's edges (`wide_column`); past the original window the object takes the edge column's code and is **asleep** |
| object loop: draw `$C997`, behaviour `$C99A` | | asleep (`margin_freeze`): drawn, in grey with `margin_freeze_tint`, its behaviour (and so its hit tests) skipped: it stands still in the margin until the camera brings it back into the game's window |
| enemy list: cell test `$AE8B` (`JSR $8059`) | the band 64 px around the screen | an entry past an original edge is tested M pixels nearer (`wide_spawn`): the band is 64 px around the wide view, an entry in the margins is not made where the player sees it; when that cell is no band, the entry's own cell (the original's band): an entry still to be made there (`$0560` = 1) is one the wide band never saw, a part of the stage begun with it already in a margin (a breakable wall was never made, so never broken) |
| enemy list: the group read `$AE30` | the group of the camera centre's screen | the groups of the screens left and right of it too (`wide_groups`), whose entries now come in while the camera is still in that screen |
| wrapping objects, bank 3 `$A19A` | past the left edge to x + 272, past 272 to the left edge | with `margin_edge_spawns`: the wide view's edges (`wide_wrap`), the object's behaviour noted so that it never sleeps |
| player's shots, bank 13 `$B5AE` | removed past the screen's sides | with `shatterhand_attacks_4_3` off: kept within [-M - 16, 256 + M) (`wide_attack`) |

M is the margin of the frame (`$5003`, at most 248). The objects' margin is 0 when the option
"Enemies in the margins" is off: then every routine of the "enemies" group does what the code it
replaces does, the sprites only being widened.

Checked (probes, `probes/zz_sh_probe.rs`):

- M = 0, every option at its default, a build without overclock: 600 frames of stage 1 from a state
  of the plain game, the RAM and the OAM the original's on every frame (the three builds).
- Stage 1 (4200 frames of scripted play: walking right, punching, jumping), margins 128, 200 and
  248, objects asleep and awake: the player goes through to the vertical shaft in each; objects
  made in the right margin (asleep up to x 441 at M = 128), drawn there, up to 8 sprites in the
  margins at once; the stage select and the second stage reached.
- Invincible: the life (`$05C5`) stays 8 over 4000 frames of play (8 down to 5 without); smooth
  scrolling: Zaxnes' picture camera is the camera the picture was drawn with, in steady steps of
  1.375 pixels walking.
- Portable states (`portable_pack_survey_tests`, the three builds): no load refused either way,
  the pictures the same after the switch.
- A first build made the band out of the wide view without the neighbouring groups: at M = 248 the
  tower (behaviour 1) that blocks the way at x 848 was never made, and the player was stuck behind
  its background; with the groups it is made and punched through.

## 3. The extension

The frame's wait (`$FF71`, `LDA #0 / STA $01 / LDA #$FF / STA $0F` becomes `JSR wide_frame`) writes
the settings for the next frame: `$3003 = M` (`min($3002, 248)`), `$3004 = $3005 = 0` (the
nametable columns are hidden: the decoder draws the background), `$3007 = $02` (sprites free of
those extents), `$3006 = 64` lines of overclock (255 with "No slowdown"), the sprites' range, the
objects' margin and window, the enemy list's shift (M x 16), the attacks' window, the wrap margin,
then does the replaced instructions. Zaxnes ends the overclock as soon as the game waits (the idle
loop `$FF79`-`$FF7E`). The extension's RAM at 0 (a state made without the pack) is the original's
behaviour until the next wait.

Variables (extension RAM, `$3200`-): `WV_M $3200`, `WV_MOBJ $3201`, the object window `WV_KLX`
`$3202` / `WV_KRX $3203` (16-pixel units, EOR `$80`), the sprites' range `WV_XLO $3204`/`$3205`,
`WV_XHIL $3206` (high byte 1), the list's shift `WV_SH $3208`/`$3209`, `WV_FREEZE $320A`,
`WV_TINT_ON $320B`, `WV_TINT $320C`, the sprite placed `WV_SX $320D`/`$320E`, `WV_PY $320F`,
`WV_PT $3210`, `WV_PA $3211`, a metasprite's origin `$3212`-`$3215`, scratch `$3216`/`$3217`, an
entry's x kept `$3218`/`$3219`, `WV_REACH $321A`, the attacks' window `$321B`/`$321C`, `WV_EDGE
$321D`, the wrapping behaviours `WRAPK $321E`-`$3221`, the camera centre's screen `WV_G $3222`,
per slot asleep `WSLEEP $3230 + slot`.

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length.

| Group | Address | Replaces | With |
|---|---|---|---|
| core | `$FF71` | `LDA #0 / STA $01 / LDA #$FF / STA $0F` | `JSR wide_frame` |
| core | `$E2BA` | `LDA $91 / BNE / LDA $93 / BNE` | `JMP wide_pair` |
| core | `$E772` | `LDA $91 / BNE / LDA $93 / BNE` | `JMP wide_single` |
| core | `$F1F7` | `JSR $F20F` | `JSR wide_meta_forward` |
| core | `$F209` | `JSR $F30E` | `JSR wide_meta_backward` |
| enemies | `$C9E6` | `CLC / ADC #$10 / CMP #$30 / BCS $CA24 / LSR / LSR / TAY` | `JSR wide_column / BCS $CA24` |
| enemies | `$C997` | `JSR $CA85` | `JSR wide_draw` |
| enemies | `$C99A` | `LDA #$02 / JSR $C49D / JMP $8004` | `JMP wide_behave` |
| enemies | bank 9 `$AE8B` | `JSR $8059` | `JSR wide_spawn` |
| enemies | bank 9 `$AE30` | `LDA #$00 / STA $05EC` | `JSR wide_groups` |
| enemies | bank 3 `$A19A` | the wrap (`SEC / LDA $B0,X / SBC $31 ...` to `STA $B0,X`) | `JSR wide_wrap / JMP $A1AF` |
| attacks | bank 13 `$B5AE` | `CMP #$10 / BCS $B5C8 / STA $91` | `JSR wide_attack / BCS $B5C8` |
| invincible | bank 8 `$83B0` | `SBC $9D` (the hit's damage) | `SBC #$00` |
| smooth_scroll | `$FE79` | `JSR $FF71` | `JSR wide_smooth` |

Checks: the metasprite's returns (`$F1FA`, `$F20C`) and the OAM reset `$C310`; the removal
`$CA24`, the draw `$CA85`, the bank switch `$C49D`, bank 2's behaviour entry and dispatch, bank 8's
cell test and its table, `$C9D3`, the wrap's continuation (bank 3 `$A1AF`), bank 9's group reading
(`$AE35`); bank 13's shot test after the hook.

## 5. Options

Zaxnes writes their bits at `$300A` (bits 8-15 at `$301D`) every frame, the hack reads them there.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off: the objects' margin 0 (the game's window, spawning and wrap), the sprites still widened |
| 1 | `invincible` | Invincible | off | a component of its own: an enemy's hit takes nothing from the life `$05C5` (bank 8 `$83B0`); pits still kill |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off (the hacks' common default applies) | a component of its own: the main loop's wait (`$FE79`) reports the camera to Zaxnes, `$31:$30 >> 4` in pixels at `$37F1`/`$37F2`, its fraction (`$30 << 4`, 256ths) at `$37F3`, status 3, then waits. Checked 2026-12-26 (probe `SMOOTHLOG`, the first stage walking right, 3200 frames): on the 373 play frames the camera moved (404 at margin 0) the camera reported is the playfield's scroll the PPU drew, 0 pixels off, lag 0. The only others are 64 frames of the black screen before the stage select, where the camera pans 8 pixels a frame and is one picture ahead: nothing is drawn there |
| 4 | `level_select` | Level select (pause, then Select: stage select) / Sélecteur de niveau (pause, puis Select : choix du stage) | off | a component of its own: the pause's wait for Start (`$FF18`, Europe `$FF2F`, Japan `$FA5F`, `LDA $04 / AND #$10`); Select there ends the pause and sets `$02` to `$16`, the state after a stage (its room `$55` made non-zero when 0, which that state takes for "a stage played"): the stage select follows, any stage picked with the pad and Start |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | on: an object past the game's window asleep (drawn, not run); off: it lives in the margins (its behaviour and hit tests run, in world coordinates) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the asleep objects' sprites get flag bit 0 (`$3101 + 4n`): drawn grey |
| 7 | `shatterhand_attacks_4_3` | Shatterhand's attacks limited to 4:3 / Attaques de Shatterhand limitées au 4:3 | off | off: the player's shots (`$0700` objects) fly on through the margins |
| 8 (`$301D` bit 0) | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the objects that wrap round the screen wrap round the wide view, awake |
| 9 (`$301D` bit 1) | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | the reserve: 16 extra objects for the margins' enemies when fewer than two of the 12 slots are free; off, the game's slots alone |

Not applicable: `margin_freeze_slotless` (an asleep object is in a slot or in the reserve).

**The reserve** (`margin_reserve`, with the objects' margin): 16 extra objects in the extension's
RAM (`$3240`-`$324F` in use; `$3300 + 16 k + n` field k of entry n: `$0600`-`$06F0`, `$A0`-`$D0`,
`WSLEEP`). Bank 9 `$AEAB` (the list's making of an entry, in place of `TYA / PHA / LDX #$0B`,
`wide_make`): an entry of a margin (past the original's band, 64 px each side of the original screen, where the game makes entries itself) finding fewer than two free slots is made by the game's own
`$AED4` in slot 11 lent (its live flag `$0560` set as the game sets it) and moved to the reserve;
else the game's search (its loop at `$AEAF`). The object loop's end (`$C981`, in place of `DEX /
BPL / RTS`, `wide_loop`): each entry takes its turn in a free slot, or slot 11 lent, through the
loop's own routine `$C985` (placed or removed past the window, which clears its live flag; drawn;
its behaviour, asleep as the game's); on the original screen in a free slot it stays there, the
game's object. Emptied (the entries' live flags cleared, the list makes them again) when the
camera jumps 64 pixels or more or changes its row. Stage 1 at margin 248 (walking right,
punching and jumping, invincible): with the enemies asleep 8 objects at once (7 before), 3.2 on
average (2.6); awake, the slots never run short there; off and at margin 0, CPU RAM equal to the
previous pack's on every frame.

## 6. Limits

- The player's punch reaches only beside him (always on the screen); the `$0700` shots and the
  satellite robot were not met in the probes' play (letters not collected): the attacks group and
  the wrap (bank 3 `$A19A`) are checked by code reading only, not in play.
- An object pinned to a screen edge by its behaviour (bank 13 `$A792`: x = the camera's left or
  right edge every frame) keeps the original edge.
- Vertical stretches: the margins show the map beside the shaft (inside the camera's bounds), the
  backdrop past them; objects above and below keep the game's window.
- The stage select and the cut scenes keep the nametables' margins (rows the map does not explain).
- With the objects awake ("Enemies asleep in the margins" off), more objects live at once: the 12
  slots fill sooner and an entry finding none waits until it passes again.
- Other builds: see section 7.

## 7. Other builds

Shatterhand (Europe) (PAL, data CRC-32 `348D3FF1`, the `[!]` dump) and Tokkyuu Shirei Solbrain
(Japan) (data CRC-32 `B70129F4`, the `[!!]` dump) have the game's code and RAM, moved: each gets a
pack of its own from the same source (`shatterhand-europe-widescreen.zxpk`, a PAL pack;
`solbrain-japan-widescreen.zxpk`), `-D EUROPE` / `-D JAPAN` for the game's routines the code calls
(the bank switch, the draw of an object, the enemy list's group reading, the frame's wait) and
their places in `tools/build.py` (`PLACES`), found by `tools/relocate.py`: the USA code from each
place on, the operands that are ROM addresses left out, found once in the same kind of bank. With
the USA ROM given (`SHATTERHAND_USA`), the build checks that each moved place holds that code, but
for the Japanese bank switch (`$C92C`, its own code: the same banks, a lock flag instead of the
USA's copy of the register) and the Japanese OAM reset (`$C72D`, another hiding loop after the same
30 bytes). The margin decoder is the same, each build's stage bank table at its place (`$C4D6`,
`$C4D8`, `$C965`). The USA beta (`15A1CBB0`) and the translations and hacks of the Hackset were not
adapted.

## Appendices

### A. `src/wide.s`

```asm
; Shatterhand (USA) widescreen hack: the code the patched places call.
;
; Shatterhand (Europe) (-D EUROPE) and Tokkyuu Shirei Solbrain (Japan) (-D JAPAN) have the same
; code and RAM, moved (tools/build.py, PLACES): only the game's routines this code calls differ.
;
; Assembled for $2000: the zone fantôme, which Zaxnes shows to
; instruction fetches only from power-on, the extension unlocked; the game's data reads there
; still reach the PPU, so the code reads no data of its own (immediates and the extension's RAM).
; Its registers and RAM are at $3000-$3FFF, which the zone holds for its own instructions
; (widescreen MMC5: $5000-$5FFF stays the cartridge's). Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md); the background of the margins comes from the emulator's
; Shatterhand margin decoder (wide_decode/shatterhand.rs), the hack does the objects and sprites.
;
; The game keeps every position in 12.4 fixed point (16 units a pixel): the camera $31:$30, the
; objects $B0,X:$A0,X (12 slots). So the objects already live in 16 bits; what keeps them to the
; original screen is:
;
;  * the sprite routines (the pair $E281/$E2B9, the single sprite $E73B, the metasprite's two
;    clipping loops $F20F/$F30E), which shift the 12.4 position right by 4 with an unsigned
;    high nibble and draw only page 0: here every sprite gets its 16-bit x, kept within
;    [-M - 7, 256 + M) with its high byte written to the extension ($3100 + 4 n);
;  * the object loop's window ($C9D3): an object more than 64 pixels past the screen's left or
;    right edge is removed; here it lives as far as 64 pixels past the wide view's edges;
;  * the stage's enemy list ($AE8B in bank 9, the cell test $8059 of bank 8): an entry is made
;    when it is in the 64-pixel band around the original screen; here around the wide view.
;
; An object outside the original window (more than 64 pixels past an original edge) is asleep with
; the option margin_freeze (on by default): drawn, its behaviour skipped (it stands still, touches
; nothing), in grey with margin_freeze_tint, until it is back in the window; awake otherwise. With
; M = 0, or the option margin_enemies off, every routine does what the code it replaces does.

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1, sprites free of the background extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
OPT_FREEZE      = $20           ; margin_freeze
OPT_TINT        = $40           ; margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; shatterhand_attacks_4_3
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_HI_EDGE     = $01           ; margin_edge_spawns (bit 8)
OPT_HI_RESERVE  = $02           ; margin_reserve (bit 9): extra objects for the margins' enemies
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags

MAX_MARGIN      = 248           ; the widest margin the extension's 8-bit registers carry
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 64            ; pays for the hack's work and the objects of the margins
NO_SLOWDOWN_LINES = 255         ; with the option "No slowdown": the game never runs late
.endif

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites)
WV_MOBJ         = EXT + $201    ; margin objects live in (0: margin_enemies off)
WV_KLX          = EXT + $202    ; the object window, in 16-pixel units past the camera, signed,
WV_KRX          = EXT + $203    ; each EOR $80 (unsigned compares): [left, right)
WV_XLOL         = EXT + $204    ; sprite x range [XLO, XHI), signed 16-bit
WV_XLOH         = EXT + $205
WV_XHIL         = EXT + $206    ; (XHI's high byte is 1)
WV_SHL          = EXT + $208    ; the enemy list's shift: M x 16 (12.4), 0 for the original
WV_SHH          = EXT + $209
WV_FREEZE       = EXT + $20A    ; non-zero: objects outside the original window asleep
WV_TINT_ON      = EXT + $20B    ; non-zero: asleep objects in grey
WV_TINT         = EXT + $20C    ; the flags written for each sprite ($3101 + 4 n): 1 = grey
WV_SXL          = EXT + $20D    ; the sprite being placed: x, signed 16-bit,
WV_SXH          = EXT + $20E
WV_PY           = EXT + $20F    ; its y,
WV_PT           = EXT + $210    ; tile,
WV_PA           = EXT + $211    ; and attributes
WV_BXL          = EXT + $212    ; a metasprite's origin x (signed 16-bit) and y
WV_BXH          = EXT + $213
WV_BYL          = EXT + $214
WV_BYH          = EXT + $215
WV_T0           = EXT + $216    ; scratch
WV_T1           = EXT + $217
WV_S0           = EXT + $218    ; an enemy list entry's x, kept while its cell is tested
WV_S1           = EXT + $219
WV_REACH        = EXT + $21A    ; non-zero: the player's attacks reach the margins
WV_ALX          = EXT + $21B    ; the player's attacks' window, 16-pixel units past the camera,
WV_ARX          = EXT + $21C    ; signed, each EOR $80: [left, right)
WV_EDGE         = EXT + $21D    ; the wrapping objects' margin in 16-pixel units (0: the original)
WRAPK           = EXT + $21E    ; the behaviours ($0650) seen wrapping, 4, $00 none
WV_G            = EXT + $222    ; the screen of the camera's centre ($05EB), kept
WSLEEP          = EXT + $230    ; per slot (0-11): non-zero when outside the original window
; The reserve (margin_reserve): RS_MAX objects past the game's 12 slots. Field k of entry n at
; RS_F + 16 k + n: k 0-15 the slot's $0600-$06F0, 16-19 its $A0-$D0, 20 its WSLEEP.
RS_MAX          = 16
RS_FIELDS       = 21
RS_USED         = EXT + $240    ; + entry: non-zero in use
WV_RES          = EXT + $250    ; non-zero: the reserve on (with the objects' margin)
WV_RI           = EXT + $251    ; the entry at hand
WV_LENT         = EXT + $252    ; non-zero: slot 11 lent, its object in WV_KEEP
WV_RSLOT        = EXT + $253    ; the slot an entry runs in
WV_RSANY        = EXT + $254    ; non-zero: an entry went in since the last emptying
WV_RPCL         = EXT + $255    ; the camera of the last frame (across, down's high byte)
WV_RPCH         = EXT + $256
WV_RPCY         = EXT + $257
WV_RE           = EXT + $258    ; the list entry at hand
RS_F            = EXT + $300    ; 21 fields x 16 ($3300-$344F)
WV_KEEP         = EXT + $450    ; slot 11's 21 fields while lent
LAST_SLOT       = 11

; The game.
OAM             = $0200
CAMERA_X        = $30           ; 12.4
OBJ_FLAGS       = $0600         ; bit 7 in use, bit 6 never removed
SPR_COUNT       = $6A           ; sprites placed by the metasprites this frame
SPR_FRAME       = $6B           ; odd: forward from SPR_FWD, even: backward from SPR_BWD
SPR_FWD         = $6C
SPR_BWD         = $6D
.if .defined(EUROPE)
OBJECT_ONE      = $C985
OBJECT_NEXT     = $C97E
SEARCH_ON       = $AEB7
MAKE_ENTRY      = $AEDC
MAKE_DONE       = $AED9
.elseif .defined(JAPAN)
OBJECT_ONE      = $CE26
OBJECT_NEXT     = $CE1F
SEARCH_ON       = $AEFB
MAKE_ENTRY      = $AF20
MAKE_DONE       = $AF1D
.else
OBJECT_ONE      = $C985         ; object X: placed or removed, drawn, its behaviour
OBJECT_NEXT     = $C97E         ; the object loop's next slot (X)
SEARCH_ON       = $AEAF         ; bank 9: the free slot search's loop (LDA $0600,X)
MAKE_ENTRY      = $AED4         ; bank 9: entry A made in slot X (from $90-$93, $9C, $9D)
MAKE_DONE       = $AED1         ; bank 9: the search's end (PLA / TAY / RTS)
.endif
.if .defined(EUROPE)
SELECT_BANKS    = $C49F
DRAW_OBJECT     = $CA85
SPAWN_GROUP     = $AE3D
WAIT_FRAME      = $FF88
.elseif .defined(JAPAN)
SELECT_BANKS    = $C92C
DRAW_OBJECT     = $CF26
SPAWN_GROUP     = $AE81
WAIT_FRAME      = $FAB8
.else
SELECT_BANKS    = $C49D         ; maps PRG bank A at $8000 and A + 1 at $A000
DRAW_OBJECT     = $CA85         ; draws object X (metasprite from $5C-$5F)
SPAWN_GROUP     = $AE35         ; bank 9: makes the entries of screen SPAWN_SCREEN's group
WAIT_FRAME      = $FF71         ; the frame's wait
.endif
BEHAVIOUR       = $8004         ; bank 2: the object's behaviour, hit tests
SPAWN_CELL      = $8059         ; bank 8: the cell of the 64-pixel grid of entry $90-$93
SPAWN_SCREEN    = $05EB         ; the screen the camera's centre is in
SPAWN_STRIP     = $05EC         ; non-zero: a strip of background was drawn

.segment "CODE"

; ---------------------------------------------------------------------------- ;
; The frame's wait ($FF71, in place of LDA #0 / STA $01 / LDA #$FF / STA $0F, then the wait):
; the extension's settings for the next frame.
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
    ; Sprites: x within [-M - 7, 256 + M); [0, 256) for M = 0, the original's.
    LDA      WV_M
    BNE      @wide_sprites
    STA      WV_XLOL
    STA      WV_XLOH
    BEQ      @right_edge
@wide_sprites:
    CLC
    ADC      #$07
    EOR      #$FF                       ; -(M + 7) = ~(M + 7) + 1
    CLC
    ADC      #$01
    STA      WV_XLOL
    LDA      #$FF
    STA      WV_XLOH
@right_edge:
    LDA      WV_M                       ; XHI = 256 + M (its high byte always 1: the
    STA      WV_XHIL                    ; extension's RAM at 0, after a state made without the
                                        ; hack, is the original's range)
    ; Objects: the margins' with margin_enemies.
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    ; The window [-(M + 79) / 16, (M + 335) / 16) in 16-pixel units: [-4, 20) for M = 0.
    CLC
    ADC      #79
    STA      WV_T0
    LDA      #$00
    ROL      A
    LSR      A                          ; the 9-bit sum / 16
    ROR      WV_T0
    LSR      WV_T0
    LSR      WV_T0
    LSR      WV_T0
    LDA      #$00
    SEC
    SBC      WV_T0
    EOR      #$80
    STA      WV_KLX
    LDA      WV_MOBJ
    CLC
    ADC      #<335
    STA      WV_T0
    LDA      #>335
    ADC      #$00
    STA      WV_T1                      ; the 10-bit sum / 16
    LSR      WV_T1
    ROR      WV_T0
    LSR      WV_T1
    ROR      WV_T0
    LSR      WV_T1
    ROR      WV_T0
    LSR      WV_T1
    ROR      WV_T0
    LDA      WV_T0
    EOR      #$80
    STA      WV_KRX
    ; The enemy list's shift: M x 16 with the margins' enemies.
    LDA      WV_MOBJ
    STA      WV_SHL
    LDA      #$00
    ASL      WV_SHL
    ROL      A
    ASL      WV_SHL
    ROL      A
    ASL      WV_SHL
    ROL      A
    ASL      WV_SHL
    ROL      A
    STA      WV_SHH
    ; Asleep and grey: only with objects in the margins.
    LDA      WV_MOBJ
    BEQ      @asleep
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
@asleep:
    STA      WV_FREEZE
    BEQ      @tint
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
@tint:
    STA      WV_TINT_ON
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS               ; the player's attacks into the margins (4:3 off)
    AND      #OPT_ATTACKS_4_3
    EOR      #OPT_ATTACKS_4_3
    STA      WV_REACH
    ; The player's attacks: x within [-M - 16, 256 + M), in 16-pixel units [-(M + 31) / 16,
    ; (M + 271) / 16).
    LDA      WV_M
    CLC
    ADC      #31
    STA      WV_T0
    LDA      #$00
    ROL      A
    LSR      A
    ROR      WV_T0
    LSR      WV_T0
    LSR      WV_T0
    LSR      WV_T0
    LDA      #$00
    SEC
    SBC      WV_T0
    EOR      #$80
    STA      WV_ALX
    LDA      WV_M
    CLC
    ADC      #<271
    STA      WV_T0
    LDA      #>271
    ADC      #$00
    STA      WV_T1
    LSR      WV_T1
    ROR      WV_T0
    LSR      WV_T1
    ROR      WV_T0
    LSR      WV_T1
    ROR      WV_T0
    LSR      WV_T1
    ROR      WV_T0
    LDA      WV_T0
    EOR      #$80
    STA      WV_ARX
    LDA      WV_M
    BNE      @reach
    STA      WV_REACH                   ; M = 0: the original
@reach:
    ; The wrapping objects (margin_edge_spawns): (M + 15) / 16 with the margins' enemies.
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_EDGE
    BEQ      @edge
    LDA      WV_MOBJ
    CLC
    ADC      #15
    ROR      A
    LSR      A
    LSR      A
    LSR      A
@edge:
    STA      WV_EDGE
    LDA      WIDE_OPTIONS               ; no slowdown: nearly a frame more
    AND      #OPT_NO_SLOWDOWN
    BEQ      @overclock
    LDA      #NO_SLOWDOWN_LINES - OVERCLOCK_LINES
@overclock:
    CLC
    ADC      #OVERCLOCK_LINES
    STA      WIDE_OVERCLOCK
    JSR      reserve_check
    LDA      #$00                       ; the game's own: logic done, wait for the NMI
    STA      $01
    LDA      #$FF
    STA      $0F
    RTS

; ---------------------------------------------------------------------------- ;
; The object window ($C9E6, in place of CLC / ADC #$10 / CMP #$30 / BCS remove / LSR / LSR / TAY):
; A = $5D, the object's x minus the camera in 16-pixel units, signed. C set: removed; else Y =
; the column of the 64-pixel grid (0-11; 3-8 kept). An object past the original columns 3-8 but
; within the wide window takes column 3 or 8 and is asleep (WSLEEP,X).
wide_column:
    LDY      WV_MOBJ
    BNE      @wide
    CLC                                 ; the original
    ADC      #$10
    CMP      #$30
    BCS      @out
    LSR      A
    LSR      A
    TAY
    CLC
@out:
    RTS
@wide:
    STA      WV_T0
    EOR      #$80
    CMP      WV_KLX
    BCC      @remove
    CMP      WV_KRX
    BCS      @remove
    LDY      #$03
    CMP      #(<-4) ^ $80               ; left of -64 pixels: column 3, asleep
    BCC      @asleep
    LDY      #$08
    CMP      #20 ^ $80                  ; past 320 pixels: column 8, asleep
    BCS      @asleep
    LDA      #$00
    STA      WSLEEP,x
    LDA      WV_T0
    CLC
    ADC      #$10
    LSR      A
    LSR      A
    TAY
    CLC
    RTS
@asleep:
    LDA      $0650,x                    ; an object that wraps round the view stays awake
    BEQ      @sleep
    CMP      WRAPK
    BEQ      @awake
    CMP      WRAPK + 1
    BEQ      @awake
    CMP      WRAPK + 2
    BEQ      @awake
    CMP      WRAPK + 3
    BEQ      @awake
@sleep:
    LDA      #$01
    .byte    $2C                        ; BIT abs: skips the LDA #0
@awake:
    LDA      #$00
    STA      WSLEEP,x
    CLC
    RTS
@remove:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; The object loop's draw of object X ($C997, in place of JSR $CA85): grey while it is asleep.
wide_draw:
    LDA      WV_TINT_ON
    BEQ      @plain
    LDA      OBJ_FLAGS,x
    AND      #$40
    BNE      @plain
    LDA      WSLEEP,x
    BEQ      @plain
    LDA      #$01
    STA      WV_TINT
    JSR      DRAW_OBJECT
    LDA      #$00
    STA      WV_TINT
    RTS
@plain:
    JMP      DRAW_OBJECT

; ---------------------------------------------------------------------------- ;
; The object loop's behaviour of object X ($C99A, in place of LDA #$02 / JSR $C49D / JMP $8004):
; skipped while it is asleep.
wide_behave:
    LDA      WV_FREEZE
    BEQ      @run
    LDA      OBJ_FLAGS,x
    AND      #$40
    BNE      @run
    LDA      WSLEEP,x
    BEQ      @run
    RTS
@run:
    LDA      #$02
    JSR      SELECT_BANKS
    JMP      BEHAVIOUR

; ---------------------------------------------------------------------------- ;
; The stage's enemy list (bank 9 $AE8B, in place of JSR $8059): the entry's cell, its x moved by M
; towards the screen when it is past an original edge, so that the band where entries are made is
; 64 pixels around the wide view; $90-$91 put back (the entry is made there). When that cell is no
; band, the entry's own cell: the band of the original. An entry still to be made there ($0560 = 1:
; the stage start sets every entry to 1, a kill to 0) is one the wide band never saw, a part of the
; stage begun with it already in a margin (the breakable walls are such entries, never made
; otherwise); an entry whose object went too far from the wide view comes back through its band.
wide_spawn:
    LDA      WV_SHL
    ORA      WV_SHH
    BNE      @wide
    JMP      SPAWN_CELL
@wide:
    LDA      $90
    STA      WV_S0
    LDA      $91
    STA      WV_S1
    SEC
    LDA      $90
    SBC      CAMERA_X
    LDA      $91
    SBC      CAMERA_X + 1
    BMI      @left
    CMP      #$10                       ; past the right edge (256 pixels)
    BCC      @own
    SEC
    LDA      $90
    SBC      WV_SHL
    STA      $90
    LDA      $91
    SBC      WV_SHH
    STA      $91
    JMP      @test
@left:
    CLC
    LDA      $90
    ADC      WV_SHL
    STA      $90
    LDA      $91
    ADC      WV_SHH
    STA      $91
@test:
    JSR      SPAWN_CELL
    BMI      @back
    BNE      @made                      ; a band of the wide view
@back:
    LDA      WV_S0
    STA      $90
    LDA      WV_S1
    STA      $91
@own:
    JMP      SPAWN_CELL                 ; the entry's own cell, as the game's
@made:
    PHA
    LDA      WV_S0
    STA      $90
    LDA      WV_S1
    STA      $91
    PLA
    RTS

; The stage's enemy list, once a strip of background is drawn (bank 9 $AE30, in place of LDA #0 /
; STA $05EC): the game reads the entries of the screen the camera's centre is in ($05EB, its
; group of entries placed to come in while the camera is there); with the band moved out to the
; wide view, the entries of the screens left and right of it come in while the camera is still
; there, so their groups are read too (the band's test decides; an entry already made is not
; made again).
wide_groups:
    LDA      #$00
    STA      SPAWN_STRIP
    LDA      WV_SHL
    ORA      WV_SHH
    BEQ      @done
    LDA      SPAWN_SCREEN
    STA      WV_G
    AND      #$0F
    BEQ      @right                     ; no screen to the left
    LDA      WV_G
    SEC
    SBC      #$01
    STA      SPAWN_SCREEN
    JSR      SPAWN_GROUP
@right:
    LDA      WV_G
    AND      #$0F
    CMP      #$0F
    BEQ      @back                      ; no screen to the right
    LDA      WV_G
    CLC
    ADC      #$01
    STA      SPAWN_SCREEN
    JSR      SPAWN_GROUP
@back:
    LDA      WV_G
    STA      SPAWN_SCREEN
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; Sprites. A 12.4 position shifted right by 4 leaves the screen x's low byte in $90 and its
; high nibble (unsigned) in $91: wide_x12 makes the signed 16-bit x of it.
wide_x12:
    LDA      $90
    STA      WV_SXL
    LDA      $91
    AND      #$0F
    CMP      #$08
    BCC      @positive
    ORA      #$F0
@positive:
    STA      WV_SXH
    RTS

; C clear when WV_SXL/WV_SXH is within [XLO, XHI).
wide_in_range:
    LDA      WV_SXL
    CMP      WV_XLOL
    LDA      WV_SXH
    SBC      WV_XLOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @out                       ; below XLO
    LDA      WV_SXL
    CMP      WV_XHIL
    LDA      WV_SXH
    SBC      #$01
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @out                       ; XHI or past
    CLC
    RTS
@out:
    SEC
    RTS

; Writes the sprite WV_SXL/H, WV_PY, WV_PT, WV_PA at OAM offset X, forward (X = its first byte).
put_forward:
    LDA      WV_SXL
    STA      OAM + 3,x
    LDA      WV_PY
    STA      OAM,x
    LDA      WV_PT
    STA      OAM + 1,x
    LDA      WV_PA
    STA      OAM + 2,x
    LDA      WV_SXH
    STA      WIDE_SPRHI,x
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,x
    RTS

; The same backward: X = the sprite's last byte (its x).
put_backward:
    LDA      WV_SXL
    STA      OAM,x
    LDA      WV_PY
    STA      OAM - 3,x
    LDA      WV_PT
    STA      OAM - 2,x
    LDA      WV_PA
    STA      OAM - 1,x
    LDA      WV_SXH
    STA      WIDE_SPRHI,x
    LDA      WV_TINT
    STA      WIDE_SPRHI - 2,x
    RTS

; The pair of sprites ($E2BA, in place of the test of $91 / $93 and the drawing): the first at x
; with tile $9E and the attributes on the stack, the second at x + 8 with $9F and Y; y = $92.
; With M = 0 the original: both or none (x within [0, 256)), the second at (x + 8) & 255.
wide_pair:
    PLA
    STA      WV_PA
    TYA
    PHA
    LDA      $93
    BNE      @drop
    JSR      wide_x12
    LDA      WV_M
    BNE      @wide
    LDA      WV_SXH
    BNE      @drop
@wide:
    LDA      $92
    STA      WV_PY
    INC      SPR_FRAME
    LDA      SPR_FRAME
    ROR      A
    BCC      @backward
    LDX      SPR_FWD
    JSR      @first_test
    BCS      @second_forward
    JSR      put_forward
    JSR      @next_forward
@second_forward:
    JSR      @second
    BCS      @done_forward
    JSR      put_forward
    JSR      @next_forward
@done_forward:
    STX      SPR_FWD
    RTS
@backward:
    LDA      SPR_COUNT
    CMP      #$3A
    BCS      @drop
    LDX      SPR_BWD
    JSR      @first_test
    BCS      @second_backward
    JSR      put_backward
    JSR      @next_backward
@second_backward:
    JSR      @second
    BCS      @done_backward
    JSR      put_backward
    JSR      @next_backward
@done_backward:
    STX      SPR_BWD
    RTS
@drop:
    PLA
    RTS
@first_test:
    LDA      $9E
    STA      WV_PT
    JMP      wide_in_range
; The second sprite: x + 8 (8-bit with M = 0), tile $9F, the attributes pushed (Y); pulls them.
@second:
    PLA                                 ; the return address under the attributes
    STA      WV_T0
    PLA
    STA      WV_T1
    PLA
    STA      WV_PA
    LDA      WV_T1
    PHA
    LDA      WV_T0
    PHA
    LDA      $9F
    STA      WV_PT
    CLC
    LDA      WV_SXL
    ADC      #$08
    STA      WV_SXL
    BCC      @carry
    INC      WV_SXH
@carry:
    LDA      WV_M
    BNE      @range
    STA      WV_SXH
@range:
    JMP      wide_in_range
@next_forward:
    INX
    INX
    INX
    INX
    BNE      @f
    LDX      #$30
@f:
    RTS
@next_backward:
    DEX
    DEX
    DEX
    DEX
    CPX      #$20
    BCS      @b
    LDX      #$FF
@b:
    RTS

; The single sprite ($E772, in place of the test of $91 / $93 and the drawing): tile Y, the
; attributes on the stack, at ($90, $92).
wide_single:
    PLA
    STA      WV_PA
    STY      WV_PT
    LDA      $93
    BNE      @drop
    JSR      wide_x12
    JSR      wide_in_range
    BCS      @drop
    LDA      $92
    STA      WV_PY
    INC      SPR_FRAME
    LDA      SPR_FRAME
    ROR      A
    BCC      @backward
    LDX      SPR_FWD
    JSR      put_forward
    INX
    INX
    INX
    INX
    BNE      @f
    LDX      #$30
@f:
    STX      SPR_FWD
@drop:
    RTS
@backward:
    LDA      SPR_COUNT
    CMP      #$3A
    BCS      @drop
    LDX      SPR_BWD
    JSR      put_backward
    DEX
    DEX
    DEX
    DEX
    CPX      #$30
    BCS      @b
    LDX      #$FF
@b:
    STX      SPR_BWD
    RTS

; A metasprite's origin: $90/$91 (x, page) and $92/$93 (y, page) to signed 16-bit.
meta_origin:
    JSR      wide_x12
    LDA      WV_SXL
    STA      WV_BXL
    LDA      WV_SXH
    STA      WV_BXH
    LDA      $92
    STA      WV_BYL
    LDA      $93
    AND      #$0F
    CMP      #$08
    BCC      @positive
    ORA      #$F0
@positive:
    STA      WV_BYH
    RTS

; A metasprite's sprite whose offsets are A (dy) and the next byte (dx): Y = the index of dy in
; ($9A) and ($96). C clear: WV_PY and WV_SX set (y within [0, 256), x within range).
; dy' = -dy - 16 when flipped vertically ($95), dx' = -dx - 8 horizontally ($94).
meta_place:
    LDA      ($9A),y
    BIT      $95
    BPL      @dy
    EOR      #$FF
    SEC
    SBC      #$0F
@dy:
    STA      WV_T0
    CLC
    ADC      WV_BYL
    STA      WV_PY
    LDA      WV_T0
    AND      #$80
    BEQ      @dyp
    LDA      #$FF
@dyp:
    ADC      WV_BYH
    BNE      @out                       ; y outside [0, 256)
    INY
    LDA      ($9A),y
    DEY
    BIT      $94
    BVC      @dx
    EOR      #$FF
    SEC
    SBC      #$07
@dx:
    STA      WV_T0
    CLC
    ADC      WV_BXL
    STA      WV_SXL
    LDA      WV_T0
    AND      #$80
    BEQ      @dxp
    LDA      #$FF
@dxp:
    ADC      WV_BXH
    STA      WV_SXH
    JMP      wide_in_range
@out:
    SEC
    RTS

; The metasprite's tile and attributes at index Y of ($96) (Y = dy's index).
meta_tile:
    LDA      ($96),y
    STA      WV_PT
    INY
    LDA      ($96),y
    EOR      $9E
    STA      WV_PA
    DEY
    RTS

; The metasprite forward ($F1F7, in place of JSR $F20F): X = the OAM offset, Y = 2, $9C entries.
wide_meta_forward:
    JSR      meta_origin
@next:
    JSR      meta_place
    BCS      @skip
    JSR      meta_tile
    JSR      put_forward
    INC      SPR_COUNT
    INX
    INX
    INX
    INX
    BNE      @skip
    LDX      #$30
@skip:
    INY
    INY
    DEC      $9C
    BNE      @next
    RTS

; The metasprite backward ($F209, in place of JSR $F30E): X = the OAM offset of the last byte, Y
; = the index of the last entry's dx.
wide_meta_backward:
    JSR      meta_origin
    DEY
@next:
    JSR      meta_place
    BCS      @skip
    JSR      meta_tile
    JSR      put_backward
    INC      SPR_COUNT
    DEX
    DEX
    DEX
    DEX
    CPX      #$20
    BCS      @skip
    LDX      #$FF
@skip:
    DEY
    DEY
    DEC      $9C
    BNE      @next
    RTS

; ---------------------------------------------------------------------------- ;
; The player's attacks ($0700 objects, bank 13 $B5AE, in place of CMP #$10 / BCS remove / STA
; $91): A = the high byte of their x minus the camera (12.4, 16-pixel units). C set: removed. With
; the attacks reaching the margins, kept within [-M - 16, 256 + M); else within the screen.
wide_attack:
    PHA
    LDA      WV_REACH
    BEQ      @original
    PLA
    PHA
    EOR      #$80
    CMP      WV_ALX
    BCC      @out
    CMP      WV_ARX
    BCS      @out
    PLA
    STA      $91
    CLC
    RTS
@out:
    PLA
    SEC
    RTS
@original:
    PLA
    CMP      #$10
    STA      $91
    RTS

; ---------------------------------------------------------------------------- ;
; Objects that wrap round the screen (bank 3 $A19A, in place of the wrap, then on at $A1AF): one
; past the left edge goes to x + 272, one past 272 to the left edge. With margin_edge_spawns and
; the margins' enemies, the wide view's edges instead (E = WV_EDGE 16-pixel units past them); its
; behaviour is noted (WRAPK) so that it stays awake in the margins.
wide_wrap:
    LDA      WV_EDGE
    BNE      @wide
    SEC                                 ; the original
    LDA      $B0,x
    SBC      CAMERA_X + 1
    BCC      @left
    CMP      #$11
    BCC      @keep
    LDA      #$FF
    BNE      @add
@left:
    LDA      #$11
@add:
    ADC      CAMERA_X + 1
    STA      $B0,x
@keep:
    RTS
@wide:
    LDA      $0650,x
    LDY      #$03
@find:
    CMP      WRAPK,y
    BEQ      @noted
    DEY
    BPL      @find
    LDY      #$03                       ; a free entry, else the first
@free:
    LDA      WRAPK,y
    BEQ      @note
    DEY
    BPL      @free
    INY
@note:
    LDA      $0650,x
    STA      WRAPK,y
@noted:
    SEC
    LDA      $B0,x
    SBC      CAMERA_X + 1
    STA      WV_T0                      ; dx, signed
    CLC
    ADC      WV_EDGE                    ; dx + E < 0: past the left edge
    BMI      @to_right
    SEC
    LDA      WV_T0
    SBC      WV_EDGE                    ; dx - E >= $11: past the right one
    BMI      @keep
    CMP      #$11
    BCC      @keep
    SEC                                 ; x = camera - E
    LDA      CAMERA_X + 1
    SBC      WV_EDGE
    STA      $B0,x
    RTS
@to_right:
    LDA      CAMERA_X + 1               ; x = camera + $11 + E
    CLC
    ADC      #$11
    ADC      WV_EDGE
    STA      $B0,x
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the aid smooth_scroll; the main loop's wait, $FE79, in place of JSR $FF71:
; the frame's logic done, the camera is the one the next picture shows): the camera across, in
; pixels and its fraction (12.4), reported to Zaxnes, then the wait.
wide_smooth:
    LDA      CAMERA_X + 1
    STA      WV_T1
    LDA      CAMERA_X
    STA      WV_T0
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      REPORT + 3
    LDA      WV_T0
    LSR      WV_T1
    ROR      A
    LSR      WV_T1
    ROR      A
    LSR      WV_T1
    ROR      A
    LSR      WV_T1
    ROR      A
    STA      REPORT + 1
    LDA      WV_T1
    STA      REPORT + 2
    LDA      #$03
    STA      REPORT
    JMP      WAIT_FRAME

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the pause's wait for Start ($FF18, Europe $FF2F,
; Japan $FA5F, in place of LDA $04 / AND #$10). Select in the pause ends it and sends the game to
; its stage select ($02 = $16, as after a stage; its room $55 made non-zero, which that state
; takes for "a stage played").
wide_pause:
    LDA     $04
    AND     #$20
    BEQ     @plain
    LDA     $55
    BNE     @played
    LDA     #$01
    STA     $55
@played:
    LDA     #$16
    STA     $02
    LDA     #$10
    RTS
@plain:
    LDA     $04
    AND     #$10
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, with the objects' margin): objects past the game's 12 slots, so
; that the margins' enemies never take the slots the game's own entries at the screen's edge
; need. An entry of a margin finding fewer than two free slots is made by the game in slot 11
; lent and kept in the reserve. After the object loop each entry takes its turn in a free slot,
; or slot 11 lent: the loop's own routine for that slot (placed or removed past the window,
; drawn, its behaviour); on the original screen with a free slot it stays there, the game's
; object. The live flag of its entry ($0560) stays set while it lives, as for a slot's object.

.macro RS_FIELD k, op
.if k < 16
    op      $0600 + 16 * k + LAST_SLOT
.elseif k < 20
    op      $A0 + 16 * (k - 16) + LAST_SLOT
.else
    op      WSLEEP + LAST_SLOT
.endif
.endmacro

; Emptied while it is off and when the camera jumps 64 pixels or more (a death, a room): each
; entry's live flag cleared, so that the list makes it again. From wide_frame.
reserve_check:
    LDA      WV_MOBJ
    BEQ      @off
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
@off:
    STA      WV_RES
    ORA      WV_RSANY
    BEQ      @rts
    LDA      WV_RES
    BEQ      @empty
    LDA      CAMERA_X + 3
    CMP      WV_RPCY
    BNE      @empty
    SEC                                 ; 12.4: 64 pixels are $0400
    LDA      CAMERA_X
    SBC      WV_RPCL
    LDA      CAMERA_X + 1
    SBC      WV_RPCH
    CLC
    ADC      #$04
    CMP      #$09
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
    LDA      RS_F,x                     ; its $0600: bits 0-5 its entry
    AND      #$3F
    TAY
    LDA      $0560,y
    AND      #$7F
    STA      $0560,y
@none:
    DEX
    BPL      @clear
@keep:
    LDA      CAMERA_X
    STA      WV_RPCL
    LDA      CAMERA_X + 1
    STA      WV_RPCH
    LDA      CAMERA_X + 3
    STA      WV_RPCY
@rts:
    RTS

; C set, Y a free entry, when the reserve is on with room.
reserve_room:
    LDA      WV_RES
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
.repeat 16, k
    LDA      $0600 + 16 * k,x
    STA      RS_F + 16 * k,y
.endrepeat
.repeat 4, k
    LDA      $A0 + 16 * k,x
    STA      RS_F + 16 * (16 + k),y
.endrepeat
    LDA      WSLEEP,x
    STA      RS_F + 16 * 20,y
    RTS

copy_in:
    LDY      WV_RI
.repeat 16, k
    LDA      RS_F + 16 * k,y
    STA      $0600 + 16 * k,x
.endrepeat
.repeat 4, k
    LDA      RS_F + 16 * (16 + k),y
    STA      $A0 + 16 * k,x
.endrepeat
    LDA      RS_F + 16 * 20,y
    STA      WSLEEP,x
    RTS

; Slot 11 lent (its object kept aside, the slot free), given back.
lend_last:
    LDA      WV_LENT
    BEQ      @lend
    RTS
@lend:
.repeat RS_FIELDS, k
    RS_FIELD k, LDA
    STA      WV_KEEP + k
.endrepeat
    LDA      #$00
    STA      OBJ_FLAGS + LAST_SLOT
    LDA      #$01
    STA      WV_LENT
    RTS

back_last:
    LDA      WV_LENT
    BNE      @back
    RTS
@back:
.repeat RS_FIELDS, k
    LDA      WV_KEEP + k
    RS_FIELD k, STA
.endrepeat
    LDA      #$00
    STA      WV_LENT
    RTS

; The list's making of an entry (bank 9 $AEAB, in place of TYA / PHA / LDX #$0B): an entry of a
; margin with fewer than two free slots is made in slot 11 lent and kept in the reserve (when its
; live flag lets the game make it); else the game's search (its loop at $AEAF).
wide_make:
    TYA
    PHA
    LDA      WV_RES
    BEQ      @game
    SEC                                 ; past the original's band ($91:$90, 12.4)?
    LDA      $90
    SBC      CAMERA_X
    LDA      $91
    SBC      CAMERA_X + 1
    CLC                                 ; the band: 64 pixels each side of the original screen,
    ADC      #$04                       ; where the game makes entries itself
    CMP      #$18
    BCC      @game
    LDY      #$00                       ; free slots, up to 2
    LDX      #LAST_SLOT
@count:
    LDA      OBJ_FLAGS,x
    BNE      @used
    INY
    CPY      #$02
    BCS      @game
@used:
    DEX
    BPL      @count
    LDA      $9C                        ; the entry: may the game make it?
    AND      #$3F
    STA      WV_RE
    TAY
    LDA      $0560,y
    BEQ      @done
    BMI      @done
    JSR      reserve_room
    BCC      @game
    STY      WV_RI
    LDY      WV_RE
    LDA      $0560,y
    ORA      #$80
    STA      $0560,y
    JSR      lend_last
    LDX      #LAST_SLOT
    LDA      WV_RE
    JSR      MAKE_ENTRY
    LDY      WV_RI
    LDA      #$01
    STA      RS_USED,y
    STA      WV_RSANY
    LDX      #LAST_SLOT
    JSR      copy_out
    LDA      #$00
    STA      OBJ_FLAGS + LAST_SLOT
    JSR      back_last
@done:
    JMP      MAKE_DONE
@game:
    LDX      #LAST_SLOT
    JMP      SEARCH_ON

; The object loop's end ($C981, in place of DEX / BPL / RTS): the next slot as the game's; past
; slot 0, each entry's turn.
wide_loop:
    DEX
    BMI      @reserve
    JMP      OBJECT_NEXT
@reserve:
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
    LDX      #LAST_SLOT                 ; a free slot, else slot 11 lent
@look:
    LDA      OBJ_FLAGS,x
    BEQ      @free
    DEX
    BPL      @look
    JSR      lend_last
    LDX      #LAST_SLOT
@free:
    STX      WV_RSLOT
    JSR      copy_in
    JSR      OBJECT_ONE
    LDX      WV_RSLOT
    LDA      OBJ_FLAGS,x
    BEQ      @gone                      ; removed (its live flag cleared by the game)
    SEC                                 ; on the original screen?
    LDA      $A0,x
    SBC      CAMERA_X
    LDA      $B0,x
    SBC      CAMERA_X + 1
    CMP      #$10
    BCS      @back
    LDA      WV_LENT
    BNE      @back                      ; slot 11 lent: no free slot for it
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
    STA      OBJ_FLAGS,x
    JSR      back_last
@next:
    INC      WV_RI
    LDA      WV_RI
    CMP      #RS_MAX
    BCS      @done
    JMP      @entry
@done:
    LDX      #$FF
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code"
```

### B. `tools/build.py`

```python
"""Builds the Shatterhand (USA) widescreen hack pack.

Usage: python -I tools/build.py "<Shatterhand (USA).nes>" --pack <out.zxpk>
       python -I tools/build.py "<Shatterhand (Europe).nes>" --pack <out.zxpk>
       python -I tools/build.py "<Tokkyuu Shirei Solbrain (Japan).nes>" --pack <out.zxpk>

Shatterhand (Europe) (PAL) and Tokkyuu Shirei Solbrain (Japan) get packs of their own: the same
code (-D EUROPE / -D JAPAN for the game's routines it calls), their places moved (PLACES); with
the USA ROM in SHATTERHAND_USA, each moved place is checked to hold the USA's code.

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3, each hook a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked by Zaxnes before it applies them. src/wide.s
is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000, the zone fantôme,
which Zaxnes shows to instruction fetches from power-on, the extension unlocked; nothing goes in
the game's free space and the ROM keeps its size. The widescreen is in two groups ("core", Base:
the sprites in the margins and the frame's settings; "enemies", needing it: the objects kept,
asleep and made in the margins; "attacks", needing it: the player's shots past the screen's sides),
with checks of the game's code the hack relies on; the aids
invincible and smooth_scroll are components of their own.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xAA20F73D         # Shatterhand (USA), data without the iNES header
EUROPE = 0x348D3FF1             # Shatterhand (Europe), PAL
JAPAN = 0xB70129F4              # Tokkyuu Shirei Solbrain (Japan)
BANK_SIZE = 0x2000              # MMC3: 8 KiB PRG banks
PACK_START = 0x2000             # the pack's code: the zone fantôme, below the extension at $3000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


BCS = 0xB0


def offset_of(bank, address):
    """File offset (data without header) of `address` in PRG bank `bank` (8 KiB); the fixed
    banks 14 and 15 are at $C000 and $E000."""
    if address >= 0xC000:
        bank = 14 if address < 0xE000 else 15
    return bank * BANK_SIZE + (address & 0x1FFF)


# Where the other builds have the USA places (tools/relocate.py: the USA code from each place on,
# its ROM-address operands left out, found once in the same kind of bank). Unlisted: the same.
PLACES = {
    EUROPE: {0xFF18: 0xFF2F, 0xFF71: 0xFF88, 0xE2BA: 0xE2D7, 0xE772: 0xE78F, 0xF1F7: 0xF214, 0xF209: 0xF226,
             0xAE8B: 0xAE93, 0xAE30: 0xAE38, 0xA19A: 0xA197, 0xFE79: 0xFE90, 0xF1FA: 0xF217,
             0xF20C: 0xF229, 0xC310: 0xC314, 0xC49D: 0xC49F, 0xA1AF: 0xA1AC, 0xAE35: 0xAE3D,
             0xAEAB: 0xAEB3, 0xAEAF: 0xAEB7, 0xAED1: 0xAED9, 0xAED4: 0xAEDC},
    JAPAN: {0xFF18: 0xFA5F, 0xFF71: 0xFAB8, 0xE2BA: 0xE58D, 0xE772: 0xEA45, 0xF1F7: 0xF4CA, 0xF209: 0xF4DC,
            0xC9E6: 0xCE87, 0xC997: 0xCE38, 0xC99A: 0xCE3B, 0xAE8B: 0xAED7, 0xAE30: 0xAE7C,
            0xA19A: 0xA174, 0xB5AE: 0xB5A2, 0xFE79: 0xF9C0, 0xF1FA: 0xF4CD, 0xF20C: 0xF4DF,
            0xC310: 0xC72D, 0xCA24: 0xCEC5, 0xCA85: 0xCF26, 0xC49D: 0xC92C, 0x81A9: 0x819D,
            0xC9D3: 0xCE74, 0xA1AF: 0xA189, 0xAE35: 0xAE81, 0xB5B3: 0xB5A7, 0xB5C8: 0xB5BC,
            0xC9E9: 0xCE8A, 0xB5B1: 0xB5A5, 0xC981: 0xCE22, 0xC97C: 0xCE1D, 0xC985: 0xCE26,
            0xAEAB: 0xAEF7, 0xAEAF: 0xAEFB, 0xAED1: 0xAF1D, 0xAED4: 0xAF20},
}
# Checks whose code differs past its start in a build: the Japanese OAM reset hides the sprites
# with another loop (its first 30 bytes, the rotation of the sprites' start, are the USA's).
CHECK_LENGTHS = {JAPAN: {0xC310: 0x1E, 0xC49D: 0x1A}}
# Places whose code is another build's own (not the USA's with moved operands): the Japanese bank
# switch (`$C92C`: the same banks mapped, without the USA's copy of the register in $47).
OWN_CODE = {JAPAN: {0xC49D}}
NAMES = {SOURCE_CRC: 'Shatterhand (USA)', EUROPE: 'Shatterhand (Europe)',
         JAPAN: 'Tokkyuu Shirei Solbrain (Japan)'}
DEFINES = {SOURCE_CRC: [], EUROPE: ['EUROPE'], JAPAN: ['JAPAN']}
REGIONS = {SOURCE_CRC: 'ntsc', EUROPE: 'pal', JAPAN: 'ntsc'}


def hooks(sym, moved=lambda address: address):
    """The patches by group: (group, bank, address, original bytes, new bytes) at the USA's
    places; bank None for the fixed banks. `moved` gives a build's own address of a USA one (the
    targets the new bytes branch or jump to)."""
    out = []

    def put(group, bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([0xEA]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((group, bank, address, original, new))

    # The frame's wait: the extension's settings for the next frame.
    put('core', None, 0xFF71, 'a9 00 85 01 a9 ff 85 0f', jsr(sym['wide_frame']))
    # The sprite routines: the pair (12.4 and pixel entries), the single sprite, the metasprite's
    # two clipping loops.
    put('core', None, 0xE2BA, 'a5 91 d0 49 a5 93 d0 45', jmp(sym['wide_pair']))
    put('core', None, 0xE772, 'a5 91 d0 51 a5 93 d0 4d', jmp(sym['wide_single']))
    put('core', None, 0xF1F7, '20 0f f2', jsr(sym['wide_meta_forward']))
    put('core', None, 0xF209, '20 0e f3', jsr(sym['wide_meta_backward']))
    # The object loop: the window objects live in, their draw (grey asleep) and behaviour.
    put('enemies', None, 0xC9E6, '18 69 10 c9 30 b0 37 4a 4a a8',
        jsr(sym['wide_column']) + branch(BCS, moved(0xC9E9), moved(0xCA24)))
    put('enemies', None, 0xC997, '20 85 ca', jsr(sym['wide_draw']))
    put('enemies', None, 0xC99A, 'a9 02 20 9d c4 4c 04 80', jmp(sym['wide_behave']))
    # Bank 9: the stage's enemy list, the cell test of an entry.
    put('enemies', 9, 0xAE8B, '20 59 80', jsr(sym['wide_spawn']))
    # The reserve (margin_reserve): the list's search of a free slot, the object loop's end.
    put('enemies', 9, 0xAEAB, '98 48 a2 0b', jmp(sym['wide_make']))
    put('enemies', None, 0xC981, 'ca 10 fa 60', jmp(sym['wide_loop']))
    put('enemies', 9, 0xAE30, 'a9 00 8d ec 05', jsr(sym['wide_groups']))
    # Bank 3: objects that wrap round the screen (margin_edge_spawns).
    put('enemies', 3, 0xA19A, '38 b5 b0 e5 31 90 08 c9 11 90 0a a9 ff d0 02 a9 11 65 31 95 b0',
        jsr(sym['wide_wrap']) + jmp(moved(0xA1AF)))
    # Bank 13: the player's attacks ($0700 objects), their removal past the screen's sides.
    put('attacks', 13, 0xB5AE, 'c9 10 b0 16 85 91',
        jsr(sym['wide_attack']) + branch(BCS, moved(0xB5B1), moved(0xB5C8)))
    return out


# The game's code the hack's code relies on, by group: (bank, address, length). Core: what the
# metasprite routine returns to after its loops (it stores X back). Enemies: the removal the
# window branches to, the draw of an object, the bank switch and behaviour entry it runs, and the
# cell test of the enemy list (bank 8).
CHECKS = {
    'core': [(None, 0xF1FA, 3), (None, 0xF20C, 3), (None, 0xC310, 0x56)],
    'enemies': [(None, 0xCA24, 0x16), (None, 0xCA85, 0x53), (None, 0xC49D, 0x1A),
                (2, 0x8004, 3), (2, 0x81A9, 0x1A), (8, 0x8059, 0x3D), (8, 0x8096, 0x48),
                (None, 0xC9D3, 0x13), (3, 0xA1AF, 3), (9, 0xAE35, 0x75),
                (None, 0xC985, 0x12), (9, 0xAEAF, 0x22), (9, 0xAED4, 0x13)],
    'attacks': [(13, 0xB5B3, 0x1B)],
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
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack_place(offset, address):
    """The place of format 2 for `offset` in the PRG-ROM, run at `address`: its 16 KiB bank, and
    the address with the offset's place in that bank."""
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def place(bank, address):
    return pack_place(offset_of(bank, address), address)


def pack(data, crc, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    sys.path.insert(0, os.path.join(ROOT, 'tools'))
    import relocate
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(DEFINES[crc] + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    places = PLACES.get(crc, {})

    def moved(address):
        return places.get(address, address)

    usa = None
    if crc != SOURCE_CRC:
        reference = os.environ.get('SHATTERHAND_USA')
        if reference:
            image = open(reference, 'rb').read()
            usa = image[16:16 + 0x20000] if image[:4] == b'NES\x1a' else image[:0x20000]

    def own(bank, address, length):
        """The build's place of a USA one, its bytes there checked against the USA's (operands
        that are ROM addresses left out) when the USA ROM is given (SHATTERHAND_USA)."""
        at = moved(address)
        if usa is not None and address in places and address not in OWN_CODE.get(crc, ()):
            import re
            rx = re.compile(relocate.signature(usa, offset_of(bank, address), length), re.S)
            assert rx.match(data, offset_of(bank, at)), f'${address:04X} -> ${at:04X}: not the same code'
        return at

    result = hackpack.Pack(NAMES[crc] + ' widescreen', code[:used], region=REGIONS[crc],
                           mappers=(4,))
    widescreen = result.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'attacks': widescreen.group('attacks', requires=['core'],
                                    label="Shatterhand's attacks in the margins",
                                    label_fr='Attaques de Shatterhand dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            length = CHECK_LENGTHS.get(crc, {}).get(address, length)
            groups[group].check(*place(bank, own(bank, address, length)), length)
    for group, bank, address, original, new in hooks(sym, moved):
        at = own(bank, address, len(original))
        if crc != SOURCE_CRC:
            original = data[offset_of(bank, at):offset_of(bank, at) + len(original)]
        else:
            assert data[offset_of(bank, at):offset_of(bank, at) + len(original)] == original, \
                f'${address:04X}: not the expected bytes'
        groups[group].hook(*place(bank, at), bytes(original), bytes(new))
    # Invincible: an enemy's hit (bank 8 $83AC: the life $05C5 minus the damage $9D) takes 0.
    at = own(8, 0x83B0, 2)
    assert data[offset_of(8, at):offset_of(8, at) + 2] == bytes.fromhex('e5 9d')
    result.component('invincible').group('invincible', label='Invincible',
                                          label_fr='Invincible').hook(
        *place(8, at), 'e5 9d', bytes.fromhex('e9 00'))
    # Level select: the pause's wait for Start; Select sends the game to its stage select.
    at = own(None, 0xFF18, 4)
    assert data[offset_of(None, at):offset_of(None, at) + 4] == bytes.fromhex('a5 04 29 10')
    result.component('level_select').group(
        'level_select', label='Level select (pause, then Select: stage select)',
        label_fr='Sélecteur de niveau (pause, puis Select : choix du stage)').hook(
        *place(None, at), 'a5 04 29 10', jsr(sym['wide_pause']))
    # Smooth scrolling: the main loop's wait reports the camera first.
    at = own(None, 0xFE79, 3)
    smooth = result.component('smooth_scroll').group('smooth_scroll',
                                                     label='Smooth scrolling (from game RAM)',
                                                     label_fr='Défilement lissé (RAM du jeu)')
    smooth.hook(*place(None, at), data[offset_of(None, at):offset_of(None, at) + 3],
                jsr(sym['wide_smooth']))
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, 0x20000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, '
          f'{" + ".join(str(len(group.hooks)) for group in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = bytearray(open(sys.argv[1], 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:])
    crc = zlib.crc32(data)
    assert len(sys.argv) > 3 and sys.argv[2] == '--pack', __doc__
    assert crc in NAMES, 'not Shatterhand (USA), (Europe) or Tokkyuu Shirei Solbrain (Japan)'
    pack(data, crc, sys.argv[3])


if __name__ == '__main__':
    main()
```
