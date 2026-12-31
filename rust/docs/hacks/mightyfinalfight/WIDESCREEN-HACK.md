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
| Changes | new code in the zone fantome (`$2000`-`$2FFF`, 4 KiB; the extension's registers and RAM at `$3000`-`$3FFF`), in the core only the reset vector and the byte checks; every per-frame hook is its option's component (`margin_enemies`: thirteen hooks, the aids' own); nothing in the game's free space |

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
  second instruction comes on its own cycle (a console reset boots the extension again, so the
  same path runs). With every option off the game runs its own code
  alone.
- **The component `margin_enemies`** holds every hook of the play frame. At the sprite build
  (`$C9A4`, the loop's `JSR $E9BC` made `JSR wide_draw`) the margin is asked for again and the objects' margin OM worked out
  (the host's margin, at most 128, a multiple of 8: the game's band, 104 + OM, must stay below 256
  for its 8-bit test); the game's own build runs, then the margins' objects. With OM 0 every hook
  is the game's own test.
  - `DrawObject`: its head (`$E9FE`), its band (`$EA24`, `wide_band`: 104 + OM; an object within
    OM + 32 pixels past the screen is drawn), its off-screen flag (`$EA4D`), its draw test
    (`$EACC`) and each sprite's x (`$EB6C`, `wide_spr`: a 16-bit x; a sprite on the screen goes to
    the game's page as without the hack, one in a margin, and every sprite of an object only the
    margins have (the original does not draw it), to the second sprite page (`$5300`, layout
    bit 2; x high bytes and grey flags at `$5400 + 4n`), 48 at most; the page's other entries
    hidden (`wide_flush`). The game's page and its next free entry (`$97`) stay as the original has
    them: the enemy AI takes a byte of that page as a random number (bank 12 `$9D07`, `LDA $020F`).
    The original's `STA $0203,X` is done for every sprite of an object it draws; for a margin
    object's held drawing, what the game's draw writes that the original does not (its entry at
    `$97`, the PRG bank at `$A000` with `$F0`/`$F3`/`$F5`, the pointers `$00`-`$06`, `$10`-`$13`) is
    put back at the hold's end (`draw_save`/`draw_restore`), for the held draws and the list's
    (asleep pictures, enemies made ahead). A margin object always takes the held drawing, even an
    awake one the attacks can hit (its `$0560` bit 7 set with `cody_attacks_4_3` off): the
    original does not draw it. The list's record of an entry (`record_new`) puts back the game's
    `$04`/`$05` it uses as a pointer.
  - The AI's distance (`$F374` `JMP wide_dist`, `$F3A0` `wide_dir`): the game's for distances
    within 255 pixels, and the game's wrapped 8-bit result for an object within the original's
    band past the screen (104 pixels: the original has it there too); with OM, a distance past
    256 pixels to an object beyond that band reads 255 instead of its wrapped low byte, so that an
    enemy in the far margin walks to the player instead of acting as if beside him.
  - `wide_band` with an object two pages or more from the camera: the game's own test of the
    low byte (animated, not drawn, or sent back), as in the original. `wide_spr` for an object in
    screen coordinates (`$0560` bit 4 clear): the game's own test, a sprite past x 255 left out.
  - The NMI's sprite DMA (`$C037`, its `STA $2003`, `wide_dma`) and the play loop's head
    (`$C8ED`, `wide_loop`):
    while the play loop runs without its sprite build (the pause, `$98`; the game over, `$62`;
    the `$B7` path: each skips the build to `$C9A7` and the NMI copies the same page again), the
    second page stays as it is: the enemies stay frozen in the margins. When the play loop stops
    (the continue screen, a stage's map, titles, the ending), its sprites are hidden (`hide_p2`:
    y `$F8`), as at the boot and in a new session (`session`: the objects' margin and the options
    that shape the records; a state made in another session has its records dropped).
    No margin sprite is ever drawn at its low x inside the 4:3 picture. The tick (`$C0DC`, its
    `STA $E000,X`, `wide_tick`): the overclock of `no_slowdown`; OM given up after three NMIs
    without the build.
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
    UpdateEnemies' own code for one slot, bank 12 `$8067`: its stun timer, its contact with a
    thrown object, the player's hit on it (`EnemyHitCheck`), its handler, its hit on the player;
    the handler's return to `$805E` caught by `wide_next`), in the original's time of an empty
    slot (the run held, `$501F`); the slot's bytes are put back after. Around a run the whole of
    the game's RAM but the stack and the sprite page (zero page, `$0300`-`$07FF`) is kept. A run
    that touched nothing of the game's (the player's health, lives and hit timer, the defeat
    count, the player's slots) puts all of it back: only the enemy's own bytes are kept. A run
    where the player hit it or it hit the player keeps the game's own effects of the hit (the
    health lost, the defeat count, the hit sound, the player knocked back), but for the random
    numbers (`$E4`-`$E7`), the HUD's enemy (`$B0`-`$B1`) and the gravity (`$99`), put back as the
    original's. One beaten in a margin (its slot reset by `ResetEnemyActive`, spawn index `$FF`)
    has its list entry marked (`WV_DONE`): the game does not make it again at its column, the
    defeat count risen once as when the player beats it on the screen, so the gangs and waves that
    count their dead go on as in the original. One that leaves its lent slot otherwise is a
    picture again (record state 3).
  - The hand-over: when the game's list reaches the entry of an awake enemy made ahead, the game
    makes it as in the original, in the slot and at the frame the original does (SpawnEnemy's two
    calls, bank 8 `$8095` and `$80AE`, each `JSR $80E4` made `JSR wide_spawn`): its return comes
    back to the hack (`spawn_back`), and the slot the game has just filled (active, its spawn
    index the entry's) takes the record's own state, its place, life, animation and timers, so
    that the enemy goes on where it walked to, with no jump back to its spawn point; the record is
    dropped. With no free slot (the game makes nothing) it stays the hack's. An object the
    original does not have yet stays the hack's work until then, even inside the 4:3 picture.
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
- **Asleep enemies take no slot** (`margin_freeze_slotless`, off by default): an asleep entry is a picture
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
- **Attacks limited to 4:3** (`cody_attacks_4_3`, off by default): an enemy off the 4:3 screen keeps the
  game's cleared bit 7 (`$EA4D`, `wide_flag`): punches, kicks, throws and the special move miss
  it, and it hits nothing, as at the 4:3 edge in the original. Off: an awake enemy drawn in a
  margin within 256 pixels of the player keeps bit 7: hit and hitting as on the screen (the
  game's own enemies; one made ahead is never in the game's loops).
- **Generator at the edge** (`margin_edge_spawns`, on; bank 8 `$90C4`, `wide_gen`): the gangs
  sent in 16 pixels past an edge of the screen are sent 16 pixels past the objects' margin
  (x 256 + OM + 16, or -(OM + 16)), as far from the band where the game pushes them back as
  the game's.
- **CPU time.** The game's play frame is nearly full, so the hack takes none of it: its whole
  code runs in the timeless zone (layout bit 6, set at the reset and at each sprite build, and
  by the first NMI hook reached after a state of the original or of another session). Every hook
  is a `JMP` into the zone, or a `JSR` standing for the game's own `JSR` (`$C9A4`, `$F41C`,
  `$C93B`, SpawnEnemy's calls), on a first instruction at least as long as it in cycles (`LDA
  zp` 3 for a `JMP` at `$C8ED`, `$EA24`, `$EB6C`, `$C029`; four or more elsewhere), so no
  boundary of the game's falls inside the patch's own instruction. The zone charges the game's
  instructions the hook stands for one by one, with their read and write pattern (lot
  WAG-CORE2): the rest of the first one (`$501E 0` when the patch's `JMP` or `JSR` was all of
  it), each instruction of reads `$501E n`, each that ends in writes `$5024 n` then `$5023 n`
  (an `STA abs` `$5024 3` / `$5023 1`, an `INC zp` `$5024 3` / `$5023 2`, a `JSR` `$5024 3`,
  `$5024 $82`, `$501E 1`), from scripts (`SCR`, run by `seq`) kept in the extension's RAM
  (`$5520`-`$5612`: the zone's code is seen by instruction fetches only, so its tables are
  written there at the reset and whenever the hack's state is dropped, by page 1 of the zone's
  code, which `tools/build.py` makes from the `TABLES` segment), so that an NMI, an IRQ or a DMC
  fetch falls at the original's boundary and cycle. Where the original's path depends on the
  case, the hook charges the path the original takes: `wide_band` (its `BCS` / `EOR` / `ADC` /
  `CMP` and its `BCC`), `wide_spr` (`CLC` / `ADC` / `STA` / `LDA` and its three branches),
  `wide_dist` and `wide_dir` (the original's two paths), DrawObjectOffscreen (`doo_seq`: the
  stage's test, the kinds' table scan at `$ECC3` one entry at a time, the 19 stores of the
  clearing or the send-back). The game's own work the margins add runs under the explicit hold
  (`$501F`), and the original's instructions it covered are charged when the hold ends: an object
  drawn in a margin (from its draw test, the original's `BPL` taken and `RTS`; or from the band
  test of one the original sends back, its `JSR $EA30`, DrawObjectOffscreen and `RTS`) to
  DrawObjects' next slot test (`wide_act1`-`4`), its end, or RedrawAndWaitFrame's wait (`$F41C`,
  `wide_redraw`), the loop's own instructions from DrawObject's return charged one by one
  (`TAILS`); the list read ahead with the game's routines it calls (`SetPrgBanks`,
  `SpawnEnemy`, `DrawObject` for the pictures and the enemies made ahead, UpdateEnemies' run of
  an awake one), in the time of nothing (the original's empty slot). An NMI or IRQ taken with
  the PC in the zone has its 7 entry cycles counted as game time by the core: no hook pays them.
  The NMI's hooks push nothing but the zone's own calls (the NMI at the scheduler's idle runs on
  its stack). No lines of overclock are asked for: at margin 0 the game runs on its own cycles,
  at margin 128 the margins' work costs it nothing. A state of the original or of another
  session holds none of this session's records or holds: the NMI's first hook makes the zone
  timeless and drops them (`wake`, `fresh`: records, pages, holds, the beaten marks), the 22
  cycles it ran in the game's time paid back as a debt (5 before the DMA, which a debt does not
  hold, the rest at the tick).
- **No slowdown** (component `no_slowdown`, on): 255 lines asked at the NMI's copy of the
  split's scroll (`$C029`, `JMP wide_clock`) and by the tick: no lag frame at all.
- **Smooth scrolling** (component `smooth_scroll`): the play loop reports the camera of the next
  picture after its move (`$C94E`, `wide_smooth_loop`); the NMI's scroll write (`$C09D`,
  `wide_smooth`) reports no motion on a lag frame (the NMI skips its copies) nor on a frame the
  play loop did not run.
- **Invincible** (component `invincible`): a hit takes no health (`$F925`: `SBC #$00` in place
  of `SBC $FD16,Y`) and the special move costs none (bank 0 `$8776` and `$8852`: `SBC #$00` in
  place of `SBC #$06`): every loss of health the game has (its other writes of `$3A` are refills,
  level-ups and loads: bank 4 `$9B3A`, bank 5 `$A77A`/`$A784`, bank 12 `$8AB4`/`$8B89`/`$8B93`,
  `$C7D5`, `$DE43`). The player is still knocked about. A fall into a pit costs no life either (bank 0 `$8E28`,
  `DEC $3E`: `LDA $3E`, the game's next instruction).
- **Level select** (component `level_select`): the play loop's call of the player's action
  (`$C93B`, `JSR $C9B6` made `JSR wide_level`, the patch's `JSR` the game's): Select pressed in play (the edge of `$16` bit 5,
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
  the player (the game's hit tests are 8-bit across): every margin object is within that. An
  enemy made ahead (freeze off) is hit and hits through UpdateEnemies' own per-slot code, run
  for it held; the game's other objects (a knife, a thrown barrel) meet it there only, not in
  their own runs over the game's slots, where it is not.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies and objects drawn and alive in the margins (up to 128 pixels), the list read ahead |
| `invincible` | 1 | off | no health lost to a hit, the special move costs none (French: "Invincible (aucun point de vie perdu)") |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frame |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in play ends the section: the next section, the next stage, the ending |
| `margin_freeze` | 5 | off | the list's enemies seen in the margin asleep until the game's list reaches them |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `cody_attacks_4_3` | 7 | off | punches, throws and the special move reach the 4:3 screen only |
| `margin_edge_spawns` | 8 | on | the generator's gangs sent in past the margin's edge |
| `margin_reserve` | 9 | on | the margins leave two enemy slots to the game |
| `margin_freeze_slotless` | 10 | off | an asleep enemy is a picture, in no slot |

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
    6000. With freeze on, the game's RAM (all of it but the stack: `$0000`-`$00FF`,
    `$0300`-`$07FF`) and its sprite page equal to the original's at the end of every frame, and the
    marks equal on every frame (6000 frames: USA `6E1`, `4E1`, `0E1`, `6A1` at margin 128, `6E1` at
    margins 0, 64, 128 and 248, Europe and Japan `6E1`; from the original's state `p0_3000.st`
    1500 frames of `6E1`, `001`, `621`, `7E1`): the enemies made ahead, drawn only on the second
    page, leave no trace in it. With freeze off the play first differs when an awake enemy made
    ahead walks onto the screen and meets the player (USA `6C1` and `001` frame 1860). With
    `cody_attacks_4_3` off (`621`, `021`) it first differs when an awake enemy is in a margin: its `$0560` bit 7
    (on the screen, hittable) is kept where the original clears it at `$EA4D` (USA frame 3437,
    Europe 3333, Japan 3652), the timing two frames later; on every
    frame that starts as the original's (RAM and marks equal at the previous frame's end) and ends
    with the same RAM, the marks are equal.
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
  equal to the original's from it at margin 0 (`6E1`, `001`; its first NMI makes the zone timeless,
  the 22 cycles it ran before given back: 4 by `wide_dma`'s debt before the DMA, which a debt does
  not hold, the rest even so that the DMA keeps the original's cycle parity, 18 by the tick's), and
  with `level_select` or `smooth_scroll` alone (their hooks wake the zone and pay the debt at once);
  a state of the pack from another session (another margin or options) drops that session's records; a state of the pack (margin 0, `7E1`)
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
  bytes lower (`$C9A4` at `$C987`, `$C93B` at `$C91E`, `$C94E` at `$C931`, `$E9FE` at `$E9E1`,
  `$EA24` at `$EA07`, `$EA4D` at `$EA30`, `$EACC` at `$EAAF`, `$EB6C` at `$EB4F`, `$EC81` at
  `$EC64`, DrawObjects' slot tests `$E9BE`/`$E9C7`/`$E9DA`/`$E9EF` at `$E9A1`/`$E9AA`/`$E9BD`/`$E9D2`, the kinds' table `$ECC3` at `$ECA6`; the checked places and the places the hooks go back to with them, `wide.s`'s `MV`; the NMI's, `$F374`-`$F3B7` and `$F41C` at the same places); the bytes that differ are those routines' addresses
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
LAYOUT          = $64           ; bit 2 the second sprite page, 5 and 6
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code until cleared
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once the zone is left
WIDE_WRITE      = EXT + $023    ; W: in the hold, a game instruction's last write cycles (its end)
WIDE_GO         = EXT + $024    ; W: in the hold, cycles of a game instruction that goes on (bit 7 writes)
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_ZONE       = EXT + $00B    ; R/W: the zone: bit 0 the page of code at $2800 (0, or 1: tables)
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
; it, so the hack's own work takes none of the game's time. Each hook is a JMP into the zone (a JSR
; where it stands for the game's own JSR), on a first instruction at least as long as it in
; cycles; its cycles stand for that instruction's first ones, and the zone charges the rest of the
; game's instructions it stands for one by one, with their reads and writes ($501E, $5023, $5024,
; scripts run by seq), as the original's path for the same values takes them: an interrupt or a
; DMA falls at the original's boundary and cycle. The game's own work the margins add runs held
; ($501F, an explicit hold, until the hack's next hook): a margin object's draw, an enemy made
; ahead (its run, its draw), the game's routines the hack calls for the margins (SpawnEnemy, a
; bank switch, a picture's DrawObject); at its end the hack charges the original's instructions
; the hold covered (the original's own path there). No overclock is asked for with no_slowdown off.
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
HEALTH          = $3A           ; playerHealth
LIVES           = $3E
RNG             = $E4           ; rngState0-3
HUD_SLOT        = $B0           ; hudEnemySlot, hudEnemyActive
GRAVITY         = $99           ; gravity, set by UpdateEnemies
PRG_8000        = $F4
PRG_A000        = $F5
CAMERA_PAGE     = $F9
SCROLL_Y_PAGE   = $FB
CAMERA_X        = $FC
OAM             = $0200
MMC3_SELECT     = $8000
MMC3_DATA       = $8001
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
UPDATE_SLOT     = $8067         ; bank 12: UpdateEnemies' per-slot code for slot X (hits, contact, handler)
SPAWN_ENEMY     = $80E4         ; bank 8: the list entry Y made from $00-$03 (x, page, y, y page)
PPUSTATUS       = $2002
FRAME_COUNT     = $92           ; frameCounter
WAIT_FRAME      = $FF31
.ifdef JAPAN
MV              = $1D           ; the play loop and the object drawer 29 bytes lower
.else
MV              = 0
.endif
OAM_ADDR        = $2003

; The hack's RAM.
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the game's)
WV_BAND         = EXT + $201    ; BAND + OM
WV_DRAWB        = EXT + $202    ; OM + 32: the objects drawn in a margin
WV_MD           = EXT + $203    ; the object drawn: bit 0 in a margin, 1 hit as on screen, 2 grey
WV_DXH          = EXT + $204    ; its x - camera, high byte
WV_N            = EXT + $205    ; the margins' sprites of this frame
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
WV_SITE         = EXT + $2C3    ; DrawObjects' place (1-4) of the object being drawn, 0 none
WV_TL           = EXT + $2C4    ; charge_t's cycles
WV_TH           = EXT + $2C5
WV_BX           = EXT + $2C7    ; wide_band's X
WV_CY           = EXT + $2C8    ; wide_band: the borrow (1 to the right)
WV_OK           = EXT + $2C9    ; wide_band: 1 when the original sends the object back
WV_AH           = EXT + $2CB    ; non-zero: the object being drawn is asleep (wide_obj)
WV_VRUN         = EXT + $2CC    ; 1: an awake enemy made ahead run by the hack (wide_next returns)
WV_EVY          = EXT + $2CD    ; the copies' Y
WV_SLOT         = EXT + $2CE    ; the slot lent
WV_EF           = EXT + $2D0    ; UpdateEnemies' slot kept
WV_HAND         = EXT + $2D4    ; wide_spawn: the record + 1 handed over at SpawnEnemy's return
WV_CRL          = EXT + $2D5    ; SpawnEnemy's caller's return
WV_CRH          = EXT + $2D6
WV_TA           = EXT + $2D7    ; the trampoline's A, X, Y, P
WV_TX           = EXT + $2DE
WV_TY           = EXT + $2DF
WV_TP           = EXT + $2E8
WV_INT          = EXT + $2E9    ; list_run: non-zero when the run touched the player or itself
WV_LATE         = EXT + $2D3    ; wide_dma's debt left to the tick
WV_VX           = EXT + $2D1    ; the copies' X
WV_PK           = EXT + $2EA    ; the original's end of the object a hold covers: 1 its draw test's
                                ; BPL and RTS, 2 its JSR DrawObjectOffscreen (kind, page kept)
WV_PKK          = EXT + $2EB
WV_PKD          = EXT + $2EC
WV_CX           = EXT + $2ED    ; seq's X and A
WV_SA           = EXT + $2EF
WV_AWA          = EXT + $2EE    ; wake's A
WV_K2           = EXT + $2F0    ; hold_close's place, Y
WV_CY2          = EXT + $2F1
WV_TKA          = EXT + $2F2    ; wide_tick's A
WV_KEYO         = EXT + $2F3    ; the session's key (session): its options, its objects' margin
WV_KEYM         = EXT + $2F4
WV_KEYN         = EXT + $2F5    ; scratch
WV_IB           = EXT + $2F6    ; in_band's screen x
WV_LD           = EXT + $2F7    ; 1 while the list's work draws an object the original does not have
REC_SLP         = EXT + $2D8    ; a record made ahead: $80 asleep, 0 awake (6)
VIRT0           = EXT + $800    ; the enemies made ahead, kept here, never in the game's slots:
VIRT1           = EXT + $900    ; record r's byte of table $0300 + 16 n at VIRTp + 16 n + r
VIRT2           = EXT + $A00
SNAP0           = EXT + $B00    ; $0300-$05FF before the hack's SpawnEnemy, a slot lent
SNAP1           = EXT + $C00
SNAP2           = EXT + $D00
ZSAVE           = EXT + $620    ; the zero page kept over list_run's run of an enemy (256)
HSAVE0          = EXT + $E00    ; $0600-$07FF kept over the run
HSAVE1          = EXT + $F00
WV_LIST         = EXT + $2CA    ; 1: wide_list's hold over all its work (the others' holds left to it)
WV_LOOP         = EXT + $2CF    ; 1: the play loop ran since the last NMI
; The margins' sprites of this frame (BUF_MAX), on the second sprite page ($5007 bit 2): y, tile,
; attributes, x at P2 + 4n; x high byte at P2HI + 4n, flags at P2HI + 4n + 1 (bit 0 grey). The
; game's own page ($0200) and its next free entry ($97) stay as the original has them: the enemy
; AI takes a byte of that page as a random number ($9D07, LDA $020F).
P2              = EXT + $300
P2HI            = EXT + $400
WV_P2N          = EXT + $225    ; the second page's sprites shown since the last build
WV_DS           = EXT + $720    ; a margin object's held drawing: what the original keeps (draw_save)

; The game's time given back one instruction at a time (lot WAG-CORE2): a script of charges
; (SCR), a byte each: 1-$3F the rest of an instruction of reads ($501E, its end), $40 the end of
; one the patch's JMP or JSR stood for whole ($501E 0), $41-$7F its last writes ($5023, its end),
; $81-$BF reads it goes on after ($5024), $C1-$FF writes it goes on after ($5024, bit 7); 0 ends
; it. Nothing is charged in a hold (the margins' work: time the original does not spend). A, X, Y
; and P kept.
.macro SEQ s
    STA      WV_SA
    LDA      #(s - SCR)
    JSR      seq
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
    JSR      init_tables
    JSR      hide_p2
    LDA      #6
    STA      WIDE_DEBT
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_NEXT

; The charge scripts and the loop's table (SCR, TAILS) written into the extension's RAM: the zone's
; code is seen by instruction fetches only, so its tables live in RAM (or immediates). Their
; bytes are written by page 1 of the zone's code (tools/build.py makes it from the TABLES
; segment: LDA # / STA for each byte), run from here, in the 2 KiB always shown. A, X, Y kept
; but A (the zone's page put back).
init_tables:
    LDA      WIDE_ZONE
    PHA
    ORA      #$01
    STA      WIDE_ZONE
    JSR      $2800
    PLA
    STA      WIDE_ZONE
    RTS

; ---------------------------------------------------------------------------------------------
; margin_enemies. The NMI's tick ($C0DC, in place of STA $E000,X, then JMP $C0E5 past INC $92 /
; LDX #$FF / STX $90): each instruction charged as its own (the patch's JMP the STA's first three
; reads); the overclock, 255 with no_slowdown, else none (the hack's work takes no game time); the
; debt of a hook run before the zone was timeless paid. Out of the play loop's build for four NMIs
; the objects' margin is given up. X is $FF on the way out, as the game's. Nothing pushed past the
; zone's own calls: the NMI taken at the scheduler's idle runs on its stack.
wide_tick:
    BIT      WIDE_LAYOUT
    BVS      :+
    JSR      wake
:   STA      WV_TKA
    LDA      WV_HOLD                ; a hold left on (a handler that did not come back): ended
    BEQ      :+
    LDA      #$00
    STA      WIDE_HOLD
    STA      WV_HOLD
    STA      WV_PK
:   JSR      session                ; (after the hold's end: fresh drops WV_HOLD)
    LDA      WV_TKA
    SEQ      s_g1                   ; the STA's fourth read, then its write
    STA      $E000,X
    SEQ      s_tick                 ; its write; INC zp, LDX #, STX zp
    INC      FRAME_COUNT
    LDA      WV_LATE
    BEQ      :+
    STA      WIDE_DEBT
    LDA      #$00
    STA      WV_LATE
:   LDA      WIDE_OPTIONS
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
    JMP      $C0E5

; A hook of the NMI reached with the zone not yet timeless (a state of the original loaded, or of
; another session): made timeless, the hack's state of this session dropped. The machine ran the
; hook's BIT, BVS, this JSR, STA and LDA # / STA in the game's time: 22 cycles owed back as a debt
; (WV_LATE: wide_dma pays what fits before its DMA, the tick the rest). A, X, Y kept.
wake:
    STA      WV_AWA
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    JSR      fresh
    LDA      #22
    STA      WV_LATE
    LDA      WV_AWA
    RTS

; The session's key: the objects' margin and the options that shape the records (margin_enemies,
; margin_freeze, margin_reserve, margin_freeze_slotless). A state made with the pack in another
; session (or a margin changed live) holds records of that other session: dropped (fresh). X, Y
; kept.
session:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE | OPT_SLOTLESS
    STA      WV_KEYN
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES | OPT_FREEZE
    ORA      WV_KEYN
    STA      WV_KEYN
    CMP      WV_KEYO
    BNE      @new
    LDA      WIDE_HOST
    AND      #$F8
    CMP      WV_KEYM
    BEQ      @rts
@new:
    LDA      WV_KEYN
    STA      WV_KEYO
    LDA      WIDE_HOST
    AND      #$F8
    STA      WV_KEYM
    JSR      fresh
@rts:
    RTS

; The wake's debt paid at once, by a hook with no sprite DMA before the zone is next left. A, X, Y
; kept.
pay_late:
    PHA
    LDA      WV_LATE
    BEQ      :+
    STA      WIDE_DEBT
    LDA      #$00
    STA      WV_LATE
:   PLA
    RTS

; The hack's state as at power-on: a state of the original, or of another session (other margin,
; other options), holds none of this session's records, pages or holds (X, Y kept; A 0).
fresh:
    JSR      init_tables
    JSR      hide_p2
    LDA      #$00
    STA      WV_LOOP
    STA      WV_HOLD
    STA      WV_LIST
    STA      WV_VRUN
    STA      WV_HAND
    STA      WV_OM
    STA      WV_N
    STA      WV_PK
    STA      WV_SITE
    STY      WV_EVY
    LDY      #REC_MAX - 1
:   STA      REC_ST,Y
    DEY
    BPL      :-
    LDY      #$1F
:   STA      WV_DONE,Y
    DEY
    BPL      :-
    LDY      WV_EVY
    LDA      #4                     ; no build seen: the objects' margin given up until the next
    STA      WV_PLAY
    LDA      #$00
    RTS

; The objects' margin of this session (the host's, at most 128, a multiple of 8; 0 with
; margin_enemies off) into WV_OM (A), unless given up (WV_PLAY 4). X, Y kept.
om_calc:
    LDA      WV_PLAY
    CMP      #4
    BEQ      @zero
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @set
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
@set:
    STA      WV_OM
    RTS
@zero:
    LDA      #$00
    STA      WV_OM
    RTS

; The play loop's head ($C8ED, in place of LDA $30 / CMP #$09, then on to its BNE; the patch's
; JMP the LDA's 3 cycles): the loop runs this frame (in play, paused, at the game over).
wide_loop:
    SEQ      s_loop
    BIT      WIDE_LAYOUT            ; a state of another session, loaded between two NMIs: its
    BVC      :+                     ; records dropped before this frame's play (the zone already
    JSR      session                ; timeless; else the NMI's wake drops them)
:   JSR      om_calc
    LDA      #$01
    STA      WV_LOOP
    LDA      GAME_ACTION
    CMP      #$09
    JMP      $C8F1 - MV

; The NMI's sprite DMA ($C037, in place of STA $2003, then JMP $C03A; A 0, the game's LDA #$00;
; the patch's JMP the STA's three reads, its write charged): the margins' sprites of the page
; wide_flush wrote, when no
; sprite build ran since the last NMI. Kept as they are, high bytes and all, while the page stays
; the same (the pause, the game over, $B7: the enemies stay in the margins); their high bytes
; cleared before the DMA takes them when the game has written the page itself; hidden and cleared
; when the play loop has stopped (the game leaves play).
wide_dma:
    BIT      WIDE_LAYOUT
    BVS      :+
    JSR      wake
:   LDA      WV_LATE                ; a debt left by a hook run in the game's time: what the cycles
    BEQ      @paid                  ; up to the DMA's STA $4014 hold (LDA # and its three reads, 5;
    CMP      #6                     ; a debt does not hold the DMA), the rest at the tick; the rest
    BCC      :+                     ; even, so that the DMA starts on the original's cycle parity
    LDA      #5                     ; (its alignment cycle)
:   STA      WV_KEYN
    LDA      WV_LATE
    SEC
    SBC      WV_KEYN
    LSR
    LDA      WV_KEYN
    BCC      :+
    SBC      #$01                  ; (carry set: one less)
:   STA      WIDE_DEBT
    EOR      #$FF
    SEC
    ADC      WV_LATE
    STA      WV_LATE
@paid:
    LDA      WV_PLAY                ; the second page built by the play loop since the last NMI
    BEQ      @done
    LDA      WV_P2N
    BEQ      @done
    LDA      WV_LOOP                ; no build but the loop runs (the pause, the game over, $B7):
    BNE      @done                  ; the margins' sprites kept; the loop stopped: hidden
    TXA
    PHA
    JSR      hide_p2
    PLA
    TAX
@done:
    LDA      #$00
    STA      WV_LOOP
    STA      OAM_ADDR
    SEQ      s_w1
    JMP      $C03A

; ---------------------------------------------------------------------------------------------
; The explicit hold of the game's work the margins add (see the CPU time).

; The hold set: the game's code runs held until hold_end or hold_close (A, X, Y, P kept).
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
:   PLA
    PLP
    RTS

; The hold over a margin object's drawing ended at DrawObjects' place A (1-4 its tests of a slot,
; 5 its end), the original's instructions it covered charged one by one: the object's own end
; (WV_PK), then the loop's from DrawObject's return (WV_SITE) to here. Carry set when a hold was
; on. X, Y kept.
hold_close:
    STA      WV_K2
    LDA      WV_LIST
    BNE      @none
    LDA      WV_HOLD
    BEQ      @none
    LDA      #$00
    STA      WIDE_HOLD
    STA      WV_HOLD
    STY      WV_CY2
    LDA      WV_PK
    BEQ      @tail
    JSR      draw_restore           ; the game's page, banks and pointers as the original has them
    CMP      #$01
    BNE      :+
    SEQ      s_vis                  ; its draw test's BPL taken, DrawObject's RTS
    JMP      :++
:   JSR      doo_seq
:   LDA      #$00
    STA      WV_PK
@tail:
    LDA      WV_SITE                ; the loop's instructions, place WV_SITE to WV_K2
    BEQ      @done
    ASL
    ASL
    ADC      WV_SITE
    CLC
    ADC      WV_K2
    TAY
    LDA      TAILS - 6,Y
    STA      WV_SA
    JSR      seq
@done:
    LDY      WV_CY2
    SEC
    RTS
@none:
    CLC
    RTS

; The original's JSR $EA30, DrawObjectOffscreen ($EC33) for the object kept (its kind WV_PKK,
; its page WV_PKD), DrawObject's RTS: the stage's test, the kinds' table scan ($ECC3), then the
; object cleared ($EC81) or sent back 16 pixels. Y not kept.
doo_seq:
    SEQ      s_jsr
    LDA      STAGE
    CMP      #$03
    BNE      @n3
    LDA      SECTION
    CMP      #$01
    BNE      :+
    SEQ      s_h31
    JMP      @clear
:   SEQ      s_h3n
    JMP      @scan
@n3:
    SEQ      s_hn3
@scan:
    SEQ      s_r2                   ; LDY #
    LDY      #$00
@entry:
    LDA      DOO_TABLE,Y
    CMP      WV_PKK
    BEQ      @match
    CMP      #$FF
    BEQ      @end
    SEQ      s_miss
    INY
    BNE      @entry
@match:
    SEQ      s_match
@clear:
    SEQ      s_r2                   ; LDA #, 19 STA abs,X, LDA # / STA abs,X / CLC / RTS
    LDY      #19
:   SEQ      s_stax
    DEY
    BNE      :-
    SEQ      s_clr
    JMP      @rts
@end:
    SEQ      s_sende
    LDA      WV_PKD                 ; to the right: BMI taken (pushed back left)
    BMI      :+
    SEQ      s_sendt
    JMP      :++
:   SEQ      s_sendu
:   SEQ      s_sendtail
@rts:
    SEQ      s_rts                  ; DrawObject's RTS ($EA33)
    RTS

; DrawObjects' tests of a slot ($E9BE, $E9C7, $E9DA, $E9EF, in place of LDA $0300,X, then on to
; their BPL): a hold over the last object's drawing ended, the original's instructions it covered
; charged; the LDA's last cycle (all four after a hold, its JMP held too).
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
    JSR      hold_close
    BCC      :+
    SEQ      s_r4
    JMP      @test
:   SEQ      s_r1
@test:
    LDA      OBJ_ACTIVE,X
    BPL      :+
    LDA      WV_K
    STA      WV_SITE
:   LDA      WV_K
    CMP      #$02
    BCC      @a1
    BEQ      @a2
    CMP      #$03
    BEQ      @a3
    LDA      OBJ_ACTIVE,X
    JMP      $E9F2 - MV
@a1:
    LDA      OBJ_ACTIVE,X
    JMP      $E9C1 - MV
@a2:
    LDA      OBJ_ACTIVE,X
    JMP      $E9CA - MV
@a3:
    LDA      OBJ_ACTIVE,X
    JMP      $E9DD - MV

; The second page's sprites all hidden (y $F8, no high byte): at the boot, a new session, the play
; loop stopped. X kept (fresh's callers rely on it: the NMI's STA $E000,X).
hide_p2:
    TXA
    PHA
    LDX      #$00
:   LDA      #$F8
    STA      P2,X
    LDA      #$00
    STA      P2HI,X
    STA      P2HI + 1,X
    INX
    INX
    INX
    INX
    BNE      :-
    STX      WV_P2N
    PLA
    TAX
    RTS

; A margin object's held drawing (wide_vis, wide_band): the game's draw writes its sprites' y,
; tile and attributes in the game's page at its next free entry ($97) before the x test leaves
; them out, sets its PRG bank for the sprite data ($EB0F: $F5, $F3, $F0 and the MMC3's $A000
; bank) and its pointers ($00-$06, $13): what the original, which does not draw the object, keeps
; there; given back at the hold's end (draw_restore). A, X, Y kept.
draw_save:
    PHP
    PHA
    TXA
    PHA
    LDX      OAM_NEXT
    STX      WV_DS
    LDA      OAM,X
    STA      WV_DS + 1
    LDA      OAM + 1,X
    STA      WV_DS + 2
    LDA      OAM + 2,X
    STA      WV_DS + 3
    LDA      OAM + 3,X
    STA      WV_DS + 4
    LDA      $F0
    STA      WV_DS + 5
    LDA      $F3
    STA      WV_DS + 6
    LDA      $F5
    STA      WV_DS + 7
    LDX      #$06
:   LDA      $00,X
    STA      WV_DS + 8,X
    DEX
    BPL      :-
    LDA      $13
    STA      WV_DS + 15
    LDA      $10
    STA      WV_DS + 16
    LDA      $11
    STA      WV_DS + 17
    LDA      $12
    STA      WV_DS + 18
    PLA
    TAX
    PLA
    PLP
    RTS
draw_restore:
    PHP
    PHA
    TXA
    PHA
    LDX      WV_DS
    STX      OAM_NEXT
    LDA      WV_DS + 1
    STA      OAM,X
    LDA      WV_DS + 2
    STA      OAM + 1,X
    LDA      WV_DS + 3
    STA      OAM + 2,X
    LDA      WV_DS + 4
    STA      OAM + 3,X
    LDA      WV_DS + 7              ; the PRG bank at $A000 the original has
    CMP      $F5
    BEQ      :+
    STA      $F5
    LDA      #$07
    STA      MMC3_SELECT
    LDA      WV_DS + 6
    STA      MMC3_DATA
:   LDA      WV_DS + 6
    STA      $F3
    LDA      WV_DS + 5
    STA      $F0
    STA      MMC3_SELECT            ; its select (and modes) as the original left it
    LDX      #$06
:   LDA      WV_DS + 8,X
    STA      $00,X
    DEX
    BPL      :-
    LDA      WV_DS + 15
    STA      $13
    LDA      WV_DS + 16
    STA      $10
    LDA      WV_DS + 17
    STA      $11
    LDA      WV_DS + 18
    STA      $12
    PLA
    TAX
    PLA
    PLP
    RTS
; The play loop's sprite build ($C9A4, in place of JSR $E9BC, the patch's JSR the game's): the
; frame's settings, the game's DrawObjects, then the margins' objects.
wide_draw:
    SEQ      s_e0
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
    JSR      DRAW_OBJECTS
    LDA      #$05                   ; a hold over the last object's drawing: the loop's end, its RTS
    JSR      hold_close
    LDA      #$00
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
@done:
    JMP      wide_flush

; RedrawAndWaitFrame's wait ($F41C, in place of JSR $FF31, the patch's JSR the game's; then on to
; WaitFrame): a hold over the last object's drawing ended before it, the loop's end and its RTS,
; LDA #$00 / STA $9A and this JSR, which it held, charged.
wide_redraw:
    LDA      #$05
    JSR      hold_close
    BCC      :+
    SEQ      s_redraw
    JMP      :++
:   SEQ      s_e0
:   LDA      #$00
    STA      WV_SITE
    JMP      WAIT_FRAME

; DrawObject's head ($E9FE, in place of LDA $0560,X / AND #$10, then on to its BEQ): the object
; drawn on the screen until wide_band finds it in a margin.
wide_obj:
    SEQ      s_obj                  ; the LDA's last cycle (the patch's JMP its first three), AND #
    LDA      #$00
    STA      WV_MD
    LDA      WV_ESLP,X              ; asleep (a picture, or an enemy made ahead asleep):
    ORA      WV_PIC                 ; none of its sprites inside the 4:3 picture, where the
    STA      WV_AH                  ; original has nothing until the game makes it
    LDA      OBJ_FLAGS,X
    AND      #$10
    STA      WV_SCR
    JMP      $EA03 - MV

; DrawObject's test of an object on another page than the camera ($EA24): A the page difference,
; the carry its borrow (set: right). Carry out set: past the band (the game's $EA30 pushes it back
; or removes it); clear: within it (the game's $EA34: animated, not drawn). With the objects'
; margin, the band is the game's 104 pixels plus the margin, and an object within the margin plus
; 32 pixels is drawn there (WV_MD). The patch's JMP stands for the LDA zp, then the
; original's BCS / [EOR / ADC] / CMP / BCC charged as it takes them, then on to $EA30 or $EA34; an
; object the original sends back and the hack keeps is held, the original's JSR $EA30 charged at
; the hold's end.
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
@sfar:
    SEC
    JMP      @paid
@right:
    LDA      SPRITE_X
    CMP      WV_BAND
    BCS      @sfar
    CMP      WV_DRAWB
    BCC      @draw
@keep:
    CLC
    JMP      @paid
@left:
    LDA      SPRITE_X
    CLC
    ADC      WV_BAND
    BCC      @sfar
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
    PHP                             ; the carry: the hack's result
    LDA      WV_CY
    BEQ      :+
    SEQ      s_bandr                ; BCS taken, CMP
    JMP      :++
:   SEQ      s_bandl                ; BCS, EOR, ADC, CMP
:   PLP
    PHP
    BCS      @far
    LDA      WV_OK                  ; kept by the hack
    BNE      :+
    SEQ      s_r3                   ; and the original: its BCC taken
    JMP      @keep2
:   SEQ      s_r2                   ; sent back by the original (BCC not taken): the hack's keeping
    LDA      WV_HOLD                ; held, the original's JSR $EA30 charged at the hold's end
    BNE      @keep2
    JSR      hold_on
    LDA      #$02
    STA      WV_PK
    JSR      draw_save
    LDX      WV_BX
    LDA      OBJ_KIND,X
    STA      WV_PKK
    LDA      WV_DXH
    STA      WV_PKD
@keep2:
    LDX      WV_BX
    LDA      SPRITE_X
    PLP
    JMP      $EA34 - MV
@far:
    LDA      WV_OK                  ; sent back by the hack (and by the original)
    BEQ      :+
    SEQ      s_r2
    JMP      :++
:   SEQ      s_r3
:   LDX      WV_BX
    LDA      SPRITE_X
    PLP
    JMP      $EA30 - MV

; DrawObject's flag for an object off the screen ($EA4D, in place of LDA $0560,X / AND #$7F /
; STA $0560,X, then JMP $EA55): bit 7 (on the screen: hit, hits) cleared, as the game's, but for an
; awake object in a margin while the attacks reach the margins.
wide_flag:
    SEQ      s_flag                 ; the LDA's last cycle, AND #, the STA's reads
    LDA      WV_MD
    AND      #$02
    BNE      :+
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
    JMP      :++
:   LDA      OBJ_FLAGS,X
    ORA      #$80
    STA      OBJ_FLAGS,X
:   SEQ      s_w1                   ; its write
    JMP      $EA55 - MV

; DrawObject's draw test ($EACC, in place of LDA $0560,X, then on to its BPL): drawn when on the
; screen, or in a margin.
wide_vis:
    SEQ      s_r1                   ; the LDA's last cycle (the patch's JMP its first three)
    LDA      WV_MD                  ; a margin object first, whatever its flag (with the attacks
    LSR                            ; reaching the margins an awake one has bit 7 set, hittable):
    BCC      @back                  ; the original does not draw it
    LDA      WV_HOLD                ; drawn in a margin: its drawing the margins' work, held; the
    BNE      :+                     ; original's BPL taken and RTS charged at the hold's end
    JSR      hold_on
    LDA      #$01
    STA      WV_PK
    JSR      draw_save
:   LDA      #$80
    JMP      $EACF - MV
@back:
    LDA      OBJ_FLAGS,X
    JMP      $EACF - MV

; A sprite's x (DrawObject $EB6C, in place of LDA $13 / CLC / ADC $01 / STA $0203,X and its
; tests; then $EB8C, the sprite left out, or $EB7E, kept): carry clear when it is in the sprite
; page at its x; set when it is left out of the page (past the screen, or kept for a margin). The
; original's instructions charged as it takes them (the patch's JMP its LDA zp). X the page's
; entry, Y the frame list's index: both kept.
wide_spr:
    JSR      spr_body
    PHP
    LDA      SPRITE_X
    CLC
    ADC      ptr01
    LDA      #$00
    ROL
    STA      WV_T
    SEQ      s_spr                  ; CLC, ADC zp, STA abs,X, LDA zp
    LDA      ptr01
    BMI      @neg
    LDA      WV_T
    BNE      :+
    SEQ      s_sp0                  ; BMI, BCC taken
    JMP      @go
:   SEQ      s_sp1                  ; BMI, BCC, BCS taken
    JMP      @go
@neg:
    LDA      WV_T
    BNE      :+
    SEQ      s_sn0                  ; BMI taken, BCC taken
    JMP      @go
:   SEQ      s_sn1                  ; BMI taken, BCC
@go:
    LDA      ptr01
    PLP
    BCS      :+
    JMP      $EB7E - MV
:   JMP      $EB8C - MV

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
    LDA      WV_MD                  ; an object the original draws: its STA $0203,X, whatever
    ORA      WV_LD
    AND      #$01                  ; the test then does (a margin object's: none, the original
    BNE      :+                     ; does not draw it)
    LDA      WV_SX
    STA      OAM + 3,X
:   LDA      ptr01
    BMI      :+
    LDA      #$00
    BEQ      :++
:   LDA      #$FF
:   ADC      WV_T
    STA      WV_SH
    BNE      @margin
    LDA      WV_MD                  ; inside the 4:3 picture: in the game's page for an object the
    ORA      WV_LD
    AND      #$01                  ; original draws; on the second page for a margin object's
    BEQ      @shown                 ; (an asleep one's left out)
    LDA      WV_AH
    BNE      @out
    BEQ      @keep
@shown:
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
    ASL
    ASL
    TAY
    LDA      OAM,X
    STA      P2,Y
    LDA      OAM + 1,X
    STA      P2 + 1,Y
    LDA      OAM + 2,X
    STA      P2 + 2,Y
    LDA      WV_SX
    STA      P2 + 3,Y
    LDA      WV_SH
    STA      P2HI,Y
    LDA      WV_MD                  ; bit 2: grey
    LSR
    LSR
    AND      #$01
    STA      P2HI + 1,Y
    INC      WV_N
    LDY      WV_SY
@out:
    SEC
    RTS

; The second page after the frame's build: the entries past the margins' sprites of this frame
; hidden (the page's 64, so that a state of another build shows none of its bytes). X, Y kept.
wide_flush:
    TXA
    PHA
    LDA      WV_N
    STA      WV_P2N
    ASL
    ASL
    TAX
    BEQ      @all
:   LDA      #$F8
    STA      P2,X
    LDA      #$00
    STA      P2HI,X
    STA      P2HI + 1,X
    INX
    INX
    INX
    INX
    BNE      :-
    BEQ      @done
@all:
    JSR      hide_p2
@done:
    PLA
    TAX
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
    ; a record the game has made (its entry passed) is dropped; an awake one made ahead that the
    ; game could not make (no free slot, as in the original) stays the hack's
    LDX      #REC_MAX - 1
@drop:
    LDA      REC_ST,X
    BEQ      @nd
    LDA      REC_IDX,X
    CMP      SPAWN_NEXT
    BCS      @nd
    LDA      REC_ST,X
    CMP      #$02
    BNE      :+
    LDA      REC_SLP,X
    BPL      @nd
:   LDA      #$00
    STA      REC_ST,X
@nd:
    DEX
    BPL      @drop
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
    LDA      ptr04                  ; the game's pointer, put back (the frame ends with the
    PHA                            ; original's $04/$05)
    LDA      ptr05
    PHA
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
    PLA
    STA      ptr05
    PLA
    STA      ptr04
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
    STA      WV_LD
    LDX      WV_I
    JSR      draw_save              ; what the game's draw writes that the original does not, back
    JSR      DRAW_OBJECT
    JSR      draw_restore
    LDA      #$00
    STA      WV_PIC
    STA      WV_LD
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
    BEQ      *+5
    JMP      @done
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
    LDA      #$38                   ; UpdateEnemies' gravity, as its own start sets it
    STA      GRAVITY
    LDA      #$01
    STA      WV_VRUN
    JSR      UPDATE_SLOT
    LDA      #$00
    STA      WV_VRUN
    LDX      WV_R
    LDY      WV_SLOT
    JSR      touched                ; WV_INT: the run hit the player or was hit
    LDA      OBJ_ACTIVE,Y
    BMI      @alive
    LDA      OBJ_SPAWN,Y            ; gone from its slot: beaten (the game's defeat count risen,
    CMP      #$FF                   ; ResetEnemyActive's spawn index), its entry marked so that the
    BNE      @lost                  ; game does not make it again; else a picture again
    LDA      REC_IDX,X
    TAY
    LDA      #$01
    STA      WV_DONE,Y
    LDA      #$00
    BEQ      :+
@lost:
    LDA      #$03
:   STA      REC_ST,X
    LDY      WV_SLOT
@alive:
    JSR      slot_to_virt
    LDA      WV_INT
    BNE      @keep
    JSR      ram_back               ; nothing of the game's touched: all of it as it was
    JMP      @next
@keep:
    JSR      snap_to_slot           ; a hit given or taken: the game's own effects kept (the
    LDY      #$03                   ; player, the defeat count, what it threw), but for the random
:   LDA      ZSAVE + RNG,Y          ; numbers and the HUD's enemy, as the original's
    STA      RNG,Y
    DEY
    BPL      :-
    LDA      ZSAVE + HUD_SLOT
    STA      HUD_SLOT
    LDA      ZSAVE + HUD_SLOT + 1
    STA      HUD_SLOT + 1
    LDA      ZSAVE + GRAVITY
    STA      GRAVITY
@next:
    DEC      WV_R
    BMI      *+5
    JMP      @rec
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
    LDA      REC_SLP,X              ; asleep: the tint, and no sprite inside the 4:3 picture (an
                                    ; awake one is drawn wherever it walks: on the second page)
    STA      WV_ESLP,Y
    LDA      #$01                  ; an object the original does not have: every sprite of it on
    STA      WV_LD                  ; the second page, the game's page and $97 as the original's
    LDX      WV_SLOT
    JSR      draw_save
    JSR      DRAW_OBJECT
    JSR      draw_restore
    LDA      #$00
    STA      WV_LD
    LDX      WV_SLOT
    LDA      #$00
    STA      WV_ESLP,X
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

; WV_INT non-zero when record X's run (in slot Y) touched the player or itself: the player's
; health, lives, the defeat count, the player's slots 0-2, or its own life and hit timer. X, Y kept.
touched:
    STY      WV_EVY
    LDA      #$00
    STA      WV_INT
    LDA      HEALTH
    CMP      ZSAVE + HEALTH
    BNE      @yes
    LDA      LIVES
    CMP      ZSAVE + LIVES
    BNE      @yes
    LDA      KILLS
    CMP      ZSAVE + KILLS
    BNE      @yes
    LDA      $0490,Y                ; its life, its hit timer, against its record's
    CMP      VIRT1 + $90,X
    BNE      @yes
    LDA      $04E0,Y
    CMP      VIRT1 + $E0,X
    BNE      @yes
    LDY      #$00                   ; the player's slots
@slot:
    LDA      $0300,Y
    CMP      SNAP0,Y
    BNE      @yes
    LDA      $0400,Y
    CMP      SNAP1,Y
    BNE      @yes
    LDA      $0500,Y
    CMP      SNAP2,Y
    BNE      @yes
    INY
    TYA
    AND      #$0F
    CMP      #$03
    BCC      @slot
    TYA
    CLC
    ADC      #$0D
    TAY
    BCC      @slot
    BCS      @done
@yes:
    LDA      #$01
    STA      WV_INT
@done:
    LDY      WV_EVY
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

; UpdateEnemies' next slot (bank 12, $805E, in place of INC $EF / LDX $EF, then JMP $8062; the
; patch's JMP the INC's three reads): in list_run's run of an awake enemy made ahead, the handler's
; return to $805E goes back to list_run (held).
wide_next:
    LDA      WV_VRUN
    BEQ      :+
    RTS
:   INC      ENEMY_SLOT
    SEQ      s_next                 ; the INC's writes, LDX zp
    LDX      ENEMY_SLOT
    JMP      $8062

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

; SpawnEnemy's calls (bank 8, $8095 and $80AE, in place of JSR $80E4, the patch's JSR the game's;
; then on to it): an entry beaten in a margin before its column is not made again there (back to
; the caller); an awake enemy made ahead of this entry handed over with its own state once the
; game has made it (spawn_back).
wide_spawn:
    SEQ      s_e0
    CPY      #$20
    BCS      @go
    LDA      WV_DONE,Y
    BEQ      :+
    RTS
:   LDX      #REC_MAX - 1
@rec:
    LDA      REC_ST,X
    CMP      #$02
    BNE      @nrec
    LDA      REC_SLP,X
    BMI      @nrec
    TYA
    CMP      REC_IDX,X
    BNE      @nrec
    INX
    STX      WV_HAND
    PLA                             ; the caller's return made spawn_back's: SpawnEnemy's RTS comes
    STA      WV_CRL                 ; back here, in the game's time as the original's
    PLA
    STA      WV_CRH
    LDA      #>(spawn_back - 1)
    PHA
    LDA      #<(spawn_back - 1)
    PHA
    JMP      @go
@nrec:
    DEX
    BPL      @rec
@go:
    JMP      SPAWN_ENEMY

; SpawnEnemy's return for an entry made ahead awake: the enemy the game has just made (in the
; original's slot, its spawn index the entry's) takes the record's state, its place, animation and
; life, so that it goes on where it was; the record dropped. Not made (no free slot, as in the
; original): it stays the hack's. A, X, Y and P as SpawnEnemy left them, then on to its caller.
spawn_back:
    PHP
    STA      WV_TA
    STX      WV_TX
    STY      WV_TY
    PLA
    STA      WV_TP
    LDX      WV_HAND
    DEX
    LDA      #$00
    STA      WV_HAND
    LDY      #$0D
:   LDA      OBJ_ACTIVE,Y
    BPL      :+
    LDA      OBJ_SPAWN,Y
    CMP      REC_IDX,X
    BEQ      @made
:   DEY
    CPY      #$02
    BNE      :--
    BEQ      @out
@made:
    STY      WV_SLOT
    JSR      virt_to_slot
    LDA      #$00
    STA      REC_ST,X
@out:
    LDA      WV_CRH
    PHA
    LDA      WV_CRL
    PHA
    LDA      WV_TP
    PHA
    LDA      WV_TA
    LDX      WV_TX
    LDY      WV_TY
    PLP
    RTS

; DistanceXToPlayer ($F374, JMP here): |player - object| and the carry of its sign, the game's
; for distances within 256 pixels; with the objects' margin, a distance past them is 255, never
; the low byte of the difference (an enemy in a margin farther than 255 pixels from the player).
; The original's instructions charged as it takes them (the patch's JMP its LDA's first three).
wide_dist:
    SEQ      s_dist                 ; LDA abs, SEC, SBC abs,X, PHA, LDA abs, SBC abs,X, PLA
    JSR      dist_body
    BCS      :+
    SEQ      s_distn                ; BCS, EOR #, ADC #, CLC, RTS
    RTS
:   SEQ      s_distp                ; BCS taken, RTS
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
    JSR      in_band                ; within the original's band: the game's 8-bit result
    BCS      @nkeep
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
    JSR      in_band
    BCS      :+
    PLA
    LDA      #$FF
    SEC
    RTS
:   PLA
    SEC
    RTS

; Carry set when object X is within the original's band past the screen (screen x -BAND to
; 255 + BAND): the original has it there too, and its 8-bit distance (wrapping) is the game's.
; X, Y kept.
in_band:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_IB
    LDA      OBJ_XPAGE,X
    SBC      CAMERA_PAGE
    BEQ      @in
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @out
    LDA      WV_IB
    CMP      #BAND
    BCC      @in
    BCS      @out
@left:
    LDA      WV_IB
    CMP      #256 - BAND
    BCS      @in
@out:
    CLC
    RTS
@in:
    SEC
    RTS

; CalcDirToPlayer's distance across ($F3A0, in place of its 23 bytes, then JMP $F3B7): the same,
; Y + 2 when the player is to the left.
wide_dir:
    SEQ      s_dist
    JSR      dist_body
    BCS      :+
    SEQ      s_dirn                 ; BCS, EOR #, ADC #, INY, INY
    INY
    INY
    JMP      $F3B7
:   SEQ      s_r3                   ; BCS taken
    JMP      $F3B7

; ---------------------------------------------------------------------------------------------
; margin_edge_spawns. The generator's x page (bank 8, $90C4, in place of STA $0380,Y, then JMP
; $90C7; the patch's JMP the STA's first three reads): an enemy
; made 16 pixels past an edge of the screen is made past the edge of the objects' margin, as far
; from the band where the game pushes it back (104 + OM) as the game's.
wide_gen:
    BIT      WIDE_LAYOUT            ; margin_edge_spawns alone: the zone made timeless here, the
    BVS      :+                     ; wake's debt paid (the play loop, no sprite DMA near)
    JSR      wake
    JSR      pay_late
:   SEQ      s_g1                   ; the STA's fourth read, its write
    STA      OBJ_XPAGE,Y
    SEQ      s_w1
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
    JMP      $90C7
@left:
    LDA      OBJ_X,Y
    SEC
    SBC      WV_OM
    STA      OBJ_X,Y
    BCS      @rts
    LDA      OBJ_XPAGE,Y
    SBC      #$00
    STA      OBJ_XPAGE,Y
    JMP      $90C7

; ---------------------------------------------------------------------------------------------
; no_slowdown. The NMI's copy of the scroll for the split ($C029, in place of LDA $FC / STA $7D,
; then JMP $C02D; the patch's JMP the LDA's 3 cycles): no lag frame at all.
wide_clock:
    BIT      WIDE_LAYOUT
    BVS      :+
    JSR      wake
:   SEQ      s_clock                ; LDA zp ended, STA zp
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      CAMERA_X
    STA      IRQ_SCROLL_X
    JMP      $C02D

; smooth_scroll. The play loop, after its camera's move ($C94E, in place of LDA $0360 / STA $27,
; then JMP $C953):
; the camera of the next picture ($F9:$FC), final there (checked against the picture: 197 of the
; 198 moving frames of stage 1 equal, the other the page's turn).
wide_smooth_loop:
    BIT      WIDE_LAYOUT
    BVS      :+
    JSR      wake
    JSR      pay_late               ; the play loop, no sprite DMA near: the wake's debt paid here
:   SEQ      s_sl                   ; the LDA's last cycle, STA zp
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_PAGE
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    STA      WV_SMF
    LDA      OBJ_X
    STA      $27
    JMP      $C953 - MV

; The NMI's scroll write ($C09D, in place of LDA $2002, then JMP $C0A0), reached on every frame: no camera on a
; lag frame (the NMI skips its copies, $C019) nor on a frame the play loop did not run (titles,
; maps, menus).
wide_smooth:
    BIT      WIDE_LAYOUT
    BVS      :+
    JSR      wake
    LDA      WIDE_OPTIONS           ; with margin_enemies off no tick pays the wake's debt: paid
    AND      #OPT_ENEMIES           ; here, past the NMI's sprite DMA
    BNE      :+
    JSR      pay_late
:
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
    LDA      PPUSTATUS              ; the game's read, then the LDA's last cycle
    SEQ      s_r1
    JMP      $C0A0

; level_select. The play loop's call of the player's action ($C93B, in place of JSR $C9B6, the
; patch's JSR the game's; then on to it), each frame of play out of the pause: Select pressed (from the held buttons, the edge
; kept here) asks for the end of the section, which comes the game's own way, its action $0E (the
; one of its exits), at the first frame the player stands or walks (action 0).
wide_level:
    BIT      WIDE_LAYOUT
    BVS      :+
    JSR      wake
    JSR      pay_late               ; the play loop, no sprite DMA near: the wake's debt paid here
:   SEQ      s_e0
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

; ---------------------------------------------------------------------------------------------
; The charges of a script (SCR + A, see SEQ; A the caller's in WV_SA). A, X, Y, P kept.
seq:
    PHP
    STX      WV_CX
    TAX
    LDA      WV_HOLD
    BNE      @end
@next:
    LDA      SCR,X
    BEQ      @end
    CMP      #$40
    BCS      :+
    STA      WIDE_CHARGE            ; reads, the instruction's end
    BCC      @on
:   CMP      #$80
    BCS      @go
    AND      #$3F
    BNE      :+
    STA      WIDE_CHARGE            ; $40: the end of one the patch covered ($501E 0)
    BEQ      @on
:   STA      WIDE_WRITE             ; its last writes, its end
    BNE      @on
@go:
    CMP      #$C0
    BCS      :+
    AND      #$3F
    STA      WIDE_GO                ; reads it goes on after
    BCC      @on
:   AND      #$BF
    STA      WIDE_GO                ; writes it goes on after
@on:
    INX
    BNE      @next
@end:
    LDX      WV_CX
    LDA      WV_SA
    PLP
    RTS

wide_end:

; The tables (at their RAM place, $3520: written by init_tables).
.segment "TABLES"
.reloc
SCR:
    .byte    0                      ; (index 0: nothing)
s_e0:       .byte $40, 0                            ; a JMP or JSR that was the whole instruction
s_r1:       .byte 1, 0
s_r2:       .byte 2, 0
s_r3:       .byte 3, 0
s_r4:       .byte 4, 0
s_w1:       .byte $41, 0                            ; a store's write
s_g1:       .byte $81, 0                            ; STA abs,X / abs,Y: its fourth read
s_tick:     .byte $41, $83, $42, 2, $82, $41, 0     ; write; INC zp; LDX #; STX zp
s_loop:     .byte $40, 2, 0                         ; LDA zp ended; CMP #
s_clock:    .byte $40, $82, $41, 0                  ; LDA zp ended; STA zp
s_sl:       .byte 1, $82, $41, 0                    ; LDA abs; STA zp
s_next:     .byte $42, 3, 0                         ; INC zp's writes; LDX zp
s_obj:      .byte 1, 2, 0                           ; LDA abs,X; AND #
s_flag:     .byte 1, 2, $84, 0                      ; LDA abs,X; AND #; STA abs,X's reads
s_bandr:    .byte 3, 2, 0                           ; BCS taken; CMP #
s_bandl:    .byte 2, 2, 2, 2, 0                     ; BCS; EOR #; ADC #; CMP #
s_spr:      .byte $40, 2, 3, $84, $41, 3, 0         ; LDA zp ended; CLC; ADC zp; STA abs,X; LDA zp
s_sp0:      .byte 2, 3, 0
s_sp1:      .byte 2, 2, 3, 0
s_sn0:      .byte 3, 3, 0
s_sn1:      .byte 3, 2, 0
s_dist:     .byte 1, 2, 4, $82, $41, 4, 4, 4, 0     ; LDA abs; SEC; SBC abs,X; PHA; LDA abs; SBC abs,X; PLA
s_distp:    .byte 3, 6, 0                           ; BCS taken; RTS
s_distn:    .byte 2, 2, 2, 2, 6, 0                  ; BCS; EOR #; ADC #; CLC; RTS
s_dirn:     .byte 2, 2, 2, 2, 2, 0                  ; BCS; EOR #; ADC #; INY; INY
s_redraw:   .byte 2, $82, $41, $83, $C2, 1, 0       ; LDA #; STA zp; JSR
s_jsr:      .byte $83, $C2, 1, 0                    ; JSR abs
s_rts:      .byte 6, 0
s_vis:      .byte 3, 6, 0                           ; BPL taken; RTS
s_hn3:      .byte 3, 2, 3, 0                        ; LDA zp; CMP #; BNE taken
s_h3n:      .byte 3, 2, 2, 3, 2, 3, 0
s_h31:      .byte 3, 2, 2, 3, 2, 2, 3, 0            ; ... BNE; BEQ taken
s_miss:     .byte 4, 4, 2, 2, 2, 2, 3, 0            ; LDA abs,Y; CMP abs,X; BEQ; CMP #; BEQ; INY; BNE taken
s_match:    .byte 4, 4, 3, 0                        ; LDA abs,Y; CMP abs,X; BEQ taken
s_sende:    .byte 4, 4, 2, 2, 3, 0                  ; ...; CMP #; BEQ taken
s_stax:     .byte $84, $41, 0                       ; STA abs,X
s_clr:      .byte 2, $84, $41, 2, 6, 0              ; LDA #; STA abs,X; CLC; RTS
s_sendt:    .byte 3, 2, 4, 3, 0                     ; LDA zp; SEC; SBC abs,X; BMI taken
s_sendu:    .byte 3, 2, 4, 2, 0
s_sendtail: .byte 4, 2, 2, $84, $41, 4, 2, $84, $41, 2, 6, 0
s_t12:      .byte 2, 0                              ; DEX
s_t23:      .byte $83, $42, 3, 2, 2, 2, $82, $41, 0 ; INC zp; LDA zp; LSR; BCS; LDX #; STX zp
s_t24:      .byte $83, $42, 3, 2, 3, 2, $82, $41, 0 ; the same, BCS taken
s_t33:      .byte $83, $42, 3, 2, 3, 0              ; INC zp; LDX zp; CPX #; BNE taken
s_t35:      .byte $83, $42, 3, 2, 2, 6, 0           ; the same, BNE; RTS
s_t44:      .byte $83, $42, 3, 3, 0                 ; DEC zp; LDX zp; BPL taken
s_t45:      .byte $83, $42, 3, 2, 6, 0              ; the same, BPL; RTS
; The loop's scripts from DrawObject's return at place 1-4 (rows) to place 1-5 (columns).
TAILS:
    .byte    0, s_t12 - SCR, 0, 0, 0
    .byte    0, 0, s_t23 - SCR, s_t24 - SCR, 0
    .byte    0, 0, s_t33 - SCR, 0, s_t35 - SCR
    .byte    0, 0, 0, s_t44 - SCR, s_t45 - SCR
TABLES_END:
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
        0xE9EF: 0xE9D2, 0xECC3: 0xECA6, 0xC9A4: 0xC987, 0xC8F0: 0xC8D3, 0xC8F1: 0xC8D4,
        0xC951: 0xC934, 0xC953: 0xC936, 0xE9C1: 0xE9A4, 0xE9CA: 0xE9AD, 0xE9DD: 0xE9C0,
        0xE9F2: 0xE9D5, 0xEA01: 0xE9E4, 0xEA03: 0xE9E6, 0xEA27: 0xEA0A, 0xEA50: 0xEA33,
        0xEACF: 0xEAB2, 0xEB6F: 0xEB52,
    }, {
        0xC9A4: '20 9f e9', 0xC93B: '20 99 c9',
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
    # Each hook a JMP (a JSR in place of the game's JSR) on an instruction at least as long as it
    # in cycles; the zone charges the game's instructions it stands for one by one (lot WAG-CORE2).
    # The play loop's sprite build (JSR $E9BC): the frame's settings, the game's DrawObjects, the
    # margins' objects; the RTS back to the loop's JMP $C9A7.
    (0xC9A4, '20 bc e9', lambda s: jsr(s['wide_draw'])),
    # The NMI's tick (STA $E000,X / INC $92 / LDX #$FF / STX $90): the overclock, the page's high
    # bytes out of play.
    (0xC0DC, '9d 00 e0', lambda s: jmp(s['wide_tick'])),
    # The play loop's head (LDA $30 / CMP #$09): the loop runs this frame.
    (0xC8ED, 'a5 30 c9', lambda s: jmp(s['wide_loop'])),
    # The NMI's sprite DMA (STA $2003): the margins' sprites of a page not rebuilt.
    (0xC037, '8d 03 20', lambda s: jmp(s['wide_dma'])),
    # DrawObjects' tests of a slot (LDA $0300,X before their BPL): a hold over the last object's
    # drawing ended; RedrawAndWaitFrame's wait (JSR $FF31): the same before it.
    (0xE9BE, 'bd 00 03', lambda s: jmp(s['wide_act1'])),
    (0xE9C7, 'bd 00 03', lambda s: jmp(s['wide_act2'])),
    (0xE9DA, 'bd 00 03', lambda s: jmp(s['wide_act3'])),
    (0xE9EF, 'bd 00 03', lambda s: jmp(s['wide_act4'])),
    (0xF41C, '20 31 ff', lambda s: jsr(s['wide_redraw'])),
    # DrawObject: its head (LDA $0560,X / AND #$10), its test of an object on another page (LDA
    # $13 / BCS / EOR / ADC / CMP #$68 / BCC: on to $EA34 within the band, $EA30 past it), its
    # on-screen flag cleared off the screen (LDA / AND / STA $0560,X), its draw test (LDA
    # $0560,X), a sprite's x (LDA $13 / CLC / ADC $01 / STA $0203,X and its tests: on to $EB8C
    # left out, $EB7E kept).
    (0xE9FE, 'bd 60 05', lambda s: jmp(s['wide_obj'])),
    (0xEA24, 'a5 13 b0', lambda s: jmp(s['wide_band'])),
    (0xEA4D, 'bd 60 05', lambda s: jmp(s['wide_flag'])),
    (0xEACC, 'bd 60 05', lambda s: jmp(s['wide_vis'])),
    (0xEB6C, 'a5 13 18', lambda s: jmp(s['wide_spr'])),
    # UpdateEnemies' next slot (bank 12, INC $EF / LDX $EF): back to the hack after its run of an
    # enemy made ahead.
    ((12, 0x805E), 'e6 ef a6', lambda s: jmp(s['wide_next'])),
    # SpawnEnemy's two calls (bank 8, JSR $80E4): an entry beaten in a margin not made again, an
    # enemy made ahead handed over.
    ((8, 0x8095), '20 e4 80', lambda s: jsr(s['wide_spawn'])),
    ((8, 0x80AE), '20 e4 80', lambda s: jsr(s['wide_spawn'])),
    # The AI's distance to the player: DistanceXToPlayer, CalcDirToPlayer's across part.
    (0xF374, 'ad 60 03', lambda s: jmp(s['wide_dist'])),
    (0xF3A0, 'ad 60 03', lambda s: jmp(s['wide_dir'])),
]
# The game's code the hack relies on: (place, length): the reset's next instruction, the
# routines it calls, the places its hooks go back to.
CHECKS = [(0xFE01, 0x01), (0xFF4D, 0x03), (0xC31D, 0x03), (0xE9BC, 0x03), (0xC9A7, 0x03),
          (0xEC81, 0x03), (0xF314, 0x03), (0xF32E, 0x03), (0xEA30, 0x04), (0xEA34, 0x03),
          (0xEB7E, 0x04), (0xEB8C, 0x04), (0xF3B7, 0x02), (0xEAD1, 0x03), (0xEA55, 0x03),
          ((8, 0x80E4), 0x06), ((8, 0x8442), 0x04), ((12, 0x800E), 0x02),
          (0xECC3, 0x0C), (0xFF31, 0x03),
          # the instructions the hooks stand for past their own bytes, the places they go back to
          (0xC0DF, 0x07), (0xC8F0, 0x03), (0xC03A, 0x02), (0xE9C1, 0x02), (0xE9CA, 0x02),
          (0xE9DD, 0x02), (0xE9F2, 0x02), (0xEA01, 0x04), (0xEA27, 0x09), (0xEA50, 0x05),
          (0xEACF, 0x02), (0xEB6F, 0x0F), ((12, 0x8061), 0x05), (0xF377, 0x14), (0xF3A3, 0x14),
          ((8, 0x90C7), 0x03), (0xC02C, 0x03), (0xC951, 0x04), (0xC0A0, 0x02)]
# The components: (component, label, label_fr, hooks).
AIDS = [
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', MARGIN_HOOKS),
    # Edge spawns: the generator's x page (bank 8, STA $0380,Y).
    ('margin_edge_spawns', 'Enemy generator at the widescreen edge',
     "Générateur d'ennemis au bord de l'écran large", [
         ((8, 0x90C4), '99 80 03', lambda s: jmp(s['wide_gen'])),
     ]),
    # No slowdown: the NMI's copy of the scroll for the split (LDA $FC / STA $7D).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC029, 'a5 fc 85', lambda s: jmp(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop after its camera's move (LDA $0360 / STA $27), and the
    # NMI's scroll write (LDA $2002), on every frame (no camera on a lag frame nor out of play).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC94E, 'ad 60 03', lambda s: jmp(s['wide_smooth_loop'])),
        (0xC09D, 'ad 02 20', lambda s: jmp(s['wide_smooth'])),
    ]),
    # Invincible: the health a hit takes (LDA $3A / SEC / SBC $FD16,Y: SBC #$00) and the health
    # the special move costs (bank 0, SBC #$06 twice: SBC #$00), and the life a fall into a pit
    # takes (bank 0 $8E28, DEC $3E: LDA $3E, the game's next instruction, its BPL then taken).
    ('invincible', 'Invincible (no health lost)', 'Invincible (aucun point de vie perdu)', [
        (0xF925, 'a5 3a 38 f9 16 fd', 'a5 3a 38 e9 00 ea'),
        ((0, 0x8776), 'a5 3a 38 e9 06', 'a5 3a 38 e9 00'),
        ((0, 0x8852), 'a5 3a 38 e9 06', 'a5 3a 38 e9 00'),
        ((0, 0x8E28), 'c6 3e a5 3e', 'a5 3e a5 3e'),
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
TABLES_START = 0x3520           # the charge scripts' RAM place ($5520)
PAGE1 = 0x2000                  # the zone's code page 1 (shown at $2800 with $500B bit 0)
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
    tables = os.path.join(build, 'tables.bin')
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        f'         TAB: start = ${TABLES_START:04X}, size = $02D0, file = "{wsl_path(tables)}"; }}\n'
        'SEGMENTS { CODE: load = CODE, type = ro; TABLES: load = TAB, type = rw; }\n')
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
    return open(binary, 'rb').read(), open(tables, 'rb').read(), sym


def table_writer(table):
    """Page 1 of the zone's code: the tables' bytes written to their RAM place (LDA # / STA abs for
    each, grouped by value), then RTS; the zone's code is seen by instruction fetches only."""
    out = bytearray()
    for value in sorted(set(table)):
        out += bytes([0xA9, value])
        for i, byte in enumerate(table):
            if byte == value:
                at = TABLES_START + i
                out += bytes([0x8D, at & 0xFF, at >> 8])
    out.append(0x60)
    assert len(out) <= 0x800, f'the tables\' writer ({len(out)} bytes) is past page 1'
    return bytes(out)


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + list(BUILD[4])
    code, table, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    assert used <= 0x1000, f'the code ({used} bytes) is past the zone'
    table = table[:sym['TABLES_END'] - TABLES_START]
    writer = table_writer(table)
    name, region, moved, originals, _ = BUILD
    result = hackpack.Pack(name, code[:0x1000] + bytes([0xFF]) * (PAGE1 - 0x1000) + writer,
                           region=region, mappers=MAPPERS)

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
    # makes those entries at their columns; so are the enemies made ahead, kept in the hack's RAM.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, tables {len(table)} by {len(writer)}, '
          f'{len(core.hooks)} core hooks), '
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
