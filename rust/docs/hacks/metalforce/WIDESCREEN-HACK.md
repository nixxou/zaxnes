# Metal Force (Korea): the widescreen hack

This document describes completely the modification of *Metal Force (Korea)* that Zaxnes ships as a
built-in patch, the advanced mode of its widescreen. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces: with them the ROM can be
rebuilt identically.

The background of the margins is not the hack's work: the emulator's Metal Force margin decoder
reads the level map the game keeps in PRG-RAM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it widens the game on
its own, the simple mode. The hack does the objects: enemies that spawn, sleep, live and show in
the margins, the way the Mega Man 2 hack does them (owner request: the game stays the original's
on the original screen).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Metal Force (Korea) (Unl)*, mapper 156 (Daou Infosys DIS23C01), 256 KiB PRG (16 banks of 16 KiB, bank 15 fixed at `$C000`), 256 KiB CHR-ROM, 8 KiB PRG-RAM (the level map) |
| Source data (iNES header excluded) | CRC-32 `EC6D910E` |
| Target data | CRC-32 `2D0E3B27` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | new code at `$F940` of bank 15 (in the `$FF` fill `$F936`-`$FF7F`), hooks in bank 15 and bank 13 |
| Patch | `metalforce-korea-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header |

---

**Hack pack.** Zaxnes ships this hack as a hack pack,
`rust/crates/zax-nes/patches/metalforce-korea-widescreen.zxpk` (`tools/build.py <rom> --pack
<out.zxpk>`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`,
`WIDESCREEN-EXTENSION.md` 7.1). The pack is format 2, written by Zaxnes' shared builder
(`hackpack.py`): NTSC, mapper 156, each hook a 16 KiB bank and a CPU address with the game's bytes
it replaces, checked and applied by Zaxnes; the ROM keeps its size (nothing written in its free
space). `src/wide.s` is assembled with `-D PACK` for `$2000`, without the reset hook and the NMI's
unlock: the zone fantôme, which Zaxnes shows to instruction fetches only from power-on, the
extension unlocked; its registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5:
`$5000`-`$5FFF` stays the cartridge's), no window. The code reads no data of its own (the game's
data reads at `$2000`-`$3FFF` reach the PPU). The widescreen is in two groups: "core" (Base: the
settings, the sprites in the margins) and "enemies" (Enemies in the margins, needing it: the level
list's spawns and the reserve, the sleeping enemies and their grey, the off-screen test, the
flyers, the shots, the aim), with checks of the game's code the hack relies on: the sound the NMI
hook calls on; an enemy's collisions, its removal, the vertical half of the off-screen test, its
screen place, its distance to a shot and its box, the shots' removals, the enemies' drawing, the
slot search and the list's spawns. The option "Invincible" is a component of its own (`LDA #$02`
in place of `LDA HIT_TIMER` in the five damage routines), applied with or without the advanced
mode; so are the level select (its hook at the sound's start, `$EB40`) and the smooth scrolling
(its hook after the game's frame, `$EAEC`), whose code is in the zone. Both ROMs
of the pool (the dump and the ROM hack Mega Force) take the whole pack and play as without it
over 3000 frames of scripted inputs; against the BPS build, the same options, the pack runs a
frame behind from power-on as before (its NMI counter `$034D` one less). The BPS patch described
here is kept to compare.

## 2. What the game does, and what changes

The whole game runs in the NMI (`$EA78`): PPU updates, sprite DMA, sound (`$EB40`), joypad
(`$C649`), then the game state machine (`$EB0E`, state `$034E`, step `$034F`: 1 title, 4 mission
screen, 5 play). The reset ends in `JMP $FFC3` to itself. A frame whose work does not fit runs into
the next NMI, which is then missed (the NMI is turned back on at the end of the handler): a lag
frame.

Enemies: six slots of 16 bytes at `$03A7 + Y` (`Y = 16 k`): `$03A7` state (0 free), `$03A8` the
level list entry it spawned from (or a type), `$03AB`/`$03AC` world x, `$03AD`/`$03AE` world y. The
level list (6 bytes per entry from `$0469`: `$0469` spawned, `$046B` type, `$046C` 16-pixel column,
`$046D` row), sorted by column, is read as the camera scrolls (bank 13 `$8010`). Camera: `$35:$34`
world x of the screen's left edge, `$3C` its 16-pixel column, `$3D` the 16-pixel row of its bottom
edge. Shots: the player's at `$0373 + Y`, the enemies' at `$056B + Y`.

| Game routine | Original | Hack |
|---|---|---|
| spawn window (`$C010`) | columns `$3C - 2` to `$3C + 18`: an enemy spawns 32 pixels past either edge | columns widened by `K = ceil(M / 16)` on each side (at most 11) |
| spawn from the list (`$C0B8`) | | with "Enemies asleep in the margins", an entry made outside the original window sleeps (`WV_DORMANT`, `WV_DORMID` = its list entry) |
| enemy loop (bank 13 `$820A`, its call of the collisions `$A0EA` at `$822A`) | collisions, then behaviour (`$8245`) | a sleeping enemy whose list column (`$046C`) is outside the original spawn window (`$3C - 2` to `$3C + 18`) skips both, as an enemy that is gone does; inside, it wakes for good, margins included: the frame the original makes it (the list makes an entry only the frame its column reaches the window's edge). With the shots living in the margins, a shot of the player that touches it (the test of `$A9CC`, without its effects) wakes it too |
| enemy off the screen? (bank 13 `$A3BC`) | removed 80 pixels past either edge | awake: `max(80, M + 16)` past either edge (the game has six slots; the enemies to come need them), `16 K + 64` with the enemies awake in the margins (as far as they spawn); asleep: `16 K + 64` (it spawned past the margin) |
| the spawn loops' slot search (bank 13 `$8052`, `$80A0`, `$80EF`, `$8125`, `$8172`, `JSR $C04B`) | a free slot, or none: the entry is not made (and not again until the camera comes back) | with "A slot kept for the game's enemies", an entry made in a margin needs two free slots; else it waits in `WV_PARKED` (8 at most) |
| the list's spawns after the enemy loops (bank 13 `$823F`, `$8204`, `JSR $8010`) | | then each entry waiting is made as soon as it has its slots (one inside the original window, two in a margin), while its column stays in the wide window and its row in the game's rows; out of the wide window it is forgotten (the game makes it again when the camera comes back) |
| enemies drawn (bank 14 `$991D`, called at `$9682`, `$96C0`; an enemy's start `$9943`) | | with "Asleep enemies in grey" a sleeping enemy's sprites get flag bit 0 (`$5101 + 4 n`) |
| an enemy aiming at the player (bank 13 `$A30C`, the routine `$A2CE`) | the larger of `|dx|`, `|dy|` from their low bytes | in 16 bits with a margin (an enemy of the margins 256 pixels or more from the player) |
| flyer (type `$17`, bank 13 `$875A`; set off at `$8775`) | waits unseen at its place in the level (state 1) until the player is within 96 pixels (x only, `$AC15`), then appears there (states 2, 3) and dives at him (state 4, 5 pixels a frame, the way its flags `$03AA` bit 4 say); that place is always near the edge of the screen it comes from | when it is set off, moved the margin further out on its side, no further than 24 pixels inside the edge of the wide view and never towards the player: it appears at the edge of the view and dives the same way, `M / 5` frames longer (owner request, as the Castlevania hack does with the enemies its spawners put at the screen's edges) |
| sprites of a metasprite (`$CA3D`, `$CACA`, `$CB57`, `$CBFA`, the four flips) | a sprite whose screen x high byte `$22` is not 0 is skipped | shown within `[-M, 256 + M)` |
| OAM write (`$CC3C`) | | the sprite's high byte `$22` to `$5100 + OAM offset` |
| damage (`$E76A`, `$E79E`, `$E7D5`, `$E80F`, `$E849`: 2, 3, 4, 4 and 8 points from the health `$031C`) | nothing while the blinking `$032B` runs | nor when the option "Invincible" is on |
| mission screen (state 4, step 2) | shows the mission `$0370` | with the option "Level select", right / left pick the next / previous mission (1 to 7) and start the screen over (step 0) |

The shots keep the original screen with the option "Player's attacks limited to
4:3" on (an owner request; off by default, the common default): the player's are removed at its edges (`$D97D` going right, `$D9A3` going left), the
enemies' as soon as they leave it (bank 13 `$ADE8`); an enemy awake in a margin fires shots that
vanish at once, as off the original screen. With the option off, both live within the wide view
(`[-M, 256 + M)`), the player's hit the enemies of the margins through the game's own test (each
behaviour's `$A99F`, 16-bit) and wake a sleeping one. The game's collisions use world coordinates
and test the distances' high bytes (`$A959`, `$A8EA`, `$A813`, `$A99F`, the facing `$A251`); only
the aim (`$A30C`) compared low bytes, now in 16 bits. A sleeping enemy touches nothing.

Smooth scrolling (component "smooth_scroll"): after the game's frame (`$EAEC`, in place of
`LDA $0313`), in play (state 5), the camera the next picture scrolls by, `$35:$34` plus the shake
`$3A` (the NMI's `$2005` write is `$38 + $3A`, `$38` the camera's low byte), is written to the
camera report (`$57F1`-`$57F2`, status `$57F0` = 1). The player moves in whole pixels (speed
table `$0321`): no fraction.

Margin: `M = min($5002, 248)`. With `M = 0` every routine does exactly what the code it replaces
does: `K = 0`, both removal distances 80, every enemy spawns inside the original window and never
sleeps, the shots keep the screen, the aim compares as the game, no entry waits.

Checks (headless probes, `probes/zz_mf_probe.rs`, a bot holding right, firing and jumping,
invincible): every entry of the level list woken the very frame the original (margin 0) makes it,
at 128 and 248 pixels (missions 1 and 3: 17 and 7 entries; mission 5 the same until the runs
part); sleeping enemies 0 at margin 0, 2-3 at 128 with up to 18 grey sprites; the player's shots
reach x 382 at 128 with the attacks out of 4:3, 255 with them limited; no sprite off the screen
with "Enemies in the margins" off; a flyer set off at x 187 at margin 0 is set off at 315 at 128,
at 187 with the edge spawns off; the camera report the scroll the PPU draws on 894 of 900 frames
(the others a death's black frames); at 248 pixels an entry the original makes (mission 1, entry
54) was lost without the reserve, made with it; with the attacks out of 4:3, sleeping enemies at
x 328 to 386 woken by the player's shots (none with them limited). Portable states (survey, states
at 900, 1800, 3000 frames): no load refused; no difference from 1800 on either way.

CPU time: 64 lines of overclock (`$5006`) pay for the hack's work and the enemies of the margins;
255 with the option "No slowdown". Measured over 1800 frames of play (missions 1, 3 and 6, holding
right and fire, 88-pixel margin): the original misses no NMI while playing, only while it unpacks a
level (about ten frames at each start, the NMI handler running long); with the hack and 32 lines,
mission 3 lagged 6 frames in play, hence 64; with "No slowdown" the level unpacking itself shrinks
to about five frames.

## 3. The extension

Unlocked at reset (`$EBC8`, `JMP $FF80` becomes `JMP wide_reset`, which unlocks then jumps on) and
checked every NMI (`$EAE3`, once the PPU is set and before the game's frame, `JSR $EB40` becomes
`JSR wide_nmi`, which unlocks again if needed, then writes `$5003 = M`, `$5004 = $5005 = 0` (the
nametable columns are hidden: the decoder draws the background), `$5007 = $02` (sprites free of
those extents), `$5006 = 64` (255 with "No slowdown"), reads the options of the frame, works out
`K`, the removal distances and the shots' margin, forgets the waiting entries out of play, runs
the level select (BPS build; the pack's is a component), and jumps to the sound).

Variables (extension RAM): `WV_M $5200`, `WV_K $5201`, `WV_THR $5202` / `WV_THRL $5203` (asleep:
`16 K + 64` and `256 -` that), `WV_AWAKE $5204` / `WV_AWAKEL $5205` (awake: `max(80, M + 16)` and
`256 -` that), `WV_LIML`/`WV_LIMH $5206`/`$5207` and `WV_NEWL`/`WV_NEWH $5208`/`$5209` (a
flyer's or a shot's limit, a flyer's new x), `WV_FREEZE_ON $520A`, `WV_TINT_ON $520B`,
`WV_SHOT_M $520C` (the shots' margin: 0 with the attacks kept to 4:3), `WV_EDGE_ON $520D`,
`WV_TINT $520E` (the flags of the enemy being drawn), `WV_COUNT $520F`, `WV_HOST $5210` (the
background's margin), `WV_RESERVE_ON $5211`, `WV_FREE $5212`, `WV_SAVEY $5213`, `WV_INDEX $5214`
(scratch), `WV_PARKED $5218`-`$521F` (entries waiting for a slot, offset + 1), `WV_DORMANT $5240 +
Y`, `WV_DORMID $52A0 + Y`. A slot reused by anything but the list entry it slept for (`$03A8`
differs) is awake. `M` is the host's margin with "Enemies in the margins" on, 0 off (the
background keeps the host's margin).

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length.

| Address | Replaces | With |
|---|---|---|
| `$EBC8` | `JMP $FF80` | `JMP wide_reset` |
| `$EAE3` | `JSR $EB40` | `JSR wide_nmi` |
| `$C010` | `LDA $3C / CMP #$02` (head of the spawn window) | `JMP wide_spawn_window` |
| `$C0B8` | `LDA #$01 / STA $0469,X` | `JSR wide_spawned / NOP / NOP` |
| bank 13 `$822A` | `JSR $A0EA` | `JSR wide_wake` |
| bank 13 `$A3BC` | `LDA $20 / BEQ $A3D4` | `JMP wide_despawn / NOP` |
| bank 13 `$8775` | `LDX $03A7,Y` (a flyer is set off) | `JSR wide_flyer_appears` |
| `$CA3D`, `$CACA`, `$CB57`, `$CBFA` | `LDA $22 / BNE +12 / LDA ($1D),Y` | `JSR wide_sprite_visible / BEQ` (the same target) `/ NOP` |
| `$CC3C` | `LDA $0300` | `JSR wide_sprite_high` (the high byte, and the flags at `+1` going forward, `-2` going backward) |
| bank 14 `$9682`, `$96C0` | `JSR $991D` | `JSR wide_draw_enemies` |
| bank 14 `$9943` | `LDX $03A8,Y` | `JSR wide_draw_slot` |
| `$D97D` | the test "x >= camera + 256" (21 bytes, to `JMP $D9B5`) | `JMP wide_shot_right` / NOP |
| `$D9A3` | the test "x negative or x <= camera" (18 bytes) | `JMP wide_shot_left` / NOP |
| bank 13 `$ADE8` | `LDA $20 / BEQ $ADEF` | `JMP wide_eshot / NOP` |
| bank 13 `$A30C` | `LDA $1F / CMP $23 / BCC $A36A` | `JSR wide_aim / BCC $A36A / NOP` |
| bank 13 `$8052`, `$80A0`, `$80EF`, `$8125`, `$8172` | `JSR $C04B` | `JSR wide_free_slot` |
| bank 13 `$823F`, `$8204` | `JSR $8010` | `JSR wide_spawns` |
| `$EAEC` | `LDA $0313` | `JSR wide_smooth` (component "smooth_scroll") |
| `$E76F`, `$E7A3`, `$E7DA`, `$E814`, `$E84E` | `LDA $032B` | `JSR wide_hurt` |

`$A3EE` (bank 13) is the game's own removal of an enemy (it also lets its list entry spawn again);
`$A3D4` the vertical half of its off-screen test.

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` (0-7) and `$501D` (8-15) every frame, the hack reads them
there (`WIDE_OPTIONS`, `WIDE_OPTIONS2`). They follow the common defaults of every pack.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `level_select` | Level select (left / right on the mission screen) / Sélecteur de niveau (gauche / droite sur l'écran de mission) | off | a testing aid: on the mission screen, right / left pick the mission |
| 1 | `invincible` | Invincible | off | a testing aid: no damage (`wide_hurt`); falling into a pit still kills |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the camera reported after the game's frame (a component) |
| 4 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off: the objects keep the game's window (`M = 0` for them), the background still wide |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | an enemy made in a margin sleeps until the original makes it; off, it lives there at once |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the sleeping enemies' sprites in grey (flag bit 0) |
| 7 | `player_attacks_4_3` | Player's attacks limited to 4:3 / Attaques du joueur limitées au 4:3 | off | off: the shots live within the wide view and hit the enemies there |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the flyers set off at the wide view's edge; off, where the game puts them |
| 9 | `margin_reserve` | A slot kept for the game's enemies / Une case gardée pour les ennemis du jeu | on | a spawn in a margin needs two free slots, else waits |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `CATALOGUE`); the ROM does
not depend on them being set.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Metal Force [Korea][Unl][!].nes" build/metalforcewide.bps
```

assembles `src/wide.s` for `$F940`-`$FF7F` (`-g`, labels from `ld65 -Ln`), checks the code space is
still `$FF`, writes the code and the hooks, `build/metalforcewide.nes` and the BPS patch
(`tools/make_bps.py`, SourceRead / TargetRead only). `WIDE_SKIP=<hex addresses>` leaves hooks out,
for testing.

## 7. Limits

* No sprite in the vertical margins: the extension carries a high byte for x only.
* The game has six enemy slots; enemies alive in the margins hold them a little longer than the
  original (until `M + 16` past the edge, `16 K + 64` with the enemies awake in the margins),
  which can delay an enemy of the list behind them. The reserve keeps a slot for the original
  screen's entries and makes the margins' entries that found none later; an entry waiting while
  eight others already wait is lost, as the game loses one with its six slots taken. No extra
  slots: an enemy's state spans the game's 16-byte slot and the list (`$0469`).
* No "slotless" sleeping enemies (`margin_freeze_slotless`): a sleeping enemy is the game's own
  object in a slot, drawn by the game's drawing loop.
* What comes in from above or below: the vertical spawn rows are the game's (the margins are
  across only), so it comes at the original moment.
* The sprites of the margins share the console's 64 sprites with the screen's: more flicker when
  many enemies show.
* Only the flyers (type `$17`) are moved to the edge of the wide view; other enemies that appear
  near the player (if any) appear where the game puts them.
* The overclock makes the level unpacking shorter (the NMIs it would miss come on time), so a
  replay of the original's inputs frame for frame drifts from the original after a level start;
  without overclock the patched game at margin 0 matches the original (the stack and the frame
  counters `$0348`/`$034D` aside).

---

## Appendices

### A. `src/wide.s`

```asm
; Metal Force (Korea) widescreen hack: the code the patched fixed bank calls.
;
; Assembled for $F940 of the fixed bank (PRG bank 15), in the unused $FF fill from $F936 to $FF7F.
; In a Zaxnes hack pack (-D PACK) it is assembled for $2000 instead: the zone fantôme, which Zaxnes
; shows to instruction fetches only from power-on, the extension unlocked (no reset hook then, and
; no unlock in the NMI); the game's data reads there still reach the PPU, so the code reads no data
; of its own. Its registers and RAM are at $3000-$3FFF, which the zone holds for its own
; instructions (widescreen MMC5: $5000-$5FFF stays the cartridge's).
; Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md); the background of
; the margins comes from the emulator's Metal Force margin decoder, the hack does the objects, the
; way the Mega Man 2 hack does them:
;
;  * enemies of the level list spawn when they come within the margin of the original spawn
;    window (two 16-pixel columns past each edge of the screen), and live until they leave the
;    margin (option margin_enemies; off, the game's own window);
;  * with the option margin_freeze (on by default), an enemy that spawns past the original window
;    shows but sleeps (no behaviour, no collision) until its column of the level list comes within
;    that window, the moment the original makes it; awake, it stays awake; drawn in grey with
;    margin_freeze_tint; off, it lives in the margin at once;
;  * every sprite of an object gets the high byte of its 16-bit x, so it shows in the margins;
;  * shots, the player's and the enemies', keep the limits of the original screen, unless the
;    option player_attacks_4_3 is off: then they live within the wide view, the player's hit the
;    enemies there and wake a sleeping one;
;  * the flyers are set off at the wide view's edge (margin_edge_spawns);
;  * the camera is reported to Zaxnes after the game's frame (the component smooth_scroll).
;
; With a margin of 0 every routine does exactly what the code it replaces does.

.ifdef PACK
EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
.else
EXT             = $5000
.endif
WIDE_SIG        = EXT + $000    ; W: unlock "WIDE"; R: $57 once unlocked
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1, sprites free of the background extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS2   = EXT + $01D    ; R: their bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
                                ; (bit 0: drawn in grey, asleep)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high; the
                                ; status last)

OPT_LEVEL_SELECT = $01          ; a testing aid: left / right on the mission screen pick the mission
OPT_INVINCIBLE  = $02           ; a testing aid: the player takes no damage
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_SMOOTH      = $08           ; the camera reported to Zaxnes (component smooth_scroll)
OPT_ENEMIES     = $10           ; enemies spawn, live and show in the margins
OPT_FREEZE      = $20           ; an enemy spawned in a margin sleeps until the original window
OPT_TINT        = $40           ; the sleeping enemies drawn in grey
OPT_ATTACKS_4_3 = $80           ; the shots kept to the original screen
OPT2_EDGE       = $01           ; (bit 8) the flyers set off at the wide view's edge
OPT2_RESERVE    = $02           ; (bit 9) a margin's spawn leaves a slot free, waits when it cannot
PARKED_ENTRIES  = 8

MAX_MARGIN      = 248           ; the widest margin the extension's 8-bit registers carry
MAX_COLUMNS     = 11            ; spawn columns added on each side at most (16 x 11 + 64 < 256)
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255
WAKE_LEFT       = $100 - 48     ; an enemy wakes up within [-48, 304) of the screen: the original
WAKE_RIGHT      = 48            ; spawn window, whatever the camera's fine x
MISSIONS        = 7

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame
WV_K            = EXT + $201    ; spawn columns added on each side: ceil(M / 16), at most 11
WV_THR          = EXT + $202    ; sleeping enemies are removed this far past the screen's right
WV_THRL         = EXT + $203    ; edge, and at 256 - this past its left edge (x high byte $FF)
WV_AWAKE        = EXT + $204    ; the same for the enemies awake: max(80, M + 16)...
WV_AWAKEL       = EXT + $205    ; ... and 256 - that
WV_LIML         = EXT + $206    ; scratch: a limit and a candidate world x, 16-bit
WV_LIMH         = EXT + $207
WV_NEWL         = EXT + $208
WV_NEWH         = EXT + $209
WV_FREEZE_ON    = EXT + $20A    ; non-zero: enemies spawned in a margin sleep (option)
WV_TINT_ON      = EXT + $20B    ; non-zero: the sleeping enemies drawn in grey (option)
WV_SHOT_M       = EXT + $20C    ; the margin the shots live in: 0 with the attacks kept to 4:3
WV_EDGE_ON      = EXT + $20D    ; non-zero: flyers set off at the wide view's edge (option)
WV_TINT         = EXT + $20E    ; the flags of the sprites of the object being drawn
WV_COUNT        = EXT + $20F    ; scratch: shots left to test
WV_HOST         = EXT + $210    ; the margin of the background, which the objects' may not use
WV_RESERVE_ON   = EXT + $211    ; non-zero: margin_reserve (and the enemies in the margins)
WV_FREE         = EXT + $212    ; scratch: free slots counted
WV_SAVEY        = EXT + $213    ; scratch: Y kept
WV_INDEX        = EXT + $214    ; scratch: the parked entry at hand
WV_PARKED       = EXT + $218    ; + 0-7: list entries (offset + 1, 0 none) waiting for a slot
WV_DORMANT      = EXT + $240    ; + enemy slot offset ($00-$50): non-zero while asleep
WV_DORMID       = EXT + $2A0    ; + slot: the list entry ($03A8) it slept for

; Game RAM (original meanings).
CAM_COLUMN      = $3C           ; camera, 16-pixel column of the screen's left edge
CAM_ROW         = $3D           ; camera, 16-pixel row of the screen's bottom edge
SCREEN_XL       = $1F           ; object at hand: screen x ($AB92), signed 16-bit
SCREEN_XH       = $20
SPRITE_XL       = $21           ; sprite at hand: screen x, signed 16-bit
SPRITE_XH       = $22
SPRITE_DATA     = $1D           ; the metasprite being drawn
OBJ_LIST        = $03A8         ; + slot: the level list entry it spawned from (or its type)
OBJ_FLAGS       = $03AA         ; + slot: bit 4, it faces (and moves) left
OBJ_XL          = $03AB         ; + slot: world x
OBJ_XH          = $03AC
OBJ_STATE       = $03A7
CAM_XL          = $34           ; camera: world x of the screen's left edge
CAM_XH          = $35
CAM_SHAKE       = $3A           ; added to the camera's x for the scroll (a shaking screen)
SHOT_STATE      = $0373         ; + 16 k (k = 0-2): a shot of the player, 0 none, bit 7 caught
SHOT_COUNT      = $03A3         ; its shots
ENEMY_TYPE      = $046B         ; + list entry: its type
LIST_COLUMN     = $046C         ; + list entry: its 16-pixel column
LIST_ROW        = $046D
SHOT_WIDTH      = $0329         ; the player's shot's half box, added to the enemy's
SHOT_HEIGHT     = $032A
ENEMY_BOX       = $B6EE         ; bank 13: + 2 type, the enemy's half width, then height
FLYER_INSET     = 24            ; a flyer appears this far inside the edge of the wide view
LIST_SPAWNED    = $0469         ; + list entry: spawned
HIT_TIMER       = $032B         ; the player's blinking after a hit
GAME_STATE      = $034E
GAME_STEP       = $034F
MISSION         = $0370
AREA            = $0372
PRESSED         = $84           ; buttons pressed this frame: A B Select Start Up Down Left Right
OAM_DIRECTION   = $0300

ORIGINAL_RESET  = $FF80
SOUND           = $EB40
SOUND_BANK      = $C010         ; the sound routine's bank select (LDA #$0B / STA, its start)
ENEMY_HIT       = $A0EA         ; bank 13: an enemy's collisions, carry set when it is gone
ENEMY_REMOVE    = $A3EE         ; bank 13: removes the enemy at slot Y, SEC / RTS
ENEMY_VERTICAL  = $A3D4         ; bank 13: the vertical half of the off-screen test
SCREEN_X_OF     = $AB92         ; bank 13: $20:$1F (and $24:$23) of the enemy at slot Y
SHOT_DISTANCE   = $AC42         ; bank 13: |dx| $20:$1F, |dy| $24:$23 of enemy Y and shot X
SHOT_GONE       = $D9B5         ; the player's shot Y removed, SEC / RTS
ESHOT_IN        = $ADEF         ; bank 13: an enemy's shot within the screen across (then down)
ESHOT_GONE      = $ADF8         ; bank 13: an enemy's shot removed
DRAW_ENEMIES    = $991D         ; bank 14: draws the enemies
FREE_SLOT       = $C04B         ; C clear and Y a free enemy slot (from Y on), C set when none
SPAWN           = $C0B8         ; makes list entry X in slot Y
SPAWN_LIST      = $8010         ; bank 13: the level list's spawns as the camera moved
ENEMY_COUNT     = $0467         ; enemies of the list in slots
GAME_FRAME_END  = $0313         ; what the NMI reads after the game's frame
PLAYING         = $05           ; GAME_STATE in play

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $F940

; ---------------------------------------------------------------------------- ;
; Reset ($EBC8, in place of JMP $FF80).
wide_reset:
    JSR      wide_unlock
    JMP      ORIGINAL_RESET

wide_unlock:
    LDA      #$57
    STA      WIDE_SIG
    LDA      #$49
    STA      WIDE_SIG
    LDA      #$44
    STA      WIDE_SIG
    LDA      #$45
    STA      WIDE_SIG
    LDA      #$00
    STA      WV_M
    STA      WV_K
    STA      WV_SHOT_M
    STA      WV_TINT
    LDX      #$5F
@clear:
    STA      WV_DORMANT,x
    DEX
    BPL      @clear
    RTS
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($EAE3, in place of JSR $EB40, once the PPU is set for the frame and before the game's
; frame): the extension's settings for the next frame (unlocked again first if a state made
; without the hack left it locked).
wide_nmi:
.ifndef PACK
    LDA      WIDE_SIG
    CMP      #$57
    BEQ      @set
    JSR      wide_unlock
@set:
.endif
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    STA      WIDE_REQ
    STA      WV_HOST
    LDA      WIDE_OPTIONS               ; the enemies' margin: 0 with margin_enemies off
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_HOST
@objects:
    STA      WV_M
    LDA      WIDE_OPTIONS               ; the options of the frame
    AND      #OPT_FREEZE
    STA      WV_FREEZE_ON
    AND      #OPT_FREEZE                ; (Z kept) grey only asleep
    BEQ      @tint
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
@tint:
    STA      WV_TINT_ON
    LDA      WIDE_OPTIONS2
    AND      #OPT2_EDGE
    STA      WV_EDGE_ON
    LDA      WV_M                       ; the reserve: with the enemies in the margins only
    BEQ      @reserve
    LDA      WIDE_OPTIONS2
    AND      #OPT2_RESERVE
@reserve:
    STA      WV_RESERVE_ON
    LDA      GAME_STATE                 ; out of play no entry waits
    CMP      #PLAYING
    BEQ      @playing
    LDX      #PARKED_ENTRIES - 1
    LDA      #$00
@unpark:
    STA      WV_PARKED,x
    DEX
    BPL      @unpark
@playing:
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS               ; the shots' margin: 0 with the attacks kept to 4:3
    AND      #OPT_ATTACKS_4_3
    BEQ      @wide_shots
    LDA      #$00
    BEQ      @shots
@wide_shots:
    LDA      WV_M
@shots:
    STA      WV_SHOT_M
    LDA      WV_M
    LSR                                 ; K = ceil(M / 16), at most MAX_COLUMNS
    LSR
    LSR
    LSR
    TAX
    LDA      WV_M
    AND      #$0F
    BEQ      @whole
    INX
@whole:
    CPX      #MAX_COLUMNS + 1
    BCC      @columns
    LDX      #MAX_COLUMNS
@columns:
    STX      WV_K
    TXA                                 ; enemies live within 16 K + 64 of the screen, at
    ASL                                 ; least 80 as in the original
    ASL
    ASL
    ASL
    CLC
    ADC      #64
    CMP      #80
    BCS      @threshold
    LDA      #80
@threshold:
    STA      WV_THR
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_THRL
    LDA      WV_M                       ; awake: just past the margin seen, at least 80
    CLC
    ADC      #16
    BCC      @awake_max
    LDA      #$FF
@awake_max:
    CMP      #80
    BCS      @awake
    LDA      #80
@awake:
    LDX      WV_FREEZE_ON               ; awake in a margin at once: kept as far as it spawns
    BNE      @awake_set
    LDA      WV_THR
@awake_set:
    STA      WV_AWAKE
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_AWAKEL
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$02                       ; sprites free of the extents
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @overclock
@normal:
    LDA      #OVERCLOCK_LINES
@overclock:
    STA      WIDE_OVERCLOCK
.ifndef PACK
    JSR      wide_level_select
.endif
    JMP      SOUND

; ---------------------------------------------------------------------------- ;
; Spawn window ($C010, the whole routine): $00/$01 the first and last 16-pixel columns, $02/$03
; the first and last rows the level list spawns in. The columns widen by K on each side.
wide_spawn_window:
    LDA      CAM_COLUMN
    CMP      #$02
    BCC      @left
    SBC      #$02
@left:
    SEC
    SBC      WV_K
    BCS      @first
    LDA      #$00
@first:
    STA      $00
    LDA      CAM_COLUMN
    CLC
    ADC      #$12
    CLC
    ADC      WV_K
    BCC      @last
    LDA      #$FF
@last:
    STA      $01
    LDA      CAM_ROW
    CMP      #$01
    BCC      @top
    SBC      #$01
@top:
    STA      $02
    LDA      CAM_ROW
    CLC
    ADC      #$11
    STA      $03
    RTS

; ---------------------------------------------------------------------------- ;
; Dormant enemies.

; Spawn from the level list ($C0B8, in place of LDA #$01 / STA $0469,X; X the list entry, Y the
; enemy slot): with margin_freeze, an enemy spawned past the original window sleeps until
; wide_wake finds its column within that window.
wide_spawned:
    LDA      #$01
    STA      LIST_SPAWNED,x
    TXA
    STA      WV_DORMID,y
    LDA      #$00
    STA      WV_DORMANT,y
    LDA      WV_FREEZE_ON
    BEQ      @rts
    JSR      wide_in_window
    BCS      @rts
    LDA      #$01
    STA      WV_DORMANT,y
@rts:
    RTS

; The enemy loop (bank 13, $822A, in place of JSR $A0EA; Y its slot): a sleeping enemy whose
; column of the level list is outside the original spawn window skips its collisions and its
; behaviour (carry set, as for an enemy that is gone); inside, it wakes up for good, margins
; included, the moment the original would make it. A shot of the player that touches it (the
; shots living in the margins) wakes it too. A slot reused by anything else than the entry it
; slept for is awake; with margin_freeze off every enemy is.
wide_wake:
    JSR      wide_asleep
    BCC      @wake
    LDX      OBJ_LIST,y
    JSR      wide_in_window
    BCS      @wake
    LDA      WV_SHOT_M
    BEQ      @sleep
    JSR      wide_shot_touches
    BCC      @sleep
    JSR      SCREEN_X_OF                ; the enemy's screen place again for the game's code
@wake:
    LDA      #$00
    STA      WV_DORMANT,y
    JMP      ENEMY_HIT
@sleep:
    SEC
    RTS

; Carry set when the column ($046C) of list entry X is within the original spawn window, $3C - 2
; (0 at least) to $3C + 18 (8-bit, as $C010 has them).
wide_in_window:
    LDA      CAM_COLUMN
    SEC
    SBC      #$02
    BCS      @first
    LDA      #$00
@first:
    CMP      LIST_COLUMN,x
    BEQ      @last
    BCS      @outside                   ; first > column
@last:
    LDA      CAM_COLUMN
    CLC
    ADC      #$12
    CMP      LIST_COLUMN,x              ; last >= column: C set
    RTS
@outside:
    CLC
    RTS

; Carry set when a shot of the player touches the enemy at slot Y, by the test of the game's own
; ($A9CC, without its effects): |dx| and |dy| (16-bit) within the enemy's box plus the shot's.
wide_shot_touches:
    LDA      SHOT_COUNT
    BEQ      @none
    LDX      #$00
@shot:
    LDA      SHOT_STATE,x
    BEQ      @next
    BMI      @next
    JSR      SHOT_DISTANCE              ; X kept
    LDA      SCREEN_XH
    ORA      $24
    BNE      @next
    STX      WV_COUNT
    LDX      OBJ_LIST,y
    LDA      ENEMY_TYPE,x
    ASL
    TAX
    LDA      ENEMY_BOX,x
    CLC
    ADC      SHOT_WIDTH
    CMP      SCREEN_XL
    BCC      @far
    LDA      ENEMY_BOX + 1,x
    CLC
    ADC      SHOT_HEIGHT
    CMP      $23
    BCC      @far
    SEC
    RTS
@far:
    LDX      WV_COUNT
@next:
    TXA
    CLC
    ADC      #$10
    TAX
    CPX      #$30
    BCC      @shot
@none:
    CLC
    RTS

; Enemy off the screen? (bank 13, $A3BC, in place of LDA $20 / BEQ $A3D4; Y its slot): the
; horizontal half. An enemy awake is removed just past the margin seen (80 past either edge in
; the original, the game's six slots kept for the enemies to come); a sleeping one, spawned past
; it, at WV_THR.
wide_despawn:
    LDA      SCREEN_XH
    BEQ      @vertical
    JSR      wide_asleep
    BCS      @sleeping
    LDA      SCREEN_XH
    BMI      @left_awake
    LDA      SCREEN_XL
    CMP      WV_AWAKE
    BCC      @vertical
    JMP      ENEMY_REMOVE
@left_awake:
    LDA      SCREEN_XL
    CMP      WV_AWAKEL
    BCS      @vertical
    JMP      ENEMY_REMOVE
@sleeping:
    LDA      SCREEN_XH
    BMI      @left
    LDA      SCREEN_XL
    CMP      WV_THR
    BCC      @vertical
    JMP      ENEMY_REMOVE
@left:
    LDA      SCREEN_XL
    CMP      WV_THRL
    BCS      @vertical
    JMP      ENEMY_REMOVE
@vertical:
    JMP      ENEMY_VERTICAL

; Carry set when the enemy at slot Y sleeps (A changes).
wide_asleep:
    LDA      WV_FREEZE_ON
    BEQ      @no
    LDA      WV_DORMANT,y
    BEQ      @no
    LDA      WV_DORMID,y
    CMP      OBJ_LIST,y
    BNE      @no
    SEC
    RTS
@no:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (option margin_reserve). The game has six enemy slots, and makes an entry of the
; level list only in the frame its column reaches the window's edge: with no slot then, never
; (until the camera comes back). Made in a margin, the sleeping enemies would take the slots of
; those the original screen needs. So an entry made in a margin needs two free slots; with one or
; none it waits in WV_PARKED, and is made as soon as it has them (one inside the original window)
; while its column stays in the wide window, its row in the game's. Out of the wide window it is
; forgotten: the game makes it again when the camera comes back, as its own.

; The spawn loops' slot search (bank 13, $8052, $80A0, $80EF, $8125, $8172, in place of
; JSR $C04B; X the list entry, Y where the search starts).
wide_free_slot:
    LDA      WV_RESERVE_ON
    BEQ      @game
    JSR      wide_in_window
    BCS      @game
    JSR      wide_free_count
    CMP      #$02
    BCS      @game
    STX      WV_INDEX                   ; parked (offset + 1), once
    INX
    TXA
    STA      WV_FREE
    LDX      #PARKED_ENTRIES - 1
@seen:
    CMP      WV_PARKED,x
    BEQ      @done
    DEX
    BPL      @seen
    LDX      #PARKED_ENTRIES - 1
@place:
    LDA      WV_PARKED,x
    BEQ      @park
    DEX
    BPL      @place
    BMI      @done                      ; no place: lost, as the game would
@park:
    LDA      WV_FREE
    STA      WV_PARKED,x
@done:
    LDX      WV_INDEX
    SEC                                 ; no slot this time
    RTS
@game:
    JMP      FREE_SLOT

; The level list's spawns after the enemy loop (bank 13, $823F and $8204, in place of
; JSR $8010): then the parked entries that can be made.
wide_spawns:
    JSR      SPAWN_LIST
    LDA      WV_RESERVE_ON
    BEQ      @rts
    LDX      #PARKED_ENTRIES - 1
@entry:
    STX      WV_INDEX
    LDA      WV_PARKED,x
    BEQ      @next
    TAX
    DEX                                 ; the list entry
    LDA      LIST_SPAWNED,x
    BNE      @forget                    ; made (or killed) since
    JSR      wide_in_wide_window
    BCC      @forget
    JSR      wide_in_rows
    BCC      @next                      ; waits
    JSR      wide_in_window
    LDA      #$00
    ROL                                 ; 1 inside the original window
    EOR      #$01
    CLC
    ADC      #$01                       ; slots needed: 1 inside, 2 in a margin
    STA      WV_SAVEY
    JSR      wide_free_count
    CMP      WV_SAVEY
    BCC      @next
    LDA      ENEMY_COUNT                ; the game's own test of FREE_SLOT
    CMP      #$06
    BCS      @next
    LDY      #$00
    JSR      FREE_SLOT
    BCS      @next
    JSR      SPAWN
    INC      ENEMY_COUNT
@forget:
    LDX      WV_INDEX
    LDA      #$00
    STA      WV_PARKED,x
@next:
    LDX      WV_INDEX
    DEX
    BPL      @entry
@rts:
    RTS

; Carry set when the column of list entry X is within the wide spawn window (wide_spawn_window's
; columns, worked out the same way).
wide_in_wide_window:
    LDA      CAM_COLUMN
    CMP      #$02
    BCC      @left
    SBC      #$02
@left:
    SEC
    SBC      WV_K
    BCS      @first
    LDA      #$00
@first:
    CMP      LIST_COLUMN,x
    BEQ      @last
    BCS      @outside
@last:
    LDA      CAM_COLUMN
    CLC
    ADC      #$12
    CLC
    ADC      WV_K
    BCC      @compare
    LDA      #$FF
@compare:
    CMP      LIST_COLUMN,x
    RTS
@outside:
    CLC
    RTS

; Carry set when the row of list entry X is within the game's spawn rows ($3D - 1 to $3D + 17).
wide_in_rows:
    LDA      CAM_ROW
    CMP      #$01
    BCC      @top
    SBC      #$01
@top:
    CMP      LIST_ROW,x
    BEQ      @bottom
    BCS      @outside
@bottom:
    LDA      CAM_ROW
    CLC
    ADC      #$11
    CMP      LIST_ROW,x
    RTS
@outside:
    CLC
    RTS

; A = the free enemy slots (X, Y kept).
wide_free_count:
    STY      WV_SAVEY
    LDA      #$00
    STA      WV_FREE
    TAY
@slot:
    LDA      OBJ_STATE,y
    BNE      @busy
    INC      WV_FREE
@busy:
    TYA
    CLC
    ADC      #$10
    TAY
    CPY      #$60
    BCC      @slot
    LDY      WV_SAVEY
    LDA      WV_FREE
    RTS

; ---------------------------------------------------------------------------- ;
; Flyers (type $17, bank 13 $875A): one waits unseen at its place in the level until the player
; comes within 96 pixels, then appears there and dives at him. In the original that place is
; always near the edge of the screen it comes from; in a wide view it would appear well inside.
; So when it is set off (bank 13 $8775, in place of LDX $03A7,Y; Y its slot), it is moved the
; margin further out on its side, no further than FLYER_INSET inside the edge of the wide view and
; never towards the player: it appears at the edge of the view, as in the original, and dives the
; same way, a little longer (option margin_edge_spawns). Nothing moves with a margin of 0.
wide_flyer_appears:
    LDA      WV_EDGE_ON
    BEQ      @off
    LDA      WV_M
    BNE      @margin
@off:
    JMP      @done
@margin:
    LDA      OBJ_FLAGS,y
    AND      #$10
    BEQ      @rightward
    CLC                                 ; it flies left: x + M, at most camera + 256 + M - inset
    LDA      CAM_XL
    ADC      WV_M
    STA      WV_LIML
    LDA      CAM_XH
    ADC      #$01
    STA      WV_LIMH
    SEC
    LDA      WV_LIML
    SBC      #FLYER_INSET
    STA      WV_LIML
    LDA      WV_LIMH
    SBC      #$00
    STA      WV_LIMH
    CLC
    LDA      OBJ_XL,y
    ADC      WV_M
    STA      WV_NEWL
    LDA      OBJ_XH,y
    ADC      #$00
    STA      WV_NEWH
    LDA      WV_NEWL                    ; past the limit: the limit
    CMP      WV_LIML
    LDA      WV_NEWH
    SBC      WV_LIMH
    BCC      @further
    LDA      WV_LIML
    STA      WV_NEWL
    LDA      WV_LIMH
    STA      WV_NEWH
@further:
    LDA      OBJ_XL,y                   ; only further out: x < new
    CMP      WV_NEWL
    LDA      OBJ_XH,y
    SBC      WV_NEWH
    BCC      @move
    JMP      @done
@rightward:
    SEC                                 ; it flies right: x - M, at least camera - M + inset
    LDA      CAM_XL
    SBC      WV_M
    STA      WV_LIML
    LDA      CAM_XH
    SBC      #$00
    STA      WV_LIMH
    BCS      @limit_in
    LDA      #$00                       ; before the level: its start
    STA      WV_LIML
    STA      WV_LIMH
@limit_in:
    CLC
    LDA      WV_LIML
    ADC      #FLYER_INSET
    STA      WV_LIML
    LDA      WV_LIMH
    ADC      #$00
    STA      WV_LIMH
    SEC
    LDA      OBJ_XL,y
    SBC      WV_M
    STA      WV_NEWL
    LDA      OBJ_XH,y
    SBC      #$00
    STA      WV_NEWH
    BCC      @at_limit                  ; before the level
    LDA      WV_NEWL                    ; before the limit: the limit
    CMP      WV_LIML
    LDA      WV_NEWH
    SBC      WV_LIMH
    BCS      @nearer
@at_limit:
    LDA      WV_LIML
    STA      WV_NEWL
    LDA      WV_LIMH
    STA      WV_NEWH
@nearer:
    LDA      WV_NEWL                    ; only further out: new < x
    CMP      OBJ_XL,y
    LDA      WV_NEWH
    SBC      OBJ_XH,y
    BCS      @done
@move:
    LDA      WV_NEWL
    STA      OBJ_XL,y
    LDA      WV_NEWH
    STA      OBJ_XH,y
@done:
    LDX      OBJ_STATE,y
    RTS

; ---------------------------------------------------------------------------- ;
; Sprites.

; One sprite of a metasprite ($CA3D, $CACA, $CB57, $CBFA, in place of LDA $22 / BNE skip /
; LDA ($1D),Y): Z set when it is not drawn (outside [-M, 256 + M), or tile 0), otherwise A the
; tile.
wide_sprite_visible:
    LDA      SPRITE_XH
    BEQ      @shown
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @hidden
    LDA      SPRITE_XL
    CMP      WV_M
    BCC      @shown
@hidden:
    LDA      #$00
    RTS
@left:
    LDA      SPRITE_XL
    CLC
    ADC      WV_M
    BCC      @hidden
@shown:
    LDA      (SPRITE_DATA),y
    RTS

; OAM write ($CC3C, in place of LDA $0300; X the sprite's offset, forward (its first byte) or
; backward (its last byte)): the sprite's high byte and flags for the extension.
wide_sprite_high:
    LDA      SPRITE_XH
    STA      WIDE_SPRHI,x
    LDA      OAM_DIRECTION
    BNE      @backward
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,x
    LDA      OAM_DIRECTION
    RTS
@backward:
    LDA      WV_TINT
    STA      WIDE_SPRHI - 2,x
    LDA      OAM_DIRECTION
    RTS

; The enemies' drawing (bank 14, $9682 and $96C0, in place of JSR $991D): their sprites' flags
; worked out per enemy (wide_draw_slot), none for what is drawn after.
wide_draw_enemies:
    JSR      DRAW_ENEMIES
    LDA      #$00
    STA      WV_TINT
    RTS

; One enemy drawn (bank 14, $9943, in place of LDX $03A8,Y; Y its slot): grey while it sleeps,
; with margin_freeze_tint.
wide_draw_slot:
    LDA      #$00
    LDX      WV_TINT_ON
    BEQ      @flags
    JSR      wide_asleep
    LDA      #$00
    ROL                                 ; 1 asleep
@flags:
    STA      WV_TINT
    LDX      OBJ_LIST,y
    RTS

; ---------------------------------------------------------------------------- ;
; Shots. With the player's attacks kept to 4:3 (WV_SHOT_M 0) every test is the game's.

; The player's shot going right ($D97D, in place of the test "x >= camera + 256", A its x high
; byte): removed at camera + 256 + WV_SHOT_M.
wide_shot_right:
    CLC
    LDA      CAM_XL
    ADC      WV_SHOT_M
    STA      WV_LIML
    LDA      CAM_XH
    ADC      #$01
    STA      WV_LIMH
    LDA      $0375,y
    CMP      WV_LIML
    LDA      $0376,y
    SBC      WV_LIMH
    BCC      @keep
    JMP      SHOT_GONE
@keep:
    RTS                                 ; C clear, as the game's

; The player's shot going left ($D9A3, in place of "x negative or x <= camera"): removed at or
; before camera - WV_SHOT_M (x negative still removed).
wide_shot_left:
    LDA      $0376,y
    BMI      @gone
    SEC
    LDA      CAM_XL
    SBC      WV_SHOT_M
    STA      WV_LIML
    LDA      CAM_XH
    SBC      #$00
    BCC      @keep                      ; the limit before the level: any x kept
    STA      WV_LIMH
    LDA      WV_LIML                    ; kept while limit < x
    CMP      $0375,y
    LDA      WV_LIMH
    SBC      $0376,y
    BCC      @keep
@gone:
    JMP      SHOT_GONE
@keep:
    CLC
    RTS

; An enemy's shot off the screen? (bank 13, $ADE8, in place of LDA $20 / BEQ $ADEF; $20:$1F its
; screen x): within [-WV_SHOT_M, 256 + WV_SHOT_M) it goes on to the vertical test.
wide_eshot:
    LDA      SCREEN_XH
    BEQ      @in
    CMP      #$01
    BNE      @left
    LDA      SCREEN_XL
    CMP      WV_SHOT_M
    BCC      @in
    BCS      @out
@left:
    CMP      #$FF
    BNE      @out
    LDA      SCREEN_XL
    CLC
    ADC      WV_SHOT_M
    BCS      @in
@out:
    JMP      ESHOT_GONE
@in:
    JMP      ESHOT_IN

; An enemy aiming at the player (bank 13, $A30C, in place of LDA $1F / CMP $23, before BCC: the
; distances' larger one, |dx| or |dy|): in 16 bits, the margins' |dx| reaching 256; the game's
; 8-bit compare with a margin of 0.
wide_aim:
    LDA      WV_M
    BEQ      @original
    LDA      SCREEN_XL
    CMP      $23
    LDA      SCREEN_XH
    SBC      $24
    RTS
@original:
    LDA      SCREEN_XL
    CMP      $23
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): after the game's frame ($EAEC, in place of LDA $0313), in play, the camera the
; next picture scrolls by ($35:$34 plus the shake $3A, the NMI's $2005 write) is reported to
; Zaxnes. The player moves whole pixels: no fraction.
wide_smooth:
    LDA      WIDE_OPTIONS
    AND      #OPT_SMOOTH
    BEQ      @done
    LDA      GAME_STATE
    CMP      #PLAYING
    BNE      @done
    LDA      CAM_XL
    CLC
    ADC      CAM_SHAKE
    STA      REPORT + 1
    LDA      CAM_XH
    ADC      #$00
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
@done:
    LDA      GAME_FRAME_END
    RTS

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1): the five damage routines ($E76F, $E7A3, $E7DA, $E814, $E84E, in
; place of LDA $032B, the blinking that makes a hit do nothing): never hurt.
wide_hurt:
    LDA      WIDE_OPTIONS
    AND      #OPT_INVINCIBLE
    BNE      @rts
    LDA      HIT_TIMER
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (option bit 0): on the mission screen (state 4, step 2), right and left pick the
; next or previous mission, 1 to 7; the screen starts over with it. In the pack, an aid of its own
; applied with or without the widescreen: the sound routine's start, which only the NMI calls
; ($EB40, in place of LDA #$0B / STA $C010), calls it.
.ifdef PACK
wide_sound_start:
    JSR      wide_level_select
    LDA      #$0B
    STA      SOUND_BANK
    RTS
.endif

wide_level_select:
    LDA      WIDE_OPTIONS
    AND      #OPT_LEVEL_SELECT
    BEQ      @rts
    LDA      GAME_STATE
    CMP      #$04
    BNE      @rts
    LDA      GAME_STEP
    CMP      #$02
    BNE      @rts
    LDA      PRESSED
    AND      #$03
    BEQ      @rts
    LSR
    BCC      @previous
    LDX      MISSION
    INX
    CPX      #MISSIONS + 1
    BCC      @set
    LDX      #$01
    BNE      @set
@previous:
    LDX      MISSION
    DEX
    BNE      @set
    LDX      #MISSIONS
@set:
    STX      MISSION
    LDA      #$01
    STA      AREA
    LDA      #$00
    STA      GAME_STEP
@rts:
    RTS

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $FF80, error, "widescreen code past the free space"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Metal Force (Korea) widescreen hack and its BPS patch.

Usage: python -I tools/build.py <Metal Force [Korea][Unl][!].nes> [out.bps]
       python -I tools/build.py <Metal Force [Korea][Unl][!].nes> --pack <out.zxpk>

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $F940 of the
   fixed bank, into the unused $FF fill from $F936 to $FF7F.
2. Writes the hooks into the fixed bank and bank 13, each checked against the bytes it replaces.
3. Writes build/metalforcewide.nes and, if asked, the BPS patch (data without iNES header).

With --pack, a Zaxnes hack pack, format 2, instead, written by Zaxnes' shared builder
(tools/hackpack.py of Zaxnes, its folder in the environment variable ZAXNES_TOOLS): NTSC, mapper 156,
each hook a 16 KiB bank and a CPU address, the widescreen in one group ("core", Base); src/wide.s assembled with PACK for
$5800 of the extension's memory (2 KiB at most), which Zaxnes shows in the PRG window from
power-on, the extension unlocked; the hooks, but for the reset hook, each with the game's bytes it
replaces, checked by Zaxnes before it applies them. Nothing goes in the game's free space and the
ROM keeps its size. The five damage hooks are a component of their own,
"invincible" (LDA #$02 in place of LDA HIT_TIMER), applied by Zaxnes while that option is on, with
or without the widescreen.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xEC6D910E
BANK = 15
BANK_SIZE = 0x4000
FIXED = 0xC000
CODE_START = 0xF940
CODE_END = 0xFF80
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


BEQ = 0xF0
NOP = 0xEA


def hooks(sym, pack=False):
    """The patches: (address, original bytes, new bytes) of the fixed bank, and
    (bank, address, original bytes, new bytes) of a switchable bank ($8000-$BFFF). The pack has
    no reset hook: Zaxnes unlocks the extension."""
    out = []
    banked = []

    def put(address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((address, original, new))

    def put_banked(number, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        banked.append((number, address, original, new))

    # Reset: unlock the extension first.
    if not pack:
        put(0xEBC8, '4c 80 ff', jmp(sym['wide_reset']))
    # NMI: the extension's settings for the next frame, in place of the call of the sound.
    put(0xEAE3, '20 40 eb', jsr(sym['wide_nmi']))
    # Spawn window of the level list.
    put(0xC010, 'a5 3c c9 02', jmp(sym['wide_spawn_window']))
    # Spawn from the level list: the enemy sleeps.
    put(0xC0B8, 'a9 01 9d 69 04', jsr(sym['wide_spawned']))
    # The enemy loop: a sleeping enemy does nothing; the off-screen test (bank 13).
    put_banked(13, 0x822A, '20 ea a0', jsr(sym['wide_wake']))
    put_banked(13, 0xA3BC, 'a5 20 f0 14', jmp(sym['wide_despawn']))
    # Flyers (type $17): set off, moved the margin further out on their side.
    put_banked(13, 0x8775, 'be a7 03', jsr(sym['wide_flyer_appears']))
    # Metasprites, four flips: each sprite's x test, then the OAM write's high byte.
    for at in (0xCA3D, 0xCACA, 0xCB57, 0xCBFA):
        put(at, 'a5 22 d0 0c b1 1d', jsr(sym['wide_sprite_visible']) + branch(BEQ, at + 3, at + 0x10))
    put(0xCC3C, 'ad 00 03', jsr(sym['wide_sprite_high']))
    # The enemies' drawing: the grey of the sleeping ones (bank 14).
    for at in (0x9682, 0x96C0):
        put_banked(14, at, '20 1d 99', jsr(sym['wide_draw_enemies']))
    put_banked(14, 0x9943, 'be a8 03', jsr(sym['wide_draw_slot']))
    # The player's shots: removed at the wide view's edges unless the attacks are kept to 4:3.
    put(0xD97D, 'a6 35 e8 86 00 c5 00 90 38 d0 2d b9 75 03 c5 34 90 2f 4c b5 d9',
        jmp(sym['wide_shot_right']))
    put(0xD9A3, '30 10 a5 35 d9 76 03 90 12 d0 07 a5 34 d9 75 03 90 09',
        jmp(sym['wide_shot_left']))
    # The enemies' shots: the same (bank 13).
    put_banked(13, 0xADE8, 'a5 20 f0 03', jmp(sym['wide_eshot']))
    # The reserve: the spawn loops' slot search, and the parked entries after the list's spawns
    # (bank 13).
    for at in (0x8052, 0x80A0, 0x80EF, 0x8125, 0x8172):
        put_banked(13, at, '20 4b c0', jsr(sym['wide_free_slot']))
    for at in (0x823F, 0x8204):
        put_banked(13, at, '20 10 80', jsr(sym['wide_spawns']))
    # An enemy aiming at the player: the larger distance in 16 bits (bank 13).
    put_banked(13, 0xA30C, 'a5 1f c5 23 90 58', jsr(sym['wide_aim']) + branch(0x90, 0xA30F, 0xA36A))
    # The camera reported after the game's frame (smooth scrolling, a component of its own).
    put(0xEAEC, 'ad 13 03', jsr(sym['wide_smooth']))
    # The pack's level select, an aid of its own: the sound routine's start (only the NMI calls it).
    if pack:
        put(0xEB40, 'a9 0b 8d 10 c0', jsr(sym['wide_sound_start']))
    # Invincibility: the five damage routines.
    for at in (0xE76F, 0xE7A3, 0xE7DA, 0xE814, 0xE84E):
        put(at, 'ad 2b 03', jsr(sym['wide_hurt']))
    return out, banked


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(pack=False):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    start, size = (PACK_START, PACK_SIZE) if pack else (CODE_START, CODE_END - CODE_START)
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${start:04X}, size = ${size:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + (['-D', 'PACK'] if pack else [])
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


# The hooks of the option "Invincible" (LDA HIT_TIMER in the five damage routines): in the pack,
# a component of its own.
INVINCIBLE = (0xE76F, 0xE7A3, 0xE7DA, 0xE814, 0xE84E)


def pack_place(offset, address):
    """The place of format 2 for `offset` in the PRG-ROM, run at `address`: its 16 KiB bank, and
    the address with the offset's place in that bank (an 8 KiB bank's half of it)."""
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


# The level select's hook, in the pack's "level_select" component.
LEVEL_SELECT = {0xEB40}

# The enemies group: the level list's spawn window and spawns, the enemy loop's sleep and
# off-screen test, the flyers.
ENEMIES = {0xC010, 0xC0B8, 0x822A, 0xA3BC, 0x8775, 0x9682, 0x96C0, 0x9943, 0xD97D, 0xD9A3,
           0xADE8, 0xA30C, 0x8052, 0x80A0, 0x80EF, 0x8125, 0x8172, 0x823F, 0x8204}

# The smooth scrolling's hook, in the pack's "smooth_scroll" component.
SMOOTH = {0xEAEC}

# The game's code the hack's code relies on, by group: (bank, address, length), checked by Zaxnes
# to be the reference ROM's bytes. Core: the sound the NMI hook calls on (past its start, which the
# level select hooks). Enemies: an enemy's
# collisions, its removal and the vertical half of the off-screen test (bank 13).
CHECKS = {
    'core': [(BANK, 0xEB45, 3)],
    'enemies': [(13, 0xA0EA, 3), (13, 0xA3EE, 3), (13, 0xA3D4, 3), (13, 0xAB92, 3),
                (13, 0xAC42, 3), (BANK, 0xD9B5, 3), (13, 0xADEF, 3), (13, 0xADF8, 3),
                (14, 0x991D, 3), (13, 0xB6EE, 2), (BANK, 0xC04B, 3), (13, 0x8010, 3)],
}


def pack(data, out):
    code, sym = assemble(pack=True)
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    pack = hackpack.Pack('Metal Force (Korea) widescreen', code[:used], region='ntsc',
                         mappers=(156,))
    bank = BANK * BANK_SIZE
    fixed, banked = hooks(sym, pack=True)
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    # The level select: a component of its own, applied while its option is on, with or without
    # the widescreen (its code in the zone, its hook its own).
    select = pack.component('level_select').group('level_select', label='Level select',
                                                  label_fr='Sélecteur de niveau')
    # The smooth scrolling: a component of its own, with or without the widescreen.
    groups['smooth_scroll'] = pack.component('smooth_scroll').group(
        'smooth_scroll', label='Smooth scrolling (from game RAM)',
        label_fr='Défilement lissé (RAM du jeu)')

    def at_of(number, address):
        return (bank + address - FIXED) if address >= FIXED else number * BANK_SIZE + address - 0x8000

    for group, checks in CHECKS.items():
        for number, address, length in checks:
            groups[group].check(*pack_place(at_of(number, address), address), length)
    for number, address, original, new in banked:
        at = at_of(number, address)
        assert data[at:at + len(original)] == original, f'bank {number} ${address:04X}: not the expected bytes'
        groups['enemies' if address in ENEMIES else 'core'].hook(*pack_place(at, address),
                                                                 bytes(original), bytes(new))
    for address, original, new in fixed:
        at = at_of(BANK, address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        if address in INVINCIBLE:
            # LDA #$02 in place of LDA HIT_TIMER: the timer found running, as wide_hurt leaves A.
            aid.hook(*pack_place(at, address), bytes(original), bytes([0xA9, 0x02, 0xEA]))
        elif address in LEVEL_SELECT:
            select.hook(*pack_place(at, address), bytes(original), bytes(new))
        elif address in SMOOTH:
            groups['smooth_scroll'].hook(*pack_place(at, address), bytes(original), bytes(new))
        else:
            groups['enemies' if address in ENEMIES else 'core'].hook(*pack_place(at, address),
                                                                     bytes(original), bytes(new))
    assert len(aid.hooks) == len(INVINCIBLE)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, 0x40000)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(group.hooks)) for group in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    assert zlib.crc32(data) == SOURCE_CRC, 'not Metal Force (Korea)'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    code, sym = assemble()
    bank = BANK * BANK_SIZE
    start = bank + CODE_START - FIXED
    assert all(b == 0xFF for b in data[start:start + len(code)]), 'the code space is not free'
    data[start:start + len(code)] = code

    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    fixed, banked = hooks(sym)
    for number, address, original, new in banked:
        if address in skip:
            continue
        at = number * BANK_SIZE + address - 0x8000
        assert data[at:at + len(original)] == original, f'bank {number} ${address:04X}: not the expected bytes'
        data[at:at + len(new)] = new
    for address, original, new in fixed:
        if address in skip:
            continue
        at = bank + address - FIXED
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        data[at:at + len(new)] = new

    out = os.path.join(ROOT, 'build', 'metalforcewide.nes')
    open(out, 'wb').write(bytes(image[:header]) + bytes(data))
    print(f'{out}: data CRC {zlib.crc32(data):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        open(sys.argv[2], 'wb').write(make_bps.make(bytes(image[header:]), bytes(data)))
        print(f'{sys.argv[2]}: written')


if __name__ == '__main__':
    main()
```

### C. `tools/make_bps.py`

```python
"""Writes a BPS patch from an original ROM to the widescreen build, both without their iNES header.

Usage: python -I tools/make_bps.py <original.nes> <build/z2wide.nes> <out.bps>

Only the bytes the hack changes travel in the patch (TargetRead); everything else is copied from
the player's own ROM (SourceRead), so the patch carries no data of the game.
"""

import sys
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


def body(path):
    data = open(path, 'rb').read()
    return data[16:] if data[:4] == b'NES\x1a' else data


def make(source, target):
    patch = bytearray(b'BPS1')
    patch += number(len(source)) + number(len(target)) + number(0)
    position = 0
    while position < len(target):
        same = position < len(source) and source[position] == target[position]
        end = position
        while end < len(target) and (end < len(source) and source[end] == target[end]) == same:
            end += 1
        length = end - position
        if same:
            patch += number(((length - 1) << 2) | 0)
        else:
            patch += number(((length - 1) << 2) | 1) + target[position:end]
        position = end
    patch += zlib.crc32(source).to_bytes(4, 'little')
    patch += zlib.crc32(target).to_bytes(4, 'little')
    patch += zlib.crc32(bytes(patch)).to_bytes(4, 'little')
    return bytes(patch)


def main():
    source = body(sys.argv[1])
    target = body(sys.argv[2])
    patch = make(source, target)
    open(sys.argv[3], 'wb').write(patch)
    print(f'{sys.argv[3]}: {len(patch)} bytes, source crc {zlib.crc32(source):08X}, '
          f'target crc {zlib.crc32(target):08X}')


if __name__ == '__main__':
    main()
```
