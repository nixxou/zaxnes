# River City Ransom (USA): the widescreen hack

This document describes completely the modification of *River City Ransom (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `rivercityransomwide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte). It is an automatic disassembly: the banks the game maps at `$A000` (the odd
ones) are labelled as at `$8000` (`L_9EF8` of `bank_09.asm` runs at `$BEF8`), and many routines are
left as data; those were read from the ROM's bytes, at the addresses this document gives. Its
`HANDOFF.md` is a static note and is wrong in places, corrected here: the objects are 7 slots, not 9;
the pad the play loop reads is `$EE` raw; the bounds table `$B9EC` is in bank 1 at `$A000`.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *River City Ransom (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `E9C387EC` |
| Packs | `rcr-widescreen.zxpk` (NTSC); `rcr-europe-widescreen.zxpk` (PAL, *Street Gangs (Europe)* `F5A1B8FB` and its Virtual Console dump `3CEEFAD6`); `rcr-japan-widescreen.zxpk` (NTSC, *Downtown Nekketsu Monogatari (Japan)* `2A3CA509` and its Virtual Console dump `39A18397`, `-D JAPAN`) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 8, 9 and 12; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: banks 14 and 15 fixed at `$C000`/`$E000`; `$FED1` maps a 16 KiB pair (8 KiB
  banks 2n and 2n + 1) at `$8000`-`$BFFF` and keeps its number in the last byte of the pair
  (`$BFFF`).
- Three NMIs (`$FF4F` dispatches on `$0100`): `$F103`, `$F12B` and the play NMI `$F168` (the
  sprites' DMA `JSR $FDF4` first, at `$F16D`). All three empty the VRAM queue `$0545` with
  `JSR $FC4D` (`$F114`, `$F13D`, `$F18C`). The IRQ (`$F1D9`) splits the status bar.
- The play loop (`$F27D`) runs on a 30 Hz beat: it waits at `$F2C9` (`LDA $010B / CMP #$02 /
  BCC`) for two NMIs, then counts the beat in `$052B` and the worst lateness in `$06D3`. Its frame:
  the column drawer `$C125`, the sprite build (`$F28E`-`$F296`), the objects (`JSR $8000` of bank 12),
  the scroll for the next picture `JSR $E2A2` (`$F2A2`: `$F6 = $DC - $3B`, `$3D = $DD & 1`), the
  inputs and the pause (`$F731`), the status panel's slide on Select (`$F7AC`).
- **The camera** is `$DD:$DC`, world pixels; `$3B` the picture's offset. A section's camera bounds
  are 4 bytes at `$B9EC + 4 x section` in bank 1 (at `$A000`, read by `$B9B0`): min and max.
- **The streets.** A section (`$42`, 35 of them) has a list of screen records: the word at `$C599 +
  3 x section` (`$C59B` bit 7 set for the sections that scroll), 7 bytes a screen of 256 pixels
  (`$C0F8` multiplies by 7). A record: `+0/+1` a table of 24 row pointers, `+2/+3` the screen's 64
  attribute bytes, `+6 & 3` the 16 KiB bank that holds both. A tile of row r is byte `(x >> 3) & 31`
  of the row entry r points to. The column drawer keeps the nametables (vertical arrangement, two
  screens) from `camera - $60` (`$058B:$058A`) to `camera + $160` (`$058D:$058C`), one 8-pixel
  column (rows 4-23, `$C2C3`-`$C2D2`) and one attribute column (`$C41C`) a frame.
- **The objects.** 7 slots: 0-1 the players, 2-3 the gang members, 4-6 the section's list objects
  (weapons, people, bosses) and the weapons the gang members carry (bank 9 `$BEE1`). x on 16 bits
  (`$83,X` low, `$8C,X` high), world pixels; y `$9E,X`; type `$CB,X`; active `$48,X` bit 7. The object
  loop (bank 12 `$8000`) runs every active slot each beat, wherever it is, and lists it for drawing
  (`$EFC1`); collisions are boxes in world coordinates (bank 3 `$80A3`).
- **The sprite build** (`$ED0E` for the object `$47`): the base x `$0F:$0E` = the object's x less the
  camera plus `$3B`; each sprite's x `$09:$08` = base + offset; it is left out (`$EF3D`, y `$F8`)
  when `$08 < 4`, when its y `$0A < $33` or when `$09` or `$0B` is not 0 (`$EF2B`), else its x is
  `$08 - 4` (`$EF44`). The page is built from `$FC` down (`$052D`); `$EF49` is the game's only
  store of a sprite's x.
- **The section's list** (bank 13 `$B659`, from the section's start, bank 2 `$9C11`/`$9C77`) puts
  its objects in slots 4-6 at fixed world places, many off the screen.
- **The gang spawner** (bank 9 `$B3C8`, called each beat for a gang slot whose `$04F1,X` bit 7 is
  clear, `$FB34`): the section's gang list `$B502`, the members made so far `$04E1`; the place
  (`$BB35`, `$BB72`): one of the section's 8 spawn points (`$BC73`, x and y), from a random one
  (`$052B & 7`), tried up to 8 times (`$BB99`-`$BBCD`) until one is at least 16 pixels off the
  screen (`$BBD0`, its distance at `$BC16`); the first two members of a section take the first point
  tried. The member then walks in, awake.
- Off the screen the game has only these tests of the camera: the running enemy's removal
  (bank 12 `$967F`: removed once off the screen), a walking enemy's turn back with a change of looks
  10 pixels past it (bank 12 `$939A`), an enemy marked as come in (bank 12 `$9BEC`, 16 to 240), a
  boss's wait to be on the screen (bank 9 `$B4AC`), a speech line (bank 13 `$952A`). No object is
  removed at the screen's edge otherwise: the thrown weapons fly on in world coordinates.
- **Damage**: bank 8 `$8CEF` (`LDA $04BF,X / SEC / SBC $07`, X the victim, `$04BF,X` the stamina of
  slots 0-3) and a grab's, bank 13 `$A8C6` (`SBC $1A`, state `$16`); the other stores are the
  password, the shops' food and the section's start.
- **The pad**: `$EE` player 1's new presses (`$FD8C` and its filter), `$F0` the buttons held ( A `$80`, B `$40`, Select `$20`,
  Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01`). Select slides the status panel
  (`$F7AC`), Start pauses (`$3F` bit 5).
- **The districts' starts**: `$F47A` (after a defeat) sends the player back to the district's
  first entry, `$F49A + section` (entries `$00`, `$02`, `$06`, `$11`, `$18`), through the game's
  change of section: the entry `$46`, `$36`/`$37` bit 7 (bank 2 `$9C24`, the entry records at
  `$A43D + 5 x entry`). A dead debug skip at `$F985` (never called) does the same with Select and
  `$F0` bit 7, going to entry `$42 + 1`.

## 3. The hack

### The margins (A1)

The margins are the decoder's (`wide_decode/rivercityransom.rs`): for each row it reads the
section's screen records as the column drawer does (the same tables, the bank of the record), from
the camera `$DD:$DC`, and keeps the row only when 20 of its 32 visible columns match the nametable, tile and palette (its
attribute bits), and a row of blank tiles only outside the street's playfield rows 4-23 (the streets' rows 0-3 and
24-29) proves nothing (a blank centre row inside them is kept: section 6's row 10 at camera `$72`,
pillars and shop tops past the screen): the title, the menus, the shops' text and the status rows keep empty margins. It shows the
street from the section's camera min to max + 256 (the game never shows a column past them), and
draws the game's masked left column. The nametables would give only 96 pixels a side (`camera -
$60` to `camera + $160`); the decoder gives any margin. Checked against the nametables in section 0:
rows 4-23 and the attribute rows 1-6 all equal over `camera - 96` to `camera + 352`.

### The frame's settings

`wide_nmi` at the VRAM queue's drain of every NMI (`$F114`, `$F13D`, `$F18C`): the margin asked
(up to 248), `256 - M`, the objects' margin (M with `margin_enemies`, else 0), the spawner's margin
(M with `margin_edge_spawns` too) and its bounds, the overclock lines.

### The objects in the margins (A2, `margin_enemies`)

Every object already acts off the screen (case 1 of REQUIREMENTS C3): only the drawing is cut.

- `wide_spr_start` (`$F28E`): the play loop's sprite page is declared (`$500C`, high bytes kept per
  page with `$5007` bit 5), then the game's `LDA #$FC / STA $052D`.
- `wide_spx` (`$EF2B`): the sprite's x on 16 bits (`$09:$08 - 4`); on the screen high byte 0; in
  the right margin (high 1, low below M) high 1; in the left one (high `$FF`, low from 256 - M) high
  `$FF`; past them left out as the game leaves out a sprite past the edge. The y tests are the
  game's. Every sprite the build places gets its high byte (the game's only x store), so the other
  sprite builds (the cut scenes, which do not declare the page) keep no stale high byte. Without the
  objects' margin: the game's tests, in its order, and the high byte 0.
- `wide_gone` (bank 12 `$967F`): a running gang member is removed past the margin instead of as soon
  as it leaves the screen (it vanished in the margin).
- `wide_turn` (bank 12 `$93A1`): a walking enemy turns back (and changes its looks) 10 pixels past
  the wide view instead of the screen (it did so in the margin).

### Gang members from past the wide view (A5, `margin_edge_spawns`)

The gang spawner is the game's generator: it makes a member at a spawn point off the screen when a
gang slot is free. Pushed to the wide edge: `wide_spawn` (bank 9 `$BC16`) gives a point in the wide
view (`-(E + 15) <= d < 256 + E + 16`, E the objects' margin) the distance 0, which the game rejects
as on the screen; `wide_spawn_begin` (`$BB99`) and `wide_spawn_next` (`$BBCB`) give eight more tries
with the game's own test when none of the eight was off the wide view, so that the member is made
where the game would make it rather than at the last point tried (never lost, never waiting). The
section's first two members take the first point tried, as in the game. The number of members is
the game's (two slots).

### Waiting in the margins (A3, `margin_freeze`, `margin_freeze_tint`)

The game has its own sleep off the screen (REQUIREMENTS D27): two gates hold an object until it
is 16 to 240 pixels into the screen, a gang member's come-in mark (bank 12 `$9BEC`, its script 23,
given at `$87E7` while `$04F3,X` bit 7 is set: off the band it sets that bit again and does
nothing else) and a boss's wait before its fight (bank 9 `$B4AC`: in the band it starts the fight,
`$0512`). `wide_come` takes both tests (`$9BF0`, `$B4AC`): with `margin_freeze` the game's band, so
such an object waits in a margin as it waits off the screen in the original, marked per slot
(`WV_HELD`, the last beat's copy `WV_HELDD` for the sprite build) and its sprites in a margin greyed
with `margin_freeze_tint` (`$5101 + 4n` bit 0, from `wide_spx`); without it the band is widened by
the objects' margin (`16 - OM` to `240 + OM`), so the member comes in and the boss's fight starts in
the margin. With no objects' margin the game's band. Gang members walking in from the spawner are
not held (script 20, active off the screen in the original: slot 2 from x `$241` at camera 0 to
`$0CA` in 240 frames).

### Alex's attacks (A4, `alex_attacks_4_3`)

The hit loop (bank 8 `$8018`) asks `$82C8` for the attacker's box (`$803D`) and the victim's
(`$8081`); `$82D3`-`$82E6` gives no box unless `0 <= x - camera < 256` (the boxes themselves are
16-bit, bank 3 `$A0A3`/`$A17B`/`$A1D7`). `wide_box` (`$82DC`): with the option the game's test (no
hit in the margins: a thrown weapon passes through a margin enemy as in the original off the
screen); without it the wide view's (from 256 - M to 256 + M), so punches and thrown weapons hit
there.

### The aids

- **No slowdown** (`$F16D`, the play NMI's first call): overclock 255.
- **Smooth scrolling** (`$F2A2`, after the game's `JSR $E2A2`): the camera of the next picture,
  `$DD:$DC - $3B`, status 1 (x only: the camera moves 2 pixels every other frame, the 30 Hz beat;
  there is no fraction). Only the play loop reports.
- **Invincible** (bank 8 `$8CF1`, bank 13 `$A8C6`, `$A8A7` in the Japanese build): `wide_hit` and
  `wide_grab` keep a player's stamina (slots 0-1) against a hit and a grab (state `$16`); the gang
  members' damage is the game's. No pit.
- **Level select** (`$F7AC`, the game's Select test): Select with Down held (`$F0`, player 1's held buttons) goes to the next
  district's start, with Up held to the previous one's (the game's respawn entries `$00`, `$02`,
  `$06`, `$11`, `$18`), through the game's own exit (the same writes as its dead debug skip `$F985`).
  The warp's Select is eaten until let go (`WV_SEL`). Not while paused.
  Plain Select slides the status panel as before. The money, the stats and the bosses beaten stay
  as they are. The game's debug skip was not used as it is: it needs `$F0` bit 7 (player 1's A
  held: A + Select) and goes to entry `$42 + 1`, which is not a district's start.

### Not here, for this game

- **A3's tint** (`margin_freeze_tint`): not offered. The only held object reached in play, a boss
  waiting for its fight, has no sprites in the game while it waits, and the other gate's script 23
  was never reached: there is nothing to grey.
- **A6 Extra room and slotless sleepers** (`margin_reserve`, `margin_freeze_slotless`): the game has
  a fixed number of enemies by design, two gang slots (2-3) filled one member at a time by the
  spawner (`$04E1`), and three list slots made at the section's start. The hack makes no enemy the
  game would not make, so it takes no slot from it.

## 4. Options

| Key | Bit | Default | Label | What it gates |
|---|---|---|---|---|
| `margin_enemies` | 0 | on | Gang members and objects in the margins | `wide_spx`, `wide_gone`, `wide_turn` |
| `margin_edge_spawns` | 8 | on | Gang members arrive from past the widescreen edge | `wide_spawn` (with the objects' margin) |
| `margin_freeze` | 5 | off | Bosses start their fight only on the 4:3 screen | `wide_come`: the game's band, else widened |
| `alex_attacks_4_3` | 7 | off | Attacks limited to 4:3 (no hits in the margins) | `wide_box`: the game's screen test, else the wide view's |
| `no_slowdown` | 2 | on | No slowdown | the component `no_slowdown` |
| `smooth_scroll` | 3 | off | Smooth scrolling (from game RAM) | the component `smooth_scroll` |
| `invincible` | 1 | off | Invincible | the component `invincible` (hit and grab) |
| `level_select` | 4 | off | Level select (hold Down / Up, press Select: next / previous district) | the component `level_select` |

## 5. CPU time

Without `no_slowdown` the hack asks for 16 lines (48 with the objects' margin): its sprite test costs
about 25 cycles a sprite more than the game's. Measured from power-on, 2400 frames, the same inputs
(the title, a new game, walking right and punching in Cross Town), the beat counter `$052B`: the
original ends at `$9B` and never late (`$06D3` 0). With 0 lines the hack lost 6 beats; with 16 lines
(margin 128, options off, and margin 0) it ends at `$9B`, one beat earlier from the intro on (a late
frame of the original's intro is gone) and one late beat at the end. With `no_slowdown` (the
default) at margin 0 the RAM at frame 2400 is the original's but the stack.

## 6. Checks

- Parity (measured with `no_slowdown` on, the default; without it the 16 lines remove one late
  frame of the original's intro, see section 5): margin 0, the default options, 2400 frames from power-on against the ROM without the pack:
  RAM equal but the stack (`$01DF`-`$01EA`, the hooks' return addresses), nametables equal.
- Objects: a gang member at the camera less 68 drawn in the left margin, one about 100 pixels past the
  right edge drawn there, one past the margin not drawn; the left margin's street continuous.
- Edge spawns: a member made from the same state at the same beat: at x `$1DB` (373 past the camera,
  in the right margin at M 128) without the option, `$1F3` with it (past 400).
- Invincible: from a fight, 900 frames standing: stamina `$3D` kept, against `$3D` to `$19` without;
  a grab (state `$16` poked): `$3D` kept, `$31` without.
- Level select: Down held from frame 10, Select at 20: section and entry 2.
- Title: no margin tile (rows of blank tiles only are left out); section 2, camera `$03` and `$B2`: every row's margins filled, the row under the awnings (row 10) too; section 6 at camera `$72`: its blank row 10 keeps its margins.
- Attacks: **not checked in play** (no thrown weapon at a margin enemy was driven); the hook was
  checked by bytes in every build.
- Level select: Down + Select from Cross Town: section and entry 2, again 6; Up + Select: `$18`
  (Oak Hill Mall); Select alone: the status panel, no warp.
- Smooth scrolling: 600 frames walking, margin 128 and 0: the report equals the picture's scroll on
  all 218 frames the camera moved.
- Waiting in the margins, the boss's wait (bank 9 `$B4AC`): section `$1D` reached through its entry
  `$1D` (the game's exit writes), its gang list's fifth member (`$04E1` 4, both gang slots freed) is
  Otis, placed at x `$2E8`. Without the pack his fight starts (`$0512` `$20`, `$04F3` `$80`) when the
  camera reaches `$1FF` (233 pixels into the screen); with `margin_freeze` the same (held flag set
  until then); without it at camera `$194`-`$1BF`, his line "Yo, no dirty shoes" shown with him in
  the right margin (270 pixels past the camera at `$1DA`). A waiting boss has no sprites in the game
  (nothing to grey); the tint greys a held object's drawn sprites only.
- The come-in mark (script 23, bank 12 `$9BEC`): **not checked in play**. Script 23 is given only at
  `$87E7` (the AI's choice while `$04F3,X` bit 7), and forced values (`$78`, `$0306`, `$51`, `$76`)
  were replaced by the choice at `$8855` (script 20) before the script ran; no section where it
  happens naturally was found.
- Edge spawns, second round: at camera `$1A3`-`$1B3` all eight spawn points of Cross Town are in
  the wide view (M 128); a member made there took the second round (`WV_FB` 1) and was placed at a
  point the game accepts (`$2C0`, `$2F1`, `$2D8`), the same as without the option.
- Street Gangs (Europe): its pack found every part (19 of 19 and the four aids) and plays into Cross
  Town with its margins and objects.
- Downtown Nekketsu Monogatari (Japan): its own pack (section 7) found every part, plays into the
  first street with both margins and the objects; invincible (stamina `$3F` kept, `$23` without),
  level select (Down + Select: section 2), smooth scrolling (173 of 173 moving frames equal).

## 7. The Japanese build

*Downtown Nekketsu Monogatari (Japan)* and its Virtual Console dump (they differ in bank 5 and the
CHR) have the USA's RAM, the same banked code at every banked hook (banks 8, 9 and 12) and the same
section table `$C599` and districts' table `$F49A`. Found by matching each place's bytes in the
fixed bank (`jpmap.py`): the sprite tests at `$EF68` (left out `$EF7A`, placed `$EF89`), the play
loop's scroll call at `$F29F` (`JSR $E312`), the Select test at `$F7AE`, the VRAM drain at `$FC0D`
(its three calls `JSR $FC0D` at the USA's places), the sprite DMA call and the build's start where
the USA has them. The decoder's camera bounds are at `$B942` of bank 1; the screen records have the
same format. `BUILDS` gives the places, the bytes and `-D JAPAN` (the two moved routines).

## 8. Files

- `src/wide.s`, `tools/build.py`, `tools/doc_body.md`, `tools/make_doc.py`;
- `probes/`: the probe and the scripts used, `tools/zaxnes-probe-accessors.patch`;
- `disasm/zaxnes-local/`: the disassembly.

### A. `src/wide.s`

```asm
; River City Ransom (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM). Its registers and
; RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/rivercityransom.rs): the
; section's screens, read from the game's own screen records as its column drawer ($C163) reads
; them.
;
; The objects (slots 0-1 the players, 2-3 the gang members, 4-6 the weapons, the people and the
; bosses of the section's list) keep a 16-bit world x ($83,X low, $8C,X high) and all act off the
; screen: the object loop (bank $0C, $8000) runs and lists every slot for drawing, and the sprite
; build (fixed bank, $ED0E) places each sprite at the object's x less the camera ($DD:$DC) plus
; $3B and its offset, on 16 bits ($09:$08), leaving out those past the screen ($EF2B). Here
; (margin_enemies) a sprite in a margin is placed there with its high byte. The gang members are
; made by the gang spawner (bank 9, $B472) at one of the section's 8 spawn points, the first one
; at least 16 pixels off the screen ($BC16); here (margin_edge_spawns) off the wide view, the
; game's own test kept as the fallback. An enemy that leaves the screen while it runs away is
; removed as soon as it is off it (bank $0C, $967F); here past the margin.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_EDGE        = $01           ; bit 8 (the second byte): margin_edge_spawns
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint (not offered: nothing to grey)
OPT_ATTACKS     = $80           ; bit 7: alex_attacks_4_3
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M: a sprite left of the screen is shown from it
WV_EDGE         = EXT + $203    ; the gang spawner's margin (0: the game's test)
WV_FB           = EXT + $204    ; the spawner's second round, with the game's own test
WV_T0           = EXT + $205    ; scratch
WV_T1           = EXT + $206
WV_T2           = EXT + $207
WV_RL           = EXT + $208    ; the spawner: right of the wide view from 256 + E + 16
WV_RH           = EXT + $209
WV_LL           = EXT + $20A    ; left of it below -(E + 15)
WV_LH           = EXT + $20B
WV_SEL          = EXT + $20C    ; the level select's Select, held since its warp
WV_TINT         = EXT + $20D    ; the held objects in the margins greyed (freeze and tint on)
WV_BLL          = EXT + $20E    ; the come-in gates' band: from 16 - W (W the wake margin)
WV_BLH          = EXT + $20F
WV_BRL          = EXT + $210    ; below 240 + W
WV_BRH          = EXT + $211
WV_WAKE         = EXT + $212    ; W: the objects' margin without margin_freeze, else 0
WV_BOX          = EXT + $213    ; the hit boxes' margin: OM without alex_attacks_4_3, else 0
WV_HELD         = EXT + $218    ; per slot 0-6: held off the band at this beat's gate
WV_HELDD        = EXT + $220    ; the same, of the last beat, for the sprite build

; The extra CPU time without no_slowdown (Zaxnes ends it at the game's wait for its 30 Hz beat,
; $F2C9): measured, see the hack doc.
HACK_LINES      = 48            ; with the objects' margin
HACK_LINES_0    = 16            ; without it (the sprite hook still runs)

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
.ifdef JAPAN                    ; Downtown Nekketsu Monogatari: the same routines, moved
VRAM_DRAIN      = $FC0D
SCROLL_SET      = $E312
.else
VRAM_DRAIN      = $FC4D         ; the NMI's call that empties the VRAM queue (all three NMIs)
SCROLL_SET      = $E2A2         ; the play loop's scroll for the next picture ($F6 = $DC - $3B)
.endif
OAM_DMA         = $FDF4         ; the play NMI's first call: the sprite page's DMA
CAMERA_X        = $DC           ; the camera across, $DD:$DC, world pixels
CAMERA_XH       = $DD
SHAKE           = $3B           ; the picture's offset (the scroll is the camera less it)
OBJ_X           = $83           ; an object's x, low ($83,X) and high ($8C,X)
OBJ_XH          = $8C
SPR_X           = $08           ; a sprite's x plus 4 ($09 its high byte), y ($0A, $0B high)
SPR_XH          = $09
SPR_Y           = $0A
SPR_YH          = $0B
OAM             = $0200
OAM_NEXT        = $052D         ; the next free sprite of the page (from $FC down)
SPAWN_D         = $1C           ; the spawner's distance of a point to the camera, low byte
SPAWN_TRIES     = $1B           ; the spawner's tries left
SPAWN_LOOP      = $BB9D         ; the spawner's next try (bank 9 at $A000)
STAMINA         = $04BF         ; the life of a player or gang member ($04BF,X)
DAMAGE          = $07
PAD_NEW         = $EE           ; player 1's pad, as the play loop reads it ($FD8C)
PAD_HELD        = $F0           ; player 1's held buttons
BTN_SELECT      = $20
BTNS_UP_DOWN    = $0C           ; Up $08, Down $04
BTN_UP          = $08
PAUSE_FLAGS     = $3F           ; bit 5: paused
SECTION         = $42
ENTRY           = $46           ; the entry a section change goes to
DISTRICT        = $F49A         ; per section: the district's first entry (the respawn's)
FLAGS_3E        = $3E
EXIT_P1         = $36
EXIT_P2         = $37

.segment "CODE"
.org $2000

; The VRAM queue's drain ($F114, $F13D, $F18C: every NMI, in place of JSR $FC4D): the settings of
; the frame, then the game's call.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    EOR      #$FF                   ; 256 - M (0 when M is 0: no margin)
    CLC
    ADC      #$01
    STA      WV_LOL
    ; The objects' margin (margin_enemies) and the spawner's (margin_edge_spawns, with it).
    LDA      #$00
    STA      WV_MO
    STA      WV_EDGE
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    STA      WV_MO
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @objects_set
    LDA      WV_M
    STA      WV_EDGE
@objects_set:
    ; The come-in gates: the game's 16-240 with margin_freeze (and its tint), else widened by OM.
    LDA      #$00
    STA      WV_TINT
    LDA      WV_MO
    STA      WV_WAKE
    BEQ      @gates
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @gates
    LDA      #$00                   ; asleep: the game's band
    STA      WV_WAKE
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    STA      WV_TINT
@gates:
    LDA      WV_MO                  ; the hit boxes: the game's screen with alex_attacks_4_3
    STA      WV_BOX
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BEQ      :+
    LDA      #$00
    STA      WV_BOX
:
    LDA      #$10
    SEC
    SBC      WV_WAKE
    STA      WV_BLL
    LDA      #$00
    SBC      #$00
    STA      WV_BLH
    LDA      #$F0
    CLC
    ADC      WV_WAKE
    STA      WV_BRL
    LDA      #$00
    ADC      #$00
    STA      WV_BRH
    ; The spawner's bounds: 256 + E + 16 on the right, -(E + 15) on the left.
    LDA      WV_EDGE
    CLC
    ADC      #$10
    STA      WV_RL
    LDA      #$01
    ADC      #$00
    STA      WV_RH
    LDA      #$F1
    SEC
    SBC      WV_EDGE
    STA      WV_LL
    LDA      #$FF
    SBC      #$00
    STA      WV_LH
    ; The extra CPU time: no_slowdown sets its own (255) at the play NMI's first call.
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clock_set
    LDA      WV_MO
    BEQ      @lines_0
    LDA      #HACK_LINES
    BNE      @clock
@lines_0:
    LDA      #HACK_LINES_0
@clock:
    STA      WIDE_OVERCLOCK
@clock_set:
    JMP      VRAM_DRAIN

; The play loop's sprite build ($F28E, in place of LDA #$FC / STA $052D): the page built is
; declared (its high bytes start from 0, kept with it for a lag frame), then the game's start.
wide_spr_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #>OAM
    STA      WIDE_PAGE
    LDX      #$06                   ; the objects held at the last beat's gates, for this build
:   LDA      WV_HELD,X
    STA      WV_HELDD,X
    LDA      #$00
    STA      WV_HELD,X
    DEX
    BPL      :-
    LDA      #$FC
    STA      OAM_NEXT
    RTS

; A sprite's x ($EF2B, in place of the game's tests of x >= 4, y >= $33 and both high bytes 0,
; then LDA $08 / SEC / SBC #$04 / STA $0203,X): carry set, the sprite is left out (the game's
; $EF3D); clear, it is placed and the build goes on at $EF4C. X is the sprite's place in the
; page. Without the objects' margin the game's own tests.
wide_spx:
    LDA      WV_MO
    BNE      @wide
    LDA      SPR_X                  ; the game's tests, in its order
    CMP      #$04
    BCC      @out
    LDA      SPR_Y
    CMP      #$33
    BCC      @out
    LDA      SPR_XH
    ORA      SPR_YH
    BNE      @out
    STA      WIDE_SPRHI,X           ; A = 0: on the screen
    LDA      SPR_X
    SBC      #$04                   ; carry set by the CMP #$33
    STA      OAM + 3,X
    CLC
    RTS
@wide:
    LDA      SPR_Y                  ; the game's y tests, kept
    CMP      #$33
    BCC      @out
    LDA      SPR_YH
    BNE      @out
    LDA      SPR_X                  ; the sprite's x on 16 bits
    SEC
    SBC      #$04
    STA      WV_T0
    LDA      SPR_XH
    SBC      #$00
    STA      WV_T1
    BEQ      @place                 ; on the screen (A = 0)
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_T0                  ; the left margin: from 256 - M
    CMP      WV_LOL
    BCC      @out
    LDA      #$FF
    BNE      @place
@right:
    LDA      WV_T0                  ; the right margin: below M
    CMP      WV_MO
    BCS      @out
    LDA      #$01
@place:
    STA      WIDE_SPRHI,X
    LDA      WV_T1                  ; the tint: an object the game holds off the view, in a margin
    BEQ      @flags
    LDA      WV_TINT
    BEQ      @flags
    STX      WV_T2
    LDX      $47                    ; the object being drawn
    LDA      WV_HELDD,X
    LDX      WV_T2
@flags:
    STA      WIDE_SPRHI + 1,X
    LDA      WV_T0
    STA      OAM + 3,X
    CLC
    RTS
@out:
    SEC
    RTS

; The gang spawner's search (bank 9, $BB99, in place of LDA #$07 / STA $1B): eight tries, the
; wide view's test first.
wide_spawn_begin:
    LDA      #$00
    STA      WV_FB
    LDA      #$07
    STA      SPAWN_TRIES
    RTS

; A spawn point's distance to the camera (bank 9, $BC16, in place of LDA $83,X / SEC / SBC $DC /
; STA $1C / LDA $8C,X / SBC $DD; the game's BPL and its tests follow on A): the game's distance,
; or, with margin_edge_spawns, 0 (rejected, as a point on the screen is) for a point in the wide
; view.
wide_spawn:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      SPAWN_D
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    STA      WV_T1
    LDA      WV_EDGE
    BEQ      @game
    LDA      WV_FB
    BNE      @game
    LDA      SPAWN_D                ; d >= 256 + E + 16: right of the wide view
    CMP      WV_RL
    LDA      WV_T1
    SBC      WV_RH
    BVC      :+
    EOR      #$80
:   BPL      @game
    LDA      SPAWN_D                ; d < -(E + 15): left of it
    CMP      WV_LL
    LDA      WV_T1
    SBC      WV_LH
    BVC      :+
    EOR      #$80
:   BMI      @game
    LDA      #$00                   ; in the wide view: rejected
    STA      SPAWN_D
    RTS
@game:
    LDA      WV_T1
    RTS

; The spawner's next try (bank 9, $BBCB, in place of DEC $1B / BPL $BB9D; the RTS after it
; kept): when the eight tries found no point off the wide view, eight more with the game's own
; test, so that the gang member is made where the game makes it (it never waits nor is lost).
wide_spawn_next:
    DEC      SPAWN_TRIES
    BMI      @end
@again:
    PLA
    PLA
    JMP      SPAWN_LOOP
@end:
    LDA      WV_EDGE
    BEQ      @done
    LDA      WV_FB
    BNE      @done
    INC      WV_FB
    LDA      #$07
    STA      SPAWN_TRIES
    BNE      @again
@done:
    RTS

; A running enemy's removal off the screen (bank $0C, $967F, in place of LDA $83,X / SEC /
; SBC $DC / LDA $8C,X / SBC $DD; the game's BEQ keeps it): Z set, kept. With the objects' margin
; kept while it is in the wide view.
wide_gone:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_T0
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    STA      WV_T1
    LDA      WV_MO
    BEQ      @game
    LDA      WV_T1
    BEQ      @keep
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @gone
    LDA      WV_T0
    CMP      WV_LOL
    BCS      @keep
    BCC      @gone
@right:
    LDA      WV_T0
    CMP      WV_MO
    BCC      @keep
@gone:
    LDA      #$01
    RTS
@keep:
    LDA      #$00
    RTS
@game:
    LDA      WV_T1
    RTS

; A walking enemy's turn back off the screen (bank $0C, $93A1, in place of LDA $8C,X / SBC $DD;
; $1A holds the distance's low byte; the game's BEQ, BPL, negation and CMP #$0A follow): the game
; turns it round, changing its looks, 10 pixels past the screen. With the objects' margin 10
; pixels past the wide view: in a margin $1A is 0 (not far enough), past it less the margin.
wide_turn:
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    STA      WV_T1
    LDA      WV_MO
    BEQ      @game
    LDA      WV_T1
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @game
    LDA      $1A                    ; left: in the margin from 256 - M
    CMP      WV_LOL
    BCS      @margin
    CLC
    ADC      WV_MO                  ; past it: the distance less the margin, negated by the game
    STA      $1A
    BCC      @game
@right:
    LDA      $1A
    SEC
    SBC      WV_MO
    BCC      @margin
    STA      $1A
    BCS      @game
@margin:
    LDA      #$00
    STA      $1A
@game:
    LDA      WV_T1
    RTS

; The game's gates that hold an object off the screen until it is 16 to 240 pixels into it: a gang
; member's come-in mark (bank $0C, $9BF0, in place of the distance and its tests; then BCS $9C07
; held, else JMP $9C10) and a boss's wait for its fight (bank 9, $B4AC; BCS $B4A4 held, else
; JMP $B4C3). Carry clear: in the band. With margin_freeze the game's band (the object asleep in a
; margin, marked for the tint), without it the band widened by the objects' margin.
wide_come:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      $1A                    ; as the game leaves it
    STA      WV_T0
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    STA      WV_T1
    LDA      WV_T0                  ; d >= 16 - W
    CMP      WV_BLL
    LDA      WV_T1
    SBC      WV_BLH
    BVC      :+
    EOR      #$80
:   BMI      @held
    LDA      WV_T0                  ; d < 240 + W
    CMP      WV_BRL
    LDA      WV_T1
    SBC      WV_BRH
    BVC      :+
    EOR      #$80
:   BPL      @held
    LDA      #$00
    STA      WV_HELD,X
    CLC
    RTS
@held:
    LDA      #$01
    STA      WV_HELD,X
    SEC
    RTS

; A hit box's place (bank 8, $82DC, in place of LDA $8C,X / SBC $DD / STA $000B,Y and the game's
; BCC / BNE to "no box" at $82D0; $000A,Y holds the distance's low byte, the carry its borrow): the
; hit loop ($8018) gives an attacker ($803D) and a victim ($8081) a box only when 0 <= x - camera
; < 256. With alex_attacks_4_3 the game's test; without it the wide view's. Carry set: no box.
wide_box:
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    STA      $000B,Y
    BCC      @neg
    BNE      @right
    CLC                             ; on the screen
    RTS
@right:
    CMP      #$01
    BNE      @none
    LDA      WV_BOX
    BEQ      @none
    LDA      $000A,Y
    CMP      WV_BOX
    BCC      @box
@none:
    SEC
    RTS
@neg:
    CMP      #$FF
    BNE      @none
    LDA      WV_BOX
    BEQ      @none
    LDA      $000A,Y
    CMP      WV_LOL
    BCC      @none
@box:
    CLC
    RTS

; Invincible (the component invincible): a hit's damage (bank 8, $8CF1, in place of
; LDA $04BF,X / SEC / SBC $07; the game's BCS and store follow): none for a player (slots 0-1).
wide_hit:
    LDA      STAMINA,X
    CPX      #$02
    BCC      @player
    SEC
    SBC      DAMAGE
    RTS
@player:
    SEC                             ; no borrow: the stamina kept
    RTS

; Invincible: a grab's damage (bank 13, $A8C6, in place of LDA $04BF,X / SEC / SBC $1A; the
; game's BCS and store follow; $A8A7 in the Japanese build): none for a player.
wide_grab:
    LDA      STAMINA,X
    CPX      #$02
    BCC      @player
    SEC
    SBC      $1A
    RTS
@player:
    SEC
    RTS

; No slowdown (the component no_slowdown): the play NMI's first call ($F16D, in place of
; JSR $FDF4): nearly a frame more of CPU time, then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      OAM_DMA

; Smooth scrolling (the component smooth_scroll): the play loop's scroll for the next picture
; ($F2A2, in place of JSR $E2A2): the game's call, then the camera that picture is scrolled to,
; $DD:$DC less $3B (the play loop only: the title and the menus report nothing).
wide_smooth:
    JSR      SCROLL_SET
    LDA      CAMERA_X
    SEC
    SBC      SHAKE
    STA      REPORT + 1
    LDA      CAMERA_XH
    SBC      #$00
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    RTS

; Level select (the component level_select): the game's test of Select ($F7AC, in place of
; LDA $EE / AND #$20; Select alone slides the status panel): Select with Down held goes to the
; next district's start, with Up held to the previous one's (the respawn points of the game's
; table $F49A, its entries $00, $02, $06, $11 and $18, the last Oak Hill), through the game's own
; change of section (as an exit: the entry $46, $36 and $37 bit 7). The play loop reads the pad
; raw ($EE, its $FD8C), so the Select of a warp is eaten until it is let go (WV_SEL). Not while
; paused.
wide_level:
    LDA      PAD_NEW
    AND      #BTN_SELECT
    BNE      @select
    STA      WV_SEL                 ; let go (A = 0, Z set: the game's no Select)
    RTS
@select:
    LDA      WV_SEL
    BNE      @eaten                 ; the warp's Select still held
    LDA      PAD_HELD
    AND      #BTNS_UP_DOWN
    BEQ      @game
    LDA      PAUSE_FLAGS
    AND      #$20
    BNE      @game
    LDA      #$01
    STA      WV_SEL
    STX      WV_T2
    LDX      SECTION
    CPX      #$23
    BCS      @restore
    LDA      DISTRICT,X
    STA      WV_T0                  ; the district in play
    LDA      PAD_HELD
    AND      #BTN_UP
    BNE      @previous
    LDA      #$02                   ; the next one: the first start past it
    CMP      WV_T0
    BEQ      :+
    BCS      @go
:   LDA      #$06
    CMP      WV_T0
    BEQ      :+
    BCS      @go
:   LDA      #$11
    CMP      WV_T0
    BEQ      :+
    BCS      @go
:   LDA      #$18
    CMP      WV_T0
    BEQ      :+
    BCS      @go
:   LDA      #$00
    BEQ      @go
@previous:
    LDA      #$11                   ; the previous one: the last start before it
    CMP      WV_T0
    BCC      @go
    LDA      #$06
    CMP      WV_T0
    BCC      @go
    LDA      #$02
    CMP      WV_T0
    BCC      @go
    LDA      #$00
    CMP      WV_T0
    BCC      @go
    LDA      #$18
@go:
    STA      ENTRY
    LDA      FLAGS_3E               ; the game's exit (its dead debug skip at $F985 does the same)
    AND      #$FB
    ORA      #$03
    STA      FLAGS_3E
    LDA      #$80
    STA      EXIT_P1
    STA      EXIT_P2
@restore:
    LDX      WV_T2
@eaten:
    LDA      #$00                   ; Z set: the game's Select skipped
    RTS
@game:
    LDA      #BTN_SELECT            ; Z clear: the game's Select
@rts:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the River City Ransom (USA) widescreen hack pack.

Usage: python -I tools/build.py <River City Ransom (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000; the game maps a 16 KiB pair at
$8000-$BFFF, its routine $FED1). A hook's place is written here as an 8 KiB bank of the file and a
CPU address, or a CPU address of the fixed banks; the pack counts in 16 KiB banks, of which only
the low 14 bits of the address are the offset. Each hook carries the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its
size. The margins are the decoder's (Zaxnes, wide_decode/rivercityransom.rs).
"""

NAME = 'River City Ransom (USA) widescreen'
SOURCE_CRC = 0xE9C387EC         # River City Ransom (USA), data without the header
# The builds: (name, region, places moved from the USA's, the game's bytes where they differ, the
# assembler's defines). Street Gangs (Europe) and its Virtual Console dump have the USA's code and
# tables at every place the hack uses (a PAL pack). Downtown Nekketsu Monogatari (Japan) and its
# Virtual Console dump (they differ in bank 5 and the CHR only) have the same RAM and banked code;
# in the fixed bank the sprite tests, the play loop's scroll call and Select test are moved, and the
# calls the hooks replace go to moved routines (the VRAM drain $FC0D, the scroll $E312): -D JAPAN.
JAPAN_MOVED = {(13, 0xA8C6): (13, 0xA8A7), 0xEF2B: 0xEF68, 0xEF3D: 0xEF7A, 0xEF4C: 0xEF89, 0xF2A2: 0xF29F, 0xF7AC: 0xF7AE,
               0xFC4D: 0xFC0D}
JAPAN_BYTES = {0xF114: '20 0d fc', 0xF13D: '20 0d fc', 0xF18C: '20 0d fc', 0xF2A2: '20 12 e3'}
BUILDS = {
    0xE9C387EC: (NAME, 'ntsc', {}, {}, ()),
    0xF5A1B8FB: ('Street Gangs (Europe) widescreen', 'pal', {}, {}, ()),
    0x3CEEFAD6: ('Street Gangs (Europe) widescreen', 'pal', {}, {}, ()),
    0x2A3CA509: ('Downtown Nekketsu Monogatari (Japan) widescreen', 'ntsc', JAPAN_MOVED, JAPAN_BYTES,
                 ('JAPAN',)),
    0x39A18397: ('Downtown Nekketsu Monogatari (Japan) widescreen', 'ntsc', JAPAN_MOVED, JAPAN_BYTES,
                 ('JAPAN',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes). The VRAM queue's drain in
# each of the three NMIs (JSR $FC4D): the frame's settings.
HOOKS = [
    (0xF114, '20 4d fc', lambda s: jsr(s['wide_nmi'])),
    (0xF13D, '20 4d fc', lambda s: jsr(s['wide_nmi'])),
    (0xF18C, '20 4d fc', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the play loop's sprite build start (the page declared), a sprite's x
    # tests (then the game's $EF3D left out, $EF4C placed), a running enemy's removal (bank 12).
    (0xF28E, 'a9 fc 8d 2d 05', lambda s: jsr(s['wide_spr_start'])),
    (0xEF2B, 'a5 08 c9 04 90 0c a5 0a c9 33 90 06 a5 09 05 0b f0 07',
     lambda s: jsr(s['wide_spx']) + bytes([0xB0, 0x0D]) + jmp(BUILD[2].get(0xEF4C, 0xEF4C))),
    ((12, 0x967F), 'b5 83 38 e5 dc b5 8c e5 dd', lambda s: jsr(s['wide_gone'])),
    # A walking enemy's turn back 10 pixels past the screen (bank 12): past the wide view.
    ((12, 0x93A1), 'b5 8c e5 dd', lambda s: jsr(s['wide_turn'])),
    # Alex's attacks (alex_attacks_4_3, its bit read by the code): a hit box's place (bank 8).
    ((8, 0x82DC), 'b5 8c ed dd 00 99 0b 00 90 ea d0 e8',
     lambda s: jsr(s['wide_box']) + bytes([0xB0, 0xEF])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the game's gates that
    # hold an object off the screen, a gang member's come-in mark (bank 12) and a boss's wait for
    # its fight (bank 9, $B4AC): the 4:3 band (asleep in a margin, greyed) or the wide view's.
    ((12, 0x9BF0), 'b5 83 38 e5 dc 85 1a b5 8c e5 dd d0 0a a5 1a c9 10 90 04 c9 f0 90 09',
     lambda s: jsr(s['wide_come']) + bytes([0xB0, 0x12]) + jmp(0x9C10)),
    ((9, 0xB4AC), 'b5 83 38 e5 dc 85 1a b5 8c e5 dd d0 eb a5 1a c9 10 90 e5 c9 f0 b0 e1',
     lambda s: jsr(s['wide_come']) + bytes([0xB0, 0xF3]) + jmp(0xB4C3)),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the gang spawner's search of a
    # spawn point off the view (bank 9): its start, a point's distance, its next try.
    ((9, 0xBB99), 'a9 07 85 1b', lambda s: jsr(s['wide_spawn_begin'])),
    ((9, 0xBC16), 'b5 83 38 e5 dc 85 1c b5 8c e5 dd', lambda s: jsr(s['wide_spawn'])),
    ((9, 0xBBCB), 'c6 1b 10 ce', lambda s: jsr(s['wide_spawn_next'])),
]
# The game's code the hack relies on: (place, length): the drain's jump, the sprite build's
# left out and next steps, the build's call after the start, the removal's BEQ, the spawner's
# tests after the distance, its loop's head and the RTS after the next try.
CHECKS = [(0xFC4D, 0x03), (0xEF3D, 0x07), (0xEF4C, 0x04), (0xF293, 0x03), ((12, 0x9688), 0x08),
          ((9, 0xBC21), 0x04), ((9, 0xBB9D), 0x04), ((9, 0xBBCF), 0x01),
          ((12, 0x93A5), 0x04), ((12, 0x9C07), 0x03), ((12, 0x9C10), 0x02),
          ((9, 0xB4A4), 0x01), ((9, 0xB4C3), 0x03), ((8, 0x82D0), 0x03), ((8, 0x82E8), 0x02)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the play NMI's first call (JSR $FDF4): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xF16D, '20 f4 fd', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's scroll for the next picture (JSR $E2A2).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xF2A2, '20 a2 e2', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: a hit's damage (bank 8, LDA $04BF,X / SEC / SBC $07) and a grab's (bank 13,
    # SBC $1A) are none for a player: the game's two decreases of the stamina in play.
    ('invincible', 'Invincible', 'Invincible', [
        ((8, 0x8CF1), 'bd bf 04 38 e5 07', lambda s: jsr(s['wide_hit'])),
        ((13, 0xA8C6), 'bd bf 04 38 e5 1a', lambda s: jsr(s['wide_grab'])),
    ]),
    # Level select: the game's Select test in play (LDA $EE / AND #$20), with Down or Up held.
    ('level_select', 'Level select (hold Down / Up, press Select: next / previous district)',
     'Choix du niveau (Bas / Haut tenu, Select : quartier suivant / précédent)', [
         (0xF7AC, 'a5 ee 29 20', lambda s: jsr(s['wide_level'])),
     ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (MMC3: places in 8 KiB banks, the pack's in 16 KiB ones).

import os
import shutil
import subprocess
import sys
import zlib


PACK_START = 0x2000
PACK_SIZE = 0x1000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed banks ($C000
    and $E000, PRG mode 0)."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED - 1 if place < 0xE000 else FIXED, place)
    return place


def pack_place(place):
    """The pack's place: the 16 KiB bank and an address whose low 14 bits are the offset."""
    bank, address = bank8k(place)
    return bank >> 1, 0x8000 | ((bank & 1) << 13) | (address & 0x1FFF)


def offset_of(place):
    bank, address = bank8k(place)
    return bank * 0x2000 + (address & 0x1FFF)


def new_bytes(value, sym):
    """A hook's new bytes: bytes, a hex string, or a function of the symbols."""
    if callable(value):
        value = value(sym)
    if isinstance(value, str):
        value = bytes.fromhex(value)
    return bytes(value)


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


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + list(BUILD[4])
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name, region, moved, originals, _ = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(originals.get(place, original))
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again at their columns.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
