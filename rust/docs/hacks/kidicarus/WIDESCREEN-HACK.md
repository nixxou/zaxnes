# Kid Icarus (USA, Europe): the widescreen hack

This document describes completely the modification of *Kid Icarus (USA, Europe)* that Zaxnes
ships as a built-in hack pack, and of its Rev 1 and the Rev 1's Virtual Console release. The
appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces.

Studied from the local disassembly in `kidicaruswide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: the mapper is
MMC1, not UNROM as `HANDOFF.md` says, and the sprite page is rotated, section 2).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Kid Icarus (USA, Europe)*, MMC1, 128 KiB PRG, CHR-RAM, 8 KiB PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `D9F0749F` |
| Pack | `ki-widescreen.zxpk` (format 2, NTSC, MMC1); `ki-rev1-widescreen.zxpk` (Rev 1, data CRC `D67FD6A6`), `ki-rev1-vc-widescreen.zxpk` (its Virtual Console release, `654EC7C0`) |
| Changes | new code in the zone fantome (`$2000`-`$3FFF`, 8 KiB, no zone data; the extension's registers and RAM at `$5000`-`$57FF`), hooks in the fixed bank (`$C000`) and in banks 2, 3 and 5; nothing in the game's free space |

## 2. The game

- MMC1: 8 banks of 16 KiB, the last fixed at `$C000`. The code bank at `$8000` is `$BE`: 2 for
  world 1 (vertical) and world 2 (across), 3 for world 3 (vertical) and the sky world, 5 for the
  fortresses, 1 and 6 for the title, the story and the menus.
- The world is `$012F` (0-3), the stage in it `$0130` (0-2; the fortress after the third). Worlds
  1 and 3 are vertical: one screen wide, closed on themselves across (Pit and the enemies walk off
  one side and come in at the other), scrolled up only (`$FD` the line, `$1A` the screen,
  counting down). World 2 and the sky world scroll right only: the camera is `$1B` x 256 + `$FE`,
  the screen at the left edge `$1B` - 1. A fortress is an 8 x 8 map of one-screen rooms (`$46` the
  room, `$70AF` the map in PRG-RAM), changed by a flip when Pit walks off one.
- The game runs in its NMI (a handler per mode, through `$6FFA`): the sprite copy first
  (`$EB2E`), the PPU's updates, the frame's logic, then `$C856` (the sound) last. Between two NMIs
  each stage loop (bank 2 `$8095` and `$9A38`, bank 3 `$8095` and `$9CD5`, bank 5 `$8094`) stirs
  the random number `$26` (`$EB21`) at each turn and tests `$AB` (bit 7: the stage cleared).
- Objects: `$0700`, one slot of 16 bytes (slots `$C0`-`$D8` of 8 bytes in world 2) per object: y at
  +0, the kind at +1, x at +3, all 8-bit on the screen. Pit is `$20`. Each object draws its
  sprites in the page's bytes of its slot (`$0200` + slot); at the frame's end `$EEB8` rotates the
  page (the 32 bytes at `$0260` swapped with those at `$43`, which steps through `$60`-`$E0`: the
  flicker) and `$EE9B` swaps them back before the next frame's drawing.
- World 2: when the camera moves, `$27` is 1 and every object's x is moved left by it (`$9F17`).
  Two lists place objects by the camera: the items (slot `$50`, `$AA07`: the entry at `$A1`, made
  at the camera `screen x 256 + column x 16` exactly, if the slot is free; skipped once passed)
  and the moving platforms (kind `$78`, `$A936`: each of the slots `$60`-`$90` has a list of 8
  entries, an entry made at its camera exactly, at x `$F8`, whatever the slot held).
- Waves: when the four slots `$60`-`$90` are free, world 2 (`$9F54`) and the sky world (bank 3
  `$A202`) make a wave of four of the kind the screen's entry names (`$BC3F`, `$BEF7`, by
  `$04D1`); each member waits (state 0) for its time, then is made where its kind is made. World
  2 has a second wave in the 8-byte slots `$C0`-`$D8` (`$A597`, `$BCF9`). Where each kind is
  born:

  | World | Kind | Born | Time |
  |---|---|---|---|
  | 2 | `$40` | x `$F0`, y `$A0` (`$9E0E`) | `(slot + frame) & $7F` = 0 (`$9EE6`) |
  | 2 | `$28` | x `$F7`, y `$9A` (`$A3A4`) | the scroll `$FE & $60` = `((slot - $60) & $30) x 2` (`$A425`) |
  | 2 | `$38` | x `$F0`, y the frame x 16 on a free tile (`$A0CC`) | `$FE & $60` = `(slot - $60) x 2 & $60` (`$A136`) |
  | 2 | `$48` (slot `$C0`) | x `$F7`, y the frame x 16 - 8 over ground (`$A6DF`) | at once, on a free tile (`$A78A`) |
  | 2 | `$20` | y 0, x random (`$26`, `$A533`): from the top | timer |
  | 2 | `$50` | y `$F0`, x `$40` + 2 (slot - `$60`) (`$9FBC`): from the bottom | `(slot - $60) x 2` = frame (`$A03C`) |
  | 2 | `$10` (`$C0`-`$D8`) | a pot of the screen (`$A65B`: a cell sampled from the frame counter holding tile `$6F`) | |
  | 2 | `$18` (`$C0`, `$D0`) | Pit's x +/- `$20`, his y (`$A24D`) | timer |
  | sky | `$30` | x 8, y by slot (`$A0DD`; `$A090`) | `(slot + frame) & $7F` = 0 (`$A1AB`) |
  | sky | `$40` | x `$F7`, y Pit's when the wave was made (`$75`; `$A090`) | the same |
  | sky | `$38` | x `$F0`, y `$80` (`$A3BE`) | the scroll `$FE` = `$20` + (slot - `$60`) x 2 (`$A455`) |
  | sky | `$20` | the page's column x = `$D7 - $FE`, y `$30`, falling (`$A6E5`) | `(slot - $60) & $30` = frame & `$3F` |
  | sky | `$50` | y `$F0`, x `$40` + 2 (slot - `$60`) (`$A2B9`): from the bottom | `(slot - $60) x 2` = frame (`$A3A1`) |

  A vertical stage's wave (slots `$C0`-`$D8`, `$8EBC`, `$7D3A` by screen) and the kind `$68` (at
  its list's height and column, `$8F09`) are born at fixed places inside the screen (bank 2
  `$81A2` x `$20`, `$84DF` `$50`, `$881A` `$20`, `$89D9` `$B0`, `$8B7B` `$80`, `$8F5B` `$80`,
  `$9B30` `$34`; bank 3 for world 3 `$81A3`, `$84B8`, `$87EE`, `$8BBE`, `$8E16`, `$9200`), the
  flyers such as the Monoeyes included: a vertical stage has no side edge to enter from, it closes
  on itself across (what leaves one side comes in at the other). A fortress's enemies are made
  with its room, in the room (bank 5: `$8154`, `$92B3`, `$A82B`, `$A967`, `$B8C2`; `$B058` x `$F0`
  is the boss room's guardian, in its room).
- Collisions are 8-bit compares of screen coordinates: an arrow's hit (`$D941`/`$D95C`), a touch
  (`$D963`), Pit's touch (`$DA09`). Pit's arrows (slots `$38` and `$3C`, each two sprites: its
  page bytes and 8 bytes on, `$D501`) are removed at x `$FC` and more (`$D675`), on their timer
  (127 frames in the sky world) or past `$40` of distance elsewhere (`$E035`).
- Pit's health is `$A6`. A touch or a shot takes its amount from a table (`$DB2E`); the hurting
  tiles take 1 every 32 frames (`$CFA3`); the sky world's damage `$07FF` (bank 3 `$B149`). A fall
  ends a life. Paused is `$38` = 2; the buttons pressed this frame `$18` (Select `$20`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/kidicarus.rs`):
  - a vertical stage is one screen wide: its margins are black (owner, 2026-12-30: drawing the
    stage's other side there, as the stage closes on itself across, showed the centre's own
    content again on both sides). The pack sets the background extents to 0 there (`$5004`,
    `$5005`, at the frame's end; `$FF` elsewhere) and draws no sprite there; the decoder must
    give those rows empty margins too (section 6: a change of the Zaxnes decoder);
  - world 2 and the sky world: the screens around, decoded from the ROM the way the game decodes
    a screen into its buffers (bank 2 `$AE60` / bank 3 `$B8A2`: the attribute fill, then
    structures placed at a cell until `$FD`, each structure rows of metatiles until `$FF`, their
    attribute bits; a metatile 4 tiles), from the stage's list of screens (`$BB04`; the sky
    world's `$BE7C`, its screens 1-12 looping until 50 enemies are down, `$C9`);
  - a fortress: the rooms left and right of the screen's on the map, built as the game builds a
    room (bank 5 `$916F`: the same decoder with the fortress's tables in PRG-RAM, the openings of
    its walls `$955F`, its changed cells `$960E` from the list `$71BD`, attribute row 6 cleared);
    a side with no room on the map is empty; nothing while a room is being changed (`$3A`);
  - every row is checked against the centre (30 of 32 tiles): the title, the menus, the status
    lines and the transitions keep empty margins.
- **The frame's end** (`$C856`, the NMIs' last call, in place of `LDA $B6 / PHA`): with no
  margin, nothing (20 cycles: no objects' margin, no margin object's tile read). Otherwise the margin asked for (248 at most), the CPU time, the
  extension's sprite layout (second sprite page, high bytes kept per page), the page declared,
  then the sprites (below), each place in the page mapped through the rotation (`$43`). The
  tables are first cleared, 16 bytes a frame for 16 frames, the second page off meanwhile. Not in
  the NMI's first part: what it writes to the PPU must stay within the vertical blank.
- **Enemies and items in the margins** (`margin_enemies`, on; the objects' margin OM = the
  margin, 248 at most):
  - in a vertical stage nothing: its margins are black (above). Until 2026-12-30 each sprite of
    the stage's objects was drawn again at x - 256 or x + 256, with the stage's other side; the
    owner's movie showed Pit twice, and that code is gone;
  - in world 2 an entry of the two lists whose camera is within OM ahead is in the right margin,
    at the place the camera brings it to the game's (x 256 + Q - C for an item, `$F8` + Q - C
    for a platform, Q the entry's camera, C the camera now), until the game makes it there;
  - in world 2 and the sky world, an object the game removes at the left edge (`$DD2B`, every
    removal; its sprites all below 16 or wrapped from 240) is drawn on as it was, moving with the
    camera, until past the left margin (8 such pictures at most); a sprite of an object across
    the screen's edge (x from 240 and the sprite wrapped below 16, or the other way) is drawn in
    the margin it is in, not at the other edge.
- **Asleep, tint, reserve, slotless** (world 2's list objects):
  - with `margin_freeze` and `margin_freeze_slotless` on (both off by default), an entry ahead is a
    picture: the game's own drawing of its sprite set (`$C667` set `$1B` for a platform, `$19` or
    `$C4CD` set `$36` for an item, as `$A9F4` and `$AA98` pick them) in a scratch slot (`$E0`,
    its object bytes and sprites put back after), copied to the second page; it takes no slot, and
    the game makes the object at Q as the original does, its slots untouched;
  - `margin_freeze_tint` draws the pictures and the asleep objects in grey;
  - with `margin_freeze_slotless` off, an asleep platform ahead takes its slot (made as `$A97B`
    makes it), its handler not run (`$A9A4`): drawn at its place, the game making it again at Q;
  - with `margin_freeze` off, a platform ahead is awake in its slot: its handler runs as if at x
    `$F8` (its place at the screen's edge; it moves up and down only), then it is drawn at its
    place; at Q the game's maker (`$A97B`) finds it in its slot for that entry and does not make
    it again: the platform goes on at its y and with its data byte, its x `$F8`;
  - `margin_reserve` (on): a platform ahead holds one of the slots `$60`-`$90` only while the game
    keeps one of the other three busy (with an object of its own, not another margin platform):
    when the other three free it gives its slot back at once (a picture again), so that the
    game's wave of four (all four free, `$9F54`) is never held back. Off, it keeps its slot until
    the game makes it;
  - the items do not act: they are pictures whatever the options;
  - a margin object in a slot is kept out of every collision (`$D948`, `$D963`, `$DA09`: no hit
    when the object or the other one is one), its x high byte in hack RAM; Pit's footing on a
    platform (`$E0BC` calls `$DAB1` for each platform slot, on 8-bit x and y) is tested for a
    margin platform on its 16-bit x (in place of that call at `$E0C5`): never at its low byte.
- **World 2's map of the screen ahead**: the game keeps two screens decoded (`$0500` and
  `$05F0` by the parity of `$1B`, `$AAE1`: the screens `$1B` - 1 and `$1B`); the hack decodes the
  next one (`$1B` + 1, from the stage's list `$BB04`) into hack RAM (`XMAP`, 240 cells) once per
  screen, with the game's own builder (bank 2 `$AE66`, its zero page `$49`-`$67` and `$04CD`-
  `$04D0` saved and put back). The tile read `$AAE1` (in place of `STA $02 / STY $03`) reads the
  game's buffers for the game's objects; for a margin object (its x past 256) the cell at its
  true x in its screen: the game's buffers, `XMAP`, or empty cells past it.
- **The waves born at the edges** (`margin_edge_spawns`, on; world 2's `$40`, `$28`, `$38`, `$48`
  and the sky world's `$30`, `$40`, `$38`): a waiting member is at the wide view's edge, where it
  reaches the screen's edge when and where the game makes it: the timed ones 2 pixels a frame
  before their time (x = the edge + 2 x the frames left, or - for the sky's `$30` at the left),
  the scroll ones at the camera's distance to their scroll (x = the edge + the scroll left; for
  world 2's bands, within 128, none while the scroll is in its band). Their slot is the wave's,
  taken by the game when it made the wave:
  - with `margin_freeze` on, a picture there (the game's drawing of its set: the sky `$91`/`$93`,
    `$40`/`$42`, `$46`; world 2 `$55`, `$50`/`$52`, `$64`/`$66`, at y `$78` for world 2's `$38`,
    whose y the game picks at its making), greyed with `margin_freeze_tint`; the game makes it as
    the original, its slots untouched;
  - with `margin_freeze` off, made at once in its slot (the game's own maker: sky `$A090` and
    `$A3BE`, world 2 `$9E0E`, `$A3A4`, `$A0CC` with `$A0B7`), awake: its handler (hooked at its
    move with the camera, sky `$A0EC`, `$A3F6`, world 2 `$A0F5`, `$A3E3`, or at its removal test,
    world 2 `$9E39`) runs it 16 pixels inside its edge, its move of the frame added to its 16-bit
    x and its sprites moved there; it is handed to the game at that place, and removed 32 pixels
    past the wide view. Out of Pit's and the enemies' collisions; Pit's arrows hit it in its
    margin with `pit_attacks_4_3` off;
  - `margin_reserve` and `margin_freeze_slotless` change nothing for them: no slot is taken that
    the wave did not already hold;
  - world 2's `$48` (slot `$C0`, eight sprites, `$A78A`): the game makes it at x `$F7` the frame it
    finds a y there (`$E053`: a free tile with ground under it, `$04D3`-`$04D6`). With the edge
    option and a margin its making waits (in place of `JSR $A6DF`): the hack holds it at the wide
    edge, at x 16 = `$F7` + OM, moving with the camera and walking in at its own speed (a quarter
    of a pixel a frame, so that it comes even with Pit standing still), its y found the game's
    way at each tile column (`$E053` on the tile read at the true position, so the screen ahead's
    `XMAP`); when it reaches `$F7` the game makes it there, on the y the rule finds at that place
    (none: the game makes it as the original). With `margin_freeze` on, a picture
    meanwhile (the game's drawing `$A812`, greyed with the tint); off, made at once in its slot at
    the wide edge, awake: its handler (`$A6FC`) walks it on the tile reads at its true x, handed to
    the game at x `$E7` or wherever it walks in.
- **Pit's arrows** (`pit_attacks_4_3`, off by default; on: removed at the screen's edge as the game removes them,
  `$D675`). Off, in world 2 and the sky world with a margin: at that test (in place of `LDA
  $0703,X / CMP #$FC`) the arrows `$38` and `$3C` fly on across 256 (a 9th bit of x, set from Pit's
  side when the arrow is new: its kind seen going from 0 to `$8x`, not its timer, which starts at
  `$0F`/`$10` in world 2, `$D3CF`), removed past the wide view; both their sprites drawn there; the
  9th bit cleared at every removal (`$D69D`, where `$D67C`, `$D683` and `$D694` lead) and updated
  after the frame's move (the edge test runs before it, at `$D675`; the move at `$D6AB`), so the
  frame it crosses 256 it is drawn where it is; in world 2
  the arrow's tile test (`$D68F`, `JSR $E035`: x + 4, y + 6) reads at its true position (the
  screens around and `XMAP`), so it stops on a margin's wall; in its margin an arrow hits a margin
  object of the same side (`$D963`: the game's distances, y within 12 and x within 8, on the
  arrow's x and the object's 16-bit one; the hit leaves the test as the game's does).
- **No slowdown** (component `no_slowdown`, on): the NMIs' sprite copy (`$EB2E`, in place of
  `LDA #$00 / STA $2003`): overclock 255 first. Off, the frame's end asks for 48 lines with an
  objects' margin and 4 without (section 5).
- **Smooth scrolling** (component `smooth_scroll`): each stage loop's stirring (in place of
  `JSR $EB21`), the NMI's work done: in a vertical stage y = screen x 240 + line (`$1A`, `$FD`;
  modulo 65536, decreasing as Pit climbs); in world 2 and the sky world x = (`$1B` - 1) x 256 +
  `$FE`; in a fortress (rooms of one screen) nothing. Zaxnes smooths only the motion across
  today; the vertical camera is reported for when it does.
- **Level select** (component `level_select`): each stage loop's call after its end test (in
  place of `JSR $E198`): paused, Select clears the stage as its end does (bit 7 of `$AB`): the
  next stage, the fortress after the third, the next world after the fortress. In the sky world
  first the flight on to Medusa (`$C9` = 50, the count of enemies down its screens loop for,
  `$B61E`), then, there, its end. The story flags (the items, the score) are not changed.
- **Invincible** (component `invincible`): `SBC ($00),Y` at `$DB2E` becomes `SBC #$00` (touches
  and shots), `DEC $A6` at `$CFA3` NOPs (the hurting tiles), bank 3 `SBC $07FF` at `$B149`
  `SBC #$00` (the sky world). A fall still ends a life (the label says so). No debug invincibility
  nor stage select was found in the disassembly (no dead test of the controller in the stages'
  code), so the aids are the hack's own.

Not here, for this game:

- **The margins of a vertical stage** (A1, A2): the stage is one screen wide and closes on itself
  across, so there is no level beside the screen; showing its other side there repeated the
  centre, which the owner rejected (movie of 2026-12-30): the margins are black, without objects.
- **Attacks limited to 4:3** (A4) in a vertical stage and a fortress: a vertical stage has no
  margin to reach (black, above), and an arrow past the edge would be an arrow going round the
  stage, which the game does not do; a fortress's margins are other rooms, whose enemies the game makes only
  when Pit enters them. The option acts in world 2 and the sky world (above).
- **Edge spawns** (A5) in the vertical stages and the fortresses: nothing is born at a side edge
  (the table of section 2: fixed places inside the screen, a vertical stage closing on itself, a
  fortress's room its screen). World 2's and the sky world's kinds not at a side are not moved:
  from the top or the bottom (`$20`, `$50`), out of the screen's pots (`$10`), by Pit (`$18`), at
  the page's column (the sky's `$20`).
- **Enemies in a fortress's margins** (A2, A3, A6): a room's enemies are made when Pit enters it
  (all eight slots, state `$48`, bank 5), and fly within it; the rooms of the margins have none in
  the game's state, so none is drawn (no picture of enemies that do not exist).
- **Asleep, reserve, slotless in a vertical stage** (A3, A6): nothing is made ahead across (the
  enemies come by height, and the margins are black).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects drawn in the margins: world 2's items and platforms ahead, the objects leaving left, the sprites across the edges (a vertical stage's margins are black, without objects) |
| `margin_freeze` | 5 | off | world 2's platforms ahead asleep (not run) until the game makes them; the waves at the wide edges pictures until the game makes them (off: awake in their slots) |
| `margin_freeze_tint` | 6 | off | the asleep objects and the pictures in grey |
| `margin_reserve` | 9 | on | world 2's margin platforms give their slots back as soon as the game's wave of four could come |
| `margin_freeze_slotless` | 10 | off | an asleep platform takes no slot: a picture until the game makes it |
| `margin_edge_spawns` | 8 | on | the waves born at the screen's edges (world 2 with its `$48`, the sky world) come from the wide view's edges |
| `pit_attacks_4_3` | 7 | off | Pit's arrows end at the screen's edge; off, in world 2 and the sky world they fly into the margins, hit what is there and stop on world 2's walls there |
| `invincible` | 1 | off | touches, shots, hurting tiles and the sky world's damage take nothing; falls still end a life |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes: y in a vertical stage, x across |
| `level_select` | 4 | off | paused in a stage or a fortress, Select: the next stage (the sky world: on to Medusa, then its end) |

With a margin of 0 the game is the original (section 5); with every option off and a margin, the
original's objects on the screen only.

## 5. Checks

- **Margins**: 2-1, 2-2 and 2-3 (continuous with the
  centre on both sides as the camera moves; the start's left margin empty), the sky world, the
  fortress of 1-4 (its rooms left and right, the openings and the changed cells of each, the room
  change's 50 frames with empty margins).
- **Vertical stages, the owner's movie** (2026-12-30, Rev 1, 152 frames of stage 1-1, its note
  at frame 152: the left and right margins show the centre's content, they should be black): the
  movie replayed with the new pack, margin 128 and its options (781): Pit no longer drawn again in
  the left margin (he was at x - 256 with the old pack), no sprite in either margin; the
  background extents 0 there. The background tiles still shown there are the Zaxnes decoder's
  (`vertical()`, section 6): they go when it is changed. The same at frame 4000 of the parity run
  below (stage 1-1, Pit at x 34: drawn once, where the old pack drew him again at 290). With every margin option on, the RAM of
  that 4000-frame run against the old pack differs only in the random number `$26` and what it
  picks (D11) and the lag frames the overclock absorbs; the fortress of 1-4 (frame 3500 of a run
  through the stages by `$AB` writes) gives the same picture with the old and the new pack, world
  2-1 its margins and its objects as before (screen 1, the right margin's level and picture).
- **World 2's lists**: 2-3, the platforms of screen 5 drawn grey in the right margin, moving left
  with the camera, white at the screen's edge where the game makes them; the harp of 2-1 likewise
  (it shows one frame late at the hand-over: the frame the game makes it, at x 0, it draws
  nothing, as in the original). The objects the game made over 2400 frames of 2-3, with margin 0
  and 128 (defaults): the same seven platforms, the same slots and x, at the same cameras.
  `margin_freeze` off: the platform ahead in slot `$70` moves up (y `$7C`, `$74`, `$6D`) in the
  margin; `margin_freeze_slotless` off: in its slot, y `$80` kept; defaults: the slot left to the
  game.
- **Leaving**: 2-1, the harp and the Rokman drawn on in the left margin after the game removed
  them at the edge.
- **Invincible**: 1500 frames of 2-1 into the enemies: health 7 kept, 7 to 5 without. The hurting
  tiles: 2-1 with the free cells of the screen's map (`$0500`-`$06DF`) made hurting tiles (`$30`)
  under a still Pit: health 7 to 0 and a life lost in 240 frames without, 7 kept for 300 with.
- **The waves at the wide edges**: the sky world (stage 4-1 from a play, its screens 2, 7 and 10
  for the kinds `$30`, `$40`, `$38`) and world 2 (two of its stages, waves of `$40`, `$28` and `$38`
  written into the slots): with the defaults the members waiting drawn grey at the wide edge,
  the timed ones coming in 2 pixels a frame, the `$38`s still with the camera, each reaching the
  screen's edge as the game makes it there. Against margin 0 without the pack over 600 frames
  (sky, screens 7 and 10) and 300 (world 2): the RAM the same but `$26` (with world 2's `$40`,
  whose path the random number picks, its data byte as well). `margin_freeze` off: the sky's
  `$30` of slot `$60` made at the wave at x -28, run at x 24, handed at 24; the sky's `$40` at
  x 309, handed at 231; the sky's `$38`s bobbing in the right margin, handed at 224; world 2's
  `$40`s and `$28`s woken in the right margin and handed at the edge. `margin_edge_spawns` off:
  nothing at the edges (the sky, screen 7: the only change against the defaults the picture at
  x 279-294). Rev 1: the sky world reached by the level select, its kind `$30` wave drawn at the
  left edge with the defaults, awake and handed at x 24 without `margin_freeze`.
- **World 2's `$48`** (2-3, the four `$48`s of its waves written in): with the defaults and Pit
  standing still, the picture at x 374 walking in a quarter of a pixel a frame, its y `$B8`,
  `$C8` then `$B8` again with the ground, the game making it at x `$F7` 530 frames later and it
  walking on at the same speed; with Pit walking right, made 160 frames after; `margin_freeze` off, made awake at x
  `$177`, walking in the margin (whole there at x 490), handed at `$E7`. The screen ahead's map
  (2-1, screen 2 decoded while screen 1 is the camera's): its 240 cells the same as the game's own
  build of screen 2 one screen later.
- **Platforms** (2-3, screen 4): Pit's y put on a margin platform's at its low-byte x near Pit's:
  no contact (the footing test on the 16-bit x). `margin_reserve`: slots `$60`, `$80`, `$90` freed
  while the margin platform holds `$70`: the slot given back that frame and the game's wave of four
  made the next; off, the margin platforms keep their slots. `margin_freeze` off, at the hand-over:
  no re-making at y `$80`, the platform going on (y `$42`, `$42`, `$41`), its data byte `$C0`, x
  `$F8` to `$F7`.
- **Pit's arrows** in world 2 (2-2, `pit_attacks_4_3` off, the arrows' timer written to `$E8`): an
  arrow into the right margin (x 257-281, its sprite at x 392), its 9th bit set the very frame
  its x goes from `$FE` to `$01` and drawn there (x 385), removed by its timer; the next
  arrow drawn at Pit, not at the old one's side; on, removed at `$FE` as in the original.
- **Pit's arrows**: the sky world, Pit at x 245 shooting right at a `$40` coming in awake:
  `pit_attacks_4_3` on, the arrows removed at x 253 (`$FD`); off, both arrows (and their second
  sprites) flying on to x 393, the `$40` hit at x 281 (its health 2 to 1, then with health 1
  killed there, the kill counted, `$C9` 0 to 1); shooting left from x 34, the arrows across 0 to
  -130 and removed.
- **Level select**: 1-1 to 1-2 and on; 2-1 to 2-2, 2-3, the fortress 2-4, then world 3; the sky
  world to Medusa's part (`$C9` = `$32`).
- **Smooth scrolling**: world 2, 600 frames: the reported x against the picture's scroll, a
  constant offset of 256 on all 519 frames the camera moved (neither late nor early). Stage 1-1
  climbing, 300 frames: the reported y equal to `$1A` x 240 + `$FD` of the frame each frame
  (e.g. `$EEDD` at screen `$FE`, line `$FD`); the probe caught a half-written `$FE00` on 3 frames
  (the high byte written before the low).
- **Parity, 2026-12-30** (the new pack, Rev 1, `zax-harness` with `probes/press_parity.txt`): 4000
  frames from power-on at margin 0 against the ROM without the pack: CPU RAM `$0000`-`$07FF` the
  same at every one of the 4000 frames (the stack page left out), `$26` included.
- **Parity**: 4000 frames from power-on (title, story, stage 1-1, walking and jumping), against
  the ROM without the pack: at margin 0, the frame counter the same at every frame and the RAM and
  PRG-RAM the same at frames 1000, 2000, 3000 and 4000 but the random number `$26` (stirred
  between NMIs by the stage loop, a few cycles fewer each frame: REQUIREMENTS D11) and the
  stack's bytes. With the final hooks (tile reads, the arrows', the footing, the maker, `$48`),
  from states of 2-2, 2-3 and the sky world saved without the pack (reached from power-on, the
  stages cleared through `$AB`), 900 frames each (walking, jumping, shooting) against the ROM
  without the pack, at margin 0 and at margin 128 with every option off: the RAM the same but
  `$26` and the stack until the game first takes something from `$26` (in world 2 an enemy's x,
  `$A548`, its path), from where it goes its own way (D11), in every stage of world 2 alike; in
  the sky world over the 900 frames. No difference came before such a use of `$26`.
- **CPU time**: with an objects' margin and `no_slowdown` off, 48 lines; without, 4. Over 2400
  frames of 1-1 and of 2-3, against margin 0 with the same inputs: never a frame behind (the
  game's own lag frames are sometimes absorbed: a frame ahead). The stirring (`$EB21`-`$EB2D`) is
  the catalogue's idle loop, so that the overclock does not stir the random number more.
- Rev 1 and its Virtual Console release: the fixed bank's code from `$C025` on is moved, by `$38`
  from the hurting tiles (`$CFDB`, `$D980`, `$D99B`, `$DA41`, `$DB66`, `$DD63`, `$EB59`, `$EB66`,
  `$E1D0`); bank 3's sky world 5 bytes earlier (`$B144`, its tables `$BE77`, `$BEC1`, `$BCA3`,
  the decoder's `REV1`); banks 2 and 5 at the same places, their calls changed. The builder takes
  each build's places (`configure`) and checks every hook's bytes; both played into stage 1-1 at
  margin 128 with every option on: every part found, the margins and the sprites drawn.
- The Japanese original (Famicom Disk System, *Hikari Shinwa*) is another format, not a
  cartridge build.

## 6. Limits

- World 2's `$48` held at the wide edge walks in at a quarter of a pixel a frame (its speed
  `$0A` from `$BE96`, as the game moves it) whatever the terrain; its y is found again at each
  tile column, the old one kept for the picture where there is no ground.
- An awake wave member (`margin_freeze` off) comes in sooner than the original's (it starts at
  the wide edge at its first speed instead of waiting); world 2's `$38` woken so takes y `$78`
  without the game's test of a free tile. One killed in a margin by an arrow
  (`pit_attacks_4_3` off) ends there, its heart there too, out of Pit's reach.
- The sky's `$20` whose page column is past x `$F7` (the scroll from `$D8` on) is removed by the
  game at once (`$DD08`), as in the original; it is not made in the right margin either.
- World 2's other enemies (from the top or the bottom, out of the pots, by Pit) live in the
  screen's coordinates only: the pots of the margins give no snake.
- No sprite in the vertical margins (the extension has no y high byte).
- **Needs a Zaxnes change** (core, not in the pack): the decoder still draws a vertical stage's
  row around in both margins (`wide_decode/kidicarus.rs`, `decode_row`: `STAGE_BANK if world == 0`
  and `SKY_BANK if world == 2` call `vertical()`). Those two arms must give nothing (keep the
  `true` return: the rows are decoded with empty margins, black), and `vertical()` and the module
  doc's paragraph on the vertical stages go. The catalogue's comments (`builtin_patches.rs`,
  `KI_USA` and `KI_USA_OPTIONS`) speak of the vertical stages' rows around and of their sprites
  drawn again: to be reworded. The pack's extents 0 keep the margins black also if the decoder
  leaves those rows undecoded instead (the nametables' plane would show the same screen again).
- The sprites of the margins share the console's 64 sprites with the screen's and the second
  page's 64: more flicker when many objects show.
- A picture leaving left moves with the camera only, its last pose; it is removed past the left
  margin.

---

## Appendices

The decoder change was made in Zaxnes 2026-12-31 (commit 4981844c): the vertical stages' rows decode with black
margins; frame 152 of the movie shows them black.

### A. `src/wide.s`

```asm
; Kid Icarus (USA, Europe) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome (8 KiB, $2000-$3FFF, no zone data), which Zaxnes shows
; to instruction fetches only from power-on, the extension unlocked; the game's data reads there
; still reach the PPU, so the code reads no data of its own (immediates, the extension's RAM, and
; the game's own tables in ROM). Its registers and RAM are at $5000-$57FF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/kidicarus.rs): the horizontal
; stages' screens, the fortresses' rooms left and right. A vertical stage is one screen wide: its
; margins are black (owner, 2026-12-30), the background extents 0 there and no sprite drawn there.
;
; The game runs in its NMI; between two NMIs a stage's loop stirs the random number $26 at each
; turn ($EB21). The widescreen's frame work runs at the NMI's last call ($C856), after the game's
; logic; it costs 20 cycles a frame with no margin, more with one: the stir loop turns a little
; less, so the random number differs from the original's (REQUIREMENTS D11); the frames, the
; objects, the level and the player do not otherwise.

EXT             = $5000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: how far left of x = 0 the background may show
WIDE_RIGHT      = EXT + $005    ; W: how far right of x = 255 the background may show
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: second sprite page; bit 5: high bytes kept per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites of 4 bytes
PAGE2_HI        = EXT + $400    ; its high bytes at +4n, flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATT43       = $80           ; bit 7: pit_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (second byte): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9 (second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (second byte): margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 48            ; the scanlines of CPU time the margins' sprites and pictures take
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 4             ; without an objects' margin: the frame's settings
.endif

; Hack RAM ($5200-$52FF and $5500-$57EF: $5300-$54FF is the second sprite page).
WV_M            = EXT + $200    ; the margin of this frame
WV_OM           = EXT + $201    ; the objects' margin (0: margin_enemies off or no margin)
WV_MODE         = EXT + $202    ; 0 none, 1 a vertical stage, 2 world 2, 3 the sky world
WV_P2N          = EXT + $203    ; the second page's sprites placed this frame
WV_P2OLD        = EXT + $204    ; and the last frame
WV_LO           = EXT + $205    ; scratch
WV_HI           = EXT + $206
WV_TL           = EXT + $207    ; a picture's x, 16 bits
WV_TH           = EXT + $208
WV_TINT         = EXT + $209    ; the picture's sprites greyed (1) or not (0)
WV_K            = EXT + $20A    ; loop counters
WV_E            = EXT + $20B
WV_D            = EXT + $20C
WV_INIT         = EXT + $20D    ; $A5 once the tables are cleared
WV_SX           = EXT + $20E    ; scratch: a slot
WV_N            = EXT + $20F
WV_LG           = EXT + $240    ; a sprite's place in the slots' order
WV_OI           = EXT + $241    ; scratch of oam_of
WV_XHIF         = EXT + $242    ; a margin object was made (xhi_clear to do out of world 2)
WV_ARL          = EXT + $243    ; 2 bytes: the low byte of x of Pit's arrows $38 and $3C last frame
WV_GY           = EXT + $245    ; scratch of gate_touch
WV_PAIR         = EXT + $2A5    ; slot_hi, sky_post: an 8-byte slot's pair of sprite pairs
WV_SHOW         = EXT + $246    ; slot_hi: 1 a wave's margin object (shown on the screen too)
WV_ARK          = EXT + $247    ; 4 bytes: an arrow ($38 + 4n) seen alive (0: the next one is new)
WV_CTXF         = EXT + $24B    ; tile_read: 1 one read, 2 until cleared, at x + WV_CTH:WV_CTL
WV_CTL          = EXT + $24C
WV_CTH          = EXT + $24D
W48_HOLD        = EXT + $24E    ; world 2's kind $48 held at the wide edge
W48_Y           = EXT + $24F    ; its y there (0: none found yet)
W48_XL          = EXT + $2A0    ; its 16-bit x
W48_XH          = EXT + $2A1
XMAP_OK         = EXT + $2A2    ; XMAP built for the screen XMAP_SCR of the stage XMAP_STG
XMAP_SCR        = EXT + $2A3
XMAP_STG        = EXT + $2A4
W48_SUB         = EXT + $2A6    ; its walk's fraction of a pixel (a quarter a frame)
W48_COL         = EXT + $2A7    ; the tile column ((x + 8) / 16) its y was found for
WV_SAVE2        = EXT + $2C0    ; 8 bytes: the object bytes SCRATCH + $10 (the pictures' upper halves)
WV_TMP          = EXT + $2C8    ; 4 bytes: the game's temporaries kept
XMAP            = EXT + $700    ; 240 bytes: the tiles of world 2's screen $1B + 1 ($5700-$57EF)
XATTR           = PAGE2 + $C0   ; its attributes, built in the second page's last 16 sprites
WV_SAVE         = EXT + $210  ; 16 bytes: the scratch slot's object bytes
WV_OAMSV        = EXT + $220    ; 32 bytes: the scratch slot's sprites
WV_QL           = EXT + $250    ; by slot / 16: the list entry of a margin object in that slot
WV_QH           = EXT + $260
WV_SLT          = EXT + $270    ; by slot / 16: the x its sprites were drawn at, 16 bits
WV_STH          = EXT + $280
WV_STN          = EXT + $290    ; by slot / 16: greyed
WV_ZP           = EXT + $2B0    ; 16 bytes: the zero page $00-$0F the pictures' drawing uses, kept
WV_XHI          = EXT + $500    ; by object offset: the high byte of a margin object's x
LEAVE           = EXT + $600    ; 8 records of 32 bytes: a picture of an object leaving left
LEAVE_N         = 8

; The game.
PPU_CTRL        = $2000
OAM_ADDR        = $2003
OAM_DMA         = $4014
.ifndef STIR
STIR            = $EB21         ; the stage loop's stirring of the random number (Rev 1: $EB59)
.endif
.ifndef PAUSE_TASK
PAUSE_TASK      = $E198         ; the stage loop's call the level select goes on to (Rev 1: $E1D0)
.endif
SOUND_BANK      = $B6           ; the bank in use, which the frame's last call ($C856) keeps
SOUND_GO        = $C859         ; that call after its LDA $B6 / PHA
DRAW_SET        = $C667        ; draws sprite set A at the object X's place (OAM $0200 + X)
DRAW_SET2       = $C4CD         ; the same for the sets of $C529's table
K78_BODY        = $A9A9         ; bank 2: the rest of the kind $78 handler
.ifndef PIT_TOUCH_GO
PIT_TOUCH_GO    = $DA0D         ; the player's touch test after its first test (Rev 1: $DA45)
PIT_TOUCH_NO    = $DA05         ; its "no touch" exit (Rev 1: $DA3D)
.endif
; The sky world (bank 3; Rev 1: 5 bytes before) and the fixed bank's removal (Rev 1: $DD55).
.ifndef SKY_INIT_LR
SKY_INIT_LR     = $A090         ; a wave's kind $30 or $40 made at its edge (y, x, speeds)
SKY_Y30         = $A0DD         ; the kind $30's y by slot
SKY_BODY        = $A0EF         ; the kinds $30 and $40's handler after its JSR $A1D4
SKY_INIT_38     = $A3BE         ; the kind $38 made at the right edge
SKY_BODY_38     = $A3F9         ; its handler after its JSR $A1D4
SKY_SCROLL      = $A1D4         ; an object moved with the camera (x - $27)
REMOVE          = $DD1D         ; an object removed
REMOVE_TEST     = $DD08         ; an object removed when at x or y $F8 and more
.endif
; World 2 (bank 2).
W2_INIT_40      = $9E0E         ; the kind $40 made at the right edge
W2_INIT_28      = $A3A4         ; the kind $28
W2_INIT_38      = $A0CC         ; the kind $38, then its speeds ($A0B7)
W2_INIT_38B     = $A0B7
W2_BODY_40      = $9E3C         ; their handlers after the patched call
W2_BODY_28      = $A3E6
W2_BODY_38      = $A0F8
W2_SCROLL       = $9F17         ; an object moved with the camera (x - $27)
W2_INIT_48      = $A6D7         ; the kind $48's data and speeds
W2_Y_48         = $A6DF         ; its y (the frame x 16 - 8) and x $F7
W2_DRAW_48      = $A812         ; its drawing (its upper half from the slot + $10)
W2_BODY_48      = $A6FF         ; its handler after its JSR $9F17
W2_SCREENS      = $BB04         ; the stages' lists of screens
W2_BUFFERS      = $BAF4         ; the game's two map buffers ($0500, $05F0)
W2_BUILD        = $AE66         ; a screen built from its data ($49) into the map at $62
.ifndef ARROW_TILE
ARROW_TILE      = $E035         ; an arrow's tile read (Rev 1: $E06D)
PLAT_TEST       = $DAB1         ; an object on a platform (Rev 1: $DAE9)
TILE_PROBE      = $E053         ; an object's tile reads $04D3-$04D6 (Rev 1: $E08B)
ZERO_CELLS      = $F700         ; zeros of the fixed bank, an empty map's cells (Rev 1: $F0E2)
.endif
PLAYER_Y_WAVE   = $75           ; the sky world: Pit's y when the wave was made ($A266)
FRAME           = $14           ; the frame counter
CODE_BANK       = $BE          ; the bank at $8000: 2 the stages, 3 world 3 and the sky, 5 fortresses
PAUSED          = $38           ; 2 paused
PAD_EDGE        = $18           ; the buttons pressed this frame
STAGE_FLAGS     = $AB           ; bit 7: the stage cleared (bank 2, $809C)
WORLD           = $012F         ; 0-3: 0 and 2 vertical, 1 across, 3 the sky
STAGE           = $0130         ; the stage in the world
SCROLL_Y        = $FD           ; a vertical stage's scroll: line 0-239 of its screen
SCREEN_Y        = $1A           ; its screen, down (it counts down as Pit climbs)
SCROLL_X        = $FE           ; a horizontal stage's scroll
SCREEN_X        = $1B           ; its screen right of the left one
CAM_MOVED       = $27           ; world 2: 1 when the camera moved this frame ($AB58)
SKY_KILLS       = $C9           ; the sky world: the enemies down ($9E5B)
SKY_LOOPS       = $32           ; its screens loop until that many ($B61E)
ITEM_INDEX      = $A1           ; world 2: the next entry of the items' list ($AA18)
OAM_ROT         = $43           ; the sprite page's rotated block ($EEB8)
OBJ_Y           = $0700
OBJ_KIND        = $0701
OBJ_DATA        = $0702
OBJ_X           = $0703
OAM             = $0200
SCRATCH         = $E0           ; the slot the pictures are drawn in (put back after)
K78_LIST        = $BDB3         ; bank 2: 4 lists of 8 entries (stage, screen, scroll; $FF ends)
ITEM_COUNT      = $BC2A         ; bank 2: the items' list: its count, then 4 bytes an entry
ITEM_LIST       = $BC2B

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset ($C002, in place of LDA #$00 / STA $2000, before the wait for the PPU): the margin
; asked for, the most the decoder fills (the extension gives the host's when it is less). The
; wait polls $2002 every 7 cycles (LDA 4, BPL 3); this path takes 28 cycles more than the game's
; two instructions (JSR 6, the stores 12, NOPs 6, RTS 6, the two NOPs back at $C005 4, less the
; game's 6), four polls exactly: the wait ends on the same cycle as the original's.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      PPU_CTRL
    STA      WV_CTXF                ; no margin object's tile read (the time of two NOPs)
    NOP
    RTS

; No slowdown (the component no_slowdown): the NMIs' sprite copy ($EB2E, in place of LDA #$00 /
; STA $2003): nearly a frame more of CPU time (overclock 255), then the game's two instructions.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      OAM_ADDR
    RTS

; ---------------------------------------------------------------------------------------------
; The frame's end (each mode's NMI calls $C856, the sound, last; in place of LDA $B6 / PHA, a
; JMP): the game's logic is done and its sprite page built for the next NMI's copy. The margin,
; the CPU time, the extension's sprite layout, the page declared (its high bytes from 0), then
; the high bytes and the second page; then the game's two instructions and on. X and Y kept. Not
; in the NMI's first part: what it writes to the PPU must stay within the vertical blank.
wide_late:
    LDA      WIDE_HOST              ; no margin: nothing to do but no objects' margin and no
    BNE      :+                     ; margin object's tile read (20 cycles more than the game's
    STA      WV_OM                  ; two instructions, the NMI's time nearly the original's)
    STA      WV_CTXF
    LDA      SOUND_BANK
    PHA
    JMP      SOUND_GO
:   TXA
    PHA
    TYA
    PHA
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   STA      WIDE_REQ
    STA      WV_M
    LDX      #$00
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDX      WV_M
:   STX      WV_OM
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work
    BNE      :++
    LDA      #HACK_LINES_0
    LDX      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      WV_INIT                ; first the tables cleared, 16 bytes a frame (the NMI's
    CMP      #$A5                   ; time stays the original's; the second page off meanwhile)
    BEQ      :+
    JSR      wide_clear_step
    LDA      #$00
    STA      WIDE_LAYOUT
    JMP      @end
:   LDA      #$24                   ; the second sprite page, high bytes kept per page
    STA      WIDE_LAYOUT
    LDA      #$02                   ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_P2N
    STA      WV_TINT
    JSR      frame_mode
    LDX      #$FF                   ; a vertical stage: no background past the screen's edges
    LDA      WV_MODE                ; (one screen wide; the margins black), elsewhere all of it
    CMP      #$01
    BNE      :+
    LDX      #$00
:   STX      WIDE_LEFT
    STX      WIDE_RIGHT
    CMP      #$02
    BCS      :+
    LDA      WV_XHIF                ; out of world 2 and the sky: no margin object in a slot
    BEQ      :+
    JSR      xhi_clear
:   LDA      WV_OM
    BEQ      @done
    LDA      WV_MODE                ; a vertical stage: nothing in its black margins
    CMP      #$02
    BNE      :+
    JSR      world2_frame
    JMP      @done
:   CMP      #$03
    BNE      @done
    JSR      sky_frame              ; the sky world: its waves at the wide edges, Pit's arrows
    JSR      leave_frame
    JSR      wrap_frame
@done:
    JSR      page2_finish
@end:
    PLA
    TAY
    PLA
    TAX
    LDA      SOUND_BANK
    PHA
    JMP      SOUND_GO

; A sixteenth of the tables cleared (WV_INIT 0-15, then $A5): the second page hidden, every
; margin object's high byte 0, the pictures.
wide_clear_step:
    LDA      WV_INIT
    CMP      #$10
    BCC      :+
    LDA      #$00                   ; another pack's or a state's value: from the start
:   ASL      A
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDY      #$10
:   LDA      #$F8
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    STA      WV_XHI,X
    STA      LEAVE,X
    INX
    DEY
    BNE      :-
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_INIT
    BNE      :+
    STA      WV_P2OLD               ; all done (X back to 0)
    STA      W48_HOLD
    STA      XMAP_OK
    STA      WV_CTXF
    STA      WV_ARK
    STA      WV_ARK + 1
    LDA      #$A5
    STA      WV_INIT
:   RTS

; Every margin object's high byte 0 (out of world 2, a slot holds the game's own objects only).
xhi_clear:
    LDA      #$00
    STA      WV_XHIF
    LDX      #$50
:   LDA      #$00
    STA      WV_XHI,X
    TXA
    CLC
    ADC      #$10
    TAX
    CMP      #$F0
    BCC      :-
    RTS

; WV_MODE from the code bank and the world: 1 a vertical stage (bank 2 world 1, bank 3 world 3),
; 2 world 2 (bank 2), 3 the sky world (bank 3); 0 otherwise (title, menus, fortresses).
frame_mode:
    LDX      #$00
    LDA      CODE_BANK
    CMP      #$02
    BNE      @bank3
    LDA      WORLD
    BNE      :+
    LDX      #$01
    BNE      @done
:   CMP      #$01
    BNE      @done
    LDX      #$02
    BNE      @done
@bank3:
    CMP      #$03
    BNE      @done
    LDA      WORLD
    CMP      #$02
    BNE      :+
    LDX      #$01
    BNE      @done
:   CMP      #$03
    BNE      @done
    LDX      #$03
@done:
    STX      WV_MODE
    RTS

; The second page's sprites past this frame's last, hidden.
page2_finish:
    LDY      WV_P2N
@loop:
    CPY      WV_P2OLD
    BCS      @done
    TYA
    ASL      A
    ASL      A
    TAX
    LDA      #$F8
    STA      PAGE2,X
    INY
    BNE      @loop
@done:
    LDA      WV_P2N
    STA      WV_P2OLD
    RTS

; Sprite X of the game's page copied to the second page, its high byte A, greyed by WV_TINT.
; X kept.
p2_copy:
    LDY      WV_P2N
    CPY      #$40
    BCS      @full
    STA      WV_D
    TYA
    ASL      A
    ASL      A
    TAY
    LDA      OAM,X
    STA      PAGE2,Y
    LDA      OAM + 1,X
    STA      PAGE2 + 1,Y
    LDA      OAM + 2,X
    STA      PAGE2 + 2,Y
    LDA      OAM + 3,X
    STA      PAGE2 + 3,Y
    LDA      WV_D
    STA      PAGE2_HI,Y
    LDA      WV_TINT
    STA      PAGE2_HI + 1,Y
    INC      WV_P2N
@full:
    RTS

; Whether the 16-bit x WV_HI:WV_LO is in a margin of the wide view: carry set when it is (high
; byte 1 and the low one below OM, or $FF and the low one from 256 - OM on).
in_margin:
    LDA      WV_HI
    CMP      #$01
    BNE      @left
    LDA      WV_LO
    CMP      WV_OM
    BCS      @no
    SEC
    RTS
@left:
    CMP      #$FF
    BNE      @no
    LDA      WV_LO
    CLC
    ADC      WV_OM                  ; x - 256 + OM >= 0: carry out
    RTS
@no:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; The game's sprite page at the frame's end is rotated (the flicker, $EEB8): the 32 bytes of
; $0260 and those at $43 (one of $60, $80 ... $E0) swapped, $EE9B swapping them back before the
; objects draw, each into the page's bytes of its slot. The place in the page now of the sprite
; whose place is A in the slots' order (A, X and Y kept but A).
oam_of:
    CMP      #$60
    BCC      @other
    CMP      #$80
    BCS      @other
    SEC
    SBC      #$60
    CLC
    ADC      OAM_ROT
    RTS
@other:
    STA      WV_OI
    SEC
    SBC      OAM_ROT
    CMP      #$20
    BCS      @same
    CLC
    ADC      #$60
    RTS
@same:
    LDA      WV_OI
    RTS

; ---------------------------------------------------------------------------------------------
; World 2 scrolls right only: the camera C = $1B x 256 + $FE (the screen at the left edge is
; $1B - 1), the objects' x 8-bit on the screen, moved left by $27 when the camera moves ($9F17).
; Two lists place objects by the camera:
;
; - the items (slot $50, $AA07): the entry at $A1 (stage, screen, row and column, data) is made
;   when the camera is the entry's screen x 256 + column x 16 (Q), at x 0 (256 on the screen: the
;   camera moves it to 255 the next frame), if the slot is free;
; - the kind $78 (slots $60-$90, $A936): each slot has a list of 8 entries (stage, screen,
;   scroll); an entry is made when the camera is its Q exactly, at x $F8, whatever the slot held.
;
; Ahead of the game, an entry whose Q is within OM of the camera is in the right margin, at the
; place the camera brings it to the game's: x 256 + Q - C (items) or $F8 + Q - C (kind $78). It
; is shown there until the game makes it at Q:
;
; - a picture drawn from the reserve (the game's own drawing of its sprite set, in a scratch
;   slot put back after), taking no slot (margin_freeze and margin_freeze_slotless on): the game
;   makes it as the original does, its slots untouched;
; - or, kind $78 only, in its slot (margin_freeze off, or margin_freeze_slotless off): made
;   there at once, asleep (margin_freeze: not run) or awake (run as if at its x $F8, its
;   collisions kept out), until the game makes it again at Q. With margin_reserve on, the slot is
;   taken only when one of the other three is busy, so that the slots' wave of four the game makes
;   when all four are free ($9F54) is never held back; meanwhile it is a picture.
;
; The items do not act: they are pictures whatever the options (greyed with margin_freeze_tint
; while margin_freeze is on). An object the game removes at the left edge ($DD2B) is drawn on as
; it was, moving with the camera, until past the left margin. A sprite of an object across the
; screen's edge (the game's x past 240 and the sprite's wrapped below 16, or the other way) is
; drawn in the margin it is in, not at the other edge.

world2_frame:
    JSR      xmap_frame             ; the screen right of the game's map
    JSR      w2_48_prep             ; the kind $48 at the wide edge
    JSR      pic_begin              ; the scratch slot set aside for this frame's pictures
    JSR      k78_frame
    JSR      wave_slots
    JSR      w2_48_draw
    JSR      items_frame
    JSR      pic_end
    JSR      leave_frame
    JSR      wrap_frame
    JMP      arrows_hi

; The scratch slot set aside: its object bytes and its 8 sprites, and the zero page's first 16
; bytes (the drawing's scratch).
pic_begin:
    LDX      #$07
:   LDA      OBJ_Y + SCRATCH + $10,X
    STA      WV_SAVE2,X
    DEX
    BPL      :-
    LDX      #$0F
:   LDA      OBJ_Y + SCRATCH,X
    STA      WV_SAVE,X
    LDA      $00,X
    STA      WV_ZP,X
    DEX
    BPL      :-
    LDX      #$1F
:   LDA      OAM + SCRATCH,X
    STA      WV_OAMSV,X
    DEX
    BPL      :-
    RTS

pic_end:
    LDX      #$07
:   LDA      WV_SAVE2,X
    STA      OBJ_Y + SCRATCH + $10,X
    DEX
    BPL      :-
    LDX      #$0F
:   LDA      WV_SAVE,X
    STA      OBJ_Y + SCRATCH,X
    LDA      WV_ZP,X
    STA      $00,X
    DEX
    BPL      :-
    LDX      #$1F
:   LDA      WV_OAMSV,X
    STA      OAM + SCRATCH,X
    DEX
    BPL      :-
    RTS

; The scratch slot's sprites hidden, before a set is drawn there.
pic_clear:
    LDX      #$1C
:   LDA      #$F8
    STA      OAM + SCRATCH,X
    DEX
    DEX
    DEX
    DEX
    BPL      :-
    RTS

; The scratch slot's sprites, drawn at x WV_TL, to the second page at the 16-bit x WV_TH:WV_TL
; plus each one's offset, those in a margin.
pic_copy:
    LDX      #SCRATCH
@loop:
    LDA      OAM,X
    CMP      #$F0
    BCS      @next
    LDA      OAM + 3,X              ; the sprite's offset from the drawing's x, signed
    SEC
    SBC      WV_TL
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_TL
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_TH
    STA      WV_HI
    JSR      in_margin
    BCC      @next
    LDA      WV_HI
    JSR      p2_copy
@next:
    TXA
    CLC
    ADC      #$04
    TAX
    BNE      @loop                  ; SCRATCH + $20 is $100: the page's end
    RTS

; The tint of this frame's asleep pictures: margin_freeze and margin_freeze_tint on.
asleep_tint:
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   RTS

; WV_HI:WV_LO = the 16-bit Q at Y of a list (screen at +1, scroll at +2 of K78_LIST) less C.
k78_diff:
    LDA      K78_LIST + 2,Y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      K78_LIST + 1,Y
    SBC      SCREEN_X
    STA      WV_HI
    RTS

; Carry set when 0 < WV_HI:WV_LO <= OM: the entry is in the right margin, ahead of the game.
ahead:
    LDA      WV_HI
    BNE      @no                    ; negative (passed) or a screen ahead and more
    LDA      WV_LO
    BEQ      @no
    CMP      WV_OM
    BEQ      :+
    BCS      @no
:   SEC
    RTS
@no:
    CLC
    RTS

; The kind $78: the margin objects in their slots kept, the entries ahead made or drawn.
k78_frame:
    LDA      #$60
    STA      WV_SX
@slot:
    LDX      WV_SX
    LDA      WV_XHI,X               ; a margin object in the slot: its sprites' high bytes
    BEQ      @entries
    LDA      OBJ_KIND,X
    CMP      #$78
    BNE      :+
    LDA      #$00
    STA      WV_SHOW
    JSR      k78_kept               ; still ahead of the game, or handed over
    JMP      @entries
:   AND      #$F8                   ; a wave's (wave_slots)
    JSR      wave_kind
    BCS      @entries
    LDA      #$00                   ; the slot taken for something else: it is the game's
    STA      WV_XHI,X
@entries:
    LDA      WV_SX                  ; its list: 8 entries from (slot - $60) x 2
    SEC
    SBC      #$60
    ASL      A
    STA      WV_E
@entry:
    LDY      WV_E
    LDA      K78_LIST,Y
    CMP      #$FF
    BEQ      @next
    CMP      STAGE
    BNE      @skip
    JSR      k78_diff
    JSR      ahead
    BCC      @skip
    JSR      k78_ahead
@skip:
    LDA      WV_E
    CLC
    ADC      #$04
    STA      WV_E
    AND      #$1F
    BNE      @entry
@next:
    LDA      WV_SX
    CLC
    ADC      #$10
    STA      WV_SX
    CMP      #$A0
    BCC      @slot
    RTS

; The margin object of slot X: handed to the game once its Q is reached (the game makes it then,
; or did); otherwise its sprites' high bytes from the x they were drawn at (k78_handler). With
; margin_reserve, once the other three slots of $60-$90 are free it gives its slot back (a
; picture again, k78_ahead), so that the game's wave of four ($9F54: all four free) is not held.
k78_kept:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @keep
    JSR      game_busy
    BNE      @keep
    STX      WV_GY
    LDA      #$00                   ; given back: the slot free, its sprites hidden
    STA      OBJ_KIND,X
    STA      WV_XHI,X
    LDA      #$F8
    STA      OBJ_Y,X
    STX      WV_LG
    LDA      #$04
    STA      WV_K
:   LDA      WV_LG
    JSR      oam_of
    TAX
    LDA      #$F8
    STA      OAM,X
    LDA      WV_LG
    CLC
    ADC      #$04
    STA      WV_LG
    DEC      WV_K
    BNE      :-
    LDX      WV_GY
    RTS
@keep:
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_QL,Y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      WV_QH,Y
    SBC      SCREEN_X
    BMI      @handed
    BNE      slot_hi
    LDA      WV_LO
    BNE      slot_hi
@handed:
    LDA      #$00
    STA      WV_XHI,X
    RTS

; The sprites of the margin object in slot X (Y = X / 16) drawn at the 16-bit x WV_STH:WV_SLT
; (the low byte the x the game's drawing had), greyed by WV_STN: each one's high byte, from its
; offset to that x; one in the centre, where the original has nothing yet, hidden.
slot_hi:
    LDA      WV_SLT,Y
    STA      WV_TL
    LDA      WV_STH,Y
    STA      WV_TH
    LDA      WV_STN,Y
    STA      WV_N
    LDA      #$04
    STA      WV_K
    STX      WV_LG
    JSR      pair_of
@sprite:
    LDA      WV_LG
    JSR      oam_of
    TAX
    LDA      OAM,X
    CMP      #$F0
    BCS      @nexts
    LDA      OAM + 3,X
    SEC
    SBC      WV_TL
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_TL
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_TH
    STA      WV_HI
    JSR      in_margin
    BCS      :+
    LDA      WV_SHOW                ; a wave's: on the screen too (made where the game makes it,
    BEQ      @hide                  ; it is there in the original as well)
    LDA      WV_HI
    BEQ      :+
@hide:
    LDA      #$F8                   ; past the wide view, or in the centre where the original has
    STA      OAM,X                  ; nothing yet: hidden as the game hides a sprite
    BNE      @nexts
:   LDA      WV_HI
    STA      WIDE_SPRHI,X
    LDA      WV_N
    STA      WIDE_SPRHI + 1,X
@nexts:
    LDA      WV_LG
    CLC
    ADC      #$04
    STA      WV_LG
    DEC      WV_K
    BNE      @sprite
    RTS

; Not zero when one of the slots $60-$90 but X holds a game's object (not a margin one): the
; game's wave of four then cannot come. X kept; Y and WV_GY used.
game_busy:
    STX      WV_GY
    LDA      #$00
    STA      WV_LO
    LDY      #$60
@slot:
    CPY      WV_GY
    BEQ      :+
    LDA      WV_XHI,Y
    BNE      :+
    LDA      OBJ_KIND,Y
    ORA      WV_LO
    STA      WV_LO
:   TYA
    CLC
    ADC      #$10
    TAY
    CPY      #$A0
    BCC      @slot
    LDA      WV_LO
    RTS

; WV_PAIR = 1 when the object X is in world 2's 8-byte slots ($C0-$DF), the kind $48: its 8
; sprites the page's 32 bytes from its slot (its lower half's 4, then its upper half's from the
; slot + $10), WV_K 8. A, X and Y kept.
pair_of:
    PHA
    LDA      #$00
    CPX      #$C0
    BCC      :+
    CPX      #$E0
    BCS      :+
    LDA      #$08
    STA      WV_K
    LDA      #$01
:   STA      WV_PAIR
    PLA
    RTS

; An entry of slot WV_SX, at Y of its list, WV_HI:WV_LO ahead of the camera (in the margin):
; made in the slot, or drawn.
k78_ahead:
    LDX      WV_SX
    LDA      WV_XHI,X               ; already made in the slot: kept by k78_kept
    BEQ      @new
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      K78_LIST + 2,Y
    CMP      WV_QL,X
    BNE      @picture
    LDA      K78_LIST + 1,Y
    CMP      WV_QH,X
    BNE      @picture
    RTS
@new:
    LDA      WIDE_OPTIONS           ; asleep and slotless: a picture
    AND      #OPT_FREEZE
    BEQ      @slot
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BNE      @picture
@slot:
    LDA      OBJ_KIND,X             ; the slot busy: a picture until it frees
    BNE      @picture
    LDA      WIDE_OPTIONS_HI        ; the reserve: only while the game cannot make its wave of
    AND      #OPT_RESERVE           ; four (one of the other slots holding a game's object)
    BEQ      @make
    JSR      game_busy
    BEQ      @picture
@make:
    LDA      #$78                   ; made as the game makes it ($A97B), at x $F8 + Q - C
    STA      OBJ_KIND,X
    LDA      #$C0
    STA      OBJ_DATA,X
    LDA      #$80
    STA      OBJ_Y,X
    LDA      WV_LO
    CLC
    ADC      #$F8
    STA      OBJ_X,X
    LDA      #$01                   ; marked: a margin object (its x kept by k78_handler)
    STA      WV_XHI,X
    STA      WV_XHIF
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      K78_LIST + 2,Y
    STA      WV_QL,X
    LDA      K78_LIST + 1,Y
    STA      WV_QH,X
    RTS
@picture:
    LDA      WV_LO                  ; at x $F8 + Q - C
    CLC
    ADC      #$F8
    STA      WV_TL
    LDA      WV_HI
    ADC      #$00
    STA      WV_TH
    JSR      asleep_tint
    JSR      pic_clear
    LDX      #SCRATCH
    LDA      #$80
    STA      OBJ_Y,X
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$78
    STA      OBJ_KIND,X
    LDA      #$C0
    STA      OBJ_DATA,X
    LDA      #$1B                   ; its set ($A9F4)
    JSR      DRAW_SET
    JMP      pic_copy

; The kind $78 handler ($A9A4, in place of LDA $0701,X / AND #$F8; A and its flags for the
; game's CMP #$78 / BNE): the game's objects run as the original; a margin object made ahead
; (WV_XHI,X not 0), at x $F8 + Q - C with C the camera after this frame's move, asleep: drawn
; there, not run (margin_freeze); awake: run as if at x $F8, its moves kept (it moves up and
; down only), then drawn there. Both leave the handler.
k78_handler:
    LDA      WV_XHI,X
    BNE      @margin
    LDA      OBJ_KIND,X
    AND      #$F8
    RTS
@margin:
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_QL,Y
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      WV_QH,Y
    SBC      SCREEN_X
    STA      WV_HI
    BMI      @handed
    BNE      :+
    LDA      WV_LO
    BNE      :+
@handed:
    LDA      #$00                   ; reached: the game's from now on
    STA      WV_XHI,X
    LDA      OBJ_KIND,X
    AND      #$F8
    RTS
:   LDA      WV_LO
    CLC
    ADC      #$F8
    STA      WV_TL
    LDA      WV_HI
    ADC      #$00
    STA      WV_TH
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @draw
    LDA      #$F8                   ; awake: run at its spawn place, the screen's edge
    STA      OBJ_X,X
    JSR      @body
    LDA      OBJ_KIND,X
    CMP      #$78
    BEQ      @draw
    LDA      #$00                   ; it ended itself: the game's slot again
    STA      WV_XHI,X
    PLA
    PLA
    RTS
@draw:
    JSR      asleep_tint
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$1B
    JSR      DRAW_SET
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_TL
    STA      WV_SLT,Y
    LDA      WV_TH
    STA      WV_STH,Y
    LDA      WV_TINT
    STA      WV_STN,Y
    PLA                             ; the handler left, as its own RTS does
    PLA
    RTS
@body:
    LDA      OBJ_KIND,X
    AND      #$F8
    JMP      K78_BODY

; The item of the list's entry $A1, ahead in the right margin while the slot waits for it.
items_frame:
    LDA      OBJ_KIND + $50
    BPL      @done                  ; no list reader
    AND      #$0F
    BNE      @done                  ; an item made: the next waits for it
    LDA      ITEM_INDEX
    CMP      ITEM_COUNT
    BCS      @done
    ASL      A
    ASL      A
    TAY
    LDA      ITEM_LIST,Y
    CMP      STAGE
    BNE      @done
    LDA      ITEM_LIST + 2,Y        ; Q = screen x 256 + column x 16
    AND      #$0F
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    SEC
    SBC      SCROLL_X
    STA      WV_LO
    LDA      ITEM_LIST + 1,Y
    SBC      SCREEN_X
    STA      WV_HI
    JSR      ahead
    BCC      @done
    LDA      WV_LO                  ; at x 256 + Q - C
    STA      WV_TL
    LDA      #$01
    STA      WV_TH
    STY      WV_E
    JSR      asleep_tint
    JSR      pic_clear
    LDY      WV_E
    LDX      #SCRATCH
    LDA      ITEM_LIST + 2,Y        ; as the game makes it ($AA51)
    AND      #$F0
    STA      OBJ_Y,X
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$81
    STA      OBJ_KIND,X
    LDA      ITEM_LIST + 3,Y
    STA      OBJ_DATA,X
    BEQ      :+
    LDA      #$36                   ; its set, as the item's drawing picks it ($AA98)
    JSR      DRAW_SET2
    JMP      :++
:   LDA      #$19
    JSR      DRAW_SET
:   JMP      pic_copy
@done:
    RTS

; The pictures of objects leaving left: moved with the camera, drawn while in the left margin.
leave_frame:
    LDA      #$00
    STA      WV_TINT
    LDX      #$00
@record:
    LDA      LEAVE,X
    BNE      :+
    JMP      @next
:   STX      WV_SX
    LDA      #$00
    STA      WV_N                   ; sprites still in the margin
    LDA      #$04
    STA      WV_K
    INX
@sprite:
    LDA      LEAVE + 3,X            ; x -= $27
    SEC
    SBC      CAM_MOVED
    STA      LEAVE + 3,X
    STA      WV_LO
    LDA      LEAVE + 4,X
    SBC      #$00
    STA      LEAVE + 4,X
    STA      WV_HI
    LDA      WV_HI                  ; still on the screen's part (not drawn) or in the margin
    BNE      :+
    INC      WV_N
    BNE      @nexts
:   JSR      in_margin
    BCC      @nexts
    INC      WV_N
    LDA      LEAVE,X
    CMP      #$F0
    BCS      @nexts
    TXA                             ; drawn: its 4 bytes copied by p2_copy from the page
    PHA
    LDY      WV_P2N
    CPY      #$40
    BCS      :+
    TYA
    ASL      A
    ASL      A
    TAY
    LDA      LEAVE,X
    STA      PAGE2,Y
    LDA      LEAVE + 1,X
    STA      PAGE2 + 1,Y
    LDA      LEAVE + 2,X
    STA      PAGE2 + 2,Y
    LDA      LEAVE + 3,X
    STA      PAGE2 + 3,Y
    LDA      WV_HI
    STA      PAGE2_HI,Y
    LDA      #$00
    STA      PAGE2_HI + 1,Y
    INC      WV_P2N
:   PLA
    TAX
@nexts:
    TXA
    CLC
    ADC      #$05
    TAX
    DEC      WV_K
    BNE      @sprite
    LDX      WV_SX
    LDA      WV_N
    BNE      @next
    STA      LEAVE,X                ; gone past the margin
@next:
    TXA
    CLC
    ADC      #$20
    TAX
    BEQ      :+
    JMP      @record
:   RTS

; An object removed by the game ($DD2B, in place of LDA #$F8 / STA $0700,X: the removal of
; every object, DD1D's and the items'): in world 2 with a margin, an enemy or an item whose
; sprites (drawn last frame) are all at the left edge (below 16, or wrapped from 240) is kept as
; a picture leaving left. Then the game's two instructions.
wide_removed:
    LDA      WV_XHI,X               ; a margin object of the sky world: not leaving the screen
    BEQ      :+
    JMP      @done
:   LDA      WV_MODE
    CMP      #$02
    BCC      @out
    LDA      WV_OM
    BEQ      @out
    CPX      #$50
    BCC      @out
    CPX      #$F0
    BCC      :+
@out:
    JMP      @done
:   STX      WV_SX
    JSR      sprites_of             ; WV_K = 4 or 2
    LDA      #$00
    STA      WV_N                   ; sprites at the left edge
    LDA      WV_K
    STA      WV_E
@test:
    LDA      OAM,X
    CMP      #$F0
    BCS      @tnext
    LDA      OAM + 3,X
    CMP      #$10
    BCC      @edge
    CMP      #$F0
    BCC      @back                  ; one on the screen: not leaving
    BCS      @tnext
@edge:
    INC      WV_N
@tnext:
    INX
    INX
    INX
    INX
    DEC      WV_E
    BNE      @test
    LDA      WV_N
    BEQ      @back
    LDY      #$00                   ; a free record
@find:
    LDA      LEAVE,Y
    BEQ      @found
    TYA
    CLC
    ADC      #$20
    TAY
    BNE      @find
    BEQ      @back
@found:
    LDA      #$01
    STA      LEAVE,Y
    INY
    LDX      WV_SX
@copy:
    LDA      OAM,X
    STA      LEAVE,Y
    LDA      OAM + 1,X
    STA      LEAVE + 1,Y
    LDA      OAM + 2,X
    STA      LEAVE + 2,Y
    LDA      OAM + 3,X
    STA      LEAVE + 3,Y
    CMP      #$F0                   ; wrapped from the left edge: x - 256
    LDA      #$00
    BCC      :+
    LDA      #$FF
:   STA      LEAVE + 4,Y
    TYA
    CLC
    ADC      #$05
    TAY
    INX
    INX
    INX
    INX
    DEC      WV_K
    BNE      @copy
    LDA      WV_K                   ; a 2-sprite object: the record's last two hidden
    LDA      WV_SX
    JSR      sprites_count
    CMP      #$04
    BEQ      @back
    LDA      #$F8
    STA      LEAVE,Y
    STA      LEAVE + 5,Y
@back:
    LDX      WV_SX
@done:
    LDA      #$F8
    STA      OBJ_Y,X
    RTS

; WV_K = the sprites of the object at X: 2 for the 8-byte slots ($A0-$DF), 4 otherwise.
sprites_of:
    TXA
    JSR      sprites_count
    STA      WV_K
    RTS

sprites_count:
    CMP      #$A0
    BCC      :+
    CMP      #$E0
    BCS      :+
    LDA      #$02
    RTS
:   LDA      #$04
    RTS

; The sprites of the game's objects across the screen's edge: an object at x 240 and more whose
; sprite wrapped below 16 is drawn at 256 + x in the right margin; one below 16 whose sprite
; wrapped to 240 and more at x - 256 in the left one (not the margin objects: k78_kept).
wrap_frame:
    LDA      #$50
    STA      WV_SX
@slot:
    LDX      WV_SX
    LDA      WV_XHI,X
    BNE      @next
    LDA      OBJ_KIND,X
    BEQ      @next
    LDA      OBJ_X,X
    STA      WV_D
    CMP      #$10                   ; an object away from the edges: nothing across them
    BCC      :+
    CMP      #$F0
    BCC      @next
:   JSR      sprites_of
    STX      WV_LG
@sprite:
    LDA      WV_LG
    JSR      oam_of
    TAX
    LDA      OAM,X
    CMP      #$F0
    BCS      @nexts
    LDA      WV_D
    CMP      #$F0
    BCC      @low
    LDA      OAM + 3,X              ; the object right: a sprite below 16 is right of 255
    CMP      #$10
    BCS      @nexts
    CMP      WV_OM
    BCS      @nexts
    LDA      #$01
    STA      WIDE_SPRHI,X
    BNE      @nexts
@low:
    CMP      #$10
    BCS      @nexts
    LDA      OAM + 3,X              ; the object left: a sprite from 240 on is left of 0
    CMP      #$F0
    BCC      @nexts
    CLC
    ADC      WV_OM
    BCC      @nexts
    LDA      #$FF
    STA      WIDE_SPRHI,X
@nexts:
    LDA      WV_LG
    CLC
    ADC      #$04
    STA      WV_LG
    DEC      WV_K
    BNE      @sprite
@next:
    LDA      WV_SX
    JSR      sprites_count
    ASL      A
    ASL      A
    CLC
    ADC      WV_SX
    STA      WV_SX
    CMP      #$F0
    BCC      @slot
    RTS

; ---------------------------------------------------------------------------------------------
; The sky world (bank 3, $A202): when its four slots $60-$90 are free, the game makes a wave of
; four of the kind its screen's entry names ($BEF7, by $04D1), each waiting (state 0) until its
; time. Three kinds are born at the screen's edges:
;
; - $30 at x 8 (y by slot, $A0DD) and $40 at x $F7 (Pit's y when the wave was made), when
;   (slot + frame) & $7F is 0 ($A1AB, $A090): a timer;
; - $38 at x $F0, y $80, when the scroll $FE reaches $20 + (slot - $60) x 2 ($A455): by page.
;
; ($20 falls from the top at the page's column $D7, $A6E5; $50 rises from the bottom at x $40 to
; $A0, $A3A1: neither at a side.) World 2 has the same waves (bank 2, $9F54) with its own edge
; kinds: $40 at x $F0 on the timer ($9EE6), $28 at x $F7 and $38 at x $F0 by bands of the scroll
; ($A425, $A136); see w2_place. With margin_edge_spawns, a waiting one of the three is at the
; wide view's edge: at 2 pixels a frame before its time (the timed ones) or at the camera's
; distance to its scroll ($38), so that it reaches the screen's edge when and where the game
; makes it. With margin_freeze it is a picture there (the game's drawing of its set, greyed with
; margin_freeze_tint), taking no slot of its own (its slot is the wave's, the game's from the
; wave's making); without margin_freeze it is made at once in its slot, awake: run at the edge
; the game makes it at, its moves kept on a 16-bit x until it is on the screen (sky_handler), out
; of the collisions but for Pit's arrows in its margin with pit_attacks_4_3 off.

sky_frame:
    JSR      pic_begin
    JSR      wave_slots
    JSR      pic_end
    JMP      arrows_hi

; The slots $60-$90 of a wave (the sky world or world 2): a margin object of an edge kind, its
; sprites' high bytes; a waiting one of an edge kind with margin_edge_spawns, at the wide view's
; edge: a picture (margin_freeze) or made there awake.
wave_slots:
    LDA      #$60
    STA      WV_SX
@slot:
    LDX      WV_SX
    LDA      WV_XHI,X
    BEQ      @wait
    LDA      OBJ_KIND,X
    AND      #$F8
    JSR      wave_kind
    BCS      :+
    LDA      WV_MODE                ; world 2: the platforms' (k78_frame)
    CMP      #$03
    BNE      @next
    LDA      #$00                   ; the slot taken for something else: the game's
    STA      WV_XHI,X
    BEQ      @next
:   TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      #$01
    STA      WV_SHOW
    JSR      slot_hi
    JMP      @next
@wait:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @next
    LDA      OBJ_KIND,X
    BEQ      @next
    AND      #$07
    BNE      @next
    LDA      OBJ_KIND,X
    JSR      wave_kind
    BCC      @next
    JSR      wave_place
    JSR      in_margin
    BCC      @next
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    JSR      wave_picture
    JMP      @next
:   JSR      wave_wake
@next:
    LDA      WV_SX
    CLC
    ADC      #$10
    STA      WV_SX
    CMP      #$A0
    BCC      @slot
    RTS

; Pit's arrows in a margin (pit_attacks_4_3 off), and the second sprite of each, 8 pixels behind
; ($D501: $0240 and $0244), on its side of 256.
arrows_hi:
    LDX      #$38
    JSR      @arrow
    LDX      #$3C
@arrow:
    LDA      OBJ_KIND,X
    BMI      :+
    JMP      arrow_gone             ; none in the slot: the next one new
:   TXA                             ; across 256 by this frame's move (the edge test at $D675
    SEC                             ; runs before the move at $D6AB): its 9th bit now, so that
    SBC      #$38                   ; the frame it crosses it is drawn where it is
    LSR      A
    LSR      A
    TAY
    LDA      WV_ARK,Y
    BEQ      @ahi
    LDA      WV_ARL,Y
    CMP      #$C0
    BCC      @alo
    LDA      OBJ_X,X
    CMP      #$40
    BCS      @ast
    INC      WV_XHI,X
    JMP      @ast
@alo:
    CMP      #$40
    BCS      @ast
    LDA      OBJ_X,X
    CMP      #$C0
    BCC      @ast
    DEC      WV_XHI,X
@ast:
    LDA      OBJ_X,X
    STA      WV_ARL,Y
@ahi:
    LDA      WV_XHI,X
    BEQ      @none
    STA      WIDE_SPRHI,X
    STA      WV_HI
    LDA      #$00
    STA      WIDE_SPRHI + 1,X
    LDA      OAM + 3,X
    STA      WV_LO
    LDA      OAM + $0B,X
    CMP      #$C0
    BCC      :+
    LDA      WV_LO
    CMP      #$40
    BCS      @follow
    DEC      WV_HI
    JMP      @follow
:   CMP      #$40
    BCS      @follow
    LDA      WV_LO
    CMP      #$C0
    BCC      @follow
    INC      WV_HI
@follow:
    LDA      WV_HI
    STA      WIDE_SPRHI + 8,X
    LDA      #$00
    STA      WIDE_SPRHI + 9,X
@none:
    RTS

; Carry set when A (a kind, its state bits clear) is one born at an edge: the sky world's $30,
; $38 and $40; world 2's $28, $38 and $40.
wave_kind:
    LDY      WV_MODE
    CPY      #$03
    BNE      @w2
    CMP      #$30
    BEQ      @yes
    BNE      @both
@w2:
    CMP      #$28
    BEQ      @yes
@both:
    CMP      #$38
    BEQ      @yes
    CMP      #$40
    BEQ      @yes
    CLC
    RTS
@yes:
    SEC
    RTS

; The waiting one in slot X: WV_HI:WV_LO its x at the wide edge this frame, WV_E its y, WV_D
; the edge the game makes it at.
wave_place:
    LDA      WV_MODE
    CMP      #$03
    BEQ      :+
    JMP      w2_place
:   LDA      OBJ_KIND,X
    AND      #$F8
    CMP      #$38
    BEQ      @page
    JSR      wave_timer
    LDA      OBJ_KIND,X
    CMP      #$30
    BNE      @right
    LDA      #$08                   ; from x 8 leftwards
    STA      WV_D
    SEC
    SBC      WV_N
    STA      WV_LO
    LDA      #$00
    SBC      #$00
    STA      WV_HI
    TXA
    SEC
    SBC      #$60
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      SKY_Y30,Y
    STA      WV_E
    RTS
@right:
    LDA      #$F7                   ; from x $F7 rightwards
    JSR      wave_right
    LDA      PLAYER_Y_WAVE
    STA      WV_E
    RTS
@page:
    TXA                             ; its scroll: $20 + (slot - $60) x 2
    SEC
    SBC      #$60
    ASL      A
    CLC
    ADC      #$20
    SEC
    SBC      SCROLL_X               ; the camera's distance to it
    STA      WV_N
    LDA      #$F0
    JSR      wave_right
    LDA      #$80
    STA      WV_E
    RTS

; WV_N = 2 x the frames to the time of slot X: -(slot + frame) & $7F ($A1AB, world 2 $9EE6).
wave_timer:
    STX      WV_N
    LDA      #$00
    SEC
    SBC      WV_N
    SEC
    SBC      FRAME
    AND      #$7F
    ASL      A
    STA      WV_N
    RTS

; WV_HI:WV_LO = A + WV_N, WV_D = A (the right edge it is made at).
wave_right:
    STA      WV_D
    CLC
    ADC      WV_N
    STA      WV_LO
    LDA      #$00
    ADC      #$00
    STA      WV_HI
    RTS

; World 2 (bank 2, $9F54): the kind $40 at x $F0, y $A0, on the timer ($9EE6, $9E0E); $28 at x
; $F7, y $9A, when the scroll $FE & $60 is ((slot - $60) & $30) x 2 ($A425, $A3A4); $38 at x
; $F0 when $FE & $60 is (slot - $60) x 2 & $60 ($A136, $A0CC), its y the frame's x 16 on a free
; tile (the picture at $78).
w2_place:
    LDA      OBJ_KIND,X
    CMP      #$40
    BNE      :+
    JSR      wave_timer
    LDA      #$F0
    JSR      wave_right
    LDA      #$A0
    STA      WV_E
    RTS
:   TXA
    SEC
    SBC      #$60
    LDY      OBJ_KIND,X
    CPY      #$28
    BNE      :+
    AND      #$30
:   ASL      A
    AND      #$60
    STA      WV_N
    LDA      SCROLL_X               ; in its band: the game makes it at its edge as soon as it can
    AND      #$60
    CMP      WV_N
    BNE      :+
    LDA      #$00
    BEQ      @band
:   LDA      WV_N                   ; the scroll to its band, within 128
    SEC
    SBC      SCROLL_X
    AND      #$7F
@band:
    STA      WV_N
    LDA      #$9A
    STA      WV_E
    LDA      #$F7
    CPY      #$28
    BEQ      :+
    LDA      #$78
    STA      WV_E
    LDA      #$F0
:   JMP      wave_right

; The waiting one in slot X drawn at WV_HI:WV_LO as the game draws it: the sky world's $30
; facing right, $40 left, flapping every 8 frames ($A1E0), $38 ($A468); world 2's $40 ($9F23),
; $28 ($A4E6), $38 ($A210, every 16 frames).
wave_picture:
    LDA      WV_LO
    STA      WV_TL
    LDA      WV_HI
    STA      WV_TH
    LDA      OBJ_KIND,X
    STA      WV_K
    JSR      asleep_tint
    JSR      pic_clear
    LDX      #SCRATCH
    LDA      WV_E
    STA      OBJ_Y,X
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      WV_K
    STA      OBJ_KIND,X
    LDY      WV_K
    LDA      WV_MODE
    CMP      #$03
    BNE      @w2
    LDA      #$46
    CPY      #$38
    BEQ      @draw
    LDA      #$91
    CPY      #$30
    BEQ      :+
    LDA      #$40
:   TAY
    LDA      FRAME
    AND      #$08
    BNE      @set
    INY
    INY
@set:
    TYA
@draw:
    JSR      DRAW_SET2
    JMP      pic_copy
@w2:
    LDA      #$55
    CPY      #$40
    BEQ      @draw
    LDA      #$50
    CPY      #$28
    BNE      :+
    TAY
    LDA      FRAME
    AND      #$08
    BEQ      @set
    INY
    INY
    BNE      @set
:   LDY      #$64
    LDA      FRAME
    AND      #$10
    BNE      @set
    INY
    INY
    BNE      @set

; The waiting one in slot X made now, awake, at the 16-bit x WV_HI:WV_LO: made as the game makes
; it at its edge (its state 1), its margin's sign the slot's high byte.
wave_wake:
    LDA      WV_MODE
    CMP      #$03
    BNE      @w2
    LDA      OBJ_KIND,X
    CMP      #$38
    BEQ      :+
    JSR      SKY_INIT_LR
    JMP      @made
:   JSR      SKY_INIT_38
    JMP      @made
@w2:
    LDA      OBJ_KIND,X
    CMP      #$40
    BNE      :+
    JSR      W2_INIT_40
    JMP      @made
:   CMP      #$28
    BNE      :+
    JSR      W2_INIT_28
    JMP      @made
:   JSR      W2_INIT_38              ; and its speeds ($A15B); its y the picture's
    JSR      W2_INIT_38B
    LDA      WV_E
    STA      OBJ_Y,X
@made:
    INC      OBJ_KIND,X
    LDA      WV_HI
    STA      WV_XHI,X
    STA      WV_XHIF
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_LO
    STA      WV_SLT,Y
    LDA      WV_HI
    STA      WV_STH,Y
    LDA      WV_D                   ; run 16 pixels inside the edge, its moves of a frame never
    CLC                             ; at the game's removal ($DD08: x from $F8), handed to the
    ADC      #$10                   ; game there
    LDX      WV_HI
    BMI      :+
    SEC
    SBC      #$20
:   LDX      WV_SX
    STA      WV_QL,Y
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_STN,Y
    RTS

; The handlers of the edge kinds, in place of their move with the camera (the sky world's $30 and
; $40 at $A0EC, $38 at $A3F6: JSR $A1D4; world 2's $38 at $A0F5 and $28 at $A3E3: JSR $9F17) or
; of their removal test (world 2's $40 at $9E39: JSR $DD08, it does not move with the camera):
; the game's objects as the original; a margin object (WV_XHI,X not 0) moved with the camera on
; its 16-bit x, run 16 pixels inside its edge (WV_QL), its move added to that x, its sprites moved
; there; handed to the game once there, removed past the wide view. Both leave the handler (its
; rest run here).
sky_handler:
    LDA      WV_XHI,X
    BNE      :+
    JMP      SKY_SCROLL
:   JSR      sky_pre
    JSR      SKY_BODY
    JMP      sky_post

sky_handler_38:
    LDA      WV_XHI,X
    BNE      :+
    JMP      SKY_SCROLL
:   JSR      sky_pre
    JSR      SKY_BODY_38
    JMP      sky_post

w2_handler_38:
    LDA      WV_XHI,X
    BNE      :+
    JMP      W2_SCROLL
:   JSR      sky_pre
    JSR      W2_BODY_38
    JMP      sky_post

w2_handler_28:
    LDA      WV_XHI,X
    BNE      :+
    JMP      W2_SCROLL
:   JSR      sky_pre
    JSR      W2_BODY_28
    JMP      sky_post

w2_handler_40:
    LDA      WV_XHI,X
    BNE      :+
    JMP      REMOVE_TEST
:   JSR      sky_pre_still
    JSR      W2_BODY_40
    JMP      sky_post

sky_pre:
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_SLT,Y
    SEC
    SBC      CAM_MOVED
    STA      WV_SLT,Y
    LDA      WV_STH,Y
    SBC      #$00
    STA      WV_STH,Y
    LDA      WV_QL,Y
    STA      OBJ_X,X
    RTS

sky_pre_still:
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_QL,Y
    STA      OBJ_X,X
    RTS

sky_post:
    LDA      OBJ_KIND,X
    BNE      :+
    LDA      #$00                   ; it ended itself: the game's slot again
    STA      WV_XHI,X
    JMP      @leave
:   TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      OBJ_X,X                ; its move: x - its edge, signed
    SEC
    SBC      WV_QL,Y
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_SLT,Y
    CLC
    ADC      WV_LO
    STA      WV_SLT,Y
    LDA      WV_STH,Y
    ADC      WV_HI
    STA      WV_STH,Y
    LDA      WV_SLT,Y               ; its sprites moved by its x less the game's
    SEC
    SBC      OBJ_X,X
    STA      WV_D
    LDA      #$04
    STA      WV_K
    STX      WV_N
    JSR      pair_of
@sprite:
    LDA      OAM,X
    CMP      #$F0
    BCS      :+
    LDA      OAM + 3,X
    CLC
    ADC      WV_D
    STA      OAM + 3,X
:   INX
    INX
    INX
    INX
    DEC      WV_K
    BNE      @sprite
    LDX      WV_N
    LDA      WV_STH,Y               ; at its edge or past it on the screen: the game's (the
    BNE      @out                   ; pixels the game leaves it before its removal kept)
    LDA      WV_XHI,X
    BMI      :+
    LDA      WV_QL,Y
    CMP      WV_SLT,Y
    BCS      @hand
    BCC      @out
:   LDA      WV_SLT,Y
    CMP      WV_QL,Y
    BCC      @out
@hand:
    LDA      WV_SLT,Y
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_XHI,X
    JMP      @leave
@out:
    LDA      WV_STH,Y               ; past the wide view by 32: removed
    BMI      @left
    LDA      WV_SLT,Y
    SEC
    SBC      WV_OM
    LDA      WV_STH,Y
    SBC      #$01
    BCC      @leave                 ; x < 256 + OM
    BNE      @gone
    LDA      WV_SLT,Y
    SEC
    SBC      WV_OM
    CMP      #$20
    BCC      @leave
    BCS      @gone
@left:
    LDA      WV_SLT,Y               ; x + OM + 32 < 0
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      WV_STH,Y
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      #$20
    LDA      WV_HI
    ADC      #$00
    BPL      @leave
@gone:
    JSR      REMOVE
    LDA      WV_PAIR                ; and its upper half's slot, as the game removes it ($A74A)
    BEQ      :+
    TXA
    PHA
    CLC
    ADC      #$10
    TAX
    JSR      REMOVE
    PLA
    TAX
:   LDA      #$00
    STA      WV_XHI,X
@leave:
    PLA                             ; the handler left, as its own RTS does
    PLA
    RTS

; Pit's arrow at its edge test ($D675, in place of LDA $0703,X / CMP #$FC, before its BCS to the
; removal): with pit_attacks_4_3 off in world 2 or the sky world with a margin, the arrows $38 and $3C fly on
; across the screen's edges, their x 16-bit (WV_XHI), removed past the wide view; otherwise the
; game's test (removed at the screen's edge). An arrow is new at its first test after a removal
; (arrow_gone) or a frame without it (arrows_hi).
arrow_edge:
    LDA      WV_MODE
    CMP      #$02
    BCS      :+
@game:
    LDA      #$00                   ; no high byte left from the sky world
    STA      WV_XHI,X
    LDA      OBJ_X,X
    CMP      #$FC
    RTS
:
    LDA      WV_OM
    BEQ      @game
    LDA      WIDE_OPTIONS
    AND      #OPT_ATT43
    BNE      @game
    CPX      #$38
    BEQ      :+
    CPX      #$3C
    BNE      @game
:   TXA
    SEC
    SBC      #$38
    LSR      A
    LSR      A
    TAY
    LDA      WV_ARK,Y               ; new (its kind from 0 to $8x since the last frame): on
    BNE      :+                     ; Pit's side of 256 (shot from x 248 on, it may start past it)
    LDA      #$01
    STA      WV_ARK,Y
    LDA      #$00
    STA      WV_XHI,X
    LDA      OBJ_X + $20
    CMP      #$C0
    BCC      @pit_low
    LDA      OBJ_X,X
    CMP      #$40
    BCS      @store
    INC      WV_XHI,X
    BNE      @store
@pit_low:
    CMP      #$40
    BCS      @store
    LDA      OBJ_X,X
    CMP      #$C0
    BCC      @store
    DEC      WV_XHI,X
    BNE      @store
:   LDA      WV_ARL,Y               ; across 256 since last frame
    CMP      #$C0
    BCC      @low
    LDA      OBJ_X,X
    CMP      #$40
    BCS      @store
    INC      WV_XHI,X               ; right across ($FF to 0, 0 to 1)
    BNE      @store                 ; (the flags of the INC: carry kept)
    BEQ      @store
@low:
    CMP      #$40
    BCS      @store
    LDA      OBJ_X,X
    CMP      #$C0
    BCC      @store
    DEC      WV_XHI,X               ; left across (1 to 0, 0 to $FF)
@store:
    LDA      OBJ_X,X
    STA      WV_ARL,Y
    LDA      WV_XHI,X
    BEQ      @keep
    CMP      #$01
    BNE      :+
    LDA      OBJ_X,X                ; right margin: removed at 256 + OM
    CMP      WV_OM
    RTS
:   CMP      #$FF
    BNE      @away
    LDA      OBJ_X,X                ; left margin: removed below -OM
    CLC
    ADC      WV_OM
    BCC      @away
@keep:
    CLC
    RTS
@away:
    LDA      #$00
    STA      WV_XHI,X
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; World 2's map beyond the game's (bank 2): the game keeps the tiles of two screens for its tile
; reads, $1B - 1 and $1B, in $0500 and $05F0 by the screen's parity ($AAE1: $BAF4); it builds a
; screen there when the camera reaches it ($AE24: the stage's list $BB04, the screen $04D1, then
; $AE60). The screen $1B + 1, most of the right margin, is built here the same way, by the game's
; own builder from $AE66 (its map at $62, its attributes at $64, the screen's data at $49), into
; XMAP; its attributes into the second page's last 16 sprites, hidden after. The game's zero page
; $49-$67 and $04CD-$04D0 are kept. Once per screen.
xmap_frame:
    LDA      $04D1
    CLC
    ADC      #$01
    STA      WV_N
    LDA      XMAP_OK
    BEQ      @build
    LDA      XMAP_SCR
    CMP      WV_N
    BNE      @build
    LDA      XMAP_STG
    CMP      STAGE
    BNE      @build
    RTS
@build:
    LDA      WV_N
    STA      XMAP_SCR
    LDA      STAGE
    STA      XMAP_STG
    LDA      #$00
    STA      XMAP_OK
    LDX      #$1E                   ; the game's zero page and temporaries kept
:   LDA      $49,X
    STA      WV_OAMSV,X
    DEX
    BPL      :-
    LDX      #$03
:   LDA      $04CD,X
    STA      WV_TMP,X
    DEX
    BPL      :-
    LDA      STAGE                  ; the screen's data: the stage's list ($BB04), entry N
    ASL      A
    TAY
    LDA      W2_SCREENS,Y
    STA      $49
    LDA      W2_SCREENS + 1,Y
    STA      $4A
    LDA      WV_N
    ASL      A
    TAY
    LDA      ($49),Y
    PHA
    INY
    LDA      ($49),Y
    CMP      #$FF                   ; past the stage's last screen: none
    BEQ      @none
    STA      $4A
    PLA
    STA      $49
    LDA      #<XMAP
    STA      $62
    LDA      #>XMAP
    STA      $63
    LDA      #<XATTR
    STA      $64
    LDA      #>XATTR
    STA      $65
    JSR      W2_BUILD
    LDA      #$01
    STA      XMAP_OK
    BNE      @back
@none:
    PLA
@back:
    LDX      #$1E
:   LDA      WV_OAMSV,X
    STA      $49,X
    DEX
    BPL      :-
    LDX      #$03
:   LDA      WV_TMP,X
    STA      $04CD,X
    DEX
    BPL      :-
    LDX      #$3C                   ; the attributes' sprites hidden
:   LDA      #$F8
    STA      XATTR,X
    DEX
    DEX
    DEX
    DEX
    BPL      :-
@done:
    RTS

; The tile read of world 2 ($AAE1, in place of STA $02 / STY $03; A the y, Y the x on the screen):
; the game's, unless the object reading is a margin object (WV_CTXF): its x on the screen is then
; Y + WV_CTH:WV_CTL, read in the screen it is in: $1B - 1 or $1B in the game's buffers, $1B + 1 in
; XMAP, empty cells elsewhere (ZERO_CELLS, zeros of the ROM); $00 left pointing at the cell, as the
; game leaves it (its callers read the cell below at +16). Leaves the read with the tile in A.
tile_read:
    STA      $02
    STY      $03
    LDA      WV_CTXF
    BNE      :+
    RTS
:   TYA
    CLC
    ADC      WV_CTL
    STA      WV_LO
    LDA      #$00
    ADC      WV_CTH
    STA      WV_HI
    LDA      WV_LO                  ; + the scroll: the screen (high byte) from $1B - 1
    CLC
    ADC      SCROLL_X
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO                  ; the cell: row (y & $F0) and column (x / 16)
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_LO
    LDA      $02
    AND      #$F0
    CLC
    ADC      WV_LO
    STA      WV_LO
    LDA      WV_HI
    BEQ      @left
    CMP      #$01
    BEQ      @right
    CMP      #$02
    BNE      @empty
    LDA      XMAP_OK
    BEQ      @empty
    LDA      #<XMAP
    STA      $00
    LDA      #>XMAP
    BNE      @cell
@left:
    LDA      SCREEN_X               ; the game's buffer of $1B - 1 ($AAE1)
    EOR      #$FF
    JMP      @buffer
@right:
    LDA      SCREEN_X
@buffer:
    AND      #$01
    ASL      A
    TAY
    LDA      W2_BUFFERS,Y
    STA      $00
    LDA      W2_BUFFERS + 1,Y
@cell:
    STA      $01
    LDA      WV_LO
    CLC
    ADC      $00
    STA      $00
    LDA      $01
    ADC      #$00
    STA      $01
    JMP      @read
@empty:
    LDA      #<ZERO_CELLS
    STA      $00
    LDA      #>ZERO_CELLS
    STA      $01
@read:
    LDA      WV_CTXF                ; an arrow's read is one only
    CMP      #$01
    BNE      :+
    LDA      #$00
    STA      WV_CTXF
:   PLA                             ; the read left, as its own RTS does
    PLA
    LDY      #$00
    LDA      ($00),Y
    RTS

; An arrow's tile test ($D68F, in place of JSR $E035): an arrow in a margin of world 2 reads its
; tile at its true place (one read, WV_CTXF 1).
arrow_tile:
    LDA      WV_MODE
    CMP      #$02
    BNE      :+
    LDA      WV_OM
    BEQ      :+
    LDA      OBJ_X,X                ; its read at x + 4: the high byte with that carry
    CLC
    ADC      #$04
    LDA      WV_XHI,X
    ADC      #$00
    BEQ      :+
    STA      WV_CTH
    LDA      #$00
    STA      WV_CTL
    LDA      #$01
    STA      WV_CTXF
:   JMP      ARROW_TILE

; An arrow's removal ($D69D, in place of LDA #$00 / STA $0701,X: every removal of an arrow, by its
; x, its y, its timer or its tile): its high byte cleared, the next one in the slot new.
arrow_gone:
    LDA      #$00
    STA      OBJ_KIND,X
    STA      WV_XHI,X
    TXA
    SEC
    SBC      #$38
    LSR      A
    LSR      A
    TAY
    LDA      #$00
    STA      WV_ARK,Y
    RTS

; Pit (or an object) on a moving platform ($E0C5, in place of JSR $DAB1; X the object, Y the
; platform's slot): a platform in a margin (WV_XHI,Y) tested on its 16-bit x (WV_STH:WV_SLT, the
; x it is drawn at): y as the game's (within 4 of the platform's y less 12), x within 16; the
; game's test otherwise (which takes any platform at x below 12 or from 244).
plat_test:
    LDA      WV_XHI,Y
    BNE      :+
    JMP      PLAT_TEST
:   LDA      OBJ_Y,Y
    SEC
    SBC      #$0C
    SEC
    SBC      OBJ_Y,X
    BCS      :+
    EOR      #$FF
:   CMP      #$04
    BCS      @no
    STY      WV_GY
    TYA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_SLT,Y
    SEC
    SBC      OBJ_X,X
    STA      WV_LO
    LDA      WV_STH,Y
    SBC      #$00
    LDY      WV_GY
    CMP      #$00
    BNE      :+
    LDA      WV_LO
    CMP      #$10
    BCC      @yes
    BCS      @no
:   CMP      #$FF
    BNE      @no
    LDA      WV_LO
    CMP      #$F1
    BCS      @yes
@no:
    SEC
    RTS
@yes:
    CLC
    RTS

; The platforms' list maker ($A97B, in place of LDA #$78 / STA $0701,X; Y the entry): the entry
; that the margin platform of slot X is (made ahead in its slot) is not made again: the platform
; goes on, every byte its own, at x $F8 (its place at Q), the game's from now on.
k78_make:
    LDA      WV_XHI,X
    BEQ      @game
    LDA      OBJ_KIND,X
    CMP      #$78
    BNE      @game
    STY      WV_GY
    LDA      K78_LIST + 2,Y
    STA      WV_LO
    LDA      K78_LIST + 1,Y
    STA      WV_HI
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_QL,Y
    CMP      WV_LO
    BNE      @other
    LDA      WV_QH,Y
    CMP      WV_HI
    BNE      @other
    LDY      WV_GY
    LDA      #$F8
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_XHI,X
    PLA                             ; the maker left, as its own RTS does
    PLA
    RTS
@other:
    LDY      WV_GY
@game:
    LDA      #$78
    STA      OBJ_KIND,X
    RTS

; ---------------------------------------------------------------------------------------------
; World 2's kind $48 (slot $C0, its upper half drawn from $D0): made at x $F7 the frame its wave
; is made (bank 2 $A78A: $A6DF its y the frame x 16 - 8, then $E053's reads: a free tile there,
; ground under it; $A6D7 its data and speeds), then it walks by its tile reads. With
; margin_edge_spawns its making is held ($A78A, w2_48_wait) and it is at the wide edge (x $F7 +
; OM), moving with the camera and walking in at its speed (a quarter of a pixel a frame); its y
; is the game's rule tried at its place at each tile column (the rows from the frame's, on XMAP
; or the game's map). With margin_freeze a picture there (its drawing $A812 in its own slot, the
; sprites taken to the second page), made by the game's $A6D7 when it reaches x $F7, on the y
; the rule finds there; without margin_freeze made at once there, awake (w2_handler_48:
; run at x $E7, its tile reads at its true place, handed to the game at $E7).

; The frame's part before the pictures: the hold, the y, the making.
w2_48_prep:
    LDX      #$C0
    LDA      OBJ_KIND,X
    AND      #$F8
    CMP      #$48
    BEQ      :+
    LDA      #$00                   ; none: no hold
    STA      W48_HOLD
    RTS
:   LDA      WV_XHI,X               ; made in its margin: sky_post and slot_hi keep it
    BEQ      :+
    RTS
:   LDA      OBJ_KIND,X
    AND      #$07
    BEQ      :+
    LDA      #$00                   ; the game's
    STA      W48_HOLD
    RTS
:   LDA      W48_HOLD
    BNE      @held
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BNE      :+
    RTS
:   LDA      #$01
    STA      W48_HOLD
    LDA      #$00
    STA      W48_Y
    LDA      #$F7
    CLC
    ADC      WV_OM
    STA      W48_XL
    LDA      #$00
    ADC      #$00
    STA      W48_XH
    LDA      #$00
    STA      W48_SUB
    JSR      w48_find
    JSR      w48_column
    STA      W48_COL
    JMP      @edge
@held:
    LDA      W48_XL                 ; with the camera
    SEC
    SBC      CAM_MOVED
    STA      W48_XL
    LDA      W48_XH
    SBC      #$00
    STA      W48_XH
    LDA      W48_SUB                ; and walking in at its speed ($BE96: $0A, a quarter of a
    CLC                             ; pixel a frame as the game moves it), so that it comes in
    ADC      #$40                   ; with the camera still too
    STA      W48_SUB
    BCC      @col
    LDA      W48_XL
    SEC
    SBC      #$01
    STA      W48_XL
    LDA      W48_XH
    SBC      #$00
    STA      W48_XH
@col:
    JSR      w48_column             ; a new tile column: its y found again there (the old one
    CMP      W48_COL                ; kept for the picture when there is no ground)
    BEQ      @edge
    STA      W48_COL
    LDA      W48_Y
    PHA
    LDA      #$00
    STA      W48_Y
    JSR      w48_find
    PLA
    LDX      W48_Y
    BNE      :+
    STA      W48_Y
:   LDX      #$C0
@edge:
    LDA      W48_XH                 ; at the screen's edge: made there, on the y the game's rule
    BNE      @ahead                 ; finds at that very place
    LDA      W48_XL
    CMP      #$F8
    BCS      @ahead
    LDA      #$00
    STA      W48_Y
    JSR      w48_find
    LDX      #$C0
    LDA      W48_Y
    BNE      :+
    LDA      #$00                   ; no ground there: the game makes it as the original
    STA      W48_HOLD
    RTS
:   JSR      w48_make
    LDA      W48_XL
    STA      OBJ_X,X
    LDA      #$00
    STA      W48_HOLD
@out:
    RTS
@ahead:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @out
    LDA      W48_Y                  ; awake: made now in its margin
    BEQ      @out
    JSR      w48_make
    LDA      W48_XH
    STA      WV_XHI,X
    STA      WV_XHIF
    LDY      #$0C
    LDA      W48_XL
    STA      WV_SLT,Y
    LDA      W48_XH
    STA      WV_STH,Y
    LDA      #$E7                   ; run 16 pixels inside its edge
    STA      WV_QL,Y
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_STN,Y
    STA      W48_HOLD
    RTS

; The tile column of its x + 8 (the column $E053 reads), its low byte in A.
w48_column:
    LDA      W48_XL
    CLC
    ADC      #$08
    STA      WV_LO
    LDA      W48_XH
    ADC      #$00
    LSR      A
    ROR      WV_LO
    LSR      A
    ROR      WV_LO
    LSR      A
    ROR      WV_LO
    LSR      A
    ROR      WV_LO
    LDA      WV_LO
    RTS

; Made by the game's routines at y W48_Y (its state 1): $A6D7's data and speeds.
w48_make:
    LDA      W48_Y
    STA      OBJ_Y,X
    JSR      W2_INIT_48
    LDX      #$C0
    INC      OBJ_KIND,X
    RTS

; Its y at W48_XH:W48_XL: the game's rule ($A6DF, $E053: y = row x 16 - 8, the tile at x + 8,
; y - 7 free, the one under it ground) tried on the rows from the frame's; W48_Y 0 when none.
; The game's tile results $04D3-$04D6 kept.
w48_find:
    LDX      #$03
:   LDA      $04D3,X
    STA      WV_TMP,X
    DEX
    BPL      :-
    LDA      #$10
    STA      WV_K
    LDA      FRAME
    STA      WV_E
@row:
    LDX      #$C0
    LDA      WV_E
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    SEC
    SBC      #$08
    STA      OBJ_Y,X
    STA      WV_D
    LDA      #$F7
    STA      OBJ_X,X
    LDA      W48_XL                 ; its reads at its true place: x - $F7
    SEC
    SBC      #$F7
    STA      WV_CTL
    LDA      W48_XH
    SBC      #$00
    STA      WV_CTH
    LDA      #$02
    STA      WV_CTXF
    JSR      TILE_PROBE
    LDA      #$00
    STA      WV_CTXF
    LDA      $04D5
    CMP      #$40
    BCS      @next
    LDA      $04D3
    CMP      #$40
    BCC      @next
    LDA      WV_D
    BEQ      @next
    STA      W48_Y
    JMP      @back
@next:
    INC      WV_E
    DEC      WV_K
    BNE      @row
@back:
    LDX      #$03
:   LDA      WV_TMP,X
    STA      $04D3,X
    DEX
    BPL      :-
    LDX      #$C0
    RTS

; The frame's part with the pictures: the held one drawn at its place (margin_freeze), greyed
; with margin_freeze_tint; a margin one's sprites' high bytes.
w2_48_draw:
    LDX      #$C0
    LDA      OBJ_KIND,X
    AND      #$F8
    CMP      #$48
    BNE      @out
    LDA      WV_XHI,X
    BEQ      :+
    LDY      #$0C
    LDA      #$01
    STA      WV_SHOW
    JMP      slot_hi
:   LDA      W48_HOLD
    BEQ      @out
    LDA      W48_Y
    BEQ      @out
    LDA      W48_XL
    STA      WV_TL
    STA      WV_LO
    LDA      W48_XH
    STA      WV_TH
    STA      WV_HI
    JSR      in_margin
    BCC      @out
    JSR      asleep_tint
    JSR      pic_clear
    LDX      #SCRATCH               ; drawn in the scratch slot ($A812; its upper half from
    LDA      W48_Y                  ; SCRATCH + $10, kept by pic_begin), taken to the second page
    STA      OBJ_Y,X
    LDA      WV_TL
    STA      OBJ_X,X
    LDA      #$FF                   ; facing left
    STA      OBJ_Y + 4,X
    JSR      W2_DRAW_48
    JMP      pic_copy
@out:
    RTS

; The kind $48's state 0 ($A78A, in place of JSR $A6DF): held (W48_HOLD) while it is at the wide
; edge, the state left; the game's otherwise (and the hold dropped when there is no margin or the
; option is off).
w2_48_wait:
    LDA      W48_HOLD
    BEQ      @game
    LDA      WIDE_HOST
    BEQ      @drop
    LDA      WV_OM
    BEQ      @drop
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @drop
    PLA
    PLA
    RTS
@drop:
    LDA      #$00
    STA      W48_HOLD
@game:
    JMP      W2_Y_48

; Its handler ($A6FC, in place of JSR $9F17): a margin one run at x $E7 with its tile reads at its
; true place (sky_pre, sky_post).
w2_handler_48:
    LDA      WV_XHI,X
    BNE      :+
    JMP      W2_SCROLL
:   JSR      sky_pre
    LDA      WV_SLT,Y               ; its reads at x16 - its run x
    SEC
    SBC      WV_QL,Y
    STA      WV_CTL
    LDA      WV_STH,Y
    SBC      #$00
    STA      WV_CTH
    LDA      #$02
    STA      WV_CTXF
    JSR      W2_BODY_48
    LDA      #$00
    STA      WV_CTXF
    JMP      sky_post

; ---------------------------------------------------------------------------------------------
; The collisions of the margin objects (WV_XHI not 0): kept out, the game's 8-bit compares of
; the low bytes being wrong across 256. An arrow's hit ($D948, in place of LDA $0700,Y / CLC /
; ADC #$06 / SEC / SBC $0700,X) and a touch ($D963, in place of LDA $0700,Y / SEC /
; SBC $0700,X): no hit (the carry set, back to the test's caller) when X or Y is a margin object;
; otherwise the game's instructions, their flags for its BCS.
gate_arrow:
    LDA      WV_XHI,X
    ORA      WV_XHI,Y
    BEQ      :+
    LDA      #$06
    STA      WV_N
    LDA      #$0E
    STA      WV_D
    JMP      gate_margin
:   LDA      OBJ_Y,Y
    CLC
    ADC      #$06
    SEC
    SBC      OBJ_Y,X
    RTS

; The touch test is the arrows' too ($D95C, Y = $38 or $3C; Pit's is Y = $20), and the arrow's
; ($D941, with y + 6) is world 2's kind $48's. With pit_attacks_4_3 off, an arrow in the same
; margin as a margin object is tested there: the game's distances (y within 12, or 14 from y + 6;
; x within 8) on the arrow's x and the object's 16-bit one; a hit leaves the test as the game's
; does (its caller's caller, the carry clear).
gate_touch:
    LDA      WV_XHI,X
    ORA      WV_XHI,Y
    BNE      :+
    LDA      OBJ_Y,Y
    SEC
    SBC      OBJ_Y,X
    RTS
:   LDA      #$00
    STA      WV_N
    LDA      #$0C
    STA      WV_D
gate_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATT43
    BNE      gate_no
    CPY      #$38
    BEQ      :+
    CPY      #$3C
    BNE      gate_no
:   LDA      WV_XHI,X
    BEQ      gate_no
    CMP      WV_XHI,Y
    BNE      gate_no
    LDA      OBJ_Y,Y
    CLC
    ADC      WV_N
    SEC
    SBC      OBJ_Y,X
    BCS      :+
    EOR      #$FF
:   CMP      WV_D
    BCS      gate_no
    STY      WV_GY
    TXA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      WV_SLT,Y
    LDY      WV_GY
    SEC
    SBC      OBJ_X,Y
    BCS      :+
    EOR      #$FF
:   CMP      #$08
    BCS      gate_no
    PLA
    PLA
    PLA
    PLA
    CLC
    RTS

gate_no:
    PLA
    PLA
    SEC
    RTS

; Pit's touch ($DA09, in place of LDA $A2 / BMI $DA05): none for a margin object.
gate_pit:
    LDA      WV_XHI,X
    BNE      :+
    LDA      $A2
    BMI      :+
    JMP      PIT_TOUCH_GO
:   JMP      PIT_TOUCH_NO

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): each stage loop's stirring (bank 2 $8095 and
; $9A38, bank 3 $8095 and $9CD5, bank 5 $8094, in place of JSR $EB21), the NMI's work done: the
; camera the next NMI scrolls to. In a vertical stage y = screen x 240 + line (the screen counts
; down, so y does, modulo 65536); in world 2 and the sky world x = ($1B - 1) x 256 + $FE; in a
; fortress (rooms of one screen) and elsewhere none.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JSR      frame_mode
    LDA      WV_MODE
    CMP      #$01
    BEQ      @vertical
    CMP      #$02
    BCC      @none
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      SCREEN_X
    SEC
    SBC      #$01
    STA      REPORT + 2
    LDA      #$01                   ; x
    STA      REPORT
    JMP      STIR
@none:
    LDA      #$00
    STA      REPORT
    JMP      STIR
@vertical:
    LDA      #$00
    STA      REPORT + 1
    STA      REPORT + 2
    STA      REPORT + 4
    LDA      SCREEN_Y
    STA      REPORT + 5             ; screen x 240 = screen x 256 - screen x 16
    LDA      SCREEN_Y
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      REPORT + 6             ; scratch: screen x 16 (low byte)
    LDA      SCREEN_Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      REPORT + 7             ; scratch: screen x 16 (high byte)
    LDA      REPORT + 4
    SEC
    SBC      REPORT + 6
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      REPORT + 7
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      SCROLL_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 6
    STA      REPORT + 7
    LDA      #$05                   ; x and y
    STA      REPORT
    JMP      STIR

; The level select (the component level_select): each stage loop's call after its test of the
; stage's end (bank 2 $809E and $9A41, bank 3 $809E and $9CDE, bank 5 $809D, in place of
; JSR $E198): paused, Select clears the stage the way its end does (bit 7 of $AB: the next
; stage, the fortress after the third, the next world after the fortress; the sky world's end
; goes on to its last part, as when it is flown through).
wide_level:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      PAUSED
    CMP      #$02
    BNE      @done
    LDA      PAD_EDGE
    AND      #$20                   ; Select
    BEQ      @done
    LDA      #$00
    STA      PAUSED
    LDA      WORLD                  ; the sky world: its screens loop until 50 enemies are
    CMP      #$03                   ; down ($C9, $9E5B; $B61E): first that count reached, the
    BNE      @clear                 ; flight on to Medusa's part; there, the end
    LDA      SKY_KILLS
    CMP      #SKY_LOOPS
    BCS      @clear
    LDA      #SKY_LOOPS
    STA      SKY_KILLS
    BNE      @done
@clear:
    LDA      STAGE_FLAGS
    ORA      #$80
    STA      STAGE_FLAGS
@done:
    JMP      PAUSE_TASK

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Kid Icarus (USA, Europe) widescreen hack pack.

Usage: python -I tools/build.py <Kid Icarus (USA, Europe).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome (8 KiB,
no zone data), which Zaxnes shows to instruction fetches from power-on, the extension unlocked,
its registers and RAM at $5000-$57FF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/kidicarus.rs); a vertical stage's are black.
"""

NAME = 'Kid Icarus (USA, Europe) widescreen'
SOURCE_CRC = 0xD9F0749F         # Kid Icarus (USA, Europe), data without the header
# The builds: (name, region, places). Rev 1 (and its Virtual Console release) moved the fixed
# bank's code from the damage on by $38 bytes; bank 2's stage loop is where the first build has
# it, its calls to the moved routines changed.
FIRST = {'damage': 0xDB2E, 'sprites': 0xEB2E, 'stir': 0xEB21, 'pause': 0xE198, 'removed': 0xDD2B,
         'hurt': 0xCFA3, 'arrow': 0xD948, 'touch': 0xD963, 'pit': 0xDA09, 'sky': 0xB149,
         'edge': 0xD675, 'remove': 0xDD1D, 'sky_lr': 0xA0EC, 'sky_38': 0xA3F6, 'init_lr': 0xA090,
         'y30': 0xA0DD, 'init_38': 0xA3BE, 'scroll': 0xA1D4, 'remove_test': 0xDD08,
         'arrow_tile': 0xD68F, 'arrow_gone': 0xD69D, 'plat': 0xE0C5, 'plat_test': 0xDAB1,
         'tile_e035': 0xE035, 'probe': 0xE053, 'zero': 0xF700}
# Rev 1: the fixed bank's code from the hurting tiles on is $38 bytes further; bank 3's sky world
# damage 5 bytes before.
REV1 = {'damage': 0xDB66, 'sprites': 0xEB66, 'stir': 0xEB59, 'pause': 0xE1D0, 'removed': 0xDD63,
        'hurt': 0xCFDB, 'arrow': 0xD980, 'touch': 0xD99B, 'pit': 0xDA41, 'sky': 0xB144,
        'edge': 0xD6AD, 'remove': 0xDD55, 'sky_lr': 0xA0E7, 'sky_38': 0xA3F1, 'init_lr': 0xA08B,
        'y30': 0xA0D8, 'init_38': 0xA3B9, 'scroll': 0xA1CF, 'remove_test': 0xDD40,
        'arrow_tile': 0xD6C7, 'arrow_gone': 0xD6D5, 'plat': 0xE0FD, 'plat_test': 0xDAE9,
        'tile_e035': 0xE06D, 'probe': 0xE08B, 'zero': 0xF0E2}
BUILDS = {
    0xD9F0749F: (NAME, 'ntsc', FIRST),
    0xD67FD6A6: ('Kid Icarus (USA, Europe) (Rev 1) widescreen', 'ntsc', REV1),
    0x654EC7C0: ('Kid Icarus (USA, Europe) (Rev 1) (Virtual Console) widescreen', 'ntsc', REV1),
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB
STAGE_BANK = 2                  # the stages' code (bank 2 at $8000)
# The stage loops: (bank, the place of their JSR to the stirring); their JSR to the pause task 9
# bytes on. Bank 2: the vertical world 1 and world 2; bank 3: world 3 and the sky world; bank 5:
# the fortresses.
LOOPS = [(2, 0x8095), (2, 0x9A38), (3, 0x8095), (3, 0x9CD5), (5, 0x8094)]


def le(address):
    return f'{address & 0xFF:02x} {address >> 8:02x}'


def configure(places):
    """The hooks, checks and aids of a build, from its places; the assembler's defines."""
    global HOOKS, CHECKS, AIDS
    damage, sprites, stir, pause, removed = (places[k] for k in ('damage', 'sprites', 'stir', 'pause', 'removed'))
    hurt, arrow, touch, pit, sky = (places[k] for k in ('hurt', 'arrow', 'touch', 'pit', 'sky'))
    edge, remove, sky_lr, sky_38 = (places[k] for k in ('edge', 'remove', 'sky_lr', 'sky_38'))
    init_lr, y30, init_38, scroll = (places[k] for k in ('init_lr', 'y30', 'init_38', 'scroll'))
    remove_test = places['remove_test']
    arrow_tile, arrow_gone, plat, plat_test = (places[k] for k in ('arrow_tile', 'arrow_gone', 'plat', 'plat_test'))
    tile_e035, probe, zero = (places[k] for k in ('tile_e035', 'probe', 'zero'))
    os.environ['WIDE_DEFINES'] = (f'STIR=${stir:04X},PAUSE_TASK=${pause:04X},'
                                  f'PIT_TOUCH_GO=${pit + 4:04X},PIT_TOUCH_NO=${pit - 4:04X},'
                                  f'SKY_INIT_LR=${init_lr:04X},SKY_Y30=${y30:04X},SKY_BODY=${sky_lr + 3:04X},'
                                  f'SKY_INIT_38=${init_38:04X},SKY_BODY_38=${sky_38 + 3:04X},'
                                  f'SKY_SCROLL=${scroll:04X},REMOVE=${remove:04X},REMOVE_TEST=${remove_test:04X},'
                                  f'ARROW_TILE=${tile_e035:04X},PLAT_TEST=${plat_test:04X},'
                                  f'TILE_PROBE=${probe:04X},ZERO_CELLS=${zero:04X}')
    # The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address
    # of the fixed bank, or (bank, address). The reset, before the wait for the PPU (the margin
    # asked for once); the NMIs' last call (the frame's settings and sprites); world 2's kind
    # $78 handler (its margin objects); an object's removal (the pictures leaving left); the
    # collision tests (the margin objects kept out). src/wide.s.
    HOOKS = [
        (0xC002, 'a9 00 8d 00 20', lambda s: jsr(s['wide_boot'])),
        (0xC856, 'a5 b6 48', lambda s: jmp(s['wide_late'])),
        ((STAGE_BANK, 0xA9A4), 'bd 01 07 29 f8', lambda s: jsr(s['k78_handler'])),
        (removed, 'a9 f8 9d 00 07', lambda s: jsr(s['wide_removed'])),
        (arrow, 'b9 00 07 18 69 06 38 fd 00 07', lambda s: jsr(s['gate_arrow'])),
        (touch, 'b9 00 07 38 fd 00 07', lambda s: jsr(s['gate_touch'])),
        (pit, 'a5 a2 30 f8', lambda s: jmp(s['gate_pit'])),
        # The sky world: the handlers of the kinds born at the edges (their JSR to the move with
        # the camera); Pit's arrows at the screen's edge.
        ((3, sky_lr), '20 ' + le(scroll), lambda s: jsr(s['sky_handler'])),
        ((3, sky_38), '20 ' + le(scroll), lambda s: jsr(s['sky_handler_38'])),
        (edge, 'bd 03 07 c9 fc', lambda s: jsr(s['arrow_edge'])),
        # World 2's kinds born at the right edge: $38 and $28 (their move with the camera), $40
        # (its removal test, its first instruction).
        ((STAGE_BANK, 0xA0F5), '20 17 9f', lambda s: jsr(s['w2_handler_38'])),
        ((STAGE_BANK, 0xA3E3), '20 17 9f', lambda s: jsr(s['w2_handler_28'])),
        ((STAGE_BANK, 0x9E39), '20 ' + le(remove_test), lambda s: jsr(s['w2_handler_40'])),
        # World 2's kind $48 (its state 0's first call, its move with the camera); its tile read
        # (the map beyond the game's); the platforms' maker and Pit's test on a platform; the
        # arrows' tile test and removal.
        ((STAGE_BANK, 0xA78A), '20 df a6', lambda s: jsr(s['w2_48_wait'])),
        ((STAGE_BANK, 0xA6FC), '20 17 9f', lambda s: jsr(s['w2_handler_48'])),
        ((STAGE_BANK, 0xAAE1), '85 02 84 03', lambda s: jsr(s['tile_read'])),
        ((STAGE_BANK, 0xA97B), 'a9 78 9d 01 07', lambda s: jsr(s['k78_make'])),
        (plat, '20 ' + le(plat_test), lambda s: jsr(s['plat_test'])),
        (arrow_tile, '20 ' + le(tile_e035), lambda s: jsr(s['arrow_tile'])),
        (arrow_gone, 'a9 00 9d 01 07', lambda s: jsr(s['arrow_gone'])),
    ]
    # The game's code the hack relies on: (place, length): the reset's wait after the hook, the
    # NMIs' last call's rest, the damage's store, the vertical stage loop, world 2's kind $78 handler,
    # its set, its list reader, its maker, the items' reader and drawing, the drawing routines,
    # the removal's rest, the collision tests' rest, Pit's touch test's exits.
    CHECKS = [(0xC007, 0x10), (0xC859, 0x0D), (damage + 2, 0x06),
              ((STAGE_BANK, 0x8098), 0x06), ((STAGE_BANK, 0x80A1), 0x09), ((STAGE_BANK, 0x80B8), 0x0A),
              ((STAGE_BANK, 0xA9A9), 0x1F), ((STAGE_BANK, 0xA9F4), 0x05), ((STAGE_BANK, 0xA936), 0x2A),
              ((STAGE_BANK, 0xA960), 0x30), ((STAGE_BANK, 0xAA07), 0x63), ((STAGE_BANK, 0xAA98), 0x0F),
              (0xC4CD, 0x08), (0xC667, 0x10), (removed + 5, 0x0F), (arrow + 10, 0x08), (touch + 7, 0x1A),
              (pit - 4, 0x04), (pit + 4, 0x0E),
              # the sky world: the makers of the edge kinds, their y, the handlers' rest, the move
              # with the camera, the arrows' removal branch, the removal of an object
              ((3, init_lr), 0x4D), ((3, y30), 0x04), ((3, init_38), 0x1B), ((3, sky_lr + 3), 0x10),
              ((3, sky_38 + 3), 0x10), ((3, scroll), 0x0C), (edge + 5, 0x02), (remove, 0x20),
              # world 2: the makers of its edge kinds, the handlers' rest, the move with the camera
              ((STAGE_BANK, 0x9E0E), 0x20), ((STAGE_BANK, 0xA3A4), 0x22), ((STAGE_BANK, 0xA0B7), 0x24),
              ((STAGE_BANK, 0x9E3C), 0x08), ((STAGE_BANK, 0xA3E6), 0x10), ((STAGE_BANK, 0xA0F8), 0x10),
              ((STAGE_BANK, 0x9F17), 0x0C), (remove_test, 0x15),
              # the kind $48's making, drawing and handler's rest; the screen builder and its
              # tables; the tile read's rest; the maker's rest; the platform test, the arrows'
              # tile read, removal's rest, an object's tile reads; the empty cells
              ((STAGE_BANK, 0xA6D7), 0x18), ((STAGE_BANK, 0xA812), 0x46), ((STAGE_BANK, 0xA6FF), 0x08),
              ((STAGE_BANK, 0xAE66), 0x2A), ((STAGE_BANK, 0xBB04), 0x06), ((STAGE_BANK, 0xBAF4), 0x04),
              ((STAGE_BANK, 0xAAE5), 0x10), ((STAGE_BANK, 0xA980), 0x10), (plat_test, 0x3E),
              (tile_e035, 0x14), (arrow_gone + 5, 0x0E), (probe, 0x2A), (zero, 0x20)]
    # The aids: (component, label, label_fr, hooks).
    AIDS = [
        # Invincible: the damage of a touch or a shot taken from the health (SBC ($00),Y at $DB2E:
        # SBC #$00), of the hurting tiles every 32 frames ($CFA3 DEC $A6: NOPs), and the sky
        # world's (bank 3 $B149 SBC $07FF: SBC #$00).
        ('invincible', 'Invincible (falls still end a life)',
         'Invincible (les chutes coûtent toujours une vie)', [
            (damage, 'f1 00', 'e9 00'),
            (hurt, 'c6 a6', 'ea ea'),
            ((3, sky), 'ed ff 07', 'e9 00 ea'),
        ]),
        # No slowdown: the NMIs' sprite copy (LDA #$00 / STA $2003): the overclock first.
        ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
            (sprites, 'a9 00 8d 03 20', lambda s: jsr(s['wide_clock'])),
        ]),
        # Smooth scrolling: each stage loop's stirring (JSR to it), the NMI's work done.
        ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
            (loop, '20 ' + le(stir), lambda s: jsr(s['wide_smooth'])) for loop in LOOPS
        ]),
        # Level select: each stage loop's call after the stage's end test.
        ('level_select', 'Level select (paused, Select: next stage)',
         'Sélecteur de niveau (en pause, Select : niveau suivant)', [
            ((bank, address + 9), '20 ' + le(pause), lambda s: jsr(s['wide_level'])) for bank, address in LOOPS
        ]),
    ]


import os  # noqa: E402 (configure() above sets the assembler's defines)
HOOKS = CHECKS = AIDS = None

# ---------------------------------------------------------------------------------------------
# The builder (the same for the games of bank-switched PRG in 16 KiB banks, the last one fixed at
# $C000: a hook's place is a CPU address there, or (bank, address) in a switchable bank).

import os
import shutil
import subprocess
import sys
import zlib


PACK_START = 0x2000
PACK_SIZE = 0x2000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


def pack_place(place):
    """A place: a CPU address of the fixed last bank, or (bank, address) of a switchable one."""
    if isinstance(place, tuple):
        return place
    assert place >= 0xC000, hex(place)
    return PRG_BANKS - 1, place


def offset_of(place):
    bank, address = pack_place(place)
    return bank * 0x4000 + (address & 0x3FFF)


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
    extra = [d for d in (os.environ.get('WIDE_DEFINES', '') + ',' + os.environ.get('WIDE_EXTRA', '')).split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(address), length)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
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
    global NAME, REGION
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Kid Icarus'
    NAME, REGION, places = BUILDS[crc]
    configure(places)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
