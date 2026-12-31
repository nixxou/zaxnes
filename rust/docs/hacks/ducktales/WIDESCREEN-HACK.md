# DuckTales (USA): the widescreen hack

This document describes completely the modification of *DuckTales (USA)* that Zaxnes ships as a
built-in hack pack, the advanced mode of its widescreen. The appendices hold the new code and the
build script, which checks every hook against the bytes it replaces.

The background of the margins is not the hack's work: the emulator's DuckTales margin decoder
(`rust/crates/zax-nes/src/wide_decode/ducktales.rs`) reads the level's grid of screens and their
layout in PRG-ROM (see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section
4); it widens the game on its own, the simple mode. The hack does the objects: the level's objects
that spawn, live and show in the margins (and sleep there with `margin_freeze`), the birds and
gorillas of the edge spawner made at the wide view's edges, the rocks Scrooge sends flying with his
cane reaching the margins (unless kept to 4:3), and, as components of their own, invincibility and
the camera reported to Zaxnes for its smooth scrolling.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *DuckTales (USA)*, UxROM (mapper 2), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `EFB09075` |
| Pack | `ducktales-usa-widescreen.zxpk` (format 2, `tools/build.py <rom> --pack <out>`), pack CRC `374CAC02` |
| Other builds | *DuckTales (Europe)* (data CRC `D029F841`, PAL): `ducktales-europe-widescreen.zxpk`, and the same as NTSC (`--ntsc`) `ducktales-europe-ntsc-widescreen.zxpk`, for the ROMs of that code whose header says NTSC; *Wanpaku Duck Yume Bouken (Japan)* (`DCB7C0A1`): `ducktales-japan-widescreen.zxpk`; the USA translations, ROM hacks and *DuckTales (World)* (The Disney Afternoon Collection, `45C33A1B`) take the USA pack by its signatures |
| Changes | hooks in banks 5, 6 and 7 (the fixed bank), checked and applied by Zaxnes; the ROM keeps its size; the code (about 1.6 KiB) in the zone fantôme |

**Hack pack.** Written by Zaxnes' shared builder (`hackpack.py`, `ZAXNES_TOOLS` set to Zaxnes'
`rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md` 7.1). `src/wide.s` is assembled for
`$2000`: the zone fantôme, which Zaxnes shows to instruction fetches only from power-on (the code
reads no data of its own: no tables, immediates only); its registers and RAM at `$3000`-`$3FFF`
(widescreen MMC5, `zone_data`). The game's NMI is left alone: the extension's settings are made from
`wide_clear_oam`, in the frame's logic. The widescreen is in two groups: "core" (Base: the sprites,
their 16-bit x, the second page) and "enemies" (Enemies in the margins, needing it: the objects'
cull and removal, the level list's spawn window and slots, the sleep, the edge spawner, the terrain
off the screen, the distances), with checks of the game's code the hack relies on (section 4).
"Invincible" and "Smooth scrolling" are components of their own, applied while their option is on,
with or without the widescreen. Portable savestates: `to_off` and `to_on` (a state made with or
without the hack loads the other way).

## 2. What the game does

Read in the owner's disassembly (`disasm/`, byte-identical; its HANDOFF.md is a first map, partly
wrong) and checked with probes.

* **Tasks.** The game runs cooperative tasks (`$FF35` scheduler, `$FFAC` a task's wait for the next
  frame); the scheduler's loop `$FF38`-`$FF4B` waits for the NMI to make a task ready (Zaxnes' idle
  loop for this pack). The gameplay loop is `$DB36`-`$DC29`: Scrooge (`$E354`), the objects' AI (bank
  6 `$8000`), the camera (`$EFE2`), the columns (`$CF93`), the sprites (`$C267` clear, bank 5
  `$8000` draw), the spawns (bank 6 `$AEA0`), then `JSR $FFAC` at `$DC26`.
* **Screen.** The status bar is the top 48 lines (six rows of the first nametable, unscrolled: the
  NMI writes `$FD/$FC`, both 0); the NMI waits for sprite 0 and writes the playfield's scroll `$F2`,
  `$F0` and `$2000` from `$F3 & 1` (during a vertical transition the address `$EE:$ED` instead,
  `$E9` set). Vertical moves are transitions (`$C976`): the camera scrolls a screen in a loop.
* **Camera and level.** `$F3:$F2` the camera (the screen of the grid row and the pixel), `$F1` the
  grid row, `$2D` the grid index of the camera's screen, `$F6` the level, `$F7` its tileset bank,
  `$20`/`$2B` the grid's pointer and width. A level is a grid of screens (`$CE57,X` rows, `$CE61,X`
  width, `$CF7F/$CF89,X` the pointer; `$FF` no screen). Screen `s`: 72 bytes at `$8000 + 72 s` of
  bank 4, 64 metatiles of 32 x 32 (row first) and 8 bytes of page bits; a metatile is 4 bytes at
  `$B300 + $400 page + 4 m` of the tileset bank (its 16 x 16 tiles, row first); a 16 x 16 tile `t`
  is CHR tiles `$BB00`-`$BE00 + t` (top left, top right, bottom left, bottom right), sub-palette
  `$BF00 + t` bits 0-1, collision bits 4-5. The column drawer (`$CCBD`) draws 128 pixels ahead and
  keeps the collision map `$0580` of the two screens of the nametable ring.
* **Objects.** 16 slots (`$06x0`/`$07x0` tables), slot 0 Scrooge: `$0700` state (bit 7 active, bit 5
  an object of the level, which scrolls), `$0600` flags (bit 7 on the screen this frame), `$0710`
  kind, `$0720/$0730` x (pixel and screen of the grid row), `$0670` its fraction, `$0640` y (a
  screen y), `$0650` the screen x of the sprites, `$0690` hit, `$07D0` contact flags (bits 4-6: it
  hurts Scrooge), `$07F0` the level list's entry (`$FF` none). Kind `$08` are the solid blocks
  (rocks, chests), `$09` a block Scrooge sent flying with his cane (bank 6 `$86B5` makes it), which
  hits the objects it meets (`$80C1`).
* **Cull** (bank 5 `$80BE`, the sprite pass over the 16 slots, in alternate order each frame): an
  object of the level more than 64 pixels off the screen is removed (`$0650`'s low byte, signed,
  64 or more), one within 64 hidden and flagged off the screen; the sprite loop (`$81DD`-`$8239`)
  places 8-bit x with the carry as the edge.
* **Spawns.** The level list (bank 6 `$AE20`: per level, x high and low, y, kind tables, per grid row
  start indexes) is scanned from two cursors (`$4C` right, `$4D` left, `$4B` the direction): an entry
  spawns when it enters `[camera, camera + 255]` (`$AEA5`), into a free slot (`$F7BE`); the scan
  passes an entry it finds no slot for. The edge spawner (`$B0AB`, one object at a time, `$4F`)
  makes its enemy (gorillas in the Amazon) at camera + 248 or camera + 8.
* **Distances.** Scrooge to an object (`$F7DA`, and inline at `$D23E`, `$D2AD`, `$F460`), an object
  to the solid blocks (`$F383`, `$F3EC`), a thrown block to its targets (bank 6 `$80FB`): `|a - b|`
  as the low byte of a 16-bit difference, the sign from the carry: past 255 pixels it aliases.
* **Hurt.** Scrooge's hurt state (`$39 = 6`, `$EB00`) takes a hit point (`$EB5E`, the HP sprites of
  `$0340`) and dies at the last.

## 3. What changes

| Game routine | Original | Hack |
|---|---|---|
| cull (bank 5 `$80C5`) | on the screen when x - camera's high byte is 0 | with a margin M, on the screen within `[-M, 256 + M)` (its screen x's high byte kept for the sprites); past it, `$0650` is its distance past the margin's edge, so the game's test removes it 64 pixels past the margins. M: 0 for Scrooge, the rocks' margin for kind `$09`, the objects' for the rest |
| sprite loop (bank 5 `$81DD`-`$8239`) | 8-bit x, the sprite hidden when it carries; stops when the page is full | 16-bit x, shown within `[-M, 256 + M)` (M the host's margin), its high byte and flags at `$5100 + 4n`; goes on to the extension's second page (`$5300`) when the console's is full |
| frame's sprite clear (`$DBC7` gameplay, `$DB57` pause: `JSR $C267`) | hides the sprites | the extension's settings, the game's clear, then the second page, every high byte and flag |
| spawn window (bank 6 `$AEA5`) | `[camera, camera + 255]` | `[camera - M, camera + 255 + M]` (0 at least) |
| slot for an entry (bank 6 `$AF61`, `JSR $F7BE`) | a free slot, or the entry passed | with the objects' margin: an entry in a margin only while two slots are free, else it waits (the scan stops at it and goes on next frame; with `margin_reserve` it is made in slot 15 lent and kept in the reserve instead); one reaching the original screen with every slot taken gets the slot of the list's object farthest in the margin behind the camera's move, which the game makes again on the way back (with `margin_reserve`, that object goes to the reserve while it has room) |
| the reserve (`margin_reserve`) | none | 16 extra objects in the extension's RAM (`$3240`-`$324F` in use, `$3500 + 16 k + n` field k of entry n: `$0600`-`$06F0`, `$0700`-`$07F0`, `WV_SHX`, `WV_DORMANT`). An entry made for it comes out of slot 15 lent after the spawn (`$AED5`, `$AF0E`, in place of `JSR $AF2B`); the spawn's search of a live object of the entry also finds one in the reserve (`$AF4F`). After the game's AI loop (`$DB78`, its `JSR $8000`) each entry runs in a free slot, or slot 15 lent (the game's dispatch for that slot alone, `$802C`/`$806F` by kind, asleep as the game's); on the original screen it goes to a free slot, or swaps places with the list's object farthest off the original screen. After the game's sprite pass (`$DBCF`, and `$DB5F` paused) each entry gets its cull and sprites (`$80BE`, `$96` its slot): past the margins it is removed as the game removes an object. Emptied on another level or grid row, or a camera jump of 64 pixels or more |
| entry spawned (bank 6 `$AF66`) | its entry kept in `$07F0` | the same; with `margin_freeze` it sleeps when it spawns off the original screen |
| AI loop (bank 6 `$8008`) | every active slot's routine | an enemy asleep (contact flags `$07D0` bits 4-6: items and blocks never sleep) skips its routine until it comes onto the original screen or is hit; drawn in grey with `margin_freeze_tint` |
| edge spawner's place (bank 6 `$B14F`) | camera + 248 or camera + 8 | with `margin_edge_spawns`, camera + 248 + M or camera + 8 - M (0 at least) |
| terrain lookup (`$D3B5`, in `$D350`) | the collision map `$0580` (the two screens of the ring) | a point off the original screen (an object's, not Scrooge's) read from the level's layout instead, as the column drawer builds the map (banks 4 and `$F7` mapped for the read, the game's bank back) |
| distances (`$F7DA`, `$D23E`, `$D2AD`, `$F460`, `$F383`, `$F3EC`, bank 6 `$80FB`) | low byte of a 16-bit difference | `|a - b|` in 16 bits, `$FF` past 255; a thrown block kept to 4:3 does not hit an object off the original screen |
| hurt (`$EB22`, component `invincible`) | `JSR $EB5E`: a hit point lost | three NOPs: the knockback and the blinking stay, no hit point is lost (pits still kill) |
| gameplay wait (`$DC26`, component `smooth_scroll`) | `JSR $FFAC` | the camera `$F3:$F2` reported at `$37F0`-`$37F3` (status `$03` last), its fraction Scrooge's (`$0670`) when the camera moved as far as he did; then the game's wait (`JMP`, the stack as the game's) |

Margin: `M = min($5002, 248)`. The objects' margin is M with `margin_enemies`, else 0; the rocks'
the objects' unless `scrooge_attacks_4_3` keeps them to the original's 0 (removed 64 pixels past
the original screen, as in the game). With M = 0 every routine does what the code it replaces does
(the distances saturate where the game's aliased, which it never met: its objects stay within 64
pixels of a 256-pixel screen and the tests take only those on it).

CPU time: 64 lines of overclock (`$5006`), 255 with "No slowdown" (on by default).

## 4. Hooks and checks

| Address | Replaces | With |
|---|---|---|
| bank 5 `$80C5` | `LDA $0720,X / SEC / SBC $F2 / STA $0650,X / LDA $0730,X / SBC $F3 / BEQ $8106` | `JSR wide_cull / BEQ $8106 / JMP $80D5` |
| bank 5 `$81DD` | `LDX $97 / BEQ $8232` | `JMP wide_draw` |
| `$DBC7`, `$DB57` | `JSR $C267` | `JSR wide_clear_oam` |
| bank 6 `$AEA5` | `CLC / LDA $F2 / STA $00 / ADC #$FF / STA $02 / LDA $F3 / STA $01 / ADC #0 / STA $03` | `JSR wide_spawn_window` |
| bank 6 `$AF61` | `JSR $F7BE` | `JSR wide_slot` |
| bank 6 `$AF66` | `TYA / STA $07F0,X` | `JSR wide_spawned` |
| bank 6 `$AED5`, `$AF0E` | `JSR $AF2B` | `JSR wide_spawn_one` |
| bank 6 `$AF4F` | `LDX #$0F / TYA` | `JSR wide_dup` |
| `$DB78` | `JSR $8000` (bank 6, the AI) | `JSR wide_ai` |
| `$DBCF`, `$DB5F` | `JSR $8000` (bank 5, the sprites) | `JSR wide_sprites` |
| bank 6 `$8008` | `LDA $0700,X` | `JSR wide_think` |
| bank 6 `$B14F` | `LDA $02 / STA $0720,X / LDA $03 / STA $0730,X` | `JSR wide_edge_place` |
| `$D3B5` | `LDY $05 / LDA $0580,Y` | `JSR wide_terrain` |
| `$F7DA` | `LDA $0720` | `JMP wide_dist_player` |
| `$D23E`, `$D2AD`, `$F460` | `LDA $0720 / SEC / SBC $0720,X / PHA / LDA $0730 / SBC $0730,X / PLA / BCS / EOR #$FF / ADC #1` | `JSR wide_dist_player / JMP` past it |
| `$F383`, `$F3EC` | the same from `$02/$03` | `JSR wide_dist_zp / JMP` past it |
| bank 6 `$80FB` | the same from `$02/$03` | `JSR wide_dist_hit / JMP` past it |
| `$EB22` (component `invincible`) | `JSR $EB5E` | `NOP` x 3 |
| `$DC26` (component `smooth_scroll`) | `JSR $FFAC` | `JSR wide_smooth` |

Checks (the game's code the hack's relies on, compared with the reference ROM): the sprite clear
`$C267` (18 bytes) and the sprite list's set-up the sprite loop takes over (bank 5 `$81B3`-`$81DC`);
the bank switch `$FFDE`, the free slot search `$F7BE`, the terrain lookup's set-up `$D350`-`$D3B4`,
the grid's pointer and width (`$C7B0`), the level list's pointers (bank 6 `$AE20`), the edge
spawner's places (bank 6 `$B0C6`, `$B0FF`), the AI loop and its tables (bank 6 `$8000`-`$80B1`),
the spawn of an entry (bank 6 `$AF2B`-`$AF4E`), the sprite pass (bank 5 `$8067`-`$80BD`); the task's wait `$FFAC` (smooth scrolling).

Variables (extension RAM, `$3200` up in the zone): `WV_M`, `WV_MOBJ`, `WV_MWEAP`, `WV_MEDGE`,
`WV_FREEZE_ON`, `WV_TINT_ON`, the screen x `WV_SL/WV_SH`, scratch `WV_T0`-`WV_T3`, `WV_PAGE` (bit 7
the second page in use, bit 6 both full), `WV_X2` its next offset, `WV_TINT`, `WV_TINTED`,
`WV_SAVE_X/Y`, `WV_CAM_PREV`, `WV_PX_PREV`, `WV_SHI`, `WV_Q`, `WV_SHX + slot` (an object's screen x
high byte), `WV_DORMANT + slot` (its list entry + 1 while asleep, 0 awake). The reserve: `RS_USED $3240`, `WV_RES`,
`WV_RI` (the entry at hand), `WV_LENT`, `WV_TORES` (a spawn for it), `WV_PCL/PCH`, `WV_PLV`,
`WV_PROW` (the last frame's camera, level and grid row), `WV_RSANY`, `WV_SLOT` (the slot an entry
runs in), `WV_HAND`, `WV_SV4A`, `WV_SV96`, `WV_SY` (`$3250`-`$325D`), `RS_F $3500`, `WV_SAVE $3730`
(slot 15's fields while lent).

## 5. Options

Zaxnes writes their bits at `$500A` (0-7) and `$501D` (8-15) every frame.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off: the objects keep the game's limits (the background of the margins stays) |
| 1 | `invincible` | Invincible | off | a testing aid, a component of its own: no hit point lost |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own: the camera reported at the gameplay loop's wait |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | an enemy of the list that spawns in a margin sleeps until it reaches the original screen or is hit |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the sleeping enemies' sprites flagged grey (`$5101 + 4n`, `$5401 + 4n`) |
| 7 | `scrooge_attacks_4_3` | Scrooge's attacks limited to 4:3 / Attaques de Picsou limitées au 4:3 | off | off: the blocks Scrooge sends flying live within the margins and hit the objects there |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the edge spawner's enemy made at the wide view's edges |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | the reserve of section 3: 16 extra objects for the margins' entries; off, the slot rules alone (the margins' entries wait for room; an entry reaching the screen takes the farthest one behind) |

Not offered for this game, with the reason:

- `level_select`: the game has its own stage select (the level map after the title); the owner judged it enough (2026-12-25).
- `margin_freeze_slotless`: an asleep enemy is the game's object in its slot, or an entry of the reserve when none is free; a picture without a slot would be a second reserve.

## 6. Checked (probes, `probes/zz_dt_probe.rs`)

* The decoder: a screen decoded from the layout equals the nametables (rows 6-29; rows 0-5 hold the
  status bar); the collision map rebuilt from the layout equals `$0580` on the ring's screens
  (64/64). Rows during a vertical transition take the grid row they show.
* Smooth scrolling: the picture camera steps 1.5 pixels a frame on Scrooge's walk. Timing
  measured on 2026-12-26 (the probe's `SMOOTHLOG`, the reported camera of each picture against the
  PPU's playfield scroll; the Amazon from power-on, Right held and jumping, 3600 frames): 0 off on
  1166 of 1166 moving frames, best lag k = +0 (1162 of 1166), at margin 128 and 0: the report at
  the gameplay loop's wait is the right picture's.
* Invincible: four hits, no hit point lost, no death (without it, a death on the same run).
* A block sent flying right at margin 248 hits a gorilla at x 475 with the attacks in the margins,
  and is removed at once (no hit) with them kept to 4:3.
* The edge spawner's gorilla made at x 376 at margin 128 (248 without the option or the margins).
* Slots: on 3000 frames of the Amazon (holding right, jumping, invincible), entries that found no
  slot: 0 at margin 0 (the game), 0 at 96, 0 at 248 with the slot rules (5 on the screen and 17 in
  a margin at 248 before them).
* The reserve (the same run at margin 248): 23 objects alive at once (15 before, the game's
  slots), 15.5 on average (9.9), 62 list entries seen alive (40); asleep 13.6 on average; a reserve
  entry on the original screen on 29 frames of 3000 (until a slot frees). Europe 11.6 (9.4),
  Japan 12.3 (9.5). Off: CPU RAM equal to the previous pack's with the slot rules, every frame;
  margin 0: equal but for one frame (timing).
* Portable states survey: loads both ways, the idle loop reached.

## 7. Builds

The European build has the USA's code but five places of the fixed bank, 20 bytes earlier: the
gameplay loop's two sprite clears (`$DB43`, `$DBB3`) and wait (`$DC12`), and the hurt state's call
(`$EB0E`, `JSR $EB4A`) (`europe_place` in `tools/build.py`); every other hook, check and routine
the code calls is where the USA's is, and its level data is the same (the decoder takes both
CRCs). Checked: the Europe ROM, the Spanish, French and Polish translations, the control fix hack
and the Disney Afternoon Collection's build take their pack (objects in the margins, the margins
decoded).

The Japanese build, *Wanpaku Duck Yume Bouken*, is the same engine with its fixed bank's code
moved (15577 bytes differ) and its own screens in bank 4. Its pack is assembled with `-D JAPAN`
(the sprite clear `$C274`, the bank switch `$FFD4`, the free slot search `$F706`) and placed by
`JAPAN_PLACES` (`tools/build.py`): the gameplay loop's sprite clears `$DA6E` and `$DAD9` and its
wait `$DB38`, the terrain lookup `$D3F3`, the distances `$F722`, `$D27C`, `$D2EB`, `$F3A8`,
`$F2CB`, `$F334`, the hurt call `$EA2F` (`JSR $EA6B`), bank 6's slot call (`JSR $F706`); the
checks at the same moved places (`$D38E`, `$C7EE`); banks 5 and 6 where the USA's are (bank 5's
sprite set-up differs only in its tables' operands). The decoder takes its grid tables at `$CE95`,
`$CE9F`, `$CFBD`, `$CFC7`. Checked as the USA's (the probes above): objects in the margins, the
margins decoded, invincibility, smooth scrolling, the attacks' option, portable states.

## 8. Limits

* During a vertical transition the objects are the game's (it clears them) and the margins show the
  rows the layout matches; the vertical margin stays empty (no vertical scrolling but transitions).
* The terrain read from the layout for the margins leaves out the game's few runtime changes of the
  collision map (`$CD24`: tiles swapped by `$A1`/`$A2` in two levels).
* Only the blocks Scrooge sends flying (kind `$09`) are his attacks in the margins; his pogo and his
  swing touch only what is next to him.
* An object asleep hangs where its entry put it; items and blocks never sleep.
* The game's own 8-bit tests elsewhere (an enemy's trigger at bank 6 `$90F1`, the low byte of its
  distance to Scrooge) may act a little differently for an enemy more than 256 pixels away.
* With the margins, more objects live at once: the slots are full more often (the reserve keeps the
  entries; the edge spawner, one at a time, waits for its enemy to go).
* An object of the reserve touches nothing and is not hit (the game's collisions go over its
  slots): in the margins, or on the original screen for the few frames until a slot frees.
* An object of the reserve that makes another (a projectile) gives it its own slot's number as
  the game would, the slot it ran in that frame.
* The overclock removes lag frames, so a replay of the original's inputs may drift.
* The betas and the other ROM hacks of the archive were not tried.

---

## Appendices

### A. `src/wide.s`

```asm
; DuckTales (USA): the widescreen hack (Zaxnes, a hack pack).
;
; The code is assembled for $2000, the zone fantôme Zaxnes shows to instruction fetches only from
; power-on; the extension's registers and RAM are at $3000-$3FFF for the code's own accesses
; (widescreen MMC5: $5000-$5FFF left to the cartridge). The game's data reads of $2000-$3FFF
; still reach the PPU: the code reads no data of its own (no tables: immediates, or the
; extension's RAM). The game reaches the code through hooks in its banks (tools/build.py), which
; Zaxnes checks against the reference ROM before it applies them. The background of the margins
; is Zaxnes' margin decoder's work (wide_decode/ducktales.rs); the hack does the objects:
;
;  * an object of the level (16 slots, slot 0 Scrooge) lives within the margins: the game's cull
;    (bank 5 $80C5) keeps it and draws it there with the high byte of its 16-bit screen x, and
;    moves its removal (64 pixels past the screen's edges in the game) 64 pixels past the
;    margins'; Scrooge keeps the game's limits;
;  * the level list (bank 6 $AEA5) spawns its entries within the margins (the game: when they
;    reach the screen's edges); one that spawns in a margin sleeps there (margin_freeze): it shows
;    but does not move until it comes onto the original screen or is hit; asleep, in grey
;    (margin_freeze_tint);
;  * the edge spawner (bank 6 $B0AB, the birds and bees that fly in) makes its enemy at the wide
;    view's edge (margin_edge_spawns);
;  * the sprites of the objects go on to the extension's second page when the console's 64 are
;    full, instead of being cut;
;  * an object in a margin reads its terrain from the level's layout in PRG-ROM (the game's
;    collision map holds the two screens of the nametable ring only: D350's lookup, $D3B5);
;  * the game's x distances (an object to Scrooge, a thrown rock to its targets, an object to the
;    solid blocks) take the low byte of a 16-bit difference: they are 255 past 255 pixels
;    (a margin's enemy 300 pixels away would act as if 44 away);
;  * Scrooge's attacks: the rocks and blocks he sends flying with his cane (kind $09) live within
;    the margins and hit the enemies there, unless scrooge_attacks_4_3 keeps them to the original
;    screen (the game's limits, and hits on the original screen only);
;  * the options' bits are those of the other packs (margin_enemies off: every routine does what
;    the game does).
;
; With a margin of 0 every routine does what the code it replaces does (but for the distances,
; which saturate where the game's aliased, which it never met on its own screen).

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 2 second sprite page,
                                ; bit 3 high bytes kept
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS2   = EXT + $01D    ; R: and bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n, + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high,
                                ; +3 its fraction; the status $03 last)

OPT_ENEMIES     = $01           ; enemies in the margins (off: the original's edges)
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_FREEZE      = $20           ; enemies that spawn in a margin sleep there
OPT_TINT        = $40           ; the sleeping enemies in grey
OPT_ATTACKS_4_3 = $80           ; Scrooge's attacks kept to the original screen
OPT2_EDGE       = $01           ; (bit 8) the edge spawner at the wide view's edges
OPT2_RESERVE    = $02           ; (bit 9) the reserve: extra objects for the margins' enemies

MAX_MARGIN      = 248           ; the most the extension shows sprites in
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255

; Variables in the extension's RAM (EXT + $200 to EXT + $2FF).
WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; the margin the level's objects live in (0: the option off)
WV_MWEAP        = EXT + $202    ; the margin Scrooge's thrown rocks live in (0: kept to 4:3)
WV_MEDGE        = EXT + $203    ; the margin the edge spawner makes its enemies at
WV_FREEZE_ON    = EXT + $204    ; non-zero: enemies that spawn in a margin sleep (option)
WV_TINT_ON      = EXT + $205    ; non-zero: the sleeping enemies in grey (option)
WV_SL           = EXT + $206    ; screen x of the object at hand, signed 16-bit
WV_SH           = EXT + $207
WV_T0           = EXT + $208    ; scratch
WV_T1           = EXT + $209
WV_T2           = EXT + $20A
WV_T3           = EXT + $20B
WV_PAGE         = EXT + $20C    ; bit 7: the sprites go to the second page; bit 6: both full
WV_X2           = EXT + $20D    ; the second page's next offset
WV_TINT         = EXT + $20E    ; the flags of the sprites of the object being drawn
WV_TINTED       = EXT + $20F    ; non-zero: sprites were flagged grey since the pages were cleared
WV_SAVE_X       = EXT + $210
WV_SAVE_Y       = EXT + $211
WV_CAM_PREV     = EXT + $212    ; the smooth scrolling: the camera x and Scrooge's last frame
WV_PX_PREV      = EXT + $213
WV_SHI          = EXT + $214    ; the high byte of the sprites' x of the object being drawn
WV_Q            = EXT + $215    ; the terrain lookup: the quadrant asked
WV_SHX          = EXT + $220    ; + slot: high byte of the object's screen x (drawn in a margin)
WV_DORMANT      = EXT + $230    ; + slot: the list entry + 1 of an enemy asleep, 0 awake
; The reserve (margin_reserve): RS_MAX objects past the game's slots. Field k of entry n at
; RS_F + 16 k + n: k 0-15 the slot's $0600-$06F0, 16-31 $0700-$07F0, 32 WV_SHX, 33 WV_DORMANT.
RS_MAX          = 16
RS_USED         = EXT + $240    ; + entry: non-zero in use
WV_RES          = EXT + $250    ; non-zero: the reserve on (with the objects' margin)
WV_RI           = EXT + $251    ; the entry at hand
WV_LENT         = EXT + $252    ; non-zero: slot 15 lent, its object in WV_SAVE
WV_TORES        = EXT + $253    ; non-zero: the spawn at hand goes to the reserve (slot 15 lent)
WV_PCL          = EXT + $254    ; the camera, the level and its grid row of the last frame (the
WV_PCH          = EXT + $255    ; reserve emptied on a jump, another level or row)
WV_PLV          = EXT + $256
WV_PROW         = EXT + $257
WV_RSANY        = EXT + $258    ; non-zero: an entry went in since the last emptying
WV_SLOT         = EXT + $259    ; the slot an entry runs in
WV_HAND         = EXT + $25A    ; a free slot for an entry handed to the game
WV_SV4A         = EXT + $25B    ; the AI loop's and the sprite pass's indexes, kept
WV_SV96         = EXT + $25C
WV_SY           = EXT + $25D    ; the entry (Y) kept through the reserve's search
RS_F            = EXT + $500    ; 34 fields x 16 ($3500-$371F)
WV_SAVE         = EXT + $730    ; slot 15's 34 fields while lent ($3730-$3751)
RS_ENTRY        = RS_F + 16 * 31 ; the entry's $07F0 (its list entry)
RS_STATE        = RS_F + 16 * 16 ; its $0700

; The game.
OAM             = $0200
CAM_LO          = $F2           ; the camera: pixel and screen of the grid row
CAM_HI          = $F3
GRID_INDEX      = $2D           ; the grid index of the camera's screen
GRID            = $20           ; pointer to the level's grid of screens
GRID_WIDTH      = $2B           ; screens a grid row
TILESET         = $F7           ; the level's tileset bank
BANK            = $E7           ; the bank mapped at $8000 (the game's last switch)
OBJ_FLAGS       = $0600         ; + slot: bit 7 on the screen this frame, bit 6 facing
OBJ_SCREEN_X    = $0650         ; + slot: the screen x the sprites are drawn at
OBJ_HIT         = $0690         ; + slot: hit this frame
OBJ_STATE       = $0700         ; + slot: bit 7 active, bit 5 an object of the level (scrolls)
OBJ_KIND        = $0710
OBJ_X           = $0720         ; + slot: x, pixel and screen of the grid row
OBJ_XHI         = $0730
OBJ_X_FRAC      = $0670
OBJ_CONTACT     = $07D0         ; + slot: its contact flags (bits 4-6: it hurts Scrooge)
OBJ_ENTRY       = $07F0         ; + slot: the level list's entry it came from ($FF none)
KIND_ROCK       = $09           ; a rock or block Scrooge sent flying
LIST_XHI        = $60           ; pointers to the level list's x high and low bytes
LIST_XLO        = $62
SCAN_DIRECTION  = $4B           ; the list scan's direction: bit 0 right, bit 1 left

; The game's routines (-D JAPAN: Wanpaku Duck Yume Bouken, its fixed bank's code moved).
.ifdef JAPAN
CLEAR_OAM       = $C274
SWITCH_BANK     = $FFD4
FREE_SLOT       = $F706
.else
CLEAR_OAM       = $C267         ; hides the sprites of the page
SWITCH_BANK     = $FFDE         ; A: the bank mapped at $8000 (kept in $E7)
FREE_SLOT       = $F7BE         ; X: a free slot of 1-15, carry set when none
.endif
FRAME_WAIT      = $FFAC         ; the task's wait for the next frame
SPAWN_FAILED    = $AF64         ; bank 6: the spawn's test of the slot (BCS: none)
SCAN_RIGHT_DONE = $AF15         ; bank 6: the scan right's end, the left cursor's turn
SCAN_LEFT_DONE  = $AEDC         ; bank 6: the scan left's end, the right cursor's turn
SPAWN_ENTRY     = $AF2B         ; bank 6: an entry of the list spawned (Y the entry)
AI_ONE          = $8008         ; bank 6: the AI loop's slot $4A (X), on to slot 16
AI_LOW          = $802C         ; bank 6: the AI routines by kind, low and high bytes - 1
AI_HIGH         = $806F
SPRITES_ONE     = $80BE         ; bank 5: one object's cull and sprites (X the slot, $96 too)
LEVEL           = $F6
GRID_ROW        = $F1

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The extension's settings: the margin, the extents, the layout and the overclock (A only).
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    LDA     WIDE_OPTIONS                ; enemies in the margins, or at the original edges
    AND     #OPT_ENEMIES
    BEQ     @objects
    LDA     WV_M
@objects:
    STA     WV_MOBJ
    BEQ     @weapons                    ; Scrooge's rocks in the margins, unless kept to 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     @weapons
@reach:
    LDA     WV_MOBJ
@weapons:
    STA     WV_MWEAP
    LDA     WIDE_OPTIONS2               ; the edge spawner at the wide edges
    AND     #OPT2_EDGE
    BEQ     @edge
    LDA     WV_MOBJ
@edge:
    STA     WV_MEDGE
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
                                        ; bytes kept (every sprite placed gets one)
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
    JMP     reserve_check

; ---------------------------------------------------------------------------- ;
; The screen x of object X (its x minus the camera's), into WV_SL/WV_SH (A the high byte).
wide_screen_x:
    SEC
    LDA     OBJ_X,x
    SBC     CAM_LO
    STA     WV_SL
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    RTS

; The margin object X lives in, into A (and WV_T0): 0 for Scrooge, WV_MWEAP for his rocks,
; WV_MOBJ for the rest.
wide_margin_of:
    LDA     #$00
    CPX     #$00
    BEQ     @set
    LDA     OBJ_KIND,x
    CMP     #KIND_ROCK
    BNE     @object
    LDA     WV_MWEAP
    JMP     @set
@object:
    LDA     WV_MOBJ
@set:
    STA     WV_T0
    RTS

; Whether object X is asleep (Z clear: yes): WV_DORMANT holds its list entry + 1 (0 awake: the
; extension's RAM is 0 at power-on), the entry its slot still holds.
wide_asleep:
    LDA     WV_FREEZE_ON
    BEQ     @rts
    LDA     WV_DORMANT,x
    BEQ     @rts
    SEC
    SBC     #$01
    CMP     OBJ_ENTRY,x                 ; another object took the slot since: awake
    BEQ     @asleep
    LDA     #$00
    RTS
@asleep:
    LDA     #$01
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The cull (bank 5 $80C5, in place of the screen x and its "on this screen" test; Z set: the
; object is on the screen, the game's $8106; clear: the game's $80D5, which removes the object
; when its $0650 is 64 or more from 0, else hides it). An object of the level with a margin M
; is on the screen within [-M, 256 + M); past it, $0650 is its distance past the margin's edge
; (the game's test then removes it 64 pixels past the margins). X kept.
wide_cull:
    JSR     wide_screen_x
    LDA     WV_SL
    STA     OBJ_SCREEN_X,x
    LDA     WV_SH
    STA     WV_SHX,x
    BEQ     @rts                        ; on the original screen (Z set)
    JSR     wide_margin_of
    BEQ     @off                        ; no margin: the game's test, $0650 as it is
    LDA     WV_SH
    BMI     @left
    CMP     #$01                        ; 256 <= x: within 256 + M?
    BNE     @past_right
    LDA     WV_SL
    CMP     WV_T0
    BCC     @on
@past_right:
    LDA     WV_SH                       ; its distance past 256 + M ($40, removed, from 64 on)
    CMP     #$01
    BNE     @far_right
    SEC
    LDA     WV_SL
    SBC     WV_T0
    CMP     #$40
    BCC     @past
@far_right:
    LDA     #$40
@past:
    STA     OBJ_SCREEN_X,x
    JMP     @off
@left:
    CMP     #$FF                        ; x < 0: x + M >= 0?
    BNE     @past_left
    LDA     WV_SL
    CLC
    ADC     WV_T0
    BCS     @on
@past_left:
    LDA     WV_SH                       ; its distance past -M ($C0, removed, from -64 on)
    CMP     #$FF
    BNE     @far_left
    CLC
    LDA     WV_SL
    ADC     WV_T0
    CMP     #$C1
    BCS     @before
@far_left:
    LDA     #$C0
@before:
    STA     OBJ_SCREEN_X,x
@off:
    LDA     #$01                        ; Z clear
    RTS
@on:
    LDA     #$00                        ; Z set
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The sprite loop of one object (bank 5 $81DD, in place of LDX $97 / BEQ: the whole loop to
; $8239): the original's, the x in 16 bits from the object's screen x (its high byte WV_SHX for
; an object of the level), on the page in use. Y = 1, ($02),Y the sprite list (tile, attributes),
; ($05),Y the offsets (y, x), $04 + 1 sprites, $12 the object's y, $13 its screen x, $10 the
; flip, $07 the priority, $11 its flags (bit 4: drawn over the status bar), $96 the slot, $97 the
; console page's next offset (0: full).

; Stores the 16-bit x's high byte A and the flags of the sprite at X of the page `high`.
.macro HIGH high
    STA     high,x
    LDA     WV_TINT
    STA     high+1,x
.endmacro

.macro DRAW_LOOP base, high, cursor, full, sprite, next
.local l_hide_y, l_hide_x, l_ypos, l_yok, l_attr, l_neg, l_hi, l_right, l_left, l_show, l_store
sprite:
    INY
    LDA     ($02),y                     ; tile
    STA     base+1,x
    LDA     $12                         ; y
    CLC
    ADC     ($05),y
    STA     base,x
    LDA     ($05),y
    BMI     l_ypos
    BCS     l_hide_y
    BCC     l_yok
l_ypos:
    BCC     l_hide_y
l_yok:
    LDA     $96                         ; not over the status bar, but Scrooge's
    BEQ     l_attr
    LDA     $11
    AND     #$10
    BNE     l_attr
    LDA     base,x
    CMP     #$30
    BCC     l_hide_y
l_attr:
    INY
    LDA     ($02),y                     ; attributes
    EOR     $10
    ORA     $07
    STA     base+2,x
    LDA     ($05),y                     ; x
    BMI     l_neg
    CLC
    ADC     $13
    STA     base+3,x
    LDA     WV_SHI
    ADC     #$00
    JMP     l_hi
l_neg:
    CLC
    ADC     $13
    STA     base+3,x
    LDA     WV_SHI
    ADC     #$FF
l_hi:
    BEQ     l_show                      ; 0 <= x < 256
    CMP     #$01
    BEQ     l_right
    CMP     #$FF
    BNE     l_hide_x
l_left:
    LDA     base+3,x                    ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    BCC     l_hide_x
    LDA     #$FF
    BNE     l_store
l_right:
    LDA     base+3,x                    ; 256 <= x: below 256 + M?
    CMP     WV_M
    BCS     l_hide_x
    LDA     #$01
    BNE     l_store
l_show:
    LDA     #$00
l_store:
    HIGH    high
    TXA
    CLC
    ADC     #$04
    TAX
    BEQ     full
next:
    DEC     $04
    BMI     :+
    JMP     sprite
:   STX     cursor
    RTS
l_hide_y:
    INY
l_hide_x:
    LDA     #$F8
    STA     base,x
    JMP     next
.endmacro

wide_draw:
    LDX     $96                         ; the object's sprites' x high byte
    LDA     #$00
    STA     WV_SHI
    LDA     OBJ_STATE,x
    AND     #$20
    BEQ     @tint
    LDA     WV_SHX,x
    STA     WV_SHI
@tint:
    LDA     #$00                        ; asleep, in grey (option)
    STA     WV_TINT
    LDA     WV_TINT_ON
    BEQ     @page
    JSR     wide_asleep
    BEQ     @page
    LDA     #$01
    STA     WV_TINT
    STA     WV_TINTED
@page:
    BIT     WV_PAGE
    BVS     @rts                        ; both pages full
    BMI     @second
    LDX     $97
    BNE     @first
    JMP     wide_first_full
@first:
    JMP     wide_draw_first
@second:
    LDX     WV_X2
    JMP     wide_draw_second
@rts:
    RTS

    DRAW_LOOP OAM, WIDE_SPRHI, $97, wide_first_full, wide_draw_first, wide_first_next
wide_first_full:
    STX     $97                         ; 0: the console's page full, as the game has it
    LDA     #$80                        ; on to the second
    STA     WV_PAGE
    LDX     #$00
    STX     WV_X2
    JMP     wide_second_next

    DRAW_LOOP EXTRA_OAM, EXTRA_SPRHI, WV_X2, wide_second_full, wide_draw_second, wide_second_next
wide_second_full:
    LDA     #$C0                        ; both full: the rest are left out
    STA     WV_PAGE
    RTS

; ---------------------------------------------------------------------------- ;
; The frame's sprite clear (in place of JSR $C267 at $DBC7, the gameplay loop's, and $DB57, the
; pause's): the extension's settings, the game's clear, then the second page and every high
; byte and flag cleared (the pages are rebuilt together), back to the first page.
wide_clear_oam:
    JSR     wide_settings
    JSR     CLEAR_OAM
    LDX     #$00
@both:
    LDA     #$00
    STA     WIDE_SPRHI,x
    STA     WIDE_SPRHI+1,x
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
    STX     WV_X2
    STX     WV_TINTED
    RTS

; ---------------------------------------------------------------------------- ;
; Spawning from the level list.

; The window (bank 6 $AEA5, in place of $01:$00 = camera, $03:$02 = camera + 255): from
; camera - M (0 at least) to camera + 255 + M.
wide_spawn_window:
    SEC
    LDA     CAM_LO
    SBC     WV_MOBJ
    STA     $00
    LDA     CAM_HI
    SBC     #$00
    STA     $01
    BCS     @right
    LDA     #$00
    STA     $00
    STA     $01
@right:
    CLC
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
    RTS

; An entry spawns (bank 6 $AF66, in place of TYA / STA $07F0,X; X the slot, Y the entry): it
; sleeps when it spawns off the original screen (option). Y kept. Whether it is an enemy (its
; contact flags, $07D0 bits 4-6, set later by the spawn) is judged when it would run.
wide_spawned:
    TYA
    STA     OBJ_ENTRY,x
    LDA     #$00
    STA     WV_DORMANT,x
    LDA     WV_FREEZE_ON
    BEQ     @rts
    SEC                                 ; the entry's x - camera: off the original screen?
    LDA     (LIST_XLO),y
    SBC     CAM_LO
    LDA     (LIST_XHI),y
    SBC     CAM_HI
    BEQ     @rts
    INY
    TYA
    STA     WV_DORMANT,x
    DEY
@rts:
    RTS

; A slot for an entry (bank 6 $AF61, in place of JSR $F7BE: X a free slot, carry set when
; none). With margin_reserve (the game passes an entry it finds no slot for, until the camera
; comes back): an entry in a margin is made only while two of the 15 slots are free, else it
; waits (the scan stops at it, from the routine's caller, to go on next frame), keeping a slot
; for the entries that reach the original screen; one that reaches the original screen when the
; slots are all taken gets the slot of the list's object farthest in the margin behind (the side
; the camera moves away from), which the game makes again when it comes back, as after its own
; removal. Y kept.
wide_slot:
    LDA     WV_MOBJ
    BEQ     @game
    SEC                                 ; the entry on the original screen?
    LDA     (LIST_XLO),y
    SBC     CAM_LO
    LDA     (LIST_XHI),y
    SBC     CAM_HI
    BEQ     @screen
    LDA     #$00                        ; in a margin: two slots free?
    STA     WV_T0
    LDX     #$0F
@count:
    LDA     OBJ_STATE,x
    BMI     @taken
    INC     WV_T0
@taken:
    DEX
    BNE     @count
    LDA     WV_T0
    CMP     #$02
    BCS     @game
    STY     WV_SY                       ; the reserve with room: made in slot 15 lent, then kept
    JSR     reserve_room                ; in the reserve (wide_spawn_one)
    LDY     WV_SY
    BCC     @wait
    JSR     lend_fifteen
    LDA     #$01
    STA     WV_TORES
    LDX     #$0F
    CLC
    RTS
@wait:
    JMP     wide_wait
@game:
    JMP     FREE_SLOT
@screen:
    JSR     FREE_SLOT
    BCS     @full
    RTS
@full:
    LDA     #$00                        ; the farthest: WV_T2 its slot, WV_T3:WV_T1 its distance
    STA     WV_T2
    STA     WV_T1
    STA     WV_T3
    LDX     #$0F
@scan:
    LDA     OBJ_STATE,x
    BPL     @next
    LDA     OBJ_ENTRY,x
    CMP     #$FF
    BEQ     @next
    JSR     wide_screen_x
    LDA     SCAN_DIRECTION              ; bit 0: the camera goes right, the left margin behind
    LSR     A
    BCC     @right
    LDA     WV_SH                       ; behind on the left: x < 0, distance -x
    BPL     @next
    SEC
    LDA     #$00
    SBC     WV_SL
    STA     WV_T0
    LDA     #$00
    SBC     WV_SH
    JMP     @compare
@right:
    LDA     WV_SH                       ; behind on the right: x >= 256, distance x - 256
    BMI     @next
    BEQ     @next
    LDA     WV_SL
    STA     WV_T0
    LDA     WV_SH
    SEC
    SBC     #$01
@compare:
    STA     WV_SH                       ; (the distance's high byte, kept there)
    CMP     WV_T3                       ; farther than the best so far?
    BCC     @next
    BNE     @take
    LDA     WV_T0
    CMP     WV_T1
    BCC     @next
@take:
    LDA     WV_T0
    STA     WV_T1
    LDA     WV_SH
    STA     WV_T3
    STX     WV_T2
@next:
    DEX
    BNE     @scan
    LDX     WV_T2
    BEQ     @none
    STY     WV_SY
    JSR     to_reserve                  ; into the reserve while it has room, else removed as
    LDY     WV_SY                       ; the game removes an object
    LDX     WV_T2
    LDA     #$00
    STA     OBJ_FLAGS,x
    STA     OBJ_STATE,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    CLC
    RTS
@none:
    SEC
    RTS

; An entry of a margin waits: out of the spawn ($AF2B), of wide_spawn_one and of the scan that
; called it, without the scan's step past the entry (right: $AF0E, on to $AF15; left: $AED5, on
; to $AEDC).
wide_wait:
    PLA                                 ; wide_slot's return
    PLA
    PLA                                 ; the spawn's, into wide_spawn_one
    PLA
    PLA                                 ; wide_spawn_one's: which scan
    CMP     #$10
    BEQ     @right
    CMP     #$D7
    BEQ     @left
    TAX                                 ; another caller: the game's failure (back to it)
    PLA
    PHA
    TXA
    PHA
    SEC
    RTS
@right:
    PLA
    JMP     SCAN_RIGHT_DONE
@left:
    PLA
    JMP     SCAN_LEFT_DONE

; The AI loop (bank 6 $8008, in place of LDA $0700,X, BPL after it skipping the slot): an enemy
; asleep skips its frame (A = 0) while off the original screen and not hit; on it, or hit, it
; wakes up.
wide_think:
    LDA     OBJ_STATE,x
    BPL     @rts
    JSR     wide_asleep
    BEQ     @run
    LDA     OBJ_CONTACT,x               ; not an enemy (an item, a block): awake
    AND     #$70
    BEQ     @wake
    LDA     OBJ_HIT,x
    BNE     @wake
    JSR     wide_screen_x
    BEQ     @wake                       ; on the original screen
    LDA     #$00
    RTS
@wake:
    LDA     #$00
    STA     WV_DORMANT,x
@run:
    LDA     OBJ_STATE,x
@rts:
    RTS

; The edge spawner's place (bank 6 $B14F, in place of the writes of $02/$03 to the object's x):
; made at camera + 248 + M (right edge) or camera + 8 - M (left, 0 at least), M = WV_MEDGE;
; another place (a pair's second, $02 changed) as the game has it. X the slot, kept.
wide_edge_place:
    LDA     WV_MEDGE
    BEQ     @game
    SEC                                 ; the place - camera
    LDA     $02
    SBC     CAM_LO
    CMP     #$F8
    BEQ     @right
    CMP     #$08
    BNE     @game
    SEC                                 ; left: - M
    LDA     $02
    SBC     WV_MEDGE
    STA     OBJ_X,x
    LDA     $03
    SBC     #$00
    STA     OBJ_XHI,x
    BCS     @rts
    LDA     #$00
    STA     OBJ_X,x
    STA     OBJ_XHI,x
    RTS
@right:
    CLC                                 ; right: + M
    LDA     $02
    ADC     WV_MEDGE
    STA     OBJ_X,x
    LDA     $03
    ADC     #$00
    STA     OBJ_XHI,x
@rts:
    RTS
@game:
    LDA     $02
    STA     OBJ_X,x
    LDA     $03
    STA     OBJ_XHI,x
    RTS

; ---------------------------------------------------------------------------- ;
; Distances across: |a - b| in 16 bits, $FF past 255 (the game's took the low byte, the
; difference's sign from the carry). Into A; X and Y kept.

; Scrooge to object X ($F7DA, $D23E, $D2AD, $F460: LDA $0720 / SEC / SBC $0720,X / ...).
wide_dist_player:
    SEC
    LDA     OBJ_X
    SBC     OBJ_X,x
    STA     WV_T1
    LDA     OBJ_XHI
    SBC     OBJ_XHI,x
    JMP     wide_abs

; $03:$02 to object X ($F383, $F3EC).
wide_dist_zp:
    SEC
    LDA     $02
    SBC     OBJ_X,x
    STA     WV_T1
    LDA     $03
    SBC     OBJ_XHI,x
    ; falls through

; |A:WV_T1| in 8 bits, $FF past 255.
wide_abs:
    BPL     @positive
    STA     WV_T2
    SEC
    LDA     #$00
    SBC     WV_T1
    STA     WV_T1
    LDA     #$00
    SBC     WV_T2
@positive:
    BNE     @far
    LDA     WV_T1
    RTS
@far:
    LDA     #$FF
    RTS

; A thrown object (slot $00) to object X (bank 6 $80FB, the rocks' hit test): with the rocks
; kept to 4:3, an object off the original screen is not hit.
wide_dist_hit:
    STY     WV_SAVE_Y
    LDY     $00
    LDA     OBJ_KIND,y
    LDY     WV_SAVE_Y
    CMP     #KIND_ROCK
    BNE     @distance
    LDA     WV_MWEAP
    BNE     @distance
    LDA     WV_MOBJ
    BEQ     @distance                   ; no margins: the game's test
    SEC
    LDA     OBJ_X,x
    SBC     CAM_LO
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    BEQ     @distance
    LDA     #$FF
    RTS
@distance:
    JMP     wide_dist_zp

; ---------------------------------------------------------------------------- ;
; Terrain (D350's lookup, $D3B5, in place of LDY $05 / LDA $0580,Y): the collision map holds the
; two screens of the nametable ring; a point off the original screen (an object of the margins;
; not Scrooge's) is read from the level's layout instead, as the game's column drawer ($CCBD)
; builds the map: screen ($20),($2D - $F3 + $03) of bank 4, its metatile, the metatile's 16 x 16
; tile of quadrant $04 in the tileset bank $F7, its collision bits 4-5 ($BF00), shifted to the
; quadrant's place in the map's byte. $03:$06 the point's x, $07 its y, $05 the map's index, $04
; the quadrant. X kept.
wide_terrain:
    LDA     WV_MOBJ
    BEQ     @map
    CPX     #$00
    BEQ     @map
    SEC                                 ; the point's x - camera: on the original screen?
    LDA     $06
    SBC     CAM_LO
    LDA     $03
    SBC     CAM_HI
    BNE     @layout
@map:
    LDY     $05
    LDA     $0580,y
    RTS
@layout:
    STX     WV_SAVE_X
    LDA     $03                         ; past the grid row: nothing
    CMP     GRID_WIDTH
    BCC     @row
    JMP     @empty
@row:
    LDA     GRID_INDEX
    SEC
    SBC     CAM_HI
    CLC
    ADC     $03
    TAY
    LDA     (GRID),y                    ; the screen
    CMP     #$FF
    BNE     @screen
    JMP     @empty
@screen:
    STA     WV_T0
    LDA     $08                         ; a pointer: $08/$09, kept
    PHA
    LDA     $09
    PHA
    LDA     #$00                        ; $8000 + 72 s
    STA     WV_T1
    LDA     WV_T0
    ASL     A
    ROL     WV_T1
    ASL     A
    ROL     WV_T1
    ASL     A
    ROL     WV_T1                       ; 8 s
    STA     $08
    LDA     WV_T1
    STA     $09
    LDA     WV_T0                       ; + 64 s
    STA     WV_T2
    LDA     #$00
    STA     WV_T3
    LDX     #$06
@shift:
    ASL     WV_T2
    ROL     WV_T3
    DEX
    BNE     @shift
    CLC
    LDA     $08
    ADC     WV_T2
    STA     $08
    LDA     $09
    ADC     WV_T3
    ADC     #$80
    STA     $09
    LDA     BANK                        ; the screens' bank
    PHA
    LDA     #$04
    JSR     SWITCH_BANK
    LDA     $07                         ; the metatile row (y / 32) and column (x / 32 & 7)
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    STA     WV_T2
    LDA     $06
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    STA     WV_T3
    LDA     WV_T2                       ; the metatile: 8 row + column
    ASL     A
    ASL     A
    ASL     A
    ORA     WV_T3
    TAY
    LDA     ($08),y
    STA     WV_T0
    LDA     WV_T2                       ; its page bit: byte 64 + row, bit $80 >> column
    CLC
    ADC     #$40
    TAY
    LDA     ($08),y
    LDX     WV_T3
    BEQ     @bit
@column:
    ASL     A
    DEX
    BNE     @column
@bit:
    AND     #$80                        ; the page: $B300 or $B700
    BEQ     @first
    LDA     #$B7
    BNE     @page
@first:
    LDA     #$B3
@page:
    STA     $09
    LDA     #$00                        ; + 4 m
    STA     WV_T1
    LDA     WV_T0
    ASL     A
    ROL     WV_T1
    ASL     A
    ROL     WV_T1
    STA     $08
    CLC
    LDA     $09
    ADC     WV_T1
    STA     $09
    LDA     $04
    AND     #$03
    STA     WV_Q
    LDA     TILESET                     ; the tileset's bank
    JSR     SWITCH_BANK
    LDY     WV_Q
    LDA     ($08),y                     ; the 16 x 16 tile
    TAX
    LDA     $BF00,x                     ; its collision bits
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    AND     #$03
    STA     WV_T1
    LDA     WV_T2                       ; the screen's last metatile row: its bottom half is
    CMP     #$07                        ; the next screen's top (the drawer leaves it 0)
    BNE     @restore
    LDA     WV_Q
    CMP     #$02
    BCC     @restore
    LDA     #$00
    STA     WV_T1
@restore:
    PLA                                 ; the bank back
    JSR     SWITCH_BANK
    PLA
    STA     $09
    PLA
    STA     $08
    LDA     WV_T1                       ; to the quadrant's place
    LDY     WV_Q
    BEQ     @done
@place:
    ASL     A
    ASL     A
    DEY
    BNE     @place
@done:
    LDX     WV_SAVE_X
    RTS
@empty:
    LDX     WV_SAVE_X
    LDA     #$00
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): the gameplay loop's wait ($DC26, in place of JSR $FFAC, the frame's work done)
; reports the camera $F3:$F2 to Zaxnes; when the camera moved as far as Scrooge did, its fraction
; is his ($0670). A only.
wide_smooth:
    LDA     CAM_LO
    STA     REPORT + 1
    LDA     CAM_HI
    STA     REPORT + 2
    LDA     CAM_LO                      ; the camera's move this frame
    SEC
    SBC     WV_CAM_PREV
    BEQ     @still
    STA     WV_T1
    LDA     OBJ_X                       ; Scrooge's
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
    JMP     FRAME_WAIT

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, with the objects' margin): objects past the game's 15 slots, so
; that the margins' enemies never take the slots the game's own spawns need. An entry of a
; margin finding fewer than two free slots is made by the game in slot 15 lent and kept in the
; reserve; the farthest object a spawn on the original screen needs the slot of goes to it too.
; Each frame each entry takes its turn of the AI (after the game's loop) and of the sprite pass
; (cull and sprites, after the game's) in a free slot, or slot 15 lent; on the original screen
; with a free slot it goes to that slot, the game's object from then on.

; Emptied while it is off, on another level or grid row, or when the camera jumps 64 pixels or
; more (a death, a door). From wide_settings, every frame.
reserve_check:
    LDA     WV_MOBJ
    BEQ     @off
    LDA     WIDE_OPTIONS2
    AND     #OPT2_RESERVE
@off:
    STA     WV_RES
    ORA     WV_RSANY
    BEQ     @rts
    LDA     WV_RES
    BEQ     @empty
    LDA     LEVEL
    CMP     WV_PLV
    BNE     @empty
    LDA     GRID_ROW
    CMP     WV_PROW
    BNE     @empty
    SEC
    LDA     CAM_LO
    SBC     WV_PCL
    TAY
    LDA     CAM_HI
    SBC     WV_PCH
    BEQ     @small
    CMP     #$FF
    BNE     @empty
    CPY     #$C0
    BCS     @keep
    BCC     @empty
@small:
    CPY     #$40
    BCC     @keep
@empty:
    LDX     #RS_MAX - 1
    LDA     #$00
    STA     WV_RSANY
@clear:
    STA     RS_USED,x
    DEX
    BPL     @clear
@keep:
    LDA     CAM_LO
    STA     WV_PCL
    LDA     CAM_HI
    STA     WV_PCH
    LDA     LEVEL
    STA     WV_PLV
    LDA     GRID_ROW
    STA     WV_PROW
@rts:
    RTS

; C set, Y a free entry, when the reserve has room.
reserve_room:
    LDA     WV_RES
    BEQ     @none
    LDY     #RS_MAX - 1
@look:
    LDA     RS_USED,y
    BEQ     @yes
    DEY
    BPL     @look
@none:
    CLC
    RTS
@yes:
    SEC
    RTS

; Slot X into entry WV_RI (Y), entry WV_RI into slot X.
copy_out:
    LDY     WV_RI
.repeat 16, k
    LDA     $0600 + 16 * k,x
    STA     RS_F + 16 * k,y
.endrepeat
.repeat 16, k
    LDA     $0700 + 16 * k,x
    STA     RS_F + 256 + 16 * k,y
.endrepeat
    LDA     WV_SHX,x
    STA     RS_F + 512,y
    LDA     WV_DORMANT,x
    STA     RS_F + 528,y
    RTS

copy_in:
    LDY     WV_RI
.repeat 16, k
    LDA     RS_F + 16 * k,y
    STA     $0600 + 16 * k,x
.endrepeat
.repeat 16, k
    LDA     RS_F + 256 + 16 * k,y
    STA     $0700 + 16 * k,x
.endrepeat
    LDA     RS_F + 512,y
    STA     WV_SHX,x
    LDA     RS_F + 528,y
    STA     WV_DORMANT,x
    RTS

; Slot 15 lent: its object kept aside (and cleared, the game's free slot), given back.
lend_fifteen:
    LDA     WV_LENT
    BEQ     @lend
    RTS
@lend:
.repeat 16, k
    LDA     $060F + 16 * k
    STA     WV_SAVE + k
    LDA     #$00
    STA     $060F + 16 * k
.endrepeat
.repeat 16, k
    LDA     $070F + 16 * k
    STA     WV_SAVE + 16 + k
    LDA     #$00
    STA     $070F + 16 * k
.endrepeat
    LDA     WV_SHX + 15
    STA     WV_SAVE + 32
    LDA     WV_DORMANT + 15
    STA     WV_SAVE + 33
    LDA     #$FF
    STA     OBJ_ENTRY + 15
    LDA     #$01
    STA     WV_LENT
@rts:
    RTS

back_fifteen:
    LDA     WV_LENT
    BNE     @back
    RTS
@back:
.repeat 32, k
    LDA     WV_SAVE + k
    STA     $060F + 16 * k
.endrepeat
    LDA     WV_SAVE + 32
    STA     WV_SHX + 15
    LDA     WV_SAVE + 33
    STA     WV_DORMANT + 15
    LDA     #$00
    STA     WV_LENT
@rts:
    RTS

; Object X into the reserve while it has room (C set), its slot then free.
to_reserve:
    JSR     reserve_room
    BCC     @rts
    STY     WV_RI
    LDA     #$01
    STA     RS_USED,y
    STA     WV_RSANY
    JSR     copy_out
    LDA     #$00
    STA     OBJ_STATE,x
    STA     OBJ_FLAGS,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    SEC
@rts:
    RTS

; X a free slot of 1-15 (N clear), else slot 15 lent (N set): where entry WV_RI runs.
run_slot:
    LDX     #$0F
@look:
    LDA     OBJ_STATE,x
    BPL     @free
    DEX
    BNE     @look
    JSR     lend_fifteen
    LDX     #$0F
    LDA     #$FF
    RTS
@free:
    LDA     #$00
    RTS

; After a turn in slot WV_SLOT: gone (the entry free), else back into the entry; the slot as it
; was (free, or slot 15's object back).
turn_end:
    LDX     WV_SLOT
    LDA     OBJ_STATE,x
    BMI     @alive
    LDY     WV_RI
    LDA     #$00
    STA     RS_USED,y
    BEQ     @slot
@alive:
    JSR     copy_out
@slot:
    LDX     WV_SLOT
    LDA     #$00
    STA     OBJ_STATE,x
    STA     OBJ_FLAGS,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    JMP     back_fifteen

; An entry spawned (bank 6 $AED5 and $AF0E, in place of JSR $AF2B): made in slot 15 lent for
; the reserve (wide_slot), it goes there and slot 15 is given back. Y kept.
wide_spawn_one:
    JSR     SPAWN_ENTRY
    LDA     WV_TORES
    BEQ     @rts
    LDA     #$00
    STA     WV_TORES
    STY     WV_SAVE_Y
    LDX     #$0F
    LDA     OBJ_STATE,x                 ; made (the slot's test passed it)
    BPL     @back
    JSR     reserve_room
    STY     WV_RI
    LDA     #$01
    STA     RS_USED,y
    STA     WV_RSANY
    LDX     #$0F
    JSR     copy_out
@back:
    LDX     #$0F
    LDA     #$00
    STA     OBJ_STATE,x
    STA     OBJ_FLAGS,x
    JSR     back_fifteen
    LDY     WV_SAVE_Y
@rts:
    RTS

; The level list's spawn's search of a live object of the entry (bank 6 $AF4F, in place of
; LDX #$0F / TYA): an entry alive in the reserve is alive, nothing made (out of $AF2B).
wide_dup:
    LDA     WV_RES
    BEQ     @game
    TYA
    LDX     #RS_MAX - 1
@look:
    LDA     RS_USED,x
    BEQ     @next
    TYA
    CMP     RS_ENTRY,x
    BEQ     @alive
@next:
    DEX
    BPL     @look
@game:
    LDX     #$0F
    TYA
    RTS
@alive:
    PLA                                 ; out of the spawn
    PLA
    RTS

; The AI (the gameplay loop's JSR $8000 of bank 6, $DB78): the game's loop, then each entry's
; turn in its slot (the game's dispatch for that slot alone, asleep as the game's); on the
; original screen with a free slot it stays there, the game's object.
wide_ai:
    JSR     $8000
    LDA     WV_RES
    BNE     @on
    RTS
@on:
    LDA     $4A
    STA     WV_SV4A
    LDA     #$00
    STA     WV_RI
@entry:
    LDY     WV_RI
    LDA     RS_USED,y
    BEQ     @next
    JSR     run_slot
    STX     WV_SLOT
    JSR     copy_in
    LDX     WV_SLOT
    STX     $4A
    JSR     ai_one
    LDX     WV_SLOT
    LDA     OBJ_STATE,x
    BPL     @gone
    JSR     wide_screen_x               ; on the original screen: to a free slot
    BNE     @gone
    LDA     WV_LENT
    BNE     @hand
    LDY     WV_RI                       ; in a free slot already: it stays
    LDA     #$00
    STA     RS_USED,y
    BEQ     @next
@hand:
    JSR     free_other
    BCS     @free
    JSR     farthest_off                ; none free: the farthest object off the original
    BEQ     @gone                       ; screen (slots 1-14) takes the entry's place in the
    STX     WV_HAND                     ; reserve, the entry its slot
    JSR     copy_out
    LDX     WV_HAND
    JSR     fifteen_to
    LDX     WV_SLOT
    LDA     #$00
    STA     OBJ_STATE,x
    STA     OBJ_FLAGS,x
    JSR     back_fifteen
    JMP     @next
@free:
    LDX     WV_SLOT                     ; slot 15's column into slot WV_HAND
    JSR     copy_out
    LDX     WV_HAND
    JSR     copy_in
    LDY     WV_RI
    LDA     #$00
    STA     RS_USED,y
    LDX     WV_SLOT
    STA     OBJ_STATE,x
    STA     OBJ_FLAGS,x
    JSR     back_fifteen
    JMP     @next
@gone:
    JSR     turn_end
@next:
    INC     WV_RI
    LDA     WV_RI
    CMP     #RS_MAX
    BCS     @done
    JMP     @entry
@done:
    LDA     WV_SV4A
    STA     $4A
    RTS

; Slot X's AI routine, as the loop dispatches it (wide_think: asleep, nothing), back here.
ai_one:
    JSR     wide_think
    BPL     @rts
    LDY     OBJ_KIND,x
    LDA     AI_LOW,y
    STA     $00
    LDA     AI_HIGH,y
    STA     $01
    LDA     #>(@rts - 1)
    PHA
    LDA     #<(@rts - 1)
    PHA
    JMP     ($0000)
@rts:
    RTS

; X the object of the level list in slots 1-14 farthest off the original screen (Z clear), or
; X = 0 (Z set): none off it.
farthest_off:
    LDA     #$00
    STA     WV_T2
    STA     WV_T1
    STA     WV_T3
    LDX     #$0E
@scan:
    LDA     OBJ_STATE,x
    BPL     @next
    LDA     OBJ_ENTRY,x
    CMP     #$FF
    BEQ     @next
    JSR     wide_screen_x
    BEQ     @next                       ; on the original screen
    BPL     @right
    SEC                                 ; left: distance -x
    LDA     #$00
    SBC     WV_SL
    STA     WV_T0
    LDA     #$00
    SBC     WV_SH
    JMP     @compare
@right:
    LDA     WV_SL                       ; right: distance x - 256
    STA     WV_T0
    LDA     WV_SH
    SEC
    SBC     #$01
@compare:
    STA     WV_SH
    CMP     WV_T3
    BCC     @next
    BNE     @take
    LDA     WV_T0
    CMP     WV_T1
    BCC     @next
@take:
    LDA     WV_T0
    STA     WV_T1
    LDA     WV_SH
    STA     WV_T3
    STX     WV_T2
@next:
    DEX
    BNE     @scan
    LDX     WV_T2
    RTS

; Slot 15's column into slot X.
fifteen_to:
.repeat 32, k
    LDA     $060F + 16 * k
    STA     $0600 + 16 * k,x
.endrepeat
    LDA     WV_SHX + 15
    STA     WV_SHX,x
    LDA     WV_DORMANT + 15
    STA     WV_DORMANT,x
    RTS

; C set, WV_HAND a free slot of 1-14, when there is one (slot 15 lent).
free_other:
    LDX     #$0E
@look:
    LDA     OBJ_STATE,x
    BPL     @free
    DEX
    BNE     @look
    CLC
    RTS
@free:
    STX     WV_HAND
    SEC
    RTS

; The sprites (the gameplay and pause loops' JSR $8000 of bank 5): the game's pass, then each
; entry's cull and sprites in its slot ($80BE, $96 the slot), back into the entry (the cull may
; remove it).
wide_sprites:
    JSR     $8000
    LDA     WV_RES
    BEQ     @rts
    LDA     $96
    STA     WV_SV96
    LDA     #$00
    STA     WV_RI
@entry:
    LDY     WV_RI
    LDA     RS_USED,y
    BEQ     @next
    JSR     run_slot
    STX     WV_SLOT
    JSR     copy_in
    LDX     WV_SLOT
    STX     $96
    LDA     OBJ_STATE,x
    BPL     @end
    LDA     OBJ_FLAGS,x
    CMP     #$FF
    BEQ     @end
    JSR     SPRITES_ONE
@end:
    JSR     turn_end
@next:
    INC     WV_RI
    LDA     WV_RI
    CMP     #RS_MAX
    BCC     @entry
    LDA     WV_SV96
    STA     $96
@rts:
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the DuckTales (USA) widescreen hack pack.

Usage: python -I tools/build.py <DuckTales (USA).nes, (Europe) or Wanpaku Duck Yume Bouken (Japan)>
           --pack <out.zxpk> [--ntsc]

src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000, the zone
fantôme Zaxnes shows to instruction fetches only from power-on (the code reads no data of its
own), the extension's registers and RAM at $3000-$3FFF (widescreen MMC5: $5000-$5FFF left to the
cartridge). The pack (format 2) is written by Zaxnes' shared builder (tools/hackpack.py of
Zaxnes, its folder in the environment variable ZAXNES_TOOLS): the hooks as a 16 KiB bank and a CPU
address each, checked by Zaxnes before it applies them, the ROM keeping its size. The widescreen
is in two groups: "core" (Base: the sprites, their 16-bit x and the second page) and "enemies"
(needing it: the objects' life, spawns, sleep, terrain and distances in the margins), with checks
of the game's code the hack relies on (CHECKS). "invincible" and "smooth_scroll" are components
of their own, applied while their option is on, with or without the widescreen.

From the European ROM, its pack (PAL; with --ntsc the same pack for the ROMs of that code whose
header says NTSC): the same code and the same places but five in the fixed bank (`europe_place`:
the gameplay loop's three calls 20 bytes earlier, the hurt routine's 20 bytes earlier, calling
$EB4A). From the Japanese ROM (Wanpaku Duck Yume Bouken), its pack: -D JAPAN (three routines the
code calls elsewhere) and its own places (`JAPAN_PLACES`): the same engine, its fixed bank's code
moved.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xEFB09075
EUROPE_CRC = 0xD029F841         # DuckTales (Europe): five fixed-bank places moved; a pack, PAL
JAPAN_CRC = 0xDCB7C0A1          # Wanpaku Duck Yume Bouken (Japan): the fixed bank's code moved
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
FIXED = 7
PACK_START = 0x2000             # the pack's code: the zone fantôme
PACK_SIZE = 0x1000              # its code half ($3000-$3FFF holds the extension)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


# The four distances of the 16-bit difference whose low byte the game keeps: the place, its
# original bytes, the routine and the address after the absolute value.
DIST_PLAYER = 'ad 20 07 38 fd 20 07 48 ad 30 07 fd 30 07 68 b0 04 49 ff 69 01'
DIST_ZP = 'a5 02 38 fd 20 07 48 a5 03 fd 30 07 68 b0 04 49 ff 69 01'


def europe_place(bank, address, original):
    """DuckTales (Europe): the gameplay loop ($DB57, $DBC7, $DC26) and the hurt state's call
    ($EB22, to $EB4A there) 20 bytes earlier; every other place where the USA's is."""
    if bank == FIXED and 0xDB40 <= address < 0xDC40:
        return address - 0x14, original
    if bank == FIXED and address == 0xEB22:
        return 0xEB0E, '20 4a eb'
    return address, original


# Wanpaku Duck Yume Bouken (Japan): the places that moved, (bank, USA address): (its address, its
# original bytes when they differ). Found by the bytes around each place; the code there is the
# USA's but its operands.
JAPAN_PLACES = {
    (FIXED, 0xDBC7): (0xDAD9, '20 74 c2'), (FIXED, 0xDB57): (0xDA6E, '20 74 c2'),
    (6, 0xAF61): (0xAF61, '20 06 f7'), (FIXED, 0xD3B5): (0xD3F3, None),
    (FIXED, 0xF7DA): (0xF722, None), (FIXED, 0xD23E): (0xD27C, None),
    (FIXED, 0xD2AD): (0xD2EB, None), (FIXED, 0xF460): (0xF3A8, None),
    (FIXED, 0xF383): (0xF2CB, None), (FIXED, 0xF3EC): (0xF334, None),
    (FIXED, 0xEB22): (0xEA2F, '20 6b ea'), (FIXED, 0xDC26): (0xDB38, None),
    (FIXED, 0xDB78): (0xDA8A, None), (FIXED, 0xDBCF): (0xDAE1, None), (FIXED, 0xDB5F): (0xDA71, None),
    # Checks.
    (FIXED, 0xC267): (0xC274, None), (FIXED, 0xFFDE): (0xFFD4, None),
    (FIXED, 0xF7BE): (0xF706, None), (FIXED, 0xD350): (0xD38E, None),
    (FIXED, 0xC7B0): (0xC7EE, None),
}


def japan_place(bank, address, original):
    """Wanpaku Duck Yume Bouken (Japan): the place of a USA hook or check."""
    moved, bytes_there = JAPAN_PLACES.get((bank, address), (address, None))
    return moved, bytes_there or original


def place_for(build):
    return {'europe': europe_place, 'japan': japan_place}.get(
        build, lambda bank, address, original: (address, original))


def hooks(sym, build='usa'):
    """The patches: (group, bank, address, original bytes, new bytes); bank 7 is the fixed one.
    `new` may be a function of the hook's address in the build (a JMP past the replaced code)."""
    out = []
    place = place_for(build)

    def put(group, bank, address, original, new):
        address, original = place(bank, address, original)
        if callable(new):
            new = new(address)
        out.append((group, bank, address, bytes.fromhex(original), bytes(new)))

    # Sprites: the cull's screen x (BEQ $8106, the object on the screen, else the game's test at
    # $80D5), the sprite loop, the frame's sprite clear (gameplay, pause).
    put('core', 5, 0x80C5, 'bd 20 07 38 e5 f2 9d 50 06 bd 30 07 e5 f3 f0 31',
        jsr(sym['wide_cull']) + bytes([0xF0, 0x3C]) + jmp(0x80D5))
    put('core', 5, 0x81DD, 'a6 97 f0 51', jmp(sym['wide_draw']))
    put('core', FIXED, 0xDBC7, '20 67 c2', jsr(sym['wide_clear_oam']))
    put('core', FIXED, 0xDB57, '20 67 c2', jsr(sym['wide_clear_oam']))
    # The objects in the margins: the level list's window, an entry spawned, the AI loop (sleep),
    # the edge spawner's place, the terrain off the screen.
    put('enemies', 6, 0xAEA5, '18 a5 f2 85 00 69 ff 85 02 a5 f3 85 01 69 00 85 03',
        jsr(sym['wide_spawn_window']))
    put('enemies', 6, 0xAF61, '20 be f7', jsr(sym['wide_slot']))
    put('enemies', 6, 0xAF66, '98 9d f0 07', jsr(sym['wide_spawned']))
    put('enemies', 6, 0x8008, 'bd 00 07', jsr(sym['wide_think']))
    put('enemies', 6, 0xB14F, 'a5 02 9d 20 07 a5 03 9d 30 07', jsr(sym['wide_edge_place']))
    put('enemies', FIXED, 0xD3B5, 'a4 05 b9 80 05', jsr(sym['wide_terrain']))
    # The reserve (margin_reserve): an entry made for it, the spawn's search of a live object,
    # the AI and the sprites (gameplay, pause) of its entries after the game's loops.
    put('enemies', 6, 0xAED5, '20 2b af', jsr(sym['wide_spawn_one']))
    put('enemies', 6, 0xAF0E, '20 2b af', jsr(sym['wide_spawn_one']))
    put('enemies', 6, 0xAF4F, 'a2 0f 98', jsr(sym['wide_dup']))
    put('enemies', FIXED, 0xDB78, '20 00 80', jsr(sym['wide_ai']))
    put('enemies', FIXED, 0xDBCF, '20 00 80', jsr(sym['wide_sprites']))
    put('enemies', FIXED, 0xDB5F, '20 00 80', jsr(sym['wide_sprites']))
    # The distances across, in 16 bits.
    put('enemies', FIXED, 0xF7DA, 'ad 20 07', jmp(sym['wide_dist_player']))
    for address in (0xD23E, 0xD2AD, 0xF460):
        put('enemies', FIXED, address, DIST_PLAYER,
            lambda at: jsr(sym['wide_dist_player']) + jmp(at + 21))
    for address in (0xF383, 0xF3EC):
        put('enemies', FIXED, address, DIST_ZP,
            lambda at: jsr(sym['wide_dist_zp']) + jmp(at + 19))
    put('enemies', 6, 0x80FB, DIST_ZP, lambda at: jsr(sym['wide_dist_hit']) + jmp(at + 19))
    # Invincibility: the hurt state's loss of a hit point ($EB5E) left out.
    put('invincible', FIXED, 0xEB22, '20 5e eb', bytes([0xEA, 0xEA, 0xEA]))
    # The gameplay loop's wait: the camera reported (smooth scrolling).
    put('smooth_scroll', FIXED, 0xDC26, '20 ac ff', jsr(sym['wide_smooth']))
    return out


# The game's code the hack's code relies on, by group: (bank, address, length), checked by Zaxnes
# to be the reference ROM's bytes. Core: the sprite clear wide_clear_oam calls, the sprite list
# set-up the sprite loop takes over ($81B3-$81DC: $02, $04, $05, $07, $10, $11). Enemies: the
# bank switch (wide_terrain), the terrain lookup's set-up ($D350-$D3B4: $03-$07), the grid's
# pointer and width ($C7B0), the level list's pointers ($AE20), the edge spawner's places
# ($B0C6, $B0FF).
CHECKS = {
    'core': [(FIXED, 0xC267, 18), (5, 0x81B3, 0x2A)],
    'enemies': [(FIXED, 0xFFDE, 7), (FIXED, 0xF7BE, 0x0E), (FIXED, 0xD350, 0x65), (FIXED, 0xC7B0, 0x15),
                (6, 0xAE20, 0x35), (6, 0xB0C6, 0x0F), (6, 0xB0FF, 0x06),
                (6, 0x8000, 0xB2), (6, 0xAF2B, 0x24), (5, 0x8067, 0x57)],
    'smooth_scroll': [(FIXED, 0xFFAC, 0x0C)],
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
    subprocess.run(tool('ca65') + ['-g'] + [flag for symbol in defines for flag in ('-D', symbol)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)],
                   check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out, crc=SOURCE_CRC, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    build = {EUROPE_CRC: 'europe', JAPAN_CRC: 'japan'}.get(crc, 'usa')
    code, sym = assemble(['JAPAN'] if build == 'japan' else [])
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    europe = build == 'europe'
    name = {'europe': 'DuckTales (Europe)' + (' (NTSC)' if ntsc else ''),
            'japan': 'Wanpaku Duck Yume Bouken (Japan)'}.get(build, 'DuckTales (USA)')
    result = hackpack.Pack(f'{name} widescreen', code[:used],
                           region='pal' if europe and not ntsc else 'ntsc', mappers=(2,))
    widescreen = result.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'invincible': result.component('invincible').group('invincible', label='Invincible',
                                                           label_fr='Invincible'),
        'smooth_scroll': result.component('smooth_scroll').group(
            'smooth_scroll', label='Smooth scrolling (from game RAM)',
            label_fr='Défilement lissé (RAM du jeu)'),
    }
    place = place_for(build)
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(bank, place(bank, address, '')[0], length)
    for group, bank, address, original, new in hooks(sym, build):
        groups[group].hook(bank, address, original, new)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_SIZE)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({sym["wide_end"] - PACK_START} of code), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    if len(sys.argv) < 4 or sys.argv[2] != '--pack':
        sys.exit(__doc__)
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:])
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE_CRC, JAPAN_CRC), 'not DuckTales (USA), (Europe) or (Japan)'
    pack(data, sys.argv[3], crc, '--ntsc' in sys.argv[4:])


if __name__ == '__main__':
    main()
```
