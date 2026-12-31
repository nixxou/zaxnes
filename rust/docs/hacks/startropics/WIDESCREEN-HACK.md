# StarTropics: the widescreen hack

This document describes completely the modification of *StarTropics* that Zaxnes ships as a
built-in hack pack, for the USA release, its Virtual Console release, the European release (PAL)
and its Virtual Console release. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from jogalleciez's disassembly in `startropicswide/disasm/jogalleciez` (`SOURCE.txt`:
rebuilt byte for byte with our own ca65/ld65); its names, `docs/DATA.md` and
`docs/ARCHITECTURE.md` are used throughout.

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *StarTropics (USA)*, MMC6 (mapper 4), 256 KiB PRG, 256 KiB CHR-ROM; the same for the others |
| Source data (iNES header excluded) | USA `889129CB`, USA Virtual Console `E7B34C02`, Europe `998422FC`, Europe Virtual Console `F6A64735` |
| Packs | `startropics-widescreen.zxpk` (NTSC, the USA releases), `startropics-europe-widescreen.zxpk` (PAL, the European releases); format 2, mapper 4 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), 35 hooks (bank 30 the NMI, bank 29 the map objects, bank 28 the dungeon enemies' sprites, banks 24 to 27 the ninth bit), the aids' hooks (banks 26, 29, 30, 31); nothing in the game's free space, the MMC6's RAM untouched |

## 2. The game

- MMC6 in PRG mode 1: bank 30 fixed at `$8000`, bank 31 at `$E000`, the map or data bank at
  `$C000` (R6), another at `$A000`.
- `GameMode` (`$00`): 0/1 the overworld and villages, 2 a scene, 3 a dungeon. The game logic runs
  in the NMI (`NMI_FrameServices`: scroll, frame counters, `ReadControllers` at `$80AB`, buttons,
  `UpdateRandom`, sound, then the mode's logic, ending at `NMI_Logic_Done` `$818D`). The main loop
  only waits (`WaitFrame`, bank 31 `$E5BC`-`$E5BF`, on a counter the NMI counts down).
- **The overworld** is a grid of screens, 16 a row (`MapScreens`, `$0400`); a screen is 16 x 15
  metatiles of 16 pixels, in the map bank `MapBank` (`$0132`) at `$C000`, map set `MapSet`
  (`$0133`): its screen table (`$C002 + set`), metatiles of 6 bytes (`$C004 + set`), their
  alternatives for the second layer (`$C006 + set`, chosen by `TerrainHeight` `$5D`). A screen's
  15 row pointers and each row's 16 metatiles are run-length coded (`MapDecodeScreen`,
  `MapUnpackRow`, bank 30). The camera is Mike's position (`$33:$32` x, `$35:$34` y) less 128
  pixels both ways (`CameraTopLeft`, bank 30 `$929C`); the status bar is at the bottom.
- **The map's people** are 8 objects at `$0300 + 16n` (x at `+$0C/+$0D`, y at `+$0E/+$0F`, all
  made when the area is entered). Each frame bit 6 says if one is near Mike (`IsNearPlayerX`,
  bank 29 `$AB82`: at most `$80` pixels left of him, `$87` right, and as near on y): only then is
  it drawn (`MapObjects_Draw`, `$B02E`), does it wander (`MapObjects_Wander` `$AC49`) and block
  (`FindObjectAt` `$ADD1`: state `$C0` and up). The parked Sub-C is drawn the same way
  (`SubC_Draw`, `$A079`). There are no enemies on the map: the fights are in the dungeons.
- **The dungeons** are flip-screen rooms of 16 x 12 metatiles on an 8-wide grid, one screen or
  two side by side (a wide room, 512 pixels, scrolled). A room's record is found in the
  dungeon's lists in bank 16 (`Room_FindRecord`, bank 27); its layout is drawn by
  `RoomDrawOpData` (bank 27 `$AF35`). Six enemy slots, filled when the room is entered from the
  room's placements (`EnemyXSub` `$C4` / `EnemyXHi` `$031E` the room x, `EnemyX` `$BE` the
  screen x). `EnemySprites_UpdateFlags` (bank 28) clears bit 7 of `EnemyStatus` (`$0324`) for an
  enemy out of the band [8, `$F9`) of the screen: it is hidden (`$B8AE`, then
  `EnemySprites_Build` `$B92B`), goes on with its script but neither chases nor shoots
  (`EnemyCmd_40` `$AEF4` and the other aiming commands test bit 7) nor touches Mike or is hit
  (`Combat`, bank 25 `$B12B`, `$B2F2`: bit 7 again). Its AI, its shots and the combat are 8-bit
  screen coordinates. The sprites go through `SpriteShadow` (`$07A0`, 24 records of 4 sprites)
  and the unrolled multiplexer of bank 25 (`SpriteMux_Run`, `$A002`): two rings of 24 places
  (forward records 0-23, backward 23-0), the start from the table at `$A0F5`.
- The dungeon's status split rewrites background palette 3 in the middle of the frame
  (`Irq_PaletteSplit`, bank 30): the playfield's palette is `PaletteBuffer` (`$01A0`).
- Hearts are `Hearts` (`$0112`, half hearts); damage is `PendingDamage` (`$016A`), taken from
  them by `Hud_Playing` (bank 26 `$A163`, `SBC PendingDamage`). Falls into pits are not damage.
- Bank 30's byte at `$8001` is a debug switch (0 in the cartridge): nonzero, the reset opens the
  chapter select on Select+Start and the dungeon select on Start, `CopyDestSlot` is `$81` (no
  saving), and `MapPlayer_TryStep` (bank 29 `$A190`) lets Start walk anywhere.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/startropics.rs`).
  - Overworld and villages (`GameMode` 0/1): each margin tile is decoded from the map screens
    left and right of the screen, as the game decodes them (row pointers, then the row, then the
    metatile's tile and palette, the alternative metatile when the layer is not `TerrainHeight`),
    at the world column under it. Each nametable row is matched to the screen row of the grid it
    shows; the margins stay empty when 26 of its 32 visible tiles are not the map's (status bar,
    scenes, menus). Screen ids are taken without bit 7 (a flag of the game).
  - Dungeons (`GameMode` 3): the room in play is read live from the nametables (tiles and
    attributes: opened doors, broken walls as the game drew them); the rooms beside are drawn
    from the ROM: `Room_FindRecord` replayed on the bank 16 lists (wide rooms in list A, list B,
    list C), the layout's row groups decoded through `RoomDrawOpData`, metatiles of 5 bytes. A
    row is decoded only when 24 of its visible tiles match the rooms (rows 0-23; the status bar
    and transitions keep empty margins). Checked on room `$0C`: the model gives the 768 tiles
    and 191 of the 192 palettes the game draws.
  - The palette is `PaletteBuffer` in both (the split's palette 3 is not the playfield's).
- **The frame's settings** (`wide_nmi`, bank 30 `$80AB` in place of `JSR ReadControllers`): the
  margin asked for (whole tiles, up to 248), the option margin `WV_OM` (0 when `margin_enemies`
  is off), the CPU time, the layout `$22` (high bytes per sprite page, sprites up to 248 pixels
  out), the page declared again on a mode change or after a state load, then the game's call.
- **People in the margins** (`margin_enemies`): `MapObjects_NearPlayerX` (`$AB7C`), the
  scripted near test (`$AB6B`) and the Sub-C's (`$A08C`) take an object as near within the
  margins too (16-bit, `$80 + OM` left, `$87 + OM` right); `MapObjects_Draw`'s x stores (`$B09F`)
  and `SubC_Draw`'s (`$A0B7`) write the 16-bit x less the camera into the sprite's high bytes
  (`WIDE_SPRHI`), the game's own stores when the object is on the screen. Their y is the game's.
- **Asleep in the margins** (`margin_freeze`): an object the game would not take as near (out
  of its own band) but in a margin is drawn, still: `MapObjects_Wander` (`$AC49`) and
  `FindObjectAt` (`$ADD1`) skip it. It wakes when the game's band takes it, as the original
  makes it act. Off: the people in the margins wander and block as on the screen.
- **Grey** (`margin_freeze_tint`): an asleep person, or an enemy held asleep in a dungeon margin,
  is drawn with the tint flag (`WIDE_SPRHI + 1`, per SpriteShadow record).
- **Enemies in the dungeons' margins** (`margin_enemies`): the six slots are the game's, made
  when the room is entered, all of them. `UpdateFlags`' decisions (`$B8AE`, `$B8BD`) and
  `EnemySprites_Build`'s test (`$B8DC`) let an enemy whose room x is in the wide view be drawn
  in the margin. The dungeon's call of `EnemySprites_Draw` (bank 30 `$8159`, `wide_enemies`)
  gives each of the 24 records its high byte (the layout's record counts 4, 8, 12, 20, 24, 18,
  6, 2); the call of `SpriteMux_Run` (`$8172`, `wide_mux`) maps the records to the sprite places
  the multiplexer wrote this frame (its two rings from the start table) and writes their high
  bytes, with the projectiles' and Mike's shots' (`apply_hi`; again after
  `ProjectilesDrawMain`, `$817A`, which comes after the multiplexer in the USA build).
  - With `margin_freeze` on (off by default) such an enemy is held as the game holds it off the
    screen: bit 7 of `EnemyStatus` clear, its script running but no chase, no shot, no contact
    (`wide_build` sets `EnemyX` to its screen x for the draw alone). It wakes when the game's
    own band takes it, or when one of Mike's shots reaches it in the margin
    (`mike_attacks_4_3` off: `wake_by_shot`, then it is awake as below).
  - With `margin_freeze` off it is awake: on the screen for the game (bit 7 set, `EnemyX` the
    low byte of its x less the camera's, `WV_AWK` its high byte), taken again by `UpdateFlags`
    every frame even when neither it nor the camera moves.
- **The ninth bit.** Every 8-bit compare of the game between Mike (his x `PlayerSprX`, his
  weapon's `WeaponHitAtX`, his shots) and an enemy or a projectile is replaced by one that knows
  the high bytes: the game's own instructions when both are 0, else the 16-bit difference
  clamped to +-255 (the farthest the game itself can see: no contact, no alignment, a direction
  that stays right). The places: bank 24 `EnemyCmd_40` (`$AEE2`), the aligned shots' column and
  side tests (`$BA52`, `$BA5D`, `$BA66`), their start (`$BA81`), the aimed shot's start (`$BB44`)
  and `Projectile_Init` (`$A13D`), with a wall shooter's origin (`$A0DE`) clearing the ninth bit
  an aimed shot dropped by `DirectionTowardsPlayer` (`$80`) would leave; bank 25 `Combat_CheckContact` (`$B141`),
  `Combat_CheckWeaponVsShots` (`$B223`), `Combat_CheckShotsVsPlayer` (`$B278`),
  `Combat_CheckWeaponVsEnemies` (`$B302`), `Combat_CheckWeapon1`/`2` (`$B3AE`, `$B488`). The aim
  of `DirectionTowardsPlayer` uses the room's tile columns and needs nothing. The enemy
  projectiles keep their ninth bit as they move (bank 27 `ProjectilesDrawMain`, its three moves
  `$BB91`, `$BC3F`, `$BC97`: one with a ninth bit, or any while the margins are awake, flies on
  into the margins, within the room, removed past them). The item that strikes every enemy on the
  screen in turn (`ItemRun_11`, `$B6A4`, `$B6E9`) leaves an enemy awake in a margin out.
- **Mike's shots** (`mike_attacks_4_3`, bit 7, off by default): on, a shot is removed at the 4:3 screen's
  edge (bank 26 `$AFBD`-`$AFD3`, 8 and `$F8`) as in the original. Off, in a wide room, it flies on
  into the margins within the room with its ninth bit (`shot_move`; kept on a shot fired, turned
  round and placed by the item: `$AE07`, `$AE92`, `$B6E9`), hits the enemies there through the
  16-bit `Combat_CheckWeapon1/2` and wakes an asleep one it reaches. The shots that fly that far
  are the ones without a lifetime (`ShotTiles` `$80`: the baseball, the asterisk, the bola, the
  shooting stars); a laser or a slingshot shot ends after its lifetime before the screen's edge,
  Mike being in the middle of it.
- **No slowdown** (`no_slowdown`, on): overclock 255. Off, no extra time: the hack's work needs
  none (measured: the frame counter `$23` the same as the original's over 3200 overworld frames,
  2400 dungeon frames and room `$21` at margins 0, 128 and 248).
- **Smooth scrolling** (`smooth_scroll`): `NMI_Logic_Done` (`$818D`, `wide_smooth`) reports the
  next picture's camera, then does the game's four instructions. Overworld: x = Mike's x less
  128, y = `$35` x 240 + `$34` less 128, reported one picture later than x (the game moves its
  y scroll a frame after); dungeons: the x of `NextScroll` (`$17/$18`, a ring of 512) unrolled
  into a 16-bit x.
- **Invincible** (`invincible`): `SBC PendingDamage` at bank 26 `$A163` becomes `SBC #$00`: no
  damage nor poison lowers the hearts. The falls into pits still kill (they are not damage).
- **Level select** (`level_select`): bank 30's byte at `$8001` set to 1, the game's own debug
  start. At power-on, hold Select+Start for the chapter select (then A), Start for the dungeon
  select; a game begun there is not saved (the game's `CopyDestSlot` `$81`). The flag's other
  tests are kept off so normal play is the game's: `MapPlayer_TryStep`'s (bank 29 `$A190`, Start
  walking through walls), `MainLoop_LeaveDungeon2`'s (bank 31 `$E411`: Select held made a dungeon
  left by its entrance finished and saved), and Select alone at power-on, the ending of
  chapter 8, goes to the title (bank 31 `$E140`, `JMP TitleLoop`). A game begun from the title
  and the file select (which sets `CopyDestSlot` to 0) plays and saves as usual.

Not here, for this game:

- **Edge spawns (A5).** No generators: every dungeon enemy comes from the room's placements, the
  wall shooters are fixed; the map's people are the area's list.
- **The reserve and the slotless sleepers (A6).** The 8 map objects are all made when the area
  is entered and the 6 dungeon slots when the room is: nothing waits for a slot, nothing is
  made ahead.

- **The doors of the rooms beside.** A room's doors are not in its layout (it has the closed
  door's picture there, of a wall's class): the room's feature record (bank `$0134`, 19 or 20,
  table at `$C002`) pokes their tile classes `$A8` and `$A9` into the room tile map at the exits
  (`RoomFeatures_Done`, bank 27: the record's byte 0 or 1, for the right half or the left or
  only one, gives the offset of its (address, value) pairs). On entry `RoomScroll_03/04` redraw a
  door whose flag is set (`RoomFlagsTable` `$0740`, bit 0 for `$A8`, bit 1 for `$A9`): tile
  record 8 + (exit & 3) (bank 20, the table of `RoomTileSet` `$0139`) at the exit's VRAM address
  (`ExitTileVram/Attr`, bank 28), the exits of the half (3-6 for a room of one screen or a wide
  room's left half, 0-2 for its right half). The decoder does the same for each room screen
  (`Dungeon::door_tile`): its record in the lists gives its flag slot and feature, the pokes the
  exits' classes, the flags which are open. A closed door is the layout's picture, as the game
  draws it.

Known limits: the top rowthe top row of the margins can stay empty for a
frame at a room change; the vertical room transitions report the camera's x on the ring's other
half for their duration (a 256-pixel step the smooth scrolling takes as a cut, the picture is
not moved).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | people (map) and enemies (wide dungeon rooms) drawn in the margins |
| `invincible` | 1 | off | no damage lowers the hearts (falls still kill) |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera of the next picture reported from the game's RAM |
| `level_select` | 4 | off | the game's chapter and dungeon select at power-on; those games are not saved |
| `margin_freeze` | 5 | off | people and enemies in a margin asleep until the original screen reaches them |
| `margin_freeze_tint` | 6 | off | the asleep people and enemies in grey |
| `mike_attacks_4_3` | 7 | off | Mike's shots removed at the 4:3 screen's edge; off, they fly into the margins |

With a margin of 0, or `margin_enemies` off (every option but the aids), the game is the
original (the ninth bit's hooks take the game's own instructions while every high byte is 0): the RAM is the same as the original ROM's (NES 2.0 MMC6 header, the same debug start)
but for dead stack bytes below the stack pointer (`$01E5`-`$01EC`, `$01F0`-`$01F5`, `$01FC`: the
return addresses an interrupt left there when it landed in the hack's code; the game never reads
them).

## 5. Checks

- Parity (A11), USA: power-on through the chapter select into chapter 1's village and around it
  (3200 frames, RAM compared at 1000, 2000, 2600, 3200), and through the dungeon select into
  dungeon 1 and its wide room `$0E` (1500 frames, at 600, 900, 1200, 1500): options `$10` and
  `$F1` and `$F9` (with smooth scrolling) at margin 0, and `$F0` (`margin_enemies` off) at margin
  128: only the dead stack bytes differ. At margin 128 with the options on, the overworld differs
  as it should (people in the margins wander).
- Parity through the normal start: power-on, the title, the file select and the name entry
  (6000 frames, A every 40 frames, Start every 300), the real ROM with the pack (options 0, and
  the defaults less `no_slowdown`) and without it: only the dead stack bytes differ (`$01DF`,
  `$01E6`-`$01E9`, `$01F8`). With `no_slowdown` the frame counters differ, as they should.
- Parity, Europe: the same two runs against the European ROM with its debug start (NES 2.0, PAL):
  only the dead stack bytes differ (options `$10` and `$F9`, margin 0).
- Lag: overclock 0 for the hack's work matches the original's frame counter (section 3); 4 lines
  or more already removes the original's own lag frames, so 0 is used.
- Smooth scrolling: the reported camera against the playfield's origin on the frames it moves:
  USA overworld x 0 off on 240 frames, y 0 off on 192; USA dungeon x 0 off on 196 frames. Europe:
  overworld x 0 off on 79 frames, y 0 off on 120; dungeon x 0 off on 236 of 237 frames (the one
  left is the vertical transition above).
- The awake margin enemies (`margin_freeze` off, margin 248): rooms `$21` and `$1B`, the enemies
  of the margins get bit 7 and their high byte (`WV_AWK`), also the one that never moves, and run
  the 16-bit compares (counted at `px_minus_ex`). No false contact: an enemy pinned in the left
  margin at the screen x whose low byte equals Mike's (x - 256) takes no heart; the same enemy
  pinned on Mike's screen x does. In these rooms the enemies' scripts move them the same awake
  and asleep: none of them aims at Mike from that far.
- Mike's shots: the baseball (weapon `$0B`, poked into slot 0 with its stats) fired left in room
  `$1B`: removed at x 7 with `mike_attacks_4_3` on, as without the pack; off, it flies on into the
  left margin (high byte `$FF`, to -65) where it reaches an enemy (consumed: that enemy is immune
  to it); with `margin_freeze` on, that enemy is woken (bit 7 set).
- The doors of the rooms beside: room `$49` at margin 128, room `$48` beside it (its right door,
  exit 6, class `$A9`): the margin shows its closed door, and the open doorway once its flag is
  set (`$0744` bit 1). The tile record decoding against the game's own drawing: room `$49`'s door
  (exit 3, record 11) redrawn by the game (request `$85`): the decoder's 29 tiles equal the
  nametable's.
- An awake margin enemy aiming at Mike was not seen: in the rooms at hand the enemies that use the
  aimed shot (`$E0`, room `$31` slot 4) put themselves back at their tile each cycle, so none
  stays in a margin; the others' scripts do not aim.
- Level select: Select alone at power-on goes to the title (the debug ROM starts chapter 8);
  a game from the file select has `CopyDestSlot` 0.
- People: chapter 1's village, people drawn in the margins with their 16-bit x; with
  `margin_freeze` on an object in the margin stays still (object 5 kept its y), off it moves
  (`$88` to `$98`); the status screen keeps them.
- Dungeon enemies: room `$21`, enemies 2 and 5 drawn in the right margin at margin 248, grey
  with `margin_freeze` + `margin_freeze_tint`, not without the tint; the multiplexer's mapping
  replayed (`probes/muxsim.py`) on two frames: every record at its place.
- The margins: chapter 1's and 2's screens (the sea's rows with bit 7 screen ids), dungeon 1's
  rooms beside and the wide rooms' other halves; the room change `$0C` to `$0D` continuous.
- Invincible: 2 half hearts of pending damage written in a dungeon: 6 half hearts stay 6 with
  it, become 4 without it.
- Level select: power-on with Select+Start: the chapter select, chapter 1 starts; with Start: the
  dungeon select, a dungeon starts (`GameMode` 3). The walk-anywhere test replaced is checked by
  its bytes only, not in play.
- Other builds (A12): the USA Virtual Console release differs in 29 bytes of banks 3 and 5 only
  (none the hack hooks or checks); a pack built from it is byte for byte the USA one. The
  European release (PAL) has the same banks 25, 26, 28 and 29; its bank 30 has `$100` more bytes
  before `ReadControllers` (`$88EC`) and an NMI that runs the logic a second time in the same
  NMI when a frame lagged, with the dungeon's `SpriteMux_Run` after that loop: the hooks are at
  `$817B` (`EnemySprites_Draw`), `$81BC` (`SpriteMux_Run`), `$81BF` (`NMI_Logic_Done`), the
  `$80AB` hook replaces `JSR $88EC`, the call of `ProjectilesDrawMain` is at `$8194` and bank 27's `ProjectilesDrawMain` is `$A29` bytes earlier (its moves at `$B168`, `$B216`, `$B26E`, removals at `$B103`, `$B290`) (`build.py`, `-D EUROPE`); banks 24 and 26 are the USA's, bank 25's Combat too; its bank 27 has
  `RoomDrawOpData` 9 bytes later (`$AF3E`, the decoder's European table). The European Virtual
  Console release is the European one with the same 29 bytes changed. Runs: the European
  releases to dungeon 1's wide room with the margins, the rooms beside and the enemies drawn.
  No Japanese release exists (the game was not released in Japan).
- No owner movies for this game.

### A. `src/wide.s`

```asm
; StarTropics (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/startropics.rs): the
; overworld's screens around, the dungeon's rooms beside. The game logic runs in the NMI; the
; main loop only waits for a frame (WaitFrame) or a mode change, and the random number is stirred
; once an NMI (UpdateRandom): code in the NMI moves no random number of its own.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: high bytes kept per sprite page; bit 1: sprites free of the extents
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: mike_attacks_4_3

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 0             ; scanlines of CPU time for the hack's work with the objects' margin:
                                ; measured, the game's logic frames ($23) as the original's over
                                ; 3200 frames from power-on into the village and 2400 in dungeon 1,
                                ; and room 21's margin snakes at 248 (4 lines already take lags off)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without it
.endif

; The hack's RAM.
WV_M            = EXT + $200    ; the margin of this frame
WV_OM           = EXT + $201    ; the objects' margin (0: margin_enemies off or no margin)
WV_MODE         = EXT + $202    ; the game mode of the last frame (+1; 0 at power-on)
WV_LO           = EXT + $203    ; scratch
WV_HI           = EXT + $204
WV_X            = EXT + $205    ; the OAM offset of the object drawn
WV_TINT         = EXT + $206    ; the object drawn is asleep and greyed
WV_DLO          = EXT + $207    ; a distance to Mike
WV_DHI          = EXT + $208
WV_Y            = EXT + $209    ; the y of the sprite placed
WV_PYLO         = EXT + $20A    ; the camera's y of the last frame (smooth scrolling)
WV_PYHI         = EXT + $20B
WV_RLO          = EXT + $20C    ; the dungeon's scroll on the ring last frame, and unrolled
WV_RHI          = EXT + $20D
WV_CXLO         = EXT + $20E
WV_CXHI         = EXT + $20F
WV_SLEEP        = EXT + $280    ; per map object (its offset, 0-$70): 1 asleep in a margin

; The game.
.ifdef EUROPE
READ_CONTROLLERS = $88EC        ; the NMI's pad reading (bank 30, fixed at $8000; the European
                                ; bank 30 has $100 more bytes before it)
.else
READ_CONTROLLERS = $87EC        ; the NMI's pad reading (bank 30, fixed at $8000)
.endif
GAME_MODE       = $00
PLAYER_X        = $32           ; Mike: x in the screen, screen; y in the screen (0-239), screen
PLAYER_XS       = $33
PLAYER_Y        = $34
PLAYER_YS       = $35
NEXT_SCROLL_X   = $17           ; the next frame's playfield scroll and its nametable
NEXT_SCROLL_NT  = $18
OAM_DMA_REQ     = $27
OAM             = $0200         ; the sprite page (OamBuffer)
HIDDEN          = $F1           ; the y the game hides a sprite with

.segment "CODE"
.org $2000

; The NMI's pad reading (NMI_FrameServices, bank 30 $80AB, in place of JSR ReadControllers):
; the settings of the frame (the margin asked for, the host's, whole tiles; the objects' margin;
; the CPU time; the sprites' high bytes kept per page, cleared when the game mode changes), then
; the game's call.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDX      #$00
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDX      WV_M
:   STX      WV_OM
    LDA      #$00                   ; the dungeon's awake margins (margin_freeze off) and
    STA      WV_WAKE                ; Mike's shots past the 4:3 screen (mike_attacks_4_3 off)
    STA      WV_SWIDE
    STA      WV_SHOTH
    CPX      #$00
    BEQ      @modes
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      :+
    INC      WV_WAKE
:   LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @modes
    INC      WV_SWIDE
@modes:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @lines
    LDA      #$FF
    BNE      @clock
@lines:
    LDA      #HACK_LINES_0
    LDX      WV_OM
    BEQ      @clock
    LDA      #HACK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    LDA      #$22                   ; bit 5: high bytes per page; bit 1: sprites up to 248 pixels
    STA      WIDE_LAYOUT            ; out (the margins are the decoder's, not the nametables')
    LDA      GAME_MODE              ; another mode: the page's high bytes from 0
    AND      #$7F
    CLC
    ADC      #$01
    CMP      WV_MODE
    BNE      :+
    LDA      WIDE_PAGE              ; the page declared (a state loaded keeps none)
    CMP      #>OAM
    BEQ      :++
    LDA      GAME_MODE
    AND      #$7F
    CLC
    ADC      #$01
:   STA      WV_MODE
    LDA      #>OAM
    STA      WIDE_PAGE
:   JMP      READ_CONTROLLERS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the NMI's logic done (bank 30 $818D, in place
; of LDA $27 / BEQ / ORA #$80 / STA $27): the camera of the next picture, then the game's four
; instructions. On the map (GameMode 0 and 1) the camera is Mike's position less 128 pixels
; both ways (CameraTopLeft, bank 30 $929C), in world pixels: x = $33:$32 - 128, y = $35 x 240
; + $34 - 128 (screens of 240 lines). The picture's playfield ends at line 224, where the IRQ
; ($DF, IrqFirstLineTable) switches to the bottom line.
wide_smooth:
    LDA      GAME_MODE
    CMP      #$03
    BNE      :+
    JMP      @dungeon
:
    CMP      #$02
    BCC      @map
    JMP      @done
@map:
    LDA      PLAYER_X
    SEC
    SBC      #$80
    STA      REPORT + 1
    LDA      PLAYER_XS
    SBC      #$00
    STA      REPORT + 2
    LDA      PLAYER_YS              ; y = $35 x 256 - $35 x 16 + $34 - 128
    STA      WV_HI
    LDA      #$00
    STA      WV_LO
    LDA      PLAYER_YS
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_DLO
    LDA      PLAYER_YS
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_DHI
    LDA      WV_LO
    SEC
    SBC      WV_DLO
    STA      WV_LO
    LDA      WV_HI
    SBC      WV_DHI
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      PLAYER_Y
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    LDA      WV_PYLO                ; y: the last frame's (the picture's vertical scroll is
    STA      REPORT + 4             ; the one set a frame before its horizontal one)
    LDA      WV_PYHI
    STA      REPORT + 5
    LDA      WV_LO
    SEC
    SBC      #$80
    STA      WV_PYLO
    LDA      WV_HI
    SBC      #$00
    STA      WV_PYHI
    LDA      #$E0
    STA      REPORT + 7
    LDA      #$15                   ; x, y and the playfield's bottom
    STA      REPORT
    JMP      @done
; In a dungeon: the next scroll (NextScrollX $17, its nametable bit $18) on the 512-pixel ring,
; unrolled in hack RAM (a step of the ring taken as the nearest), x only: across a wide room
; and the transitions between rooms side by side (those up and down are not reported).
@dungeon:
    LDA      NEXT_SCROLL_NT
    AND      #$01
    STA      WV_HI
    LDA      NEXT_SCROLL_X          ; the step since the last frame, -256 to 255
    SEC
    SBC      WV_RLO
    STA      WV_DLO
    LDA      WV_HI
    SBC      WV_RHI
    AND      #$01
    STA      WV_DHI
    LDA      NEXT_SCROLL_X
    STA      WV_RLO
    LDA      WV_HI
    STA      WV_RHI
    LDA      WV_DHI                 ; 9 bits, signed: 256 and up is a step back
    BEQ      :+
    LDA      #$FF
:   STA      WV_DHI
    LDA      WV_CXLO
    CLC
    ADC      WV_DLO
    STA      WV_CXLO
    STA      REPORT + 1
    LDA      WV_CXHI
    ADC      WV_DHI
    STA      WV_CXHI
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
@done:
    LDA      OAM_DMA_REQ
    BEQ      :+
    ORA      #$80
    STA      OAM_DMA_REQ
:   RTS

; ---------------------------------------------------------------------------------------------
; The people in the margins (margin_enemies), on the map.
;
; A map object (8 of them, $0300 + 16n: its state, layer, direction... and at +$0C-$0F its world
; position, x and its screen, y and its screen) is always there; MapObjects_UpdateLayers sets its
; bit 6 when it is near Mike (IsNearPlayerX, bank 29 $AB82: at most $80 pixels left of him or $87
; right, and as near on y), and only then is it drawn (MapObjects_Draw, $B03B) and does it wander
; or block (MapObjects_Wander $AC49, FindObjectAt $ADD1: state $C0 and up). Off the screen the
; game holds its people still and unseen. Collisions are tile positions in the world.
;
; The hack takes as near what is within the margins too: $80 + OM left, $87 + OM right
; (16-bit). With margin_freeze off, those people act in the margins as on the screen; with it on
; they are drawn, still (asleep: not wandering, not solid), greyed with margin_freeze_tint, until
; the game's own near test takes them (the original's band). Each sprite gets its 16-bit x. The
; parked Sub-C (SubC_Draw, $A079) is drawn in the margins the same way.

MAP_OBJ_X       = $030C
MAP_OBJ_XS      = $030D
OBJ_STATE       = $0300
SCRIPT_X        = $75           ; the object a script moves: its position (ObjScriptPos2)
SCRIPT_XS       = $76
SCRIPT_Y        = $77
SCRIPT_YS       = $78
IS_NEAR_X       = $AB82         ; IsNearPlayerX: the game's test of the position A:X (Z: near)
IS_NEAR_Y       = $ABCC         ; IsNearPlayerY: the same on y
OAM_OBJ         = $0220         ; the objects' sprites (MapObjects_Draw: OamBuffer + 32 + X)
POS_BX          = $EC           ; MapObjects_Draw: the object's x less the camera's
POS_BXS         = $ED
OBJ_SPRITE_Y    = $EE           ; its sprites' y
DRAW_AFTER_X    = $B0C8         ; MapObjects_Draw past the x stores
SUBC_AFTER_X    = $A0DA         ; SubC_Draw past its x stores
OAM_SUBC        = $020C         ; the Sub-C's two sprites

; MapObjects_NearPlayerX (bank 29 $AB7C, in place of LDX $030C,Y / LDA $030D,Y; reached by a JSR
; from MapObjects_UpdateLayers): Z set when object Y counts as near on x. Within the margins
; (OM) it does; with margin_freeze, one the game would not take is asleep. Otherwise the game's
; own test.
wide_near_obj:
    LDA      #$00
    STA      WV_SLEEP,Y
    LDX      MAP_OBJ_X,Y
    LDA      MAP_OBJ_XS,Y
    JSR      near_wide              ; within the margins?
    BNE      @game
    LDX      MAP_OBJ_X,Y            ; the game's band?
    LDA      MAP_OBJ_XS,Y
    JSR      IS_NEAR_X
    BEQ      @done                  ; near as in the original (Z set)
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @near
    LDA      #$01                   ; margin_freeze: asleep, drawn
    STA      WV_SLEEP,Y
@near:
    LDA      #$00                   ; Z set
@done:
    RTS
@game:
    LDX      MAP_OBJ_X,Y            ; the game's own answer
    LDA      MAP_OBJ_XS,Y
    JMP      IS_NEAR_X

; MapObjects_NearScripted (bank 29 $AB6B, in place of LDX $75 / LDA $76; a JSR from
; MapObjects_UpdateLayers): the object a script walks is near within the margins too (it is
; awake: it moves). Then the game's y test.
wide_near_script:
    LDX      SCRIPT_X
    LDA      SCRIPT_XS
    JSR      near_wide
    BEQ      @y
    LDX      SCRIPT_X
    LDA      SCRIPT_XS
    JSR      IS_NEAR_X
    BNE      @done
@y:
    LDX      SCRIPT_Y
    LDA      SCRIPT_YS
    JMP      IS_NEAR_Y
@done:
    RTS

; SubC_Draw's near test (bank 29 $A08C, in place of JSR IsNearPlayerX): within the margins too.
wide_near_subc:
    STX      WV_LO
    STA      WV_HI
    JSR      near_wide
    BEQ      :+
    LDX      WV_LO
    LDA      WV_HI
    JMP      IS_NEAR_X
:   RTS

; Z set when the position A:X (x screen, x) is within the margins of Mike on x: at most
; $80 + OM pixels left of him and $87 + OM right (16-bit); with no objects' margin, Z clear (the
; game's test decides).
near_wide:
    STX      WV_DLO
    STA      WV_DHI
    LDA      WV_OM
    BNE      :+
    LDA      #$01
    RTS
:   LDA      WV_DLO                 ; d = position - Mike
    SEC
    SBC      PLAYER_X
    STA      WV_DLO
    LDA      WV_DHI
    SBC      PLAYER_XS
    STA      WV_DHI
    BMI      @left
    LDA      WV_OM                  ; right: d <= $87 + OM
    CLC
    ADC      #$87
    PHA
    LDA      #$00
    ADC      #$00
    BCC      @compare               ; (always)
@left:
    LDA      #$00                   ; left: -d <= $80 + OM
    SEC
    SBC      WV_DLO
    STA      WV_DLO
    LDA      #$00
    SBC      WV_DHI
    STA      WV_DHI
    LDA      WV_OM
    CLC
    ADC      #$80
    PHA
    LDA      #$00
    ADC      #$00
@compare:
    STA      WV_DHI + 1             ; the limit's high byte (WV_Y as scratch)
    PLA                             ; limit - d: no borrow when near
    SEC
    SBC      WV_DLO
    LDA      WV_DHI + 1
    SBC      WV_DHI
    BCC      @far
    LDA      #$00
    RTS
@far:
    LDA      #$01
    RTS

; The x of object Y's two sprites (bank 29 $B09F, in place of the game's stores of the left
; sprite's x and y, and the right one's, $B09F-$B0C7): its x less the camera's (POS_BX/POS_BXS)
; on 16 bits; the left sprite 8 pixels before it. Without an objects' margin, the game's own
; stores. With one, a sprite on the screen gets the game's x, one in a margin its x and high
; byte, one past the margins hidden (y $F1) as the game hides one off the screen. X is the OAM
; offset (OamBuffer + 32 + X), kept.
wide_obj_x:
    STX      WV_X
    LDA      WV_OM
    BNE      @wide
    LDA      POS_BX                 ; the game's: the left sprite, hidden when x - 8 < 0
    SEC
    SBC      #$08
    STA      OAM_OBJ + 3,X
    BCS      :+
    LDA      POS_BXS
    BNE      :+
    LDA      #HIDDEN
    BNE      :++
:   LDA      OBJ_SPRITE_Y
:   STA      OAM_OBJ,X
    LDA      POS_BXS                ; the right one, hidden past 255 (its x left as it was)
    BEQ      :+
    LDA      #HIDDEN
    BNE      :++
:   LDA      POS_BX
    STA      OAM_OBJ + 7,X
    LDA      OBJ_SPRITE_Y
:   STA      OAM_OBJ + 4,X
    JMP      DRAW_AFTER_X
@wide:
    LDA      #$00
    STA      WV_TINT
    LDA      WV_SLEEP,Y
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   LDA      OBJ_SPRITE_Y
    STA      WV_Y
    LDA      POS_BX                 ; the left sprite: x - 8
    SEC
    SBC      #$08
    STA      WV_LO
    LDA      POS_BXS
    SBC      #$00
    STA      WV_HI
    TXA
    CLC
    ADC      #<(OAM_OBJ - OAM)
    TAX
    JSR      place_sprite
    LDA      WV_X                   ; the right sprite: x
    CLC
    ADC      #<(OAM_OBJ - OAM + 4)
    TAX
    LDA      POS_BX
    STA      WV_LO
    LDA      POS_BXS
    STA      WV_HI
    JSR      place_sprite
    LDX      WV_X
    JMP      DRAW_AFTER_X

; The sprite at OAM + X, its x WV_HI:WV_LO and y WV_Y: placed with its high byte and tint, or
; hidden. X kept.
place_sprite:
    LDA      WV_LO
    STA      OAM + 3,X
    LDA      WV_HI
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_LO                  ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @hide
    LDA      #$FF
    BNE      @margin
@right:
    LDA      WV_LO                  ; right: x < 256 + OM
    CMP      WV_OM
    BCS      @hide
    LDA      #$01
    BNE      @margin
@screen:
    LDA      #$00
@margin:
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,X
    LDA      WV_Y
    STA      OAM,X
    RTS
@hide:
    LDA      #HIDDEN
    STA      OAM,X
    RTS

; SubC_Draw's x (bank 29 $A0B7, in place of its stores, $A0B7-$A0D9): the same for the parked
; Sub-C's two sprites ($020C, $0210), its x less the camera's in $EC/$ED, its y in $EE. Without
; an objects' margin, the game's own stores (a sprite off the screen keeps the y $F1 SubC_Hide
; gave it).
wide_subc_x:
    LDA      WV_OM
    BNE      @wide
    LDA      POS_BX
    SEC
    SBC      #$08
    STA      OAM_SUBC + 3
    BCS      :+
    LDA      POS_BXS
    SBC      #$00
    BCC      :++
:   LDA      OBJ_SPRITE_Y
    STA      OAM_SUBC
:   LDA      POS_BX
    STA      OAM_SUBC + 7
    LDA      POS_BXS
    BNE      :+
    LDA      OBJ_SPRITE_Y
    STA      OAM_SUBC + 4
:   JMP      SUBC_AFTER_X
@wide:
    LDA      #$00
    STA      WV_TINT
    LDA      OBJ_SPRITE_Y
    STA      WV_Y
    LDA      POS_BX
    SEC
    SBC      #$08
    STA      WV_LO
    LDA      POS_BXS
    SBC      #$00
    STA      WV_HI
    LDX      #<(OAM_SUBC - OAM)
    JSR      place_sprite
    LDA      POS_BX
    STA      WV_LO
    LDA      POS_BXS
    STA      WV_HI
    LDX      #<(OAM_SUBC - OAM + 4)
    JSR      place_sprite
    JMP      SUBC_AFTER_X

; The wander's test (bank 29 $AC49, in place of LDA $0300,Y / CMP #$C0): carry clear when object
; Y may not take a step: the game's (not near), or asleep in a margin. The solid objects' test
; (FindObjectAt, bank 29 $ADD1, the same instructions) is the same.
wide_solid:
wide_wander:
    LDA      WV_SLEEP,Y
    BNE      :+
    LDA      OBJ_STATE,Y
    CMP      #$C0
    RTS
:   CLC
    RTS

; ---------------------------------------------------------------------------------------------
; The enemies in the margins of a wide room (margin_enemies), in the dungeons.
;
; A room two screens wide (DungeonRoomFlag $09) holds its six enemies on both halves, their x on
; 16 bits in the room (EnemyXHi $031E, $C4). Each frame EnemySprites_UpdateFlags (bank 28) takes
; an enemy as on the screen when its x less the scroll (NextScrollX $17) is within [8, $F9)
; ($B88A; [16, $F1) for the wide kinds): then its bit 7 of EnemyStatus ($0324) is set and its
; sprites are drawn at that screen x (EnemyX $BE); otherwise the bit is cleared and its sprites
; hidden ($B8AE, then EnemySprites_Build $B92B). Off the screen the enemy goes on with its script
; but neither chases nor shoots (EnemyCmd_40 $AEF4 and the other aiming commands test bit 7) nor
; touches Mike or is hit (Combat, bank 25 $B12B, $B2F2: bit 7 again): its AI, its shots
; (ProjX $03C8) and the collisions are all 8-bit screen coordinates.
;
; The hack draws such an enemy when it is within the margins: its x less the camera's on 16 bits
; (WV_EXL/WV_EXH), set as EnemyX for the draw alone (EnemySprites_Build $B8DC), its sprites'
; high bytes worked out from their x (the layouts place them around EnemyX) and given to the OAM
; places the multiplexer copies them to (SpriteMux, bank 25, after it). It stays as the game holds
; it off the screen (asleep, in the game's own sense: no chase, no shot, no contact), greyed with
; margin_freeze and margin_freeze_tint, until the game's own band takes it.

DUNGEON_ROOM    = $08
WIDE_ROOM       = $09           ; DungeonRoomFlag: nonzero in a wide room
ROOM_LEFT       = $0151         ; the room's left screen (its record's copy)
NEXT_NT_X       = $18           ; NextScrollNtX: the next frame's nametable
NEXT_X          = $17           ; NextScrollX
ENEMY_X         = $BE           ; the screen x the sprites are drawn at
ENEMY_XS        = $C4           ; the x in the room, low byte (and EnemyXHi)
ENEMY_XH        = $031E
ENEMY_STATUS    = $0324
ENEMY_TYPE      = $032A
ENEMY_FLAGS     = $0354         ; EnemyDrawFlags
ENEMY_OAM       = $03AA         ; EnemyOamOffset: the enemy's first SpriteShadow record (bytes)
SHADOW          = $07A0         ; SpriteShadow: 24 records of 4 bytes, the multiplexer's input
FLAGS_LOOP2     = $B85E         ; UpdateFlags: the decision's tail (A: 1 off the screen, 0 on)
BUILD_DRAW      = $B8ED         ; EnemySprites_Build: the enemy drawn (DrawFlagBits in $EC)
BUILD_CLEAR     = $B922         ; its flags cleared, not drawn
BUILD_NEXT      = $B927         ; the next enemy
BUILD_HIDE      = $B92B         ; its sprites hidden ($F1)
DRAW_BITS       = $EC
LAYOUT_COUNT    = $BF58         ; SpriteLayoutData (bank 28): the kind's record count code
ENEMY_DRAW      = $A017         ; bank 28 EnemySprites_Draw
SPRITE_MUX      = $A002         ; bank 25 SpriteMux_Run
MUX_START       = $7071         ; SpriteMuxStart: twice the multiplexer's start entry this frame
OAM_MUX         = $0230         ; the multiplexer's OAM (Y up from here, X down from $02F3)

WV_EVIS         = EXT + $2A0    ; per enemy: within the margins (its x below)
WV_EXL          = EXT + $2A8    ; per enemy: its x less the camera's, 16-bit
WV_EXH          = EXT + $2B0
WV_EDRAWN       = EXT + $2B8    ; per enemy: its sprites drawn in a margin
WV_SAVEX        = EXT + $2C0    ; per enemy: the game's EnemyX, put back after the draw
WV_SAVED        = EXT + $2C8
WV_EROOM        = EXT + $2D0    ; the room of the records (+1)
WV_ANYHI        = EXT + $2D1    ; a record has a high byte this frame
WV_P            = EXT + $2D2    ; the multiplexer's walk: the chain's place, its stacks
WV_UP           = EXT + $2D3
WV_DOWN         = EXT + $2D4
WV_LEFT         = EXT + $2D5
WV_REC          = EXT + $2D6
WV_SHHI         = EXT + $2E0    ; per SpriteShadow record: its high byte (24)
WV_MUXPOS       = EXT + $300    ; per start entry: the chain's place it starts at (24)
WV_INIT         = EXT + $318    ; $5A once WV_MUXPOS is written
WV_WAKE         = EXT + $340    ; this frame: the margins' enemies awake (margin_freeze off)
WV_SWIDE        = EXT + $341    ; this frame: Mike's shots fly into the margins (attacks not 4:3)
WV_SHOTH        = EXT + $342    ; the ninth bit of ShotOriginX ($EC), for Projectile_Init
WV_ML           = EXT + $343    ; a 16-bit compare: M less T (sub_clamp)
WV_MH           = EXT + $344
WV_TL           = EXT + $345
WV_TH           = EXT + $346
WV_DL           = EXT + $347
WV_SH           = EXT + $348    ; the ninth bit of Mike's shots' x (PlayerShot1/2 +1), 2 bytes
WV_MGL          = EXT + $34A    ; the margins the shots may fly into, left and right (in the room)
WV_MGR          = EXT + $34B
WV_T            = EXT + $34C    ; scratch
WV_T2           = EXT + $34D
WV_AWK          = EXT + $350    ; per enemy: the ninth bit of EnemyX when awake in a margin
WV_AWF          = EXT + $358    ; per enemy: awake by the hack (drawn by the game at EnemyX)
WV_WOKEN        = EXT + $360    ; per enemy: woken by a shot of Mike's in a margin
WV_PXH          = EXT + $368    ; per enemy projectile: the ninth bit of ProjX (8)
WV_SHT          = EXT + $370    ; per SpriteShadow record: its enemy is held (greyed), 24

PLAYER_SX       = $50           ; PlayerSprX: Mike's screen x
ENEMY_Y         = $CA
SHOT_ORIGIN_X   = $EC           ; ShotOriginX (bank 24)
SHOOTER_X       = $04DC         ; ShooterScreenX, per wall shooter (bank 24)
WEAPON_AT_X     = $E8           ; WeaponHitAtX (bank 25)
SCROLL_DIR      = $58           ; RoomScrollDir: the scroll this frame, signed
PROJ_STATE      = $03C0         ; the eight enemy projectiles
PROJ_X          = $03C8
SHOT1           = $70C0         ; Mike's two weapon shots (MMC6 RAM), 16 bytes each
SHOT2           = $70D0
OAM_PROJ        = $78           ; the projectiles' sprites in the page: $78 + 4 n
OAM_SHOTS       = $9C           ; Mike's shots' sprites: $9C, $A0
PROJ_DRAW       = $A011         ; bank 27 ProjectilesDrawMain

; The off-the-screen decision of UpdateFlags (bank 28 $B8AE, in place of LDA #$01 / JMP $B85E):
; within the margins? Then the game's.
wide_enemy_off:
    JSR      enemy_band
    LDA      WV_EVIS,X
    BEQ      @held                  ; past the margins: the game's
    LDA      WV_WAKE                ; awake (margin_freeze off, or woken by a shot of Mike's):
    ORA      WV_WOKEN,X             ; on the screen for the game, its x the screen's low byte,
    BEQ      @held                  ; its high byte the ninth bit of every compare with it
    LDA      WV_EXL,X
    STA      ENEMY_X,X
    LDA      WV_EXH,X
    STA      WV_AWK,X
    LDA      #$01
    STA      WV_AWF,X
    LDA      #$00
    JMP      FLAGS_LOOP2
@held:
    LDA      #$00
    STA      WV_AWK,X
    STA      WV_AWF,X
    STA      WV_WOKEN,X
    LDA      #$01
    JMP      FLAGS_LOOP2

; The on-the-screen decision (bank 28 $B8BD, in place of STA $BE,X / LDA #$00): the game's, not
; in a margin. Z set for the JMP's BNE.
wide_enemy_on:
    STA      ENEMY_X,X
    LDA      #$00
    STA      WV_EVIS,X
    STA      WV_AWK,X
    STA      WV_AWF,X
    STA      WV_WOKEN,X
    RTS

; Enemy X off the screen: within the margins (OM) of a wide room? WV_EVIS,X and its 16-bit x
; less the camera's. The camera, in the room: the next scroll less the left half's nametable
; (RoomDrawScreenMain: a screen's nametable is its number's bit 0 xor bit 3). X kept.
enemy_band:
    JSR      band_of
    BEQ      :+
    LDA      #$01                   ; in a margin or at the screen's edge band
:   STA      WV_EVIS,X
    RTS

; The same, from the hack's own pass each frame (wide_enemies) for an enemy the game holds off
; the screen: an x on the screen (hi 0) is left to the game's decision.
enemy_band_pre:
    JSR      band_of
    CMP      #$02
    BEQ      :+
    STA      WV_EVIS,X
:   RTS

; Enemy X's x less the camera's (WV_EXL/WV_EXH) and A: 0 past the margins (or none: no objects'
; margin, a room of one screen), 1 in a margin, 2 on the screen's 256 pixels.
band_of:
    LDA      WV_OM
    BEQ      @out
    LDA      WIDE_ROOM
    BEQ      @out
    LDA      ROOM_LEFT              ; the left half's nametable bit
    LSR      A
    LSR      A
    LSR      A
    EOR      ROOM_LEFT
    AND      #$01
    STA      WV_HI
    LDA      NEXT_NT_X              ; the camera's half: the next nametable less it
    SEC
    SBC      WV_HI
    AND      #$01
    STA      WV_HI
    LDA      ENEMY_XS,X             ; x - camera
    SEC
    SBC      NEXT_X
    STA      WV_EXL,X
    LDA      ENEMY_XH,X
    SBC      WV_HI
    STA      WV_EXH,X
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_EXL,X               ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @in
@right:
    LDA      WV_EXL,X               ; right: x < 256 + OM
    CMP      WV_OM
    BCS      @out
@in:
    LDA      #$01
    RTS
@screen:
    LDA      #$02
    RTS
@out:
    LDA      #$00
    RTS

; EnemySprites_Build's test of enemy X (bank 28 $B8DC, in place of LDA $0354,X / BEQ / BMI /
; STA $EC / LDA $0324,X / BPL / ASL / BMI): the game's, but for an enemy the game holds off the
; screen within the margins: drawn whole (all its parts) at its margin x; one that left them has
; its sprites hidden.
wide_build:
    LDA      ENEMY_STATUS,X
    BEQ      @game                  ; no enemy
    BMI      @game                  ; on the screen: the game's
    AND      #$40
    BNE      @game                  ; not drawn (the game's bit 6)
    LDA      WV_EVIS,X
    BEQ      @gone
    LDA      ENEMY_X,X              ; drawn at its margin x, the game's x put back after
    STA      WV_SAVEX,X
    LDA      #$01
    STA      WV_SAVED,X
    STA      WV_EDRAWN,X
    LDA      WV_EXL,X
    STA      ENEMY_X,X
    LDA      #$07
    STA      DRAW_BITS
    JMP      BUILD_DRAW
@gone:
    LDA      WV_EDRAWN,X
    BEQ      @game
    LDA      #$00
    STA      WV_EDRAWN,X
    JMP      BUILD_HIDE
@game:
    LDA      ENEMY_FLAGS,X
    BNE      :+
    JMP      BUILD_NEXT
:   BPL      :+
    JMP      BUILD_HIDE
:   STA      DRAW_BITS
    LDA      ENEMY_STATUS,X
    BPL      @clear
    ASL      A
    BMI      @clear
    JMP      BUILD_DRAW
@clear:
    JMP      BUILD_CLEAR

; The dungeon's call of EnemySprites_Draw (bank 30 $8159, in place of JSR $A017): the margins'
; records forgotten in another room or a room of one screen, the game's call, then each record's
; high byte from the x of the enemy it belongs to (WV_SHHI), the game's EnemyX put back.
wide_enemies:
    LDA      DUNGEON_ROOM
    CLC
    ADC      #$01
    CMP      WV_EROOM
    BNE      @forget
    LDA      WIDE_ROOM
    BNE      @draw
@forget:
    STA      WV_EROOM
    LDA      DUNGEON_ROOM
    CLC
    ADC      #$01
    STA      WV_EROOM
    LDX      #$05
    LDA      #$00
:   STA      WV_EVIS,X
    STA      WV_EDRAWN,X
    STA      WV_SAVED,X
    STA      WV_AWK,X
    STA      WV_AWF,X
    STA      WV_WOKEN,X
    DEX
    BPL      :-
    LDX      #$07                   ; the shots' ninth bits
:   STA      WV_PXH,X
    DEX
    BPL      :-
    STA      WV_SH
    STA      WV_SH + 1
@draw:
    LDX      #$05                   ; the margins of the enemies the game holds off the screen
:   LDA      ENEMY_STATUS,X
    BEQ      :+
    BMI      :+
    JSR      enemy_band_pre
    LDA      WV_EVIS,X              ; awake: taken again by UpdateFlags even when neither it nor
    BEQ      :+                     ; the camera moves (it waits for the screen to move)
    LDA      WV_WAKE
    ORA      WV_WOKEN,X
    BEQ      :+
    LDA      ENEMY_FLAGS,X
    ORA      #$01
    STA      ENEMY_FLAGS,X
:   DEX
    BPL      :--
    JSR      ENEMY_DRAW
    LDX      #23
    LDA      #$00
    STA      WV_ANYHI
:   STA      WV_SHHI,X
    STA      WV_SHT,X
    DEX
    BPL      :-
    LDX      #$05
@enemy:
    LDA      WV_SAVED,X             ; drawn this frame: the game's x back
    BEQ      :+
    LDA      #$00
    STA      WV_SAVED,X
    LDA      WV_SAVEX,X
    STA      ENEMY_X,X
:   LDA      WV_EDRAWN,X
    ORA      WV_AWF,X
    BEQ      :+
    JSR      enemy_records
:   DEX
    BPL      @enemy
    RTS

; The high bytes of enemy X's records: from its first (EnemyOamOffset) for as many as its kind's
; layout has (SpriteLayoutData, the counts of EnemySprites_Build $B92B: 4, 8, 12, 20, 24, 18, 6,
; then 2). A record's sprite is at the enemy's x plus a small signed offset: its high byte is
; that of the 16-bit x plus the offset of its x byte from the enemy's. X kept.
enemy_records:
    STX      WV_REC
    LDY      ENEMY_TYPE,X
    LDA      LAYOUT_COUNT,Y         ; bank 28 is at $A000 here
    LDY      #4
    CMP      #$00
    BEQ      @count
    LDY      #8
    CMP      #$01
    BEQ      @count
    LDY      #12
    CMP      #$02
    BEQ      @count
    LDY      #20
    CMP      #$03
    BEQ      @count
    LDY      #24
    CMP      #$04
    BEQ      @count
    LDY      #18
    CMP      #$05
    BEQ      @count
    LDY      #6
    CMP      #$06
    BEQ      @count
    LDY      #2
@count:
    STY      WV_LEFT
    LDA      ENEMY_OAM,X            ; the first record (bytes / 4)
    LSR      A
    LSR      A
    TAY
@record:
    CPY      #24
    BCS      @done
    TYA
    ASL      A
    ASL      A
    TAX
    LDA      SHADOW,X               ; a hidden part keeps 0
    CMP      #$F0
    BCS      @next
    LDA      SHADOW + 3,X           ; offset = its x - the enemy's (signed)
    LDX      WV_REC
    SEC
    SBC      WV_EXL,X
    STA      WV_LO
    LDA      WV_EXL,X               ; x + offset: the carry, then the high byte
    CLC
    ADC      WV_LO
    LDA      WV_EXH,X
    ADC      #$00
    BIT      WV_LO
    BPL      :+
    SEC
    SBC      #$01
:   STA      WV_SHHI,Y
    BEQ      @next
    STA      WV_ANYHI
    LDA      WV_EDRAWN,X            ; held by the game (asleep): greyed with the tint
    STA      WV_SHT,Y
@next:
    INY
    DEC      WV_LEFT
    BNE      @record
@done:
    LDX      WV_REC
    RTS

; The dungeon's call of SpriteMux_Run (bank 30 $8172, in place of JSR $A002): the page's high
; bytes from 0 (only the margins' records have any), the game's multiplexer, then the records'
; high bytes (and the tint) at the OAM places it copied them to. The chain it runs (bank 25
; $A125-$B100): from its start entry (MUX_START / 2, its place WV_MUXPOS), 24 records along one
; of its two rings of places (0-23: records 0 to 23; 24-47: records 23 down to 0); a record whose
; attribute has bit 4 goes up from $0230 (past $0278, on at $02D4), any other down from $02F0
; (below $02D4, on at $0274).
wide_mux:
    LDA      WV_INIT
    CMP      #$5A
    BEQ      :+
    JSR      mux_init
:   LDA      #>OAM
    STA      WIDE_PAGE
    JSR      SPRITE_MUX
    LDA      WV_ANYHI
    BNE      :+
    JMP      apply_hi
:   LDA      MUX_START
    LSR      A
    TAX
    LDA      WV_MUXPOS,X
    STA      WV_P
    LDA      #$00
    STA      WV_UP
    LDA      #$C3
    STA      WV_DOWN
    LDA      #24
    STA      WV_LEFT
@record:
    LDA      WV_P                   ; the record at this place
    CMP      #24
    BCC      :+
    EOR      #$FF                   ; 47 - place
    CLC
    ADC      #48
:   STA      WV_REC
    ASL      A
    ASL      A
    TAX
    LDA      SHADOW + 2,X
    AND      #$10
    BEQ      @down
    LDA      WV_UP                  ; up: at $30 + Y, Y + 4 ($48: $A4)
    TAY
    CLC
    ADC      #$04
    CMP      #$48
    BNE      :+
    LDA      #$A4
:   STA      WV_UP
    JMP      @place
@down:
    LDA      WV_DOWN                ; down: at $30 + X - 3, X - 4 ($A3: $47)
    SEC
    SBC      #$03
    TAY
    LDA      WV_DOWN
    SEC
    SBC      #$04
    CMP      #$A3
    BNE      :+
    LDA      #$47
:   STA      WV_DOWN
@place:
    LDX      WV_REC                 ; Y: the record's OAM offset less $30
    LDA      WV_SHHI,X
    BEQ      @next
    STA      WIDE_SPRHI + OAM_MUX - OAM,Y
    LDA      WV_SHT,X
    BEQ      @next
    LDA      WIDE_OPTIONS
    AND      #(OPT_FREEZE | OPT_TINT)
    CMP      #(OPT_FREEZE | OPT_TINT)
    BNE      @next
    LDA      #$01
    STA      WIDE_SPRHI + OAM_MUX - OAM + 1,Y
@next:
    LDA      WV_P                   ; the next place, round its half: 23 goes on at 0,
    CLC                             ; 47 at 24
    ADC      #$01
    CMP      #24
    BNE      :+
    LDA      #0
:   CMP      #48
    BNE      :+
    LDA      #24
:   STA      WV_P
    DEC      WV_LEFT
    BNE      @record
    JMP      apply_hi

; The chain's place of each start entry (the order of the SpriteMux_From labels in bank 25).
mux_init:
    LDA      #0
    STA      WV_MUXPOS + 0
    LDA      #24
    STA      WV_MUXPOS + 1
    LDA      #12
    STA      WV_MUXPOS + 2
    LDA      #36
    STA      WV_MUXPOS + 3
    LDA      #6
    STA      WV_MUXPOS + 4
    LDA      #42
    STA      WV_MUXPOS + 5
    LDA      #18
    STA      WV_MUXPOS + 6
    LDA      #30
    STA      WV_MUXPOS + 7
    LDA      #2
    STA      WV_MUXPOS + 8
    LDA      #46
    STA      WV_MUXPOS + 9
    LDA      #16
    STA      WV_MUXPOS + 10
    LDA      #32
    STA      WV_MUXPOS + 11
    LDA      #8
    STA      WV_MUXPOS + 12
    LDA      #40
    STA      WV_MUXPOS + 13
    LDA      #22
    STA      WV_MUXPOS + 14
    LDA      #26
    STA      WV_MUXPOS + 15
    LDA      #4
    STA      WV_MUXPOS + 16
    LDA      #44
    STA      WV_MUXPOS + 17
    LDA      #14
    STA      WV_MUXPOS + 18
    LDA      #34
    STA      WV_MUXPOS + 19
    LDA      #10
    STA      WV_MUXPOS + 20
    LDA      #38
    STA      WV_MUXPOS + 21
    LDA      #20
    STA      WV_MUXPOS + 22
    LDA      #28
    STA      WV_MUXPOS + 23
    LDA      #$5A
    STA      WV_INIT
    RTS

; ---------------------------------------------------------------------------------------------
; The ninth bit: the enemies awake in a wide room's margins, their shots and Mike's.
;
; An awake enemy (margin_freeze off, or woken by a shot of Mike's) in a margin is on the screen
; for the game (EnemyStatus bit 7) with EnemyX the low byte of its x less the camera's and
; WV_AWK,X the high byte ($FF left, $01 right). Every 8-bit compare of the game between Mike (his
; x, his weapon, his shots) and an enemy or a projectile is replaced by one with the ninth bits:
; equal to the game's when both are 0, else the 16-bit difference clamped to +-255 (A its low
; byte, carry set when it is not negative), which is what the game itself finds for objects as
; far apart as the screen allows (no contact, no alignment). The enemy projectiles and Mike's
; shots keep their ninth bit as they move.

; (WV_MH:WV_ML) - (WV_TH:WV_TL) clamped to +-255: A its low byte, C set when >= 0, N and Z of A.
sub_clamp:
    SEC
    LDA      WV_ML
    SBC      WV_TL
    STA      WV_DL
    LDA      WV_MH
    SBC      WV_TH
    BEQ      @pos
    CMP      #$FF
    BEQ      @neg
    BMI      @far_neg
    SEC
    LDA      #$FF
    RTS
@neg:
    LDA      WV_DL
    BEQ      @far_neg               ; -256
    CLC
    LDA      WV_DL
    RTS
@far_neg:
    CLC
    LDA      #$01
    RTS
@pos:
    SEC
    LDA      WV_DL
    RTS

; LDA PlayerSprX / SBC EnemyX,X (EnemyCmd_40 bank 24 $AEE2, Combat_CheckContact bank 25 $B141;
; the game's carry in).
px_minus_ex:
    LDA      WV_AWK,X
    BNE      @wide
    LDA      PLAYER_SX
    SBC      ENEMY_X,X
    RTS
@wide:
    STA      WV_TH
    LDA      PLAYER_SX
    JMP      minus_ex

; LDA WeaponHitAtX / SBC EnemyX,X (Combat_CheckWeaponVsEnemies, bank 25 $B302).
hit_minus_ex:
    LDA      WV_AWK,X
    BNE      @wide
    LDA      WEAPON_AT_X
    SBC      ENEMY_X,X
    RTS
@wide:
    STA      WV_TH
    LDA      WEAPON_AT_X
minus_ex:
    STA      WV_ML
    LDA      #$00
    STA      WV_MH
    LDA      ENEMY_X,X
    STA      WV_TL
    JMP      sub_clamp

; LDA PlayerShot1+1 / SBC EnemyX,X (Combat_CheckWeapon1, bank 25 $B3AE) and the same for shot 2
; (Combat_CheckWeapon2, $B488).
shot1_minus_ex:
    LDA      WV_AWK,X
    ORA      WV_SH
    BNE      @wide
    LDA      SHOT1 + 1
    SBC      ENEMY_X,X
    RTS
@wide:
    LDA      SHOT1 + 1
    STA      WV_ML
    LDA      WV_SH
    JMP      shot_minus_ex
shot2_minus_ex:
    LDA      WV_AWK,X
    ORA      WV_SH + 1
    BNE      @wide
    LDA      SHOT2 + 1
    SBC      ENEMY_X,X
    RTS
@wide:
    LDA      SHOT2 + 1
    STA      WV_ML
    LDA      WV_SH + 1
shot_minus_ex:
    STA      WV_MH
    LDA      WV_AWK,X
    STA      WV_TH
    LDA      ENEMY_X,X
    STA      WV_TL
    JMP      sub_clamp

; LDA PlayerSprX / SEC / SBC ProjX,X (Combat_CheckShotsVsPlayer, bank 25 $B278) and LDA
; WeaponHitAtX / SEC / SBC ProjX,X (Combat_CheckWeaponVsShots, $B223).
px_minus_proj:
    LDA      WV_PXH,X
    BNE      @wide
    LDA      PLAYER_SX
    SEC
    SBC      PROJ_X,X
    RTS
@wide:
    STA      WV_TH
    LDA      PLAYER_SX
    JMP      minus_proj
hit_minus_proj:
    LDA      WV_PXH,X
    BNE      @wide
    LDA      WEAPON_AT_X
    SEC
    SBC      PROJ_X,X
    RTS
@wide:
    STA      WV_TH
    LDA      WEAPON_AT_X
minus_proj:
    STA      WV_ML
    LDA      #$00
    STA      WV_MH
    LDA      PROJ_X,X
    STA      WV_TL
    JMP      sub_clamp

; LDA EnemyX,X / EOR PlayerSprX (the aligned shots, bank 24 $BA52: the same 16-pixel column?):
; never for an enemy in a margin.
ex_eor_px:
    LDA      WV_AWK,X
    BNE      @wide
    LDA      ENEMY_X,X
    EOR      PLAYER_SX
    RTS
@wide:
    LDA      #$F0
    RTS

; LDA EnemyX,X / CMP PlayerSprX (bank 24 $BA5D: Mike to the right?).
ex_cmp_px:
    LDA      WV_AWK,X
    BNE      @wide
    LDA      ENEMY_X,X
    CMP      PLAYER_SX
    RTS
@wide:
    BMI      @left
    SEC
    LDA      ENEMY_X,X
    RTS
@left:
    CLC
    LDA      ENEMY_X,X
    RTS

; LDA PlayerSprX / CMP EnemyX,X (bank 24 $BA66: Mike to the left?).
px_cmp_ex:
    LDA      WV_AWK,X
    BNE      @wide
    LDA      PLAYER_SX
    CMP      ENEMY_X,X
    RTS
@wide:
    BMI      @left
    CLC
    LDA      PLAYER_SX
    RTS
@left:
    SEC
    LDA      PLAYER_SX
    RTS

; LDA EnemyX,X / STA ProjX,Y (the aligned shot's start, bank 24 $BA81): the shot's ninth bit.
ex_to_proj:
    LDA      WV_AWK,X
    STA      WV_PXH,Y
    LDA      ENEMY_X,X
    STA      PROJ_X,Y
    RTS

; LDA EnemyX,X / STA ShotOriginX (the aimed shot, bank 24 $BB44).
ex_to_origin:
    LDA      WV_AWK,X
    STA      WV_SHOTH
    LDA      ENEMY_X,X
    STA      SHOT_ORIGIN_X
    RTS

; LDA ShooterScreenX,X / STA ShotOriginX (a wall shooter's shot, bank 24 $A0DE): on the screen.
; An aimed shot dropped by DirectionTowardsPlayer ($80, Mike on the enemy) leaves no ninth bit
; for it.
shooter_origin:
    LDA      #$00
    STA      WV_SHOTH
    LDA      SHOOTER_X,X
    STA      SHOT_ORIGIN_X
    RTS

; LDA ShotOriginX / STA ProjX,Y (Projectile_Init, bank 24 $A13D).
origin_to_proj:
    LDA      WV_SHOTH
    STA      WV_PXH,Y
    LDA      #$00
    STA      WV_SHOTH
    LDA      SHOT_ORIGIN_X
    STA      PROJ_X,Y
    RTS

; LDA EnemyStatus,X / AND #$B0 (the item that strikes each enemy on the screen in turn, bank 26
; $B6A4): an enemy awake in a margin is not one of them (Mike is drawn next to it).
item_status:
    LDA      WV_AWF,X
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      ENEMY_STATUS,X
    AND      #$B0
    RTS

; LDA EnemyX,X / STA PlayerShot2+1 (that item's shot, bank 26 $B6E9): on the screen.
item_shot:
    LDA      ENEMY_X,X
    STA      SHOT2 + 1
    LDA      #$00
    STA      WV_SH + 1
    RTS

; STA PlayerShot1+1,X (a shot fired at Mike's x plus an offset, bank 26 $AE07): on the screen.
fire_x:
    STA      SHOT1 + 1,X
    LDA      #$00
shot_hi_set:
    CPX      #$10
    BCS      :+
    STA      WV_SH
    RTS
:   STA      WV_SH + 1
    RTS
shot_hi_get:
    CPX      #$10
    BCS      :+
    LDA      WV_SH
    RTS
:   LDA      WV_SH + 1
    RTS

; LDA PlayerShot1+1 / STA PlayerShot2+1 (the shot turned round, bank 26 $AE92).
copy_shot:
    LDA      SHOT1 + 1
    STA      SHOT2 + 1
    LDA      WV_SH
    STA      WV_SH + 1
    RTS

; The camera's half of a wide room (A, Z): the next nametable less the left half's.
cam_half:
    LDA      ROOM_LEFT
    LSR      A
    LSR      A
    LSR      A
    EOR      ROOM_LEFT
    AND      #$01
    STA      WV_HI
    LDA      NEXT_NT_X
    SEC
    SBC      WV_HI
    AND      #$01
    STA      WV_HI
    RTS

; The margins a shot may fly into: the objects' margin, within the room (the camera's x in the
; room, 0-256: the room's left edge is the camera's x left of the screen, its right edge 256 less
; it right of it).
room_lr:
    JSR      cam_half
    BNE      @right
    LDA      NEXT_X
    CMP      WV_OM
    BCC      :+
    LDA      WV_OM
:   STA      WV_MGL
    LDA      NEXT_X
    BEQ      @full
    EOR      #$FF
    CLC
    ADC      #$01
    CMP      WV_OM
    BCC      :+
    LDA      WV_OM
:   STA      WV_MGR
    RTS
@full:
    LDA      WV_OM
    STA      WV_MGR
    RTS
@right:
    LDA      WV_OM
    STA      WV_MGL
    LDA      #$00
    STA      WV_MGR
    RTS

; The 16-bit x WV_MH:WV_ML within [8 - WV_MGL, A + WV_MGR)? C set when it is.
in_band:
    STA      WV_T2
    LDA      WV_ML
    CLC
    ADC      WV_MGL
    STA      WV_DL
    LDA      WV_MH
    ADC      #$00
    BMI      @no
    BNE      :+
    LDA      WV_DL
    CMP      #$08
    BCC      @no
:   LDA      WV_ML
    SEC
    SBC      WV_MGR
    STA      WV_DL
    LDA      WV_MH
    SBC      #$00
    BMI      @yes
    BNE      @no
    LDA      WV_DL
    CMP      WV_T2
    BCS      @no
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; Mike's shot X (0 or $10) moved by Y and the scroll (bank 26 $AFBD-$AFD3, in place of the
; move, its store and the removal at 8 and $F8): C set when it stays. With mike_attacks_4_3 off,
; in a wide room, it flies on into the margins (within the room) with its ninth bit, and wakes
; an asleep enemy it reaches there.
shot_move:
    LDA      WV_SWIDE
    BEQ      @game
    LDA      WIDE_ROOM
    BNE      @wide
@game:
    LDA      #$00
    JSR      shot_hi_set
    TYA
    CLC
    ADC      SCROLL_DIR
    CLC
    ADC      SHOT1 + 1,X
    STA      SHOT1 + 1,X
    BMI      @hi
    CMP      #$08                   ; C set: it stays
    RTS
@hi:
    CMP      #$F8
    BCS      @rm
    SEC
    RTS
@rm:
    CLC
    RTS
@wide:
    TYA
    CLC
    ADC      SCROLL_DIR
    STA      WV_T
    JSR      shot_hi_get
    STA      WV_MH
    LDA      WV_T
    BPL      :+
    DEC      WV_MH
:   CLC
    ADC      SHOT1 + 1,X
    STA      WV_ML
    STA      SHOT1 + 1,X
    BCC      :+
    INC      WV_MH
:   LDA      WV_MH
    JSR      shot_hi_set
    JSR      room_lr
    LDA      #$F8
    JSR      in_band
    BCC      @out
    JSR      wake_by_shot
    SEC
@out:
    RTS

; An enemy held asleep in a margin that shot X reaches (within 16 pixels both ways) is woken.
wake_by_shot:
    LDA      WV_WAKE
    BNE      @done
    LDA      WV_MH
    BEQ      @done                  ; on the screen: the game's
    LDA      SHOT1 + 2,X
    STA      WV_T2
    LDY      #$05
@enemy:
    LDA      ENEMY_STATUS,Y
    BEQ      @next
    BMI      @next
    LDA      WV_EVIS,Y
    BEQ      @next
    LDA      WV_ML
    SEC
    SBC      WV_EXL,Y
    STA      WV_DL
    LDA      WV_MH
    SBC      WV_EXH,Y
    BEQ      @right
    CMP      #$FF
    BNE      @next
    LDA      WV_DL
    CMP      #$F1
    BCC      @next
    BCS      @near
@right:
    LDA      WV_DL
    CMP      #$10
    BCS      @next
@near:
    LDA      WV_T2
    SEC
    SBC      ENEMY_Y,Y
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   CMP      #$10
    BCS      @next
    LDA      #$01
    STA      WV_WOKEN,Y
    LDA      ENEMY_FLAGS,Y          ; taken again by UpdateFlags
    ORA      #$01
    STA      ENEMY_FLAGS,Y
@next:
    DEY
    BPL      @enemy
@done:
    RTS

; Enemy projectile X moved by A (and the carry) (bank 27 ProjectilesDrawMain $BB91, $BC3F,
; $BC97, in place of the move, the removal at 8 and $F9, the store and the sprite's x): C set
; when it stays. One with a ninth bit, or any while the margins are awake, flies on into the
; margins (within the room).
proj_move:
    STA      WV_T
    LDA      WIDE_ROOM
    BEQ      @game
    LDA      WV_OM
    BEQ      @game
    LDA      WV_WAKE
    ORA      WV_PXH,X
    BNE      @wide
@game:
    LDA      WV_T
    ADC      PROJ_X,X
    BMI      @hi
    CMP      #$08
    BCS      @keep
    RTS                             ; C clear: removed
@hi:
    CMP      #$F9
    BCS      @rm
@keep:
    STA      PROJ_X,X
    SEC
    SBC      #$04
    STA      OAM + OAM_PROJ + 3,Y
    SEC
    RTS
@rm:
    CLC
    RTS
@wide:
    LDA      WV_PXH,X
    STA      WV_MH
    LDA      WV_T
    BPL      :+
    DEC      WV_MH
:   ADC      PROJ_X,X
    STA      WV_ML
    BCC      :+
    INC      WV_MH
:   JSR      room_lr
    LDA      #$F9
    JSR      in_band
    BCC      @out
    LDA      WV_ML
    STA      PROJ_X,X
    LDA      WV_MH
    STA      WV_PXH,X
    LDA      WV_ML
    SEC
    SBC      #$04
    STA      OAM + OAM_PROJ + 3,Y
    SEC
@out:
    RTS

; The dungeon's call of ProjectilesDrawMain (bank 30 $817A, in place of JSR $A011): the game's,
; then the shots' high bytes.
wide_projdraw:
    JSR      PROJ_DRAW
; The high bytes of the projectiles' sprites (x less 4) and of Mike's shots' (x plus their offset
; less 4, PlayerWeapon_Move), for those with a ninth bit.
apply_hi:
    LDX      #$07
@proj:
    LDA      PROJ_STATE,X
    BEQ      @next
    LDA      WV_PXH,X
    BEQ      @next
    LDY      PROJ_X,X
    CPY      #$04
    BCS      :+
    SEC
    SBC      #$01
:   STA      WV_T
    TXA
    ASL      A
    ASL      A
    TAY
    LDA      WV_T
    STA      WIDE_SPRHI + OAM_PROJ,Y
@next:
    DEX
    BPL      @proj
    LDX      #$00
    JSR      shot_sprite
    LDX      #$10
shot_sprite:
    LDA      SHOT1,X
    BEQ      @done
    JSR      shot_hi_get
    BEQ      @done
    STA      WV_MH
    LDA      SHOT1 + 11,X
    ASL      A
    BCC      :+
    LDA      #$00
:   CLC
    ADC      SHOT1 + 1,X
    STA      WV_ML
    LDA      WV_MH
    ADC      #$00
    STA      WV_MH
    LDA      WV_ML
    SEC
    SBC      #$04
    LDA      WV_MH
    SBC      #$00
    STA      WV_T
    TXA
    LSR      A
    LSR      A
    TAY
    LDA      WV_T
    STA      WIDE_SPRHI + OAM_SHOTS,Y
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the StarTropics (USA) widescreen hack pack.

Usage: python -I tools/build.py <StarTropics (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC6 (mapper 4: 256 KiB of PRG in 8 KiB
banks, PRG mode 1: the file's bank 30 fixed at $8000, 31 at $E000, the map banks switched in at
$C000), 256 KiB of CHR-ROM. A hook's place is written here as (8 KiB bank of the file, CPU
address); the pack counts in 16 KiB banks, of which only the low 14 bits of the address are the
offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's
bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's code the
hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for
$2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space (the
MMC6's RAM is not used) and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/startropics.rs), from the overworld's map screens. Names and addresses are the
disassembly's (startropicswide/disasm/jogalleciez).
"""

NAME = 'StarTropics (USA) widescreen'
SOURCE_CRC = 0x889129CB         # StarTropics (USA), data without the header
# The builds: (name, region, places moved from the USA's, assembler defines). The USA Virtual
# Console release differs in 29 bytes of banks 3 and 5 only: the USA pack applies to it as it is.
# The European release (PAL) has the same banks 25, 26, 28 and 29 where the hack hooks; its bank
# 30 has $100 more bytes before ReadControllers and an NMI that runs the logic twice when it
# lags a frame (the logic's loops before NMI_Logic_Done), with the dungeon's call of
# SpriteMux_Run after the loop.
BUILDS = {
    0x889129CB: (NAME, 'ntsc', {}, ()),
    0xE7B34C02: (NAME, 'ntsc', {}, ()),
    0x998422FC: ('StarTropics (Europe) widescreen', 'pal',
                 {(30, 0x8159): (30, 0x817B), (30, 0x8172): (30, 0x81BC),
                  (30, 0x818D): (30, 0x81BF), (30, 0x87EC): (30, 0x88EC),
                  # the bytes replaced at a place that did not move: JSR ReadControllers
                  ('bytes', (30, 0x80AB)): '20 ec 88',
                  # bank 27's ProjectilesDrawMain is $A29 bytes earlier; the call of it
                  (27, 0xBB91): (27, 0xB168), (27, 0xBC3F): (27, 0xB216),
                  ('bytes', (27, 0xBC3F)): '7d c8 03 30 07 c9 08 b0 0a 4c 03 b1 c9 f9 90 03 4c 03 '
                                           'b1 9d c8 03 38 e9 04 99 7b 02',
                  (27, 0xBC97): (27, 0xB26E), (27, 0xBB2C): (27, 0xB103),
                  (27, 0xBCB9): (27, 0xB290), (30, 0x817A): (30, 0x8194)}, ('EUROPE',)),
}
# The European Virtual Console release: the European one with the USA Virtual Console's 29 bytes.
BUILDS[0xF6A64735] = BUILDS[0x998422FC]
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # bank8k's default for a bare $E000 address (bank 31)
NMI_BANK = 30                   # NMI, controllers (fixed at $8000)
HUD_BANK = 26                   # the HUD, its hearts (at $A000)

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (8 KiB bank of
# the file, CPU address). NMI_FrameServices' pad reading (JSR ReadControllers): the frame's
# settings.
MAP_BANK29 = 29                 # the map's code (at $A000): Mike, the Sub-C, the map objects
ENEMY_BANK28 = 28               # the dungeon enemies' sprites (at $A000)
MUX_BANK25 = 25                 # the dungeon's sprite multiplexer and Combat (at $A000)
AI_BANK24 = 24                  # the enemy engine (at $A000)
PROJ_BANK27 = 27                # the rooms, the enemy projectiles (at $A000)


def cpu(place):
    """The CPU address of a place of the USA build in the build being made."""
    return BUILD[2].get(place, place)[1]


HOOKS = [
    ((NMI_BANK, 0x80AB), '20 ec 87', lambda s: jsr(s['wide_nmi'])),
    # The people in the margins (margin_enemies, margin_freeze, margin_freeze_tint).
    ((MAP_BANK29, 0xAB7C), 'be 0c 03 b9 0d 03', lambda s: jmp(s['wide_near_obj'])),
    ((MAP_BANK29, 0xAB6B), 'a6 75 a5 76', lambda s: jmp(s['wide_near_script'])),
    ((MAP_BANK29, 0xA08C), '20 82 ab', lambda s: jsr(s['wide_near_subc'])),
    ((MAP_BANK29, 0xB09F), 'a5 ec 38 e9 08 9d 23 02 b0 08 a5 ed d0 04 a9 f1 d0 02 a5 ee 9d 20 02 '
                           'a5 ed f0 04 a9 f1 d0 07 a5 ec 9d 27 02 a5 ee 9d 24 02',
     lambda s: jmp(s['wide_obj_x'])),
    ((MAP_BANK29, 0xA0B7), 'a5 ec 38 e9 08 8d 0f 02 b0 06 a5 ed e9 00 90 05 a5 ee 8d 0c 02 a5 ec '
                           '8d 13 02 a5 ed d0 05 a5 ee 8d 10 02',
     lambda s: jmp(s['wide_subc_x'])),
    ((MAP_BANK29, 0xAC49), 'b9 00 03 c9 c0', lambda s: jsr(s['wide_wander'])),
    ((MAP_BANK29, 0xADD1), 'b9 00 03 c9 c0', lambda s: jsr(s['wide_solid'])),
    # The enemies in the margins of a wide room (margin_enemies, margin_freeze_tint): the
    # visibility of EnemySprites_UpdateFlags, EnemySprites_Build's test, the dungeon's calls of
    # EnemySprites_Draw and SpriteMux_Run.
    ((ENEMY_BANK28, 0xB8AE), 'a9 01 4c 5e b8', lambda s: jmp(s['wide_enemy_off'])),
    ((ENEMY_BANK28, 0xB8BD), '95 be a9 00', lambda s: jsr(s['wide_enemy_on'])),
    ((ENEMY_BANK28, 0xB8DC), 'bd 54 03 f0 46 30 48 85 ec bd 24 03 10 38 0a 30 35',
     lambda s: jmp(s['wide_build'])),
    ((NMI_BANK, 0x8159), '20 17 a0', lambda s: jsr(s['wide_enemies'])),
    ((NMI_BANK, 0x8172), '20 02 a0', lambda s: jsr(s['wide_mux'])),
    # The ninth bit (margin_freeze off: the margins' enemies awake; mike_attacks_4_3 off: Mike's
    # shots into the margins): every 8-bit compare between Mike (his x, weapon, shots) and an
    # enemy or a projectile, the projectiles' and the shots' moves and removal, their sprites.
    # Bank 24 (the enemy engine, at $A000): EnemyCmd_40's distance, the aligned shots' tests
    # ($D8-$DE), their start, the aimed shot's start ($E0), Projectile_Init.
    ((AI_BANK24, 0xAEE2), 'a5 50 f5 be', lambda s: jsr(s['px_minus_ex'])),
    ((AI_BANK24, 0xBA52), 'b5 be 45 50', lambda s: jsr(s['ex_eor_px'])),
    ((AI_BANK24, 0xBA5D), 'b5 be c5 50', lambda s: jsr(s['ex_cmp_px'])),
    ((AI_BANK24, 0xBA66), 'a5 50 d5 be', lambda s: jsr(s['px_cmp_ex'])),
    ((AI_BANK24, 0xBA81), 'b5 be 99 c8 03', lambda s: jsr(s['ex_to_proj'])),
    ((AI_BANK24, 0xBB44), 'b5 be 85 ec', lambda s: jsr(s['ex_to_origin'])),
    ((AI_BANK24, 0xA13D), 'a5 ec 99 c8 03', lambda s: jsr(s['origin_to_proj'])),
    # A wall shooter's shot origin (Enemy_UpdateShooters): no stale ninth bit from an aimed shot
    # DirectionTowardsPlayer dropped.
    ((AI_BANK24, 0xA0DE), 'bd dc 04 85 ec', lambda s: jsr(s['shooter_origin'])),
    # Bank 25 (Combat, at $A000): contact, weapon vs shots, shots vs Mike, weapon vs enemies,
    # shot 1 and shot 2 vs enemies.
    ((MUX_BANK25, 0xB141), 'a5 50 f5 be', lambda s: jsr(s['px_minus_ex'])),
    ((MUX_BANK25, 0xB223), 'a5 e8 38 fd c8 03', lambda s: jsr(s['hit_minus_proj'])),
    ((MUX_BANK25, 0xB278), 'a5 50 38 fd c8 03', lambda s: jsr(s['px_minus_proj'])),
    ((MUX_BANK25, 0xB302), 'a5 e8 f5 be', lambda s: jsr(s['hit_minus_ex'])),
    ((MUX_BANK25, 0xB3AE), 'ad c1 70 f5 be', lambda s: jsr(s['shot1_minus_ex'])),
    ((MUX_BANK25, 0xB488), 'ad d1 70 f5 be', lambda s: jsr(s['shot2_minus_ex'])),
    # Bank 26 (Mike's weapon, at $A000): a shot fired, the shot turned round, its move and removal
    # (PlayerWeapon_Update $AFBD-$AFD3: on at $AFD4, removed at $AF5D), the item striking each
    # enemy on the screen and its shot.
    ((HUD_BANK, 0xAE07), '9d c1 70', lambda s: jsr(s['fire_x'])),
    ((HUD_BANK, 0xAE92), 'ad c1 70 8d d1 70', lambda s: jsr(s['copy_shot'])),
    ((HUD_BANK, 0xAFBD), '98 18 65 58 18 7d c1 70 9d c1 70 30 06 c9 08 b0 06 90 8d c9 f8 b0 89',
     lambda s: jsr(s['shot_move']) + bytes([0xB0, 0x03]) + jmp(0xAF5D)),
    ((HUD_BANK, 0xB6A4), 'bd 24 03 29 b0', lambda s: jsr(s['item_status'])),
    ((HUD_BANK, 0xB6E9), 'b5 be 8d d1 70', lambda s: jsr(s['item_shot'])),
    # Bank 27 (ProjectilesDrawMain, at $A000): the three moves of an enemy projectile with their
    # removal (at $BB2C, the frozen loop's at $BCB9), store and sprite x.
    ((PROJ_BANK27, 0xBB91), '7d c8 03 30 06 c9 08 b0 08 90 90 c9 f9 90 02 b0 8a 9d c8 03 38 e9 04 '
                            '99 7b 02',
     lambda s: jsr(s['proj_move']) + bytes([0xB0, 0x03]) + jmp(cpu((PROJ_BANK27, 0xBB2C)))),
    ((PROJ_BANK27, 0xBC3F), '7d c8 03 30 07 c9 08 b0 0a 4c 2c bb c9 f9 90 03 4c 2c bb 9d c8 03 38 '
                            'e9 04 99 7b 02',
     lambda s: jsr(s['proj_move']) + bytes([0xB0, 0x03]) + jmp(cpu((PROJ_BANK27, 0xBB2C)))),
    ((PROJ_BANK27, 0xBC97), '7d c8 03 30 06 c9 08 b0 08 90 17 c9 f9 90 02 b0 11 9d c8 03 38 e9 04 '
                            '99 7b 02',
     lambda s: jsr(s['proj_move']) + bytes([0xB0, 0x03]) + jmp(cpu((PROJ_BANK27, 0xBCB9)))),
    # The dungeon's call of ProjectilesDrawMain (bank 30): the sprites' high bytes after it.
    ((NMI_BANK, 0x817A), '20 11 a0', lambda s: jsr(s['wide_projdraw'])),
]
# The game's code the hack relies on: (place, length): the NMI's frame services around the hook,
# the controllers' routine, Hud_Playing's damage after its hook.
CHECKS = [((NMI_BANK, 0x80A4), 0x07), ((NMI_BANK, 0x80AE), 0x09), ((NMI_BANK, 0x87EC), 0x04),
          ((HUD_BANK, 0xA166), 0x04),
          # The map objects: IsNearPlayerX/Y, MapObjects_Draw and SubC_Draw past their x stores.
          ((MAP_BANK29, 0xAB82), 0x06), ((MAP_BANK29, 0xABCC), 0x04), ((MAP_BANK29, 0xB0C8), 0x03),
          ((MAP_BANK29, 0xA0DA), 0x03),
          # The dungeon's enemies: UpdateFlags' tail, EnemySprites_Build's places jumped to,
          # SpriteLayoutData, the jump table entries called, the multiplexer's start, its start
          # table, its first chain entry and the jump that ends the chain.
          ((ENEMY_BANK28, 0xB85E), 0x04), ((ENEMY_BANK28, 0xB8ED), 0x02),
          ((ENEMY_BANK28, 0xB922), 0x09), ((ENEMY_BANK28, 0xB92B), 0x06),
          ((ENEMY_BANK28, 0xBF58), 0x48), ((ENEMY_BANK28, 0xA017), 0x03),
          ((MUX_BANK25, 0xA002), 0x03), ((MUX_BANK25, 0xA020), 0x39), ((MUX_BANK25, 0xA0F5), 0x30),
          ((MUX_BANK25, 0xA125), 0x08), ((MUX_BANK25, 0xB100), 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Smooth scrolling: the NMI's logic done (NMI_Logic_Done, LDA $27 / BEQ / ORA #$80 / STA $27):
    # the camera of the next picture reported, then the game's four instructions.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((NMI_BANK, 0x818D), 'a5 27 f0 04 09 80 85 27', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: Hud_Playing takes the pending damage from the hearts (SBC PendingDamage):
    # SBC #$00, so no damage (nor poison) lowers them.
    ('invincible', 'Invincible', 'Invincible', [
        ((HUD_BANK, 0xA163), 'ed 6a 01', 'e9 00 ea'),
    ]),
    # Level select: the debug start the game keeps (bank 30's byte at $8001, 0 in the cartridge):
    # 1, and at power-on Select+Start opens the chapter select, Start the dungeon select.
    # MapPlayer_TryStep's own test of the flag (Start forcing any step walkable, a debug cheat)
    # reads 0, so the map is walked as in the game. MainLoop_LeaveDungeon2's test of it (bank 31
    # $E411: with Select held, a dungeon left by its entrance would count as finished and be saved)
    # reads 0 too. Select alone at power-on (the debug start of chapter 8's ending, bank 31 $E140)
    # goes to the title instead. A game begun from the selects is not saved (the game's
    # CopyDestSlot $81); a game begun from the title and the file select plays and saves as usual.
    ('level_select', 'Level select (at power-on: Select+Start chapters, Start dungeons; those games are not saved)',
     'Choix du niveau (à l’allumage : Select+Start chapitres, Start donjons ; ces parties ne sont pas sauvegardées)', [
        ((NMI_BANK, 0x8001), '00', '01'),
        ((MAP_BANK29, 0xA190), 'ad 01 80', 'a9 00 ea'),
        (0xE411, 'ae 01 80', 'a2 00 ea'),
        (0xE140, 'a9 08 85', '4c 55 e1'),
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
    name, region, moved, defines = BUILD
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + list(defines)
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        original = bytes.fromhex(moved.get(('bytes', place), original.hex()))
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
    # mode (the hack keeps nothing of the game's state of its own).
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
