# TMNT II: The Arcade Game (USA): the widescreen hack

This document describes completely the modification of *Teenage Mutant Ninja Turtles II: The
Arcade Game (USA)* that Zaxnes ships as a built-in hack pack. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `tmnt2wide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt byte
for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: some of their
labels are wrong, section 2 gives the ones the probes confirmed). Many routines the hack relies on
are left as `.byte` there; their addresses below were read from the ROM with a disassembler run
on the bank (`probes/`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Teenage Mutant Ninja Turtles II - The Arcade Game (USA)*, MMC3, 256 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `A9217EA2` |
| Pack | `tmnt2-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Other builds | *Teenage Mutant Hero Turtles II* (Europe), CRC `C5657C12`, and (Australia), `7BCCAFBB`: `tmnt2-europe-widescreen.zxpk`, `tmnt2-australia-widescreen.zxpk` (PAL, MMC3); *Teenage Mutant Ninja Turtles* (Japan), `4A601A2C`: `tmnt2-japan-widescreen.zxpk` (NTSC, VRC4, mapper 25). Section 6 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`-`$FFFF`) and in banks 9 and 10; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: the file's 8 KiB banks 30 and 31 fixed at `$C000` and `$E000`; `$DB11`
  maps a pair of banks at `$8000`/`$A000` (A = `$20` + the even bank: `$28` is banks 8 and 9,
  `$2A` banks 10 and 11). A stage's data in banks `n` and `n + 1`, `n` the low five bits of
  `$E1E3 + stage`.
- The game runs whole in its NMI (`$FE0C`): the sprite DMA, the PPU queue (`$0300`), the scroll of
  the status bar, the raster IRQ's set-up and a `CLI` (`$F98E`, `$F9F9`: the IRQ under the status
  bar lands in the middle of the NMI's work), the copy of the camera for the raster split
  (`$FE47`-`$FE5C`), the pad (`$FED9`: read twice, a read the DMC's fetch spoils is dropped,
  `$FF05`), the game states (`$D172`, `$3C`: 3 in play, 4 a stage's end, 5 the next stage, its
  step in `$4B`), the sound (`$CA83`), the sprites (`$CE07`). The main loop (`$FDE7`-`$FDF2`) only
  stirs the random number `$22`.
- The status bar is rows 0-5 of the nametable; the IRQ at its bottom (`$FA74`) scrolls the
  playfield to `$0659` (pixels) and `$065C` bit 0 (nametable). The camera is `$B4:$B1` (screen,
  pixels), its fraction `$AE`; the scroll's step of the frame `$BA` (pixels) and `$B7` (fraction).
  The camera moves only while `$8B` is 0 (bank 6 `$8019`): a stage's waves stop it.
- A stage (`$42`, 0-11) is a row of screens of 256 pixels: the word at `$ECE8 + 2 x stage` points
  to a 3-byte header (the last byte the number of screens) and a screen number per screen; a
  screen's layout is the word at `$EDD6 + 2 x screen`, 48 bytes: a 32x32 block per byte, 8 to a
  row, 6 rows from nametable row 6. A block is 16 tiles, row by row, at the tile set's word
  `$EEBC + 4 x set` plus 16 x the block; its attribute byte at the word `$EEBE + 4 x set` plus the
  block; the set is `$EEB0 + stage`. The column drawer (`$DE39`-`$DF46`) writes a block's four
  rows of four tiles; `$DF57` splits its attribute byte across two of the nametable's.
- **The objects**: 18 slots, `$0400` + field x 18 + slot (`$0424` the kind, 0 free; `$047E` the x
  relative to the screen, 8 bits; `$0556` bits 0-1 the flag of an object past an edge: 1 past the
  right one, x = 256 + `$047E`, 2 past the left one, x = `$047E` - 256). Slots 0 and 2 are the
  turtles, 4-6 the objects that hurt the enemies besides the turtles (the hit test `$E811` takes
  them as attackers, `$E827`), 7-16 the enemies by pairs (a soldier and its second slot, kind 1,
  which copies its x, `$83BD`). The object loop (`$F0CB`) runs each slot's script through `$F10A`.
- **Where the enemies come from.** The stage's list (bank 9 `$A8CF`, its table `$A9D4 + 2 x
  stage`) makes its next entry (`$7E`) when the camera reaches the entry's trigger (screen and
  pixel, `$A8F8`-`$A905`); with no free slot pair it tries again each frame, and an entry whose
  screen the camera has passed is passed (`$A92E`). An entry is either a generator (kind `$23`,
  bank 10 `$8000`: every `$30` frames, while fewer than its count of its kind are alive, it sends a
  foot soldier from an edge, `$812C`: x `$10` flagged right or `$F0` flagged left, `$819E`) or an
  object at its x and y, flagged past an edge or not (`$A9AA`). The foot soldiers (kinds `$02`-
  `$2F`, one script, `$846B`) walk in by their speed until the x wraps onto the screen (`$891D`,
  `$F87C`'s carry), then clear the flag. The list's world objects (kinds `$80` and up: turrets,
  crates, crawlers) placed past the right edge are moved back by the scroll (`$F7BC`, the flag
  counted down as the x passes the edge) or by their own speed (`$F3F1`).
- **Off the screen.** The hit test skips a flagged object (`$E811`: `$0556` bits 0-1). The sprite
  build (`$CE07`, an object's draw `$CED6`) hides the sprites of a flagged object and those that
  wrap round an edge (`$CFED`-`$D042`). The flying objects (`$F3F1`) are removed 48 pixels past
  an edge (`$F3CB`). An object on the screen is held at the left edge by the scroll (`$F793`).
- The players' health is `$0568,X` (at most 60); a grab takes 3 every 32 frames (`bank 28
  $8EDF`), the hits their own amounts. The pause flag is `$3D`; player 1's buttons pressed this
  frame `$38`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/tmnt2.rs`): each margin tile is read from the stage's
  screen list, layouts and blocks as the column drawer reads them, at the world column under it,
  with its palette from the block's attribute byte. Rows 0-5, the status bar's, keep empty
  margins; a row of the playfield is decoded only when 28 of its 32 visible tiles are the stage's:
  the title, the menus, the turtle select, the cut scenes keep empty margins. Past the stage's
  first and last screen the margins are empty (the backdrop).
- **The margin** is asked for at the reset (`wide_boot`, `$FDA6`) and each frame at the sprite
  build's first call (`wide_frame`, `$CE07`); the frame's objects' margin OM is the host's margin,
  at most 200, 0 with `margin_enemies` off.
- **Enemies in the margins** (`margin_enemies`, bit 0, on). The game's flag is the x's ninth bit:
  - the draw: the sprite build's call of an object's draw (`$CE87`, `JSR $CED6`) goes through a
    vector, the game's own draw without OM, or with OM a copy of it (`wide_draw_copy`,
    `$CEA3`-`$D043` checked byte for byte) whose sprite test (`wide_spr`, the game's `$CFED`)
    takes the object's 16-bit x (its flag the high byte) plus the sprite's signed offset: on the
    screen kept, in a margin of OM kept with its high byte in `WIDE_SPRHI` (`$5007` bit 5, the
    page `$02` declared at `$500C` each build), past it hidden as the game hides one;
  - the flying objects' band (`$F3DD`, `$F3E6`): removed 48 + OM pixels past an edge;
  - the list's foot soldiers (bank 9 `$A9C6`): made OM further out past their edge (`push_x`),
    within the stage's ends (the camera on its first screen, the stage's last screen), so that
    they walk in from the wide view's edge instead of appearing in the margin;
  - the list's world objects past the right edge (kinds `$80` and up, flag 1, without counters or
    list flags): made ahead (`wide_list`, `$D2F5`: after the game's read, up to 8 entries ahead
    of its next) as soon as their place (x + the trigger less the camera) is within the margin,
    at that place; the game's read then passes them (`wide_list_read`, bank 9 `$A8EE`), as once
    made. Their list bytes (`$7E`, `$0712`, `$DE`) are kept around the making. Two kinds are
    made at the game's time and place, drawn in the margin from there: `$83` and `$9F`, whose
    entries set the list's flags `$0712`/`$DE` (b3 bits 2-3), which steer the soldiers' entry
    (`$8957`) from the moment they are made.
  The flag stays the game's: in a margin an object acts, is hit by nothing and is removed as the
  original's off the screen; an object on the screen is held at the left edge by the scroll as in
  the original (`$F793`: its AI, collisions and the turtles' reach are 8-bit screen coordinates).
- **Asleep** (`margin_freeze`, bit 5, off by default) and **grey** (`margin_freeze_tint`, bit 6, off by default): an
  object made ahead sleeps: the object loop's script call (`$F0F1`, through a vector: the game's
  `$F10A` without OM) runs it once (its set-up), then not, and moves it back by the scroll as the
  game moves a world object (`$F7BC`); it wakes at its trigger (the place and the time the game
  makes it), when it reaches the screen, or with the option off. Greyed: its sprites' flag
  `WIDE_SPRHI + 1`. The sleeper is known by its slot and its kind as the set-up leaves it (the
  turrets of stage 9 are made as kind `$94` and set `$92`); another kind in the slot wakes it.
- **Attacks limited to 4:3** (`turtle_attacks_4_3`, bit 7, off by default): the objects that hurt the enemies
  (slots 4-6) keep the original's band (48 pixels) and are not drawn past the edge. Off, they are
  drawn in the margins and removed at the moved band (eight scripts remove their object as soon
  as it is flagged, `LDA $0556,X / AND #$03`: banks 0, 9, 12 and 23; `wide_flagged` reads 0 there
  for slots 4-6), and the hit test (`$E82B`) takes none past
  an edge: its 8-bit compare would take one 200 pixels into a margin for one on the other side of
  the screen, and nothing in a margin can be hit by the game's rule. The turtles themselves
  cannot leave the screen and fight hand to hand.
  With the option off, the margin enemies' turns are translated (`wide_obj_turn`, the object
  loop's vector): a foot soldier flagged within the margins, or on the screen within 16 pixels
  of an edge, plays its turn with it, the turtles and the attackers put on the screen the same
  distance apart (turtle 1 at 128 - d / 2, the soldier d further, d at most 120 either way, the
  offset a whole number of 16-pixel blocks: the soldiers align their x on the stage's grid,
  `$92D6`). The game's own turn runs on those x's: its hit test (`$E811`, its flag skip and its
  8-bit compare then true for a soldier in the margin), its moves (`$F793`, its 21 direct writes,
  the clamp at 0). Then every x is put back on its 16-bit place and the flag `$0556` set from it;
  anything the turn made (a shot, an item) is moved by the same offset; a turtle out of the
  translated screen is put at its far end and an attacker out of it flagged (no hit). A soldier
  hit in a margin is knocked back there, recovers there and is hit again there; with the option
  on (off by default) no turn is translated.
- **Edge spawns** (`margin_edge_spawns`, bit 8, on): the generators' foot soldiers (bank 10
  `$815A`) are sent OM further out past their edge (the same `push_x`, within the stage's ends).
  The generator's own cap (its count of its kind alive, `$81C1`) and the slot pairs bound them.
- **The reserve** (`margin_reserve`, bit 9, on): a soldier sent from the wide edge, and an object
  made ahead, leave one enemy slot pair free (`RES_KEEP`); when they cannot, the soldier comes
  from the game's own edge and the object waits for the next frame (at the latest the game makes
  it at its trigger). The game's state of an enemy spans 30 tables and its scripts run on its
  slot, so the soldiers keep their slots; the pair kept free is the room for the game's own
  spawns (its list, its generators, the enemies' shots and items).
- **Slotless** (`margin_freeze_slotless`, bit 10, off by default, with `margin_freeze`): an object made ahead
  is a picture instead: made in a free pair, its script run once (its bank pair `$20`), its frame,
  palette, kind and place kept, its slot freed (`$F4D1`); at the sprite build's end (`$CE95`) each
  picture is drawn through the draw's copy in a free slot (7-17) lent for the draw alone, greyed;
  at its trigger the picture is dropped and the game makes the entry itself. The lent slot is
  given back as the game frees one (kind, frame, flag, x, attribute and the three y's,
  `$F4D1`). An object with
  nothing to draw after its set-up (frame 0: the turrets of stage 9, the crawlers `$96` and the
  pipe `$9A` of stage 11), or with the four pictures taken, stays a sleeper in its slot instead.
- **No CPU time without a margin**: without OM the hack's code each frame is the frame's
  settings and, per object, two hooks: the draw's indirect jump (5 cycles; its vector set
  earlier in the same sprite build) and the script call's, which tests its vector first (11
  cycles: unset, 0, in a state made without the pack or with the pack turned on in play, it
  takes the game's call); the game's object draw and script calls are its own.
- **No slowdown** (component `no_slowdown`, on): the NMI's copy of the camera (`$FE47`) becomes
  `JSR wide_clock` and a jump to `$FE5D`: overclock 255, then the same copy. Off, the frame's
  settings ask for `HACK_LINES` (16) lines with OM, none without. The overclock is armed at line
  240 and ends at the game's idle loop (`$FDE7`-`$FDF2`, the catalogue's `idle_loop`): it serves
  an NMI still running at the next frame's end.
- **Smooth scrolling** (component `smooth_scroll`): at the NMI's end (`$FE75`), the frame's work
  done, the camera of the next frame's playfield is reported (`$B1`, `$B4`, the fraction `$AE`).
- **Level select** (component `level_select`): the NMI's pad reading (`$FE69`): paused in play
  (state 3, `$3D` set), Select ends the stage the way the game does once its last enemy is beaten
  (state 4, step 2): the stage's end, its scene, then the next stage (`$D36C`, `INC $42`). After
  stage 11 it is the ending. The game has no stage select of its own.
- **Invincible** (component `invincible`): the NMI's call after the pad (`$FE6C`): the players'
  health set back to 60 before the frame's logic (player 2's in a game for two, `$47`), so no hit
  nor grab brings it to 0.

Not here, for this game: nothing of the option list is left out, and every build has the same
options (section 6).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects past an edge drawn in the margins, their band moved out; the list's soldiers from the wide edge, its world objects made ahead |
| `invincible` | 1 | off | the players' health refilled each frame |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | paused, Select: the next stage |
| `margin_freeze` | 5 | off | an object made ahead asleep until its trigger |
| `margin_freeze_tint` | 6 | off | asleep objects in grey |
| `turtle_attacks_4_3` | 7 | off | the objects that hurt the enemies removed at the original's band |
| `margin_edge_spawns` | 8 | on | the generators' soldiers sent from the wide edge |
| `margin_reserve` | 9 | on | margin spawns leave an enemy slot pair free |
| `margin_freeze_slotless` | 10 | off | an asleep object is a picture, taking no slot |

With a margin of 0, or `margin_enemies` off, the game's code and data are the original's (section
5 for the timing).

## 5. Checks

- The model against the nametables: stage 1 at the start and walked right: 792 of 792 visible
  tiles, 768 of 768 palettes; the status bar, the title and the turtle select have empty margins.
- Enemies in the margins, stage 1 at margin 128 (`ENTLOG`, every birth with its kind, flag and
  x): the generators' soldiers made at x `$90` flagged right (16 + 128 past the edge) and `$B0`
  flagged left (the camera 64 pixels into the stage: the push capped to it), walking in, drawn in
  the margins (pictures), on the screen as the game's (`$0556` cleared at the wrap); the list's
  first soldier at the stage's start not pushed (the camera at 0). Twelve runs, the level select
  taking each to a later stage, 3000 frames of fighting at margins 0 and 128 (the camera held by
  the first waves: stages 1-6 and 11 reached their soldiers): every soldier made flagged reached
  the screen in both (none removed before, but those of a stage left by the level select while
  they walked in), the same kinds made (`$02`, `$06`); at margin 128 the x's are the game's plus
  128 or the cap (`$90`, `$98`, `$A0`, `$68`), or the game's own with the pairs short (the
  reserve). A test build with `RES_KEEP` 6 (no pair ever free enough: every margin spawn from the
  game's edge) makes stage 1's soldiers at the game's `$10`, `$E0`, `$F0`.
- The stage's list read through (the camera freed by holding `$8B` at 0, Right held): stage 3
  ($42 = 2) and stage 11 ($42 = 10) walked to their end of section, no hang, the list's index
  advancing as the game's.
- Made ahead, stage 11 (`$42` = 10, the camera freed by holding `$8B` at 0): the turrets (kind
  `$92`) of entries 3 and 4 made at x `$7F` flagged right at the camera 1 (64 + 63 pixels ahead),
  asleep and greyed in the right margin, awake at their trigger (camera `$40`, `$60`); the marks
  cleared as the game's read passed them. With slotless: pictures drawn in the margin, the game
  making entry 3 itself at its trigger at x `$40` flagged right, its original place.
- The reserve: with all five pairs taken a soldier came at the game's own `$10`.
- Attacks in the margins (`turtle_attacks_4_3` off, options `777`), stage 1 with the bot:
  right margin, slot 13: hit on the screen at x `$F9` (health 4 to 2, hurt state 4), knocked
  back across the edge (`$FA`... 256 + `$03`, flagged right), recovered there (state 2), hit
  again there at 256 + 3 (2 to 0), knocked back to 256 + `$47`, dying (state 5). Left margin
  (a soldier put at -16, turtle 1 at `$12`, Left held): hit at -13 (4 to 2), knocked back to
  -23, back to -13, hit again (2 to 0), knocked back to -81, dying, drawn in the left margin all
  along. Before the offset was a whole number of blocks a soldier near the left edge was
  aligned on the grid across the wrap (`$92ED`: x 9 to `$FF`, flag 0, the right edge); with it,
  and the 16-pixel edge band translated, it walks on from -1 to 0. 10000 frames of stage 1 and
  stages 3 and 6 with the waves ended: no hang.
- Attacks limited to 4:3, stage 6 (`$42` = 5, the traffic cones a turtle kicks: kind `$87` in
  slot 4, its script bank 0 `$8A7D`, which removes it as soon as it is flagged, `$8A88`, as do
  seven other attackers' scripts: the hooks `wide_flagged`). On (the default): the kicked cone
  removed at the edge as the original's (its last x `$FC`). Off: it flies on, flagged, into the
  right margin (x 256 + `$AE`), drawn there (picture at frame 3096), removed at the moved band
  (48 + 128); the enemies' states traced over frames 3060-3125 show no hit while it was in the
  margin (the hit test takes no attacker past an edge, `wide_attacker`).
- Smooth scrolling (`SMOOTHLOG`, stage 1 with Right held, M = 128): 61 moving frames, the
  reported camera the playfield's scroll on all (offset 0).
- Level select: paused in stage 1, Select: state 4, then 5, then stage 2 (`$42` = 1) in play.
- Invincible: the run in which player 1 loses a life without it keeps health 60 and both lives.
- Parity (options off, against the ROM without the pack, from power-on through the title and the
  turtle select into stage 1, fighting, `$22` pinned at each frame): the RAM the same up to the
  first frame whose pad read the DMC's fetch spoils on one side only (frame 1684 at margins 0 and 128,
  options off: the hack's run dropped a held press the original read; the RAM identical at frames
  1000, 1400, 1600 and 1683). The game's timing is chaotic: its raster IRQ
  lands in the NMI's code and the NMI's entry waits for the main loop's instruction, so any cycle
  the hack adds moves which frame's pad read is spoiled (the game drops it, `$FF05`) and the
  stirring of `$22`, the same as an idle-loop random number (REQUIREMENTS D11). Without a margin
  the hack adds the frame's settings and 5 cycles per object; a first version that tested each
  sprite in the game's loop moved a press at frame 1648.
- CPU time: 6600 frames of stage 1 fighting, five enemies and generators: the game's frame counter
  `$1B` stalled 4 frames (the transitions) with and without the pack, the hack without overclock.
- Made ahead, in play at margin 128 with the default options (the probe's `WAVEEND=3` with the
  level select: each generator sends no more, `$05B0` 0, the mousers' hole `$34` its last, `$05B0`
  7; each soldier and world object dies at its next hit, health 0, brought before player 1, who
  fights; a turret awake 120 frames is taken away, the bot cannot reach their walls; a wave whose
  enemies are all gone has `$8B` cleared after 300 frames, as its last enemy's end does at bank
  23 `$B27F`, stage 10's boss losing the piece that does it; every other end the game's own).
  The waves ended so, as the game ends them (bank 10 `$805B`-`$8071`: the count 0, no enemy of
  another kind in slots 7-16, `$05FA` 0):
  - stage 3 (`$42` = 2): the pizza sign `$8B` (entry 11) a picture from frame 7020 (record entry
    `$0C`, x `$4F8` in the stage), greyed in the right margin (frame 7500), the game making it at
    its trigger at x `$20` flagged right (frame 7981, its original place, red); `$8C` (entry 15) a
    picture from 8280, made by the game at x `$20` at 8689. With slotless off: made in slot 7 at x
    `$7F` (7012), asleep, `$8C` in slot 9 at `$7F` (8343);
  - stage 6 (`$42` = 5): `$8B` (entry 36) a picture from 11850, made by the game at x `$20` at
    12232; slotless off: slot 7 at `$7F` (11841);
  - stage 9 (`$42` = 8): the turrets (list kind `$94`, entries 34 and 35) made at camera `$5FA`
    in slot 7 at x `$7D` flagged right (stage x `$777`; the original's: trigger `$638` + 256 +
    `$40` = `$778`), asleep (nothing to draw after the set-up: a sleeper even with slotless), moved back by
    the scroll pixel for pixel, awake at camera `$63B` at x `$3A` (the original's place within the
    frame's step). Before the fix of the kind after the set-up, they woke at once: shooting from
    the margin a screen early;
  - stage 10 (`$42` = 9): `$8B` (entry 31) a picture from 25170, made by the game at x `$20` at
    25893; slotless off: slot 9 at `$7F`;
  - stage 11 (`$42` = 10): the turrets `$92` pictures (entries 3 and 4), made by the game at x
    `$40` at their triggers; the pipe `$9A` (entry 10) a sleeper in slot 9 at x `$7D` flagged
    right at camera `$173` (stage x `$2F0`, the original's), awake at camera `$1E2` at x `$0B`;
    the crawlers `$96` (entries 12, 13) sleepers in slots 11 and 13 at x `$78` (camera `$217`,
    stage x `$38F`, the original's `$390`), awake at camera `$285` (trigger `$280`).
- Other builds (A12), each into stage 1 at margin 128 with the default options: the pack applies
  whole (47 of 47 places of the base, and the four aids); the margins decoded (the playfield's
  background in both margins once the camera is past the first 64 pixels); the list's first
  soldiers made at `$B0` flagged left and `$90` flagged right, walking in; the level select takes
  stage 1 to stage 2; the health stays 60 with `invincible`. The Japanese build's raster split
  (VRC4's CPU-cycle IRQ) is in place with the overclock (armed at line 240, before its NMI sets
  the IRQ).

## 6. The other builds

The European and Australian ROMs (PAL; Australia's is Europe's but for some text) and the
Japanese original (*Teenage Mutant Ninja Turtles*, Konami VRC4, mapper 25) have their own packs,
built from the same `src/wide.s` by `tools/build.py` (its `BUILDS`) and given the same options.
Each place was found by its role: the USA's code at the place, its addresses masked, searched in
the build, then compared in full instruction by instruction, operands included but for the
addresses (`probes/a12.py`, `probes/scanm.py`); none is left without an equivalent.

| | Europe, Australia | Japan |
|---|---|---|
| switchable banks' places (banks 9, 10, the attackers' scripts of 0, 9, 12, 23) | the USA's | banks 9, 10 the USA's; the scripts' `$886B`, `$8A9C`, `$8AE5`, `$9357` (bank 0), `$BBA1` (9), `$8B6C`, `$920A` (12), `$BA42` (23) |
| fixed banks' places | the USA's + 4 (`$CE07`-`$D172`) or + 7 (`$D2F5` on) | moved by -`$3C` to +`$87` (`build.py`, `_JP_MOVES`) |
| the reset's hook | `$FDAD` | `$FD8B` |
| the NMI's calls (pad, its call after, the copy of the camera, its end) | `$FE70`, `$FE73`, `$FE4E`, `$FE7C` | `$FE88`, `$FE8B`, `$FE66`, `$FE9C` (another order: the sprite build last but for two copies) |
| the bank pair mapping (`MAP_PAIR`) | `$DB18` (MMC3) | `$DAF8` (VRC4: `$8FFF`, `$AFFF`) |
| the players' sprite tables (bank pair `$20`) | the USA's | `$9B38`, `$B55A` (`SPR_TAB_PL`, `SPR_TAB_20`) |
| the idle loop (`idle_loop`) | `$FDEE`-`$FDF9` | `$FE0D`-`$FE18` |
| the decoder's tables (`wide_decode/tmnt2.rs`) | the USA's + 7 | `$ECEA`, `$EDD8`, `$EEB2`, `$EEBE`, `$E1E0` |

The routines `src/wide.s` calls (`READ_JOY`, `NMI_TASK`, `OBJ_DRAW`, `MAP_PAIR`, `OBJ_SORT`,
`OBJ_RUN`, `OBJ_FREE`, the sprite tables) are ca65 defines of each build; a hook's replaced bytes
are the build's own at its place, the same instruction as the USA's (checked, its address
operand the build's).

Savestates: one made without the pack loads with it (its hooks take the game's path until the
frame's settings set their vectors: checked with a state of stage 1 made without the pack,
options 0 and `7E5`, the game running on). One made with it is not offered to the game without
it: an object made ahead sits asleep in a slot with its list entry passed, both in the
extension's RAM; without the hack it would act a screen early and the list would make its entry
again at its trigger.

## Appendices

### A. `src/wide.s`

```asm
; TMNT II: The Arcade Game (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tmnt2.rs): every stage read
; from the game's own screen layouts.
;
; The game runs whole in its NMI ($FE0C) and the IRQs of its raster split; between them the main
; loop ($FDE7) stirs the random number $22, which the enemies read. Every cycle the NMI takes is a
; cycle less of that loop, and an interrupt lands on another cycle when the instructions it
; interrupts differ: code run each frame changes the random numbers. So the widescreen keeps its
; code each frame without a margin to the least: the frame's settings at the sprite build's first
; call ($CE07), and per object two hooks that jump through their vector to the game's draw
; ($CED6) and script call ($F10A, its vector tested first); with a margin, the copy of the draw, the bands, the list's
; spawns and the objects made ahead. Each aid's code runs only while its option is on.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
.ifndef READ_JOY
READ_JOY        = $FED9         ; the NMI's pad reading
.endif
.ifndef NMI_TASK
NMI_TASK        = $D3FD         ; the NMI's call after it
.endif
HEALTH_P1       = $0568         ; the players' health (objects 0 and 2), at most 60
HEALTH_P2       = $056A
TWO_PLAYERS     = $47
FULL_HEALTH     = $3C
PPU_CTRL        = $2000
GAME_STATE      = $3C           ; 3 in play, 4 a stage's end, 5 the next stage
GAME_STEP       = $4B           ; the state's step (4: 2 once the players stand still)
PAUSED          = $3D
PAD_EDGE        = $38           ; player 1's buttons pressed this frame
CAMERA_FRACTION = $AE           ; the camera: fraction, pixels, screen
CAMERA_X        = $B1
CAMERA_X_HIGH   = $B4
QUEUE_END       = $1E           ; the PPU queue's end

.segment "CODE"
.org $2000

; The reset ($FDA6, in place of LDA #$28 / STA $2000, before the wait for the PPU): the margin
; asked for, the most the decoder fills (the extension gives the host's when it is less). The
; wait polls $2002 every 7 cycles (BIT 4, BPL 3) until the vertical blank; this path takes 28
; cycles more than the game's two instructions (JSR 6, the stores 12, NOPs 6, RTS 6, the two
; NOPs back at $FDA9 4, less the game's 6), four polls exactly: the wait ends on the same cycle,
; and the game runs as without the hack from there.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$28
    STA      PPU_CTRL
    NOP
    NOP
    NOP
    RTS

; No slowdown (the component no_slowdown): the NMI's copy of the camera for the raster split
; ($FE47, in place of LDX #$00 and its loop of two rounds to $FE5C; $FE4A then jumps to $FE5D):
; nearly a frame more of CPU time (overclock 255), then the copy.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDX      #$00
@copy:
    LDA      CAMERA_FRACTION,X
    STA      $0656,X
    LDA      CAMERA_X,X
    STA      $0659,X
    LDA      CAMERA_X_HIGH,X
    STA      $065C,X
    INX
    CPX      #$02
    BNE      @copy
    RTS

; The level select (the component level_select): the NMI's pad reading ($FE69, in place of
; JSR $FED9): paused in play, Select ends the stage the way the game does once its last enemy is
; beaten (state 4, step 2: the stage's end, then the next stage).
wide_level:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      GAME_STATE
    CMP      #$03
    BNE      @done
    LDA      PAUSED
    BEQ      @done
    LDA      PAD_EDGE
    AND      #$20                   ; Select
    BEQ      @done
    LDA      #$00
    STA      PAUSED
    STA      PAD_EDGE
    LDA      #$04
    STA      GAME_STATE
    LDA      #$02
    STA      GAME_STEP
@done:
    JMP      READ_JOY

; Smooth scrolling (the component smooth_scroll): the NMI's end ($FE75, in place of LDX $1E /
; LDA #$00), the frame's work done: the camera the next frame's playfield is scrolled to (the
; NMI copies it for the raster split at its start).
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      REPORT
    LDX      QUEUE_END
    LDA      #$00
    RTS

; Invincible (the component invincible): the NMI's call after the pad reading ($FE6C, in place of
; JSR $D3FD): the players' health back to full before the frame's logic, so no hit (nor a grab,
; 3 points every 32 frames) brings it to 0.
wide_invincible:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #FULL_HEALTH
    STA      HEALTH_P1
    LDA      TWO_PLAYERS
    BEQ      @one
    LDA      #FULL_HEALTH
    STA      HEALTH_P2
@one:
    JMP      NMI_TASK

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies), edge spawns (margin_edge_spawns), the reserve
; (margin_reserve): hooks of the core, their bits read by the code.
;
; The game keeps an object's x on 8 bits, relative to the screen ($047E), and flags an object off
; the screen in $0556 bits 0-1: 1 past the right edge (x = 256 + $047E), 2 past the left one
; (x = $047E - 256). That flag is the x's ninth bit. The enemies come in from the edges: the
; stage's list ($A9AA, bank 9) and its generators (kind $23, bank 10 $8157) make them 16 to 40
; pixels past an edge, flagged, walking in; their script ($891D, bank 10) moves them by their
; speed until the x wraps onto the screen ($F87C's carry), then clears the flag. Objects that fly
; ($F3F1) set and clear the flag as they cross an edge and are removed 48 pixels past it
; ($F3CB). The sprite build ($CFED) hides the sprites of a flagged object and those that wrap
; round an edge; the hit test ($E811) skips a flagged object: off the screen nothing is hit nor
; hits.
;
; The hack draws those sprites in the margins (their high bytes in WIDE_SPRHI), moves the removal
; band out by the objects' margin OM, and makes the list's enemies (margin_enemies) and the
; generators' (margin_edge_spawns) OM further out: they walk in from the wide view's edge, drawn
; in the margin, and come onto the screen as the game's. The flag stays the game's: in a margin
; an object acts, collides and is removed as the original's off the screen. With OM 0 (the
; option off, no margin) every test is the game's.

WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
SPRITE_PAGE     = $02           ; the game's sprite page (OAM DMA from $0200, $FE1F)
OM_MAX          = 200           ; the band 48 + OM within the x's 8 bits ($F8), a spawn's 40 + OM
.ifndef HACK_LINES
HACK_LINES      = 16            ; the scanlines of CPU time the hack's work takes, measured
.endif
.ifndef RES_KEEP
RES_KEEP        = 1             ; enemy slot pairs a margin's spawn leaves free (a test build sets
.endif                          ; 5: every spawn from the game's own edge)

WV_OM           = EXT + $200    ; the objects' margin of this frame
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_T            = EXT + $203

OBJ_KIND        = $0424         ; 0: free; $01 an enemy's second slot; below $30: the foot soldiers
OBJ_X           = $047E
OBJ_SIDE        = $0556         ; bits 0-1: 1 past the right edge, 2 past the left one
SPR_X           = $0203         ; a sprite's x in the page ($0200 + 4n + 3)
.ifndef OBJ_DRAW
OBJ_DRAW        = $CED6         ; the sprite build's draw of one object
.endif
.ifndef MAP_PAIR
MAP_PAIR        = $DB11         ; maps the bank pair A at $8000/$A000
.endif
WV_DRAWVEC      = EXT + $204    ; the object draw of this frame: $CED6 or wide_draw_copy
WV_PTR          = EXT + $206    ; scratch: the stage's number of screens
STAGE           = $42           ; the stage, 0-11
.ifndef STAGE_SCREENS
.ifndef STAGE_SCREENS
STAGE_SCREENS   = $ECE8         ; per stage: its header (+2: its number of screens), as $DDBF
.endif
.endif
SPR_OBJ_X       = $02           ; the sprite build: the object's x
SPR_SIDE        = $06           ; the sprite build: the object's flag (0, 1, 2)
.ifndef SPR_TAB_20
SPR_TAB_20      = $B4EF         ; bank pair $20: a sprite list table of the draw ($CEA3)
.endif
.ifndef SPR_TAB_PL
SPR_TAB_PL      = $9ACD         ; bank pair $20: the players' sprite list tables ($CF41, and + $100)
.endif
.ifndef OBJ_SORT
OBJ_SORT        = $D053         ; the sprite build's first call (the objects' order)
.endif
.ifndef GEN_SIDE_X
GEN_SIDE_X      = $819F         ; bank 10: the generator's x for its side (X 0: $10, right; 2: $F0)
.endif

; The frame's settings: the sprite build's first call ($CE07, in place of JSR $D053), each frame
; at the NMI's end: OM (0 with margin_enemies off), the high bytes kept per sprite page and this
; page's cleared, the hack's CPU time without no_slowdown.
wide_frame:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      WV_OM
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   STA      WV_OM
    LDA      #<OBJ_DRAW             ; the object draw and the script call: the game's without
    LDY      #>OBJ_DRAW             ; OM
    LDX      WV_OM
    BEQ      :+
    LDA      #<wide_draw_copy
    LDY      #>wide_draw_copy
:   STA      WV_DRAWVEC
    STY      WV_DRAWVEC + 1
    LDA      #<OBJ_RUN
    LDY      #>OBJ_RUN
    LDX      WV_OM
    BEQ      :+
    LDA      #<wide_obj_sleep
    LDY      #>wide_obj_sleep
    LDX      WIDE_OPTIONS           ; the attacks in the margins: the margin enemies' turns
    BMI      :+                     ; translated (bit 7, OPT_ATTACKS_4_3, clear)
    LDA      #<wide_obj_turn
    LDY      #>wide_obj_turn
:   STA      WV_OBJVEC
    STY      WV_OBJVEC + 1
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255): the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the margins' sprites, none without OM (the game's own
    BNE      :++                    ; timing, nothing to pay for)
    LDA      #$00
    LDX      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   JMP      OBJ_SORT

; The draw of one object (the sprite build's call $CE87, in place of JSR $CED6): through the
; vector wide_frame sets, the game's own $CED6 without OM (5 cycles more than the game's call:
; the game's timing nearly kept, see below), the copy below with OM.
;
; Why a copy: the game takes its raster IRQ in the middle of the NMI's work (CLI at $F9F9), and
; where it lands moves its sound and its reads of the pad (a read the DMC's fetch spoils is
; dropped, $FF05): a per-sprite test in the game's loop moved a pad press by a frame at margin
; 0. Without OM the game's loop runs untouched.
; Its vector is always set: the frame's settings ($CE07) run earlier in the same sprite build,
; even on the first frame of a state made without the pack.
wide_draw:
    JMP      (WV_DRAWVEC)

; The game's object draw ($CEA3-$D043), copied, its sprites' place tested by wide_spr ($CFED).
; X is the object, A its frame; the game's $00-$13 as the game uses them.
wide_draw_copy:
    PHA
    JSR      tint_of                ; an asleep object greyed
    JSR      band_margin            ; the margin it is drawn in (0: hidden past the edge)
    STA      WV_DOM
    PLA
    ASL      A                      ; $CED6
    STA      $10
    BCC      :+
    INC      $0D
:   CPX      #$04
    BCS      :+
    JMP      @players
:   LDA      $4C
    BNE      @set20
    LDA      OBJ_KIND,X
    BMI      @set28b
    CMP      #$50
    BCS      @set22
    CMP      #$30
    BCS      @set28b
    LDA      #$28                   ; $CEF2
    JSR      MAP_PAIR
    LDY      $10
    LDA      $0D
    BNE      :+
    LDA      $7FFF,Y
    STA      $08
    LDA      $8000,Y
    JMP      @pointer
:   LDA      $80FF,Y
    STA      $08
    LDA      $8100,Y
    JMP      @pointer
@set28b:
    LDA      #$28                   ; $CF20
    JSR      MAP_PAIR
    LDY      $10
    LDA      $0D
    BNE      :+
    LDA      $9540,Y
    STA      $08
    LDA      $9541,Y
    JMP      @pointer
:   LDA      $9640,Y
    STA      $08
    LDA      $9641,Y
    JMP      @pointer
@set20:
    LDA      #$20                   ; $CEA3
    JSR      MAP_PAIR
    LDY      $10
    LDA      SPR_TAB_20,Y
    STA      $08
    LDA      SPR_TAB_20 + 1,Y
    JMP      @pointer
@set22:
    LDA      #$22                   ; $CEB5
    JSR      MAP_PAIR
    LDY      $10
    LDA      $0D
    BNE      :+
    LDA      $7FFF,Y
    STA      $08
    LDA      $8000,Y
    JMP      @pointer
:   LDA      $80FF,Y
    STA      $08
    LDA      $8100,Y
    JMP      @pointer
@players:
    LDA      #$20                   ; $CF41
    JSR      MAP_PAIR
    LDY      $10
    LDA      $0D
    BNE      :+
    LDA      SPR_TAB_PL,Y
    STA      $08
    LDA      SPR_TAB_PL + 1,Y
    JMP      @pointer
:   LDA      SPR_TAB_PL + $100,Y
    STA      $08
    LDA      SPR_TAB_PL + $101,Y
@pointer:
    STA      $09                    ; $CF5F
    LDY      #$00
    LDA      ($08),Y
    BNE      :+
    RTS
:   STA      $03
    LDX      $04
@sprite:
    INY                             ; $CF6C
    LDA      $07
    BMI      @flipy
    LDA      ($08),Y
    JMP      @y
@flipy:
    LDA      ($08),Y                ; $CF08
    EOR      #$FF
    CLC
    ADC      #$01
    SEC
    SBC      #$10
@y:
    CLC                             ; $CF73
    ADC      $01
    STA      $0200,X
    INY
    LDA      ($08),Y
    STA      $0201,X
    LDA      $4C
    BMI      @attr
    LDA      $12
    BNE      @p2
    LDA      $13
    BEQ      @kind
    LDA      $42
    CMP      #$07
    BEQ      @attr
    BNE      @tile
@kind:
    LDA      $0E
    BEQ      @attr
    LDA      $0B
    CMP      #$0A
    BEQ      @tile
    CMP      #$0B
    BEQ      @tile
    CMP      #$0C
    BNE      @attr
    BEQ      @tile
@p2:
    LDA      $0201,X
    BMI      @attr
@tile:
    LDA      $0201,X                ; $CFAC
    CLC
    ADC      #$40
    STA      $0201,X
@attr:
    INY                             ; $CFB5
    LDA      ($08),Y
    EOR      $07
    STA      $00
    LDA      $0C
    BEQ      @pal
    LDA      $12
    ORA      $13
    BEQ      :+
    LDA      ($08),Y
    AND      #$03
    CMP      #$02
    BEQ      @pal
:   LDA      $00
    AND      #$FC
    ORA      $0C
    STA      $00
@pal:
    LDA      $00                    ; $CFD6
    STA      $0202,X
    INY
    LDA      ($08),Y
    BIT      $07
    BVC      :+
    EOR      #$FF
    SEC
    SBC      #$07
:   CLC
    ADC      $02
    STA      $0203,X
    JSR      wide_spr               ; $CFED: kept (C clear) or hidden (C set)
    BCS      @hidden
    LDA      WV_TINTOBJ             ; the tint flag of its sprites
    BEQ      @next
    STA      WIDE_SPRHI + 1,X
    BNE      @next
@hidden:
    LDA      #$F4                   ; $D032: hidden
    STA      $0200,X
    LDA      #$00
    STA      $0201,X
    STA      $0202,X
    STA      $0203,X
@next:
    INX                             ; $D008
    INX
    INX
    INX
    BEQ      @full
    DEC      $03
    BEQ      :+
    JMP      @sprite
:   STX      $04
    RTS
@full:
    INC      $0F                    ; $D018: the page full
    RTS

; A sprite's place, in the copy: the object's 16-bit x (its flag the high byte) plus the sprite's
; signed offset; on the screen kept, in a margin of OM kept with its high byte, past it hidden
; (carry set). X is the sprite's place in the page.
wide_spr:
    LDA      #$00                   ; the object's high byte: its flag
    STA      WV_HI
    LDA      SPR_SIDE
    BEQ      :++
    AND      #$01
    BEQ      :+
    INC      WV_HI                  ; 1: past the right edge
    BNE      :++
:   DEC      WV_HI                  ; 2: past the left edge
:   LDA      SPR_X,X                ; the offset, signed: the sprite's x less the object's
    SEC
    SBC      SPR_OBJ_X
    BPL      :+
    DEC      WV_HI                  ; negative: one less on the high byte
:   CLC
    ADC      SPR_OBJ_X              ; back to the sprite's x, the carry into the high byte
    BCC      :+
    INC      WV_HI
:   LDA      WV_HI
    BEQ      @keep                  ; on the screen
    CMP      #$01
    BEQ      @mright
    CMP      #$FF
    BNE      @hide
    LDA      SPR_X,X                ; left: x - 256 >= -OM
    CLC
    ADC      WV_DOM
    BCC      @hide
    LDA      #$FF
    BNE      @margin
@mright:
    LDA      SPR_X,X                ; right: x - 256 < OM
    CMP      WV_DOM
    BCS      @hide
    LDA      #$01
@margin:
    STA      WIDE_SPRHI,X
@keep:
    CLC
    RTS
@hide:
    SEC
    RTS

; The removal band of the flying objects ($F3DD, in place of LDA $047E,X / CMP #$30, past the
; right edge; its BCC kept): removed from 48 + OM pixels past the edge on. Carry as the CMP's.
wide_band_right:
    JSR      band_margin
    CLC
    ADC      #$30
    STA      WV_T
    LDA      OBJ_X,X
    CMP      WV_T
    RTS

; The same past the left edge ($F3E6, in place of LDA $047E,X / CMP #$D0; its BCC kept): removed
; below -48 - OM.
wide_band_left:
    JSR      band_margin
    STA      WV_T
    LDA      #$D0
    SEC
    SBC      WV_T
    STA      WV_T
    LDA      OBJ_X,X
    CMP      WV_T
    RTS

; The band's margin for object X: OM, but 0 for the objects that hurt the enemies (slots 4-6,
; the hit test's attackers besides the turtles, $E827) with turtle_attacks_4_3: removed where
; the original removes them.
band_margin:
    CPX      #$04
    BCC      :+
    CPX      #$07
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      WV_OM
    RTS

; The hit test's attackers (slots 4-6, $E82B, in place of LDA $0400,X; its BEQ kept): with
; turtle_attacks_4_3 off they live in the margins, where the game's 8-bit test would take one
; past an edge for one on the other side of the screen: past an edge (flagged) an attacker hits
; nothing, as an enemy there is hit by nothing. Z set to skip it.
wide_attacker:
    LDA      WV_OM
    BEQ      @game
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @game
    LDA      OBJ_SIDE,X
    AND      #$03
    BEQ      @game
    LDA      #$00
    RTS
@game:
    LDA      OBJ_FRAME,X
    RTS

; An object removed as soon as it is past an edge (its script's LDA $0556,X / AND #$03 / BEQ
; / JMP $F4D1: the kicked cones, bank 0 $8A88, and seven more scripts): with turtle_attacks_4_3
; off an attacker (slots 4-6) flies on into the margin (Z set: kept), removed at the moved band
; ($F3CB) and drawn there; otherwise the game's test.
wide_flagged:
    CPX      #$04
    BCC      @game
    CPX      #$07
    BCS      @game
    LDA      WV_OM
    BEQ      @game
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @game
    LDA      #$00
    RTS
@game:
    LDA      OBJ_SIDE,X
    AND      #$03
    RTS

; The push of a spawn made past an edge, in A (0: none). Foot soldiers only (kinds $02-$2F,
; one script, $846B: it walks in until the x wraps); with margin_reserve, only while another
; enemy slot pair stays free (the game's own spawns, its shots and items, keep room). X is the
; object, its kind and flag set.
spawn_push:
    LDA      OBJ_KIND,X
    CMP      #$02
    BCC      @none
    CMP      #$30
    BCS      @none
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @push
    STX      WV_LO
    LDY      #$00                   ; the free pairs (7-8 ... 15-16), the new one taken
    LDX      #$07
:   LDA      OBJ_KIND,X
    ORA      OBJ_KIND + 1,X
    BNE      :+
    INY
:   INX
    INX
    CPX      #$11
    BCC      :--
    LDX      WV_LO
    CPY      #RES_KEEP
    BCC      @none
@push:
    LDA      WV_OM
    RTS
@none:
    LDA      #$00
    RTS

; The spawn's x after its push: A the game's x, the push in WV_T, the object X's flag.
push_x:
    STA      WV_LO
    LDA      OBJ_SIDE,X
    AND      #$03
    CMP      #$01
    BEQ      @right
    CMP      #$02
    BNE      @keep
    LDA      CAMERA_X_HIGH          ; past the left edge: further left, at most to the stage's
    BNE      :+                     ; start (the camera's x on its first screen)
    LDA      CAMERA_X
    CMP      WV_T
    BCS      :+
    STA      WV_T
:   LDA      WV_LO
    SEC
    SBC      WV_T
    RTS
@right:
    STY      WV_HI                  ; past the right edge: further right, at most to the stage's
    LDA      $10                    ; end: on its last screen, by the camera's pixels left in it
    PHA                             ; ($10-$11 lent for the pointer, kept)
    LDA      $11
    PHA
    LDA      STAGE
    ASL      A
    TAY
    LDA      STAGE_SCREENS,Y        ; the stage's header ($DDBF reads it so)
    STA      $10
    LDA      STAGE_SCREENS + 1,Y
    STA      $11
    LDY      #$02                   ; its number of screens
    LDA      ($10),Y
    STA      WV_PTR
    PLA
    STA      $11
    PLA
    STA      $10
    LDY      WV_HI
    LDA      WV_PTR                 ; the screens left past the camera's: (count - 1) - $B4
    SEC
    SBC      #$01
    SEC
    SBC      CAMERA_X_HIGH
    BEQ      @none                  ; on the last screen: nothing past the right edge
    CMP      #$01
    BNE      :+                     ; two or more: room for any push
    LDA      CAMERA_X               ; one: 256 - $B1 pixels (all of it at $B1 = 0)
    BEQ      :+
    LDA      #$00
    SEC
    SBC      CAMERA_X
    CMP      WV_T
    BCS      :+
    STA      WV_T
:   LDA      WV_LO
    CLC
    ADC      WV_T
    RTS
@none:
    LDA      WV_LO
    RTS
@keep:
    LDA      WV_LO
    RTS

; The stage list's enemy, its x (bank 9 $A9C6, in place of LDA ($00),Y / STA $047E,X): pushed
; out by OM past its edge with margin_enemies; an entry made ahead (wide_ahead) at its place now,
; WV_ED pixels further right, asleep. Y is the list's index (kept).
wide_list_x:
    LDA      #$00                   ; awake unless made ahead
    STA      WV_SLEEP,X
    LDA      WV_EARLY
    BEQ      @list
    LDA      #$00
    STA      WV_EARLY
    STX      WV_MADE
    INC      WV_MADE                ; the slot + 1
    LDA      ($00),Y
    CLC
    ADC      WV_ED
    STA      OBJ_X,X
    RTS
@list:
    STY      WV_HI
    JSR      spawn_push
    STA      WV_T
    LDY      WV_HI
    LDA      ($00),Y
    JSR      push_x
    STA      OBJ_X,X
    RTS

; The generator's enemy, its x (bank 10 $815A, in place of LDA $819F,X / STA $047E,Y): pushed out
; by OM with margin_edge_spawns. X is the side's index, Y the new enemy (both kept).
wide_gen_x:
    LDA      GEN_SIDE_X,X
    STA      WV_HI
    STX      WV_T
    TYA
    TAX
    LDA      #$00
    STA      WV_LO
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    JSR      spawn_push
:   LDY      WV_T                   ; (scratch) the side's index back after the enemy's
    STA      WV_T
    LDA      WV_HI
    JSR      push_x
    STA      OBJ_X,X
    LDA      #$00                   ; a generator's enemy is awake
    STA      WV_SLEEP,X
    TXA
    PHA
    TYA
    TAX
    PLA
    TAY
    RTS

; ---------------------------------------------------------------------------------------------
; Made ahead, asleep (margin_freeze, margin_freeze_tint, margin_freeze_slotless). The stage list
; ($A8CF, bank 9) makes an entry when the camera reaches its trigger (screen, pixel: $A8F8-$A905).
; Its world objects (kinds $80 and up) placed past the right edge (flag 1, x 16 to 64) are then
; made where the original's are unseen, a place the right margin showed already: with OM the
; hack makes such an entry ahead, as soon as its place is within the margin, WV_ED pixels further
; right (the trigger less the camera). With margin_freeze it sleeps: its script not run (after a
; first run, its set-up), moved back by each scroll as the game moves a world object ($F7BC),
; greyed with margin_freeze_tint, woken at its trigger (the place and the time the game makes
; it); the game's own read of that entry then passes it ($A8EE). With margin_freeze_slotless the
; entry is a picture instead, taking no slot: made, run once and kept (frame, palette, place),
; its slot freed; drawn each frame in a lent free slot; dropped at its trigger, where the game
; makes it itself.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
.ifndef LIST_MAKE
LIST_MAKE       = $A90B         ; bank 9: the list's making of the entry at ($00), Y on its b1
.endif
.ifndef LIST_STAGES
LIST_STAGES     = $A9D4         ; bank 9: per stage, its table of entries
.endif
LIST_INDEX      = $7E           ; the list's next entry
LIST_FLAG       = $0712         ; set by each entry the list makes ($A9BA, $A9C3)
LIST_FLAG2      = $DE
.ifndef OBJ_RUN
OBJ_RUN         = $F10A         ; the object loop's call of the object's script
.endif
OBJ_ATTR        = $0436
OBJ_FRAME       = $0400
OBJ_YDRAW       = $046C
OBJ_Y           = $04A2
OBJ_YOFF        = $04C6
OBJ_XFRAC       = $0490
.ifndef OBJ_FREE
OBJ_FREE        = $F4D1         ; the game's removal of object X
.endif
SCROLL_FRAC     = $B7           ; the scroll's step this frame, fraction and pixels
SCROLL_PX       = $BA
SPR_END         = $04           ; the sprite build: the next sprite's place
SPR_FULL        = $0F           ; the sprite build: the page full

WV_OBJVEC       = EXT + $207    ; the object loop's script call: $F10A or wide_obj_sleep
WV_EARLY        = EXT + $209    ; the list's entry being made ahead
WV_ED           = EXT + $20A    ; its distance ahead (the trigger less the camera)
WV_MADE         = EXT + $20B    ; its slot + 1 once made
WV_LSTAGE       = EXT + $20C    ; the stage of the marks
WV_I            = EXT + $20D    ; the entry tried
WV_S7E          = EXT + $20E    ; the game's bytes kept around a making ahead
WV_S712         = EXT + $20F
WV_SDE          = EXT + $210
WV_TINTOBJ      = EXT + $211    ; the object drawn is greyed
WV_N            = EXT + $212
WV_DLO          = EXT + $213    ; scratch: a distance
WV_DHI          = EXT + $214
WV_SLOT         = EXT + $215
WV_RIX          = EXT + $216
WV_SK           = EXT + $217
WV_L7E          = EXT + $218    ; the list's next entry, last frame
WV_DOM          = EXT + $219    ; the margin the object drawn is drawn in
OPT_ATTACKS_4_3 = $80           ; bit 7: turtle_attacks_4_3
WV_MARKS        = EXT + $220    ; 16 bytes: the entries made ahead (bit per entry)
WV_SLEEP        = EXT + $230    ; per slot: asleep (its entry + 1), 0 awake
WV_SLEEPK       = EXT + $250    ; per slot: the asleep object's kind
WV_WAKELO       = EXT + $270    ; per slot: its trigger (pixel, screen)
WV_WAKEHI       = EXT + $290
WV_INIT         = EXT + $2B0    ; per slot: its set-up run
REC_SIZE        = 4
WV_RID          = EXT + $2D0    ; the pictures: entry + 1 (0: free)
WV_RXLO         = EXT + $2D4    ; x in the stage
WV_RXHI         = EXT + $2D8
WV_RYD          = EXT + $2DC    ; y drawn, y, its offset
WV_RY           = EXT + $2E0
WV_RYO          = EXT + $2E4
WV_RFRAME       = EXT + $2E8
WV_RATTR        = EXT + $2EC
WV_RKIND        = EXT + $2F0
WV_RTLO         = EXT + $2F4    ; its trigger
WV_RTHI         = EXT + $2F8

; The play state's call of the list (bank 8-9 mapped, $D2F5, in place of JSR $A8CF): the game's,
; then its entries made ahead. A new stage (or the list gone back) clears the marks.
wide_list:
    LDA      STAGE
    CMP      WV_LSTAGE
    BNE      :+
    LDA      LIST_INDEX             ; the list started again (a stage begun again)
    CMP      WV_L7E
    BCS      :++
:   LDA      STAGE
    STA      WV_LSTAGE
    JSR      clear_marks
:   JSR      LIST_READ
    LDA      LIST_INDEX
    STA      WV_L7E
    LDA      WV_OM
    BEQ      @done
    LDA      STAGE
    CMP      #$07                   ; stage 7 reads its list its own way ($A89D)
    BEQ      @done
    JSR      list_ahead
@done:
    RTS

.ifndef LIST_READ
LIST_READ       = $A8CF
.endif

clear_marks:
    LDA      #$00
    LDX      #$0F
:   STA      WV_MARKS,X
    DEX
    BPL      :-
    LDX      #REC_SIZE - 1
:   STA      WV_RID,X
    DEX
    BPL      :-
    RTS

; The mark of entry A: X its byte, A its bit.
mark_of:
    PHA
    LSR      A
    LSR      A
    LSR      A
    TAX
    PLA
    AND      #$07
    TAY
    LDA      #$01
:   DEY
    BMI      :+
    ASL      A
    BNE      :-
:   RTS

; The game's read of its next entry (bank 9 $A8EE, in place of LDY #$00 / LDA ($00),Y; its BMI
; kept on the flags): an entry made ahead is passed (the list goes on to the next, as once made).
wide_list_read:
    LDA      LIST_INDEX
    JSR      mark_of
    AND      WV_MARKS,X
    BEQ      @read
    EOR      WV_MARKS,X             ; its mark cleared
    STA      WV_MARKS,X
    INC      LIST_INDEX
    PLA                             ; out of the list's read ($A8CF), as its RTS at $A932 does
    PLA
    RTS
@read:
    LDY      #$00
    LDA      ($00),Y
    RTS

; The entries ahead of the game's: from its next one, up to 8, those past the right edge whose
; place is within the margin made now.
list_ahead:
    LDA      $00
    PHA
    LDA      $01
    PHA
    LDA      LIST_INDEX
    STA      WV_I
    LDA      #$08
    STA      WV_N
@entry:
    JSR      entry_ptr              ; ($00): the entry WV_I
    LDY      #$00
    LDA      ($00),Y
    BMI      @end                   ; the list's end
    AND      #$60                   ; counted entries (b0 bits 5-6) as the game makes them
    BNE      @next
    LDA      WV_I
    JSR      mark_of
    AND      WV_MARKS,X
    BNE      @next                  ; made ahead already
    JSR      is_picture
    BEQ      @next                  ; a picture already
    LDY      #$02                   ; b2: no generator, no counters
    LDA      ($00),Y
    AND      #$F0
    BNE      @next
    INY                             ; b3: past the right edge, no flags
    LDA      ($00),Y
    AND      #$0F
    CMP      #$01
    BNE      @next
    INY                             ; a world object (kind $80 and up)
    LDA      ($00),Y
    BPL      @next
    LDY      #$01                   ; the distance: the trigger less the camera
    LDA      ($00),Y
    SEC
    SBC      CAMERA_X
    STA      WV_DLO
    DEY
    LDA      ($00),Y
    AND      #$1F
    SBC      CAMERA_X_HIGH
    BMI      @next                  ; passed: the game's
    BNE      @next                  ; a screen or more ahead
    LDA      WV_DLO
    BEQ      @next                  ; now: the game's
    LDY      #$05                   ; its place, x + the distance, within the margin
    CLC
    ADC      ($00),Y
    BCS      @next
    CMP      WV_OM
    BCS      @next
    JSR      make_ahead
@next:
    INC      WV_I
    DEC      WV_N
    BNE      @entry
@end:
    PLA
    STA      $01
    PLA
    STA      $00
    RTS

; ($00): the list's entry WV_I of this stage (bank 9, as $A8D7-$A8EC).
entry_ptr:
    LDA      STAGE
    ASL      A
    TAY
    LDA      LIST_STAGES,Y
    STA      WV_DHI
    LDA      LIST_STAGES + 1,Y
    STA      $01
    LDA      WV_DHI
    STA      $00
    LDA      WV_I
    ASL      A
    TAY
    LDA      ($00),Y
    PHA
    INY
    LDA      ($00),Y
    STA      $01
    PLA
    STA      $00
    RTS

; Makes entry WV_I ahead (distance WV_DLO): in a slot, asleep with margin_freeze; or, with
; margin_freeze_slotless, as a picture. The game's list bytes kept.
make_ahead:
    LDA      WIDE_OPTIONS_HI        ; the reserve: a free pair left after it
    AND      #OPT_RESERVE
    BEQ      :+
    JSR      free_pairs
    CPY      #RES_KEEP + 1
    BCS      :+
    RTS
:   LDA      LIST_INDEX
    STA      WV_S7E
    LDA      LIST_FLAG
    STA      WV_S712
    LDA      LIST_FLAG2
    STA      WV_SDE
    LDA      WV_DLO
    STA      WV_ED
    LDA      #$01
    STA      WV_EARLY
    LDA      #$00
    STA      WV_MADE
    LDY      #$00
    LDA      ($00),Y
    STA      $12
    INY
    JSR      LIST_MAKE
    LDA      #$00
    STA      WV_EARLY
    LDA      WV_S7E
    STA      LIST_INDEX
    LDA      WV_S712
    STA      LIST_FLAG
    LDA      WV_SDE
    STA      LIST_FLAG2
    LDX      WV_MADE
    BEQ      @no                    ; no slot: tried again next frame
    DEX
    LDA      WV_I                   ; asleep until its trigger
    CLC
    ADC      #$01
    STA      WV_SLEEP,X
    LDA      OBJ_KIND,X
    STA      WV_SLEEPK,X
    LDA      #$00
    STA      WV_INIT,X
    LDY      #$01
    LDA      ($00),Y
    STA      WV_WAKELO,X
    DEY
    LDA      ($00),Y
    AND      #$1F
    STA      WV_WAKEHI,X
    LDA      WIDE_OPTIONS_HI        ; a picture (with the sleep on)
    AND      #OPT_SLOTLESS
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    JMP      to_picture
:   LDA      WV_I                   ; the game's read passes it
    JSR      mark_of
    ORA      WV_MARKS,X
    STA      WV_MARKS,X
@no:
    RTS

; The free enemy slot pairs (7-8 ... 15-16), in Y.
free_pairs:
    LDY      #$00
    LDX      #$07
:   LDA      OBJ_KIND,X
    ORA      OBJ_KIND + 1,X
    BNE      :+
    INY
:   INX
    INX
    CPX      #$11
    BCC      :--
    RTS

; Is entry WV_I a picture? Z set when it is.
is_picture:
    LDX      #REC_SIZE - 1
    LDA      WV_I
    CLC
    ADC      #$01
    STA      WV_SK
:   LDA      WV_RID,X
    CMP      WV_SK
    BEQ      :+
    DEX
    BPL      :-
    LDA      #$01
:   RTS

; The object just made ahead in slot X becomes a picture: its script run once (its set-up, its
; bank pair $20 as $F0FA maps it for kinds $80 and up), then its frame, palette and place kept,
; its slot freed as the game frees one ($F4D1). No free picture, or no frame yet after the set-up
; (the turrets of stage 9, list kind $94): it stays a sleeper in its slot.
to_picture:
    LDY      #REC_SIZE - 1
:   LDA      WV_RID,Y
    BEQ      :+
    DEY
    BPL      :-
    JMP      @mark                  ; no free picture: a sleeper, its set-up still to run
:   STY      WV_RIX
    STX      WV_SLOT
    LDA      #$20
    JSR      MAP_PAIR
    LDX      WV_SLOT
    JSR      OBJ_RUN
    LDA      #$28                   ; the list's banks back
    JSR      MAP_PAIR
    LDX      WV_SLOT
    LDY      WV_RIX
    LDA      OBJ_FRAME,X
    BEQ      @sleeper               ; nothing to draw yet: it stays a sleeper
    STA      WV_RFRAME,Y
    LDA      OBJ_ATTR,X
    STA      WV_RATTR,Y
    LDA      OBJ_KIND,X
    STA      WV_RKIND,Y
    LDA      OBJ_YDRAW,X
    STA      WV_RYD,Y
    LDA      OBJ_Y,X
    STA      WV_RY,Y
    LDA      OBJ_YOFF,X
    STA      WV_RYO,Y
    LDA      OBJ_X,X                ; in the stage: 256 + x + the camera
    CLC
    ADC      CAMERA_X
    STA      WV_RXLO,Y
    LDA      CAMERA_X_HIGH
    ADC      #$01
    STA      WV_RXHI,Y
    LDA      WV_WAKELO,X
    STA      WV_RTLO,Y
    LDA      WV_WAKEHI,X
    STA      WV_RTHI,Y
    LDA      WV_I
    CLC
    ADC      #$01
    STA      WV_RID,Y
@gone:
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      OBJ_FREE
@sleeper:
    LDA      #$01                   ; its set-up run: asleep in its slot from here
    STA      WV_INIT,X
    LDA      OBJ_KIND,X             ; its kind after the set-up
    STA      WV_SLEEPK,X
@mark:
    LDA      WV_I                   ; the game's read passes it
    JSR      mark_of
    ORA      WV_MARKS,X
    STA      WV_MARKS,X
    RTS

; The object loop's script call ($F0F1, in place of JSR $F10A, through WV_OBJVEC: the game's
; $F10A without OM): an asleep object's script is not run; the scroll moves it back as the game
; moves a world object ($F7BC: x less the step, the flag counted down past the edge); it wakes
; at its trigger, when it reaches the screen, or with margin_freeze off.
wide_obj:
    LDA      WV_OBJVEC + 1          ; not set yet (a state made without the pack, the pack turned
    BEQ      :+                     ; on in play): the game's call
    JMP      (WV_OBJVEC)
:   JMP      OBJ_RUN

wide_obj_sleep:
    LDA      WV_SLEEP,X
    BEQ      @run
    LDA      OBJ_KIND,X
    CMP      WV_SLEEPK,X
    BNE      @wake                  ; the slot holds something else
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @wake
    LDA      WV_INIT,X
    BEQ      @first
    LDA      CAMERA_X               ; its trigger reached: the game's time
    CMP      WV_WAKELO,X
    LDA      CAMERA_X_HIGH
    SBC      WV_WAKEHI,X
    BCS      @wake
    LDA      OBJ_SIDE,X
    AND      #$03
    BEQ      @wake                  ; on the screen
    SEC                             ; moved back by the scroll
    LDA      OBJ_XFRAC,X
    SBC      SCROLL_FRAC
    STA      OBJ_XFRAC,X
    LDA      OBJ_X,X
    SBC      SCROLL_PX
    STA      OBJ_X,X
    BCS      :+
    DEC      OBJ_SIDE,X
:   RTS
@first:
    INC      WV_INIT,X              ; its set-up run, then asleep
    JSR      OBJ_RUN
    LDA      OBJ_KIND,X             ; its kind after the set-up (a turret of stage 9 made as $94
    STA      WV_SLEEPK,X            ; sets $92)
    RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JMP      OBJ_RUN

; ---------------------------------------------------------------------------------------------
; The margin enemies' turns, with turtle_attacks_4_3 off (the object loop's script call through
; WV_OBJVEC, OM set). A foot soldier (kinds $02-$2F but the generator $23, slots 7-16) flagged
; and within the margins, or on the screen within 16 pixels of an edge, plays its turn translated: it and the turtles and attackers it compares
; with are put on the screen the same distance apart (at most 120 pixels, the game's 8-bit
; differences being signed), the game's own turn runs on those screen x's (its moves $F793, its
; direct writes, its clamp at 0, its hit test $E811 with the attackers $E827 and the turtles'
; blows), then every x is put back on its 16-bit place and the flag $0556 set from it: hurt,
; thrown or dying in a margin it moves there as on the screen, and is hit again there. Anything
; its turn makes (a shot, an item) is moved by the same offset. Elsewhere the game's call.
WT_X            = EXT + $600    ; the enemy
WT_EH           = EXT + $601    ; its 16-bit x's high byte (1 right, $FF left)
WT_DL           = EXT + $602    ; its distance from turtle 1, then clamped
WT_DH           = EXT + $603
WT_T0           = EXT + $604
WT_E            = EXT + $605    ; its screen x for the turn
WT_OFFL         = EXT + $606    ; its 16-bit x less WT_E
WT_OFFH         = EXT + $607
WT_HI           = EXT + $608    ; scratch: a high byte
WT_SAVEX        = EXT + $610    ; per slot: x and flag before the turn
WT_SAVES        = EXT + $630
WT_KIND         = EXT + $650    ; per slot: its kind before the turn
WT_MOV          = EXT + $670    ; per slot: moved onto the turn's screen

wide_obj_turn:
    LDA      OBJ_KIND,X
    CMP      #$02
    BCC      @base
    CMP      #$30
    BCS      @base
    CMP      #$23                   ; a generator: the game's
    BEQ      @base
    CPX      #$07
    BCC      @base
    CPX      #$11
    BCS      @base
    LDA      OBJ_SIDE,X
    AND      #$03
    BNE      @flagged
    LDA      OBJ_X,X                ; on the screen within 16 pixels of an edge: translated too
    CMP      #$10                   ; (the game's 8-bit moves, and its alignment on the grid,
    BCC      @edge                  ; $92D6, would wrap it to the other edge)
    CMP      #$F0
    BCC      @base
@edge:
    LDA      #$00
    BEQ      @in
@flagged:
    CMP      #$01
    BNE      @left
    LDA      OBJ_X,X                ; 256 + x, within the right margin
    CMP      WV_OM
    BCS      @base
    LDA      #$01
    BNE      @in
@left:
    CMP      #$02
    BNE      @base
    LDA      OBJ_X,X                ; x - 256, within the left margin
    CLC
    ADC      WV_OM
    BCC      @base
    LDA      #$FF
@in:
    STA      WT_EH
    JMP      translated_turn
@base:
    JMP      wide_obj_sleep

translated_turn:
    STX      WT_X
    SEC                             ; d = its x less turtle 1's (on the screen)
    LDA      OBJ_X,X
    SBC      OBJ_X
    STA      WT_DL
    LDA      WT_EH
    SBC      #$00
    STA      WT_DH
    BMI      @neg
    BNE      @right_far
    LDA      WT_DL
    CMP      #121
    BCC      @placed
@right_far:
    LDA      #120
    STA      WT_DL
    LDA      #$00
    STA      WT_DH
    BEQ      @placed
@neg:
    CMP      #$FF
    BNE      @left_far
    LDA      WT_DL
    CMP      #$88
    BCS      @placed
@left_far:
    LDA      #$88
    STA      WT_DL
    LDA      #$FF
    STA      WT_DH
@placed:
    LDA      WT_DH                  ; turtle 1 at 128 - d / 2, the enemy d further
    CMP      #$80
    LDA      WT_DL
    ROR      A
    STA      WT_T0
    SEC
    LDA      #$80
    SBC      WT_T0
    CLC
    ADC      WT_DL
    STA      WT_E
    SEC                             ; the offset: its 16-bit x less WT_E
    LDA      OBJ_X,X
    SBC      WT_E
    STA      WT_OFFL
    LDA      WT_EH
    SBC      #$00
    STA      WT_OFFH
    LDA      WT_OFFL                ; a whole number of 16-pixel blocks: the soldiers align
    AND      #$0F                   ; their x on the stage's grid ($92D6: x + the camera, 4
    CLC                             ; bits), which the offset keeps
    ADC      WT_E
    STA      WT_E
    LDA      WT_OFFL
    AND      #$F0
    STA      WT_OFFL
    LDY      #$11                   ; the slots' kinds before the turn
:   LDA      OBJ_KIND,Y
    STA      WT_KIND,Y
    DEY
    BPL      :-
    LDY      #$00                   ; the turtles and the attackers onto the turn's screen
    JSR      to_turn
    LDY      #$02
    JSR      to_turn
    LDY      #$04
    JSR      to_turn
    LDY      #$05
    JSR      to_turn
    LDY      #$06
    JSR      to_turn
    LDX      WT_X                   ; the enemy at WT_E, on the screen
    LDA      WT_E
    STA      OBJ_X,X
    LDA      OBJ_SIDE,X
    AND      #$FC
    STA      OBJ_SIDE,X
    JSR      wide_obj_sleep         ; the game's turn
    LDY      #$00                   ; back: the turtles and attackers
    JSR      from_turn
    LDY      #$02
    JSR      from_turn
    LDY      #$04
    JSR      from_turn
    LDY      #$05
    JSR      from_turn
    LDY      #$06
    JSR      from_turn
    LDY      #$07                   ; the enemy, and what its turn made
@slot:
    LDA      OBJ_KIND,Y
    BEQ      @next
    CPY      WT_X
    BEQ      @back
    LDA      WT_KIND,Y
    BNE      @next
@back:
    JSR      back_slot
@next:
    INY
    CPY      #$12
    BCC      @slot
    LDX      WT_X
    RTS

; The high byte of slot Y's 16-bit x, from its flag, in WT_HI.
hi_of:
    LDA      OBJ_SIDE,Y
    AND      #$03
    BEQ      @set
    CMP      #$01
    BEQ      @set
    LDA      #$FF
@set:
    STA      WT_HI
    RTS

; Slot Y onto the turn's screen (its 16-bit x less the offset), kept and marked when it lands
; there; else left out of reach: a turtle at the screen's far end, an attacker flagged (the hit
; test skips it, wide_attacker).
to_turn:
    LDA      #$00
    STA      WT_MOV,Y
    LDA      OBJ_KIND,Y
    BEQ      @rts
    LDA      OBJ_X,Y
    STA      WT_SAVEX,Y
    LDA      OBJ_SIDE,Y
    STA      WT_SAVES,Y
    JSR      hi_of
    SEC
    LDA      OBJ_X,Y
    SBC      WT_OFFL
    STA      WT_T0
    LDA      WT_HI
    SBC      WT_OFFH
    BNE      @out
    LDA      WT_T0
    STA      OBJ_X,Y
    LDA      OBJ_SIDE,Y
    AND      #$FC
    STA      OBJ_SIDE,Y
    LDA      #$01
    STA      WT_MOV,Y
@rts:
    RTS
@out:
    CPY      #$04
    BCC      @turtle
    LDA      OBJ_SIDE,Y
    ORA      #$01
    STA      OBJ_SIDE,Y
    RTS
@turtle:
    ASL      A                      ; C: its place left of the turn's screen
    LDA      #$00
    BCS      :+
    LDA      #$FF
:   STA      OBJ_X,Y
    RTS

; Slot Y back from the turn: moved by the offset, or as it was.
from_turn:
    LDA      WT_MOV,Y
    BNE      back_slot
    LDA      WT_KIND,Y
    BEQ      @rts
    LDA      WT_SAVEX,Y
    STA      OBJ_X,Y
    LDA      WT_SAVES,Y
    STA      OBJ_SIDE,Y
@rts:
    RTS

; Slot Y's x put back on its 16-bit place (its turn's x plus the offset), the flag from it.
back_slot:
    JSR      hi_of
    CLC
    LDA      OBJ_X,Y
    ADC      WT_OFFL
    STA      OBJ_X,Y
    LDA      WT_HI
    ADC      WT_OFFH
    BEQ      @screen
    BPL      @right
    LDA      #$02
    BNE      @flag
@right:
    LDA      #$01
    BNE      @flag
@screen:
    LDA      #$00
@flag:
    STA      WT_HI
    LDA      OBJ_SIDE,Y
    AND      #$FC
    ORA      WT_HI
    STA      OBJ_SIDE,Y
    RTS

; Is the object X asleep (greyed with margin_freeze_tint)? Into WV_TINTOBJ.
tint_of:
    LDA      #$00
    STA      WV_TINTOBJ
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      WV_SLEEP,X
    BEQ      :+
    LDA      OBJ_KIND,X
    CMP      WV_SLEEPK,X
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$01
    STA      WV_TINTOBJ
:   RTS

; The sprite build's end ($CE95, in place of LDX $04 / LDA #$F4): the pictures drawn, each in a
; free slot lent for the draw alone, through the game's draw ($CED6's copy); a picture whose
; trigger is reached is dropped (the game makes the entry there). Then the game's two loads.
wide_pictures:
    LDA      WV_OM
    BEQ      @done
    LDX      #REC_SIZE - 1
@rec:
    STX      WV_RIX
    LDA      WV_RID,X
    BEQ      @next
    LDA      CAMERA_X               ; the trigger reached: dropped
    CMP      WV_RTLO,X
    LDA      CAMERA_X_HIGH
    SBC      WV_RTHI,X
    BCC      :+
    LDA      #$00
    STA      WV_RID,X
    BEQ      @next
:   LDA      SPR_FULL
    BNE      @next
    JSR      draw_picture
@next:
    LDX      WV_RIX
    DEX
    BPL      @rec
@done:
    LDX      SPR_END
    LDA      #$F4
    RTS

; Draws picture WV_RIX in a free single slot (7-17), set up as $CE31-$CE85 sets up an object.
draw_picture:
    LDY      #$07                   ; (not 4-6: the attackers' slots)
:   LDA      OBJ_KIND,Y
    ORA      OBJ_FRAME,Y
    BEQ      :+
    INY
    CPY      #$12
    BNE      :-
    RTS
:   STY      WV_SLOT
    LDX      WV_RIX
    LDA      WV_RXLO,X              ; its screen x: past the right edge (flag 1), low byte
    SEC
    SBC      CAMERA_X
    STA      WV_DLO
    LDA      WV_RXHI,X
    SBC      CAMERA_X_HIGH
    CMP      #$01
    BEQ      :+
    RTS                             ; on the screen already or past 511: the game's soon
:   LDA      WV_RKIND,X
    STA      OBJ_KIND,Y
    LDA      WV_RFRAME,X
    STA      OBJ_FRAME,Y
    LDA      WV_RATTR,X
    STA      OBJ_ATTR,Y
    LDA      WV_RYD,X
    STA      OBJ_YDRAW,Y
    LDA      WV_RY,X
    STA      OBJ_Y,Y
    LDA      WV_RYO,X
    STA      OBJ_YOFF,Y
    LDA      WV_DLO
    STA      OBJ_X,Y
    LDA      #$01
    STA      OBJ_SIDE,Y
    LDX      WV_SLOT
    STX      $0B                    ; the set-up ($CE32-$CE85)
    LDA      OBJ_ATTR,X
    AND      #$03
    STA      $0C
    LDA      OBJ_ATTR,X
    AND      #$E0
    STA      $07
    LDA      OBJ_KIND,X
    STA      $11
    LDA      #$00
    STA      $0D
    STA      $0E
    STA      $12
    STA      $13
    LDA      #$01
    STA      $06
    LDA      OBJ_YDRAW,X
    STA      $01
    LDA      OBJ_X,X
    STA      $02
    LDA      #$01                   ; greyed with the tint
    STA      WV_SLEEP,X
    LDA      OBJ_KIND,X
    STA      WV_SLEEPK,X
    LDA      OBJ_FRAME,X
    JSR      wide_draw_copy
    LDX      WV_SLOT                ; the slot freed again
    LDA      #$00
    STA      OBJ_KIND,X
    STA      OBJ_FRAME,X
    STA      OBJ_SIDE,X
    STA      OBJ_X,X
    STA      OBJ_ATTR,X
    STA      OBJ_YDRAW,X            ; and its y's, as the game frees a slot ($F4D1)
    STA      OBJ_Y,X
    STA      OBJ_YOFF,X
    STA      WV_SLEEP,X
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the TMNT II: The Arcade Game (USA) widescreen hack pack, and its builds for the
European and Australian ROMs (PAL) and the Japanese original (Teenage Mutant Ninja Turtles, VRC4).

Usage: python -I tools/build.py <the ROM> --pack <out.zxpk> (the build is the ROM's, see BUILDS)

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 30 fixed at $C000, 31 at $E000), 256 KiB of CHR-ROM. A hook's place is
written here as an 8 KiB bank of the file and a CPU address; the pack counts in 16 KiB banks, of
which only the low 14 bits of the address are the offset, so an 8 KiB bank n is 16 KiB bank n / 2
at the half n % 2. Each hook carries the game's bytes it replaces, checked by Zaxnes before it
applies them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 +
ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/tmnt2.rs), from the stages' screen layouts.
"""

NAME = 'TMNT II: The Arcade Game (USA) widescreen'
SOURCE_CRC = 0xA9217EA2         # Teenage Mutant Ninja Turtles II (USA), data without the header
# Europe and Australia (PAL, MMC3, the same code but for text): the switchable banks' code at
# the USA's places, the fixed banks' moved by 4 to 7 bytes (found by role, with a search of each
# place's code, its addresses masked, then compared in full: probes/a12.py).
_PAL_MOVES = {
    0xFDA6: 0xFDAD, 0xFDAB: 0xFDB2, 0xFE47: 0xFE4E, 0xFE5D: 0xFE64, 0xFE69: 0xFE70, 0xFE6C: 0xFE73,
    0xFE6F: 0xFE76, 0xFE75: 0xFE7C, 0xFE79: 0xFE80, 0xFED9: 0xFEE0,
    0xCE07: 0xCE0B, 0xCE71: 0xCE75, 0xCE87: 0xCE8B, 0xCE95: 0xCE99, 0xCE99: 0xCE9D, 0xCEA3: 0xCEA7,
    0xCED6: 0xCEDA, 0xCF73: 0xCF77, 0xD053: 0xD057, 0xD172: 0xD176,
    0xDDBB: 0xDDC2, 0xECE8: 0xECEF,
    0xD2F5: 0xD2FC, 0xD314: 0xD31B, 0xD33B: 0xD342, 0xD3FD: 0xD404, 0xDB11: 0xDB18,
    0xE827: 0xE82E, 0xE82B: 0xE832, 0xE82E: 0xE835, 0xF0F1: 0xF0F8, 0xF10A: 0xF111, 0xF3D2: 0xF3D9,
    0xF3DD: 0xF3E4, 0xF3E6: 0xF3ED, 0xF3EB: 0xF3F2, 0xF4D1: 0xF4D8, 0xF7BC: 0xF7C3,
}
# The game's routines src/wide.s calls, at their build's place.
_PAL_DEFINES = ('READ_JOY=$FEE0', 'NMI_TASK=$D404', 'OBJ_DRAW=$CEDA', 'MAP_PAIR=$DB18',
                'OBJ_SORT=$D057', 'OBJ_RUN=$F111', 'OBJ_FREE=$F4D8', 'STAGE_SCREENS=$ECEF')
# The Japanese original (Teenage Mutant Ninja Turtles, Konami VRC4, mapper 25): the same code
# moved almost everywhere, its bank pair mapping ($DAF8) VRC4's, its NMI in another order (the
# pad read, its call after it, the sprite build last but for two copies), the players' sprite
# tables moved (bank pair $20); each place found by role and compared in full as above.
_JP_MOVES = {
    0xFDA6: 0xFD8B, 0xFDAB: 0xFD90, 0xFE47: 0xFE66, 0xFE5D: 0xFE7C, 0xFE69: 0xFE88, 0xFE6C: 0xFE8B,
    0xFE6F: 0xFE8E, 0xFE75: 0xFE9C, 0xFE79: 0xFEA0, 0xFED9: 0xFF00,
    0xCE07: 0xCDCB, 0xCE71: 0xCE35, 0xCE87: 0xCE4B, 0xCE95: 0xCE59, 0xCE99: 0xCE5D, 0xCEA3: 0xCE67,
    0xCED6: 0xCE9A, 0xCF73: 0xCF37, 0xD053: 0xD017, 0xD172: 0xD136,
    0xDDBB: 0xDDB8, 0xECE8: 0xECEA,
    0xD2F5: 0xD2CC, 0xD314: 0xD2EB, 0xD33B: 0xD312, 0xD3FD: 0xD3E4, 0xDB11: 0xDAF8,
    0xE827: 0xE824, 0xE82B: 0xE828, 0xE82E: 0xE82B, 0xF0F1: 0xF178, 0xF10A: 0xF191, 0xF3D2: 0xF459,
    0xF3DD: 0xF464, 0xF3E6: 0xF46D, 0xF3EB: 0xF472, 0xF4D1: 0xF558, 0xF7BC: 0xF843,
    (0, 0x8857): (0, 0x886B), (0, 0x8A88): (0, 0x8A9C), (0, 0x8AD1): (0, 0x8AE5),
    (0, 0x9300): (0, 0x9357), (9, 0xBBAA): (9, 0xBBA1), (12, 0x8B69): (12, 0x8B6C),
    (12, 0x91E5): (12, 0x920A), (23, 0xBA51): (23, 0xBA42),
}
_JP_DEFINES = ('READ_JOY=$FF00', 'NMI_TASK=$D3E4', 'OBJ_DRAW=$CE9A', 'MAP_PAIR=$DAF8',
               'OBJ_SORT=$D017', 'OBJ_RUN=$F191', 'OBJ_FREE=$F558', 'SPR_TAB_20=$B55A',
               'SPR_TAB_PL=$9B38', 'STAGE_SCREENS=$ECEA')
# The builds: (name, region, places moved from the USA's, src/wide.s defines, mappers).
BUILDS = {
    0xA9217EA2: (NAME, 'ntsc', {}, (), (4,)),
    0xC5657C12: ('TMNT II: The Arcade Game (Europe) widescreen', 'pal', _PAL_MOVES, _PAL_DEFINES, (4,)),
    0x7BCCAFBB: ('TMNT II: The Arcade Game (Australia) widescreen', 'pal', _PAL_MOVES, _PAL_DEFINES,
                 (4,)),
    0x4A601A2C: ('Teenage Mutant Ninja Turtles (Japan) widescreen', 'ntsc', _JP_MOVES, _JP_DEFINES,
                 (25,)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed banks, or (8 KiB bank, CPU address). The reset, before the wait for the PPU: the margin
# asked for once (src/wide.s: no code of the widescreen runs each frame, and the wait ends on the
# game's own cycle).
HOOKS = [
    (0xFDA6, 'a9 28 8d 00 20', lambda s: jsr(s['wide_boot'])),
    # The frame's settings: the sprite build's first call (JSR $D053), at the NMI's end.
    (0xCE07, '20 53 d0', lambda s: jsr(s['wide_frame'])),
    # The sprite build's draw of one object (JSR $CED6): the game's, or its copy that draws in
    # the margins.
    (0xCE87, '20 d6 ce', lambda s: jsr(s['wide_draw'])),
    # The flying objects' removal band, past the right edge and the left one.
    (0xF3DD, 'bd 7e 04 c9 30', lambda s: jsr(s['wide_band_right'])),
    (0xF3E6, 'bd 7e 04 c9 d0', lambda s: jsr(s['wide_band_left'])),
    # The stage list's enemy (bank 9): its x past the edge.
    ((9, 0xA9C6), 'b1 00 9d 7e 04', lambda s: jsr(s['wide_list_x'])),
    # The generator's enemy (bank 10): its x for its side.
    ((10, 0x815A), 'bd 9f 81 99 7e 04', lambda s: jsr(s['wide_gen_x'])),
    # The play state's call of the list (JSR $A8CF): then its entries made ahead.
    (0xD2F5, '20 cf a8', lambda s: jsr(s['wide_list'])),
    # The list's read of its next entry (bank 9): an entry made ahead passed.
    ((9, 0xA8EE), 'a0 00 b1 00', lambda s: jsr(s['wide_list_read'])),
    # The object loop's script call (JSR $F10A): an asleep object's not run.
    (0xF0F1, '20 0a f1', lambda s: jsr(s['wide_obj'])),
    # The hit test's attackers (slots 4-6, LDA $0400,X): past an edge, none with the margins.
    (0xE82B, 'bd 00 04', lambda s: jsr(s['wide_attacker'])),
    # The scripts that remove an object as soon as it is past an edge (LDA $0556,X / AND #$03,
    # then BEQ / JMP $F4D1): an attacker kept with the attacks reaching the margins.
] + [(place, 'bd 56 05 29 03', lambda s: jsr(s['wide_flagged']))
     for place in ((0, 0x8857), (0, 0x8A88), (0, 0x8AD1), (0, 0x9300), (9, 0xBBAA), (12, 0x8B69),
                   (12, 0x91E5), (23, 0xBA51))] + [
    # The sprite build's end (LDX $04 / LDA #$F4): the pictures drawn first.
    (0xCE95, 'a6 04 a9 f4', lambda s: jsr(s['wide_pictures'])),
]
# The game's code the hack relies on: (place, length): the reset's wait for the PPU after the hook,
# the NMI's calls around the aids' hooks and its end, the game states' dispatch and the stage's end
# (state 4, step 2).
CHECKS = [(0xFDAB, 0x14), (0xFE5D, 0x0C), (0xFE6F, 0x06), (0xD3FD, 0x03), (0xFE79, 0x0E), (0xD172, 0x05),
          (0xD314, 0x06), (0xD33B, 0x0B),
          # The sprite build: the object's x and flag at $02 and $06 ($CE71-$CE86), its draw of
          # one object ($CEA3-$D043, copied in src/wide.s); the flying objects' band around its
          # hooks; the generator's side table and its code (bank 10); the list's (bank 9).
          (0xCE71, 0x16), (0xCEA3, 0xD0), (0xCF73, 0xD1), (0xD053, 0x02), (0xF3D2, 0x0B), (0xF3EB, 0x06),
          ((10, 0x819E), 0x04), ((10, 0x8150), 0x0A), ((9, 0xA9A8), 0x1E),
          # The list: its read ($A8CF-$A8ED, its BMI after the hook), its making ($A8F2-$A9A7),
          # its tables; the object loop's script call ($F10A); the scroll's world move ($F7BC).
          ((9, 0xA8CF), 0x1F), ((9, 0xA8F2), 0xB6), ((9, 0xA9D4), 0x18), (0xF10A, 0x1F), (0xF7BC, 0x2A),
          (0xDB11, 0x17), (0xF4D1, 0x14), (0xCE99, 0x0A), (0xE827, 0x04), (0xE82E, 0x0A),
          # The stage's header table (STAGE_SCREENS, push_x's cap) and the game's read of it.
          (0xECE8, 0x18), (0xDDBB, 0x0C)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's copy of the camera for the raster split (LDX #$00 and its loop, 22
    # bytes): the overclock, the copy, then a jump past the loop.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xFE47, 'a2 00 b5 ae 9d 56 06 b5 b1 9d 59 06 b5 b4 9d 5c 06 e8 e0 02 d0 ec',
         lambda s: jsr(s['wide_clock']) + jmp(moved(0xFE5D))),
    ]),
    # Smooth scrolling: the NMI's end (LDX $1E / LDA #$00), the frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xFE75, 'a6 1e a9 00', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the NMI's pad reading (JSR $FED9); paused, Select ends the stage.
    ('level_select', 'Level select (paused, Select: next stage)',
     'S\u00e9lecteur de niveau (en pause, Select : niveau suivant)', [
        (0xFE69, '20 d9 fe', lambda s: jsr(s['wide_level'])),
    ]),
    # Invincible: the NMI's call after the pad reading (JSR $D3FD); the players' health refilled.
    ('invincible', 'Invincible', 'Invincible', [
        (0xFE6C, '20 fd d3', lambda s: jsr(s['wide_invincible'])),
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


def moved(place):
    """A place of the USA's at the build being made."""
    return BUILD[2].get(place, place)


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
    name, region, moves, defines, mappers = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=mappers)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        if place in moves:
            # Moved: the build's own bytes there, the same instruction (its address may differ).
            place = moves[place]
            at = offset_of(place)
            assert data[at] == original[0], f'{place}: not the expected instruction'
            original = data[at:at + len(original)]
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved(place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Savestates: one made without the hack goes on with it (to_on: its hooks fall back to the
    # game's calls until the frame's settings set their vectors). One made with it is not offered
    # to the game without it (to_off False): an object made ahead sits in a slot, asleep, its
    # list entry passed, and both facts live in the extension's RAM (WV_SLEEP, WV_MARKS); without
    # the hack the object would act at once, a screen early, and the list (its cursor $7E still
    # before the entry) would make the entry a second time at its trigger.
    result.states(to_off=False, to_on=True)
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
