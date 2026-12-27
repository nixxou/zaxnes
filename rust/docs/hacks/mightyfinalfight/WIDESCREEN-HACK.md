# Mighty Final Fight: the widescreen hack

This document describes completely the modification of *Mighty Final Fight* that Zaxnes ships as
built-in hack packs, one for each of its three builds (section 6). The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the disassembly in `mightyfinalfightwide/disasm/ghostdogtm` (ghostdogtm's
disassembly of the USA build, rebuilt byte for byte from its sources; `bank_NN.asm` is the file's
8 KiB bank NN), checked against the ROM's bytes and the probes' traces where this document gives
an address.

Every option of the list is here, in the three builds; none is waived (section 3 gives the
limits that stay). Sections 2 to 5 give the USA build's addresses; section 6 the other builds'.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Mighty Final Fight (USA)*, MMC3 (mapper 4), 128 KiB PRG in 8 KiB banks, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `3F78037C` (file `15EB0BEE`) |
| Pack | `mff-widescreen.zxpk` (format 2, NTSC, mapper 4) |
| Other builds | *(Europe)* `7653103A` (PAL), *(Japan)* `2B160BF0` (NTSC): section 6 |
| Changes | new code in the zone fantome (`$2000`, 2 KiB; the extension's registers and RAM at `$3000`-`$3FFF`), in the core only the reset vector and the byte checks; every per-frame hook is its option's component (`margin_enemies`: thirteen hooks, the aids' own); nothing in the game's free space |

## 2. The game

- **MMC3.** PRG mode 0: the file's banks 14 and 15 fixed at `$C000`/`$E000`; the game keeps the
  banks it wants at `$8000`/`$A000` in `$F4`/`$F5` and maps them with `$FF4D`. Horizontal
  mirroring used as one ring of a single screen: the playfield is nametable rows 4-23, the status
  bars rows 0-3 and 24-29, held still by IRQ splits (`$7D` the playfield's scroll for the split).
- **The frame.** The NMI (`$C000`) copies the buffers, the sprites and the scroll; when the game's
  frame is not done (`$EE`, `$9A`) it skips its copies (`$C019`, the lag path at `$C09D`). The
  game's work runs in the tasks of a scheduler (`$FEBD`-`$FED0`, its idle scan jumps back at
  `$FED0`: the catalogue's idle loop). The play loop (`$C8ED`-`$C9B3`): the player's action
  (`$C93B`, `JSR $C9B6`), the camera's move (`UpdateHorizScroll`, then `$C94E`), the spawn
  window, the stage's events, the enemies (`UpdateEnemies`, bank 12), the sprite build (`$C99D`:
  `$C31D` hides the page, `$E9BC` draws the objects), the random numbers (`$C9A7`), the wait.
- **The camera.** `$F9:$FC` (page, pixel), world pixels. A section ends at the page in `$2C`; the
  scroll is held (`$50`) while a gang fights, released when the stage's count of boss-like
  objects (`$96FC`) allows it.
- **The stage's map** (the decoder's, section 3): the stage's bank (`stageBankTable` `$C1F8`
  indexed by `$22`) at `$A000`; the section's screen list at `$AE60 + $30 x section`; each
  screen 8 x 8 metatiles of 32 pixels at `$AF00 + 64 x id`; their 16-pixel blocks at `$B700`,
  the tiles at `$BB00`-`$BE00`, the palettes at `$BF00`.
- **The objects.** 16 slots (0 the player, enemies in 3-13 by `FindFreeEnemySlot` `$F71A`): x
  `$0360`/`$0380` (16 bits), y `$03C0`/`$03E0`, kind `$0320`, active `$0300`, flags `$0560`
  (bit 7: on the screen; every hit test needs it on both sides). `DrawObject` (`$E9FE`) draws an
  object on the camera's page; one on another page within 104 pixels past the screen (`$EA24`,
  `$EA2C`) is animated, not drawn, its bit 7 cleared (`$EA4D`); one past the band goes to
  `DrawObjectOffscreen` (`$EA30` / `$EC33`), which pushes it back 16 pixels a frame or removes
  the kinds of its table `$ECC3`.
- **The enemies' list** (bank 8): the stage's entries sorted by x (`$72`-`$7A` point at their x,
  page, y, y page and type), `$9E` the next one; the spawn window makes an entry when the camera
  reaches its page (`CompareSpawnPos`), `SpawnEnemy` (`$80E4`) in a free slot, unless one already
  holds it (`objSpawnIndex` `$0480`). The type's flags, kind and animation at `$8442 + 4 x type`.
- **The generator** (bank 8, `UpdateSpawnTimer` `$9000`): while the scroll is held, at most two
  foes (`CountActiveFoes` `$96C3`) are sent in 16 pixels past an edge of the screen (x 272 or -16,
  tables `$964B`/`$966B`, the page written at `$90C4`).
- **The AI's distance.** `DistanceXToPlayer` (`$F374`) and `CalcDirToPlayer` (`$F38B`, its part
  across at `$F3A0`) take the 8-bit magnitude of the 16-bit difference: from 256 pixels on it
  wraps (an enemy 300 pixels away reads 44).
- **The player.** Health `$3A` (a hit takes `$FD16[objAtkDamage]` at `$F922`, the special move 6
  at bank 0 `$8776` and `$8852`), lives `$3E`, the action `$30` (`$0E`: the section's exit, the
  game's own way out of a section, `$92DC`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/mightyfinalfight.rs`): each margin tile read from the
  section's screens in the stage's map, as the game's column drawer (`$E521`-`$E5FD`) draws them
  256 pixels ahead of the camera; the nametables' ring resolved by the camera. Only the
  playfield's rows 4-23; a row is kept only when 20 of its 32 visible columns are the map's tile
  in the map's palette (the title, the menus, the maps between stages and the status bars keep
  empty margins), nothing left of the section's start nor past its last page. The masked left
  column is decoded too. The map is ROM: the decoder keeps no state.
- **The core** holds nothing that runs each frame: the reset vector (`$FFFC`, `wide_boot`) asks
  for the margin, 248, and goes on to the game's second instruction 14 cycles later, two polls of
  its wait for the vblank (`$FE1B`, 7 cycles): its boot ends on its own cycle. With every option
  off the game runs its own code alone.
- **The component `margin_enemies`** holds every hook of the play frame. At the sprite build
  (`$C99D`, `wide_draw`) the margin is asked for again and the objects' margin OM worked out
  (the host's margin, at most 128, a multiple of 8: the game's band, 104 + OM, must stay below 256
  for its 8-bit test); the game's own build runs, then the margins' objects. With OM 0 every hook
  is the game's own test.
  - `DrawObject`: its head (`$E9FE`), its band (`$EA24`, `wide_band`: 104 + OM; an object within
    OM + 32 pixels past the screen is drawn), its off-screen flag (`$EA4D`), its draw test
    (`$EACC`) and each sprite's x (`$EB6C`, `wide_spr`: a 16-bit x; a sprite on the screen goes to
    the game's page as without the hack, one in a margin to the hack's buffer, 48 at most).
    The buffer follows the game's sprites in the page (`wide_flush`, from `$97`), its order turned
    each frame, the x high bytes and the grey flags at `$3100 + 4n` (layout bit 5).
  - The AI's distance (`$F374` `JMP wide_dist`, `$F3A0` `wide_dir`): the game's for distances
    within 255 pixels; with OM, a distance past them reads 255 instead of its wrapped low byte, so
    that an enemy in the far margin walks to the player instead of acting as if beside him.
  - `wide_band` with an object two pages or more from the camera: the game's own test of the
    low byte (animated, not drawn, or sent back), as in the original. `wide_spr` for an object in
    screen coordinates (`$0560` bit 4 clear): the game's own test, a sprite past x 255 left out.
  - The NMI's tick (`$C0E1`, `wide_tick`): the overclock (below); after three NMIs without the
    play loop's sprite build (the pause, `$98`; the game over, `$62`; the `$B7` path; titles,
    maps, the ending: each skips the build to `$C9A7` and the NMI keeps copying the last page)
    the margins' sprites the hack wrote in the page are hidden (`hide_flushed`: y `$F8` for each
    entry still holding the tile and x it wrote), then the page's high bytes cleared and OM
    given up: no margin sprite is ever drawn at its low x inside the 4:3 picture.
- **The list read ahead** (`wide_list`, after the game's build). The entries from `$9E` on whose
  x lies within the wide view (one page ahead, x low under OM) get a record (6 at most: entry,
  place, type's flags, kind and animation). The game still makes each of them at its own column
  as it does without the hack.
  - `SpawnEnemy`'s head (`$80E4`, `wide_spawn`): an entry already beaten in a margin is not made
    again at its column. Beaten means the game's defeat: its life below 0 (`$0490` bit 7), or
    `ResetEnemyActive`'s spawn index `$FF` in a frame where the game's defeat count `$54` rose
    (`list_slots`). An entry made ahead that leaves its slot any other way (a stage script
    clearing the objects, bank 5 `$AAC8`; DrawObject's removal; its slot taken) is only no longer
    made ahead: its record stays a picture (state 3, never made ahead again) and the game makes it
    at its column.
  - Nothing is made ahead in a slot in stage 4's second section (DrawObject sends every object
    off the camera's page back or removes it there, `$EA3F`), nor while a stage bank's object
    (kind `$60`-`$9F`: bosses and scripted objects) is active, nor for an entry of such a kind
    (its own script makes and clears the slots).
  - The foe counts (`$96C9` of the generator's count, `$9702` of the lock's, `wide_count`): an
    enemy made ahead is not one of the game's foes until the game's own list reaches it, or, awake,
    until it stands on the camera's page (the 4:3 screen), so the generator and the scroll's lock
    count what they count without the hack.
- **Asleep in the margins** (`margin_freeze`, tint `margin_freeze_tint`). A list entry seen in
  the right margin does nothing until the game's own list reaches it: `UpdateEnemies`' slot test
  (bank 12 `$800B`, `wide_awake`) skips it, and when `$9E` passes its entry it wakes as the game
  makes it (its animation from the start, facing the player) and runs that same frame. Greyed
  with the tint (the page's flag bit 0, from `WV_MD` bit 2).
- **Asleep enemies take no slot** (`margin_freeze_slotless`, on): an asleep entry is a picture
  only: the game's own `DrawObject` draws its record in a free slot lent for the draw alone
  (`list_pictures`, `lend`/`give`: the 11 bytes the draw changes put back); no slot is held, the
  game makes the enemy at its column exactly as without the hack. Off: the entry is made asleep
  in a slot ahead of its time (`list_make`, by `SpawnEnemy`), the game finding it there when its
  list arrives.
- **The reserve** (`margin_reserve`, on): an enemy made ahead in a slot leaves two enemy slots
  (`KEEP`) to the game: a slot is taken only with more than two free, and an asleep one is given
  back (`give_back`, a picture again, `CLEAR_SLOT` `$EC81`) as soon as fewer are free: an enemy
  kept in a margin never takes the slot the game's next wave needs. An awake enemy made ahead
  (freeze off) is the game's own next entry in the slot it would have taken a few frames later.
- **Attacks limited to 4:3** (`cody_attacks_4_3`, on): an enemy off the 4:3 screen keeps the
  game's cleared bit 7 (`$EA4D`, `wide_flag`): punches, kicks, throws and the special move miss
  it, and it hits nothing, as at the 4:3 edge in the original. Off: an awake enemy drawn in a
  margin within 256 pixels of the player keeps bit 7: hit and hitting as on the screen.
- **Generator at the edge** (`margin_edge_spawns`, on; bank 8 `$90C4`, `wide_gen`): the gangs
  sent in 16 pixels past an edge of the screen are sent 16 pixels past the objects' margin
  (x 256 + OM + 16, or -(OM + 16)), as far from the band where the game pushes them back as
  the game's.
- **CPU time.** The game's play frame is nearly full (with the hack's work and no extra time,
  1717 of 4612 play frames lag): the hack asks for 96 lines at each NMI while OM is not 0, 16 at
  OM 0 (the hooks' own tests), none out of the play loop. Measured so that the pack lags as the
  original (section 5). Zaxnes ends the overclock at the scheduler's idle scan (`$FED0`).
- **No slowdown** (component `no_slowdown`, on): 255 lines asked at the NMI's copy of the
  split's scroll (`$C029`, `wide_clock`) and by the tick: no lag frame at all.
- **Smooth scrolling** (component `smooth_scroll`): the play loop reports the camera of the next
  picture after its move (`$C94E`, `wide_smooth_loop`); the NMI's scroll write (`$C09D`,
  `wide_smooth`) reports no motion on a lag frame (the NMI skips its copies) nor on a frame the
  play loop did not run.
- **Invincible** (component `invincible`): a hit takes no health (`$F925`: `SBC #$00` in place
  of `SBC $FD16,Y`) and the special move costs none (bank 0 `$8776` and `$8852`: `SBC #$00` in
  place of `SBC #$06`): every loss of health the game has (its other writes of `$3A` are refills,
  level-ups and loads: bank 4 `$9B3A`, bank 5 `$A77A`/`$A784`, bank 12 `$8AB4`/`$8B89`/`$8B93`,
  `$C7D5`, `$DE43`). The player is still knocked about; lives are lost only at health 0.
- **Level select** (component `level_select`): the play loop's call of the player's action
  (`$C93B`, `JSR $C9B6` made `JSR wide_level`): Select pressed in play (the edge of `$16` bit 5,
  latched) asks for the section's end, which comes the game's own way at the first frame the
  player stands or walks (action 0): its action `$0E`, the one of its exits. The next section,
  after a stage's last the next stage's map, after the last stage the ending. The game uses
  Select nowhere in play; it has no stage menu.

What stays, for this game:

- The objects' margin is at most 128 pixels (the band's 8-bit test, 104 + OM); the decoder fills
  every margin the host offers. Past 128 pixels the background is there without objects.
- One generator (stage 4's second section, `$921C`) drops its gang from above onto the screen,
  not from an edge: `margin_edge_spawns` leaves it as it is.
- With `cody_attacks_4_3` on, an enemy waiting its turn at the player's side can stand in the
  margin out of reach (it hits nothing either) until it steps in, as one standing past the 4:3
  edge in the original; with the option off it is hit there.
- With `cody_attacks_4_3` off, an awake enemy in a margin is hittable only within 256 pixels of
  the player (the game's hit tests are 8-bit across): every margin object is within that.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies and objects drawn and alive in the margins (up to 128 pixels), the list read ahead |
| `invincible` | 1 | off | no health lost to a hit, the special move costs none (French: "Invincible (aucun point de vie perdu)") |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frame |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in play ends the section: the next section, the next stage, the ending |
| `margin_freeze` | 5 | on | the list's enemies seen in the margin asleep until the game's list reaches them |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `cody_attacks_4_3` | 7 | on | punches, throws and the special move reach the 4:3 screen only |
| `margin_edge_spawns` | 8 | on | the generator's gangs sent in past the margin's edge |
| `margin_reserve` | 9 | on | the margins leave two enemy slots to the game |
| `margin_freeze_slotless` | 10 | on | an asleep enemy is a picture, in no slot |

With the widescreen off, the game is the original. With every option off the game is the
original's byte for byte (section 5). With the margins' options on and `no_slowdown` off the pack
lags as the original; with `no_slowdown` on it never lags.

## 5. Checks

The probe ran the pack in Zaxnes from power-on with a played input (`probes/press3.txt`: the
title, Cody, stage 1 fought through with punches and walks; `press5.txt`: the same with Select in
play, through every stage to the ending).

- Parity, every option off, margin 0, against the original (`PATCH=0 OPTS=0`): every RAM byte
  equal at each of 24 points over 6000 frames (every 250), in the three builds; 10 points over
  3000 frames of `press2.txt`.
- Lag (frames in play where the NMI ran and the play loop did not), 12000 frames of
  `press3.txt`, `margin_enemies` on, `no_slowdown` off:
  - USA: the original 77 (49 at the stage's opening, frames 1389-1437, and 28 at a later
    transition the original reaches at 11973), no frame of real lag in play; the pack at margin
    128 49, the same opening, no frame of real lag (88 lines leave one, frame 3549; 64 lines 68;
    none 1717); at margin 0 the original's lag frames one for one (12 lines leave more);
  - Europe: the original 55 (the opening, and 6 frames in play), the pack 56 (the opening, 7 in
    play: the fights differ once enemies stand in the margins); at margin 0 one for one;
  - Japan: the original 51 (the opening, 2 in play: 3831, 7354), the pack 53 (the opening, the
    same 3831 and 7354, and 7530, 10173 in fights the margins' awake enemies changed; 112 lines
    remove those but also the original's own 3831, more than the hack's cost); at margin 0 one
    for one;
  - `no_slowdown` on: 49, the opening only (USA), in the three builds no lag in play.
- The decoder: pictures at margin 128 of every stage's sections (the level-select tour): the
  streets, the subway, the harbour, the factory and the last stage continuous across both
  margins, the boss rooms' single page empty past their end; the status bars and the maps
  between stages with empty margins.
- The objects: list entries born at the same frames as in the original (dx 255, the spawn
  window's); asleep grey pictures in the right margin from about frame 1980; with slotless off
  the first two entries made ahead asleep at the section's start (dx 328, 376) and woken when
  `$9E` passed them, never made twice; with freeze off made ahead awake, never made twice. The
  generator's gangs born at dx 404 / -144 with the edge option (272 / -16 without).
- The pause, the game over and the continue screen (margin 128, `7E5`): Start at frames
  3201-3203 of `press3.txt`: from 3206 on the margin enemies are hidden, none drawn inside the
  4:3 picture; lives and health set to 0 / 1 at frame 3150: the game over's frames and the
  continue screen with no stray sprite.
- The beaten marks: the `press5.txt` tour with `3F5` and `7D5` (36000 frames, margin 128),
  every frame's `WV_DONE`: no mark at all (no enemy made ahead was beaten in a margin before
  its column), and the last stage's last section's kind `$6E` object made by the game at its
  column as with the margins off (`010`).
- The grey: the asleep picture's pixels (frame 2050, `7E1`) are the colours `$10`, `$20`, `$30`
  with the tint, `$11`, `$26`, `$36` without it (the flag was read from the wrong bit before
  this check).
- Attacks: at frames 3200-4100 an enemy in the right margin (dx 261-380): its bit 7 clear with
  the option on (`fl 10`), set with it off (`fl 90`), set in both once on the screen.
- The reserve: the game's list entries (`$9E`) advance at the same frames with the reserve on and
  off (slotless off), over 12000 frames; no slot shortage arose in stage 1 (the reserve's
  give-back is read in the code, not seen in play).
- Invincible: 6000 frames, health stays `$40`, lives 5 (the original loses two lives).
- Level select: every section and stage in turn to the ending's credits (36000 frames, every
  option on at margin 128).
- Smooth scrolling: 197 of 198 moving frames of stage 1 equal to the picture's offset, the other
  the page's turn (256), at margins 128 and 0.
- Savestates: a state of the original at frame 3200 loaded with the pack (options on) and one of
  the pack loaded in the original, and the pack with its options off: each plays on (1200
  frames).
- Not checked in play: the reserve's give-back under slot pressure; every boss with
  `cody_attacks_4_3` off; the special move's cost and the knife/pipe hits with Invincible (read
  in the code: each subtracts from `$3A` at the hooked places); the other builds' later stages
  (their maps' bytes equal to the USA's).

## 6. The builds

The pack is built for each build by the same `src/wide.s` and `tools/build.py` (`BUILDS`: the
places moved from the USA's, the game's bytes where they differ, the ca65 defines); each place
was found by the USA's code around it, and every hook's bytes are checked by the build script and
by Zaxnes.

| Build | Data CRC | Board | Pack |
|---|---|---|---|
| *Mighty Final Fight (USA)* | `3F78037C` | MMC3, NTSC | `mff-widescreen.zxpk` |
| *Mighty Final Fight (Europe)* | `7653103A` | MMC3, PAL | `mff-europe-widescreen.zxpk` |
| *Mighty Final Fight (Japan)* | `2B160BF0` | MMC3, NTSC | `mff-japan-widescreen.zxpk` |

- **Europe**: the USA's code, tables and maps at the same places; it differs in unused filler
  bytes and in the sound and text banks. The same 96 and 16 lines (measured on PAL).
- **Japan**: the same code and RAM; the play loop and the object drawer of the fixed banks sit 29
  bytes lower (`$C99D` at `$C980`, `$C93B` at `$C91E`, `$C94E` at `$C931`, `$E9FE` at `$E9E1`,
  `$EA24` at `$EA07`, `$EA4D` at `$EA30`, `$EACC` at `$EAAF`, `$EB6C` at `$EB4F`, `$EC81` at
  `$EC64`; the checked places with them); the bytes that differ are those routines' addresses
  (`JSR $E99F`, `JSR $C999`). `-D JAPAN` gives `wide.s` the moved routines. The maps are the
  USA's; the decoder is the same.
- The decoder reads the same tables in the three builds (their stage banks equal from `$AF00` on;
  the screen lists differ only past each section's last page).

### A. `src/wide.s`

```asm
; Mighty Final Fight (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM at $8000-$FFFF). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/mightyfinalfight.rs): the
; section, from the stage's own map.
;
; MMC3: 8 KiB banks at $8000 and $A000 (the game's wanted banks $F4/$F5, applied by its routine
; $FF4D), the last two banks fixed at $C000-$FFFF. The game runs its frame in a task of its
; scheduler (the play loop $C8ED-$C9B3, its wait $FF31 back to the scheduler's scan $FEBD); the NMI
; ($C000) only copies the buffers and the scroll. Every object has a 16-bit x ($0360/$0380); the
; camera is $F9:$FC.
;
; Nothing of the hack runs while its options are off: the core only asks for the margin at the
; reset; every per-frame hook belongs to its option's component (margin_enemies for the margins'
; objects, the aids' own), so that with every option off the game runs its own code on its own
; cycles.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page being built (clears its high bytes)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at +4n, its flags at +4n+1 (bit 0 grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: cody_attacks_4_3
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns (of the high byte)
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
OM_MAX          = 128           ; the objects' margin: the band (104 + OM) stays below 256
BAND            = $68           ; the game's band past the screen (DrawObject $EA2C)
.ifndef HACK_LINES
; Measured over 12000 frames of fighting from power-on (USA and Europe): with 96 lines the pack
; lags as the original (88 leave one frame more), at a margin of 0 16 lines give the original's lag
; frames one for one (12 leave more).
HACK_LINES      = 96            ; overclock without no_slowdown, with the objects' margin (measured)
.endif
.ifndef HOOK_LINES
HOOK_LINES      = 16            ; the same at a margin of 0: the hooks' tests only (measured)
.endif
KEEP            = 2            ; with the reserve, enemy slots the margins leave to the game
REC_MAX         = 6             ; the list entries made ahead, at most
BUF_MAX         = 48            ; the margins' sprites, at most

; The game.
ptr00           = $00
ptr01           = $01
ptr02           = $02
ptr03           = $03
ptr04           = $04
ptr05           = $05
SPRITE_X        = $13           ; spriteBaseX: the object's screen x (low byte)
PAD_HELD        = $16           ; the buttons held (bit 5 Select)
PAD_SELECT      = $20
GAME_ACTION     = $30
INVINCIBLE      = $3B           ; the player's hit timer ($3C: the hit just taken)
ACTION_SKIP     = $0E           ; the action that ends the section (the game's exits, $92DC)
LEVEL           = $67           ; the section's enemy list (0-14)
SPAWN_XLO       = $72           ; the list's arrays (bank 8): x, x page, y, y page, type
SPAWN_XPAGE     = $74
SPAWN_YLO       = $76
SPAWN_YPAGE     = $78
SPAWN_TYPE      = $7A
IRQ_SCROLL_X    = $7D           ; the NMI's copy of the scroll for the playfield's split
NMI_TICK        = $90
NMI_SKIP        = $9A           ; non-zero: the NMI skips its copies
RENDER_OFF      = $EE           ; non-zero at the NMI: the frame not done (a lag frame)
OAM_NEXT        = $97           ; oamHideStart: the next free sprite entry
IRQ_ON          = $9B           ; 1: the raster splits of the play screen
SPAWN_NEXT      = $9E           ; totalEnemies: the list's next entry
KILLS           = $54           ; enemiesDefeated: the game's defeat count
SECTION         = $60           ; stageSection
STAGE           = $61           ; stage
PRG_8000        = $F4
PRG_A000        = $F5
CAMERA_PAGE     = $F9
SCROLL_Y_PAGE   = $FB
CAMERA_X        = $FC
OAM             = $0200
OBJ_ACTIVE      = $0300
OBJ_KIND        = $0320
OBJ_X           = $0360
OBJ_XPAGE       = $0380
OBJ_Y           = $03C0
OBJ_YPAGE       = $03E0
OBJ_SPAWN       = $0480         ; objSpawnIndex: the list entry a slot was made from
OBJ_LIFE        = $0490         ; objLife: below 0, beaten
OBJ_FLAGS       = $0560
OBJ_FRAME       = $0570
OBJ_ANIM        = $0580
OBJ_ANIMFLAGS   = $0590
TYPES           = $8442         ; bank 8: the enemy types, 4 bytes (flags, kind, anim, attack box)
RESET_NEXT      = $FE01         ; the reset's second instruction (CLD)
SET_BANKS       = $FF4D         ; SetPrgBanks
HIDE_SPRITES    = $C31D
.ifdef JAPAN
; The Japanese build: the same routines 29 bytes lower (tools/build.py, its Japan build).
DRAW_OBJECTS    = $E99F
DRAW_OBJECT     = $E9E1
CLEAR_SLOT      = $EC64
PLAYER_ACTION   = $C999
.else
DRAW_OBJECTS    = $E9BC
DRAW_OBJECT     = $E9FE
CLEAR_SLOT      = $EC81         ; the slot cleared (DrawObjectOffscreen's end), X kept, CLC
PLAYER_ACTION   = $C9B6         ; RunGameActionFlash: the player's action of this frame
.endif
FACE_PLAYER     = $F314
FACING_FLAG     = $F32E
SPAWN_ENEMY     = $80E4         ; bank 8: the list entry Y made from $00-$03 (x, page, y, y page)
PPUSTATUS       = $2002

; The hack's RAM.
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the game's)
WV_BAND         = EXT + $201    ; BAND + OM
WV_DRAWB        = EXT + $202    ; OM + 32: the objects drawn in a margin
WV_MD           = EXT + $203    ; the object drawn: bit 0 in a margin, 1 hit as on screen, 2 grey
WV_DXH          = EXT + $204    ; its x - camera, high byte
WV_N            = EXT + $205    ; the margins' sprites of this frame
WV_ROT          = EXT + $206    ; their first one in the sprite page (the rotation)
WV_PLAY         = EXT + $207    ; NMIs since the play loop's last frame
WV_SEL          = EXT + $208    ; Select held last time (the level select's edge)
WV_LVL          = EXT + $209    ; the list, the camera and its next entry last frame
WV_CAML         = EXT + $20A
WV_CAMH         = EXT + $20B
WV_TOT          = EXT + $20C
WV_B8           = EXT + $20D    ; the game's banks, kept over the hack's calls
WV_BA           = EXT + $20E
WV_PIC          = EXT + $20F    ; 1 while a picture is drawn
WV_SX           = EXT + $210    ; a sprite's x, low and high
WV_SH           = EXT + $211
WV_SY           = EXT + $212    ; scratch
WV_T            = EXT + $213
WV_I            = EXT + $214
WV_K            = EXT + $215
WV_FREE         = EXT + $216
WV_R            = EXT + $217
WV_SAVE         = EXT + $218    ; a borrowed slot's bytes (11)
WV_SMF          = EXT + $223    ; 1: the play loop reported its camera since the last NMI
WV_SELREQ       = EXT + $224    ; non-zero: Select pressed, the section's end asked for
WV_FS           = EXT + $225    ; the sprite page's entries wide_flush wrote: first, and end
WV_FE           = EXT + $226
WV_SCR          = EXT + $227    ; the object drawn: $10 world coordinates, 0 screen coordinates
WV_KIND         = EXT + $228    ; scratch: 1 while a stage-bank object (kind $60-$9F) is active
WV_KILLS        = EXT + $229    ; the game's defeat count ($54) at the last list_slots
WV_EIDX         = EXT + $230    ; per slot: the list entry + 1 of an enemy made ahead (0: none)
WV_ESLP         = EXT + $240    ; per slot: $80 asleep
WV_DONE         = EXT + $250    ; per list entry (32): 1 when an enemy made ahead was beaten
; The records of the entries made ahead (REC_MAX): entry, state (0 none, 1 a picture, 2 in a
; slot), x, x page, y, y page, flags, kind, anim.
REC_IDX         = EXT + $270
REC_ST          = EXT + $278
REC_X           = EXT + $280
REC_XP          = EXT + $288
REC_Y           = EXT + $290
REC_YP          = EXT + $298
REC_FL          = EXT + $2A0
REC_KI          = EXT + $2A8
REC_AN          = EXT + $2B0
; The margins' sprites of this frame (BUF_MAX): y, tile, attributes, x, x high, flags.
BUF_Y           = EXT + $300
BUF_T           = EXT + $330
BUF_A           = EXT + $360
BUF_X           = EXT + $390
BUF_H           = EXT + $3C0
BUF_F           = EXT + $3F0

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core: the reset (the vector, in place of $FE00, the game's SEI): the margin asked for, the
; decoder's, whatever the options; then the game's next instruction 14 cycles later than without
; the hack, two polls of its wait for the vblank ($FE1B, 7 cycles each): its boot ends on its own
; cycle.
wide_boot:                          ; [16] for the game's SEI [2]
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_NEXT

; ---------------------------------------------------------------------------------------------
; margin_enemies. The NMI's tick ($C0E1, in place of LDX #$FF / STX $90): the overclock of the
; next frame (255 with no_slowdown, the hack's lines while the margins hold objects, else none);
; out of the play loop for four frames, the sprite page's high bytes cleared and the objects'
; margin given up. X is $FF on the way out, as the game's.
wide_tick:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      :+
    LDA      #$FF
    BNE      @clock
:   LDA      WV_PLAY                ; out of play: none
    CMP      #4
    LDA      #$00
    BCS      @clock
    LDA      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
    BNE      @clock
:   LDA      #HOOK_LINES            ; margin 0: the hooks' own cost
@clock:
    STA      WIDE_OVERCLOCK
    LDA      WV_PLAY
    CMP      #4
    BCS      @out
    INC      WV_PLAY
    CMP      #3
    BNE      @out
    JSR      hide_flushed           ; the page not rebuilt (pause, game over): the margins'
    LDA      #$02                   ; sprites hidden before their high bytes go
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_OM
@out:
    LDX      #$FF
    STX      NMI_TICK
    RTS

; The margins' sprites wide_flush wrote in the page (WV_FS up to WV_FE) hidden (y $F8), each one
; still holding the tile and x it wrote: a page the game built since keeps its own sprites.
hide_flushed:
    TYA
    PHA
    LDX      WV_FS
    CPX      WV_FE
    BEQ      @done
    LDY      WV_ROT
@next:
    LDA      OAM + 1,X
    CMP      BUF_T,Y
    BNE      :+
    LDA      OAM + 3,X
    CMP      BUF_X,Y
    BNE      :+
    LDA      #$F8
    STA      OAM,X
:   INX
    INX
    INX
    INX
    CPX      WV_FE
    BEQ      @done
    INY
    CPY      WV_N
    BCC      @next
    LDY      #$00
    BEQ      @next
@done:
    LDA      #$00
    STA      WV_FS
    STA      WV_FE
    PLA
    TAY
    RTS

; The play loop's sprite build ($C99D, in place of LDA #$04 / STA $97 / JSR $C31D / JSR $E9BC,
; then JMP $C9A7): the frame's settings, the game's build, then the margins' objects.
wide_draw:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_PLAY
    STA      WV_N
    STA      WV_PIC
    STA      WV_FS
    STA      WV_FE
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
@om:
    STA      WV_OM
    CLC
    ADC      #BAND
    STA      WV_BAND
    LDA      WV_OM
    CLC
    ADC      #32
    STA      WV_DRAWB
    LDA      #$04
    STA      OAM_NEXT
    JSR      HIDE_SPRITES
    JSR      DRAW_OBJECTS
    LDA      WV_OM
    BEQ      @done
    JSR      wide_list
    JSR      wide_flush
@done:
    RTS

; DrawObject's head ($E9FE, in place of LDA $0560,X / AND #$10, the Z the game tests): the object
; drawn on the screen until wide_band finds it in a margin.
wide_obj:
    LDA      #$00
    STA      WV_MD
    LDA      OBJ_FLAGS,X
    AND      #$10
    STA      WV_SCR
    RTS

; DrawObject's test of an object on another page than the camera ($EA24): A the page difference,
; the carry its borrow (set: right). Carry out set: past the band (the game's $EA30 pushes it back
; or removes it); clear: within it (the game's $EA34: animated, not drawn). With the objects'
; margin, the band is the game's 104 pixels plus the margin, and an object within the margin plus
; 32 pixels is drawn there (WV_MD).
wide_band:
    PHA
    LDA      WV_OM
    BNE      @wide
    PLA
    LDA      SPRITE_X               ; the game's test
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   CMP      #BAND
    RTS
@wide:
    PLA
    STA      WV_DXH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BEQ      @left
    LDA      SPRITE_X               ; two pages or more away: the game's test of the low byte
    BIT      WV_DXH                 ; (the borrow is the difference's sign)
    BPL      :+
    EOR      #$FF
    CLC
    ADC      #$01
:   CMP      #BAND
    RTS
@far:
    SEC
    RTS
@right:
    LDA      SPRITE_X
    CMP      WV_BAND
    BCS      @far
    CMP      WV_DRAWB
    BCC      @draw
@keep:
    CLC
    RTS
@left:
    LDA      SPRITE_X
    CLC
    ADC      WV_BAND
    BCC      @far
    LDA      SPRITE_X
    CLC
    ADC      WV_DRAWB
    BCC      @keep
@draw:
    LDA      #$01
    STA      WV_MD
    LDA      WV_PIC                 ; asleep: a picture or an enemy made ahead
    BNE      @asleep
    LDA      WV_ESLP,X
    BMI      @asleep
    LDA      WIDE_OPTIONS           ; awake: hit as on the screen, attacks reaching the margins
    AND      #OPT_ATTACKS
    BNE      @keep
    LDA      OBJ_X,X                ; within 256 pixels of the player: every 8-bit distance of
    SEC                             ; the game's tests stays true
    SBC      OBJ_X
    LDA      OBJ_XPAGE,X
    SBC      OBJ_XPAGE
    BEQ      @hit
    CMP      #$FF
    BNE      @keep
    LDA      OBJ_X,X
    CMP      OBJ_X
    BEQ      @keep
@hit:
    LDA      #$03
    STA      WV_MD
    CLC
    RTS
@asleep:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @keep
    LDA      #$05
    STA      WV_MD
    CLC
    RTS

; DrawObject's flag for an object off the screen ($EA4D, in place of LDA $0560,X / AND #$7F /
; STA $0560,X): bit 7 (on the screen: hit, hits) cleared, as the game's, but for an awake
; object in a margin while the attacks reach the margins.
wide_flag:
    LDA      WV_MD
    AND      #$02
    BNE      :+
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
    RTS
:   LDA      OBJ_FLAGS,X
    ORA      #$80
    STA      OBJ_FLAGS,X
    RTS

; DrawObject's draw test ($EACC, in place of LDA $0560,X before its BPL): drawn when on the
; screen, or in a margin.
wide_vis:
    LDA      OBJ_FLAGS,X
    BMI      :+
    LDA      WV_MD
    LSR
    LDA      #$00
    ROR                             ; bit 0 into bit 7
:   RTS

; A sprite's x (DrawObject $EB6C, in place of LDA $13 / CLC / ADC $01 / STA $0203,X and its
; tests; then BCS $EB8C, the sprite left out, or JMP $EB7E, kept): carry clear when it is in the
; sprite page at its x; set when it is left out of the page (past the screen, or kept for a
; margin). X the page's entry, Y the frame list's index: both kept.
wide_spr:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_SCR                 ; an object in screen coordinates: the game's test (a sprite
    BNE      @wide                  ; past x 255 left out)
@game:
    LDA      SPRITE_X               ; the game's test
    CLC
    ADC      ptr01
    STA      OAM + 3,X
    LDA      ptr01
    BMI      :+
    RTS
:   BCS      :+
    SEC
    RTS
:   CLC
    RTS
@wide:
    LDA      WV_MD
    LSR
    LDA      #$00
    BCC      :+
    LDA      WV_DXH
:   STA      WV_T
    LDA      SPRITE_X
    CLC
    ADC      ptr01
    STA      WV_SX
    LDA      ptr01
    BMI      :+
    LDA      #$00
    BEQ      :++
:   LDA      #$FF
:   ADC      WV_T
    STA      WV_SH
    BNE      @margin
    LDA      WV_SX
    STA      OAM + 3,X
    CLC
    RTS
@margin:
    CMP      #$01
    BEQ      @mright
    CMP      #$FF
    BNE      @out
    LDA      WV_SX
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @keep
@mright:
    LDA      WV_SX
    CMP      WV_OM
    BCS      @out
@keep:
    LDA      WV_N
    CMP      #BUF_MAX
    BCS      @out
    STY      WV_SY
    TAY
    LDA      OAM,X
    STA      BUF_Y,Y
    LDA      OAM + 1,X
    STA      BUF_T,Y
    LDA      OAM + 2,X
    STA      BUF_A,Y
    LDA      WV_SX
    STA      BUF_X,Y
    LDA      WV_SH
    STA      BUF_H,Y
    LDA      WV_MD                  ; bit 2: grey
    LSR
    LSR
    AND      #$01
    STA      BUF_F,Y
    INC      WV_N
    LDY      WV_SY
@out:
    SEC
    RTS

; The margins' sprites into the sprite page after the game's, from its next free entry; their
; order turns each frame so that none is always the one left out of a full page.
wide_flush:
    LDA      WV_N
    BEQ      @done
    LDX      OAM_NEXT
    BEQ      @done
    LDA      WV_ROT
    CLC
    ADC      #$07
:   CMP      WV_N
    BCC      :+
    SBC      WV_N
    BCS      :-
:   STA      WV_ROT
    TAY
    LDA      WV_N
    STA      WV_K
    STX      WV_FS
@next:
    LDA      BUF_Y,Y
    STA      OAM,X
    LDA      BUF_T,Y
    STA      OAM + 1,X
    LDA      BUF_A,Y
    STA      OAM + 2,X
    LDA      BUF_X,Y
    STA      OAM + 3,X
    LDA      BUF_H,Y
    STA      WIDE_SPRHI,X
    LDA      BUF_F,Y
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    BEQ      @full
    INY
    CPY      WV_N
    BCC      :+
    LDY      #$00
:   DEC      WV_K
    BNE      @next
@full:
    STX      OAM_NEXT
    STX      WV_FE
@done:
    RTS

; The list entries made ahead, after the game's frame: those within the wide view are recorded,
; drawn as asleep pictures (margin_freeze), or made in a slot of the game ahead of their time
; (asleep, or awake without margin_freeze; margin_freeze_slotless off). The game makes each of
; them at its own column as it does without the hack: its next entry ($9E) passes it, and an
; entry already in a slot is the one SpawnEnemy finds there ($80E7). An entry made ahead is not
; one of the game's foes for its counts ($96C3, $96FC) until then.
wide_list:
    LDA      LEVEL                  ; a new list, a camera gone back, the next entry gone back:
    CMP      WV_LVL                 ; nothing kept
    BNE      @reset
    LDA      SPAWN_NEXT
    CMP      WV_TOT
    BCC      @reset
    LDA      CAMERA_X
    CMP      WV_CAML
    LDA      CAMERA_PAGE
    SBC      WV_CAMH
    BCS      @kept
@reset:
    LDX      #REC_MAX - 1
    LDA      #$00
:   STA      REC_ST,X
    DEX
    BPL      :-
    LDX      #$0F
:   STA      WV_EIDX,X
    STA      WV_ESLP,X
    DEX
    BPL      :-
    LDX      #$1F
:   STA      WV_DONE,X
    DEX
    BPL      :-
    LDA      KILLS
    STA      WV_KILLS
@kept:
    LDA      LEVEL
    STA      WV_LVL
    LDA      SPAWN_NEXT
    STA      WV_TOT
    LDA      CAMERA_X
    STA      WV_CAML
    LDA      CAMERA_PAGE
    STA      WV_CAMH
    LDA      PRG_8000               ; bank 8 (the lists, the types, SpawnEnemy) at $8000
    STA      WV_B8
    LDA      PRG_A000
    STA      WV_BA
    LDA      #$08
    STA      PRG_8000
    JSR      SET_BANKS
    JSR      list_slots
    JSR      list_scan
    JSR      list_make
    JSR      list_pictures
    LDA      WV_B8
    STA      PRG_8000
    LDA      WV_BA
    STA      PRG_A000
    JMP      SET_BANKS

; The slots of entries made ahead. One beaten (its life gone below 0, or ResetEnemyActive's spawn
; index $FF: the game's defeat paths) is marked, so that the game does not make it again at its
; column. One gone otherwise (a stage script's clearing, DrawObject's removal, its slot taken) is
; only no longer made ahead: its record stays a picture and the game makes it at its column. One
; the game has reached is the game's.
list_slots:
    LDX      #$0D
@slot:
    LDA      WV_EIDX,X
    BEQ      @next
    SEC
    SBC      #$01
    TAY
    LDA      OBJ_ACTIVE,X
    BPL      @lost
    LDA      OBJ_SPAWN,X
    CMP      #$FF
    BNE      :+
    LDA      KILLS                  ; ResetEnemyActive's mark, counted by the game this frame
    CMP      WV_KILLS
    BNE      @beaten
    BEQ      @lost
:   TYA
    CMP      OBJ_SPAWN,X
    BNE      @lost
    LDA      OBJ_LIFE,X
    BMI      @beaten
    CPY      SPAWN_NEXT
    BCS      @next
    BCC      @clear
@beaten:
    CPY      SPAWN_NEXT
    BCS      :+
    JMP      @clear
:   LDA      #$01
    STA      WV_DONE,Y
    BNE      @clear
@lost:
    CPY      SPAWN_NEXT
    BCC      @clear
    STY      WV_T                   ; its record: a picture, never made ahead again
    LDY      #REC_MAX - 1
:   LDA      REC_ST,Y
    BEQ      :+
    LDA      REC_IDX,Y
    CMP      WV_T
    BNE      :+
    LDA      #$03
    STA      REC_ST,Y
:   DEY
    BPL      :--
@clear:
    LDA      #$00
    STA      WV_EIDX,X
    STA      WV_ESLP,X
@next:
    DEX
    CPX      #$02
    BNE      @slot
    LDA      KILLS
    STA      WV_KILLS
    ; a record the game has made (its entry passed) is dropped
    LDX      #REC_MAX - 1
:   LDA      REC_ST,X
    BEQ      :+
    LDA      REC_IDX,X
    CMP      SPAWN_NEXT
    BCS      :+
    LDA      #$00
    STA      REC_ST,X
:   DEX
    BPL      :--
    RTS

; The list from the game's next entry: each entry within 256 + OM pixels of the camera (the list
; is sorted by x) gets a record.
list_scan:
    LDA      SPAWN_NEXT
    STA      WV_I
    LDA      #4
    STA      WV_K
@entry:
    LDY      WV_I
    CPY      #$20
    BCS      @done
    LDA      (SPAWN_XPAGE),Y
    CMP      #$FF
    BEQ      @done
    STA      WV_T
    LDA      (SPAWN_XLO),Y
    SEC
    SBC      CAMERA_X
    LDA      WV_T
    SBC      CAMERA_PAGE
    BCC      @skip                  ; behind the camera
    BEQ      @skip                  ; the game's own band
    CMP      #$01
    BNE      @done
    LDA      (SPAWN_XLO),Y
    SEC
    SBC      CAMERA_X
    CMP      WV_OM
    BCS      @done
    LDA      (SPAWN_YPAGE),Y
    CMP      SCROLL_Y_PAGE
    BNE      @skip
    LDA      WV_DONE,Y
    BNE      @skip
    JSR      record_of
    BCC      @skip                  ; already recorded
    JSR      record_new
@skip:
    INC      WV_I
    DEC      WV_K
    BNE      @entry
@done:
    RTS

; Carry clear when entry WV_I has a record (X), set when none (X a free record, or $FF).
record_of:
    LDX      #REC_MAX - 1
:   LDA      REC_ST,X
    BEQ      :+
    LDA      REC_IDX,X
    CMP      WV_I
    BEQ      @found
:   DEX
    BPL      :--
    LDX      #REC_MAX - 1
:   LDA      REC_ST,X
    BEQ      @free
    DEX
    BPL      :-
@free:
    SEC
    RTS
@found:
    CLC
    RTS

; A record for entry WV_I (Y) in record X: its place, and its type's flags, kind and animation
; (bank 8, $8442 + 4 x type).
record_new:
    CPX      #$FF
    BEQ      @full
    TYA
    STA      REC_IDX,X
    LDA      (SPAWN_XLO),Y
    STA      REC_X,X
    LDA      (SPAWN_XPAGE),Y
    STA      REC_XP,X
    LDA      (SPAWN_YLO),Y
    STA      REC_Y,X
    LDA      (SPAWN_YPAGE),Y
    STA      REC_YP,X
    LDA      #<TYPES
    STA      ptr04
    LDA      #>TYPES
    STA      ptr05
    LDA      (SPAWN_TYPE),Y
    ASL
    ASL
    BCC      :+
    INC      ptr05
:   TAY
    LDA      (ptr04),Y
    STA      REC_FL,X
    INY
    LDA      (ptr04),Y
    STA      REC_KI,X
    INY
    LDA      (ptr04),Y
    STA      REC_AN,X
    LDA      #$01
    STA      REC_ST,X
@full:
    RTS

; Records made in a slot of the game ahead of their time: without margin_freeze (awake), or with it
; and margin_freeze_slotless off (asleep). With margin_reserve, the margins leave KEEP enemy slots
; to the game: a slot is taken only with more free, and an asleep one is given back when fewer.
list_make:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @make
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @make
    RTS
@make:
    LDA      STAGE                  ; stage 4's second section: DrawObject sends every object off
    CMP      #$03                   ; the camera's page back or removes it ($EA3F)
    BNE      :+
    LDA      SECTION
    CMP      #$01
    BEQ      @none
:   LDY      #$0D                  ; a boss or a stage's scripted object (a stage bank's kind,
:   LDA      OBJ_ACTIVE,Y           ; $60-$9F) on: nothing made ahead (its script clears and
    BPL      :+                     ; makes the slots)
    LDA      OBJ_KIND,Y
    CMP      #$60
    BCC      :+
    CMP      #$A0
    BCC      @none
:   DEY
    CPY      #$02
    BNE      :--
    BEQ      @free
@none:
    RTS
@free:
    JSR      free_slots
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @records
    LDA      WV_FREE
    CMP      #KEEP
    BCS      @records
    JSR      give_back
@records:
    LDX      #REC_MAX - 1
@rec:
    LDA      REC_ST,X
    CMP      #$01
    BNE      @next
    LDA      REC_KI,X               ; a stage bank's kind: its own script makes it
    CMP      #$60
    BCC      :+
    CMP      #$A0
    BCC      @next
:   JSR      free_slots
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      :+
    LDA      #KEEP
:   CMP      WV_FREE
    BCS      @done
    STX      WV_R
    LDA      REC_X,X
    STA      ptr00
    LDA      REC_XP,X
    STA      ptr01
    LDA      REC_Y,X
    STA      ptr02
    LDA      REC_YP,X
    STA      ptr03
    LDY      REC_IDX,X
    JSR      SPAWN_ENEMY
    LDX      WV_R
    LDA      REC_IDX,X
    LDY      #$0D
:   CMP      OBJ_SPAWN,Y
    BNE      :+
    LDA      OBJ_ACTIVE,Y
    BMI      @made
    LDA      REC_IDX,X
:   DEY
    CPY      #$02
    BNE      :--
    BEQ      @next
@made:
    LDA      REC_IDX,X
    CLC
    ADC      #$01
    STA      WV_EIDX,Y
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$80
:   STA      WV_ESLP,Y
    LDA      #$02
    STA      REC_ST,X
@next:
    DEX
    BPL      @rec
@done:
    RTS

; WV_FREE: the free enemy slots (3-13, as FindFreeEnemySlot $F71A).
free_slots:
    LDA      #$00
    STA      WV_FREE
    LDY      #$0D
:   LDA      OBJ_ACTIVE,Y
    BMI      :+
    INC      WV_FREE
:   DEY
    CPY      #$02
    BNE      :--
    RTS

; An asleep enemy made ahead given back to its record (a picture again).
give_back:
    STX      WV_R
    LDX      #$0D
@slot:
    LDA      WV_ESLP,X
    BPL      @next
    LDA      WV_EIDX,X
    SEC
    SBC      #$01
    STA      WV_T
    LDA      #$00
    STA      WV_EIDX,X
    STA      WV_ESLP,X
    JSR      CLEAR_SLOT
    LDY      #REC_MAX - 1
:   LDA      REC_ST,Y
    CMP      #$02
    BNE      :+
    LDA      REC_IDX,Y
    CMP      WV_T
    BNE      :+
    LDA      #$01
    STA      REC_ST,Y
:   DEY
    BPL      :--
    BMI      @done
@next:
    DEX
    CPX      #$02
    BNE      @slot
@done:
    LDX      WV_R
    RTS

; The asleep pictures (margin_freeze): each record not in a slot drawn by the game's own
; DrawObject in a free slot lent for the draw, its bytes put back.
list_pictures:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      #REC_MAX - 1
    STA      WV_R
@rec:
    LDX      WV_R
    LDA      REC_ST,X               ; 1 or 3: a picture
    LSR
    BCC      @next
    LDA      REC_Y,X                ; an object the game drops from above the playfield (y below
    CMP      #$28                   ; 40): nothing shown until the game makes it
    BCC      @next
    LDY      #$0D                   ; a free slot
:   LDA      OBJ_ACTIVE,Y
    BPL      @lend
    DEY
    CPY      #$02
    BNE      :-
    BEQ      @done
@lend:
    STY      WV_I
    JSR      lend
    LDX      WV_R
    LDY      WV_I
    LDA      REC_X,X
    STA      OBJ_X,Y
    LDA      REC_XP,X
    STA      OBJ_XPAGE,Y
    LDA      REC_Y,X
    STA      OBJ_Y,Y
    LDA      REC_YP,X
    STA      OBJ_YPAGE,Y
    LDA      REC_FL,X
    STA      OBJ_FLAGS,Y
    LDA      REC_KI,X
    STA      OBJ_KIND,Y
    LDA      REC_AN,X
    STA      OBJ_ANIM,Y
    LDA      #$00
    STA      OBJ_FRAME,Y
    STA      OBJ_ANIMFLAGS,Y
    LDA      #$01
    STA      WV_PIC
    LDX      WV_I
    JSR      DRAW_OBJECT
    LDA      #$00
    STA      WV_PIC
    LDX      WV_I
    JSR      give
@next:
    DEC      WV_R
    BPL      @rec
@done:
    RTS

; A free slot (X = WV_I) lent: its bytes the draw changes kept (lend) and put back (give).
lend:
    LDX      WV_I
    LDA      OBJ_ACTIVE,X
    STA      WV_SAVE
    LDA      OBJ_X,X
    STA      WV_SAVE + 1
    LDA      OBJ_XPAGE,X
    STA      WV_SAVE + 2
    LDA      OBJ_Y,X
    STA      WV_SAVE + 3
    LDA      OBJ_YPAGE,X
    STA      WV_SAVE + 4
    LDA      OBJ_FLAGS,X
    STA      WV_SAVE + 5
    LDA      OBJ_KIND,X
    STA      WV_SAVE + 6
    LDA      OBJ_ANIM,X
    STA      WV_SAVE + 7
    LDA      OBJ_FRAME,X
    STA      WV_SAVE + 8
    LDA      OBJ_ANIMFLAGS,X
    STA      WV_SAVE + 9
    LDA      OBJ_SPAWN,X
    STA      WV_SAVE + 10
    RTS
give:
    LDA      WV_SAVE
    STA      OBJ_ACTIVE,X
    LDA      WV_SAVE + 1
    STA      OBJ_X,X
    LDA      WV_SAVE + 2
    STA      OBJ_XPAGE,X
    LDA      WV_SAVE + 3
    STA      OBJ_Y,X
    LDA      WV_SAVE + 4
    STA      OBJ_YPAGE,X
    LDA      WV_SAVE + 5
    STA      OBJ_FLAGS,X
    LDA      WV_SAVE + 6
    STA      OBJ_KIND,X
    LDA      WV_SAVE + 7
    STA      OBJ_ANIM,X
    LDA      WV_SAVE + 8
    STA      OBJ_FRAME,X
    LDA      WV_SAVE + 9
    STA      OBJ_ANIMFLAGS,X
    LDA      WV_SAVE + 10
    STA      OBJ_SPAWN,X
    RTS

; UpdateEnemies' slot test (bank 12, $800B, in place of LDA $0300,X before its BPL): an asleep
; enemy made ahead is not run; once the game's next entry has passed its own, it wakes as the game
; makes it (facing the player, its animation from its start) and runs this frame.
wide_awake:
    LDA      OBJ_ACTIVE,X
    BPL      @rts
    LDA      WV_EIDX,X
    BEQ      @run
    SEC
    SBC      #$01
    CMP      SPAWN_NEXT
    BCC      @wake
    LDA      WV_ESLP,X
    BPL      @run
    LDA      #$00
    RTS
@wake:
    LDA      #$00
    STA      WV_EIDX,X
    LDA      WV_ESLP,X
    BPL      @run
    LDA      #$00
    STA      WV_ESLP,X
    STA      OBJ_FRAME,X
    STA      OBJ_ANIMFLAGS,X
    JSR      FACE_PLAYER
    JSR      FACING_FLAG
@run:
    LDA      #$80
@rts:
    RTS

; The foe counts of the generator and of the stage's lock (bank 8, $96C9 and $9702, in place of
; LDA $0300,Y before their BPL): an enemy made ahead is not counted until the game has made it.
wide_count:
    LDA      OBJ_ACTIVE,Y
    BPL      @rts
    LDA      WV_EIDX,Y
    BEQ      @in
    SEC
    SBC      #$01
    CMP      SPAWN_NEXT
    BCC      @in
    LDA      WV_ESLP,Y              ; an awake one on the 4:3 screen is a foe
    BMI      @out
    LDA      OBJ_X,Y
    CMP      CAMERA_X
    LDA      OBJ_XPAGE,Y
    SBC      CAMERA_PAGE
    BEQ      @in
@out:
    LDA      #$00
    RTS
@in:
    LDA      #$80
@rts:
    RTS

; SpawnEnemy's head (bank 8, $80E4, in place of LDX #$0D / TYA): an entry beaten in a margin before
; its column is not made again there.
wide_spawn:
    LDA      WV_DONE,Y
    BEQ      :+
    PLA
    PLA
    RTS
:   LDX      #$0D
    TYA
    RTS

; DistanceXToPlayer ($F374, JMP here): |player - object| and the carry of its sign, the game's
; for distances within 256 pixels; with the objects' margin, a distance past them is 255, never
; the low byte of the difference (an enemy in a margin farther than 255 pixels from the player).
wide_dist:
    LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    PHA
    LDA      OBJ_XPAGE
    SBC      OBJ_XPAGE,X
    STA      WV_T
    PLA
    BCS      @plus
    EOR      #$FF
    ADC      #$01
    PHA
    LDA      WV_OM
    BEQ      @nkeep
    LDA      WV_T
    CMP      #$FF
    BNE      @nfar
    PLA
    PHA
    BNE      @nkeep                 ; 1-255 pixels to the left
@nfar:
    PLA
    LDA      #$FF
    CLC
    RTS
@nkeep:
    PLA
    CLC
    RTS
@plus:
    PHA
    LDA      WV_T
    BEQ      :+
    LDA      WV_OM
    BEQ      :+
    PLA
    LDA      #$FF
    SEC
    RTS
:   PLA
    SEC
    RTS

; CalcDirToPlayer's distance across ($F3A0, in place of its 23 bytes, then JMP $F3B7): the same,
; Y + 2 when the player is to the left.
wide_dir:
    JSR      wide_dist
    BCS      :+
    INY
    INY
:   RTS

; ---------------------------------------------------------------------------------------------
; margin_edge_spawns. The generator's x page (bank 8, $90C4, in place of STA $0380,Y): an enemy
; made 16 pixels past an edge of the screen is made past the edge of the objects' margin, as far
; from the band where the game pushes it back (104 + OM) as the game's.
wide_gen:
    STA      OBJ_XPAGE,Y
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @rts
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @rts
    LDA      WV_OM
    BEQ      @rts
    LDA      OBJ_XPAGE,Y
    CMP      CAMERA_PAGE
    BEQ      @rts
    BMI      @left
    LDA      OBJ_X,Y
    CLC
    ADC      WV_OM
    STA      OBJ_X,Y
    BCC      @rts
    LDA      OBJ_XPAGE,Y
    ADC      #$00
    STA      OBJ_XPAGE,Y
@rts:
    RTS
@left:
    LDA      OBJ_X,Y
    SEC
    SBC      WV_OM
    STA      OBJ_X,Y
    BCS      @rts
    LDA      OBJ_XPAGE,Y
    SBC      #$00
    STA      OBJ_XPAGE,Y
    RTS

; ---------------------------------------------------------------------------------------------
; no_slowdown. The NMI's copy of the scroll for the split ($C029, in place of LDA $FC / STA $7D):
; no lag frame at all.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      CAMERA_X
    STA      IRQ_SCROLL_X
    RTS

; smooth_scroll. The play loop, after its camera's move ($C94E, in place of LDA $0360 / STA $27):
; the camera of the next picture ($F9:$FC), final there (checked against the picture: 197 of the
; 198 moving frames of stage 1 equal, the other the page's turn).
wide_smooth_loop:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_PAGE
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    STA      WV_SMF
    LDA      OBJ_X
    STA      $27
    RTS

; The NMI's scroll write ($C09D, in place of LDA $2002), reached on every frame: no camera on a
; lag frame (the NMI skips its copies, $C019) nor on a frame the play loop did not run (titles,
; maps, menus).
wide_smooth:
    LDA      RENDER_OFF
    ORA      NMI_SKIP
    BNE      @lag
    LDA      WV_SMF                 ; 1: the play loop's camera, the one this NMI copies ($C029)
    STA      REPORT
    LDA      #$00
    STA      WV_SMF
    BEQ      @done
@lag:
    LDA      #$00                   ; the loop's camera kept for the NMI that copies it
    STA      REPORT
@done:
    LDA      PPUSTATUS
    RTS

; level_select. The play loop's call of the player's action ($C93B, in place of JSR $C9B6, then
; on to it), each frame of play out of the pause: Select pressed (from the held buttons, the edge
; kept here) asks for the end of the section, which comes the game's own way, its action $0E (the
; one of its exits), at the first frame the player stands or walks (action 0).
wide_level:
    LDA      PAD_HELD
    AND      #PAD_SELECT
    CMP      WV_SEL
    STA      WV_SEL
    BEQ      :+
    CMP      #$00
    BEQ      :+
    STA      WV_SELREQ
:   LDA      WV_SELREQ
    BEQ      @go
    LDA      GAME_ACTION
    BNE      @go
    STA      WV_SELREQ
    LDA      #ACTION_SKIP
    STA      GAME_ACTION
@go:
    JMP      PLAYER_ACTION

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Mighty Final Fight (USA) widescreen hack pack.

Usage: python -I tools/build.py <Mighty Final Fight (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000; the game maps its wanted banks $F4/$F5
at $8000/$A000 through its routine $FF4D). A hook's place is written here as an 8 KiB bank of the
file and a CPU address, or a CPU address of the fixed banks; the pack counts in 16 KiB banks, of
which only the low 14 bits of the address are the offset. Each hook carries the game's bytes it
replaces, checked by Zaxnes before it applies them, with checks of the game's code the hack relies
on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its
size. The margins are the decoder's (Zaxnes, wide_decode/mightyfinalfight.rs).

The core holds only the reset's vector (the margin asked for) and the checks: every per-frame
hook is its option's component, so that with the options off the game runs its own code.
"""

NAME = 'Mighty Final Fight (USA) widescreen'
SOURCE_CRC = 0x3F78037C         # Mighty Final Fight (USA), data without the header
# The builds: (name, region, places moved from the USA's, the game's bytes where they differ, the
# assembler's defines).
BUILDS = {
    0x3F78037C: (NAME, 'ntsc', {}, {}, ()),
    # Europe (PAL): the USA's code and tables at the same places (it differs in unused filler bytes
    # and in the sound driver's banks). The overclock's lines are the USA's: measured on PAL, 96
    # lines give the original's lag (54 lag frames against its 55 over 12000 frames, 104 give 51).
    0x7653103A: ('Mighty Final Fight (Europe) widescreen', 'pal', {}, {}, ()),
    # Japan: the same code and RAM; the fixed banks' play loop ($C8D0-) and object drawer ($E5xx-
    # $EC8x) sit 29 bytes lower (found by matching the USA's code around each place); the bytes
    # that differ are the moved routines' addresses. JAPAN gives wide.s the moved routines.
    0x2B160BF0: ('Mighty Final Fight (Japan) widescreen', 'ntsc', {
        0xC99D: 0xC980, 0xC93B: 0xC91E, 0xC94E: 0xC931, 0xC9A7: 0xC98A, 0xE9BC: 0xE99F,
        0xE9FE: 0xE9E1, 0xEA24: 0xEA07, 0xEA30: 0xEA13, 0xEA34: 0xEA17, 0xEA4D: 0xEA30,
        0xEA55: 0xEA38, 0xEACC: 0xEAAF, 0xEAD1: 0xEAB4, 0xEB6C: 0xEB4F, 0xEB7E: 0xEB61,
        0xEB8C: 0xEB6F, 0xEC81: 0xEC64,
    }, {
        0xC99D: 'a9 04 85 97 20 1d c3 20 9f e9', 0xC93B: '20 99 c9',
    }, ('JAPAN=1',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The core: the reset's vector (both bytes of $FFFC), the margin asked for at power-on.
HOOKS = [
    (0xFFFC, '00 fe', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The objects in the margins (the component margin_enemies): every hook that runs each frame.
MARGIN_HOOKS = [
    # The play loop's sprite build (LDA #$04 / STA $97 / JSR $C31D / JSR $E9BC): the frame's
    # settings, the game's build, the margins' objects; on to the loop's JSR $C9A7.
    (0xC99D, 'a9 04 85 97 20 1d c3 20 bc e9', lambda s: jsr(s['wide_draw']) + jmp(mv(0xC9A7))),
    # The NMI's tick (LDX #$FF / STX $90): the overclock, the page's high bytes out of play.
    (0xC0E1, 'a2 ff 86 90', lambda s: jsr(s['wide_tick'])),
    # DrawObject: its head (LDA $0560,X / AND #$10), its test of an object on another page
    # (then BCC $EA34 within the band, BCS $EA30 past it), its on-screen flag cleared off the
    # screen, its draw test, a sprite's x (then BCS $EB8C left out, JMP $EB7E kept).
    (0xE9FE, 'bd 60 05 29 10', lambda s: jsr(s['wide_obj'])),
    (0xEA24, 'a5 13 b0 04 49 ff 69 01 c9 68 90 04',
     lambda s: jsr(s['wide_band']) + bytes.fromhex('90 0b b0 05')),
    (0xEA4D, 'bd 60 05 29 7f 9d 60 05', lambda s: jsr(s['wide_flag'])),
    (0xEACC, 'bd 60 05', lambda s: jsr(s['wide_vis'])),
    (0xEB6C, 'a5 13 18 65 01 9d 03 02 a5 01 30 04 90 04 b0 10 90 0e',
     lambda s: jsr(s['wide_spr']) + bytes.fromhex('b0 1b') + jmp(mv(0xEB7E))),
    # UpdateEnemies' slot test (bank 12, LDA $0300,X before its BPL): an asleep enemy not run.
    ((12, 0x800B), 'bd 00 03', lambda s: jsr(s['wide_awake'])),
    # The foe counts (bank 8, LDA $0300,Y before their BPL): the generator's and the lock's.
    ((8, 0x96C9), 'b9 00 03', lambda s: jsr(s['wide_count'])),
    ((8, 0x9702), 'b9 00 03', lambda s: jsr(s['wide_count'])),
    # SpawnEnemy's head (bank 8, LDX #$0D / TYA): an entry beaten in a margin not made again.
    ((8, 0x80E4), 'a2 0d 98', lambda s: jsr(s['wide_spawn'])),
    # The AI's distance to the player: DistanceXToPlayer, CalcDirToPlayer's across part.
    (0xF374, 'ad 60 03', lambda s: jmp(s['wide_dist'])),
    (0xF3A0, 'ad 60 03 38 fd 60 03 48 ad 80 03 fd 80 03 68 b0 06 49 ff 69 01 c8 c8',
     lambda s: jsr(s['wide_dir']) + jmp(mv(0xF3B7))),
]
# The game's code the hack relies on: (place, length): the reset's next instruction, the
# routines it calls, the places its hooks go back to.
CHECKS = [(0xFE01, 0x01), (0xFF4D, 0x03), (0xC31D, 0x03), (0xE9BC, 0x03), (0xC9A7, 0x03),
          (0xEC81, 0x03), (0xF314, 0x03), (0xF32E, 0x03), (0xEA30, 0x04), (0xEA34, 0x03),
          (0xEB7E, 0x04), (0xEB8C, 0x04), (0xF3B7, 0x02), (0xEAD1, 0x03), (0xEA55, 0x03),
          ((8, 0x80E7), 0x03), ((8, 0x8442), 0x04), ((12, 0x800E), 0x02)]
# The components: (component, label, label_fr, hooks).
AIDS = [
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', MARGIN_HOOKS),
    # Edge spawns: the generator's x page (bank 8, STA $0380,Y).
    ('margin_edge_spawns', 'Enemy generator at the widescreen edge',
     "Générateur d'ennemis au bord de l'écran large", [
         ((8, 0x90C4), '99 80 03', lambda s: jsr(s['wide_gen'])),
     ]),
    # No slowdown: the NMI's copy of the scroll for the split (LDA $FC / STA $7D).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC029, 'a5 fc 85 7d', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop after its camera's move (LDA $0360 / STA $27), and the
    # NMI's scroll write (LDA $2002), on every frame (no camera on a lag frame nor out of play).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC94E, 'ad 60 03 85 27', lambda s: jsr(s['wide_smooth_loop'])),
        (0xC09D, 'ad 02 20', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the health a hit takes (LDA $3A / SEC / SBC $FD16,Y: SBC #$00) and the health
    # the special move costs (bank 0, SBC #$06 twice: SBC #$00).
    ('invincible', 'Invincible (no health lost)', 'Invincible (aucun point de vie perdu)', [
        (0xF925, 'a5 3a 38 f9 16 fd', 'a5 3a 38 e9 00 ea'),
        ((0, 0x8776), 'a5 3a 38 e9 06', 'a5 3a 38 e9 00'),
        ((0, 0x8852), 'a5 3a 38 e9 06', 'a5 3a 38 e9 00'),
    ]),
    # Level select: the play loop's call of the player's action (JSR $C9B6), Select ending the
    # section.
    ('level_select', 'Level select (Select in play: next section)',
     'Choix du niveau (Select en jeu : section suivante)', [
         (0xC93B, '20 b6 c9', lambda s: jsr(s['wide_level'])),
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


def mv(place):
    """A USA place in the build being made (a hook's jump back)."""
    return BUILD[2].get(place, place)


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
    assert used <= 0x1000, f'the code ({used} bytes) is past the zone'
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
    # mode. The hack's own records (the asleep pictures) are lost going to the original, which
    # makes those entries at their columns; an enemy made ahead in a slot is the game's.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} core hooks), '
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
