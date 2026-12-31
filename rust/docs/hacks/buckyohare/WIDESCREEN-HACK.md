# Bucky O'Hare: the widescreen hack

This document describes completely the modification of *Bucky O'Hare* (USA, Europe, Japan) that
Zaxnes ships as built-in hack packs. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the disassembly in `buckyoharewide/disasm/Yoshimaster96` (`SOURCE.txt`: its repository
and commit; the PRG of its three builds, `VER_USA`, `VER_EUR` and `VER_JPN`, rebuilt byte for
byte by the local assembler in `disasm/zaxnes-local`; the disassembly's own Europe build lacks its
CHR file `chr_e.bin`, so only its PRG is rebuilt). Addresses are the USA build's unless said; a
bank is an 8 KiB bank of the file (bank 0 is `prg0.asm`'s first half).

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *Bucky O'Hare* (USA), (Europe), (Japan): MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | USA `E19EE99C`, Europe `6720ABAC`, Japan `26E82008` |
| Packs | `buckyohare-widescreen.zxpk` (NTSC), `buckyohare-europe-widescreen.zxpk` (PAL), `buckyohare-japan-widescreen.zxpk` (NTSC); format 2, MMC3 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 0 and 2; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: banks 14 and 15 fixed at `$C000`/`$E000`; the game maps 16 KiB pairs at
  `$8000` (`LoadPRGBank` `$FD47`, Y the 8 KiB bank, `$3x` numbers taken `& 15`).
- Its logic runs entirely in the NMI (`$FB86`): the game mode (`$1C`: 4 ready, 5 play, 6 death, 8
  victory), then the sprite build (`UpdateEnemyAnimationCheck` `$D14B`, bank `$3A`). The reset
  ends in a loop that only waits (`JMP $FB83`).
- **The camera** across: `CurScreen` `$2B` and `TempMirror_PPUSCROLL_X` `$FD`. `AreaScrollFlags`
  `$33`: 0 an area scrolling across, 1 one scrolling down. The escape pod's ride (`$DE`) scrolls
  its own way.
- **The level's layout**: 8 x 6 metatiles of 32 x 32 a screen (`LevelBGPointer` `$7E`, attributes
  `$80`, tiles `$82`, in the bank `$79`); the playfield is nametable rows 0-23, the status bar rows
  25-26 under a split. The game draws the column at the scroll `^ $80` (`UpdateLevelScroll_Horiz`
  `$D623`): its two nametables hold 128 pixels each side of the screen. The level's areas: 8 bytes
  each at `LevelAreaInfoPointer` `$39` plus `CurArea` `$37`, the two entrances' screens at +1 and +5.
- **The objects**: 16 slots, 0 the player, 1-12 the enemies and items, 13-15 the crew's shots
  (`$0500` flags, `$0510` y, `$0520` x on 8 bits, `$0590` kind). Fire and other dynamic objects
  take slots 8-12 (`FindFreeEnemySlot` `$F8FE`). `MoveEnemy` (bank 0 `$9ED2`) removes an object
  whose x wraps past an edge, unless its kind's `EnemyMovementFlags` (`$DD4C`) bit 2 is set.
- **The enemy list** (bank 8, `LevelEnemyDataPointerTable` `$A35A`): per screen, entries of 4 bytes
  `[x, slot | param << 4, y, kind]`, each in a fixed slot. `CheckLevelEnemiesSub` (`$D9E0`) reads,
  scrolling right, the next screen's entries with x in the last 10 pixels scrolled, scrolling
  left the current screen's; `CheckLevelScreenEnemies` `$DAC2`, `SpawnLevelEnemy` `$DAEE`: an
  entry whose slot is taken is not made. There is no "made" flag: an entry is made again each time
  the band passes it with its slot free (scrolling back and forth remakes the enemies).
- **The collisions**: the touch (bank 0 `$83D0`), the shots (`CheckBulletCollision`, `$8678`) and
  the platforms (`$8934`) compare 8-bit x distances. The damage goes through
  `CheckEnemyCollision_SetDamage` (`$8510`), its test of the player's life at `$8519`: the enemies'
  touch and shots, the deadly floors (`$92A6`), being pushed to the screen's edge (`$9533`), deadly
  sides (`$9859`) and the escape pod's deadly walls (bank 1 `$BDCE`). Item 10 (`$8630`) gives life.
- The pad: held `$F7`, newly pressed `$F5` (A `$80`, B `$40`, Select `$20`, Start `$10`); the pause
  `$0109`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/buckyohare.rs`): each margin column read, as
  `UpdateLevelScroll_Horiz` reads it, from the area's screens (only those between its two
  entrances), their layouts, metatiles and attributes. The game draws from the layout alone (no RAM
  state: no broken-block or door flags), so a column in a margin is what the game draws when it
  scrolls back on. A row is kept when 28 of its 32 visible columns are the area's (blank tiles
  aside: three in four of the others must match), or 12 when 10 of the playfield's rows are the
  area's (rows an object redraws: level 6's sliding walls, the ice that melts, the fake blocks).
  A row of blank tiles only proves nothing on its own: it is kept by the second rule alone.
  The title, the dialogs, the stage select, the status bar and the areas scrolling down keep empty
  margins. In play, a row of an IRQ split band other than the playfield's (the bands' heights at
  `TempIRQBufferHeight` `$90`, each band's scroll at `TempIRQBufferScrollX` `$A0` and
  `TempIRQBufferScrollHi` `$B8`, loaded by the split before it; the playfield's band is line
  184's) is not decoded when its scroll differs from the playfield's, nor by the loose rule when
  it is the same: its tiles are not the layout under the camera (`UpdateScrollAnim`, bank 0:
  level 1's stars and ships, at their own speeds). Zaxnes keeps the nametables' ring there; level
  1's ships are drawn the same in both nametables and never redrawn by the column drawer, so the
  ring goes on as the band does.
- **The ship fins** (level 1, `Enemy0E`, x from its band's scroll, `ShipPartSetXPos` bank 2): the
  band shows its ship twice across the wide picture, 256 pixels apart, and the game's one fin goes
  on the copy on the screen. `wide_spr` draws the fin twice more from its x (`Enemy_X`), its
  pieces in the margins only (with `margin_enemies`; pictures: the game's fin is the one that
  shoots): at that x, for its pieces past the screen's edge (four columns, -8 to +16: at x
  `$F9`-`$FF` the game drops the left ones and wraps the right ones to the left edge, where they
  fall on the other copy), and 256 pixels away on the other copy's side. The dropped columns on
  the screen stay dropped, as in the original (the centre is the game's).
- **The margin** is asked for once, at the reset: the reset vector points to `wide_boot`, which does
  the game's `CLD`/`SEI`, asks for 248 and goes on to the game's `$FB3D` on its own cycle.
- **The enemies in the margins** (`margin_enemies`, component of the same name: none of its hooks
  is applied with the option off). The objects' band OM is the margin, at most 128 (the game's
  terrain ring, below); none in the areas scrolling down and the escape pod's ride.
  - *The ninth bit* (`wide_track`, the play's last task `$C407`): each tracked slot's x high byte
    (`TRK_HI`, `$FF` left, 1 right) from its x's motion: a step from the last quarter of the screen
    into the first crosses the right edge, the other way the left one. Tracked: the kinds that
    move with the scroll and have no handling of their own off the screen (`EnemyMovementFlags`
    bit 0 set, bit 2 clear), less the spawners (logs `$19`, small rocks `$23`, rolling boulders
    `$2D`, Yoku blocks `$60`, jetpack troopers' hatch `$7C`, crocodiles `$86`; compared as
    immediates: the zone fantome is seen by instruction fetches only, a data read of
    `$2000`-`$2FFF` reaches the PPU's registers, so the pack keeps no table there), which make their
    objects from their own place or at random places on the screen: kept on the screen, they make
    them where the original does. The shots 13-15 are tracked only with `bucky_attacks_4_3` off.
  - *The edge* (`MoveEnemy` `$9F03`, `wide_mx`): an object crossing an edge is kept while within
    `[-OM, 256 + OM)`; past it, taken away as the game does.
  - *The list read ahead* (`$D9D9`, after the game's read, `wide_spawns`): the same
    `CheckLevelScreenEnemies` over the world x the wide edges passed since the last frame (at most
    64 pixels; more, or a new area, death or start: both margins' whole ranges), within the area's
    screens. Only the plain enemies and the items are made ahead (`early_kind`: kinds 05, 07,
    0A-0D, 10-13, 18, 1C, 1F-22, 29, 2E, 36-38, 42, 43, 45, 47, 57, 63, 64, 67, 6B, 74, 84);
    every other kind (bosses, the areas' machinery, the kinds that draw into the nametables) waits
    for the game's own read. The made entry's key (its list address) is kept with its slot.
  - *The game's read is never refused* (`$DAF4`, `wide_slot`): an entry whose slot an object in a
    margin holds takes it (the holder to the reserve, else taken away); one made ahead is left, as
    the game leaves an entry already there. Only a slot held on the screen refuses, as in the
    original.
  - *The scripts* (`$DE05`, `wide_run`): an awake object in a margin runs its script seen at x
    `$F4`-`$F7` (right) or `$08`-`$0B` (left), where the game starts its objects, the true x's
    low 2 bits kept (the icicle's shake, bank 3 `$A4AD` `EOR #$01`, and the asteroid's quake,
    `$BD08` `EOR #$03`, move it as on the screen); its motion is then added to its true x. Its
    scripts' screen tests (Enemy2D's boulders only between `$30` and `$CF`; a log that drops
    itself 8 pixels past the edge) answer as at the edge. What it makes (`SpawnEnemy`'s end
    `$F94C`, `wide_child`) is left where `SpawnEnemy` put it from the seen x for the rest of the
    script, so that its aim (`EnemyShootPlayerOffs` `$E6C4`, the dive bomber, the crater snake,
    the mecha frog, the escape pod's shooter) compares its x with the player's as on the screen;
    after the script each one is moved by the true x less the seen one, on 16 bits
    (`shift_children`). Two distance tests to the player read the true x on 16 bits
    (`wide_pdx`: the ceiling slug's drop, Enemy63 `$E1EF`, below `$40`; the rolling trooper's
    turn, Enemy2E bank 2 `$95F5`): within -128..127 the game's 8-bit difference, else `$80`,
    which neither takes. The terrain it reads is its true column (`$C2A9`, `wide_coll`: the other
    half of the collision buffer; `CheckEnemyBG` `$DE44`, `wide_bg`).
  - *The collisions* (`$83D0`, `$8678`, `$8934`, `wide_dx`): the distances on 16 bits; an asleep
    object neither hits nor is hit. `EnemyFacePlayer` (`$E771`, `wide_face`) on the ninth bits.
  - *The sprites* (`$D158`, `$D272`, `wide_build`, `wide_spr`): an object in a margin is left out of
    the game's build and drawn after it from a deferred list (32 draws, turning each frame when
    they do not all fit), each sprite's x on 16 bits (`WIDE_SPRHI`); an object on the screen near
    an edge gets its pieces past the edge the same way. The game's 8 x 16 sprites use the one page:
    the margin sprites go in its entries after the game's.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`): an entry made ahead waits: no
  script, no collision, until it is on the screen; it moves with the camera. Greyed with the tint
  (the sprites' extension flag).
- **Slotless sleepers** (`margin_freeze_slotless`, with `margin_freeze`): an entry read ahead is a
  picture (a record: its world x and y, its kind's first animation frame from
  `EnemyInitialAnimation` bank 8 `$92A7`, resolved through `AnimationInfo`/`AnimationData` and the
  sprite tables of bank 10-11 as `SetEnemyAnimationSub` `$C6C0` and `$D215` do), drawn grey and
  taking no slot. The game's own read makes the entry where it makes it, and the picture goes; past
  the screen's edge without it, it goes too. A shot of the crew reaching a picture (attacks off)
  makes its entry at once in its slot, awake (`picture_hits`).
- **The reserve** (`margin_reserve`): an object in a margin whose slot the game's read gives to a
  new entry is kept (its 29 bytes `$0500`-`$06CF`, 16 records), drawn still and grey, and put back,
  every byte, when its slot is free again and it is still within the band.
- **Edge generators** (`margin_edge_spawns`): the floating logs (Enemy19, bank 2 `$891F`,
  `wide_log`) start at the band's edge, `$F7 + OM` or `$09 - OM`, as the original's start at the
  screen's. The other spawners make their objects at random places on the screen (crocodiles,
  small rocks), from a hatch drawn in a static room (jetpack troopers), at fixed places of a static
  room (Yoku blocks) or from their own place while it is on the screen (boulders): none at the
  screen's edge.
- **The crew's attacks** (`bucky_attacks_4_3`, off by default): the shots leave at the screen's edge, as the
  original's. Off: they are tracked, fly through the band, wake an asleep enemy they reach
  (`wide_dx_shot`: the full boxes) or a picture's entry, and the three shot slots all taken, one in
  a margin gives way (`shots_give_way`): the player fires as often as in the original.
- **CPU time.** The hack's work runs in the NMI. The sprite build asks for 16 lines of overclock
  without a band and 96 with one (`wide_build`), which Zaxnes ends at the wait `$FB83`. Measured over
  6000 frames from power-on with the same inputs (`lagc.py`, play frames whose `$1A` did not
  advance): the original 84, of which 64 are the game's own 8-frame waits at each start; the pack at
  margin 128 with every option but `no_slowdown` 85; with `no_slowdown` 64 (only the starts).
- **No slowdown** (component `no_slowdown`, on): the NMI's call of `UpdateSound` (`$FBC3`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): after `UpdateLevelScroll` (`$C3EF`), the camera
  the next frame shows (`$FD`, `$2B`; down, `$FC` and `$2B` in screens of 240), the playfield's
  bottom 192. Whole pixels: no fraction.
- **Invincible** (component `invincible`): `wide_inv` at `$8519` returns from the damage in play
  (`$1C` = 5): the touch, the shots, the deadly floors, the deadly sides and the escape pod's
  walls. The edge push (`$9533`, `wide_edge`: the player at x below `$0E` or `$F2` and up before
  his motion) keeps his x in `$0E`-`$F1` and goes on with the motion (`$9525`): blocking the
  damage alone would skip the motion every frame and pin him there. The deadly
  floors (`$92A6`) are made solid (`$92CC`), else the player would sink into them. The pits still
  kill (the label says so): falling past the screen's bottom is not a damage.
- **Level select** (component `level_select`): paused, a new press of Select (`wide_level` at
  `$C3E7`, edge-detected from the held pad: a held Select goes one area; in play Select changes the
  crew member, `HandleCharacterChange` reading `JoypadDown & $20`, which the pause stops) goes to the level's next area (`CurArea` + 8,
  `LevelLoadMode` `$77` = `$80`, the game's own area load); past the level's last area, the level is
  cleared the way its boss's end does it (`GameMode` 8, submode 0, `ClearEnemies_NoPl` `$C734`).
  The pause is lifted. Each area is entered at its entrance, a safe state. Level 5's maze links
  its areas through `Level5WarpDataTable` (bank 0, `LevelLoadMode` bit 2, `Level5ExitElevator`,
  `Level5ExitMode`); the select steps through its areas in the table's order instead, each loaded
  the same way at its first entrance, the elevator flags left clear. The story's flags are
  left as they are: a crew member whose rescue was skipped stays to be rescued.

Not here, for this game, and why:

- Margins in the areas scrolling down: the screens stack down, 256 pixels wide, with nothing of the
  level beside them (the decoder leaves them black, the objects' band is 0 there).
- The objects' band stops at 128 pixels: the terrain an object reads comes from the game's
  collision buffer, two halves of 256 pixels kept as the game draws its columns; past 128 the
  half read would be a column the game has not drawn yet.
- The pits are not made safe: there is nothing to stand on, and the game respawns the player at
  the area's start, as without the option.
- The other spawners stay on the screen (above, edge generators).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 128 pixels) |
| `invincible` | 1 | off | every hurt but the pits: touch, shots, deadly floors (made solid), edge push, deadly sides |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | paused, Select goes to the next area, past the last one the level is cleared |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until on the screen |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `bucky_attacks_4_3` | 7 | off | the crew's shots leave at the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the floating logs start at the band's edge |
| `margin_reserve` | 9 | on | an object in a margin giving its slot to a new entry is kept and put back |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original (the pack's widescreen is not applied). With
every option off, at margin 0 or 128, the RAM, nametables and work RAM are the original's byte for
byte. With `margin_enemies` on at margin 0, the hooks' 16 overclock lines change which frames lag,
so the RAM differs by timing only (from frame 2000 of the run below).

## 5. Checks

- Disassembly: the PRG of the three builds rebuilt byte for byte (0 mismatches; Europe's CHR file is
  not in the disassembly).
- The margins (level 1, walking right): the floating islands, the ground and the sky in both
  margins, joined to the centre; over the start of each level (states at levels 1-8): margins in
  every area scrolling across, none in the areas scrolling down; level 6's sliding walls accepted
  by the loose rule.
- Parity: 6000 frames from power-on, the same inputs (title, stage select, play, game overs): with
  every option off, at margin 0 and at margin 128, RAM, nametables and work RAM equal to the
  original's at frames 1000 to 6000; Europe and Japan likewise at 2000, 4000 and 6000.
- The enemies (M = 128, level 1): a trooper made at x 01.40 asleep (grey picture in the right
  margin, `SLOTLOG`), made by the game's own read when on the screen, then walking into the left
  margin to `FF` and taken away past the band.
- Every entry still made (REVIEW 2): levels 1-7 from their starts, 2000 frames right with jumps and
  shots, invincible: the kinds and counts made at margin 0 all made at margin 128 (level 5 adds
  the fire of an enemy awake in a margin).
- Slotless: pictures recorded and resolved (sprite pointers `$8224`, `$9FBA`), drawn grey; the
  game's read made the entry and the picture went. Shots waking a picture (attacks off): its entry
  made awake at x 01.2A, then killed.
- Reserve: in the power-on run, objects kept in the reserve at frames 4890 and 4985, drawn grey in
  the left margin, the records gone once the slot was free.
- The logs: a spawner poked in level 1: with the option the log starts at x 01.76 and falls as the
  original's at `$F6` (without the script's x seen at `$F7` it dropped itself at once).
- CPU time: section 3.
- Invincible: the same inputs in level 1: the original hit at frame 150 (14 to 13), none with the
  option; both fall in the pit at frame 225 (pits still kill).
- Level select: from level 1, eight pauses with Select: `CurArea` `08`, `10`, `18`, `20`, `28`,
  then `GameMode` 8 (cleared) and the next level's dialog (mode 2). Level 5: sixteen pauses, the
  areas `08` to `78` each loaded at its entrance (pictures), then `GameMode` 8.
- The spawners: a log spawner poked in level 1 is no longer tracked (`t00`; before the
  immediates it was, the table read from the PPU's registers).
- Invincible's edge push: the player's x poked to `$05` in level 1: the original dies
  (`GameMode` 6), with the option x is kept at `$0E` and he walks away to `$7E`.
- Smooth scrolling (`SMOOTHLOG`, level 1): 127 moving frames, offset 0, at margin 0 and 128.
- Europe and Japan: the packs built (every hook's bytes checked), applied with all their parts, run
  through the same power-on script: margins and enemies in the margins in level 1.
- Not checked in play: the floating logs in their own level (level 1 screen 24, not reached by the
  probe's inputs; checked with a poked spawner), the deadly sides under invincible, the aimed shots
  of a shooter in a margin (no shooter reached a margin in the runs: the children's move is checked
  by reading only), the escape pod's ride.
- The owner's movies (level 1): `.mv1`, pieces of edge objects left at a stale x (a skipped piece
  hides its OAM entry again); `.mv2`, the cannon's shot made 36 pixels aside (`wide_child` read
  `$00` for the offset after `SetEnemyAnimation` had used it: the shot now keeps the x
  `SpawnEnemy` gave it and its maker's ninth bit). Replayed: the shots made by the pack at the
  original's x and y, frame for frame, until one flies on into the left margin as designed.
  `.mv4`, a "ghost" of the player falling in the sky: a stray object (kind 03, the Blinky fire,
  drawn with animation 0) made by `SpawnLevelEnemy` reading its entry 24 bytes on, in screen 9's
  list: the hook `wide_slot` putting a margin holder in the reserve (`release`) lost the Y the
  game reads the entry with. Y is kept now; with the same inputs from the movie's state (6000
  frames, screens 3-6, back and forth), the old pack made such objects (slot 4, from frame 943),
  the new one none. `.mv5`, level 1's ships: black stripes across the ships in the margins (rows
  of the ship bands accepted by the loose rule and drawn from the layout, sky there) and a fin
  appearing at once (the game's one fin jumping to the other copy of its ship when its x wraps).
  Replayed: the ships whole in both margins, both copies with the same fin each frame, the
  centre the PPU's (equal to the margin-0 picture); at the equal-scroll frames of the run (163,
  419, 675) the ships stay; the other movies' frames (options off) unchanged. `.mv6`, the lower
  ships' fin cut in the margins when the fin's x wrapped to `$FF` (the copy was placed from the
  draw's x, not the fin's): from `Enemy_X`, both copies' fins whole in the margins (frame 275:
  -9 to 15 on the left, 263 and 271 on the right).

### A. `src/wide.s`

```asm
; Bucky O'Hare (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/buckyohare.rs): a horizontal
; area's screens, from the game's layouts in the level's bank.
;
; The game runs in its NMI ($FB86); the reset ends in a loop that only waits ($FB83). The
; widescreen's core runs code only at the reset (the margin asked for once, the host's margin then
; followed by the extension); every part that runs in a frame is a component of its own, applied
; only with its option on: with every option off no code of the pack runs in a frame, and the game
; is the original to the cycle.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
; The builds: the game addresses that differ (Europe: VER_EUR, Japan: VER_JPN; the same
; source lines in the disassembly, its .ifdef builds rebuilt byte for byte).
.if .defined(VER_EUR)
B_RESET_LDX        = $FB3F
B_ENEMY_ANIMATION  = $D161
B_DRAW_SPRITE      = $D27A
B_RUN_ENEMY        = $DC35
B_MOVEMENT_FLAGS   = $DD4E
B_UPDATE_SOUND     = $FC9B
B_UPDATE_SCROLL    = $D5F7
B_LEVEL_LISTS      = $A38C
B_CHECK_SCREEN     = $DAC4
B_CHECK_LEVEL      = $D9E2
B_INITIAL_ANIM     = $92D9
B_SPAWN_LEVEL      = $DAF0
.elseif .defined(VER_JPN)
B_RESET_LDX        = $FB3D
B_ENEMY_ANIMATION  = $D15F
B_DRAW_SPRITE      = $D278
B_RUN_ENEMY        = $DC33
B_MOVEMENT_FLAGS   = $DD4C
B_UPDATE_SOUND     = $FC99
B_UPDATE_SCROLL    = $D5F5
B_LEVEL_LISTS      = $A38B
B_CHECK_SCREEN     = $DAC2
B_CHECK_LEVEL      = $D9E0
B_INITIAL_ANIM     = $92D1
B_SPAWN_LEVEL      = $DAEE
.else
B_RESET_LDX        = $FB3D
B_ENEMY_ANIMATION  = $D15F
B_DRAW_SPRITE      = $D278
B_RUN_ENEMY        = $DC33
B_MOVEMENT_FLAGS   = $DD4C
B_UPDATE_SOUND     = $FC99
B_UPDATE_SCROLL    = $D5F5
B_LEVEL_LISTS      = $A35A
B_CHECK_SCREEN     = $DAC2
B_CHECK_LEVEL      = $D9E0
B_INITIAL_ANIM     = $92A7
B_SPAWN_LEVEL      = $DAEE
.endif

WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: bucky_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (in WIDE_OPTIONS_HI): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef OBJ_MARGIN
OBJ_MARGIN      = 128           ; the objects' band past each edge (the game's terrain ring, below)
.endif
.ifndef HACK_LINES
HACK_LINES      = 96            ; the scanlines of CPU time the hack's work takes at most (measured)
.endif
.ifndef BASE_LINES
BASE_LINES      = 16            ; the same without a band (its hooks' own cost)
.endif

; The game.
RESET_LDX       = B_RESET_LDX         ; the reset after its CLD and SEI (LDX #$FF)
CONTROL_PLAYER  = $8A57         ; bank 0: the play's first task
ENEMY_ANIMATION = B_ENEMY_ANIMATION         ; UpdateEnemyAnimation: the sprite page's build
DRAW_SPRITE     = B_DRAW_SPRITE         ; DrawSprite: one object's metasprite
RUN_ENEMY       = B_RUN_ENEMY         ; RunEnemy: one object's script
MOVEMENT_FLAGS  = B_MOVEMENT_FLAGS         ; EnemyMovementFlags: per kind, bit 0 moves with the scroll,
                                ; bit 2 its own handling off the screen

FRAME           = $1A           ; LevelGlobalTimer
AREA_INFO       = $39           ; LevelAreaInfoPointer: the level's area table
CUR_AREA        = $37           ; CurArea: the area's offset in it (8 bytes an area)
SCROLL_X        = $FD           ; TempMirror_PPUSCROLL_X: the camera's x in its screen
GAME_MODE       = $1C
CUR_SCREEN      = $2B
AREA_SCROLL     = $33           ; AreaScrollFlags: 0 across, 1 down, bit 7 at a side
ESCAPE_POD      = $DE
GAMEPLAY_FLAG   = $011E
ENEMY_FLAGS     = $0500
ENEMY_Y         = $0510
ENEMY_X         = $0520
ENEMY_PROPS     = $0530
ENEMY_ID        = $0590
OAM             = $0200

; The hack's RAM ($5200 up; $3200 seen from the zone).
WV_M            = EXT + $200    ; the margin this frame (the host's, at most MAX_MARGIN)
WV_MO           = EXT + $201    ; the objects' band past each edge (0: the game's objects)
WV_T            = EXT + $202    ; scratch
WV_T2           = EXT + $203
WV_LO           = EXT + $204    ; a sprite's x
WV_HI           = EXT + $205
WV_PREV         = EXT + $206    ; the metasprite's last attribute
WV_DIRTY        = EXT + $207    ; high bytes written on the last build
WV_PLAY         = EXT + $208    ; the tracker ran since the last time out of play
WV_K            = EXT + $209    ; the deferred draws left
WV_I            = EXT + $20A    ; the deferred draw at hand
WV_N            = EXT + $20B    ; a metasprite's sprites left
WV_TINT         = EXT + $20C    ; the flags byte of the sprites drawn (bit 0 grey)
DEF_N           = EXT + $20D    ; the objects left for the deferred draw this build
WV_SY           = EXT + $20E    ; the game's Y, kept
TRK_HI          = EXT + $210    ; per slot: its x's high byte ($FF left margin, 1 right)
TRK_X           = EXT + $220    ; per slot: its x at the last look
TRK_ON          = EXT + $230    ; per slot: bit 7 tracked, bit 0 asleep
DEF_MAX         = 32            ; the deferred draws a build keeps at most
DEF_SLOT        = EXT + $800    ; per deferred draw (32): the slot ($80 + n: record n),
DEF_PL          = EXT + $820    ; its metasprite pointer,
DEF_PH          = EXT + $840
DEF_X           = EXT + $860    ; its x,
DEF_XH          = EXT + $880
DEF_Y           = EXT + $8A0    ; its y,
DEF_P2          = EXT + $8C0    ; its attributes ($02) and tile flip ($03),
DEF_P3          = EXT + $8E0
DEF_MODE        = EXT + $900    ; 0 whole, 1 the pieces past the screen's edges only
DEF_TINT        = EXT + $920    ; its sprites' flags (bit 0 grey)
TRK_EL          = EXT + $2D0    ; per slot: the list entry it was made from (its byte 1's address)
TRK_EH          = EXT + $2E0
WV_COBJ         = EXT + $2F0    ; the slot + 1 whose terrain is read (0: the player's, the screen)
WV_FAKE         = EXT + $2F1    ; the slot + 1 whose script runs seen at the edge (0: none)
WV_FAKEX        = EXT + $2F2    ; the x it is seen at
WV_SAVEX        = EXT + $2F3    ; its true x
WV_WIDE         = EXT + $2F4    ; the hack's read of the list running
WV_INIT         = EXT + $2F5    ; the edges below are set
WV_SIDE         = EXT + $2F6    ; the margin the read makes its entries in ($FF, 1)
WV_ERL          = EXT + $2F7    ; the wide view's right edge (world x, 16 bits)
WV_ERH          = EXT + $2F8
WV_ELL          = EXT + $2F9    ; its left edge
WV_ELH          = EXT + $2FA
WV_LRL          = EXT + $2FB    ; the right edge at the last read
WV_LRH          = EXT + $2FC
WV_LLL          = EXT + $2FD    ; the left edge at the last read
WV_LLH          = EXT + $2FE
WV_AL           = EXT + $300    ; a sweep's range [A, B)
WV_AH           = EXT + $301
WV_BL           = EXT + $302
WV_BH           = EXT + $303
WV_SFIRST       = EXT + $304    ; the area's first and last screens
WV_SLAST        = EXT + $305
CHECK_ENEMY_BG  = $AE63         ; bank 1 (at $A000 with bank 0): CheckEnemyBG

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FB3B): the game's CLD and SEI, the margin
; asked for, then the game's reset. Its waits for the vertical blank poll $2002 every 7 cycles
; (LDA 4, BPL 3); this path takes 14 cycles more than the game's CLD and SEI (the stores 6, NOP 2,
; BIT 3, JMP 3), two polls exactly: the wait ends on the same cycle, and the game runs as without
; the hack from there.
wide_boot:
    CLD
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_LDX

; ---------------------------------------------------------------------------------------------
; The aids: components of their own, each applied only with its option on, with or without the
; widescreen.

; No slowdown (the component no_slowdown): the NMI's call of UpdateSound ($FBC3, in place of
; JSR UpdateSound), each frame: nearly a frame more of CPU time (overclock 255; Zaxnes ends it at
; the reset's waiting loop, idle_loop).
UPDATE_SOUND    = B_UPDATE_SOUND
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      UPDATE_SOUND

; Invincible (the component invincible): every hurt of the crew goes through CheckEnemyCollision's
; damage (bank 0): an enemy's touch or its shot (CheckEnemyCollision_DoDefault), the deadly tiles
; under the player, a wall of them on both sides, being pushed off the screen, the escape pod's
; crash (CheckEnemyCollision_SetDamage with $80, which skips the game's own invincibility after
; a hit). Their common test of the player's life (CheckEnemyCollision_MaxDamage $8519, in place
; of LDA Enemy_HP; its BEQ leaves) is left at once in play: no hurt, no recoil. A deadly floor
; ($92A6, in place of LDA #$80 / JMP CheckEnemyCollision_SetDamage) holds the player up as solid
; ground (HandlePlayerCollisionBottom_Solid $92CC). Falling off the screen's bottom still kills
; (HandlePlayerSpecialMoveY_Enemy_NoBottom: a pit).
SOLID_FLOOR     = $92CC
SET_DAMAGE      = $8510
ENEMY_HP        = $05A0
wide_inv:
    LDA      GAME_MODE
    CMP      #$05
    BNE      :+
    PLA                             ; out of the damage: back to its caller's caller
    PLA
    RTS
:   LDA      ENEMY_HP
    RTS
wide_floor:
    LDA      GAME_MODE
    CMP      #$05
    BNE      :+
    JMP      SOLID_FLOOR
:   LDA      #$80
    JMP      SET_DAMAGE

; The edge push (HandlePlayerMovementX_Kill, bank 0 $9533, in place of LDA #$80 / JMP
; CheckEnemyCollision_SetDamage): the player at x below $0E or $F2 and up before his motion, the
; terrain or the scroll pushing him there. In play, the x kept in $0E-$F1 and his motion goes on
; at $9525 (ADC $00, carry clear): he rides the edge instead of dying, and can walk away from it.
EDGE_GO_ON      = $9525
wide_edge:
    LDA      GAME_MODE
    CMP      #$05
    BNE      @kill
    LDA      ENEMY_X
    CMP      #$0E
    BCS      :+
    LDA      #$0E
:   CMP      #$F2
    BCC      :+
    LDA      #$F1
:   STA      ENEMY_X
    CLC
    JMP      EDGE_GO_ON
@kill:
    LDA      #$80
    JMP      SET_DAMAGE

; Level select (the component level_select): the paused frame ($C3E7, in place of
; JMP UpdatePalette). Select pressed while paused (edge-detected from the held pad JoypadCur; in
; play Select changes the crew member, HandleCharacterChange reading JoypadDown & $20, which the
; pause stops) goes on to the area's next one the game's own way, as its exits
; do (HandlePlayerMovementX_CheckNoY, bank 0 $956E: CurArea + 8 and LevelLoadMode $80); in the
; level's last area (the next entry 0), the level is cleared the way its boss's end does it
; (HandleBulletCollision_Boss, bank 0 $8726: GameMode 8, GameSubmode 0, ClearEnemies_NoPl).
; The pause is lifted. The story's flags are left as they are: a crew member whose rescue was
; skipped stays to be rescued.
UPDATE_PALETTE  = $A0B0
CLEAR_ENEMIES_NP = $C734
PAD_HELD        = $F7
PAD_SELECT      = $20
PAUSED          = $0109
LEVEL_LOAD      = $77
GAME_SUBMODE    = $1D
WV_SEL          = EXT + $306    ; Select held at the last paused frame
wide_level:
    LDA      PAD_HELD
    AND      #PAD_SELECT
    TAY
    LDA      WV_SEL                 ; held at the last paused frame: no new press
    STY      WV_SEL
    BNE      @palette
    TYA
    BEQ      @palette
    LDA      #$00
    STA      PAUSED
    LDA      CUR_AREA
    CLC
    ADC      #$08
    TAY
    LDA      (AREA_INFO),y
    BEQ      @clear
    STY      CUR_AREA
    LDA      #$80
    STA      LEVEL_LOAD
    RTS
@clear:
    LDA      #$08
    STA      GAME_MODE
    LDA      #$00
    STA      GAME_SUBMODE
    JMP      CLEAR_ENEMIES_NP
@palette:
    JMP      UPDATE_PALETTE

; Smooth scrolling (the component smooth_scroll): the play's call of UpdateLevelScroll ($C3EF):
; the game's, then the camera the next frame shows, the one SetScroll writes at the next NMI's
; start (TempMirror_PPUSCROLL_X $FD, CurScreen $2B across; in an area scrolling down,
; TempMirror_PPUSCROLL_Y $FC and CurScreen in screens of 240 lines), with the playfield's bottom
; (192: its six rows of metatiles; the status bar's split under it). The scroll moves in whole
; pixels: no fraction.
UPDATE_SCROLL   = B_UPDATE_SCROLL
wide_smooth:
    JSR      UPDATE_SCROLL
    LDA      AREA_SCROLL
    AND      #$01
    BNE      @down
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      CUR_SCREEN
    STA      REPORT + 2
    LDA      #192
    STA      REPORT + 7
    LDA      #$11                   ; x and the bottom
    STA      REPORT
    RTS
@down:
    LDA      CUR_SCREEN             ; y = 256 x the screen - 16 x the screen + the scroll down
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T                   ; (16 x the screen) low
    LDA      CUR_SCREEN
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_T2                  ; its high byte
    LDA      #$00
    SEC
    SBC      WV_T
    STA      WV_T
    LDA      CUR_SCREEN
    SBC      WV_T2
    STA      WV_T2
    LDA      WV_T
    CLC
    ADC      $FC
    STA      REPORT + 4
    LDA      WV_T2
    ADC      #$00
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 1
    STA      REPORT + 2
    LDA      #192
    STA      REPORT + 7
    LDA      #$15                   ; x, y and the bottom
    STA      REPORT
    RTS

; ---------------------------------------------------------------------------------------------
; The enemies in the margins (margin_enemies).
;
; An object's x is its screen x, 8 bits (Enemy_X $0520): MoveEnemy (bank 0 $9ED2) moves it with
; its speed less the scroll's and clears it the frame it crosses an edge of the screen. The hack
; keeps a ninth bit per slot (TRK_HI: $FF in the left margin, 1 in the right one), from the x's
; motion each frame (a step from the last quarter of the screen to its first is a crossing of the
; right edge, and back), lets MoveEnemy keep an object that crosses an edge while it is within
; the objects' band, and takes it away past the band. Only the kinds that move with the scroll
; and have no handling of their own off the screen are tracked (EnemyMovementFlags bit 0 set,
; bit 2 clear); slots 13-15, the crew's shots, only with the attacks reaching the margins.

; The play's first task ($C3EA, in place of INC LevelGlobalTimer / JSR ControlPlayer): the frame's
; settings, then the game's.
wide_frame:
    INC      FRAME
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   STA      WV_M
    JSR      objects_margin
    STA      WV_MO
    JMP      CONTROL_PLAYER

; The objects' band: 0 with margin_enemies off, no margin, a vertical area or the escape pod's
; ride (the game scrolls those its own way), else the margin, at most OBJ_MARGIN.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @out
    LDA      AREA_SCROLL
    AND      #$01
    BNE      @none
    LDA      ESCAPE_POD
    BNE      @none
    LDA      WV_M
    CMP      #OBJ_MARGIN
    BCC      @out
    LDA      #OBJ_MARGIN
@out:
    RTS
@none:
    LDA      #$00
    RTS

; C set when slot X is tracked: an enemy slot 1-12 of a kind that moves with the scroll and has
; no handling of its own off the screen, or a shot of the crew (13-15) with the attacks reaching
; the margins.
tracked:
    CPX      #$0D
    BCC      @kind
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @no
@kind:
    LDA      ENEMY_ID,x             ; the spawners (below), compared as immediates: the zone
    CMP      #$19                   ; fantome is seen by instruction fetches only, a data read
    BEQ      @no                    ; of $2000-$2FFF goes to the PPU's registers
    CMP      #$23
    BEQ      @no
    CMP      #$2D
    BEQ      @no
    CMP      #$60
    BEQ      @no
    CMP      #$7C
    BEQ      @no
    CMP      #$86
    BEQ      @no
    TAY
    LDA      MOVEMENT_FLAGS,y
    AND      #$05
    CMP      #$01
    BNE      @no
    SEC
    RTS
@no:
    CLC
    RTS

; The spawners, never tracked: each makes its objects from its own place on the screen or at
; random places on it (floating logs, small rocks, rolling boulders, Yoku blocks, jumping troopers,
; crocodiles); kept on the screen, as in the original, they make them where the original does.
; (Floating logs $19, small rocks $23, rolling boulders $2D, Yoku blocks $60, the jetpack
; troopers' hatch $7C, crocodiles $86.)

; The high byte of slot X's x once its x moved from TRK_X to A (in A; WV_T keeps the x): a step
; from the last quarter of the screen ($C0 and up) into its first ($00-$3F) crosses the right
; edge, the other way the left one.
new_high:
    STA      WV_T
    LDA      TRK_X,x
    CMP      #$C0
    BCC      @low
    LDA      WV_T
    CMP      #$40
    BCS      @same
    LDA      TRK_HI,x
    CLC
    ADC      #$01
    RTS
@low:
    CMP      #$40
    BCS      @same
    LDA      WV_T
    CMP      #$C0
    BCC      @same
    LDA      TRK_HI,x
    SEC
    SBC      #$01
    RTS
@same:
    LDA      TRK_HI,x
    RTS

; C set when the x of high byte A and low byte WV_T is within the objects' band:
; [-WV_MO, 256 + WV_MO).
in_band:
    CMP      #$00
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_T                   ; left margin: x from -WV_MO
    CLC
    ADC      WV_MO
    RTS                             ; carry: x + WV_MO >= 0
@right:
    LDA      WV_T
    CMP      WV_MO
    BCS      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; MoveEnemy's test of an edge crossed (bank 0 $9F03, in place of LDA $00 / BMI / BCS / BCC /
; BCC): C from the x's ADC, $00 the motion. C set: the game's removal (MoveEnemy_ClearCheck);
; clear: on to its y. An object crossing an edge is kept while within the objects' band.
wide_mx:
    PHP
    LDA      $00
    BMI      @left
    PLP
    BCS      @crossed
    RTS                             ; C clear: no edge crossed
@left:
    PLP
    BCC      @crossed
    CLC
    RTS
@crossed:
    LDA      WV_MO
    BEQ      @remove
    LDA      TRK_ON,x
    BPL      @remove
    LDA      ENEMY_X,x
    JSR      new_high
    JSR      in_band
    BCC      @remove
    CLC
    RTS
@remove:
    SEC
    RTS

; The play's last task ($C407, in place of LDA #$01 / STA GameplayFlag): each slot's ninth bit
; from its x's motion this frame; an object past the band taken away, an asleep one woken once on
; the screen. Then the game's flag.
wide_track:
    LDA      #$01
    STA      WV_PLAY
    LDX      #$0F
@slot:
    LDA      ENEMY_FLAGS,x
    BNE      @live
@free:
    LDA      #$00
    STA      TRK_ON,x
    STA      TRK_HI,x
    STA      TRK_EL,x
    STA      TRK_EH,x
    BEQ      @next
@live:
    LDA      WV_MO
    BEQ      @off
    LDA      TRK_ON,x
    BMI      @seen
    JSR      tracked                ; a new object: tracked from its place on the screen
    BCC      @next
    LDA      #$80
    STA      TRK_ON,x
    LDA      #$00
    STA      TRK_HI,x
    LDA      ENEMY_X,x
    STA      TRK_X,x
    JMP      @next
@seen:
    LDA      ENEMY_X,x
    JSR      new_high
    STA      TRK_HI,x
    LDA      WV_T
    STA      TRK_X,x
    LDA      TRK_HI,x
    JSR      in_band
    BCC      @gone
    LDA      TRK_HI,x
    BNE      @next
    LDA      TRK_ON,x               ; on the screen: awake
    AND      #$FE
    STA      TRK_ON,x
    JMP      @next
@off:
    LDA      TRK_HI,x               ; the band gone (option off, margin 0, an area of its own):
    BEQ      @free                  ; an object in a margin goes, as past the game's edge
@gone:
    LDA      #$00
    STA      ENEMY_FLAGS,x
    BEQ      @free
@next:
    DEX
    BNE      @slot
    JSR      shots_give_way
    JSR      records_update
    LDA      #$01
    STA      GAMEPLAY_FLAG
    RTS

; The floating logs' spawner (Enemy19, bank 2 $891F, in place of LDA FloatingLogSpawnXPos,y /
; STA Enemy_X,x; X the new log, Y its side): with margin_edge_spawns, the log starts at the
; widescreen's edge (its x past the screen's edge by the band, on its side), as the original's
; starts at the screen's.
LOG_SPAWN_X     = $8938         ; bank 2: FloatingLogSpawnXPos ($F7 right, $09 left)
wide_log:
    LDA      LOG_SPAWN_X,y
    STA      ENEMY_X,x
    LDA      WV_MO
    BEQ      @out
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @out
    TYA
    PHA
    LDA      LOG_SPAWN_X,y
    BMI      @right
    SEC                             ; the left: $09 less the band
    SBC      WV_MO
    STA      ENEMY_X,x
    LDA      #$FF
    BCC      @set
    LDA      #$00
    BEQ      @set
@right:
    CLC                             ; the right: $F7 plus the band
    ADC      WV_MO
    STA      ENEMY_X,x
    LDA      #$00
    ADC      #$00
@set:
    STA      TRK_HI,x
    LDA      ENEMY_X,x
    STA      TRK_X,x
    LDA      #$80
    STA      TRK_ON,x
    PLA
    TAY
@out:
    RTS

; The crew's three shot slots (13-15) all taken, one of them in a margin: that one goes, so the
; player fires as often as in the original, where it would have left at the screen's edge.
shots_give_way:
    LDX      #$0F
:   LDA      ENEMY_FLAGS,x
    BEQ      @out
    DEX
    CPX      #$0D
    BCS      :-
    LDX      #$0F
@one:
    LDA      TRK_HI,x
    BEQ      @next
    LDA      #$00
    STA      ENEMY_FLAGS,x
    STA      TRK_ON,x
    STA      TRK_HI,x
    RTS
@next:
    DEX
    CPX      #$0D
    BCS      @one
@out:
    RTS

; The slot's script ($DE05, in place of JSR RunEnemy): not run while asleep. An awake object in
; a margin runs its script seen at the screen's edge (x $F4-$F7 on the right, $08-$0B on the left,
; the true x's low 2 bits kept; where the game starts its objects: a script that drops itself 8
; pixels past the edge keeps it): the
; scripts test their own screen x for what they do on the screen (Enemy2D makes its boulders
; only between $30 and $CF), which an 8-bit x in a margin would pass at the wrong place. Its
; motion in the script is then added to its true x; what it makes takes its true place
; (wide_child), the terrain it reads its true column (wide_coll).
wide_run:
    LDA      TRK_ON,x
    LSR      A
    BCS      @out
    INX
    STX      WV_COBJ                ; the terrain asked for: this slot's
    DEX
    LDA      TRK_HI,x
    BNE      @margin
    JSR      RUN_ENEMY
    LDA      #$00
    STA      WV_COBJ
@out:
    RTS
@margin:
    LDA      WV_COBJ                ; seen at the edge: slot + 1
    STA      WV_FAKE
    LDA      ENEMY_X,x
    STA      WV_SAVEX
    AND      #$03                   ; the true x's low 2 bits kept (a shake's EOR stays its own)
    STA      WV_FAKEX
    LDA      TRK_HI,x
    BMI      :+
    LDA      #$F4                   ; the right margin: seen at x $F4-$F7
    BNE      @fake
:   LDA      #$08                   ; the left one: at x $08-$0B
@fake:
    ORA      WV_FAKEX
    STA      WV_FAKEX
    STA      ENEMY_X,x
    JSR      RUN_ENEMY
    LDA      ENEMY_X,x              ; its motion added to its true x
    SEC
    SBC      WV_FAKEX
    CLC
    ADC      WV_SAVEX
    STA      ENEMY_X,x
    JSR      shift_children
    LDA      #$00
    STA      WV_FAKE
    LDA      #$00
    STA      WV_COBJ
    RTS

; The objects made by the script seen at the edge (wide_child left them at the place SpawnEnemy
; gave them, from the seen x, so that the script's aim at the player, EnemyShootPlayerOffs $E6C4,
; compared their x with his on 8 bits as on the screen): each moved by the true x less the seen
; one, on 16 bits, its ninth bit from it. X the maker, kept.
shift_children:
    LDA      WV_SAVEX               ; WV_T2:WV_T = the maker's true x (its ninth bit) less the seen x
    SEC
    SBC      WV_FAKEX
    STA      WV_T
    LDA      TRK_HI,x
    SBC      #$00
    STA      WV_T2
    LDY      #$0F
@one:
    LDA      TRK_ON,y
    AND      #$20
    BEQ      @next
    LDA      TRK_ON,y
    AND      #$DF
    STA      TRK_ON,y
    LDA      ENEMY_X,y
    CLC
    ADC      WV_T
    STA      ENEMY_X,y
    STA      TRK_X,y
    LDA      #$00
    ADC      WV_T2
    STA      TRK_HI,y
@next:
    DEY
    BNE      @one
    RTS
; The slot's terrain checks after its motion (UpdateEnemyBGMovementSub's JMP CheckEnemyBG,
; $DE45): its true column (wide_coll).
wide_bg:
    INX
    STX      WV_COBJ
    DEX
    JSR      CHECK_ENEMY_BG
    LDA      #$00
    STA      WV_COBJ
    RTS

; The terrain at screen x $00 (GetCollisionType $C04E, without the status-bar split, in place of
; LDA $00 / CLC / ADC TempMirror_PPUSCROLL_X / STA $02 / LDA TempMirror_PPUCTRL / ROL / AND #3,
; then on to its TAY): the game reads its collision buffer, two nametables wide like its ring
; of nametables, at the column the scroll plus $00 falls on ($02, A the half of the buffer). The
; ring holds the area from 128 pixels left of the camera to 128 past the screen (the game draws
; each column at the scroll ^ $80): for an object in a margin, its column is 256 pixels from the
; one its 8-bit x gives, the other half of the buffer. Its x: the true one of the object whose
; check this is (WV_COBJ, a slot plus 1) when it is in a margin, crossing a page when $00 is
; past an edge from its x.
wide_coll:
    LDA      $00
    LDY      WV_COBJ
    BEQ      @screen
    CPY      WV_FAKE                ; its script seen at the edge: from its true x
    PHP
    DEY
    PLP
    BNE      :+
    SEC
    SBC      WV_FAKEX
    CLC
    ADC      WV_SAVEX
:   STA      WV_T2
    LDA      TRK_HI,y
    BEQ      @screen0
    STA      WV_T                   ; the page of the place asked: the object's, or the next
    LDA      ENEMY_X,y
    INY
    CPY      WV_FAKE
    PHP
    DEY
    PLP
    BNE      :+
    LDA      WV_SAVEX
:   CMP      #$C0
    BCC      @low
    LDA      WV_T2
    CMP      #$40
    BCS      @page
    INC      WV_T
    BCC      @page
@low:
    CMP      #$40
    BCS      @page
    LDA      WV_T2
    CMP      #$C0
    BCC      @page
    DEC      WV_T
@page:
    LDA      WV_T2
    CLC
    ADC      $FD
    STA      $02
    LDA      $FF
    ROL      A
    AND      #$03
    LSR      WV_T                   ; an odd page: the other half
    BCC      :+
    EOR      #$01
:   RTS
@screen0:
    LDA      WV_T2
@screen:
    CLC
    ADC      $FD
    STA      $02
    LDA      $FF
    ROL      A
    AND      #$03
    RTS

; A shot or a part made by an object (SpawnEnemy's end, $F94C, in place of TXA / TAY / LDX $10 /
; SEC): it is where its maker is, at an offset the game keeps on its maker's side of the screen
; edge (SpawnEnemy_NoSpawn): its maker's ninth bit.
wide_child:
    LDY      $10
    LDA      TRK_ON,y
    BPL      @screen
    INY
    CPY      WV_FAKE
    PHP
    DEY
    PLP
    BNE      @true
    LDA      ENEMY_X,x              ; made by a script seen at the edge: left at its place from the
    STA      TRK_X,x                ; seen x for the rest of the script, moved after it
    LDA      #$00                   ; (shift_children)
    STA      TRK_HI,x
    LDA      #$A0
    STA      TRK_ON,x
    BNE      @screen
@true:
    LDA      ENEMY_X,x              ; the x SpawnEnemy gave it (the maker's plus the offset; $00 is
    STA      TRK_X,x                ; no longer the offset here, SetEnemyAnimation used it: read
    LDA      TRK_HI,y               ; again it put a cannon's shot 36 pixels aside, 2026-12-29);
    STA      TRK_HI,x               ; SpawnEnemy_NoSpawn kept it on the maker's side: its ninth bit
    LDA      #$80
    STA      TRK_ON,x
@screen:
    TXA
    TAY
    LDX      $10
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The spawns. The level's list (bank $38: LevelEnemyDataPointerTable, a list per screen of 4-byte
; entries: x, slot + parameter x 16, y, kind; a 0 x ends it) is read by CheckLevelEnemies
; ($D9D4) while the camera moves: scrolling right, the entries of the next screen whose x is in
; the 10 pixels the scroll's x just passed, entering at the right edge; scrolling left, those of
; the camera's screen at its left edge. Each entry has its own slot (its byte 1's low bits): a
; busy slot leaves the entry unmade (SpawnLevelEnemy $DAEE).
;
; After the game's read (it always comes first), the hack reads the list the same way at the
; wide view's edges (the camera's right edge plus the band, its left edge less it), every entry
; passed since the last frame on each side: such an entry is made in its slot, in its margin,
; asleep with margin_freeze. At a camera jump (an area begun, a death's restart) the margins'
; entries are made at once. The game's own read then finds the entry's slot taken by the entry
; itself and leaves it, as it does on the screen. Only the plain enemies and the items are made
; ahead (early_kind); every other kind waits for the game's own read.
;
; The game's own read is never refused for the margins: an entry whose slot an object in a margin
; holds (one the original would no longer have, or not yet) takes it, the holder put in the
; reserve with margin_reserve, else taken away (wide_slot).

LEVEL_LISTS     = B_LEVEL_LISTS         ; bank $38: LevelEnemyDataPointerTable
CHECK_SCREEN    = B_CHECK_SCREEN         ; CheckLevelScreenEnemies: A the screen less CurScreen, $10-$11
CHECK_LEVEL     = B_CHECK_LEVEL         ; CheckLevelEnemiesSub
CUR_LEVEL       = $20
SCROLL_DISABLE  = $D8
COLL_IRQ        = $67           ; IRQBufferCollisionFlag: the terrain read per status-bar split

; The game's read ($D9D9, in place of JSR CheckLevelEnemiesSub, bank $38 in place), then the
; hack's.
wide_spawns:
    JSR      CHECK_LEVEL
    LDA      WV_MO
    BNE      :+
    RTS
:   LDA      SCROLL_DISABLE
    ORA      AREA_SCROLL
    BEQ      :+
    JMP      @reset
:
    LDA      #$01
    STA      WV_WIDE
    JSR      area_screens
    ; the edges: right = camera + 256 + band, left = camera - band (16 bits, signed)
    LDA      SCROLL_X
    CLC
    ADC      WV_MO
    STA      WV_ERL
    LDA      CUR_SCREEN
    ADC      #$01
    STA      WV_ERH
    LDA      SCROLL_X
    SEC
    SBC      WV_MO
    STA      WV_ELL
    LDA      CUR_SCREEN
    SBC      #$00
    STA      WV_ELH
    LDA      WV_INIT
    BEQ      @to_start
    ; the right edge moved: under 64 pixels, the entries passed; else a new start
    LDA      WV_ERL
    SEC
    SBC      WV_LRL
    STA      WV_T
    LDA      WV_ERH
    SBC      WV_LRH
    BEQ      @right_on
    CMP      #$FF
    BNE      @to_start
    LDA      WV_T                   ; back: nothing passed on the right
    CMP      #$C0
    BCS      @left
@to_start:
    JMP      @start
@right_on:
    LDA      WV_T
    CMP      #$40
    BCS      @to_start
    LDA      WV_T
    BEQ      @left
    ; [last right, right)
    LDA      WV_LRL
    STA      WV_AL
    LDA      WV_LRH
    STA      WV_AH
    LDA      WV_ERL
    STA      WV_BL
    LDA      WV_ERH
    STA      WV_BH
    LDA      #$01
    STA      WV_SIDE
    JSR      sweep
@left:
    ; the left edge moved left: [left, last left)
    LDA      WV_LLL
    SEC
    SBC      WV_ELL
    STA      WV_T
    LDA      WV_LLH
    SBC      WV_ELH
    BNE      @done
    LDA      WV_T
    BEQ      @done
    CMP      #$40
    BCS      @done
    LDA      WV_ELL
    STA      WV_AL
    LDA      WV_ELH
    STA      WV_AH
    LDA      WV_LLL
    STA      WV_BL
    LDA      WV_LLH
    STA      WV_BH
    LDA      #$FF
    STA      WV_SIDE
    JSR      sweep
    JMP      @done
@start:
    ; a new start: both margins' entries, [camera + 256, right) and [left, camera)
    LDA      SCROLL_X
    STA      WV_AL
    LDA      CUR_SCREEN
    CLC
    ADC      #$01
    STA      WV_AH
    LDA      WV_ERL
    STA      WV_BL
    LDA      WV_ERH
    STA      WV_BH
    LDA      #$01
    STA      WV_SIDE
    JSR      sweep
    LDA      WV_ELL
    STA      WV_AL
    LDA      WV_ELH
    STA      WV_AH
    LDA      SCROLL_X
    STA      WV_BL
    LDA      CUR_SCREEN
    STA      WV_BH
    LDA      #$FF
    STA      WV_SIDE
    JSR      sweep
    LDA      #$01
    STA      WV_INIT
@done:
    JSR      picture_hits
    LDA      WV_ERL
    STA      WV_LRL
    LDA      WV_ERH
    STA      WV_LRH
    LDA      WV_ELL
    STA      WV_LLL
    LDA      WV_ELH
    STA      WV_LLH
    LDA      #$00
    STA      WV_WIDE
@out:
    RTS
@reset:
    LDA      #$00
    STA      WV_INIT
    RTS

; A shot of the crew reaching a picture (the shots in the margins, bucky_attacks_4_3 off): the
; picture's entry made at once in its slot, awake, from the list (SpawnLevelEnemy, $0E-$0F and
; Y its byte 0); a slot then busy leaves the picture as it is.
picture_hits:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @out
    LDY      #$0F
@one:
    LDA      REC_KIND,y
    CMP      #$01
    BNE      @next
    LDA      REC_PH,y
    BEQ      @next
    JSR      rec_screen
    LDX      #$0D
@shot:
    LDA      ENEMY_FLAGS,x
    BPL      @no
    LDA      TRK_ON,x
    BPL      @no
    LDA      ENEMY_X,x              ; |dx| below the boxes' widths
    SEC
    SBC      WV_LO
    STA      WV_T
    LDA      TRK_HI,x
    SBC      WV_HI
    BEQ      @dx
    CMP      #$FF
    BNE      @no
    LDA      WV_T
    EOR      #$FF
    CLC
    ADC      #$01
    BEQ      @no
    STA      WV_T
@dx:
    LDA      ENEMY_W,x
    CLC
    ADC      REC_W,y
    CMP      WV_T
    BCC      @no
    BEQ      @no
    LDA      ENEMY_Y,x              ; |dy| below the heights
    SEC
    SBC      REC_Y,y
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   STA      WV_T
    LDA      ENEMY_H,x
    CLC
    ADC      REC_H,y
    CMP      WV_T
    BCC      @no
    BEQ      @no
    JSR      wake_picture
    JMP      @next
@no:
    INX
    CPX      #$10
    BCC      @shot
@next:
    DEY
    BPL      @one
@out:
    RTS

; Record Y's picture made now, awake; Y kept.
wake_picture:
    STY      WV_REC
    LDA      WV_HI
    STA      WV_SIDE
    LDA      REC_KL,y
    SEC
    SBC      #$01
    STA      $0E
    LDA      REC_KH,y
    SBC      #$00
    STA      $0F
    LDA      #$01
    STA      WV_WAKE
    LDY      #$00
    JSR      SPAWN_LEVEL
    LDA      #$00
    STA      WV_WAKE
    LDX      #$0F
:   LDA      TRK_ON,x               ; its x read
    AND      #$40
    BEQ      @slot
    LDA      TRK_ON,x
    AND      #$BF
    STA      TRK_ON,x
    LDA      ENEMY_X,x
    STA      TRK_X,x
    LDY      WV_REC                 ; made: the picture goes
    LDA      #$00
    STA      REC_KIND,y
@slot:
    DEX
    BNE      :-
    LDY      WV_REC
    RTS

; The area's screens: between its two entrances' (LevelAreaInfoPointer $39, 8 bytes an area at
; CurArea $37: the screens at +1 and +5, HandlePlayerMovementX_CheckWarp, bank 0 $954A).
area_screens:
    LDA      CUR_AREA
    CLC
    ADC      #$01
    TAY
    LDA      (AREA_INFO),y
    STA      WV_SFIRST
    TYA
    CLC
    ADC      #$04
    TAY
    LDA      (AREA_INFO),y
    CMP      WV_SFIRST
    BCS      :+
    LDY      WV_SFIRST
    STA      WV_SFIRST
    TYA
:   STA      WV_SLAST
    RTS

; The entries of world x in [WV_A, WV_B) (16 bits; at most 64 pixels, or a margin), screen by
; screen, through the game's own CheckLevelScreenEnemies (A the screen less CurScreen, $10-$11
; the x range in it; an x of $FF is past the range, as in the game's own splits).
sweep:
    LDA      WV_AH
    BMI      @next                  ; left of the area's first screen
@screen:
    LDA      WV_AH                  ; this screen's part: [A, the end of A's screen or B)
    CMP      WV_BH
    BEQ      @last
    BCS      @end
    LDA      WV_AL
    STA      $10
    LDA      #$FF
    STA      $11
    JSR      one_screen
@next:
    INC      WV_AH
    LDA      #$00
    STA      WV_AL
    JMP      @screen
@last:
    LDA      WV_AL
    CMP      WV_BL
    BCS      @end
    STA      $10
    LDA      WV_BL
    STA      $11
    JSR      one_screen
@end:
    RTS

one_screen:
    LDA      WV_AH
    CMP      #$80                   ; past the level's screens (the game reads none past $7F)
    BCS      @out
    CMP      WV_SFIRST              ; out of the area (its two entrances' screens)
    BCC      @out
    LDA      WV_SLAST
    CMP      WV_AH
    BCC      @out
    LDA      CUR_LEVEL              ; the list's pointer, as CheckLevelEnemiesSub sets it
    ASL      A
    TAY
    LDA      LEVEL_LISTS,y
    STA      $0C
    LDA      LEVEL_LISTS + 1,y
    STA      $0D
    LDA      WV_AH
    SEC
    SBC      CUR_SCREEN
    JSR      CHECK_SCREEN
    ; the slots made by it: their place
    LDX      #$0F
:   LDA      TRK_ON,x
    AND      #$40
    BEQ      @slot
    LDA      TRK_ON,x
    AND      #$BF
    STA      TRK_ON,x
    LDA      ENEMY_X,x
    STA      TRK_X,x
@slot:
    DEX
    BNE      :-
@out:
    RTS

; SpawnLevelEnemy's test of its slot ($DAF4, in place of LDA Enemy_Flags,x; the game's BNE
; follows: Z set, the slot taken). X the entry's slot, ($0E),Y its byte 1.
;
; The hack's read (WV_WIDE): a plain enemy or item in a free slot is made, asleep with
; margin_freeze, in the margin of WV_SIDE (its x's high byte); else left for later.
;
; The game's read: a slot held by an object in a margin, other than this entry made ahead, is
; given to the entry (its holder in the reserve or taken away).
wide_slot:
    JSR      entry_key
    STA      WV_KH
    LDA      WV_T
    STA      WV_KL
    LDA      WV_WIDE
    BEQ      @game
    LDA      ENEMY_FLAGS,x
    BNE      @out
    INY
    INY
    LDA      ($0E),y                ; the kind
    DEY
    DEY
    JSR      early_kind
    BCC      @refuse
    LDA      WV_WAKE                ; a shot reached its picture: made now, awake
    BNE      @slot
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @slot
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @slot
    JSR      picture                ; asleep without a slot: a picture
    JMP      @refuse
@slot:
    LDA      #$C0                   ; tracked, its x read once made
    STA      TRK_ON,x
    LDA      WV_WAKE
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    INC      TRK_ON,x               ; asleep
:   LDA      WV_SIDE
    STA      TRK_HI,x
    LDA      WV_KH
    STA      TRK_EH,x
    LDA      WV_KL
    STA      TRK_EL,x
    LDA      #$00                   ; Z: free
    RTS
@refuse:
    LDA      #$01
@out:
    RTS
@game:
    JSR      drop_picture           ; its picture, if any, goes
    LDA      ENEMY_FLAGS,x
    BEQ      @take
    LDA      TRK_HI,x
    BEQ      @busy                  ; held on the screen, as in the game
    LDA      WV_KH
    CMP      TRK_EH,x
    BNE      @give
    LDA      WV_KL
    CMP      TRK_EL,x
    BEQ      @busy                  ; this very entry, made ahead or come back
@give:
    TYA                             ; Y kept: SpawnLevelEnemy reads the entry on with it after
    PHA                             ; the hook (release loses it: the entry read 24 bytes on, in
    JSR      release                ; another screen's list, made a stray object, a "Blinky fire"
    PLA                             ; drawn as the player, the owner's movie mv4, 2026-12-29)
    TAY
@take:
    LDA      WV_KH                  ; the slot made from this entry
    STA      TRK_EH,x
    LDA      WV_KL
    STA      TRK_EL,x
    LDA      #$00
    RTS
@busy:
    LDA      ENEMY_FLAGS,x
    RTS

; The entry at ($0E),Y (its byte 1) as a picture, unless it is one already. X, Y kept.
picture:
    STY      WV_EY
    JSR      find_picture
    BCS      @out
    JSR      rec_alloc
    BCC      @out
    LDA      #$01
    STA      REC_KIND,y
    STY      WV_REC
    LDA      WV_KL
    STA      REC_KL,y
    LDA      WV_KH
    STA      REC_KH,y
    LDA      WV_AH                  ; its screen: the sweep's
    STA      REC_WH,y
    LDA      #$00
    STA      REC_P2,y
    STA      REC_P3,y
    STA      REC_PH,y
    STA      REC_W,y
    STA      REC_H,y
    LDA      #$FF
    STA      REC_SH,y
    LDY      WV_EY
    DEY
    LDA      ($0E),y                ; x in its screen
    INY
    INY
    PHA
    LDA      ($0E),y                ; y
    INY
    PHA
    LDA      ($0E),y                ; the kind: its first animation
    TAY
    LDA      INITIAL_ANIM,y
    LDY      WV_REC
    STA      REC_SL,y
    PLA
    STA      REC_Y,y
    PLA
    STA      REC_WL,y
@out:
    LDY      WV_EY
    RTS

; C set when a picture of the entry WV_KH:WV_KL exists, its record in Y.
find_picture:
    LDY      #$0F
@one:
    LDA      REC_KIND,y
    CMP      #$01
    BNE      @next
    LDA      REC_KL,y
    CMP      WV_KL
    BNE      @next
    LDA      REC_KH,y
    CMP      WV_KH
    BNE      @next
    SEC
    RTS
@next:
    DEY
    BPL      @one
    CLC
    RTS

; The entry WV_KH:WV_KL's picture goes, if there is one. X, Y kept.
drop_picture:
    STY      WV_EY
    JSR      find_picture
    BCC      :+
    LDA      #$00
    STA      REC_KIND,y
:   LDY      WV_EY
    RTS
; The address of the entry's byte 1 ($0E + Y): its key, high byte in A, low byte in WV_T.
entry_key:
    TYA
    CLC
    ADC      $0E
    STA      WV_T
    LDA      $0F
    ADC      #$00
    RTS

; Slot X's object, in a margin, leaves its slot: kept in the reserve with margin_reserve (a
; record of its 29 bytes, $0500-$06CF, drawn still until its slot is free again, then put back
; there, every byte), else taken away (the original would not have it there).
release:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @drop
    JSR      rec_alloc
    BCC      @drop
    LDA      #$02
    STA      REC_KIND,y
    TXA
    STA      REC_SLOT,y
    LDA      TRK_ON,x
    STA      REC_ON,y
    LDA      TRK_EL,x
    STA      REC_KL,y
    LDA      TRK_EH,x
    STA      REC_KH,y
    LDA      ENEMY_X,x              ; its world x: the camera plus its 16-bit screen x
    CLC
    ADC      SCROLL_X
    STA      REC_WL,y
    LDA      TRK_HI,x
    ADC      CUR_SCREEN
    STA      REC_WH,y
    LDA      ENEMY_Y,x
    STA      REC_Y,y
    LDA      ENEMY_SPRLO,x
    STA      REC_SL,y
    LDA      ENEMY_SPRHI,x
    STA      REC_SH,y
    LDA      ENEMY_PROPS,x
    STA      REC_P2,y
    LDA      ENEMY_T7,x
    STA      REC_P3,y
    LDA      #$00
    STA      REC_PH,y
    JSR      rec_pointers
    JSR      save_slot
@drop:
    LDA      #$00
    STA      ENEMY_FLAGS,x
    STA      TRK_ON,x
    STA      TRK_HI,x
    STA      TRK_EL,x
    STA      TRK_EH,x
    RTS

; ---------------------------------------------------------------------------------------------
; The records: the reserve's objects (2) and the asleep pictures (1), each with its world x
; (the camera's plus its screen x), y, sprite and attributes, drawn after the game's sprites
; (defer_records), grey with margin_freeze_tint. A record leaves past the objects' band.
;
; Pictures (margin_freeze_slotless, with margin_freeze): an entry the hack's read makes ahead is a
; picture of its kind's first frame (EnemyInitialAnimation, bank $38 $92A7), taking no slot.
; The game's own read makes the entry where it makes it (its slot then free or not, as in the
; original), and the picture goes; past the screen's edge without it, it goes too. A shot of the
; crew reaching a picture (bucky_attacks_4_3 off) makes its entry at once in its slot, awake.

REC_KIND        = EXT + $400    ; per record (16): 0 free, 1 picture, 2 in the reserve
REC_WL          = EXT + $410    ; its world x
REC_WH          = EXT + $420
REC_Y           = EXT + $430    ; its y on the screen
REC_SL          = EXT + $440    ; its sprite (a picture's animation until resolved, REC_SH $FF)
REC_SH          = EXT + $450
REC_P2          = EXT + $460    ; its attributes and tile flip
REC_P3          = EXT + $470
REC_KL          = EXT + $480    ; its list entry
REC_KH          = EXT + $490
REC_SLOT        = EXT + $4A0    ; in the reserve: its slot
REC_PL          = EXT + $4B0    ; its metasprite (REC_PH 0: not resolved yet)
REC_PH          = EXT + $4C0
REC_W           = EXT + $4D0    ; a picture's box (from its animation), for the shots
REC_H           = EXT + $4E0
REC_ON          = EXT + $4F0    ; in the reserve: its tracker state
REC_DATA        = $3500         ; per record, 32 bytes: the slot's 29 bytes
ENEMY_SPRLO     = $0540
ENEMY_SPRHI     = $0550
ENEMY_T7        = $06C0
ENEMY_W         = $05B0
ENEMY_H         = $05C0
INITIAL_ANIM    = B_INITIAL_ANIM         ; bank $38: EnemyInitialAnimation
SPAWN_LEVEL     = B_SPAWN_LEVEL         ; SpawnLevelEnemy: ($0E),Y the entry
WV_REC          = EXT + $307    ; a record's index
WV_WAKE         = EXT + $308    ; the hack's read makes its entry awake, in its slot
WV_KL           = EXT + $309    ; the entry's key at hand
WV_KH           = EXT + $30A
WV_EY           = EXT + $30B    ; its offset in its list

; Y a free record, C set; C clear when none is free. X kept.
rec_alloc:
    LDY      #$0F
:   LDA      REC_KIND,y
    BEQ      :+
    DEY
    BPL      :-
    CLC
    RTS
:   SEC
    RTS

; $00 the record Y's bytes: REC_DATA + 32 x Y. X, Y kept.
rec_pointers:
    TYA
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      $00
    TYA
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      #>REC_DATA
    STA      $01
    RTS

; Slot X's 29 bytes ($0500 + 16k + X, k 0-28) into the record at ($00), or back from it. X kept,
; Y lost.
save_slot:
    LDA      #$00
    BEQ      copy_slot
load_slot:
    LDA      #$01
copy_slot:
    STA      $05
    LDY      #$00
@byte:
    TYA
    AND      #$0F
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      $02
    TXA
    CLC
    ADC      $02
    STA      $02
    LDA      #>ENEMY_FLAGS
    CPY      #$10
    BCC      :+
    LDA      #>ENEMY_FLAGS + 1
:   STA      $03
    STY      $04
    LDA      $05
    BNE      @load
    LDY      #$00
    LDA      ($02),y
    LDY      $04
    STA      ($00),y
    JMP      @next
@load:
    LDA      ($00),y
    LDY      #$00
    STA      ($02),y
    LDY      $04
@next:
    INY
    CPY      #29
    BCC      @byte
    RTS

; The records each frame (wide_track): their screen x from the camera; one past the band goes,
; a picture on the screen goes (the game's read made its entry there, or would not); one in the
; reserve whose slot is free again goes back into it, every byte.
records_update:
    LDY      #$0F
@one:
    LDA      REC_KIND,y
    BEQ      @next
    JSR      rec_screen
    LDA      WV_MO
    BEQ      @free
    LDA      WV_HI
    JSR      in_band_lo
    BCC      @free
    LDA      REC_KIND,y
    CMP      #$02
    BEQ      @reserve
    LDA      WV_HI
    BEQ      @free                  ; a picture on the screen
    BNE      @next
@reserve:
    LDA      REC_SLOT,y
    TAX
    LDA      ENEMY_FLAGS,x
    BNE      @next
    STY      WV_REC
    JSR      rec_pointers
    JSR      load_slot
    LDY      WV_REC
    LDA      WV_LO
    STA      ENEMY_X,x
    STA      TRK_X,x
    LDA      WV_HI
    STA      TRK_HI,x
    LDA      REC_ON,y
    STA      TRK_ON,x
    LDA      REC_KL,y
    STA      TRK_EL,x
    LDA      REC_KH,y
    STA      TRK_EH,x
@free:
    LDA      #$00
    STA      REC_KIND,y
@next:
    DEY
    BPL      @one
    RTS

; Record Y's screen x (its world x less the camera): WV_HI:WV_LO. X, Y kept.
rec_screen:
    LDA      REC_WL,y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    STA      WV_T
    LDA      REC_WH,y
    SBC      CUR_SCREEN
    STA      WV_HI
    RTS

; in_band for high byte A, low byte WV_T, keeping X and Y.
in_band_lo:
    STY      WV_EY
    JSR      in_band
    LDY      WV_EY
    RTS

; The records' draws (wide_build, after the game's build, bank $3A in place): each record's
; metasprite resolved once (a picture's from its animation's first frame: AnimationInfo/Data
; 00/01 PointerTable, as SetEnemyAnimationSub $C6BE reads them; then the sprite's pointer, as
; UpdateEnemyAnimationSub_NoAnim $D215), then a deferred draw, grey.
ANIM_INFO0      = $A769         ; bank $3A: AnimationInfo00PointerTable (even animations)
ANIM_INFO1      = $A9E8         ; AnimationInfo01PointerTable - 1 (odd ones)
ANIM_DATA0      = $A1A7         ; AnimationData00PointerTable
ANIM_DATA1      = $A49D         ; AnimationData01PointerTable - 1
SPRITES_0       = $8001         ; SpriteData000PointerTable, 100, 200, 300
SPRITES_1       = $8A74
SPRITES_2       = $9182
SPRITES_3       = $9A9E
defer_records:
    LDA      WV_MO
    BEQ      @out
    LDY      #$0F
@one:
    LDA      REC_KIND,y
    BEQ      @next
    LDA      REC_PH,y
    BNE      @resolved
    STY      WV_REC
    JSR      resolve
    LDY      WV_REC
    LDA      REC_PH,y
    BEQ      @next
@resolved:
    LDX      DEF_N
    CPX      #DEF_MAX
    BCS      @out
    JSR      rec_screen
    LDA      WV_LO
    STA      DEF_X,x
    LDA      WV_HI
    STA      DEF_XH,x
    TYA
    ORA      #$80
    STA      DEF_SLOT,x
    LDA      REC_PL,y
    STA      DEF_PL,x
    LDA      REC_PH,y
    STA      DEF_PH,x
    LDA      REC_Y,y
    STA      DEF_Y,x
    LDA      REC_P2,y
    STA      DEF_P2,x
    LDA      REC_P3,y
    STA      DEF_P3,x
    LDA      #$00
    STA      DEF_MODE,x
    LDA      #$01
    STA      DEF_TINT,x
    INC      DEF_N
@next:
    DEY
    BPL      @one
@out:
    RTS

; Record WV_REC's metasprite (Y the record).
resolve:
    LDA      REC_SH,y
    CMP      #$FF
    BNE      @sprite
    LDA      REC_SL,y               ; a picture: its animation
    TAX
    LSR      A
    BCS      @odd
    LDA      ANIM_INFO0,x
    STA      $08
    LDA      ANIM_INFO0 + 1,x
    STA      $09
    LDA      ANIM_DATA0,x
    STA      $0A
    LDA      ANIM_DATA0 + 1,x
    STA      $0B
    JMP      @frame
@odd:
    LDA      ANIM_INFO1,x
    STA      $08
    LDA      ANIM_INFO1 + 1,x
    STA      $09
    LDA      ANIM_DATA1,x
    STA      $0A
    LDA      ANIM_DATA1 + 1,x
    STA      $0B
@frame:
    LDY      #$01
    LDA      ($08),y                ; its box
    LDX      WV_REC
    STA      REC_W,x
    INY
    LDA      ($08),y
    PHA
    AND      #$3F
    STA      REC_H,x
    PLA
    ROL      A                      ; bits 6-7: the sprite's high part
    ROL      A
    ROL      A
    AND      #$03
    STA      REC_SH,x
    LDY      #$01
    LDA      ($0A),y                ; the first frame's sprite
    STA      REC_SL,x
    TXA
    TAY
@sprite:
    LDA      REC_SL,y
    TAX
    LDA      REC_SH,y
    BEQ      @s0
    CMP      #$01
    BEQ      @s1
    CMP      #$02
    BEQ      @s2
    LDA      SPRITES_3,x
    PHA
    LDA      SPRITES_3 + 1,x
    JMP      @set
@s2:
    LDA      SPRITES_2,x
    PHA
    LDA      SPRITES_2 + 1,x
    JMP      @set
@s1:
    LDA      SPRITES_1,x
    PHA
    LDA      SPRITES_1 + 1,x
    JMP      @set
@s0:
    LDA      SPRITES_0,x
    PHA
    LDA      SPRITES_0 + 1,x
@set:
    STA      REC_PH,y
    PLA
    STA      REC_PL,y
    RTS

; C set for a kind made ahead in the margins: the troopers, the walkers and fliers that live in
; one place, the items (every other kind draws into the nametables or the terrain at its screen
; place, belongs to a boss or an area's machinery, or makes its own objects at the screen's
; places: it waits for the game's read).
early_kind:
    CMP      #$05                   ; trooper
    BEQ      @yes
    CMP      #$07                   ; trooper 2
    BEQ      @yes
    CMP      #$0A                   ; caterpillar, spider, beehive, bee
    BCC      @no
    CMP      #$0E
    BCC      @yes
    CMP      #$10                   ; the items: life, power, 1-up, coin
    BCC      @no
    CMP      #$14
    BCC      @yes
    CMP      #$18                   ; rolling boulder
    BEQ      @yes
    CMP      #$1C                   ; fish
    BEQ      @yes
    CMP      #$1F                   ; falling tree platforms
    BEQ      @yes
    CMP      #$20
    BEQ      @yes
    CMP      #$21                   ; side flower, falling rock
    BEQ      @yes
    CMP      #$22
    BEQ      @yes
    CMP      #$29                   ; lava bubble
    BEQ      @yes
    CMP      #$2E                   ; rolling trooper
    BEQ      @yes
    CMP      #$36                   ; jetpack, ice spike, ice block troopers
    BCC      @no
    CMP      #$39
    BCC      @yes
    CMP      #$42                   ; icicle, icicle trooper
    BEQ      @yes
    CMP      #$43
    BEQ      @yes
    CMP      #$45                   ; crater gun
    BEQ      @yes
    CMP      #$47                   ; dive bomber
    BEQ      @yes
    CMP      #$57                   ; trench trooper
    BEQ      @yes
    CMP      #$63                   ; ceiling slug, up-down beetle
    BEQ      @yes
    CMP      #$64
    BEQ      @yes
    CMP      #$67                   ; spike bug
    BEQ      @yes
    CMP      #$6B                   ; falling asteroid
    BEQ      @yes
    CMP      #$74                   ; escaping trooper
    BEQ      @yes
    CMP      #$84                   ; crocodile
    BEQ      @yes
@no:
    CLC
    RTS
@yes:
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The distances: the game takes |x - x'| on 8 bits between two slots (the player's touch $83D0,
; the shots' hits $8678, the platforms $8934, bank 0). In place of LDA Enemy_X,x / SEC / SBC x' /
; BCS / EOR / CLC / ADC #1, then JMP to its CMP $00: the distance on the ninth bits, $FF when 256
; and more (no hit); an asleep object takes no hit and gives none.

; X an enemy, the player (slot 0) the other; Y kept.
wide_dx_player:
    STY      WV_SY
    LDY      #$00
    JSR      wide_dx
    LDY      WV_SY
    RTS
; An enemy's x less the player's, for a script's distance test (Enemy63's drop, $E1EF; Enemy2E's
; turn, bank 2 $95F5; in place of LDA Enemy_X,x / SEC / SBC Enemy_X): the game's 8-bit
; difference on the screen; for an object in a margin (or seen at the edge), its true distance
; on 16 bits, given as the 8-bit difference when it is within -128..127, else $80, which no such
; test takes (the drop below $40, the turn in $30-$4F or $B0-$CF).
wide_pdx:
    LDA      TRK_ON,x
    BPL      @game
    LDA      TRK_HI,x
    BNE      @far
@game:
    LDA      ENEMY_X,x
    SEC
    SBC      ENEMY_X
    RTS
@far:
    STA      WV_T2
    LDA      ENEMY_X,x
    INX
    CPX      WV_FAKE
    PHP
    DEX
    PLP
    BNE      :+
    LDA      WV_SAVEX
:   SEC
    SBC      ENEMY_X
    STA      WV_T
    LDA      WV_T2
    SBC      #$00
    BEQ      @positive
    CMP      #$FF
    BNE      @neutral
    LDA      WV_T                   ; -256..-1: -128..-1 kept
    BMI      @out
@neutral:
    LDA      #$80
    RTS
@positive:
    LDA      WV_T                   ; 0..255: 0..127 kept
    BMI      @neutral
@out:
    RTS
; A shot of the crew (Y) and an enemy (X), CheckBulletCollision ($8678): an asleep enemy the
; shot reaches across is woken (bucky_attacks_4_3 off, the shots fly into the margins), the hit
; then counting from the next frame, as for one coming on the screen.
wide_dx_shot:
    LDA      TRK_ON,x
    LSR      A
    BCC      wide_dx
    LDA      TRK_ON,y
    LSR      A
    BCS      dx_far
    JSR      dx_awake
    CMP      $00
    BCS      dx_far
    LDA      ENEMY_H,x              ; the boxes' heights too
    CLC
    ADC      ENEMY_H,y
    STA      WV_T2
    LDA      ENEMY_Y,x
    SEC
    SBC      ENEMY_Y,y
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   CMP      WV_T2
    BCS      dx_far
    LDA      TRK_ON,x               ; reached: awake
    AND      #$FE
    STA      TRK_ON,x
    BCC      dx_far
; X an object, Y the other.
wide_dx:
    LDA      TRK_ON,x
    ORA      TRK_ON,y
    LSR      A
    BCS      dx_far                 ; one of them asleep
dx_awake:
    LDA      ENEMY_X,x
    SEC
    SBC      ENEMY_X,y
    STA      WV_T
    LDA      TRK_HI,x
    SBC      TRK_HI,y
    BEQ      @positive              ; 0-255
    CMP      #$FF
    BNE      dx_far
    LDA      WV_T                   ; -256..-1
    EOR      #$FF
    CLC
    ADC      #$01
    BEQ      dx_far                   ; -256
    RTS
@positive:
    LDA      WV_T
    RTS
dx_far:
    LDA      #$FF
    RTS

; The player and an enemy facing each other (EnemyFacePlayer $E771, whole): the game's compare
; (C: the player at or right of the enemy) on the ninth bits.
wide_face:
    LDA      TRK_HI,x
    BEQ      @screen
    ASL      A                      ; $FF: left of the player (C set), 1: right of him (C clear)
    JMP      @flip
@screen:
    LDA      ENEMY_X
    CMP      ENEMY_X,x
@flip:
    ROR      A
    ROR      A
    AND      #$40
    STA      ENEMY_PROPS,x
    RTS

; ---------------------------------------------------------------------------------------------
; The sprites. The page is built in the NMI (UpdateEnemyAnimationCheck $D14B, bank $3A in place):
; each object's metasprite from its x, the pieces past an edge left out. An object in a margin is
; left out of the game's build and drawn after it, as are the pieces past the edges of an object
; on the screen: the screen's sprites first, the margins' in the entries the page has left, from
; a deferred draw that turns each frame when they do not all fit. Each margin sprite's high byte
; in WIDE_SPRHI (the page's cleared at each build, kept per page through $500C).

; The build's call ($D158, in place of JSR UpdateEnemyAnimation): first the CPU time asked for
; (255 with no_slowdown, else HACK_LINES with a band, else 0), written every frame; then the
; game's build, then the deferred draws.
wide_build:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      :+
    LDA      #$FF
    BNE      @clock
:   LDA      #BASE_LINES
    LDX      WV_MO
    BEQ      @clock
    LDA      #HACK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    LDA      GAME_MODE              ; out of play ($05, death $06): the tracker's slots forgotten
    CMP      #$05
    BEQ      @play
    CMP      #$06
    BEQ      @play
    LDA      WV_PLAY
    BEQ      @play
    LDA      #$00
    STA      WV_PLAY
    STA      WV_MO
    STA      WV_INIT
    LDX      #$0F
:   STA      TRK_ON,x
    STA      TRK_HI,x
    STA      REC_KIND,x             ; and the records
    DEX
    BPL      :-
@play:
    LDA      #$00
    STA      DEF_N
    JSR      ENEMY_ANIMATION
    JSR      defer_records
    LDA      DEF_N
    BNE      @draw
    LDA      WV_DIRTY
    BEQ      @end
    LDA      #$00
    STA      WV_DIRTY
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #>OAM
    STA      WIDE_PAGE
@end:
    RTS
@draw:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #>OAM
    STA      WIDE_PAGE              ; the page built: its high bytes start from 0
    STA      WV_DIRTY
    LDA      DEF_N                  ; the first draw: the frame modulo their number
    STA      WV_K
    LDA      FRAME
:   CMP      DEF_N
    BCC      :+
    SBC      DEF_N
    JMP      :-
:   STA      WV_I
    LDX      $0C                    ; the page's first free entry
@one:
    CPX      #$00
    BEQ      @full
    LDY      WV_I
    JSR      draw_deferred
    INC      WV_I
    LDA      WV_I
    CMP      DEF_N
    BCC      :+
    LDA      #$00
    STA      WV_I
:   DEC      WV_K
    BNE      @one
@full:
    RTS

; One object's draw ($D272, in place of JSR DrawSprite: $00-$03 its x, y, attributes and tile
; flip, $08 its metasprite, X = $0D its slot, $0C the page's next entry). In a margin: kept for the
; deferred draw, X back to $0C for the game's STX $0C. On the screen near an edge: kept for its
; pieces past the edge, then the game's draw.
wide_spr:
    LDA      WV_MO
    BEQ      @game
    LDA      TRK_ON,x
    BPL      @fin
    LDA      TRK_HI,x
    BNE      @margin
    LDA      $00
    CMP      #$40
    BCC      @edge
    CMP      #$C0
    BCC      @game
@edge:
    LDA      #$01
    JSR      defer
@game:
    JMP      DRAW_SPRITE
@margin:
    LDA      #$00
    JSR      defer
    LDX      $0C
    RTS
; Level 1's ship fins (Enemy0E, x from the band's IRQ scroll, ShipPartSetXPos bank 2): the
; band is drawn the same in both nametables, so the wide picture shows its ship twice, 256
; pixels apart; the game's one fin goes on the copy on the screen. The other copy's fin is the
; same draw 256 pixels away, on its side (else the fin jumped from one ship to the other when
; its x wrapped, the owner's movie mv5). A picture only: the game's fin is the one that shoots.
@fin:
    LDA      ENEMY_ID,x
    CMP      #$0E
    BNE      @game
    LDY      DEF_N
    CPY      #DEF_MAX - 1
    BCS      @game
    LDA      #$01                   ; its pieces in the margins only: the centre is the game's
    JSR      defer                  ; at its own x: the pieces past the edge (the game wraps
    LDY      DEF_N                  ; those of a fin at x $F9-$FF to the left edge, where the
    DEY                             ; other copy is)
    LDA      #$00
    JSR      fin_at
    LDA      #$01
    JSR      defer                  ; on the other copy, 256 pixels away on its side
    LDY      DEF_N
    DEY
    LDA      ENEMY_X,x
    ASL      A                      ; C: in the right half, the copy on the left
    LDA      #$01
    BCC      :+
    LDA      #$FF
:   JSR      fin_at
    JMP      DRAW_SPRITE

; Deferred draw Y of the fin X: at its x (ENEMY_X, not the draw's: $00 is not it when the game
; wraps the fin), A its high byte, not grey.
fin_at:
    STA      DEF_XH,y
    LDA      ENEMY_X,x
    STA      DEF_X,y
    LDA      #$00
    STA      DEF_TINT,y
    RTS

; Keeps slot X's draw, A its mode.
defer:
    LDY      DEF_N
    CPY      #DEF_MAX
    BCS      @out
    STA      DEF_MODE,y
    LDA      TRK_ON,x               ; grey when asleep, with margin_freeze_tint
    AND      #$01
    STA      DEF_TINT,y
    TXA
    STA      DEF_SLOT,y
    LDA      $08
    STA      DEF_PL,y
    LDA      $09
    STA      DEF_PH,y
    LDA      $00
    STA      DEF_X,y
    LDA      TRK_HI,x
    STA      DEF_XH,y
    LDA      $01
    STA      DEF_Y,y
    LDA      $02
    STA      DEF_P2,y
    LDA      $03
    STA      DEF_P3,y
    INC      DEF_N
@out:
    RTS

; Deferred draw Y into the page from entry X (0 once it is full), as DrawSprite does: each
; sprite's y, tile (bit 7: an attribute follows), attributes and x offset; across flipped, the x
; offset is $F8 less it. A sprite is placed on 16 bits when it is in the margins, within the
; margin shown [-WV_M, 256 + WV_M): the whole object for one in a margin, the pieces the game
; left out for one on the screen; grey for an asleep object with margin_freeze_tint.
draw_deferred:
    LDA      DEF_PL,y
    STA      $08
    LDA      DEF_PH,y
    STA      $09
    LDA      DEF_X,y
    STA      $00
    LDA      DEF_XH,y
    STA      $04
    LDA      DEF_Y,y
    STA      $01
    LDA      DEF_P2,y
    STA      $02
    STA      WV_PREV
    LDA      DEF_P3,y
    STA      $03
    LDA      DEF_MODE,y
    STA      $05
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      DEF_TINT,y
    STA      WV_TINT
@tint:
    LDY      #$00
    LDA      ($08),y
    BNE      :+
    RTS
:   STA      WV_N
    INY
@sprite:
    LDA      ($08),y                ; y
    CLC
    ADC      $01
    STA      OAM,x
    INY
    LDA      ($08),y                ; tile: bit 7 says an attribute byte follows
    SEC
    ROL      A
    EOR      $03
    STA      OAM + 1,x
    INY
    BCC      @prev
    LDA      ($08),y
    EOR      $02
    STA      WV_PREV
    INY
@prev:
    LDA      WV_PREV
    STA      OAM + 2,x
    LDA      $02                    ; x offset: flipped, $F8 less it
    AND      #$40
    BEQ      :+
    LDA      #$F8
    SEC
    SBC      ($08),y
    JMP      @offset
:   LDA      ($08),y
@offset:
    STA      WV_T2
    CLC
    ADC      $00
    STA      WV_LO
    LDA      WV_T2
    BMI      :+
    LDA      $04
    ADC      #$00
    JMP      @high
:   LDA      $04
    ADC      #$FF
@high:
    STA      WV_HI
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @skip
    LDA      WV_LO                  ; left margin: x from -WV_M
    CLC
    ADC      WV_M
    BCC      @skip
    BCS      @put
@right:
    LDA      WV_LO                  ; right margin: x below 256 + WV_M
    CMP      WV_M
    BCS      @skip
    BCC      @put
@screen:
    LDA      $05                    ; on the screen: the game drew it (pieces mode), else here
    BNE      @skip
@put:
    LDA      WV_LO
    STA      OAM + 3,x
    LDA      WV_HI
    STA      WIDE_SPRHI,x
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,x
    INX
    INX
    INX
    INX
    BEQ      @full
@skip:
    LDA      #$F4                   ; the entry's y, tile and attributes are written: hidden again
    STA      OAM,x                  ; (else, the object's last piece skipped, the entry showed
    INY                             ; that tile at the x the page held: a stray copy, 2026-12-29)
    DEC      WV_N
    BEQ      @done
    JMP      @sprite
@done:
@full:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Bucky O'Hare (USA) widescreen hack pack.

Usage: python -I tools/build.py <Bucky O'Hare (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000; the game maps 16 KiB pairs at $8000). A
hook's place is written here as an 8 KiB bank of the file and a CPU address, or a CPU address of
the fixed banks; the pack counts in 16 KiB banks, of which only the low 14 bits of the address are
the offset. Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies
them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run
through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction
fetches from power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes
in the game's free space and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/buckyohare.rs).
"""

NAME = "Bucky O'Hare (USA) widescreen"
SOURCE_CRC = 0xE19EE99C         # Bucky O'Hare (USA), data without the header
# The builds: (name, region, places moved from the USA's, the game's bytes changed at a place
# (a call's moved target), ca65 define). Europe and Japan: the same source lines of the
# disassembly (its VER_EUR and VER_JPN builds, rebuilt byte for byte); Europe's fixed banks are
# 2 bytes further from $D158 on, both their level lists (bank 8) further too (src/wide.s, B_*).
EUR_MOVED = {p: p + 2 for p in (0xFB3B, 0xDE05, 0xF94C, 0xE771, 0xD158, 0xD272, 0xD9D9, 0xDAF4,
                                0xDE44, 0xFBC3, 0xE1EF)}
EUR_MOVED[(2, 0x95F5)] = (2, 0x95F1)
EUR_BYTES = {0xFFFC: '3d fb', 0xDE05: '20 35 dc', 0xD158: '20 61 d1', 0xD272: '20 7a d2',
             0xD9D9: '20 e2 d9', 0xFBC3: '20 9b fc', 0xC3EF: '20 f7 d5'}
BUILDS = {
    0xE19EE99C: (NAME, 'ntsc', {}, {}, None),
    0x6720ABAC: ("Bucky O'Hare (Europe) widescreen", 'pal', EUR_MOVED, EUR_BYTES, 'VER_EUR'),
    0x26E82008: ("Bucky O'Hare (Japan) widescreen", 'ntsc', {}, {}, 'VER_JPN'),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's core: the reset vector only (the reset goes through the hack's code first: the
# margin asked for once, the reset's wait ending on the game's own cycle). Every part that runs in
# a frame is a component below, applied only with its option on.
HOOKS = [
    (0xFFFC, '3b fb', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset.
CHECKS = [(0xFB3B, 0x0D)]
# The enemies in the margins, a component of its own (applied only with the option margin_enemies
# on; the other widescreen options are bits its code reads): the play's first and last tasks, the
# object loop's script call, MoveEnemy's edge test (bank 0), SpawnEnemy's end, the distances of
# the touch, the shots' hits and the platforms (bank 0), EnemyFacePlayer, the sprite build and its
# draw of an object.
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    (0xC3EA, 'e6 1a 20 57 8a', lambda s: jsr(s['wide_frame'])),
    (0xC407, 'a9 01 8d 1e 01', lambda s: jsr(s['wide_track'])),
    (0xDE05, '20 33 dc', lambda s: jsr(s['wide_run'])),
    ((0, 0x9F03), 'a5 00 30 04 b0 3e 90 02 90 3a',
     lambda s: jsr(s['wide_mx']) + bytes.fromhex('b0 3f 90 03')),
    (0xF94C, '8a a8 a6 10 38', lambda s: jsr(s['wide_child'])),
    ((0, 0x83D0), 'bd 20 05 38 ed 20 05 b0 05 49 ff 18 69 01',
     lambda s: jsr(s['wide_dx_player']) + jmp(0x83DE)),
    ((0, 0x8678), 'bd 20 05 38 f9 20 05 b0 05 49 ff 18 69 01',
     lambda s: jsr(s['wide_dx_shot']) + jmp(0x8686)),
    ((0, 0x8934), 'bd 20 05 38 ed 20 05 b0 05 49 ff 18 69 01',
     lambda s: jsr(s['wide_dx_player']) + jmp(0x8942)),
    (0xE771, 'ad 20 05 dd 20 05 6a 6a 29 40 9d 30 05 60', lambda s: jmp(s['wide_face'])),
    (0xD158, '20 5f d1', lambda s: jsr(s['wide_build'])),
    (0xD272, '20 78 d2', lambda s: jsr(s['wide_spr'])),
    # The list's read (JSR CheckLevelEnemiesSub, bank $38 in place) and SpawnLevelEnemy's test of
    # the entry's slot.
    (0xD9D9, '20 e0 d9', lambda s: jsr(s['wide_spawns'])),
    (0xDAF4, 'bd 00 05', lambda s: jsr(s['wide_slot'])),
    # The terrain: an object's checks after its motion (JMP CheckEnemyBG) and GetCollisionType's
    # column (without the status-bar split), then on to its TAY.
    (0xDE44, '4c 63 ae', lambda s: jmp(s['wide_bg'])),
    # The floating logs' spawner (Enemy19, bank 2): the log's start at the widescreen's edge.
    ((2, 0x891F), 'b9 38 89 9d 20 05', lambda s: jsr(s['wide_log']) + bytes.fromhex('ea ea ea')),
    # Two scripts' distance tests to the player (Enemy63's drop, Enemy2E's turn, bank 2): on 16
    # bits for an object in a margin.
    (0xE1EF, 'bd 20 05 38 ed 20 05', lambda s: jsr(s['wide_pdx'])),
    ((2, 0x95F5), 'bd 20 05 38 ed 20 05', lambda s: jsr(s['wide_pdx'])),
    (0xC2A9, 'a5 00 18 65 fd 85 02 a5 ff 2a 29 03',
     lambda s: jsr(s['wide_coll']) + jmp(0xC2B5)),
])
# The components: (component = option key, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's call of UpdateSound (JSR $FC99): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xFBC3, '20 99 fc', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play's call of UpdateLevelScroll (JSR $D5F5), then the camera.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC3EF, '20 f5 d5', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the damage's test of the player's life (bank 0, LDA Enemy_HP), every hurt but
    # the pits; a deadly floor (bank 0, LDA #$80 / JMP CheckEnemyCollision_SetDamage) solid; the
    # edge push (bank 0 $9533) kept in the screen.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        ((0, 0x8519), 'ad a0 05', lambda s: jsr(s['wide_inv'])),
        ((0, 0x92A6), 'a9 80 4c 10 85', lambda s: jmp(s['wide_floor'])),
        ((0, 0x9533), 'a9 80 4c 10 85', lambda s: jmp(s['wide_edge'])),
    ]),
    # Level select: the paused frame (JMP UpdatePalette): Select goes to the next area.
    ('level_select', 'Level select (pause, then Select: next area)',
     'Choix du niveau (pause, puis Select : zone suivante)', [
        (0xC3E7, '4c b0 a0', lambda s: jmp(s['wide_level'])),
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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    name, region, moved, changed, define = BUILD
    code, sym = assemble(extra + ([define] if define else []))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(changed.get(place, original))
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
    assert crc in BUILDS, "not a known build of Bucky O'Hare"
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
