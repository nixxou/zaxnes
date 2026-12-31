# Super Mario Bros. 3 (USA) (Rev 1): the widescreen hack

This document describes completely the modification of *Super Mario Bros. 3 (USA) (Rev 1)* that
Zaxnes ships as a built-in patch (advanced mode). The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces: with them the ROM can be
rebuilt identically.

The background of the margins is not the hack's work: the emulator's Super Mario Bros. 3 margin
decoder reads the level's tile map in PRG-RAM (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it also widens the
unpatched game, which is the simple mode. The hack does the objects: enemies created, kept and
shown in the margins, and the options.

The disassembly used to study the game (captainsouthbird/smb3, which builds this ROM byte for
byte) has no licence: nothing of it is copied here, the names of the game's routines and
variables below are only its labels, to find them.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Super Mario Bros. 3 (USA) (Rev 1)*, MMC3, 256 KiB PRG (32 banks of 8 KiB; in the game's PRG mode bank 30 is fixed at `$8000` and bank 31 at `$E000`, `$A000` and `$C000` switch), 128 KiB CHR-ROM, 8 KiB PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `2E6301ED` |
| Target data | CRC-32 `170CF4A6` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | 128 bytes at `$E240` of bank 31 (the `$FF` padding before a DMC sample), 2 KiB at `$1600`-`$1DFF` of bank 25 (its empty end), hooks in banks 0, 3, 4, 5, 24, 30 and 31; size and layout unchanged |
| Patch | `smb3-usa-rev1-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header |

The ROM keeps its size: MMC3 fixes the last banks, and Zaxnes' savestates keep the cartridge's bank
windows as offsets, so a larger PRG-ROM would move the fixed banks under a state of the unpatched
game. A state made without the hack restores with it as it is.

---

**Hack pack.** Zaxnes ships this hack as hack packs (`tools/build.py <rom> --pack <out.zxpk>`,
with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md`
7.1), one per build whose code moved, all from this source: `smb3-usa-rev1-widescreen.zxpk` (which
the first USA revision takes by its bytes), `smb3-japan-rev1-widescreen.zxpk` and
`smb3-japan-widescreen.zxpk` (`-D JAPAN`: the end of the frame's work, `$96E5`, 15 bytes earlier,
Mario's screen limit in bank 8, `$B1CE`-`$B213`, 23 bytes earlier, and the JSR the special objects'
hooks replace going to `$DD15`; the first revision's 1P/2P menu 39 bytes earlier still), and
`smb3-europe-widescreen.zxpk` (`-D EUROPE`: those two places 7 bytes earlier; PAL) with
`smb3-europe-ntsc-widescreen.zxpk`, the same for the ROMs of the European code whose header says
NTSC (`--ntsc`). The packs are format 2, written by Zaxnes' shared builder (`hackpack.py`): MMC3 and
MMC5, each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked and
applied by Zaxnes; the ROM keeps its size (nothing written in its free space). `src/wide.s` is
assembled with `-D PACK` for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches
only from power-on, the extension unlocked (the code reads no data of its own); its registers and
RAM are at `$3000`-`$3FFF` (widescreen MMC5: `$5000`-`$5FFF` stays the cartridge's), no FIXED code
and no window. The pack leaves the game's NMI alone: the extension's settings are made at the start
of `wide_frame_end`, at the end of the frame's work. The widescreen is in three groups: "core"
(Base: the objects' visibility and sprites, their high bytes, the special objects made only from
the original screen), "enemies" (Enemies in the margins, needing it: created and deleted as far out
as the margin; the enemies the pass ahead made asleep, and grey, with those options; the Spike
Cheeps and Parabeetles made at the wide view's edges with that one; a slot kept free for the
game's own column with that one) and "mario" (Mario in the margins, needing it: his limit on the screen, the edges of
a screen that scrolls by itself, the crush test, his fireballs and hammers to the wide view's
edges), with checks of the game's code the hack relies
on: Object_DetermineHorzVis's width from the object's group, the loop `wide_horz_vis` stands for
and the widths it reads (`$D79E`, `$D7BD`, `$D792` of bank 0); the look-ahead tables and the start
of Level_ObjectsSpawnByScroll, where `wide_spawn_ahead` goes on, and the deletion limits (`$B832`,
`$B847` of bank 5, `$D3CC`), Object_DoNormal and Object_DoHaltedAction, where `wide_normal` goes
(`$D50E`, `$D520`); where `wide_player_limit` and `wide_ascroll_edge` go on (`$B1D2`,
`$B1FC`, `$B208` of bank 8, `$BCCA`-`$BCF3` of bank 9), and the projectiles' code the hooks of bank 7
go on with (its BGE and `ADC #-8 / STA $0D` after the removal test, the hit test's width compare,
the tile fetch after the screen's high byte; bank 7 is 4 bytes earlier in both Japanese builds). The testing aids are components of their
own, on with or without the widescreen: "smooth_scroll" (the camera reported from the game's RAM,
`GraphicsBuf_Prep_And_WaitVSync`'s `LDA #1 / STA $1C` at `$96F3` of bank 30, 15 bytes earlier in
Japan and 7 in Europe, made `JSR wide_smooth`; its code is the window's), and, without code, "level_select" makes the title's dead test of
the second controller's A+B (`$AC35` of bank 24) `LDA $18 / AND #$40 / BEQ / LDA #7 / STA $DE` (B:
the debug menu), "invincible" the hurt test's `ORA $7CFF` (`$D9E4` of bank 0) `ORA #1`. Over the
1077 ROMs of the game tried, 910 take a whole pack (the European translations and the Dutch one
labelled USA by the European NTSC pack); most of the others lose the core to ROM hacks that rework
bank 0 or the end of the frame's work (a Portuguese translation moves it 4 bytes). The BPS patch
described here is kept to compare.

## 2. The extension and the code's place

The game's NMI (`IntNMI`, `$F486`) saves the registers and jumps to `$9F40`; the hook at `$F496`
jumps to `fixed_nmi` (bank 31, `$E240`) instead. It unlocks the extension when `$5000` does not read
`$57` (`$57 $49 $44 $45` to `$5000`, then checks `$5000` again; without the extension it goes straight
on with the game), opens the PRG window on 16 KiB bank 12 from page `$36` (`$5008 = $8C`, `$5009 =
$36`: bank 25's `$1600` at `$5800`), calls `wide_nmi` there and goes on to `$9F40`. Every other
routine of the hack is in the window, which shows the same code whatever the game maps at `$8000`-
`$FFFF`.

`wide_nmi`, each frame: `M = min($5002, 248)` (`WV_M`), `$5003 = M`, `$5004 = $5005 = 0` (no
nametable columns: the decoder draws the background), `$5007 = $02` (sprites free of those extents),
`M16` = M rounded up to 16 pixels (16-bit, `WV_M16`), `$5006 = 255` with the option "No slowdown"
(`$500A` bit 2), else 0.

Variables (extension RAM): `WV_M $5200`, scratch `WV_T0 $5201` / `WV_T1 $5202`, an object's
screen x + 8 `WV_EST $5203`/`$5204`, `WV_COUNT $5205`, `WV_M16 $5206`/`$5207`, `WV_DEL_HI $5208`,
the sprite block the game gave each object this frame `WV_SPR_BASE $5210 + slot`, X saved
`WV_SAVE_X $5209`, the object that drew each sprite this frame `WV_OWNER $5240 + sprite` (slot + 1,
0 for none), the creation pass ahead `WV_AHEAD $520A` and the game's column meanwhile
`WV_ORIG $520B`/`$520C`, Mario's right limit on the screen `WV_RIGHT $520D`/`$520E` and the
level end's `WV_END $5218`/`$5219`;
the trace build adds the lag counters at `$57F0`.

---

## 3. What the game does, and what changes

Objects: 8 slots (0-4 the level's enemies, 5-7 special ones), x `$91 + slot` / `$76 + slot`, y
`$A3` / `$88`, state `$0661` (0 empty, 1 initialising). Each frame an object gets the six sprites at
`Object_SprRAM` (`$058F + slot`), one of `$40`, `$58`, `$70`, `$88`, `$A0`, `$B8`, `$D0`, `$E8`
(turning every frame against flicker); the draw routines write x = 8-bit screen x + offset, and leave
out the 8-pixel columns marked off the screen in `Objects_SprHVis` (`$0651 + slot`). Camera
`$12:$FD`.

| Game routine | Original | Hack |
|---|---|---|
| horizontal visibility (`Object_DetermineHorzVisY`, `$D7B8`, bank 0) | a column is off the screen unless its x starts within `[0, 256)` | within `[-M, 256 + M)` (`wide_horz_vis`; as the game, Temp_Var15/16 keep the first column's x) |
| sprite block of an object (`Objects_HandleScrollAndUpdate`, `$C9BC`, bank 0) | `Object_SprRAM = SprRamOffsets[slot + Counter_7to0]`; a troopa then adds 8 to it and draws its head tip and wing in the two sprites below | the same, also kept in `WV_SPR_BASE` (`wide_spr_base`) |
| end of the frame's work (`GraphicsBuf_Prep_And_WaitVSync`, `$96E5`, bank 30; the next NMI's OAM DMA follows) | | the high byte of the x of each of the six sprites of every object in a normal state: the instance of its 8-bit x nearest the object's screen x + 8, to `$5100 + OAM offset` (`wide_frame_end`; not on the world map). The six from `WV_SPR_BASE` when `Object_SprRAM` is it or 8 more, else from `Object_SprRAM`; then every sprite `WV_OWNER` names, from its object (the end-of-level card draws in a block of its own), the table cleared as it is read |
| sprite writers (`Object_Draw16x16Sprite`, `$D680`, two 8 x 16 sprites from `Sprite_RAM + Y`; `Object_Draw24x16Sprite`, `$D6C7`, three) | | the object being drawn (`SlotIndexBackup`) noted in `WV_OWNER` for those sprites (`wide_own2`, `wide_own3`) |
| creation as the screen scrolls (`Level_ObjectsSpawnByScroll`, called at `$B82E`, bank 5) | the level's objects are created when the column 16 pixels past the right edge (scrolling right) or 32 past the left one is exactly on them | run twice (`wide_spawn_twice`): first a pass ahead, `M16` further (`wide_spawn_ahead`, `$B838`), which creates the objects not created yet in the columns it went past since the frame before (`wide_swept`, `wide_spawn_test`, `$B884`), the column alone when the screen turned round; when the camera moved further than 32 pixels (an area's start, a pipe), between the game's column and that one, as what an area starts with in between (an end-of-level card after a pipe) would otherwise never meet a column that starts past it. Before 2026-12-21 the whole band was taken every frame: the screen turning, an enemy was made at once inside the margin (a Goomba 46-50 pixels into the left one, owner's movie). Then the game's own pass, as the game. An enemy the pass ahead finds no slot for (all five busy but the one kept, `margin_reserve`) is made by the game's own pass at its column, 16 or 32 pixels past the screen's edge: it shows up inside the margin. An object already created is not created again |
| deletion off the screen (`Object_DeleteOffScreen`, `$D40F` and `$D41E`, bank 0) | an object off the screen goes past `+$120`/`-$30` (`+$180`/`-$80`, `+$140`/`-$50` for some) of the camera | `M16` further (`wide_delete_low`, `wide_delete_high`): one created there would otherwise go at once. An object within the wide view has no column off the screen, so the game's test does not even start |
| creation of a special object by an object (`SpecialObj_FindEmptyAbort`, `$C454`; the Lava Lotus, `$B0C1`; the Hammer Bro, `$A5E6`) | none while the object is off the screen | the same with the original screen (`wide_original_offscreen`, `wide_original_hoffscreen`): special objects (hammers, fireballs, boomerangs) have an 8-bit x relative to the screen, one thrown from a margin would show and hit 256 pixels away |

Mario:

| Game routine | Original | Hack |
|---|---|---|
| Mario's limits on the screen (`PRG008_B1CE`, bank 8) | his sprite x held within 16-232 (the camera following him, this matters at the level's ends) | moving right, within 232 + M of the screen's left edge (16-bit), never past the level's last screen's 232 (`wide_player_limit`); the left limit as the game |
| Mario and a screen that scrolls by itself (`AScroll_MovePlayer`, `PRG009_BCC0`, bank 9) | under 16 or from 224 on, moving into that edge, he gets the screen's speed: a wall at the original right edge in the middle of the wide view (1-4, the airships) | the right edge at 224 + M, never past the level's last screen's 224 (`wide_ascroll_edge`); the left one as the game |
| crushed by the scrolling (`PRG008_A45A`, bank 8) | a sprite x of `$F8`-`$FF`: pushed 1-8 pixels off the left edge | a 16-bit x of -8 to -1 (`wide_crushed`): Mario past 247 is not crushed |
| Mario's sprites (`wide_frame_end`) | | his six sprites (`Player_SprOff`, `$058E`) get the high byte from his screen x + 8 |

Without margin and in a vertical level, these routines run the game's code as it is.

The game's collisions (Mario and an object, two objects) compare 8-bit screen boxes first and then
the full 16-bit positions: an object of the margins does not touch Mario. An object in the wide view
counts as on the screen for its behaviour (a Paratroopa flies, a Piranha Plant comes out), but
creates no special object until it is on the original screen. With M = 0 every routine does exactly
what the code it replaces does.

CPU time: the enemies of the margins cost time: 1500 frames of 1-1 with a 112-pixel margin lag 30
times (3 in the original game, counted by the trace build: an NMI that finds the main loop busy,
`VBlank_TickEn` `$1C` at 0). With "No slowdown" (255 lines of overclock, on by default), none;
Zaxnes ends the overclock when the game waits for the NMI (`idle_loop` `$96FB`-`$96FE`, `LDA
VBlank_Tick / BPL` in `GraphicsBuf_Prep_And_WaitVSync`), so it costs nothing when not needed.

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length.

| Bank | Address | Replaces | With |
|---|---|---|---|
| 31 | `$F496` | `JMP $9F40` | `JMP fixed_nmi` |
| 0 | `$D7B8` | `LDA #0 / STA $0651,X` | `JMP wide_horz_vis` |
| 0 | `$C9BC` | `LDA $C401,Y / STA $058F,X` | `JSR wide_spr_base` |
| 30 | `$96E5` | `LDA $5E / ASL A / TAY` | `JSR wide_frame_end` |
| 0 | `$D680` | `LDA $04 / LSR A` | `JSR wide_own2` |
| 0 | `$D6C7` | `LDA $04 / LSR A` | `JSR wide_own3` |
| 5 | `$B82E` | `JMP $B836` (Level_ObjectsSpawnByScroll) | `JMP wide_spawn_twice` |
| 5 | `$B884` | `ASL A x 4 / CMP $05` | `JSR wide_spawn_test` |
| 5 | `$B838` | `LDA $FD / CLC / ADC $B832,Y / AND #$F0 / STA $05 / LDA $12 / ADC $B834,Y` | `JSR wide_spawn_ahead / JMP $B847` |
| 0 | `$D40F` | `LDA $FD / CLC / ADC $D3CC,Y` | `JSR wide_delete_low` |
| 0 | `$D41E` | `ADC $D3D2,Y` | `JSR wide_delete_high` |
| 5 | `$B911` | `LDX #4 / LDA $0661,X / BEQ / DEX / BPL / JMP $B956` (the slot of a level's object) | `JSR wide_spawn_slot / BCC / JMP $B91E / JMP $B956` |
| 0 | `$D507` | `LDA $CE / BEQ / JMP $D520` (ObjState_Normal) | `JMP wide_normal` |
| 5 | `$BD7F` | `LDA $12 / ADC #0 / STA $76,X` (LevelEvent_SpikeCheep) | `JSR wide_edge_x` |
| 5 | `$BDDB` | `LDA $12 / ADC #0 / STA $76,X` (LevelEvent_Parabeetles) | `JSR wide_edge_x` |
| 30 | `$96F3` | `LDA #1 / STA $1C` (the pack's component "smooth_scroll" only) | `JSR wide_smooth` |
| 7 | `$A2C7` | `LDA $90 / ADD #4 / STA $7CE5,X` (a projectile thrown) | `JSR wide_proj_spawn` |
| 7 | `$A3AD` | `ADC $7CE5,X / STA $7CE5,X` (the hammer's move) | `JSR wide_proj_hammer` |
| 7 | `$A3C0` | `LDA $7CE5,X / ADD $7CE9,X / STA $7CE5,X` (the fireball's) | `JSR wide_proj_fire` |
| 7 | `$A3DB` | `LDA $7CE5,X / SUB $FD / STA $01 / ADD #11 / CMP #19` (kept or removed) | `JSR wide_proj_common` |
| 7 | `$A48C` | `STA $0202,Y` (its sprite's attributes) | `JSR wide_proj_sprite` |
| 7 | `$A50D` | `LDA $12 / ADC #0` (the screen of the tile it meets) | `JSR wide_proj_world` |
| 7 | `$A6A1` | `LDA $0D / SUB $AC,Y` (the enemy it hits) | `JSR wide_proj_hitx` |
| 7 | `$A730` | `ADD #8 / STA $0207,Y` (its poof's right sprite) | `JSR wide_proj_poof` |
| 8 | `$B1CE` | `LDA $AB / LDY $BD` | `JMP wide_player_limit` |
| 9 | `$BCC0` | `LDA $AB / CMP #16 / BCC / CMP #224 / BCC` | `JMP wide_ascroll_edge` |
| 8 | `$A45A` | `LDA $AB / CMP #$F8` | `JSR wide_crushed` |
| 0 | `$C454` | `JSR $DD54` (Object_AnySprOffscreen) | `JSR wide_original_offscreen` |
| 3 | `$B0C1` | `JSR $DD54` | `JSR wide_original_offscreen` |
| 4 | `$A5E6` | `LDA $0651,X` | `JSR wide_original_hoffscreen` |
| 24 | `$AC35` | `LDA $F8 / AND #$C0 / CMP #$C0 / BNE / NOP x 5` | `JSR wide_title / JMP $AC42` |

Banks 0, 3, 4 and 5 are those the game maps (at `$C000` or `$A000`) while the routines run.

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` (bits 0-7) and `$501D` (bits 8-15) every frame, the hack
reads them there; an aid of the pack (a component) is applied or not instead.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `level_select` | Level select (B on the 1P/2P menu) / Sélecteur de niveau (B sur le menu 1P/2P) | off | a testing aid: B on the title screen's menu opens the game's own debug menu (title state 7, no way in left in the game): Up and Down choose the world (a cursor at the left, world 1 at the top), Start goes to its map in the game's debug mode (no time limit, Select changes the suit, the inventory full of P-Wings) |
| 1 | `invincible` | Invincible | off | a testing aid: the game's unused debug invincibility (`$7CFF`, which its damage routine tests) set every frame; falling and the timer still kill |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock: the game never runs late |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | an aid, a component of the pack: once the frame's work is done, the camera of the picture coming (`$FD`, `$12`) reported at `$57F0`-`$57F3` (status `$03` last) in a level that scrolls across; while the screen follows Mario, its fraction is his (`$074D`): from a frame both moved as far until a frame one moves alone (EXT + `$23F`), a frame neither moved keeping it. Before (2026-12-30), only a frame the screen moved had the fraction: slow, the screen moving a pixel every other frame, the picture went back a fraction of a pixel on the frames between and shook (found with 3Mix's pack, owner's movie; 1-1 run and jumps of the harness script: six such steps back, none now). The longer code moves the end of a frame a few cycles: with the option on, at margin 0, `$00`-`$01` (the game's scratch) differ on two frames of that run (1473-1474), nothing else |
| 4 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the enemies created and deleted as far out as the margin; off, the game's own limits (and the options below do nothing) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | an enemy the pass ahead made (in slots 0-4) only does what the game has it do while the gameplay is halted (Player_HaltGame set around its halted action: most draw themselves and stand still) until it comes into the game's own window (-32 to 272 of the screen) or within 64 pixels of Mario; then it wakes for good |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | the asleep enemies' sprites drawn in grey (`$5101 + 4n` bit 0) |
| 7 | `mario_attacks_4_3` | Mario's attacks limited to 4:3 / Attaques de Mario limitées au 4:3 | **off** (the common default) | Mario's fireballs and hammers kept to the game's screen (removed 8 pixels short of the left edge or 11 of the right one); off, they go on to 8 - M and 244 + M, drawn there, meeting the tiles and hitting the enemies there (the tests in 16 bits, a high byte per projectile at EXT + `$22E`) |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the Spike Cheeps and Parabeetles the level events make at the screen's left or right edge made at the wide view's (the margin rounded up to 16 pixels further out) |
| 9 | `margin_reserve` | A slot kept for the game's enemies / Une case gardée pour les ennemis du jeu | on | the pass ahead takes one of the game's five slots for the level's enemies only when two are free: an enemy of the game's own column always finds one, as in the game (no extra slots as SMB2's: an SMB3 object's state spans too many tables, some for slots 0-4 only). In 1-1, at margins 128 and 248, all five busy on 265 and 374 of 2400 frames without it, 0 and 34 with it |
| 10 | `margin_freeze_slotless` | Asleep enemies take no slot / Ennemis figés sans case | off | with margin_freeze, an enemy the pass ahead finds (troopas, Paratroopas, Goombas, Paragoombas, Buzzy Beetles, Spinies, the big ones, the Bros, the Piranhas, Dry Bones) is put in none of the game's five slots but in the reserve (EXT + `$500`, 8 entries: its x, y and index in the level's list, as PRG005_B91E would put them in a slot; the object marked made). It is drawn frozen in the second sprite page (`$5007` bit 2, EXT + `$300`), from its kind's picture (8 kept, by id, EXT + `$540`); a kind with none yet is made in a slot once (two being free), drawn asleep there whole, its six sprites taken as the picture and the slot freed. At the game's window (its look-ahead columns, -32 to 272 of the screen) the entry is given back: no longer marked made, the game's own pass makes it at its column, as in the game, if a slot is free (else it is gone, as at the game's column); past the margin + 32 it is given back too. Mario and his attacks go through a frozen enemy. In 1-1 (probe_reserve), margins 64 and 128: every entry made by the game the frame it was given back |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `CATALOGUE`); all 0 is
the hack with the game's slowdowns.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Super Mario Bros. 3 (USA) (Rev 1).nes" build/smb3wide.bps
python -I tools/make_doc.py WIDESCREEN-HACK.md
```

`build.py` assembles `src/wide.s` (`-g`, labels from `ld65 -Ln`) into the FIXED segment (`$E240`,
128 bytes) and the WINDOW segment (`$5800`, 2 KiB), checks that both places are still `$FF`, writes
the code and the hooks, `build/smb3wide.nes` and the BPS patch (`tools/make_bps.py`, SourceRead /
TargetRead only). `WIDE_SKIP=<hex addresses>` leaves hooks out; `WIDE_DEFINES=LAG_TRACE` builds the
lag counters (`$57E0` lag frames, `$57E2` NMIs, 16-bit), for measuring only.

## 7. Limits

* The enemies' special objects (hammers, fireballs...) still vanish at the original edges, and the
  objects of the margins throw none; Mario's fireballs and hammers go to the margins (an
  up-right diagonal scroller's wrap moves them on 8 bits only, as the game).
* Objects are created as far ahead as the margin: they start moving that much earlier than in the
  original game; the level events the list holds (Cheep Cheep waves and the like) start that much
  earlier too. The game has 5 slots for the level's enemies; one that finds none free when its
  column comes is not created, as in the original game, which happens a little more often with
  more enemies alive; the option margin_reserve keeps one of them for the game's own column.
  With margin_freeze_slotless, the asleep enemies take no slot at all; one given back at the
  game's column with no slot free there disappears from the margin (the game would not have
  made it either).
* Sprites an object writes itself outside its block and outside the game's two sprite writers get
  no high byte from it: they show 256 pixels away while it is in a margin (none met besides the
  troopas' head and wing, which are handled).
* An asleep enemy whose halted action does nothing (a few kinds the game leaves undrawn while it
  halts) is not seen until it wakes; one whose normal routine does not test Player_HaltGame runs
  as awake.
* The vertical levels (four pipe mazes) get no margins from the decoder.
* Mario goes into the right margin only; the left edge still pushes him where the screen scrolls by
  itself (the game's crush test needs it). Objects that look at Mario's 8-bit sprite x (a few turn
  to face him) see him on the wrong side while he is past 255.

---

## Appendices

### A. `src/wide.s`

```asm
; Super Mario Bros. 3 (USA) (Rev 1): the widescreen hack (Zaxnes, advanced mode).
;
; Two pieces of code:
;
; * FIXED, 128 bytes at $E240 of PRG bank 31 (the game's last bank, fixed at $E000; the space is
;   the padding before a DMC sample). The NMI jumps there first: it unlocks the widescreen
;   extension when it is not, opens its PRG window on the hack's bank and calls into it. Without
;   the extension (real hardware, another emulator) it goes straight on with the game's NMI.
; * WINDOW, 2 KiB at the free end of PRG bank 25 (16 KiB bank 12 from its page $36), which the
;   extension's PRG window shows at $5800-$5FFF whatever the cartridge maps.
;
; The ROM keeps its size and layout: a state of the unpatched game restores into the patched one.
;
; With PACK defined (a Zaxnes hack pack), WINDOW only, assembled for $2000: the zone fantôme,
; which Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's
; data reads there still reach the PPU, and the code reads no data of its own. Its registers and
; RAM are at $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5:
; $5000-$5FFF stays the cartridge's). No FIXED, and the game's NMI is left alone: the settings are
; made at the end of the frame's work (wide_frame_end). The testing aids are components of the pack
; of their own, without code: the level select and the invincibility are not the window's then.
; Japan (-D JAPAN, both revisions) and Europe (-D EUROPE) have Mario's screen limit (bank 8) 23
; and 7 bytes earlier.
;
; The background of the margins is not the hack's work: Zaxnes' margin decoder draws it.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

.ifdef PACK
EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
.else
EXT             = $5000
.endif
WIDE_UNLOCK     = EXT + $000    ; W: "WIDE"; R: $57 once unlocked
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1: sprites free of the extents
WIDE_WINDOW     = EXT + $008    ; bit 7 on, bits 0-6 the 16 KiB bank shown at $5800
WIDE_PAGE       = EXT + $009    ; its first 256-byte page
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS_HI = EXT + $01D    ; R: and bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, for the next OAM DMA;
                                ; + 4 n + 1: its flags (bit 0: drawn in the asleep tint, grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high, +3
                                ; its fraction, status $03 last)

HACK_BANK       = 12            ; the 16 KiB bank of the window's code
HACK_PAGE       = $36           ; and its first page
MAX_MARGIN      = 248           ; the most the extension shows sprites in

; Extension RAM (EXT + $200 to EXT + $7FF).
WV_M            = EXT + $200    ; margin of this frame
WV_T0           = EXT + $201    ; scratch
WV_T1           = EXT + $202
WV_EST_LO       = EXT + $203    ; an object's x on the screen, 16-bit, plus 8
WV_EST_HI       = EXT + $204
WV_COUNT        = EXT + $205
WV_M16_LO       = EXT + $206    ; the margin rounded up to 16 pixels, 16-bit
WV_M16_HI       = EXT + $207
WV_DEL_HI       = EXT + $208    ; the high byte of the deletion limit at hand
WV_SPR_BASE     = EXT + $210    ; + slot: the six sprites the game gave the object this frame
WV_SAVE_X       = EXT + $209
WV_AHEAD        = EXT + $20A    ; non-zero during the creation pass as far ahead as the margin
WV_ORIG_LO      = EXT + $20B    ; the game's own creation column during that pass (16-bit)
WV_ORIG_HI      = EXT + $20C
WV_RIGHT_LO     = EXT + $20D    ; how far right of the screen's left edge Mario may go (16-bit)
WV_RIGHT_HI     = EXT + $20E
WV_END_LO       = EXT + $218    ; the same, as the game allows it at the end of the level
WV_END_HI       = EXT + $219
WV_ME16_LO      = EXT + $21A    ; the margin the enemies are created and deleted in (WV_M16, or 0
WV_ME16_HI      = EXT + $21B    ; with the option "Enemies in the margins" off)
WV_CAM_PREV     = EXT + $21C    ; the smooth scrolling: the camera's x last frame
WV_PX_PREV      = EXT + $21D    ; and Mario's
WV_FREEZE       = EXT + $21E    ; non-zero: the margins on and the enemies created ahead asleep
WV_TINT_ON      = EXT + $21F    ; non-zero: the asleep enemies drawn in grey
WV_ASLEEP       = EXT + $220    ; + slot (0-4): its enemy is asleep (created by the pass ahead)
WV_STATE_SAVE   = EXT + $228    ; + slot (0-4): its state before the pass ahead
WV_EDGE         = EXT + $22D    ; non-zero: the margins on and the edge spawns at the wide edges
WV_PROJ_HI      = EXT + $22E    ; + projectile (2): the high byte of Mario's fireball's or hammer's x
WV_KEEP         = EXT + $232    ; non-zero: the pass ahead leaves a slot free (option)
WV_LAST_LO      = EXT + $233    ; the pass ahead's column last frame (16-bit)
WV_LAST_HI      = EXT + $234
WV_LAST_DIR     = EXT + $235    ; and the way the screen moved then (Scroll_LastDir)
WV_D_LO         = EXT + $236    ; scratch: how far the camera moved
WV_D_HI         = EXT + $237
WV_CAMLAST_LO   = EXT + $238    ; the camera's x at the pass ahead last frame (16-bit)
WV_CAMLAST_HI   = EXT + $239
WV_LOCK         = EXT + $23F    ; the smooth scrolling: non-zero while the screen follows Mario
WV_MP           = EXT + $230    ; the margin Mario's projectiles go to (0: the game's screen)
WV_PDHI         = EXT + $231    ; the projectile at hand: high byte of its x on the screen + 4
WV_OWNER        = EXT + $240    ; + sprite (66 bytes): 1 + the slot of the object that drew it
EXTRA_OAM       = EXT + $300    ; the second sprite page: the reserve's frozen pictures
EXTRA_HI        = EXT + $400    ; + 4 n: high byte of their x; + 4 n + 1: flags (bit 0 grey)
; The reserve (option margin_freeze_slotless): enemies of the margins asleep in none of the game's
; slots, a frozen picture each until the game's own column, where they are given back to it.
RS_COUNT        = 8
RS_USED         = EXT + $500    ; + entry: non-zero in use
RS_XLO          = EXT + $508    ; + entry: its x (16-bit)
RS_XHI          = EXT + $510
RS_YLO          = EXT + $518    ; + entry: its y (16-bit)
RS_YHI          = EXT + $520
RS_IDX          = EXT + $528    ; + entry: its index in the level's objects
RS_PIC          = EXT + $530    ; + entry: its picture (PC_), $FF none
PC_COUNT        = 8             ; the pictures of the asleep enemies, by object id
PC_ID           = EXT + $540    ; + picture: the id it is of, 0 none
PC_NEXT         = EXT + $548    ; the picture the next new id takes
PC_SPR          = EXT + $550    ; + picture * 24: six sprites, dy (x80 none), tile, attributes, dx
WV_BORROW       = EXT + $610    ; + slot (0-4): an asleep enemy there for its picture, frames it has
WV_SLOTLESS     = EXT + $618    ; non-zero: the option on (with margin_freeze)
WV_R0           = EXT + $619    ; scratch of the reserve
WV_R1           = EXT + $61A
WV_R2           = EXT + $61B
WV_R3           = EXT + $61C
WV_R4           = EXT + $61D
WV_R5           = EXT + $61E
WV_R6           = EXT + $61F
WV_RN           = EXT + $620    ; the next sprite of the second page
WV_RE           = EXT + $621    ; the entry at hand
.ifdef LAG_TRACE
WV_LAG          = EXT + $7E0    ; 2 bytes: NMIs that found the game still busy (a trace build)
WV_NMI          = EXT + $7E2    ; 2 bytes: NMIs
.endif

; The patch's options ($500A).
OPT_LEVEL_SELECT = $01          ; a testing aid: B on the 1P/2P menu opens the game's debug menu
OPT_INVINCIBLE  = $02           ; a testing aid: Mario is never hurt (pits still kill)
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_MARGINS     = $10           ; the enemies in the margins: created and deleted as far out as the
                                ; margin (off: the game's own limits)
OPT_FREEZE      = $20           ; the enemies created ahead asleep until the game's own window
OPT_TINT        = $40           ; the asleep enemies drawn in grey
OPT_ATTACKS_4_3 = $80           ; Mario's fireballs and hammers kept to the game's screen
OPT_HI_EDGE     = $01           ; (bits 8-15) the enemies the game makes at the screen's edges
                                ; made at the wide view's
OPT_HI_KEEP     = $02           ; a slot kept free for the enemies of the game's own column
OPT_HI_SLOTLESS = $04           ; the asleep enemies in none of the game's slots (with OPT_FREEZE)
NO_SLOWDOWN_LINES = 255

; The game.
VBLANK_TICK_EN  = $1C           ; non-zero while the main loop waits for the NMI
GAME_NMI        = $9F40         ; PRG030_SUB_9F40, where the game's NMI goes on
TEMP_VAR15      = $0E
TEMP_VAR16      = $0F
HORZ_SCROLL_HI  = $12
GRAPHICS_QUEUE  = $5E
OBJECTS_XHI     = $76           ; + slot
OBJECTS_X       = $91           ; + slot
HORZ_SCROLL     = $FD
SPRITE_RAM      = $0200
OBJECT_SPR_RAM  = $058F         ; + slot: the Sprite_RAM offset of its six sprites this frame
OBJECTS_SPR_HVIS = $0651        ; + slot: a bit per 8-pixel column off the screen
OBJECTS_STATE   = $0661         ; + slot: 0 empty, 1 initialising
OBJECTS_SPR_VVIS = $0681        ; + slot: a bit per 16-pixel row off the screen
OBJ_GROUP_REL_IDX = $03E2       ; the object's index in its group's tables
OBJECT_GROUP_ATTRIBUTES = $A0D8 ; the group's bank (at $A000 while it runs): bits 4-6 the width
LEVEL_TILESET   = $070A         ; 0: the world map
SPR_RAM_OFFSETS = $C401         ; bank 0: the sprite blocks the objects take in turn
OBJECT_SLOTS    = 8
SPRITE_COUNT    = 64
SLOT_INDEX_BACKUP = $CD         ; the object being run
PLAYER_HALT_GAME = $CE          ; non-zero: the gameplay halted (the objects only drawn)
OBJECT_DO_NORMAL = $D50E        ; bank 0: the object's normal routine
OBJECT_DO_HALTED = $D520        ; bank 0: its action while the gameplay is halted
LEVEL_SLOTS     = 5             ; the slots of the level's objects (0-4)
TEMP_VAR5       = $04
OBJECT_SPRITES  = 6
OBJECT_WIDTHS   = $D792         ; bank 0 (at $C000 while objects run): column x offsets
OBJECT_WIDTH_FLAGS = $D798      ; and their bits in Objects_SprHVis
TEMP_VAR6       = $05
TEMP_VAR7       = $06
SCROLL_LAST_DIR = $5B           ; 0 the screen last moved right, 1 left
LEVEL_WIDTH     = $22           ; the level's last screen
PLAYER_XHI      = $75
PLAYER_X        = $90
PLAYER_SPRITE_X = $AB
PLAYER_XVEL     = $BD
PLAYER_SPR_OFF  = $058E         ; the Sprite_RAM offset of Mario's six sprites
LEVEL_VERTICAL  = $03EF
.if .defined(JAPAN)
PLAYER_LIMIT_TEST = $B1D2 - 23
PLAYER_LIMIT_SLOW = $B1FC - 23
PLAYER_LIMIT_DONE = $B208 - 23
.elseif .defined(EUROPE)
PLAYER_LIMIT_TEST = $B1D2 - 7
PLAYER_LIMIT_SLOW = $B1FC - 7
PLAYER_LIMIT_DONE = $B208 - 7
.else
PLAYER_LIMIT_TEST = $B1D2       ; bank 8: the game's screen limit for Mario, from its BMI
PLAYER_LIMIT_SLOW = $B1FC       ; its velocity cut once Mario is held at a limit
PLAYER_LIMIT_DONE = $B208       ; and what follows it
.endif
LEVEL_ASCRL_HVEL = $7A0E        ; the screen's own horizontal speed while it scrolls by itself
PLAYER_XVEL_FRAC = $074D
PLAYER_PROJ_X   = $7CE5         ; + projectile (2): its x, 8-bit
PLAYER_PROJ_XVEL = $7CE9        ; + projectile: its x velocity (the fireball's whole pixels)
TEMP_VAR1       = $00
TEMP_VAR2       = $01
TEMP_VAR14      = $0D
ASCROLL_PRESSED = $BCCA         ; bank 9 (AScroll_MovePlayer): Mario against an edge
ASCROLL_FREE    = $BCE0         ; not against one
ASCROLL_ON      = $BCF1         ; after the edges
PAD_INPUT       = $18           ; the buttons pressed this frame
PAD_B           = $40
TITLE_STATE     = $DE
TITLE_DEBUG_MENU = $07          ; its state with no way in left in the game
PLAYER_DEBUG_NO_HIT = $7CFF     ; the game's unused debug invincibility, cleared at each level
LEVEL_OBJECTS_SPAWN_BY_SCROLL = $B836 ; bank 5
SPAWN_NEXT      = $B863         ; bank 5: its next object of the list (X its index, Y its column)
LEVEL_OBJECTS   = $7B40         ; the level's objects, 3 bytes each: id, column, row
LEVEL_OBJECTS_SPAWNED = $7B10   ; + object: bit 7 while it is made
LEVEL_OBJECT_ID = $0671         ; + slot
OBJECTS_SPAWN_IDX = $0659       ; + slot: the index of the level's object it was made from
OBJECTS_YHI     = $88           ; + slot
OBJECTS_Y       = $A3           ; + slot
LEVEL_VERT_SCROLL_HI = $0542
LEVEL_VERT_SCROLL = $0543
LOSBS_LOOK_AHEAD = $B832        ; bank 5 (at $A000 while objects spawn): 16 and -32, low
LOSBS_LOOK_AHEAD_HI = $B834     ; and high
DELETE_RANGE_LO = $D3CC         ; bank 0: the deletion limits, right (even) and left (odd)
DELETE_RANGE_HI = $D3D2

.ifndef PACK
; ---------------------------------------------------------------------------- ;
.segment "FIXED"

; The NMI ($F496, in place of JMP PRG030_SUB_9F40; the registers are saved).
fixed_nmi:
    LDA     WIDE_UNLOCK
    CMP     #$57
    BEQ     @open
    LDA     #$57                        ; unlock
    STA     WIDE_UNLOCK
    LDA     #$49
    STA     WIDE_UNLOCK
    LDA     #$44
    STA     WIDE_UNLOCK
    LDA     #$45
    STA     WIDE_UNLOCK
    LDA     WIDE_UNLOCK
    CMP     #$57
    BNE     @game                       ; not the extension
@open:
    LDA     #$80 | HACK_BANK            ; the window on the hack's bank (again after a state of
    STA     WIDE_WINDOW                 ; the unpatched game)
    LDA     #HACK_PAGE
    STA     WIDE_PAGE
    JSR     wide_nmi
@game:
    JMP     GAME_NMI
.endif

; ---------------------------------------------------------------------------- ;
.segment "WINDOW"
.ifdef PACK
.org $2000
.endif

.ifndef PACK
; The NMI (from fixed_nmi): the extension's settings for the frame.
wide_nmi:
    JSR     wide_settings
.ifdef LAG_TRACE
    INC     WV_NMI
    BNE     @counted
    INC     WV_NMI + 1
@counted:
    LDA     VBLANK_TICK_EN              ; the main loop was not waiting: a lag frame
    BNE     @on_time
    INC     WV_LAG
    BNE     @on_time
    INC     WV_LAG + 1
@on_time:
.endif
    RTS
.endif

; The extension's settings: the margin, the extents, the layout and the overclock.
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    CLC                                 ; rounded up to 16 pixels
    ADC     #15
    AND     #$F0
    STA     WV_M16_LO
    LDA     #$00
    ROL     A
    STA     WV_M16_HI
    LDA     WIDE_OPTIONS                ; the enemies in the margins (option bit 4)
    AND     #OPT_MARGINS
    BEQ     @no_enemies
    LDA     WV_M16_LO
    STA     WV_ME16_LO
    LDA     WV_M16_HI
    STA     WV_ME16_HI
    JMP     @enemies
@no_enemies:
    STA     WV_ME16_LO
    STA     WV_ME16_HI
@enemies:
    LDA     #$00                        ; the options that need the enemies in the margins
    STA     WV_FREEZE
    STA     WV_TINT_ON
    STA     WV_EDGE
    STA     WV_SLOTLESS
    LDA     WV_ME16_LO
    ORA     WV_ME16_HI
    BEQ     @needs_margins
    LDA     WIDE_OPTIONS
    AND     #OPT_FREEZE
    STA     WV_FREEZE
    BEQ     @no_tint
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    STA     WV_TINT_ON
@no_tint:
    LDA     WIDE_OPTIONS_HI
    AND     #OPT_HI_EDGE
    STA     WV_EDGE
    LDA     WV_FREEZE                   ; the reserve: with the enemies asleep only
    BEQ     @slotless_off
    LDA     WIDE_OPTIONS_HI
    AND     #OPT_HI_SLOTLESS
@slotless_off:
    STA     WV_SLOTLESS
    LDA     WIDE_OPTIONS_HI
    AND     #OPT_HI_KEEP
@needs_margins:
    STA     WV_KEEP
    LDA     #$00                        ; Mario's projectiles: the margin, unless kept to 4:3 or in
    LDY     LEVEL_VERTICAL              ; a vertical level
    BNE     @projectiles
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BNE     @game_projectiles
    LDA     WV_M
    JMP     @projectiles
@game_projectiles:
    LDA     #$00
@projectiles:
    STA     WV_MP
    LDA     #$00                        ; no nametable columns: the decoder draws the background
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #$02                        ; sprites free of those extents, and with the reserve
    LDY     WV_SLOTLESS                 ; the second sprite page
    BEQ     @layout
    LDA     #$06
@layout:
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS                ; no slowdown (option bit 2)
    AND     #OPT_NO_SLOWDOWN
    BEQ     @overclock
    LDA     #NO_SLOWDOWN_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    RTS

; ---------------------------------------------------------------------------- ;
; An object's horizontal visibility (Object_DetermineHorzVisY, $D7B8, in place of LDA #0 / STA
; Objects_SprHVis,X; Y is the width index, the object is in a normal state). The game marks off
; the screen every 8-pixel column of the object that does not start within the screen, and draws
; none of their sprites; here a column starting within the margins shows too. As the game, it
; leaves Temp_Var15/16 with the object's x + Object_Widths[0].
wide_horz_vis:
    LDA     #$00
    STA     OBJECTS_SPR_HVIS,x
@column:
    LDA     OBJECTS_X,x
    CLC
    ADC     OBJECT_WIDTHS,y
    STA     TEMP_VAR15
    LDA     OBJECTS_XHI,x
    ADC     #$00
    STA     TEMP_VAR16
    LDA     TEMP_VAR15                  ; the column's x on the screen, 16-bit
    SEC
    SBC     HORZ_SCROLL
    STA     WV_T0
    LDA     TEMP_VAR16
    SBC     HORZ_SCROLL_HI
    BEQ     @shown                      ; on the screen
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @hidden
    LDA     WV_T0                       ; left: x >= -M
    CLC
    ADC     WV_M
    BCS     @shown
    BCC     @hidden
@right:
    LDA     WV_T0                       ; right: x < 256 + M
    CMP     WV_M
    BCC     @shown
@hidden:
    LDA     OBJECTS_SPR_HVIS,x
    ORA     OBJECT_WIDTH_FLAGS,y
    STA     OBJECTS_SPR_HVIS,x
@shown:
    DEY
    BPL     @column
    RTS

; ---------------------------------------------------------------------------- ;
; The end of a frame's work (GraphicsBuf_Prep_And_WaitVSync, $96E5, in place of LDA
; Graphics_Queue / ASL A / TAY; the OAM DMA of the next NMI follows). The objects' sprites have
; their x on 8 bits: each gets the high byte that puts it nearest the object that drew it, for the
; extension. First the six sprites of each object's block, then every sprite the game's draw
; routines wrote this frame (WV_OWNER, see wide_own), which covers the objects that draw
; elsewhere (the end-of-level card). Not on the world map. In the pack, the extension's settings
; first (for this frame's high bytes, and the next frame's work).
wide_frame_end:
.ifdef PACK
    JSR     wide_settings
.else
    LDA     WIDE_OPTIONS                ; invincibility (option bit 1)
    AND     #OPT_INVINCIBLE
    BEQ     @hurt
    LDA     #$01
@hurt:
    STA     PLAYER_DEBUG_NO_HIT
.endif
    TXA
    PHA
    LDA     WV_M
    BEQ     @clear
    LDA     LEVEL_TILESET
    BNE     @level
@clear:
    LDX     #SPRITE_COUNT - 1           ; no high bytes: only forget who drew what
    LDA     #$00
@forget:
    STA     WV_OWNER,x
    DEX
    BPL     @forget
    JMP     @done
@level:
    LDX     #LEVEL_SLOTS - 1            ; an empty slot's enemy no longer asleep
@empty:
    LDA     OBJECTS_STATE,x
    BNE     @kept
    STA     WV_ASLEEP,x
    STA     WV_BORROW,x
@kept:
    DEX
    BPL     @empty
    LDX     #OBJECT_SLOTS - 1
@object:
    JSR     wide_estimate
    BCC     @next
    LDA     OBJECT_SPR_RAM,x            ; its block: the one the game gave it, which the troopas
    SEC                                 ; move up 8 bytes to draw their head and wing below it;
    SBC     WV_SPR_BASE,x               ; where the object put it otherwise
    BEQ     @given
    CMP     #$08
    BEQ     @given
    LDA     OBJECT_SPR_RAM,x
    JMP     @block
@given:
    LDA     WV_SPR_BASE,x
@block:
    TAY
    LDA     #OBJECT_SPRITES
    STA     WV_COUNT
@sprite:
    JSR     wide_sprite_high
    JSR     wide_tint
    INY
    INY
    INY
    INY
    DEC     WV_COUNT
    BNE     @sprite
@next:
    DEX
    BPL     @object

    LDA     PLAYER_X                    ; Mario's six sprites, from his x on the screen + 8
    SEC
    SBC     HORZ_SCROLL
    STA     WV_EST_LO
    LDA     PLAYER_XHI
    SBC     HORZ_SCROLL_HI
    STA     WV_EST_HI
    LDA     WV_EST_LO
    CLC
    ADC     #$08
    STA     WV_EST_LO
    BCC     @player
    INC     WV_EST_HI
@player:
    LDY     PLAYER_SPR_OFF
    LDA     #OBJECT_SPRITES
    STA     WV_COUNT
@player_sprite:
    JSR     wide_sprite_high
    INY
    INY
    INY
    INY
    DEC     WV_COUNT
    BNE     @player_sprite

    LDY     #(SPRITE_COUNT - 1) * 4     ; the sprites the draw routines wrote
@owned:
    TYA
    LSR     A
    LSR     A
    TAX
    LDA     WV_OWNER,x
    BEQ     @owned_next
    PHA
    LDA     #$00
    STA     WV_OWNER,x
    PLA
    TAX
    DEX
    JSR     wide_estimate
    BCC     @owned_next
    JSR     wide_sprite_high
    JSR     wide_tint
@owned_next:
    DEY
    DEY
    DEY
    DEY
    CPY     #$FC
    BNE     @owned
    JSR     wide_borrowed
@done:
    JSR     wide_reserve_frame
    PLA
    TAX
    LDA     GRAPHICS_QUEUE
    ASL     A
    TAY
    RTS

; The grey of the asleep enemies (option margin_freeze_tint): the sprite at Sprite_RAM + Y,
; object X's, drawn in the asleep tint when that enemy is asleep.
wide_tint:
    CPX     #LEVEL_SLOTS
    BCS     @done
    LDA     WV_ASLEEP,x
    BEQ     @done
    LDA     WV_TINT_ON
    BEQ     @done
    LDA     #$01
    STA     WIDE_SPRHI + 1,y
@done:
    RTS

; Object X's x on the screen + 8, 16-bit, into WV_EST; C clear when it is not in a normal state.
wide_estimate:
    LDA     OBJECTS_STATE,x
    CMP     #$02
    BCC     @none
    LDA     OBJECTS_X,x
    SEC
    SBC     HORZ_SCROLL
    STA     WV_EST_LO
    LDA     OBJECTS_XHI,x
    SBC     HORZ_SCROLL_HI
    STA     WV_EST_HI
    LDA     WV_EST_LO
    CLC
    ADC     #$08
    STA     WV_EST_LO
    BCC     @done
    INC     WV_EST_HI
@done:
    SEC
@none:
    RTS

; The high byte of the sprite at Sprite_RAM + Y, the instance of its 8-bit x nearest WV_EST, to
; the extension (none for a hidden sprite).
wide_sprite_high:
    LDA     SPRITE_RAM,y
    CMP     #$F0
    BCS     wide_sprite_high_done
wide_sprite_high_any:                   ; the same, the sprite's y not looked at
    LDA     SPRITE_RAM + 3,y            ; x - estimate, 8-bit signed
    SEC
    SBC     WV_EST_LO
    STA     WV_T0
    LDA     #$00                        ; sign extended
    BIT     WV_T0
    BPL     @positive
    LDA     #$FF
@positive:
    STA     WV_T1
    LDA     WV_EST_LO                   ; estimate + difference, high byte
    CLC
    ADC     WV_T0
    LDA     WV_EST_HI
    ADC     WV_T1
    STA     WIDE_SPRHI,y
wide_sprite_high_done:
    RTS

; ---------------------------------------------------------------------------- ;
; The game's sprite writers of objects (Object_Draw16x16Sprite, $D680: two 8 x 16 sprites from
; Sprite_RAM + Y; Object_Draw24x16Sprite, $D6C7: three; in place of LDA Temp_Var5 / LSR A, done
; here): the object being drawn (SlotIndexBackup) is noted as the one that drew them (WV_OWNER,
; per sprite, slot + 1).
wide_own3:
    STX     WV_SAVE_X
    TYA
    LSR     A
    LSR     A
    TAX
    LDA     SLOT_INDEX_BACKUP
    CLC
    ADC     #$01
    STA     WV_OWNER + 2,x
    JMP     wide_own_two
wide_own2:
    STX     WV_SAVE_X
    TYA
    LSR     A
    LSR     A
    TAX
    LDA     SLOT_INDEX_BACKUP
    CLC
    ADC     #$01
wide_own_two:
    STA     WV_OWNER,x
    STA     WV_OWNER + 1,x
    LDX     WV_SAVE_X
    LDA     TEMP_VAR5
    LSR     A
    RTS

; ---------------------------------------------------------------------------- ;
; The creation of the level's objects as the screen scrolls (PRG005_B82E, in place of JMP
; Level_ObjectsSpawnByScroll): run twice, first at the column as far ahead as the margin, then at
; the game's own. The game creates an object only when that column is exactly on it: the column
; ahead alone, which starts that much further where an area starts, would never meet the objects
; in between (an end-of-level card right after a pipe). One already created is not created again.
wide_spawn_twice:
    LDA     WV_ME16_LO                   ; no margin: the game's pass alone
    ORA     WV_ME16_HI
    BEQ     @own
    LDX     #LEVEL_SLOTS - 1            ; the states before the pass ahead
@save:
    LDA     OBJECTS_STATE,x
    STA     WV_STATE_SAVE,x
    DEX
    BPL     @save
    LDA     #$01
    STA     WV_AHEAD
    JSR     LEVEL_OBJECTS_SPAWN_BY_SCROLL
    LDX     #LEVEL_SLOTS - 1            ; an enemy it made: asleep (option margin_freeze)
@mark:
    LDA     WV_STATE_SAVE,x
    BNE     @marked
    LDA     OBJECTS_STATE,x
    BEQ     @marked
    LDA     WV_FREEZE
    STA     WV_ASLEEP,x
    LDA     #$00                        ; with the reserve, there for its picture only
    STA     WV_BORROW,x
    LDA     WV_SLOTLESS
    BEQ     @marked
    LDA     LEVEL_OBJECT_ID,x
    JSR     wide_slotless_id
    BCC     @marked
    LDA     #$01
    STA     WV_BORROW,x
@marked:
    DEX
    BPL     @mark
    JSR     wide_reserve_back
@own:
    LDA     #$00
    STA     WV_AHEAD
    JMP     LEVEL_OBJECTS_SPAWN_BY_SCROLL

; ---------------------------------------------------------------------------- ;
; The column where objects of the level are created as the screen scrolls
; (Level_ObjectsSpawnByScroll, $B838, in place of its computation of Temp_Var6/7; Y is
; Scroll_LastDir, 0 right, 1 left). The game creates them 16 pixels past the right edge or 32 past
; the left one; here as much further as the margin, so that they show once they come into the
; wide view. Temp_Var6 gets the column, A its high byte.
wide_spawn_ahead:
    LDA     HORZ_SCROLL
    CLC
    ADC     LOSBS_LOOK_AHEAD,y
    STA     WV_T0
    LDA     HORZ_SCROLL_HI
    ADC     LOSBS_LOOK_AHEAD_HI,y
    STA     WV_T1
    LDA     WV_AHEAD                    ; the game's own pass: its column
    BEQ     @column_low
    LDA     WV_T0                       ; the game's column, for wide_spawn_test
    AND     #$F0
    STA     WV_ORIG_LO
    LDA     WV_T1
    STA     WV_ORIG_HI
    CPY     #$00
    BNE     @left
    LDA     WV_T0
    CLC
    ADC     WV_ME16_LO
    STA     WV_T0
    LDA     WV_T1
    ADC     WV_ME16_HI
    JMP     @column
@left:
    LDA     WV_T0
    SEC
    SBC     WV_ME16_LO
    STA     WV_T0
    LDA     WV_T1
    SBC     WV_ME16_HI
@column:
    STA     WV_T1
    JSR     wide_swept
@column_low:
    LDA     WV_T0
    AND     #$F0
    STA     TEMP_VAR6
    LDA     WV_T1
    RTS

; The columns the pass ahead covers this frame (from wide_spawn_ahead, Y Scroll_LastDir, its
; column in WV_T0/T1): those it went past since the frame before, as the game's own column does,
; so that an object comes in from the wide view's edge. Turned round, the column alone. The
; camera moved further than 32 pixels (an area's start, a pipe), from the game's column on, as before, which
; makes what an area starts with between the two. Before (owner's movie on 1-1, 2026-12-21), the
; whole band between the game's column and the margin's was taken every frame: the screen turning
; left, a Goomba was made at once 50 pixels into the left margin. WV_ORIG gets the band's end on
; the side of the game's column (left out of it).
wide_swept:
    LDA     HORZ_SCROLL                 ; how far the camera moved since the frame before
    SEC
    SBC     WV_CAMLAST_LO
    STA     WV_D_LO
    LDA     HORZ_SCROLL_HI
    SBC     WV_CAMLAST_HI
    STA     WV_D_HI
    LDA     HORZ_SCROLL
    STA     WV_CAMLAST_LO
    LDA     HORZ_SCROLL_HI
    STA     WV_CAMLAST_HI
    LDA     WV_D_HI
    BEQ     @forward                    ; 0 to 255
    CMP     #$FF
    BNE     @store                      ; far: the game's column on
    LDA     WV_D_LO                     ; back at most 32
    CMP     #$E0
    BCC     @store
    BCS     @near
@forward:
    LDA     WV_D_LO                     ; on at most 32
    CMP     #$21
    BCS     @store
@near:
    TYA
    CMP     WV_LAST_DIR
    BNE     @turned
    LDA     WV_LAST_LO                  ; on the same way: past last frame's column
    STA     WV_ORIG_LO
    LDA     WV_LAST_HI
    STA     WV_ORIG_HI
    JMP     @store
@turned:
    LDA     WV_T0                       ; turned round: the column alone (one before it)
    AND     #$F0
    CPY     #$00
    BNE     @turned_left
    SEC
    SBC     #$10
    STA     WV_ORIG_LO
    LDA     WV_T1
    SBC     #$00
    STA     WV_ORIG_HI
    JMP     @store
@turned_left:
    CLC
    ADC     #$10
    STA     WV_ORIG_LO
    LDA     WV_T1
    ADC     #$00
    STA     WV_ORIG_HI
@store:
    LDA     WV_T0
    AND     #$F0
    STA     WV_LAST_LO
    LDA     WV_T1
    STA     WV_LAST_HI
    STY     WV_LAST_DIR
    RTS

; ---------------------------------------------------------------------------- ;
; The limits past which an object off the screen is deleted (Object_DeleteOffScreen: $D40F in
; place of LDA Horz_Scroll / ADD PRG000_D3CC,Y, and $D41E in place of ADC PRG000_D3D2,Y; Y 0-5,
; even the right limit, odd the left one). As much further as the margin, as objects are created
; (see wide_spawn_ahead): one created there would otherwise be deleted at once.
wide_delete_low:
    LDA     HORZ_SCROLL
    CLC
    ADC     DELETE_RANGE_LO,y
    STA     WV_T0
    LDA     HORZ_SCROLL_HI
    ADC     DELETE_RANGE_HI,y
    STA     WV_DEL_HI
    TYA
    LSR     A
    BCS     @left
    LDA     WV_T0
    CLC
    ADC     WV_ME16_LO
    STA     WV_T0
    LDA     WV_DEL_HI
    ADC     WV_ME16_HI
    JMP     @limit
@left:
    LDA     WV_T0
    SEC
    SBC     WV_ME16_LO
    STA     WV_T0
    LDA     WV_DEL_HI
    SBC     WV_ME16_HI
@limit:
    STA     WV_DEL_HI
    LDA     WV_T0
    RTS

wide_delete_high:
    LDA     WV_DEL_HI
    RTS

; ---------------------------------------------------------------------------- ;
; The 1P/2P menu of the title screen (Title_Do1P2PMenu, $AC35, in place of its test of the second
; controller's A+B, whose action the game left as NOPs). With the level select option, B opens the
; game's own debug menu (Title_DebugMenu, title state 7): Up and Down choose the world (a cursor
; at the left, world 1 at the top), Start goes to its map in the game's debug mode (no time
; limit, Select changes the suit, the inventory full of P-Wings). The pack's "level_select"
; component does the same without code (tools/build.py).
.ifndef PACK
wide_title:
    LDA     WIDE_OPTIONS
    AND     #OPT_LEVEL_SELECT
    BEQ     @done
    LDA     PAD_INPUT
    AND     #PAD_B
    BEQ     @done
    LDA     #TITLE_DEBUG_MENU
    STA     TITLE_STATE
@done:
    RTS
.endif

; ---------------------------------------------------------------------------- ;
; Whether object X is off the original screen, as the game decides it (Object_AnySprOffscreen):
; A non-zero (Z clear) when some 8-pixel column of it does not start within the screen, or some row
; is off it vertically. The special objects (hammers, fireballs, boomerangs...) have an 8-bit x
; only, relative to the screen: one an object of the margins threw would show and hit 256 pixels
; away. So the routines that create them from an object keep the original screen
; (SpecialObj_FindEmptyAbort at $C454 and the Lava Lotus at $B0C1, in place of JSR
; Object_AnySprOffscreen; the Hammer Bro at $A5E6, in place of LDA Objects_SprHVis,X: the
; horizontal test only).
wide_original_offscreen:
    LDA     OBJECTS_SPR_VVIS,x
    BNE     wide_original_done
wide_original_hoffscreen:
    TYA
    PHA
    LDY     OBJ_GROUP_REL_IDX           ; the object's last column (Object_DetermineHorzVis)
    LDA     OBJECT_GROUP_ATTRIBUTES,y
    AND     #$70
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    TAY
    LDA     OBJECTS_X,x                 ; its first column on the screen
    CMP     HORZ_SCROLL
    LDA     OBJECTS_XHI,x
    SBC     HORZ_SCROLL_HI
    BNE     @off
    LDA     OBJECTS_X,x                 ; and its last one
    CLC
    ADC     OBJECT_WIDTHS,y
    STA     WV_T0
    LDA     OBJECTS_XHI,x
    ADC     #$00
    STA     WV_T1
    LDA     WV_T0
    CMP     HORZ_SCROLL
    LDA     WV_T1
    SBC     HORZ_SCROLL_HI
    BNE     @off
    PLA
    TAY
    LDA     #$00
    RTS
@off:
    PLA
    TAY
    LDA     #$01
wide_original_done:
    RTS

; ---------------------------------------------------------------------------- ;
; The sprite block an object gets this frame (Objects_HandleScrollAndUpdate, $C9BC, in place of
; LDA SprRamOffsets,Y / STA Object_SprRAM,X): the same, kept for wide_frame_end, since an object
; may move its Object_SprRAM afterwards (a troopa adds 8 and draws two sprites below it).
wide_spr_base:
    LDA     SPR_RAM_OFFSETS,y
    STA     OBJECT_SPR_RAM,x
    STA     WV_SPR_BASE,x
    RTS

; ---------------------------------------------------------------------------- ;
; Whether an object of the list is at the creation column (Level_ObjectsSpawnByScroll, $B884, in
; place of ASL A x 4 / CMP Temp_Var6; A is the object's column byte, the BNE after skips it; on
; the screen Temp_Var7). The game's pass: exactly the game's column, as the game. The pass ahead:
; anywhere past the game's column up to the column ahead (in the direction the screen moves),
; so that what an area starts with between the two is created too. A gets the object's x within
; its screen, Z set when it is to be created.
wide_spawn_test:
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    STA     WV_T0
    LDA     WV_AHEAD
    BNE     @range
    LDA     WV_T0
    CMP     TEMP_VAR6
    RTS
@range:
    LDA     SCROLL_LAST_DIR
    BNE     @left
    LDA     TEMP_VAR6                   ; right: x <= the column ahead (same screen)
    CMP     WV_T0
    BCC     @no
    LDA     WV_ORIG_LO                  ; and past the game's column
    CMP     WV_T0
    LDA     WV_ORIG_HI
    SBC     TEMP_VAR7
    BCS     @no
@yes:
    LDA     WV_T0
    CMP     WV_T0
    RTS
@left:
    LDA     WV_T0                       ; left: x >= the column ahead
    CMP     TEMP_VAR6
    BCC     @no
    LDA     WV_T0                       ; and short of the game's column
    CMP     WV_ORIG_LO
    LDA     TEMP_VAR7
    SBC     WV_ORIG_HI
    BCC     @yes
@no:
    LDA     #$01
    RTS

; ---------------------------------------------------------------------------- ;
; Mario's limits on the screen (PRG008_B1CE, bank 8, in place of LDA Player_SpriteX / LDY
; Player_XVel). The game holds his sprite x within 16-232 of the screen; the camera following him
; makes it matter only at the level's ends, and where the screen scrolls by itself, where it is a
; wall at the original right edge in the middle of the wide view. Moving right, the limit is
; 232 + M instead (16-bit), never past where the game holds him at the level's end (its last
; screen's 232). The left limit stays: the game takes Mario 1 to 8 pixels left of the screen for
; crushed by the scrolling. Without margin, and in a vertical level, the game's code as it is.
wide_player_limit:
    LDA     LEVEL_VERTICAL
    BNE     @game
    LDA     WV_M16_LO
    ORA     WV_M16_HI
    BNE     @wide
@game:
    LDA     PLAYER_SPRITE_X
    LDY     PLAYER_XVEL
    JMP     PLAYER_LIMIT_TEST
@wide:
    LDY     PLAYER_XVEL
    BPL     @rightward
    LDA     PLAYER_SPRITE_X             ; moving left: the game's limit
    JMP     PLAYER_LIMIT_TEST
@rightward:
    LDA     PLAYER_X                    ; Mario's x on the screen, 16-bit
    SEC
    SBC     HORZ_SCROLL
    STA     WV_T0
    LDA     PLAYER_XHI
    SBC     HORZ_SCROLL_HI
    STA     WV_T1
    LDA     #232                        ; 232 + M
    CLC
    ADC     WV_M
    STA     WV_RIGHT_LO
    LDA     #$00
    ADC     #$00
    STA     WV_RIGHT_HI
    LDA     #232                        ; the level's last screen's 232, on this screen
    SEC
    SBC     HORZ_SCROLL
    STA     WV_END_LO
    LDA     LEVEL_WIDTH
    SBC     HORZ_SCROLL_HI
    STA     WV_END_HI
    LDA     WV_END_LO                   ; the nearer of the two
    CMP     WV_RIGHT_LO
    LDA     WV_END_HI
    SBC     WV_RIGHT_HI
    BPL     @limit
    LDA     WV_END_LO
    STA     WV_RIGHT_LO
    LDA     WV_END_HI
    STA     WV_RIGHT_HI
@limit:
    LDA     WV_T0                       ; short of it: free
    CMP     WV_RIGHT_LO
    LDA     WV_T1
    SBC     WV_RIGHT_HI
    BMI     @free
    LDA     HORZ_SCROLL                 ; held there, as the game holds him at 232
    CLC
    ADC     WV_RIGHT_LO
    STA     PLAYER_X
    LDA     HORZ_SCROLL_HI
    ADC     WV_RIGHT_HI
    STA     PLAYER_XHI
    LDA     WV_RIGHT_LO
    STA     PLAYER_SPRITE_X
    JMP     PLAYER_LIMIT_SLOW
@free:
    JMP     PLAYER_LIMIT_DONE

; ---------------------------------------------------------------------------- ;
; Mario against the edges of a screen that scrolls by itself (AScroll_MovePlayer, PRG009_BCC0,
; bank 9, in place of LDA Player_SpriteX / CMP #16 / BLT / CMP #224 / BLT): the game gives him the
; screen's speed when his sprite x is under 16 or from 224 on and he moves into that edge. The
; right edge is 224 + M (16-bit), never past the level's last screen's 224; the left one stays.
; Without margin, and in a vertical level, the game's tests.
wide_ascroll_edge:
    LDA     LEVEL_VERTICAL
    BNE     @game
    LDA     WV_M16_LO
    ORA     WV_M16_HI
    BNE     @wide
@game:
    LDA     PLAYER_SPRITE_X
    CMP     #16
    BCC     @game_pressed
    CMP     #224
    BCC     @game_free
@game_pressed:
    JMP     ASCROLL_PRESSED
@game_free:
    JMP     ASCROLL_FREE
@wide:
    LDA     PLAYER_X                    ; Mario's x on the screen, 16-bit
    SEC
    SBC     HORZ_SCROLL
    STA     WV_T0
    LDA     PLAYER_XHI
    SBC     HORZ_SCROLL_HI
    STA     WV_T1
    BMI     @left                       ; left of the screen
    BNE     @right_test                 ; past 255
    LDA     WV_T0
    CMP     #16
    BCC     @left
@right_test:
    LDA     #224                        ; 224 + M
    CLC
    ADC     WV_M
    STA     WV_RIGHT_LO
    LDA     #$00
    ADC     #$00
    STA     WV_RIGHT_HI
    LDA     #224                        ; the level's last screen's 224, on this screen
    SEC
    SBC     HORZ_SCROLL
    STA     WV_END_LO
    LDA     LEVEL_WIDTH
    SBC     HORZ_SCROLL_HI
    STA     WV_END_HI
    LDA     WV_END_LO                   ; the nearer of the two
    CMP     WV_RIGHT_LO
    LDA     WV_END_HI
    SBC     WV_RIGHT_HI
    BPL     @edge
    LDA     WV_END_LO
    STA     WV_RIGHT_LO
    LDA     WV_END_HI
    STA     WV_RIGHT_HI
@edge:
    LDA     WV_T0
    CMP     WV_RIGHT_LO
    LDA     WV_T1
    SBC     WV_RIGHT_HI
    BMI     @free
    LDA     PLAYER_XVEL                 ; right edge: held when he moves right at least as fast
    SEC                                 ; as the screen
    SBC     LEVEL_ASCRL_HVEL
    BMI     @on
    BPL     @push
@left:
    LDA     PLAYER_XVEL                 ; left edge: pushed when slower than the screen
    SEC
    SBC     LEVEL_ASCRL_HVEL
    BPL     @on
@push:
    LDA     LEVEL_ASCRL_HVEL
    STA     PLAYER_XVEL
    LDA     #$00
    STA     PLAYER_XVEL_FRAC
@on:
    JMP     ASCROLL_ON
@free:
    JMP     ASCROLL_FREE

; ---------------------------------------------------------------------------- ;
; Crushed by the scrolling (PRG008_A45A, bank 8, in place of LDA Player_SpriteX / CMP #$F8; the
; BLT after skips the death): the game takes a sprite x of $F8-$FF for Mario pushed 1 to 8 pixels
; off the left edge. With the right limit past 255, that is a 16-bit x of -8 to -1 only. C clear:
; not crushed.
wide_crushed:
    LDA     WV_M16_LO
    ORA     WV_M16_HI
    BNE     @wide
    LDA     PLAYER_SPRITE_X
    CMP     #$F8
    RTS
@wide:
    LDA     PLAYER_X
    SEC
    SBC     HORZ_SCROLL
    STA     WV_T0
    LDA     PLAYER_XHI
    SBC     HORZ_SCROLL_HI
    CMP     #$FF
    BNE     @no
    LDA     WV_T0
    CMP     #$F8
    RTS
@no:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The enemies of the margins asleep (option margin_freeze; ObjState_Normal, $D507, in place of
; LDA Player_HaltGame / BEQ Object_DoNormal / JMP Object_DoHaltedAction). An enemy the pass
; ahead made (wide_spawn_twice) does only what the game has it do while the gameplay is halted
; (most draw themselves and stand still) until it comes into the game's own window, where the
; game would have made it (-32 to 272 of the screen), or near Mario (64 pixels). Then it wakes
; and goes on as the game's.
wide_normal:
    LDA     PLAYER_HALT_GAME
    BNE     @halted
    CPX     #LEVEL_SLOTS
    BCS     @normal
    LDA     WV_ASLEEP,x
    BEQ     @normal
    LDA     WV_FREEZE
    BEQ     @wake
    LDA     OBJECTS_X,x                 ; within the game's window: awake
    SEC
    SBC     HORZ_SCROLL
    STA     WV_T0
    LDA     OBJECTS_XHI,x
    SBC     HORZ_SCROLL_HI
    BEQ     @wake
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @near
    LDA     WV_T0
    CMP     #$E0
    BCS     @wake
    BCC     @near
@right:
    LDA     WV_T0
    CMP     #$10
    BCC     @wake
@near:
    LDA     OBJECTS_X,x                 ; near Mario: awake
    SEC
    SBC     PLAYER_X
    STA     WV_T0
    LDA     OBJECTS_XHI,x
    SBC     PLAYER_XHI
    BEQ     @near_right
    CMP     #$FF
    BNE     @asleep
    LDA     WV_T0
    CMP     #$C0
    BCS     @wake
    BCC     @asleep
@near_right:
    LDA     WV_T0
    CMP     #$40
    BCC     @wake
@asleep:
    LDA     #$01
    STA     PLAYER_HALT_GAME
    JSR     OBJECT_DO_HALTED
    LDA     #$00
    STA     PLAYER_HALT_GAME
    RTS
@wake:
    LDA     #$00
    STA     WV_ASLEEP,x
@normal:
    JMP     OBJECT_DO_NORMAL
@halted:
    JMP     OBJECT_DO_HALTED

; ---------------------------------------------------------------------------- ;
; The enemies the game makes at the screen's edges (option margin_edge_spawns): the Spike Cheeps
; (LevelEvent_SpikeCheep, $BD7F of bank 5) and the Parabeetles ($BDDB), in place of LDA
; Horz_Scroll_Hi / ADC #0 / STA Objects_XHi,X (the carry of the ADD of the edge's x before; Y 0
; the left edge, 1 the right one, kept): made that much further out, at the wide view's edge.
wide_edge_x:
    LDA     HORZ_SCROLL_HI
    ADC     #$00
    STA     OBJECTS_XHI,x
    LDA     WV_EDGE
    BEQ     @done
    CPY     #$00
    BNE     @right
    LDA     OBJECTS_X,x
    SEC
    SBC     WV_ME16_LO
    STA     OBJECTS_X,x
    LDA     OBJECTS_XHI,x
    SBC     WV_ME16_HI
    STA     OBJECTS_XHI,x
    RTS
@right:
    LDA     OBJECTS_X,x
    CLC
    ADC     WV_ME16_LO
    STA     OBJECTS_X,x
    LDA     OBJECTS_XHI,x
    ADC     WV_ME16_HI
    STA     OBJECTS_XHI,x
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the aid smooth_scroll, option bit 3, a component of its own;
; GraphicsBuf_Prep_And_WaitVSync, $96F3 of bank 30, in place of LDA #1 / STA VBlank_TickEn, the
; frame's work done): the camera of the picture coming, Horz_Scroll, reported to Zaxnes (status
; $57F0 last) in a level that scrolls across. The game scrolls by whole pixels; while the screen
; follows Mario, its fraction is his (Player_XVelFrac, his x's). The screen follows him from a
; frame both moved as far (WV_LOCK set) until a frame one moves and not the other; a frame
; neither moved keeps the state: slow, the screen moves a pixel every other frame, and the frames
; between still have his fraction, which grows (without them the picture went back a fraction of
; a pixel each other frame and shook; found with 3Mix's pack, owner's movie of 2026-12-30).
wide_smooth:
    LDA     LEVEL_TILESET
    BEQ     @done
    LDA     LEVEL_VERTICAL
    BNE     @done
    LDA     HORZ_SCROLL
    STA     REPORT + 1
    LDA     HORZ_SCROLL_HI
    STA     REPORT + 2
    LDA     HORZ_SCROLL                 ; the screen's move this frame
    SEC
    SBC     WV_CAM_PREV
    STA     WV_T0
    LDA     PLAYER_X                    ; Mario's
    SEC
    SBC     WV_PX_PREV
    CMP     WV_T0
    BNE     @loose
    LDA     WV_T0
    BEQ     @state                      ; neither moved: the state kept
    LDA     #$01                        ; both as far: the screen follows him
    BNE     @set
@loose:
    LDA     #$00
@set:
    STA     WV_LOCK
@state:
    LDA     WV_LOCK
    BEQ     @still
    LDA     PLAYER_XVEL_FRAC
    JMP     @fraction
@still:
    LDA     #$00
@fraction:
    STA     REPORT + 3
    LDA     #$03
    STA     REPORT
    LDA     HORZ_SCROLL
    STA     WV_CAM_PREV
    LDA     PLAYER_X
    STA     WV_PX_PREV
@done:
    LDA     #$01
    STA     VBLANK_TICK_EN
    RTS

; ---------------------------------------------------------------------------- ;
; Mario's fireballs and hammers (bank 7, the two projectile slots, X the slot). The game keeps
; their x on 8 bits, relative to the screen, and removes one near either edge: here each gets a
; high byte (WV_PROJ_HI), kept as the game moves it, and goes on to the wide view's edges, where
; it is drawn (its sprite's high byte), meets the level's tiles and hits the enemies there, as
; the game's tests in 16 bits. With the option mario_attacks_4_3, and in a vertical level, the
; game's screen (the 16-bit tests still keep a projectile from hitting an enemy of the margins).

; Thrown (PRG007_A2C7, in place of LDA Player_X / ADD #4 / STA PlayerProj_X,X): Mario's x + 4.
wide_proj_spawn:
    LDA     PLAYER_X
    CLC
    ADC     #$04
    STA     PLAYER_PROJ_X,x
    LDA     PLAYER_XHI
    ADC     #$00
    STA     WV_PROJ_HI,x
    RTS

; The hammer's move (PRG007_A3AD, in place of ADC PlayerProj_X,X / STA PlayerProj_X,X; A the
; whole pixels, sign extended to 8 bits, the carry the fraction's).
wide_proj_hammer:
    STA     WV_T0
    ADC     PLAYER_PROJ_X,x
    STA     PLAYER_PROJ_X,x
    LDA     #$00
    BIT     WV_T0
    BPL     @right
    LDA     #$FF
@right:
    ADC     WV_PROJ_HI,x
    STA     WV_PROJ_HI,x
    RTS

; The fireball's move (PRG007_A3C0, in place of LDA PlayerProj_X,X / ADD PlayerProj_XVel,X /
; STA PlayerProj_X,X).
wide_proj_fire:
    LDA     PLAYER_PROJ_XVEL,x
    STA     WV_T0
    CLC
    ADC     PLAYER_PROJ_X,x
    STA     PLAYER_PROJ_X,x
    LDA     #$00
    BIT     WV_T0
    BPL     @right
    LDA     #$FF
@right:
    ADC     WV_PROJ_HI,x
    STA     WV_PROJ_HI,x
    RTS

; Kept or removed (PRG007_A3DB, in place of LDA PlayerProj_X,X / SUB Horz_Scroll / STA Temp_Var2 /
; ADD #11 / CMP #19, which a BGE to the drawing follows; the game removes it 8 pixels short of the
; left edge or 11 short of the right one). Temp_Var2 gets its x on the screen, WV_EST that x on 16
; bits (for its sprites' high bytes), WV_PDHI the high byte of x + 4 (the x the game tests with).
; Kept within 8 - M to 244 + M (C set, A the game's x + 11).
wide_proj_common:
    LDA     PLAYER_PROJ_X,x
    SEC
    SBC     HORZ_SCROLL
    STA     TEMP_VAR2
    STA     WV_EST_LO
    LDA     WV_PROJ_HI,x
    SBC     HORZ_SCROLL_HI
    STA     WV_EST_HI
    LDA     TEMP_VAR2
    CLC
    ADC     #$04
    LDA     WV_EST_HI
    ADC     #$00
    STA     WV_PDHI
    LDA     WV_MP
    BNE     @wide
    LDA     TEMP_VAR2                   ; the game's test
    CLC
    ADC     #11
    CMP     #19
    RTS
@wide:
    LDA     WV_EST_LO                   ; x + M - 8, 16-bit: negative, removed
    CLC
    ADC     WV_MP
    STA     WV_T0
    LDA     WV_EST_HI
    ADC     #$00
    STA     WV_T1
    LDA     WV_T0
    SEC
    SBC     #$08
    STA     WV_T0
    LDA     WV_T1
    SBC     #$00
    BMI     @removed
    STA     WV_T1
    LDA     WV_MP                       ; and past 236 + 2 M
    ASL     A
    STA     WV_DEL_HI
    LDA     #$00
    ROL     A
    STA     WV_SAVE_X
    LDA     WV_DEL_HI
    CLC
    ADC     #237
    STA     WV_DEL_HI
    LDA     WV_SAVE_X
    ADC     #$00
    STA     WV_SAVE_X
    LDA     WV_T0
    CMP     WV_DEL_HI
    LDA     WV_T1
    SBC     WV_SAVE_X
    BCS     @removed
    LDA     TEMP_VAR2
    CLC
    ADC     #11
    SEC
    RTS
@removed:
    CLC
    RTS

; Its sprite (PRG007_A48C, in place of STA Sprite_RAM + 2,Y; the carry, hammer or fireball, kept):
; the high byte of its x.
wide_proj_sprite:
    PHP
    STA     SPRITE_RAM + 2,y
    JSR     wide_sprite_high_any
    PLP
    RTS

; The tile it meets (Fireball_DetectWorld, PRG007_A50D, in place of LDA Horz_Scroll_Hi / ADC #0;
; the carry of Temp_Var14 + Horz_Scroll): the screen of the level its x is in, 0-15.
wide_proj_world:
    LDA     HORZ_SCROLL_HI
    ADC     WV_PDHI
    BPL     @level
    LDA     #$00
@level:
    CMP     #$10
    BCC     @done
    LDA     #$0F
@done:
    RTS

; An enemy it hits (PlayerProj_HitObject, PRG007_A6A1, in place of LDA Temp_Var14 / SUB
; Objects_SpriteX,Y; Y the object, a CMP with the box's width follows): the difference of their
; x on 16 bits; $FF when it is not within 256 pixels.
wide_proj_hitx:
    LDA     OBJECTS_X,y
    SEC
    SBC     HORZ_SCROLL
    STA     WV_T0
    LDA     OBJECTS_XHI,y
    SBC     HORZ_SCROLL_HI
    STA     WV_T1
    LDA     TEMP_VAR14
    SEC
    SBC     WV_T0
    STA     WV_T0
    LDA     WV_PDHI
    SBC     WV_T1
    BNE     @far
    LDA     WV_T0
    RTS
@far:
    LDA     #$FF
    RTS

; Its poof (PRG007_A730, in place of ADD #8 / STA Sprite_RAM + 7,Y; the left sprite's x written):
; both sprites' high bytes.
wide_proj_poof:
    CLC
    ADC     #$08
    STA     SPRITE_RAM + 7,y
    LDA     PLAYER_PROJ_X,x
    SEC
    SBC     HORZ_SCROLL
    STA     WV_EST_LO
    LDA     WV_PROJ_HI,x
    SBC     HORZ_SCROLL_HI
    STA     WV_EST_HI
    JSR     wide_sprite_high_any
    INY
    INY
    INY
    INY
    JSR     wide_sprite_high_any
    DEY
    DEY
    DEY
    DEY
    RTS

; ---------------------------------------------------------------------------- ;
; The slot a level's object is created in (Level_ObjectsSpawnByScroll, PRG005_B911, in place of
; its search of slots 4 to 0, which goes on at PRG005_B91E with X or gives up, the object left for
; later): the same, but during the pass ahead, with the option margin_reserve, only when two
; slots are free, so that the enemies of the game's own column always find one, as in the game.
; C set and X the slot when there is one.
wide_spawn_slot:
    LDA     WV_AHEAD                    ; the pass ahead with the reserve: an enemy it knows goes
    BEQ     @slots                      ; there, the picture of its kind at hand, or none when
    LDA     WV_SLOTLESS                 ; fewer than two slots are free (else it is made in one,
    BEQ     @slots                      ; for its picture, and taken out of it once drawn)
    LDA     LEVEL_OBJECTS - 1,y
    JSR     wide_slotless_id
    BCC     @slots
    LDA     LEVEL_OBJECTS - 1,y
    JSR     wide_pic_find
    BCS     @reserve
    LDA     #$00
    STA     WV_T0
    LDX     #LEVEL_SLOTS - 1
@free:
    LDA     OBJECTS_STATE,x
    BNE     @free_next
    INC     WV_T0
@free_next:
    DEX
    BPL     @free
    LDA     WV_T0
    CMP     #$02
    BCS     @find
    LDX     #$FF
@reserve:
    STX     WV_R0                       ; the picture
    JSR     wide_reserve_free
    BCC     @none                       ; the reserve full: left to the game
    LDA     TEMP_VAR1
    STA     RS_XLO,x
    LDA     TEMP_VAR7
    STA     RS_XHI,x
    LDA     LEVEL_OBJECTS + 1,y         ; the row: y = row * 16
    PHA
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    STA     RS_YHI,x
    PLA
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    STA     RS_YLO,x
    LDA     WV_R0
    STA     RS_PIC,x
    LDA     TEMP_VAR2
    STA     RS_IDX,x
    LDA     #$01
    STA     RS_USED,x
    LDX     TEMP_VAR2                   ; made, for the game
    LDA     LEVEL_OBJECTS_SPAWNED,x
    ORA     #$80
    STA     LEVEL_OBJECTS_SPAWNED,x
    PLA                                 ; and on to the list's next object: no slot was taken
    PLA
    JMP     SPAWN_NEXT
@slots:
    LDA     #$00
    STA     WV_T0
    LDX     #LEVEL_SLOTS - 1            ; how many are free
@count:
    LDA     OBJECTS_STATE,x
    BNE     @busy
    INC     WV_T0
@busy:
    DEX
    BPL     @count
    LDA     WV_T0
    BEQ     @none
    CMP     #$02
    BCS     @find
    LDA     WV_AHEAD                    ; one only: the game's pass, or the option off
    BEQ     @find
    LDA     WV_KEEP
    BNE     @none
@find:
    LDX     #LEVEL_SLOTS - 1
@slot:
    LDA     OBJECTS_STATE,x
    BEQ     @found
    DEX
    BPL     @slot
@none:
    CLC
    RTS
@found:
    SEC
    RTS

;; ---------------------------------------------------------------------------- ;
; The reserve (option margin_freeze_slotless, with margin_freeze). The pass ahead puts an enemy it
; knows (wide_slotless_id) in none of the game's five slots: only its x, y and index in the
; level's list are noted, as the game would put them in a slot (PRG005_B91E), and the object is
; marked made. Each frame it is drawn frozen in the second sprite page, from the picture of its
; kind; when none was taken yet, the enemy is made in a slot as before (two being free), drawn
; there asleep two frames, its sprites taken as its kind's picture, and the slot freed. Once it
; comes to the game's own window (-32 to 272 of the screen), it is given back to the game: no
; longer marked made, the game's own column makes it, as in the game, if a slot is free there
; (else it is gone, as it would be at the game's column). Out past the margin it is given back
; too. Mario and his attacks go through a frozen enemy: the game has none there.

; Whether the reserve takes an object of id A (the walking, hopping and flying enemies, the
; Bros, the Piranhas): C set. X and Y kept.
wide_slotless_id:
    CMP     #$6C                        ; the troopas to the Paragoomba
    BCC     @low
    CMP     #$74
    BCC     @yes
    CMP     #$7A                        ; the big troopas and Goomba
    BCC     @no
    CMP     #$7D
    BCC     @yes
    CMP     #$7E                        ; the big hopper
    BEQ     @yes
    CMP     #$80                        ; the flying green Paratroopa, the Hammer and Boomerang Bros
    BCC     @no
    CMP     #$83
    BCC     @yes
    CMP     #$86                        ; the Sledge and Fire Bros
    BCC     @no
    CMP     #$88
    BCC     @yes
    CMP     #$A0                        ; the Piranhas
    BCC     @no
    CMP     #$A8
    RTS                                 ; C clear below $A8
@low:
    CMP     #$3F                        ; Dry Bones
    BEQ     @yes
@no:
    CLC
    RTS
@yes:
    SEC
    RTS

; The picture of id A: C set and X it. Y kept.
wide_pic_find:
    LDX     #PC_COUNT - 1
@find:
    CMP     PC_ID,x
    BEQ     @found
    DEX
    BPL     @find
    CLC
    RTS
@found:
    SEC
    RTS

; A free entry of the reserve: C set and X it. Y kept.
wide_reserve_free:
    LDX     #RS_COUNT - 1
@find:
    LDA     RS_USED,x
    BEQ     @found
    DEX
    BPL     @find
    CLC
    RTS
@found:
    SEC
    RTS

; Entry X given back to the game: its object no longer marked made, the entry free.
wide_reserve_drop:
    LDA     #$00
    STA     RS_USED,x
    LDY     RS_IDX,x
    LDA     LEVEL_OBJECTS_SPAWNED,y
    AND     #$7F
    STA     LEVEL_OBJECTS_SPAWNED,y
    RTS

; The entries given back to the game (wide_spawn_twice, before the game's own pass): those within
; its window, from its left look-ahead column to its right one (the screen's x - 32 and + 272,
; rounded down to 16, as Level_ObjectsSpawnByScroll), or further than 32 pixels past the
; margin's. WV_R0/R1 the right column, R2/R3 the left one, R4/R5 the entry's, R6 scratch.
wide_reserve_back:
    LDA     HORZ_SCROLL
    CLC
    ADC     #$10
    AND     #$F0
    STA     WV_R0
    LDA     HORZ_SCROLL_HI
    ADC     #$01
    STA     WV_R1
    LDA     HORZ_SCROLL
    SEC
    SBC     #$20
    AND     #$F0
    STA     WV_R2
    LDA     HORZ_SCROLL_HI
    SBC     #$00
    STA     WV_R3
    LDX     #RS_COUNT - 1
@entry:
    LDA     RS_USED,x
    BEQ     @next
    LDA     RS_XLO,x
    AND     #$F0
    STA     WV_R4
    LDA     RS_XHI,x
    STA     WV_R5
    LDA     WV_R0                       ; past the right column?
    CMP     WV_R4
    LDA     WV_R1
    SBC     WV_R5
    BCC     @right
    LDA     WV_R4                       ; short of the left one?
    CMP     WV_R2
    LDA     WV_R5
    SBC     WV_R3
    BCC     @left
@back:
    JSR     wide_reserve_drop
    JMP     @next
@right:
    LDA     WV_R4                       ; how far past it, beyond the margin + 32: back
    SEC
    SBC     WV_R0
    STA     WV_R6
    LDA     WV_R5
    SBC     WV_R1
    JMP     @far
@left:
    LDA     WV_R2
    SEC
    SBC     WV_R4
    STA     WV_R6
    LDA     WV_R3
    SBC     WV_R5
@far:
    STA     WV_T1                       ; the distance (R6, T1) >= the margin + 32: far
    LDA     WV_ME16_LO
    CLC
    ADC     #$20
    STA     WV_T0
    LDA     WV_ME16_HI
    ADC     #$00
    PHA
    LDA     WV_R6
    CMP     WV_T0
    PLA
    STA     WV_T0
    LDA     WV_T1
    SBC     WV_T0
    BCS     @back
@next:
    DEX
    BPL     @entry
    RTS

; The sprite block of object X this frame into Y (as wide_frame_end takes it).
wide_block:
    LDA     OBJECT_SPR_RAM,x
    SEC
    SBC     WV_SPR_BASE,x
    BEQ     @given
    CMP     #$08
    BEQ     @given
    LDA     OBJECT_SPR_RAM,x
    TAY
    RTS
@given:
    LDY     WV_SPR_BASE,x
    RTS

; The enemies in a slot for their picture only (wide_frame_end): once drawn asleep two frames,
; their sprites become their kind's picture, the enemy goes to the reserve and its slot is freed
; (still marked made). Awake meanwhile (Mario near), it stays the game's.
wide_borrowed:
    LDA     WV_SLOTLESS
    BNE     @on
    RTS
@on:
    LDX     #LEVEL_SLOTS - 1
@slot:
    LDA     WV_BORROW,x
    BNE     @n1
    JMP     @next
@n1:
    LDA     WV_ASLEEP,x
    BNE     @asleep
    STA     WV_BORROW,x
    BNE     @n2
    JMP     @next
@n2:
@asleep:
    LDA     OBJECTS_STATE,x
    CMP     #$02
    BCS     @n3
    JMP     @next
@n3:
    LDA     OBJECTS_SPR_HVIS,x          ; drawn whole: none of its columns off the wide view (it
    BEQ     @whole                      ; comes in from past it), and a sprite of its block shown
    JMP     @next
@whole:
    JSR     wide_block
    LDA     #OBJECT_SPRITES
    STA     WV_R0
@drawn:
    LDA     SPRITE_RAM,y
    CMP     #$F0
    BCC     @shown
    INY
    INY
    INY
    INY
    DEC     WV_R0
    BNE     @drawn
    BNE     @n4
    JMP     @next
@n4:
@shown:
    INC     WV_BORROW,x
    LDA     WV_BORROW,x
    CMP     #$03
    BCS     @n5
    JMP     @next
@n5:
    STX     WV_RE
    JSR     wide_reserve_free
    BCC     @kept                       ; the reserve full: it stays in its slot
    STX     WV_R6
    LDX     WV_RE
    JSR     wide_pic_take               ; X the picture
    TXA
    LDX     WV_R6
    STA     RS_PIC,x
    LDY     WV_RE
    LDA     OBJECTS_X,y
    STA     RS_XLO,x
    LDA     OBJECTS_XHI,y
    STA     RS_XHI,x
    LDA     OBJECTS_Y,y
    STA     RS_YLO,x
    LDA     OBJECTS_YHI,y
    STA     RS_YHI,x
    LDA     OBJECTS_SPAWN_IDX,y
    STA     RS_IDX,x
    LDA     #$01
    STA     RS_USED,x
    LDX     WV_RE
    LDA     #$00                        ; the slot freed
    STA     OBJECTS_STATE,x
    STA     WV_ASLEEP,x
    STA     WV_BORROW,x
    BNE     @n6
    JMP     @next
@n6:
@kept:
    LDX     WV_RE
    LDA     #$00
    STA     WV_BORROW,x
@next:
    DEX
    BMI     @off
    JMP     @slot
@off:
    RTS

; The picture of object X's kind taken from its sprites this frame: X gets the picture. Its id's
; own, or the next one in turn (the entries that showed that one then show none).
wide_pic_take:
    LDA     LEVEL_OBJECT_ID,x
    STX     WV_R5
    JSR     wide_pic_find
    BCS     @have
    LDX     PC_NEXT                     ; a new one
    INX
    CPX     #PC_COUNT
    BCC     @new
    LDX     #$00
@new:
    STX     PC_NEXT
    STA     PC_ID,x
    LDY     #RS_COUNT - 1               ; the entries that showed what it was
@unlink:
    TXA
    CMP     RS_PIC,y
    BNE     @unlinked
    LDA     #$FF
    STA     RS_PIC,y
@unlinked:
    DEY
    BPL     @unlink
@have:
    STX     WV_R4                       ; the picture
    TXA                                 ; its first byte: picture * 24
    ASL     A
    ASL     A
    ASL     A
    STA     WV_R3
    ASL     A
    CLC
    ADC     WV_R3
    STA     WV_R3
    LDX     WV_R5
    LDA     OBJECTS_Y,x                 ; the object's y and x on the screen, as it draws
    SEC
    SBC     LEVEL_VERT_SCROLL
    STA     WV_R1
    LDA     OBJECTS_X,x
    SEC
    SBC     HORZ_SCROLL
    STA     WV_R2
    JSR     wide_block
    LDA     #OBJECT_SPRITES
    STA     WV_R0
    LDX     WV_R3
@sprite:
    LDA     SPRITE_RAM,y
    CMP     #$F0
    BCC     @shown
    LDA     #$80
    BNE     @dy
@shown:
    SEC
    SBC     WV_R1
@dy:
    STA     PC_SPR,x
    LDA     SPRITE_RAM + 1,y
    STA     PC_SPR + 1,x
    LDA     SPRITE_RAM + 2,y
    STA     PC_SPR + 2,x
    LDA     SPRITE_RAM + 3,y
    SEC
    SBC     WV_R2
    STA     PC_SPR + 3,x
    INY
    INY
    INY
    INY
    INX
    INX
    INX
    INX
    DEC     WV_R0
    BNE     @sprite
    LDX     WV_R4
    RTS

; The reserve each frame (wide_frame_end): the entries the game no longer marks made dropped (a
; level started again), all of them off the option or on the world map; the others drawn frozen
; in the second sprite page, grey with margin_freeze_tint. The page's other sprites hidden.
wide_reserve_frame:
    LDA     #$00
    STA     WV_RN
    LDA     WV_SLOTLESS
    BEQ     @clear
    LDA     WV_M
    BEQ     @clear
    LDA     LEVEL_TILESET
    BNE     @entries
@clear:
    LDX     #RS_COUNT - 1
    LDA     #$00
@clear_entry:
    STA     RS_USED,x
    DEX
    BPL     @clear_entry
    JMP     @hide
@entries:
    LDX     #RS_COUNT - 1
@entry:
    LDA     RS_USED,x
    BEQ     @next
    LDY     RS_IDX,x
    LDA     LEVEL_OBJECTS_SPAWNED,y
    BMI     @valid
    LDA     #$00
    STA     RS_USED,x
    BEQ     @next
@valid:
    LDA     RS_PIC,x
    CMP     #PC_COUNT
    BCS     @next
    STX     WV_RE
    JSR     wide_reserve_draw
    LDX     WV_RE
@next:
    DEX
    BPL     @entry
@hide:
    LDY     WV_RN
@hide_sprite:
    LDA     #$F8
    STA     EXTRA_OAM,y
    LDA     #$00
    STA     EXTRA_HI + 1,y
    INY
    INY
    INY
    INY
    BNE     @hide_sprite
    RTS

; Entry X drawn from its picture: each sprite at the entry's place on the screen plus its offsets,
; those off the screen's rows left out.
wide_reserve_draw:
    LDA     RS_PIC,x                    ; picture * 24
    ASL     A
    ASL     A
    ASL     A
    STA     WV_R3
    ASL     A
    CLC
    ADC     WV_R3
    STA     WV_R3
    LDA     RS_YLO,x                    ; its y on the screen, 16-bit
    SEC
    SBC     LEVEL_VERT_SCROLL
    STA     WV_R1
    LDA     RS_YHI,x
    SBC     LEVEL_VERT_SCROLL_HI
    STA     WV_R2
    LDA     RS_XLO,x                    ; its x on the screen, 16-bit
    SEC
    SBC     HORZ_SCROLL
    STA     WV_R4
    LDA     RS_XHI,x
    SBC     HORZ_SCROLL_HI
    STA     WV_R5
    LDA     #OBJECT_SPRITES
    STA     WV_R0
    LDX     WV_R3
@sprite:
    LDA     PC_SPR,x
    CMP     #$80
    BEQ     @skip
    LDY     #$00                        ; y = the entry's + dy, on the screen's rows only
    ORA     #$00
    BPL     @dy_pos
    DEY
@dy_pos:
    STY     WV_R6
    CLC
    ADC     WV_R1
    STA     WV_T0
    LDA     WV_R2
    ADC     WV_R6
    BNE     @skip
    LDA     WV_T0
    CMP     #$F0
    BCS     @skip
    LDY     WV_RN                       ; (8 entries of 6 sprites: the page never full)
    LDA     WV_T0
    STA     EXTRA_OAM,y
    LDA     PC_SPR + 1,x
    STA     EXTRA_OAM + 1,y
    LDA     PC_SPR + 2,x
    STA     EXTRA_OAM + 2,y
    LDA     #$00                        ; x = the entry's + dx
    STA     WV_R6
    LDA     PC_SPR + 3,x
    BPL     @dx_pos
    DEC     WV_R6
@dx_pos:
    CLC
    ADC     WV_R4
    STA     EXTRA_OAM + 3,y
    LDA     WV_R5
    ADC     WV_R6
    STA     EXTRA_HI,y
    LDA     WV_TINT_ON
    BEQ     @flags
    LDA     #$01
@flags:
    STA     EXTRA_HI + 1,y
    TYA
    CLC
    ADC     #$04
    STA     WV_RN
@skip:
    INX
    INX
    INX
    INX
    DEC     WV_R0
    BNE     @sprite
    RTS

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Super Mario Bros. 3 (USA) (Rev 1) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Super Mario Bros. 3 (USA) (Rev 1).nes> [out.bps]
       python -I tools/build.py <Super Mario Bros. 3 (USA) (Rev 1), (Japan), (Japan) (Rev 1) or
                                 (Europe).nes> --pack <out.zxpk> [--ntsc]

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH): the FIXED segment
   for $E240 of PRG bank 31 (the last 8 KiB bank, fixed at $E000; free space), the WINDOW segment
   for $5800, 2 KiB the widescreen extension's PRG window shows there, taken from the free end of
   PRG bank 25 (16 KiB bank 12, from its page $36). WIDE_DEFINES (comma-separated) is passed to
   ca65 as -D symbols (LAG_TRACE: a build that counts the lag frames).
2. Writes both into the game's free space (checked to be all $FF) and the hooks into its code
   (each checked against the bytes it replaces). The ROM keeps its size and layout.
3. Writes build/smb3wide.nes and, if asked, the BPS patch (data without iNES header).

With --pack, a Zaxnes hack pack, format 2, instead, written by Zaxnes' shared builder
(tools/hackpack.py of Zaxnes, its folder in the environment variable ZAXNES_TOOLS): MMC3 and MMC5,
each hook a 16 KiB bank and a CPU address; src/wide.s assembled with PACK, the WINDOW segment only,
for $2000: the zone fantôme, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked and at $3000-$3FFF (no FIXED, and the game's NMI left alone: the settings are made at the
end of the frame's work). The hooks, each with the game's bytes it replaces, checked by Zaxnes
before it applies them, are the "widescreen" component in three groups, "core" (Base: the
objects' sprites in the margins), "enemies" (Enemies in the margins: created and deleted as far
out as the margin) and "mario" (Mario in the margins: his limit on the screen), each with checks
of the game's code the hack relies on; the testing aids are components of their own, without
code ("level_select": the title's dead A+B test made B's way into the debug menu;
"invincible": the hurt test's OR of the game's debug invincibility made an OR of 1). Nothing goes
in the game's free space and the ROM keeps its size. A pack per build whose code moved: the USA
one (Rev 1, which the first revision takes by its bytes), Japan's two revisions (-D JAPAN) and
Europe's (-D EUROPE, PAL; --ntsc: the same for the ROMs of its code whose header says NTSC).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x2E6301ED
JAPAN = 0xE7DDFEE3
JAPAN_REV1 = 0x52E2B5E0
EUROPE = 0x1ED5C801
PRG_SIZE = 0x40000
CHR_SIZE = 0x20000
BANK_8K = 0x2000
FIXED_START = 0xE240                # free space of bank 31 (padding before a DMC sample)
FIXED_SIZE = 0x80
WINDOW_START = 0x5800
WINDOW_SIZE = 0x800
WINDOW_AT = 25 * BANK_8K + 0x1600   # free space at the end of bank 25 (16 KiB bank 12, page $36)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def offset(bank, address):
    """Where `address` of the game's 8 KiB PRG bank `bank` lies in the PRG-ROM."""
    return bank * BANK_8K + (address & (BANK_8K - 1))


def hooks(sym, pack=False):
    """The patches of the game's PRG-ROM: (bank, address, original bytes, new bytes)."""
    out = []

    def put(bank, address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new))

    if not pack:
        # NMI: the extension unlocked and set for the frame, then the game's NMI
        # (JMP PRG030_SUB_9F40).
        put(31, 0xF496, '4c 40 9f', jmp(sym['fixed_nmi']))
    # An object's sprite columns: those within the margins shown too (Object_DetermineHorzVisY).
    put(0, 0xD7B8, 'a9 00 9d 51 06', jmp(sym['wide_horz_vis']))
    # The end of the frame's work: the high bytes of the objects' sprites
    # (GraphicsBuf_Prep_And_WaitVSync).
    put(30, 0x96E5, 'a5 5e 0a a8', jsr(sym['wide_frame_end']))
    # The sprite block an object gets, kept (Objects_HandleScrollAndUpdate).
    put(0, 0xC9BC, 'b9 01 c4 9d 8f 05', jsr(sym['wide_spr_base']))
    # The sprites an object's draw routines write: who drew them (Object_Draw16x16Sprite,
    # Object_Draw24x16Sprite).
    put(0, 0xD680, 'a5 04 4a', jsr(sym['wide_own2']))
    put(0, 0xD6C7, 'a5 04 4a', jsr(sym['wide_own3']))
    # Objects created as far ahead as the margin (Level_ObjectsSpawnByScroll)...
    put(5, 0xB838, 'a5 fd 18 79 32 b8 29 f0 85 05 a5 12 79 34 b8',
        jsr(sym['wide_spawn_ahead']) + jmp(0xB847))
    # ... an object between the game's column and the column ahead too ...
    put(5, 0xB884, '0a 0a 0a 0a c5 05', jsr(sym['wide_spawn_test']))
    # ... the game's own column too, after (PRG005_B82E, JMP Level_ObjectsSpawnByScroll) ...
    put(5, 0xB82E, '4c 36 b8', jmp(sym['wide_spawn_twice']))
    # ... and deleted that much further (Object_DeleteOffScreen).
    put(0, 0xD40F, 'a5 fd 18 79 cc d3', jsr(sym['wide_delete_low']))
    put(0, 0xD41E, '79 d2 d3', jsr(sym['wide_delete_high']))
    # The slot an object of the level gets: during the pass ahead, one left free for the game's
    # column (PRG005_B911's search; option margin_reserve).
    put(5, 0xB911, 'a2 04 bd 61 06 f0 06 ca 10 f8 4c 56 b9',
        jsr(sym['wide_spawn_slot']) + bytes([0x90, 0x03]) + jmp(0xB91E) + jmp(0xB956))
    # The enemies the pass ahead made asleep until the game's window (ObjState_Normal; option
    # margin_freeze).
    put(0, 0xD507, 'a5 ce f0 03 4c 20 d5', jmp(sym['wide_normal']))
    # The Spike Cheeps and Parabeetles made at the wide view's edges (LevelEvent_SpikeCheep,
    # LevelEvent_Parabeetles; option margin_edge_spawns).
    put(5, 0xBD7F, 'a5 12 69 00 95 76', jsr(sym['wide_edge_x']))
    put(5, 0xBDDB, 'a5 12 69 00 95 76', jsr(sym['wide_edge_x']))
    # The special objects an object creates: only from the original screen.
    put(0, 0xC454, '20 54 dd', jsr(sym['wide_original_offscreen']))
    put(3, 0xB0C1, '20 54 dd', jsr(sym['wide_original_offscreen']))
    put(4, 0xA5E6, 'bd 51 06', jsr(sym['wide_original_hoffscreen']))
    # Mario's right limit on the screen: the wide view's (PRG008_B1CE).
    put(8, 0xB1CE, 'a5 ab a4 bd', jmp(sym['wide_player_limit']))
    # ... and where the screen scrolls by itself (AScroll_MovePlayer); crushed only off the left.
    put(9, 0xBCC0, 'a5 ab c9 10 90 04 c9 e0 90 16', jmp(sym['wide_ascroll_edge']))
    put(8, 0xA45A, 'a5 ab c9 f8', jsr(sym['wide_crushed']))
    # Mario's fireballs and hammers to the wide view's edges: their x's high byte when thrown and
    # moved, kept or removed, drawn, the tile they meet, the enemy they hit, the poof (bank 7).
    put(7, 0xA2C7, 'a5 90 18 69 04 9d e5 7c', jsr(sym['wide_proj_spawn']))
    put(7, 0xA3AD, '7d e5 7c 9d e5 7c', jsr(sym['wide_proj_hammer']))
    put(7, 0xA3C0, 'bd e5 7c 18 7d e9 7c 9d e5 7c', jsr(sym['wide_proj_fire']))
    put(7, 0xA3DB, 'bd e5 7c 38 e5 fd 85 01 18 69 0b c9 13', jsr(sym['wide_proj_common']))
    put(7, 0xA48C, '99 02 02', jsr(sym['wide_proj_sprite']))
    put(7, 0xA50D, 'a5 12 69 00', jsr(sym['wide_proj_world']))
    put(7, 0xA6A1, 'a5 0d 38 f9 ac 00', jsr(sym['wide_proj_hitx']))
    put(7, 0xA730, '18 69 08 99 07 02', jsr(sym['wide_proj_poof']))
    if not pack:
        # Options: the level select on the title screen (Title_Do1P2PMenu).
        put(24, 0xAC35, 'a5 f8 29 c0 c9 c0 d0 05 ea ea ea ea ea',
            jsr(sym['wide_title']) + jmp(0xAC42))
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


def assemble(pack=False, extra=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    fixed_bin = os.path.join(build, 'fixed.bin')
    window_bin = os.path.join(build, 'window.bin')
    fixed_memory = ('' if pack else
                    f'  FIXED: start = ${FIXED_START:04X}, size = ${FIXED_SIZE:04X}, fill = yes, '
                    f'fillval = $FF, file = "{wsl_path(fixed_bin)}";\n')
    open(cfg, 'w', newline='\n').write(
        'MEMORY {\n' + fixed_memory +
        f'  WINDOW: start = ${PACK_START if pack else WINDOW_START:04X}, '
        f'size = ${PACK_SIZE if pack else WINDOW_SIZE:04X}, fill = yes, fillval = $FF, '
        f'file = "{wsl_path(window_bin)}";\n'
        '}\n'
        'SEGMENTS {\n' + ('' if pack else '  FIXED: load = FIXED, type = ro;\n') +
        '  WINDOW: load = WINDOW, type = ro;\n'
        '}\n')
    obj = os.path.join(build, 'wide.o')
    labels = os.path.join(build, 'wide.labels')
    defines = ['-D', 'PACK'] if pack else []
    for name in extra:
        defines += ['-D', name]
    for name in os.environ.get('WIDE_DEFINES', '').split(','):
        if name:
            defines += ['-D', name]
    subprocess.run(tool('ca65') + ['-g'] + defines +
                   [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-Ln', wsl_path(labels), wsl_path(obj)],
                   check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return None if pack else open(fixed_bin, 'rb').read(), open(window_bin, 'rb').read(), sym


# The builds a pack is made for: the game's name, its TV region, the -D symbols of its code, and
# where its code the hack hooks or checks moved from the USA's: (8 KiB bank, first address, end,
# bytes later), and the hooks whose original bytes differ (a JSR's target moved).
BUILDS = {
    SOURCE_CRC: ('Super Mario Bros. 3 (USA) (Rev 1)', 'ntsc', (), (), {}),
    JAPAN_REV1: ('Super Mario Bros. 3 (Japan) (Rev 1)', 'ntsc', ('JAPAN',),
                 ((30, 0x96E5, 0x96F7, -15), (8, 0xB1CE, 0xB214, -23),
                  (7, 0xA000, 0xC000, -4)),
                 {(0, 0xC454): '20 15 dd', (3, 0xB0C1): '20 15 dd'}),
    JAPAN: ('Super Mario Bros. 3 (Japan)', 'ntsc', ('JAPAN',),
            ((30, 0x96E5, 0x96F7, -15), (8, 0xB1CE, 0xB214, -23), (24, 0xAC35, 0xAC42, -39),
             (7, 0xA000, 0xC000, -4)),
            {(0, 0xC454): '20 15 dd', (3, 0xB0C1): '20 15 dd'}),
    EUROPE: ('Super Mario Bros. 3 (Europe)', 'pal', ('EUROPE',),
             ((30, 0x96E5, 0x96F7, -7), (8, 0xB1CE, 0xB214, -7)), {}),
}

# The hooks of the groups past the core: (8 KiB bank, address).
ENEMIES = {(5, 0xB838), (5, 0xB884), (5, 0xB82E), (0, 0xD40F), (0, 0xD41E), (0, 0xD507),
           (5, 0xBD7F), (5, 0xBDDB), (5, 0xB911)}
MARIO = {(8, 0xB1CE), (9, 0xBCC0), (8, 0xA45A), (7, 0xA2C7), (7, 0xA3AD), (7, 0xA3C0), (7, 0xA3DB),
         (7, 0xA48C), (7, 0xA50D), (7, 0xA6A1), (7, 0xA730)}

# The game's code and data the hack's code relies on, by group: (8 KiB bank, address, length),
# checked by Zaxnes to be the reference ROM's bytes. Core: Object_DetermineHorzVis's width from
# the object's group (which wide_original_hoffscreen repeats), the loop of Object_DetermineHorzVisY
# that wide_horz_vis stands for (to its RTS) and the widths it reads. Enemies: the look-ahead
# tables and the start of Level_ObjectsSpawnByScroll (which wide_spawn_twice calls), where
# wide_spawn_ahead goes on, the deletion limits. Mario: where wide_player_limit goes on (the
# game's limit, its velocity cut, what follows) and wide_ascroll_edge (the edges' code).
CHECKS = {
    'core': [(0, 0xD79E, 13), (0, 0xD7BD, 0x26), (0, 0xD792, 12)],
    'enemies': [(5, 0xB832, 6), (5, 0xB847, 4), (0, 0xD3CC, 12), (0, 0xD50E, 8), (0, 0xD520, 6),
                (5, 0xB91E, 2), (5, 0xB956, 1)],
    'mario': [(8, 0xB1D2, 10), (8, 0xB1FC, 12), (8, 0xB208, 3), (9, 0xBCCA, 0x2A),
              (7, 0xA3E8, 2), (7, 0xA3F0, 4), (7, 0xA6A7, 5), (7, 0xA513, 2)],
}

# The aids, without code: (8 KiB bank, address, the game's bytes, the new ones).
# Title_Do1P2PMenu's test of the second controller's A+B, whose action the game left as NOPs: B
# goes to the game's debug menu (LDA Pad_Input / AND #PAD_B / BEQ / LDA #7 / STA Title_State).
LEVEL_SELECT = (24, 0xAC35, 'a5 f8 29 c0 c9 c0 d0 05 ea ea ea ea ea',
                bytes.fromhex('a5 18 29 40 f0 04 a9 07 85 de'))
# The test of Mario's hurt: ORA Player_DebugNoHit / BNE (no hurt) made ORA #1.
INVINCIBLE = (0, 0xD9E4, '0d ff 7c', bytes.fromhex('09 01'))


def pack(data, crc, out, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    name, region, defines, moves, originals = BUILDS[crc]
    _, window, sym = assemble(pack=True, extra=defines)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    def moved(bank, address):
        for moved_bank, start, end, delta in moves:
            if bank == moved_bank and start <= address < end:
                return address + delta
        return address

    def place(bank, address):
        """The format's place of the build's (bank, address): a 16 KiB bank, the 8 KiB bank's
        half of it in the address."""
        address = moved(bank, address)
        return bank // 2, (address & ~0x2000) | ((bank & 1) << 13)

    # --ntsc: the European pack for the ROMs of its code whose header says NTSC.
    title = name + (' (NTSC)' if ntsc and region != 'ntsc' else '') + ' widescreen'
    pack = hackpack.Pack(title, window[:used], region='ntsc' if ntsc else region, mappers=(4, 5))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'mario': widescreen.group('mario', requires=['core'], label='Mario in the margins',
                                  label_fr='Mario dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    for bank, address, original, new in hooks(sym, pack=True):
        original = bytes.fromhex(originals.get((bank, address), original.hex()))
        group = ('enemies' if (bank, address) in ENEMIES else
                 'mario' if (bank, address) in MARIO else 'core')
        groups[group].hook(*place(bank, address), original, new)
    # The aid "Smooth scrolling" (option bit 3), a component of its own: the camera reported once
    # the frame's work is done (GraphicsBuf_Prep_And_WaitVSync's LDA #1 / STA VBlank_TickEn).
    smooth = pack.component('smooth_scroll').group('smooth_scroll',
                                                   label='Smooth scrolling (from game RAM)',
                                                   label_fr='Défilement lissé (RAM du jeu)')
    smooth.hook(*place(30, 0x96F3), bytes.fromhex('a9 01 85 1c'),
                jsr(sym['wide_smooth']) + bytes([NOP]))
    for key, (bank, address, original, new) in (('level_select', LEVEL_SELECT),
                                                ('invincible', INVINCIBLE)):
        pack.component(key).group(key).hook(*place(bank, address), original, new)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(group.hooks)) for group in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE + CHR_SIZE]
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not Super Mario Bros. 3 (USA) (Rev 1), (Japan), its Rev 1 or (Europe)'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(bytes(data), crc, sys.argv[3], ntsc='--ntsc' in sys.argv[4:])
        return
    assert crc == SOURCE_CRC, 'a pack only (--pack) for this build'
    fixed, window, sym = assemble()
    assert len(fixed) == FIXED_SIZE and len(window) == WINDOW_SIZE
    prg = bytearray(data[:PRG_SIZE])
    for at, code, what in [(offset(31, FIXED_START), fixed, 'bank 31'), (WINDOW_AT, window, 'bank 25')]:
        assert prg[at:at + len(code)] == bytes([0xFF]) * len(code), f"{what}: the space is not free"
        prg[at:at + len(code)] = code

    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    for bank, address, original, new in hooks(sym):
        if address in skip:
            continue
        at = offset(bank, address)
        assert prg[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        prg[at:at + len(new)] = new
    target = bytes(prg) + bytes(data[PRG_SIZE:])

    out = os.path.join(ROOT, 'build', 'smb3wide.nes')
    open(out, 'wb').write(bytes(image[:header]) + target)
    print(f'{out}: data CRC {zlib.crc32(target):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        patch = make_bps.make(bytes(data), target)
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


def make(source, target, moved=()):
    """`moved`: (target start, target end, source start) of data the build moved."""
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
