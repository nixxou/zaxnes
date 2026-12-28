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
  for the margin, 248, and makes the zone timeless (layout `$5007` bit 6): its first three
  instructions run (8 cycles) and 6 are held after it (`$5020`), the game's SEI 2: the game's
  second instruction comes on its own cycle. With every option off the game runs its own code
  alone.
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
  - The NMI's sprite DMA (`$C035`, `wide_dma`) and the play loop's head (`$C8ED`, `wide_loop`):
    while the play loop runs without its sprite build (the pause, `$98`; the game over, `$62`;
    the `$B7` path: each skips the build to `$C9A7` and the NMI copies the same page again), the
    margins' sprites stay in the page as they are, with their x high bytes and grey flags: the
    enemies stay frozen in the margins (`page_intact`: each still holding the y, tile and x the
    hack wrote). When the game writes the page itself, the high bytes are cleared before the DMA
    takes it; when the play loop stops (the continue screen, a stage's map, titles, the ending),
    the margins' sprites are hidden first (`hide_flushed`: y `$F8`) and the high bytes cleared.
    No margin sprite is ever drawn at its low x inside the 4:3 picture. The tick (`$C0E1`,
    `wide_tick`): the overclock of `no_slowdown`; OM given up after three NMIs without the build.
- **The list read ahead** (`wide_list`, after the game's build). The entries from `$9E` on whose
  x lies within the wide view (one page ahead, x low under OM) get a record (6 at most: entry,
  place, type's flags, kind and animation). The game still makes each of them at its own column
  as it does without the hack.
  - An enemy made ahead never stays in a slot of the game: the hack's `SpawnEnemy` call makes it
    in a free slot, then its 48 bytes of `$0300`-`$05FF` go to the hack's RAM (`VIRT`) and the
    slot gets back the bytes it held before: the whole of the game's RAM but the stack and the
    sprite page is kept around the call and put back (`ram_keep`/`ram_back`), SpawnEnemy's own
    effects undone. Every loop of the game over its slots,
    its free-slot searches and its counts see exactly the original's slots. The enemy is lent a
    free slot only for its draw (`list_ahead`, DrawObject) and, awake, for its run (`list_run`:
    UpdateEnemies' own code for one slot, bank 12 `$8010`, its handler's return to `$805E` caught
    by `wide_next`); the slot's bytes are put back after. Around a run the whole of the game's
    RAM but the stack and the sprite page (zero page, `$0300`-`$07FF`) is kept and put back, so
    that the handler changes nothing of the game's (its random numbers, the player, other slots):
    only the enemy's own bytes are kept. When the game's list reaches its entry the record is
    dropped and the game makes the enemy itself, as in the original. One that leaves its lent
    slot during a draw or a run is a picture again (record state 3).
  - `SpawnEnemy`'s head (`$80E4`, `wide_spawn`): the hack's own calls are told apart (`WV_LIST`).
  - Nothing is made ahead in a slot in stage 4's second section (DrawObject sends every object
    off the camera's page back or removes it there, `$EA3F`), nor while a stage bank's object
    (kind `$60`-`$9F`: bosses and scripted objects) is active, nor for an entry of such a kind
    (its own script makes and clears the slots).
- **Asleep in the margins** (`margin_freeze`, tint `margin_freeze_tint`). A list entry seen in
  the right margin does nothing until the game's own list reaches it: `UpdateEnemies`' slot test
  (it lives in the hack's RAM, above), and when `$9E` reaches its entry the game makes it itself
  (its animation from the start, facing the player). Greyed
  with the tint (the page's flag bit 0, from `WV_MD` bit 2). An asleep enemy or picture stands
  just past the 4:3 edge (the list's entries are recorded from 256 pixels on): those of its
  sprites that reach inside the 4:3 picture are left out (`WV_AH`, set at DrawObject's head), as
  the original shows nothing there until the game makes the enemy.
- **Asleep enemies take no slot** (`margin_freeze_slotless`, on): an asleep entry is a picture
  only: the game's own `DrawObject` draws its record in a free slot lent for the draw alone
  (`list_pictures`: the slot's 48 bytes of `$0300`-`$05FF` put back); no slot is held, the
  game makes the enemy at its column exactly as without the hack. Off: the entry is made asleep
  ahead of its time (`list_make`, by `SpawnEnemy`) and kept in the hack's RAM until its list
  arrives (above): the same in the game's RAM, the reserve below applying.
- **The reserve** (`margin_reserve`, on): an enemy made ahead in a slot leaves two enemy slots
  (`KEEP`) to the game: a slot is taken only with more than two free, and an asleep one is given
  back (`give_back`, a picture again, its slot's contents before) as soon as fewer are free.
  An awake enemy made ahead (freeze off) runs in a lent slot, the game's RAM put back after
  (above): it walks and acts in the margins, is never hit nor counted, and the game makes the
  enemy itself at its column. Neither it nor an asleep one shows a sprite inside the 4:3
  picture (`WV_AH`).
- **Attacks limited to 4:3** (`cody_attacks_4_3`, on): an enemy off the 4:3 screen keeps the
  game's cleared bit 7 (`$EA4D`, `wide_flag`): punches, kicks, throws and the special move miss
  it, and it hits nothing, as at the 4:3 edge in the original. Off: an awake enemy drawn in a
  margin within 256 pixels of the player keeps bit 7: hit and hitting as on the screen (the
  game's own enemies; one made ahead is never in the game's loops).
- **Generator at the edge** (`margin_edge_spawns`, on; bank 8 `$90C4`, `wide_gen`): the gangs
  sent in 16 pixels past an edge of the screen are sent 16 pixels past the objects' margin
  (x 256 + OM + 16, or -(OM + 16)), as far from the band where the game pushes them back as
  the game's.
- **CPU time.** The game's play frame is nearly full, so the hack takes none of it: its whole
  code runs in the timeless zone (layout bit 6, set at the reset and at each sprite build and
  DMA). Each hook gives back exactly the original cycles of the code it replaced, less its own
  JSR, NOPs and branches: by a charge (`$501E`, the machine runs them now) or, when the site
  takes more, a debt (`$5020`, held as long once the zone is left). Where the original's cycles
  depend on the case, the hook works them out: `wide_band` (the original's test, 8 or 11 cycles
  and its branch), `wide_spr` (16 cycles and the original's branches), `wide_dist` and
  `wide_dir` (the original's two paths), DrawObjectOffscreen (`doo_cycles`: the stage's test, the
  kinds' table scan at `$ECC3`, the clearing or the send-back). The game's own work the margins
  add runs under the explicit hold (`$501F`), and the original's cycles for what it replaced are
  charged when the hold ends: an object drawn in a margin (from its draw test, or from the band
  test of one the original sends back, to DrawObjects' next slot test, `wide_act1`-`4`, its
  end, or RedrawAndWaitFrame's `$F418`, `wide_redraw`: the loop's own cycles from DrawObject's
  return charged, `loop_tail`); the list read ahead with the game's routines it calls
  (`SetPrgBanks`, `SpawnEnemy`, `DrawObject` for the pictures and the enemies made ahead,
  UpdateEnemies' run of an awake one). An NMI or IRQ taken with the PC
  in the zone has its 7 entry cycles counted as game time by the core: no hook pays them. The
  NMI's hooks push nothing past their JSR (the NMI at the scheduler's idle runs on its stack, no
  deeper than the game's). No lines of overclock are asked for: at
  margin 0 the game runs on its own cycles, at margin 128 the margins' work costs it nothing.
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
runs on the original's cycles (its work in the timeless zone); with `no_slowdown` on it never
lags.

## 5. Checks

The probe ran the pack in Zaxnes from power-on with a played input (`probes/press3.txt`: the
title, Cody, stage 1 fought through with punches and walks; `press5.txt`: the same with Select in
play, through every stage to the ending).

- Parity, every option off, margin 0, against the original (`PATCH=0 OPTS=0`): every RAM byte
  equal at each of 24 points over 6000 frames (every 250), in the three builds; 10 points over
  3000 frames of `press2.txt`.
- The CPU time, frame by frame (the probe's CYCLOG loop, the PPU's position at the scheduler's
  idle scan `$FEBD`, at the sprite build `$C99D` and at its end `$C9A7`, each frame, against
  the original's; the core with feat/wide-new's interrupt and charge fixes), `no_slowdown` off:
  - margin 0 (`7E1`): every frame equal in the three builds (USA 6000 frames of `press5.txt`,
    Europe and Japan 6000 of `press3.txt`): the game runs on the original's cycles, its lag
    frames one for one;
  - margin 128, the generator's edge off so that the play stays the original's: equal at every
    frame while the margins hold and draw their enemies, with every way of making them: Japan
    `6E1` (asleep pictures) 5500 frames, `2E1` (asleep, made ahead: `margin_freeze_slotless`
    off) 5500, `6C1` (awake, made ahead: `margin_freeze` off) 5500; Europe `6E1` 6000 and `2E1`
    6000. The game's RAM ($14-$FF, $0300-$07FF) equal to the original's at 13 points of 3830
    frames with `2E1` and `6C1` (Japan): the enemies made ahead leave no trace in it. The play
    itself first differs after frame 5500 (an object kept alive in a margin by the wider band).
- Lag (frames in play where the NMI ran and the play loop did not), 12000 frames of
  `press3.txt`, margin 128, `no_slowdown` off:
  - edge off (`6E1`, `2E1`, `6C1`): Europe the original's 6 frames in play exactly (3400, 3681,
    7628, 7760, 8192, 8588); Japan the original's 3831 and 7354 and more only after the play has
    changed (6649; with an enemy made ahead 10173 and a transition at 11678 the original does not
    reach); USA 49, the stage's opening only, as the original until its play changed (frames
    4000-6000: the original loses a life, its 28 lag frames at 11973 are a transition the pack
    does not reach);
  - edge on (`7E1`, `3E1`, `7C1`: the gangs come from farther, the fights change from frame
    3600): Europe 5 in play (3400, 7628 kept; 7452, 7680, 7972), Japan 7354 kept, 4535 in place
    of 3831, USA none;
  - with the timeless zone the hack's own work takes no game time at all, so a lag frame of the
    pack is the game's own work on its play: where the play is the original's, the frames are.
- The decoder: pictures at margin 128 of every stage's sections (the level-select tour): the
  streets, the subway, the harbour, the factory and the last stage continuous across both
  margins, the boss rooms' single page empty past their end; the status bars and the maps
  between stages with empty margins.
- The objects: list entries born at the same frames as in the original (dx 255, the spawn
  window's); asleep grey pictures in the right margin from about frame 1980; with slotless off
  the entries made ahead asleep, grey, in the margin; with freeze off made ahead awake, walking
  in the margin, the game making each at its column. The
  generator's gangs born at dx 404 / -144 with the edge option (272 / -16 without).
- The pause, the game over, the continue screen and the section changes (margin 128): Start at
  frames 3201-3203 and 3401-3403 of `press3.txt` (`7E1`): the pictures of 3205 to 3395 are equal
  pixel for pixel, the margin enemies frozen in the margins (21 margin sprites with their high
  bytes at each DMA), none inside the 4:3 picture; lives and health set to 0 / 1 at frame 3150
  (`6E1`): the 4:3 picture of the game over's frames equal to the pack's at margin 0 but for
  the masked left column (the decoder's) and an enemy kept alive in the margin stepping in, the
  continue screen's equal; `press5.txt` with Select (`6F1`): frames 1590-9000 every 10-20, the
  4:3 picture equal to margin 0's through two section changes.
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
- Savestates: a state of the original (frame 3000) loaded with the pack: every frame of 1500
  equal to the original's from it at margin 0 (`7E1`; its first NMI makes the zone timeless, the
  cycles it ran before given back: 10 by `wide_dma`'s debt before the DMA, which a debt does not
  hold, 6 by the tick's) and at margin 128 (`6E1`); a state of the pack (margin 0, `7E1`)
  loaded without the pack: every frame equal to the original's; a state of the pack with
  `no_slowdown` (margin 128, `7E5`) loaded without it: `$5006` reads 0 at every frame (the core
  ends the overclock at the idle scan, so no state holds one), the game runs on.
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
  bytes and in the sound and text banks. The same code, cycles given back as in the USA's.
- **Japan**: the same code and RAM; the play loop and the object drawer of the fixed banks sit 29
  bytes lower (`$C99D` at `$C980`, `$C93B` at `$C91E`, `$C94E` at `$C931`, `$E9FE` at `$E9E1`,
  `$EA24` at `$EA07`, `$EA4D` at `$EA30`, `$EACC` at `$EAAF`, `$EB6C` at `$EB4F`, `$EC81` at
  `$EC64`, DrawObjects' slot tests `$E9BE`/`$E9C7`/`$E9DA`/`$E9EF` at `$E9A1`/`$E9AA`/`$E9BD`/`$E9D2`, the kinds' table `$ECC3` at `$ECA6`; the checked places with them; the NMI's and `$F418` at the same places); the bytes that differ are those routines' addresses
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
; reset (and makes the zone timeless there); every per-frame hook belongs to its option's
; component (margin_enemies for the margins' objects, the aids' own), so that with every option
; off the game runs its own code on its own cycles.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the high bytes kept per sprite page; bit 6: the zone timeless
LAYOUT          = $60
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code until cleared
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once the zone is left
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
; The CPU time. The zone's code runs held (the zone timeless, $5007 bit 6, set at the reset and
; kept by the margins' component): the machine (the PPU, the APU) stands still while the CPU runs
; it, so the hack's own work takes none of the game's time. A hook site's own JSR (and its NOPs or branches) runs in the
; game's time: each path gives back the cycles of the game's code it replaces, less those, with a
; charge ($501E: the machine runs them now) or a debt ($5020: the machine held as long once the
; zone is left), as the original's path for the same values would take. The game's own work the
; margins add runs held too ($501F, an explicit hold, until the hack's next hook): a margin
; object's draw, an enemy made ahead (its handler, its draw), the game's routines the hack calls
; for the margins (SpawnEnemy, a bank switch, a picture's DrawObject); at its end the hack charges
; the original's cycles for what the hold covered (the original's own path there). No overclock is
; asked for with no_slowdown off.
.ifdef JAPAN
DOO_TABLE       = $ECA6         ; DrawObjectOffscreen's kinds (the USA's $ECC3, 29 bytes lower)
.else
DOO_TABLE       = $ECC3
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
ENEMY_SLOT      = $EF           ; UpdateEnemies' slot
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
UPDATE_SLOT     = $8010         ; bank 12: UpdateEnemies' run of slot X past its slot test
SPAWN_ENEMY     = $80E4         ; bank 8: the list entry Y made from $00-$03 (x, page, y, y page)
PPUSTATUS       = $2002
OAM_ADDR        = $2003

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
; The hold of the game's work the margins add (see the CPU time).
WV_HOLD         = EXT + $2C0    ; 1: the explicit hold is on
WV_HVL          = EXT + $2C1    ; the original's cycles for what it covers, charged at its end
WV_HVH          = EXT + $2C2
WV_SITE         = EXT + $2C3    ; DrawObjects' place (1-4) of the object being drawn, 0 none
WV_TL           = EXT + $2C4    ; charge_t's cycles
WV_TH           = EXT + $2C5
WV_HX           = EXT + $2C6    ; hold_charge's X
WV_BX           = EXT + $2C7    ; wide_band's X
WV_CY           = EXT + $2C8    ; wide_band: the borrow (1 to the right)
WV_OK           = EXT + $2C9    ; wide_band: 1 when the original sends the object back
WV_AH           = EXT + $2CB    ; non-zero: the object being drawn is asleep (wide_obj)
WV_VRUN         = EXT + $2CC    ; 1: an awake enemy made ahead run by the hack (wide_next returns)
WV_EVY          = EXT + $2CD    ; the copies' Y
WV_SLOT         = EXT + $2CE    ; the slot lent
WV_EF           = EXT + $2D0    ; UpdateEnemies' slot kept
WV_LATE         = EXT + $2D3    ; wide_dma's debt left to the tick
WV_VDRAW        = EXT + $2D2    ; 1: list_ahead draws an enemy made ahead
WV_VX           = EXT + $2D1    ; the copies' X
REC_SLP         = EXT + $2D8    ; a record made ahead: $80 asleep, 0 awake (6)
VIRT0           = EXT + $800    ; the enemies made ahead, kept here, never in the game's slots:
VIRT1           = EXT + $900    ; record r's byte of table $0300 + 16 n at VIRTp + 16 n + r
VIRT2           = EXT + $A00
SNAP0           = EXT + $B00    ; $0300-$05FF before the hack's SpawnEnemy, a slot lent
SNAP1           = EXT + $C00
SNAP2           = EXT + $D00
ZSAVE           = EXT + $420    ; the zero page kept over list_run's run of an enemy (256)
HSAVE0          = EXT + $E00    ; $0600-$07FF kept over the run
HSAVE1          = EXT + $F00
WV_LIST         = EXT + $2CA    ; 1: wide_list's hold over all its work (the others' holds left to it)
WV_LOOP         = EXT + $2CF    ; 1: the play loop ran since the last NMI
; The margins' sprites of this frame (BUF_MAX): y, tile, attributes, x, x high, flags.
BUF_Y           = EXT + $300
BUF_T           = EXT + $330
BUF_A           = EXT + $360
BUF_X           = EXT + $390
BUF_H           = EXT + $3C0
BUF_F           = EXT + $3F0

; The machine runs n more cycles now / stays held n cycles once the zone is left (A and P kept).
.macro CHARGE n
    PHP
    PHA
    LDA      #(n)
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
.macro DEBT n
    PHP
    PHA
    LDA      #(n)
    STA      WIDE_DEBT
    PLA
    PLP
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core: the reset (the vector, in place of $FE00, the game's SEI): the margin asked for, the
; decoder's, whatever the options. The zone made timeless first: its SEI, LDA # and STA run (8
; cycles), 6 held after the zone (the game's SEI 2); the rest takes no game time, the game's next
; instruction on its own cycle.
wide_boot:
    SEI
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #6
    STA      WIDE_DEBT
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_NEXT

; ---------------------------------------------------------------------------------------------
; margin_enemies. The NMI's tick ($C0E1, in place of LDX #$FF / STX $90, 5 cycles; the site's JSR
; 6 and its NOP 2): the overclock, 255 with no_slowdown, else none (the hack's work takes no game
; time). Out of the play loop's build for four NMIs the objects' margin is given up. X is $FF on
; the way out, as the game's (A the game's does not keep either). Nothing pushed here past the
; site's JSR: the NMI taken at the scheduler's idle runs on its stack, no deeper than the game's.
; (An NMI or IRQ taken with the PC in the zone: the core counts its 7 entry cycles as game time.)
wide_tick:
    BIT      WIDE_LAYOUT            ; the zone not yet timeless: as wide_dma's (the lag path skips it)
    BVS      :+
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #3 + 12
    BNE      :++
:   LDA      #3                     ; DEBT 3 (no stack), and what wide_dma left
    CLC
    ADC      WV_LATE
:   STA      WIDE_DEBT
    LDA      #$00
    STA      WV_LATE
    LDA      WV_HOLD                ; a hold left on (a handler that did not come back): ended
    BEQ      :+
    LDA      #$00
    STA      WIDE_HOLD
    STA      WV_HOLD
    STA      WV_HVL
    STA      WV_HVH
:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      :+
    LDA      #$FF
:   STA      WIDE_OVERCLOCK
    LDA      WV_PLAY
    CMP      #4
    BCS      @out
    INC      WV_PLAY
    CMP      #3
    BNE      @out
    LDA      #$00
    STA      WV_OM
@out:
    LDX      #$FF
    STX      NMI_TICK
    RTS

; The play loop's head ($C8ED, in place of LDA $30 / CMP #$09, the flags kept; 5 cycles, the
; site's JSR 6 and its NOP 2): the loop runs this frame (in play, paused, at the game over).
wide_loop:
    DEBT     3
    LDA      #$01
    STA      WV_LOOP
    LDA      GAME_ACTION
    CMP      #$09
    RTS

; The NMI's sprite DMA ($C035, in place of LDA #$00 / STA $2003, 6 cycles; the site's JSR 6 and
; its NOPs 4): the zone made timeless; the margins' sprites of the page wide_flush wrote, when no
; sprite build ran since the last NMI. Kept as they are, high bytes and all, while the page stays
; the same (the pause, the game over, $B7: the enemies stay in the margins); their high bytes
; cleared before the DMA takes them when the game has written the page itself; hidden and cleared
; when the play loop has stopped (the game leaves play).
wide_dma:
    BIT      WIDE_LAYOUT            ; the zone not yet timeless (a state of the original loaded):
    BVS      :+                     ; BIT 4, BVS untaken 2, LDA # / STA 6 run in the game's time, given
    LDA      #LAYOUT                ; back with the debt: 10 before the DMA (the cycles up to its
    STA      WIDE_LAYOUT            ; STA $4014; a debt does not hold the DMA), the other 6 at the
    LDA      #6                     ; tick
    STA      WV_LATE
    LDA      #10
    BNE      :++
:   LDA      #4                     ; DEBT 4 (A is 0 on the way out, as the game's)
:   STA      WIDE_DEBT
    LDA      WV_PLAY                ; the page built by the play loop since the last NMI: its own
    BEQ      @done
    LDA      WV_FS
    CMP      WV_FE
    BEQ      @done
    LDA      WV_LOOP
    BEQ      @leave
    JSR      page_intact
    BCS      @done
    LDA      #$02                   ; the game's own sprites now: no high bytes of the margins
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_FS
    STA      WV_FE
    BEQ      @done
@leave:
    JSR      hide_flushed
    LDA      #$02
    STA      WIDE_PAGE
@done:
    LDA      #$00
    STA      WV_LOOP
    STA      OAM_ADDR
    RTS

; ---------------------------------------------------------------------------------------------
; The explicit hold of the game's work the margins add (see the CPU time).

; The hold set: the game's code runs held until hold_end or hold_charge (A, X, Y, P kept).
hold_on:
    PHP
    PHA
    LDA      WV_LIST
    BNE      :+
    LDA      #$01
    STA      WIDE_HOLD
    STA      WV_HOLD
:   PLA
    PLP
    RTS

; The hold ended, nothing charged (A, X, Y, P kept).
hold_end:
    PHP
    PHA
    LDA      WV_LIST
    BNE      :+
    LDA      WV_HOLD
    BEQ      :+
    LDA      #$00
    STA      WIDE_HOLD
    STA      WV_HOLD
    STA      WV_HVL
    STA      WV_HVH
:   PLA
    PLP
    RTS

; The hold ended, the machine run the original's cycles for what it covered: WV_HV plus A
; (X, Y kept). Carry set when a hold was on.
hold_charge:
    STX      WV_HX
    LDX      WV_LIST
    BNE      @none
    LDX      WV_HOLD
    BEQ      @none
    LDX      #$00
    STX      WIDE_HOLD
    STX      WV_HOLD
    CLC
    ADC      WV_HVL
    STA      WV_TL
    LDA      WV_HVH
    ADC      #$00
    STA      WV_TH
    STX      WV_HVL
    STX      WV_HVH
@loop:
    LDA      WV_TH
    BEQ      @last
    LDA      #$FF
    STA      WIDE_CHARGE
    LDA      WV_TL
    SEC
    SBC      #$FF
    STA      WV_TL
    BCS      @loop
    DEC      WV_TH
    JMP      @loop
@last:
    LDA      WV_TL
    BEQ      :+
    STA      WIDE_CHARGE
:   LDX      WV_HX
    SEC
    RTS
@none:
    LDX      WV_HX
    CLC
    RTS

; The cycles of DrawObjects' loop from DrawObject's return to its next place (WV_SITE to A, 1-4;
; 5: its end, the RTS included): the original's, which a hold over the drawing has covered.
loop_tail:
    STA      WV_TL
    LDA      WV_SITE
    CMP      #$01                   ; $E9C3 to $E9C7: DEX
    BNE      :+
    LDA      #2
    RTS
:   CMP      #$02                   ; $E9CC: INC / LDA / LSR / BCS, LDX / STX to $E9DA or $E9EF
    BNE      :++
    LDA      WV_TL
    CMP      #$04
    BEQ      :+
    LDA      #17
    RTS
:   LDA      #18
    RTS
:   CMP      #$03                   ; $E9DF: INC / LDX / CPX / BNE, or its RTS
    BNE      :++
    LDA      WV_TL
    CMP      #$05
    BEQ      :+
    LDA      #13
    RTS
:   LDA      #18
    RTS
:   CMP      #$04                   ; $E9F4: DEC / LDX / BPL, or its RTS
    BNE      :++
    LDA      WV_TL
    CMP      #$05
    BEQ      :+
    LDA      #11
    RTS
:   LDA      #16
    RTS
:   LDA      #0
    RTS

; DrawObjects' tests of a slot ($E9BE, $E9C7, $E9DA, $E9EF, in place of LDA $0300,X before their
; BPL; 4 cycles, the site's JSR 6): a hold over the last object's drawing ended (its original
; cycles, the loop's and this LDA charged).
wide_act1:
    LDA      #$01
    BNE      wide_act
wide_act2:
    LDA      #$02
    BNE      wide_act
wide_act3:
    LDA      #$03
    BNE      wide_act
wide_act4:
    LDA      #$04
wide_act:
    STA      WV_K
    LDA      WV_HOLD
    BEQ      @paid
    LDA      WV_K
    JSR      loop_tail
    CLC
    ADC      #4
    JSR      hold_charge
    JMP      @test
@paid:
    DEBT     2
@test:
    LDA      OBJ_ACTIVE,X
    BPL      @rts
    LDA      WV_K
    STA      WV_SITE
    LDA      OBJ_ACTIVE,X
@rts:
    RTS
; Carry set when every margin sprite wide_flush wrote in the page still holds its y, tile and x.
page_intact:
    LDX      WV_FS
    LDY      WV_ROT
@next:
    LDA      OAM,X
    CMP      BUF_Y,Y
    BNE      @changed
    LDA      OAM + 1,X
    CMP      BUF_T,Y
    BNE      @changed
    LDA      OAM + 3,X
    CMP      BUF_X,Y
    BNE      @changed
    INX
    INX
    INX
    INX
    CPX      WV_FE
    BEQ      @same
    INY
    CPY      WV_N
    BCC      @next
    LDY      #$00
    BEQ      @next
@same:
    SEC
    RTS
@changed:
    CLC
    RTS

; The margins' sprites wide_flush wrote in the page (WV_FS up to WV_FE) hidden (y $F8), each one
; still holding the tile and x it wrote: a page the game built since keeps its own sprites.
hide_flushed:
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
    RTS

; The play loop's sprite build ($C99D, in place of LDA #$04 / STA $97 / JSR $C31D / JSR $E9BC,
; then JMP $C9A7): the frame's settings, the game's build, then the margins' objects.
wide_draw:
    CHARGE   8                      ; LDA # / STA zp / JSR / JSR 17; the site's JSR 6 and JMP 3
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #LAYOUT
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
    LDA      WV_HOLD                ; a hold over the last object's drawing: its original cycles
    BEQ      :+                     ; and those of the loop's end, its RTS
    LDA      #$05
    JSR      loop_tail
    JSR      hold_charge
:   LDA      #$00
    STA      WV_SITE
    LDA      WV_OM
    BEQ      @done
    JSR      hold_on                ; the list's work and the game's code it calls: the margins'
    LDA      #$01                   ; work, held whole
    STA      WV_LIST
    JSR      wide_list
    LDA      #$00
    STA      WV_LIST
    JSR      hold_end
    JSR      wide_flush
@done:
    RTS

; RedrawAndWaitFrame's end of its DrawObjects ($F418, in place of LDA #$00 / STA $9A, 5 cycles; the
; site's JSR 6 and its NOP 2): a hold over the last object's drawing ended before its wait for the
; frame, its original cycles charged.
wide_redraw:
    LDA      WV_HOLD
    BEQ      @paid
    LDA      #$05
    JSR      loop_tail
    CLC
    ADC      #3                     ; this site held: the original's LDA / STA less the NOP
    JSR      hold_charge
    JMP      @done
@paid:
    DEBT     3
@done:
    LDA      #$00
    STA      WV_SITE
    STA      NMI_SKIP
    RTS

; DrawObject's head ($E9FE, in place of LDA $0560,X / AND #$10, the Z the game tests): the object
; drawn on the screen until wide_band finds it in a margin.
wide_obj:
    DEBT     4                      ; LDA abs,X / AND # 6; the site's JSR 6 and its NOPs 4
    LDA      #$00
    STA      WV_MD
    LDA      WV_ESLP,X              ; asleep (a picture, or an enemy made ahead asleep):
    ORA      WV_PIC                 ; none of its sprites inside the 4:3 picture, where the
    ORA      WV_VDRAW               ; (or an enemy made ahead, awake too)
    STA      WV_AH                  ; original has nothing until the game makes it
    LDA      OBJ_FLAGS,X
    AND      #$10
    STA      WV_SCR
    RTS

; DrawObject's test of an object on another page than the camera ($EA24): A the page difference,
; the carry its borrow (set: right). Carry out set: past the band (the game's $EA30 pushes it back
; or removes it); clear: within it (the game's $EA34: animated, not drawn). With the objects'
; margin, the band is the game's 104 pixels plus the margin, and an object within the margin plus
; 32 pixels is drawn there (WV_MD). The game's code here (LDA zp / BCS / [EOR / ADC] / CMP / BCC:
; 11 or 10 cycles to the right, 14 or 13 to the left, kept or sent back) is given back, less the
; site's (JSR, then BCC taken 9, or BCC / BCS 11); an object the original sends back and the hack
; keeps is held, the original's send-back charged at the hold's end.
wide_band:
    STX      WV_BX
    STA      WV_DXH
    LDA      #$00
    ROL                             ; the borrow: 1 to the right
    STA      WV_CY
    LDA      SPRITE_X               ; the original's test
    LDX      WV_CY
    BNE      :+
    EOR      #$FF
    CLC
    ADC      #$01
:   CMP      #BAND
    LDA      #$00
    ROL
    STA      WV_OK                  ; 1: the original sends it back
    LDX      WV_BX                  ; (DrawObject's X)
    LDA      WV_OM
    BNE      @wide
    LDA      WV_OK
    LSR                             ; the game's result
    JMP      @paid
@wide:
    LDA      WV_DXH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BEQ      @left
    LDA      WV_OK                  ; two pages or more away: the game's test of the low byte
    LSR
    JMP      @paid
@far:
    SEC
    JMP      @paid
@right:
    LDA      SPRITE_X
    CMP      WV_BAND
    BCS      @far
    CMP      WV_DRAWB
    BCC      @draw
@keep:
    CLC
    JMP      @paid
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
    JMP      @paid
@asleep:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @keep
    LDA      #$05
    STA      WV_MD
    CLC
@paid:
    ; the carry: the hack's result. Given back: the original's cycles less the site's.
    PHP
    LDA      WV_HOLD
    BNE      @held
    LDA      WV_CY                  ; the original: 8 to the right, 11 to the left, then BCC
    BEQ      :+
    LDA      #8
    BNE      :++
:   LDA      #11
:   LDX      WV_OK
    BNE      :+
    CLC                             ; BCC taken: kept, 3
    ADC      #3
    BNE      :++
:   CLC                             ; not taken: sent back, 2
    ADC      #2
:   STA      WV_T
    PLP
    PHP
    BCS      @site_far
    LDA      WV_T                   ; the hack keeps: JSR 6, BCC taken 3
    SEC
    SBC      #9
    BEQ      :+
    STA      WIDE_CHARGE
:   LDA      WV_OK                  ; the original sends it back: the hack's keeping held
    BEQ      @held
    JSR      hold_on
    LDX      WV_BX
    JSR      doo_cycles             ; the original's JSR $EA30 6, DrawObjectOffscreen, RTS 6
    CLC
    ADC      #12
    STA      WV_HVL
    LDA      WV_TH
    ADC      #$00
    STA      WV_HVH
    JMP      @held
@site_far:
    LDA      WV_T                   ; the hack sends it back too: JSR 6, BCC 2, BCS taken 3
    SEC
    SBC      #11
    BEQ      @held
    BCC      :+
    STA      WIDE_CHARGE
    BCS      @held
:   EOR      #$FF                   ; (never more than the original's)
    ADC      #$01
    STA      WIDE_DEBT
@held:
    LDX      WV_BX
    LDA      SPRITE_X
    PLP
    RTS

; The cycles of the original's DrawObjectOffscreen ($EC33) for object X (WV_I), from its first
; instruction to its RTS, in A (low) and WV_TH (high): the stage's test, the kinds' table scan
; ($ECC3), then the object cleared ($EC81) or sent back 16 pixels.
doo_cycles:
    LDA      #$00
    STA      WV_TH
    LDA      STAGE
    CMP      #$03
    BEQ      :+
    LDA      #8                     ; LDA / CMP / BNE taken
    BNE      @scan
:   LDA      SECTION
    CMP      #$01
    BEQ      :+
    LDA      #15                    ; and LDA / CMP / BNE taken
    BNE      @scan
:   LDA      #129                   ; and LDA / CMP / BNE / BEQ taken, then the clearing (112)
    RTS
@scan:
    CLC
    ADC      #2                     ; LDY #
    STA      WV_TL
    LDY      #$00
@entry:
    LDA      DOO_TABLE,Y
    CMP      OBJ_KIND,X
    BEQ      @match
    CMP      #$FF
    BEQ      @end
    LDA      WV_TL                  ; LDA / CMP / BEQ / CMP / BEQ / INY / BNE 19
    CLC
    ADC      #19
    STA      WV_TL
    BCC      :+
    INC      WV_TH
:   INY
    BNE      @entry
@match:
    LDA      WV_TL                  ; LDA / CMP / BEQ taken 11, the clearing 112
    CLC
    ADC      #123
    JMP      @add
@end:
    LDA      WV_DXH                 ; LDA / CMP / BEQ / CMP / BEQ taken 15, the send-back 43 (left)
    BMI      :+                     ; or 44 (right)
    LDA      #59
    BNE      :++
:   LDA      #58
:   CLC
    ADC      WV_TL
@add:
    BCC      :+
    INC      WV_TH
:   RTS

; DrawObject's flag for an object off the screen ($EA4D, in place of LDA $0560,X / AND #$7F /
; STA $0560,X): bit 7 (on the screen: hit, hits) cleared, as the game's, but for an awake
; object in a margin while the attacks reach the margins.
wide_flag:
    DEBT     5                      ; LDA abs,X / AND # / STA abs,X 11; the site's JSR 6 and its NOPs 10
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
    BMI      @paid
    LDA      WV_MD
    LSR
    BCC      @paid
    LDA      WV_HOLD                ; drawn in a margin: its drawing is the margins' work, held;
    BNE      :+                     ; the original's BPL taken 3 and RTS 6, less this site's 2 over
    JSR      hold_on                ; its LDA, charged at the hold's end
    LDA      #7
    STA      WV_HVL
    LDA      #$00
    STA      WV_HVH
:   LDA      #$80
    RTS
@paid:
    DEBT     2                      ; LDA abs,X 4; the site's JSR 6
    LDA      OBJ_FLAGS,X
    BMI      :+
    LDA      #$00
:   RTS

; A sprite's x (DrawObject $EB6C, in place of LDA $13 / CLC / ADC $01 / STA $0203,X and its
; tests; then BCS $EB8C, the sprite left out, or JMP $EB7E, kept): carry clear when it is in the
; sprite page at its x; set when it is left out of the page (past the screen, or kept for a
; margin). X the page's entry, Y the frame list's index: both kept.
wide_spr:
    JSR      spr_body
    PHP
    LDA      WV_HOLD                ; a margin object's sprite: held (the margins' work)
    BNE      @held
    LDA      SPRITE_X               ; the original's 18 bytes: 16 cycles, then BMI / BCC / BCS:
    CLC                             ; kept 5, sent off 7 (positive), kept 5, off 6 (negative)
    ADC      ptr01
    LDA      #$00
    ROL
    STA      WV_T
    LDA      ptr01
    BMI      :++
    LDA      WV_T
    BNE      :+
    LDA      #21
    BNE      @orig
:   LDA      #23
    BNE      @orig
:   LDA      WV_T
    BEQ      :+
    LDA      #21
    BNE      @orig
:   LDA      #22
@orig:
    PLP
    PHP
    BCS      :+
    SEC                             ; the site: JSR 6, BCS 2, JMP 3
    SBC      #11
    JMP      @give
:   SEC                             ; JSR 6, BCS taken 3
    SBC      #9
@give:
    STA      WIDE_CHARGE
@held:
    PLP
    RTS

spr_body:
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
    LDA      WV_AH                  ; an asleep one's sprite inside the 4:3 picture: left out
    BNE      @out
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
; them at its own column as it does without the hack: an enemy made ahead lives in the hack's
; RAM, never in the game's slots, and the record is dropped when the game's next entry ($9E)
; reaches it.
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
    JSR      list_run
    JSR      list_pictures
    JSR      list_ahead
    LDA      WV_B8
    STA      PRG_8000
    LDA      WV_BA
    STA      PRG_A000
    JMP      SET_BANKS

; The records. An enemy made ahead lives in the hack's RAM (VIRT), never in a slot of the game:
; every loop of the game over its slots sees what it sees without the hack. It is lent a free slot
; only for its run (list_run) and its draw (list_ahead), the slot's bytes put back after. When the
; game's list reaches its entry, the game makes the enemy itself as in the original and the record
; is dropped.
list_slots:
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
    BEQ      *+5
    JMP      @next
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
    JSR      ram_keep               ; the game's RAM kept: SpawnEnemy's own effects undone after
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
    JSR      ram_back
    JMP      @next
@made:
    STY      WV_SLOT
    JSR      slot_to_virt           ; the enemy into the hack's RAM, the game's RAM as it was
    JSR      ram_back
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$80
:   STA      REC_SLP,X
    LDA      #$02
    STA      REC_ST,X
@next:
    DEX
    BMI      @done
    JMP      @rec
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
    LDX      #REC_MAX - 1
:   LDA      REC_ST,X
    CMP      #$02
    BNE      :+
    LDA      REC_SLP,X
    BPL      :+
    LDA      #$01
    STA      REC_ST,X
    BNE      @done
:   DEX
    BPL      :--
@done:
    LDX      WV_R
    RTS

; The asleep pictures (margin_freeze): each record not in a slot drawn by the game's own
; DrawObject in a free slot lent for the draw, its bytes put back.
list_pictures:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      *+5
    JMP      @done
    LDA      #REC_MAX - 1
    STA      WV_R
@rec:
    LDX      WV_R
    LDA      REC_ST,X               ; 1 or 3: a picture
    LSR
    BCS      *+5
    JMP      @next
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
    STY      WV_SLOT                ; its 48 bytes kept, put back after the draw
    JSR      slot_to_snap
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
    JSR      snap_to_slot
@next:
    DEC      WV_R
    BMI      *+5
    JMP      @rec
@done:
    RTS

; The awake enemies made ahead (margin_freeze off) run by UpdateEnemies' own code for a slot
; (bank 12 $8010, after its slot test), in a free slot lent for the run, X and $EF that slot; the
; handler's return to $805E comes back here (wide_next). Its bytes back to VIRT after, the slot's
; put back. One that has left its slot (beaten, removed) is a picture again, never made ahead.
list_run:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @done
    LDA      #REC_MAX - 1
    STA      WV_R
@rec:
    LDX      WV_R
    LDA      REC_ST,X
    CMP      #$02
    BNE      @next
    LDA      REC_SLP,X
    BMI      @next
    JSR      ram_keep               ; the game's RAM as it is: put back after the run, so that the
    JSR      lend_slot              ; run changes nothing of the game's but the enemy's own bytes
    BCS      @done
    LDA      #$0C                   ; UpdateEnemies' bank at $8000
    STA      PRG_8000
    JSR      SET_BANKS
    LDX      WV_SLOT
    STX      ENEMY_SLOT
    LDA      #$01
    STA      WV_VRUN
    JSR      UPDATE_SLOT
    LDA      #$00
    STA      WV_VRUN
    LDX      WV_R
    LDY      WV_SLOT
    LDA      OBJ_ACTIVE,Y
    BMI      :+
    LDA      #$03                   ; gone from its slot: a picture, never made ahead
    STA      REC_ST,X
:   JSR      slot_to_virt
    JSR      ram_back
@next:
    DEC      WV_R
    BPL      @rec
@done:
    LDA      #$08                   ; the list's banks again
    STA      PRG_8000
    LDA      WV_BA
    STA      PRG_A000
    JMP      SET_BANKS

; The game's RAM but the stack and the sprite page kept (zero page, $0300-$07FF) and put back.
; X, Y kept.
ram_keep:
    JSR      snapshot
    STY      WV_EVY
    LDY      #$00
:   LDA      $0000,Y
    STA      ZSAVE,Y
    LDA      $0600,Y
    STA      HSAVE0,Y
    LDA      $0700,Y
    STA      HSAVE1,Y
    INY
    BNE      :-
    LDY      WV_EVY
    RTS
ram_back:
    STY      WV_EVY
    LDY      #$00
:   LDA      SNAP0,Y
    STA      $0300,Y
    LDA      SNAP1,Y
    STA      $0400,Y
    LDA      SNAP2,Y
    STA      $0500,Y
    LDA      HSAVE0,Y
    STA      $0600,Y
    LDA      HSAVE1,Y
    STA      $0700,Y
    INY
    BNE      :-
:   LDA      ZSAVE,Y                ; (ZSAVE,Y read before $0000,Y is written: Y kept below)
    STA      $0000,Y
    INY
    BNE      :-
    LDY      WV_EVY
    RTS

; The enemies made ahead drawn by the game's DrawObject in a free slot lent for the draw.
list_ahead:
    LDA      #REC_MAX - 1
    STA      WV_R
@rec:
    LDX      WV_R
    LDA      REC_ST,X
    CMP      #$02
    BNE      @next
    JSR      lend_slot
    BCS      @done
    LDX      WV_R
    LDY      WV_SLOT
    LDA      REC_SLP,X              ; asleep: the tint, and no sprite inside the 4:3 picture
    STA      WV_ESLP,Y
    LDA      #$01
    STA      WV_VDRAW
    LDX      WV_SLOT
    JSR      DRAW_OBJECT
    LDX      WV_SLOT
    LDA      #$00
    STA      WV_ESLP,X
    STA      WV_VDRAW
    LDX      WV_R
    LDY      WV_SLOT
    LDA      OBJ_ACTIVE,Y
    BMI      :+
    LDA      #$03                   ; removed by its draw: a picture, never made ahead
    STA      REC_ST,X
:   JSR      slot_to_virt
    JSR      snap_to_slot
@next:
    DEC      WV_R
    BPL      @rec
@done:
    RTS

; A free slot lent to record X (WV_R): its bytes kept (SNAP), the record's put in it. Carry set
; when no slot is free.
lend_slot:
    LDY      #$0D
:   LDA      OBJ_ACTIVE,Y
    BPL      :+
    DEY
    CPY      #$02
    BNE      :-
    SEC
    RTS
:   STY      WV_SLOT
    JSR      slot_to_snap
    LDX      WV_R
    JSR      virt_to_slot
    CLC
    RTS

; UpdateEnemies' next slot (bank 12, $805E, in place of INC $EF / LDX $EF, 8 cycles; the site's JSR
; 6 and its NOP 2, so nothing to give back): in list_run's run of an awake enemy made ahead, the
; handler's return goes back to list_run.
wide_next:
    LDA      WV_VRUN
    BEQ      :+
    PLA                             ; the handler of an enemy made ahead: back to list_run
    PLA
    RTS
:   INC      ENEMY_SLOT
    LDX      ENEMY_SLOT
    RTS

; The copies of a slot's bytes of $0300-$05FF (table n's at $0300 + 16 n + slot). X, Y kept.
; Slot WV_SLOT to SNAP and back.
slot_to_snap:
    STY      WV_EVY
    LDY      WV_SLOT
:   LDA      $0300,Y
    STA      SNAP0,Y
    LDA      $0400,Y
    STA      SNAP1,Y
    LDA      $0500,Y
    STA      SNAP2,Y
    TYA
    CLC
    ADC      #16
    TAY
    BCC      :-
    LDY      WV_EVY
    RTS
snap_to_slot:
    STY      WV_EVY
    LDY      WV_SLOT
:   LDA      SNAP0,Y
    STA      $0300,Y
    LDA      SNAP1,Y
    STA      $0400,Y
    LDA      SNAP2,Y
    STA      $0500,Y
    TYA
    CLC
    ADC      #16
    TAY
    BCC      :-
    LDY      WV_EVY
    RTS
; Slot WV_SLOT to record X's VIRT and back.
slot_to_virt:
    STY      WV_EVY
    STX      WV_VX
    LDY      WV_SLOT
:   LDA      $0300,Y
    STA      VIRT0,X
    LDA      $0400,Y
    STA      VIRT1,X
    LDA      $0500,Y
    STA      VIRT2,X
    TXA
    CLC
    ADC      #16
    TAX
    TYA
    ADC      #16
    TAY
    BCC      :-
    LDX      WV_VX
    LDY      WV_EVY
    RTS
virt_to_slot:
    STY      WV_EVY
    STX      WV_VX
    LDY      WV_SLOT
:   LDA      VIRT0,X
    STA      $0300,Y
    LDA      VIRT1,X
    STA      $0400,Y
    LDA      VIRT2,X
    STA      $0500,Y
    TXA
    CLC
    ADC      #16
    TAX
    TYA
    ADC      #16
    TAY
    BCC      :-
    LDX      WV_VX
    LDY      WV_EVY
    RTS

; $0300-$05FF kept before the hack's SpawnEnemy (X, Y kept).
snapshot:
    STY      WV_EVY
    LDY      #$00
:   LDA      $0300,Y
    STA      SNAP0,Y
    LDA      $0400,Y
    STA      SNAP1,Y
    LDA      $0500,Y
    STA      SNAP2,Y
    INY
    BNE      :-
    LDY      WV_EVY
    RTS

; SpawnEnemy's head (bank 8, $80E4, in place of LDX #$0D / TYA): an entry beaten in a margin before
; its column is not made again there.
wide_spawn:
    DEBT     2                      ; LDX # / TYA 4; the site's JSR 6
    LDA      WV_LIST                ; the hack's own call
    BNE      @go
    CPY      #$20
    BCS      @go
    LDA      WV_DONE,Y
    BEQ      :+
    PLA
    PLA
    RTS
:
@go:
    LDX      #$0D
    TYA
    RTS

; DistanceXToPlayer ($F374, JMP here): |player - object| and the carry of its sign, the game's
; for distances within 256 pixels; with the objects' margin, a distance past them is 255, never
; the low byte of the difference (an enemy in a margin farther than 255 pixels from the player).
wide_dist:
    JSR      dist_body
    PHP
    PHA
    LDA      #31                    ; the original's 34 (BCS taken) or 39, its first LDA the
    BCS      :+                     ; site's JMP 3
    LDA      #36
:   STA      WIDE_CHARGE
    PLA
    PLP
    RTS

dist_body:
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
    JSR      dist_body
    PHP
    PHA
    LDA      #19                    ; the original's 28 (BCS taken) or 35, the site's JSR 6 and
    BCS      :+                     ; JMP 3
    LDA      #26
:   STA      WIDE_CHARGE
    PLA
    PLP
    BCS      :+
    INY
    INY
:   RTS

; ---------------------------------------------------------------------------------------------
; margin_edge_spawns. The generator's x page (bank 8, $90C4, in place of STA $0380,Y): an enemy
; made 16 pixels past an edge of the screen is made past the edge of the objects' margin, as far
; from the band where the game pushes it back (104 + OM) as the game's.
wide_gen:
    DEBT     1                      ; STA abs,Y 5; the site's JSR 6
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
    DEBT     2                      ; LDA zp / STA zp 6; the site's JSR 6 and its NOP 2
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      CAMERA_X
    STA      IRQ_SCROLL_X
    RTS

; smooth_scroll. The play loop, after its camera's move ($C94E, in place of LDA $0360 / STA $27):
; the camera of the next picture ($F9:$FC), final there (checked against the picture: 197 of the
; 198 moving frames of stage 1 equal, the other the page's turn).
wide_smooth_loop:
    DEBT     3                      ; LDA abs / STA zp 7; the site's JSR 6 and its NOPs 4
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
    DEBT     2                      ; LDA abs 4; the site's JSR 6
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
    # and in the sound driver's banks).
    0x7653103A: ('Mighty Final Fight (Europe) widescreen', 'pal', {}, {}, ()),
    # Japan: the same code and RAM; the fixed banks' play loop ($C8D0-) and object drawer ($E5xx-
    # $EC8x) sit 29 bytes lower (found by matching the USA's code around each place); the bytes
    # that differ are the moved routines' addresses. JAPAN gives wide.s the moved routines.
    0x2B160BF0: ('Mighty Final Fight (Japan) widescreen', 'ntsc', {
        0xC99D: 0xC980, 0xC93B: 0xC91E, 0xC8ED: 0xC8D0, 0xC94E: 0xC931, 0xC9A7: 0xC98A, 0xE9BC: 0xE99F,
        0xE9FE: 0xE9E1, 0xEA24: 0xEA07, 0xEA30: 0xEA13, 0xEA34: 0xEA17, 0xEA4D: 0xEA30,
        0xEA55: 0xEA38, 0xEACC: 0xEAAF, 0xEAD1: 0xEAB4, 0xEB6C: 0xEB4F, 0xEB7E: 0xEB61,
        0xEB8C: 0xEB6F, 0xEC81: 0xEC64, 0xE9BE: 0xE9A1, 0xE9C7: 0xE9AA, 0xE9DA: 0xE9BD,
        0xE9EF: 0xE9D2, 0xECC3: 0xECA6,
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
    # The play loop's head (LDA $30 / CMP #$09): the loop runs this frame.
    (0xC8ED, 'a5 30 c9 09', lambda s: jsr(s['wide_loop'])),
    # The NMI's sprite DMA (LDA #$00 / STA $2003): the margins' sprites of a page not rebuilt.
    (0xC035, 'a9 00 8d 03 20', lambda s: jsr(s['wide_dma'])),
    # DrawObject: its head (LDA $0560,X / AND #$10), its test of an object on another page
    # (then BCC $EA34 within the band, BCS $EA30 past it), its on-screen flag cleared off the
    # screen, its draw test, a sprite's x (then BCS $EB8C left out, JMP $EB7E kept).
    # DrawObjects' tests of a slot (LDA $0300,X before their BPL): a hold over the last object's
    # drawing ended, an enemy made ahead left to the hack; RedrawAndWaitFrame's end of its
    # DrawObjects (LDA #$00 / STA $9A): the same before its wait.
    (0xE9BE, 'bd 00 03', lambda s: jsr(s['wide_act1'])),
    (0xE9C7, 'bd 00 03', lambda s: jsr(s['wide_act2'])),
    (0xE9DA, 'bd 00 03', lambda s: jsr(s['wide_act3'])),
    (0xE9EF, 'bd 00 03', lambda s: jsr(s['wide_act4'])),
    (0xF418, 'a9 00 85 9a', lambda s: jsr(s['wide_redraw'])),
    (0xE9FE, 'bd 60 05 29 10', lambda s: jsr(s['wide_obj'])),
    (0xEA24, 'a5 13 b0 04 49 ff 69 01 c9 68 90 04',
     lambda s: jsr(s['wide_band']) + bytes.fromhex('90 0b b0 05')),
    (0xEA4D, 'bd 60 05 29 7f 9d 60 05', lambda s: jsr(s['wide_flag'])),
    (0xEACC, 'bd 60 05', lambda s: jsr(s['wide_vis'])),
    (0xEB6C, 'a5 13 18 65 01 9d 03 02 a5 01 30 04 90 04 b0 10 90 0e',
     lambda s: jsr(s['wide_spr']) + bytes.fromhex('b0 1b') + jmp(mv(0xEB7E))),
    # UpdateEnemies' next slot (bank 12, INC $EF / LDX $EF): back to the hack after its run of an enemy made ahead.
    ((12, 0x805E), 'e6 ef a6 ef', lambda s: jsr(s['wide_next'])),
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
          ((8, 0x80E7), 0x03), ((8, 0x8442), 0x04), ((12, 0x800E), 0x02),
          (0xECC3, 0x0C)]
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
