# Lot WIDE-PARITY — widescreen games aligned on Kirby's features, and new games

Owner goal (2026-12-20), for the release after 0.7.0: more widescreen games, and the existing
ones brought to Kirby's feature set (enemies in the margins, asleep in the margins and in grey,
the player's attacks reaching the margins or limited to 4:3, no slowdown, aids).

Method (owner): one game at a time, **one ROM only** (the most common USA/World build); the
other builds and regions are adapted at the very end. Each change is explained and validated by
the owner before it is coded, then tested by the owner in the app (`--profile "2D Mode"`).

Where: Zaxnes `feat/wide-parity` in `G:/3DSen/wt-wideparity` (from dev `bb4460f7`); the packs in
`G:/3DSen/zaxnes_zxpksources/<game>wide` (private), copied with `tools/sync_to_zaxnes.py`.

## Super Mario Bros. (World) — first game

Reference disassembly: `zaxnes_zxpksources/smb1wide/disasm` (Xkeeper0/smb1, doppelganger's
smbdis for asm6f, cloned 2026-12-20 with the owner's OK).

How the pack works (before the lot): the game has 5 enemy slots; the pack keeps a **reserve** of
6 entries (a second table) where enemies past the game's 72-pixel limit go on playing without
their collisions (the game's are 8-bit), back into a slot when they come within the game's range;
**previews** draw the enemies of the area's list not yet created, still, in the right margin.

Done:
- [x] Smooth scrolling from game RAM: first judged not needed, then asked for (2026-12-21): aid
      `smooth_scroll` (bit 3), hook on the gameplay loop's `JSR ScrollHandler` (`$B14C`), the
      screen's left edge reported as the camera, Mario's x fraction when the screen moved with him (`SprObject_X_MoveForce`, `$0400`: an even 2.5 px a frame running; owner: "c'est bien").
- [x] Option `margin_enemies` (bit 4, on): an on/off bit; off, every hook runs the game's own
      code, the reserve and the previews emptied. Committed (`20a683c3`, pack `1f47b1a`).
- [x] Option `margin_freeze` (bit 5, off by default as Kirby): off, the list's single enemies
      entering the right margin are **created ahead** in the reserve (the game's own creation and
      `InitEnemyObject` in a free or borrowed slot), where they play; a memo of 10 places notes
      their records, and the game's own creation (`ProcessEnemyData` `$C208`) takes the reserve's
      enemy, or nothing when it died or already took a slot by itself. On: the previews as before.
- [x] Terrain of the margins: the game keeps 32 columns of terrain (some 100 px past the screen's
      right edge, 512 px behind); an enemy created past them met the terrain of 512 px before (a
      Goomba sunk into a 1-2 brick column, owner's movie). The extension got a **terrain port**
      (`$500D`/`$500E` W column, `$500F` R known, `$5010`-`$501C` R 13 metatiles; set up only for
      a decoder with `provides_terrain`, behind a `Box`, not saved), answered by the bus from the
      margin decoder (`margin_terrain`, the area parsed with the game's own parser); the pack's
      hook on `BlockBufferCollision` (`$E41B`) sends an enemy's lookups past the game's columns
      there. Checked in the harness at the movie's place (1-2, margin 128).

Next (owner's order):
- [x] Groups (2-3 Goombas/Koopas, `$37`-`$3E`): created ahead whole (an entry each, where the
      game puts them), the game's creation (`HandleGroupEnemies` `$C71B`) consumed without enemies;
      the reserve raised to 10 entries (moved to `EXT + $500`, the whole second page), a preview
      taking the group of an entry left free that frame. Checked by a probe on 1-1 (no duplicate).
- [x] Scenery in the host's terrain (owner's movie, 3-1: two Paratroopas sunk in "a block"): the
      game stores a metatile under `BlockBuffLowBounds` of its sub-palette as 0 (fences, white
      trees); `margin_terrain` now does the same.
- [x] Bumps in the margins: a pass of the pack (`wide_bump`) every other frame tests in 16 bits the
      pairs the game leaves out (an entry of the reserve, or a game enemy partly off the screen),
      with the game's boxes worked out once a pass; two that touch while closing in turn round
      (`EnemyTurnAround`'s rule). Checked by a probe (two Goombas put face to face left of the
      screen: both turned at the meeting).
- [x] Widescreen fantôme for the World pack (owner's choice A): the code outgrew the 4 KiB of
      widescreen MMC5; the zone now holds 8 KiB of code, the extension at `$5000`-`$5FFF`
      (`zone_data: false`; NROM, CNROM and MMC3 leave it alone). Europe keeps its pack and flag
      until the end-of-game adaptation.
- [x] Shells (`23dd626f`, pack `d781931`). [x] Fireballs (kept and drawn within the wide view, a
      16-bit pass against the enemies the game leaves out, `HandleEnemyFBallCol`; probe: a Goomba
      in the right margin hit at x 332, +100; with the 4:3 option, erased at 248 as the original). Attacks and collisions in the margins: option "Mario's attacks limited to 4:3" (Kirby's,
      off by default); off, fireballs go on into the margins and hit the reserve's enemies, a
      kicked shell hits them, the margins' enemies bump into each other (our own 16-bit tests,
      the game's reactions).
- [ ] Objects the game makes at the screen's edge, not from the area's list (owner's note in the
      movie of 2026-12-20, frame 112 of 1-4: Bowser's flame pops at the 4:3 edge). The game
      places it 32 px past the right edge (`PutAtRightExtent`), invisible on the console; it is
      drawn by its own routine, not through the pack's sprite hook, so it shows only once on the
      original screen. Audit each: Bowser's flame, Bullet Bill and Cheep Cheep frenzies, Lakitu
      coming in, Bowser's hammers...; draw them in the margins and make them at the wide view's
      edge. Done: the water generator's Cheep Cheeps and the Bullet Bill frenzies (3 fish at most
      kept), Bowser's flames (kept by the reserve, drawn by a hook in `ProcBowserFlame`), short
      firebars created ahead (no angle jump). Lakitu coming back (made at the wide edge, kept in
      his game slot within the view). Long firebars made ahead in the game's slots (four free at
      least; probe: a list fed in the extension's RAM, one firebar only, at 356 from the start).
      Left: Bowser's hammers, Lakitu's
      first coming from the area's list (at the game's range). The flying Cheep Cheeps of 2-3/7-3
      stay as they are (owner: they come from below, their place is fine).
- [x] Pause: the sprites' x high bytes kept and written again while paused (owner's movie mv8 of
      2026-12-20: the margins' monsters came back on the screen).
- [x] Glitch at the top (owner's movies mv9, mv10, 2026-12-21: cloud bits above the status bar
      and cut clouds in the margins, "fleeting glitches high up"): the pause fix's loop over the
      64 sprites ran in the NMI before the status bar's split, which then fell on lines 34-41 on
      about 20 % of frames (the plain game: 32-33 always), lines 32-40 drawn with the bar's
      scroll. Now tagged with the game's FrameCounter and written again only while paused, in the
      free time after `Sprite0Clr`: 32-33 again on every frame, the margins' clouds those the
      game draws there later.
- [x] Bowser drawn in two pieces for a few frames as he appears (owner's movie mv11): the game
      makes him with `$DF` in his direction (facing right) until the next sixteenth frame; with
      the margins on he is made facing left (`$02`) at once.
- [x] Asleep enemies in grey (`margin_freeze_tint`, bit 6) for the previews (second page flags).
- [x] Europe and Europe NTSC (2026-12-21): every hook, check and routine of the World's found in
      Europe's code by signature (the bytes around it, ROM operands left out); the constants that
      stayed outside the `.ifdef EUROPE` block (`BOX_DATA`, `INIT_ENEMY` at `$C22C` and not `$C226`,
      `INC_2B`, `PROC_ENEMY_COLLISIONS`, `BLOCK_X_ADDER`, `DO_BULLET_BILLS`) moved into it; both
      entries widescreen fantôme. Probes on the Europe ROM: fireballs hit in the margin, Lakitu at
      the wide edge, the split at 32-33. The World pack rebuilt byte-identical.
- [x] Portable states (`portable_pack_survey_tests`, World and Europe): no load refused, the
      first points identical after the switch, then the divergence the margins' enemies make.
- [ ] Left: Bowser's hammers in the margins, Lakitu's first coming (the area's list), golden-core
      and perf measures.

Open (owner's test 2026-12-21): the status bar's white text slides right and comes back in a loop
in the app, only with the margins' enemies awake (not with `margin_freeze`). Not reproduced in the
core: the owner's seven movies and a 2-1 run (margins 155 and 296, both settings) give no lag frame
and a status bar scroll of 0 on every line of every frame; the app emulates at 60 frames a second,
1.4 ms a frame. Waiting for a movie or state of the exact place. Next idea asked by the owner: more
than the game's 5 enemy slots.

Separate lead (not this lot, owner's test 2026-12-20): with a very wide picture (margin 296) the
app slows (audio slow, the status bar shaking, the fps counter still at 120), without the slang
shaders too. samply on the owner's run: 66 % of the main thread in one `glTexSubImage2D` of
`NesPictureTexture::upload_with_colours`, nearly all of it the NVIDIA driver waiting in the kernel:
the GPU (RTX 3050, 2560x1440 at 120 Hz, visual style 4 with SSR) does not keep up, and the
emulation, on the same thread, waits with it. The core + pack + decoder is ~10 % (1.26 ms a frame on
the owner's movie in the harness, no frame lost). Fix ideas: a ring of 2-3 picture textures (no
implicit sync), emulation off the render thread.

Open checks: pack tests and golden-core after the terrain port; perf on SMB1 and on a game
without a hack.

## Super Mario Bros. 2 (USA) — proposal (2026-12-21)

Reference disassembly: `zaxnes_zxpksources/smb2wide/disasm` (Xkeeper0/smb2, asm6f, owner's request).
First ROM: Super Mario Bros. 2 (USA) (PRG0, data CRC `57AC67AF`, the disassembly's default build);
Rev 1 (`CA594ACE`) and Europe at the end. MMC3, no status bar (the life meter is sprites).

What the engine gives (read in the disassembly):
- **Background:** the whole area decoded in PRG-RAM, `DecodedLevelData` `$6000`, pages of `$F0`
  bytes (15 rows of 16 metatiles, row first), 10 pages (`DecodedLevelPageStart`, page 10 the
  subspace's `SubAreaTileLayout`). A metatile `t` is four CHR tiles at `TileQuads[t >> 6] + 4 (t & $3F)`
  in the fixed bank (`$E000`, top-left, bottom-left, top-right, bottom-right), sub-palette `t >> 6`.
  Horizontal areas put the pages side by side, vertical areas stack them (`IsHorizontalLevel`).
- **Coordinates are 16-bit everywhere**, collisions included (`CheckObjectCollision`, world
  coordinates; vertical areas wrap horizontally). Unlike SMB1, enemies in the margins collide with
  each other, with the player and with what he throws through the game's own code.
- **Spawning:** a 16-pixel column at the screen's left edge + `$118` (moving right) or - `$20`
  (moving left) (`CheckObjectHorizontalSpawnBoundaries`, `SpawnBoundaryOffsets`), into enemy slots
  0-4 (`LDX #$04`); a raw enemy record's bit 7 marks it live. Despawn 48 pixels past the screen's
  edges (`HandleEnemyScreenBounds`), every other frame per slot.
- **Drawing:** `SpriteTempScreenX` = `ObjectXLo - ScreenBoundaryLeftLo` (8-bit), offscreen flags in
  `byte_RAM_EE` (per 8-pixel column) and `byte_RAM_EF`; bosses and a few enemies draw by their own
  routines (eight more `STA SpriteTempScreenX`).

Proposed steps (each explained and validated before coding, as SMB1):
1. **Margin decoder** (Rust, `wide_decode/smb2.rs`, as SMB3's): horizontal areas from the pages,
   backdrop past the area's first and last page; **vertical areas: the margins show the other side
   of the same area** (the game wraps there); subspace and jars, title, character select, bonus
   chance and transitions left to the nametables by the decoder's self-check (rows whose centre
   does not match the tile map). Margins only, no hack pack: playable as is.
2. **Sprites in the margins** (hack pack, widescreen fantôme): the screen x worked out in 16 bits in
   `RenderSprite`, the high bytes at `$5100 + 4n`, the offscreen flags only past the wide view;
   then the own-routine draws (Clawgrip, Wart, Tryclyde, Mouser, Birdo...).
3. **Enemies in the margins:** spawn column and despawn bounds moved to the wide view's edges
   (`margin_enemies`); with 5 slots, measure first how often a wider window runs out of slots, and
   add a reserve as SMB1's only if it does. `margin_freeze` (off) / previews and the grey tint
   (`margin_freeze_tint`) from the raw enemy data; `margin_edge_spawns` for the generators
   (Shy Guy jars, Phanto, Albatoss, Pidgit...).
4. **Kirby's common options:** `no_slowdown`, `invincible`, `level_select`, `smooth_scroll`
   (camera report), attacks limited to 4:3 (thrown vegetables, shells, bombs: the game's 16-bit
   collisions reach the margins by themselves, the option keeps them to 4:3).
5. Rev 1, then Europe, by signature.

### SMB2 (USA) — done (2026-12-21, owner: "Fait tout")

All five steps of the proposal, the PRG0 first, then the Rev 1 (`-D REV1`, places found by the
bytes around them). Hack doc: `docs/hacks/smb2/WIDESCREEN-HACK.md`.
- [x] Margin decoder (`wide_decode/smb2.rs`): the tile map matches the nametables 896/896 on 1-1;
      vertical areas wrap in the margins.
- [x] Sprites in the margins (SetSpriteTiles' x high bytes from the object's 16-bit x, the column
      clipping widened, the objects that place their own sprites).
- [x] Enemies at the wide view's edges (spawn column, area start, despawn bounds), the game's own
      column read too (a slot lent when the five are taken); option `margin_enemies`.
- [x] Reserve (option `margin_reserve`, bit 9 at `$501D` bit 1, on, owner's request): 8 more
      enemies, run one at a time in a free slot 5-8 inside the game's own loop body.
- [x] `margin_freeze` (asleep until the game's column, drawn not run), `margin_freeze_tint` (grey,
      `$5101 + 4n`), `margin_edge_spawns` (Albatoss and Beezo swarms), `smb2_attacks_4_3`.
- [x] Aids: `invincible`, `smooth_scroll` (camera report, steady 2.25 px steps running), plus
      `no_slowdown`.
- [x] Portable states (survey): both builds.
Open: the bosses' own drawing routines in the margins (their rooms are one screen: not seen
yet), Phanto, Wart's vegetable thrower, the title cards' margins (the backdrop colour), a run of
the whole game in the app (owner), golden-core and perf.

## Super Mario Bros. 3 — parity (2026-12-21, owner: "Fait smb3")

The existing pack (5 builds: USA Rev 1, Japan, Japan Rev 1, Europe, Europe NTSC) brought to
Kirby's options. Study: the captainsouthbird/smb3 disassembly (downloaded with the owner's OK, no
licence: read only, kept out of git in `smb3wide/disasm/`). Hack doc:
`docs/hacks/smb3/WIDESCREEN-HACK.md`.
- [x] `margin_enemies` (bit 4, on): created and deleted as far as the margin, or the game's limits.
- [x] `margin_freeze` / `margin_freeze_tint` (bits 5-6, off): an enemy the pass ahead made runs its
      halted action (Player_HaltGame set around it: drawn, standing) until the game's window
      (-32 to 272) or 64 px from Mario; grey through `$5101 + 4n`. 1-1: asleep at rel 304-385,
      woken by 259, 6 tinted sprites each.
- [x] `margin_edge_spawns` (bit 8, on): Spike Cheeps and Parabeetles at the wide edges (1-1 with
      the Parabeetle event forced: 0/255 off, -127/382 on at margin 128).
- [x] `smooth_scroll` aid (component): camera reported at the end of the frame's work with
      Mario's fraction (`$074D`) when the screen follows him.
- [x] Mario's fireballs and hammers to the margins (16-bit x per projectile, removal at 8 - M /
      244 + M, sprites' high bytes, tile and hit tests in 16 bits) and `mario_attacks_4_3` (bit 7,
      off). A goomba at x = 300 is killed at 269 with the margins, at 235 with 4:3.
- [x] `margin_reserve` (bit 9, on): no extra slots (an object's state spans too many tables), the
      pass ahead takes a slot only when two are free. 1-1: every enemy of the plain run made in all
      configs; frames with the five slots busy 265/374 → 0/34 at 128/248.
- [x] Portable states (survey): no change (Europe's 2-pixel differences were there before).
Open: a run of the game in the app (owner), golden-core and perf.

## Metroid — parity (2026-12-21, owner: "au travail pour metroid")

The existing pack (USA, Europe) had enemies living, asleep and previewed in the margins, doors and
their twins, level select and invincibility. Added, no new hook (all in the hack's routines):
- [x] `margin_enemies` (bit 4, on): off, enemies show where the original screen shows them, no
      previews (1-1 of Brinstar: no sprite off the screen).
- [x] `margin_freeze` (bit 5, **on** here, the hack's behaviour so far) / `margin_freeze_tint`
      (bit 6, off): asleep enemies and previews in grey (flags kept with the high bytes at
      `$5401 + 4n`); 5 grey sprites at most on the first corridor.
- [x] `smooth_scroll` aid (bit 3, in code: the core hook at the main loop's wait): camera = the
      screen's left room × 256 + scroll, fraction from Samus' `$0311`: steady 1.5 px steps.
- [x] Samus' shots and bombs (objects `$D0` up) live within the margins (their `onScreen` from
      the margins' test) and `samus_attacks_4_3` (bit 7, off). Long beam: shots to x 383 at
      margin 128 (255 with 4:3); an enemy held at x 300 is hit only without 4:3.
- [x] Edge spawns and reserve: nothing to work on (no edge generators; a room's enemies come
      with the room).
- [x] Portable states survey: the same as the pack before (the hack's off-screen enemies already
      differ from the game).
Open: a run in the app (owner); shots into a margin that shows a room no nametable holds stop at
the screen's edge (no walls known there).

## Castlevania — parity (2026-12-21, owner: "Castlevania"; "un disassembly est impératif")

Studied from the labelled disassembly of the Rev 1 (cvclean.asm.txt, josephstevenspgh, owner's
OK), now committed in the hacks repo with SMB3's and Metroid's (owner: every game's disassembly in
its hack folder; WORKFLOW.md). Five packs rebuilt (PlayChoice-10: no ROM here, unchanged).
- [x] `margin_enemies` (bit 4, on): off, the game's bounds (objects not followed, terrain and
      the 9-bit 64 pixels as the game).
- [x] `margin_edge_spawns` (bit 8, on): the spawners' push to the margins' edges (it was always
      on).
- [x] `simon_attacks_4_3` (bit 7, off): new group "attacks" (4 hooks per build): an object past an
      edge goes to the weapons' test alone (no whip, no Simon contact), the distance in 16 bits.
      Stage 1, daggers: a candle at x 284 burnt; none with the option or with the margins off.
- [x] `smooth_scroll` aid (bit 3): camera `$2F:$2E` after the dispatch = the scroll the PPU draws,
      frame for frame.
- [x] No freeze/reserve: nothing made ahead of the screen; the spawners keep the game's slots.
- [x] Survey: as before today (Japan's idle=0 at 900 already there).

## Ninja Gaiden III — parity (2026-12-22, owner: "toi tu t'occupes de ninja gaiden 3")

Disassembly: the owner's ca65 one from G:\LB (byte-identical rebuild), in ng3wide/disasm, a linear
listing with the hack's names in disasm/linear. Both packs (USA, Japan) rebuilt each step.
- [x] Option key `margin_enemies` (bit 0, was `enemies_in_margins`): follows the common default.
- [x] `smooth_scroll` aid (bit 4, component of its own): camera `$DC:$DB.$DA` at the main loop's
      wait; the camera reported is the scroll the PPU draws, picture for picture (none late).
- [x] `margin_freeze_tint` (bit 5): dormant objects and previews grey (18 sprites at most).
- [x] `ryu_attacks_4_3` (bit 6, off): the four collisions of Ryu's attacks (sword slots 0-2,
      weapons 8-10) in 16 bits from the attacker; an object hit in a margin wakes. Forced test: Ryu
      at x 8 hits an enemy at x -17 with the option off, never on.
- [x] `margin_freeze` (bit 7, on, the hack's old behaviour, like Metroid's): off, awake objects in
      the margins: behaviours from Ryu's distance (translated), background collisions read from the
      area's layout (the game's ring holds the screen only). Test builds: FORCE_LAYOUT gives the
      game's RAM byte for byte over 6000 frames (areas 4, 5, 10, 11, 16, both builds);
      FORCE_TRANSLATE at margin 0 the same but for 15 frames (an object leaving by x -2).
- [x] Edge spawns: nothing more to do (the list's enemies already appear at the wide edge).
- [x] Every pack follows the common hack defaults (owner, 2026-12-22): `margin_freeze` off for
      NG3 and Metroid as everywhere, a test checks no pack gives a common option another default.
- [x] Reserve (owner: "on peut pas avoir des vrais ennemis dans les marges au lieu d'aperçus ?";
      previews stay with the enemies asleep): with the objects awake, the second list's entries are
      made ahead in the hack's RAM (4 at most), each run through a free slot of 16-23 every frame,
      given to the game when it makes the entry (`$80F1`) or when it reaches the screen.
- [x] Hole in the floor (owner's run, two recordings): the slots' arrays start at `$037E`, not
      `$0366` (the ring of collisions ends at `$037D`); the reserve wrote a stale ring byte back.
      Found with random play (12000 frames x 6 seeds) and a local per-instruction write watch;
      fixed, ring = layout on every play frame, asleep RAM = the previous pack's.
Owner validated NG3 in the app (2026-12-22). Open: CPU time of awake enemies with "No slowdown"
off not measured; the reserve's objects are not hit by Ryu's attacks until they are in a slot.

## Metroid — Zero Lag study (2026-12-22, owner validated Metroid in the app)

jslepicka/metroid-zero-lag (read on GitHub, nothing downloaded): faster per-frame routines, rooms
drawn ahead into spare buffers, CHR in RLE; its ROM moves the routines our hooks rely on. Measured
here (12000 frames of Brinstar, a lag frame = `$2D` unchanged in play): original 31 (30 at room
changes), pack at 64 lines 137, pack with "No slowdown" 13 (12 at room changes, never 2 in a row).
Kept: the remaining lag is the room entry (about 74500 cycles, more than a frame + 255 lines); a
host "overclock until the idle loop" mode would remove it without touching the ROM (proposed, not
done). Its step-by-step equivalence testing (original and patch compared per game step, not per
frame) is worth borrowing for our parity probes with the overclock on.

## Mega Man 1-6 (2026-12-23)

Mega Man 2 first, then 1, 3, 4, 5, 6 by one agent each; the same option bits everywhere: 0
`margin_enemies`, 1 invincible, 2 no slowdown, 3 `smooth_scroll` (a component of its own, works
with the widescreen off), 5 `margin_freeze` (off), 6 `margin_freeze_tint`, 7
`megaman_attacks_4_3`; Mega Man 6 also bit 9 `margin_reserve` (awake: the farthest margin enemy
parked when a spawn finds the 14 slots full). The camera report checked through
`picture_camera()` for each game, widescreen on and off.
- [x] Ghost platforms (owner's two Bubble Man recordings): Mega Man 2 put Mega Man on an object
      from an 8-bit x distance (bank 14 `$8D23`, Items `$8D8A`): a platform 256 px away in the right
      margin was under him (he stood on nothing) and it fell on its own. Fixed, and checked in
      every game: Mega Man 3 `$FA53` (solid objects) and Mega Man 6 `$F726` (shared hit test, a
      negative 16-bit distance used by its low byte) fixed too; 1, 4, 5 already 16-bit.
- [x] Other 8-bit distances widened per game (distance to Mega Man, aim, homing, pairs); the
      ones left are listed in each doc's limits.
Open: with "No slowdown" off the games lag more than before (awake enemies); owner tests in the
app pending for all six.

## Adventure Island (USA) — parity (2026-12-24, feat/wp-ai)

Studied from the pack's disassembly (`aiwide/disasm/bank_FF.asm`). The existing pack had the
sprites in the margins, ghosts (objects past the left edge kept moving, touching nothing), the
previews of the lists' objects in the right margin, level select, invincible, no slowdown. Same
bits as the other games: 3 `smooth_scroll`, 4 `margin_enemies`, 5 `margin_freeze`, 6
`margin_freeze_tint`, 7 `higgins_attacks_4_3`.
- [x] `margin_enemies` (on): off, the objects' margin is 0 (no ghost, no preview, sprites on the
      original screen only).
- [x] `margin_freeze` (on, the hack's old behaviour: previews); off, the game's creation reaches
      M + 32 past the right edge from the main loop with two slots free (kinds $38 up, the
      platforms, at the game's 64: a cloud platform asks for its tiles as it is made), the right
      removal moved to 256 + M + 48 (400 at least), the ground past the game's five parts
      worked out from the round's sections (hook in sub_C1EA). Checked: creation y the same as
      the game's for the same entries (rounds 1-1 to 2-4, 151/155, the rest moving kinds).
- [x] `margin_freeze_tint` (on): previews grey (`$3401 + 4n`); the title's digits cleared.
- [x] `higgins_attacks_4_3` (on): an axe is no ghost (fix: a ghost axe counted in the game's two
      and kept Higgins from throwing); off, axes ghost in the left margin and hit ghosts (the
      game's test then), live to 256 + M + 16 on the right, the ones in a margin not counted.
      Probe: two ghost snails at x -43 and -37 killed by ghost fires with the option off.
- [x] `smooth_scroll` (component, bit 3): camera $3A:$06 at the main loop's wait ($80D7),
      fraction $0574 when the screen moved with Higgins (x = 96): steady 2.28 px steps running.
- [x] Edge spawns, reserve: none to do (every enemy comes from the lists; the checkpoint sign
      at 272 - (scroll & 127) is no enemy; the boss at its room's place).
- [x] M = 0 and the default options: the game RAM of a 3000-frame run equal to the previous
      pack's but for 27 frames inside the round-start loops (the hooks' cycles), converging.
- [x] Portable states survey (USA, Europe, Japan, Kiddy Sun): the same figures as the previous
      packs (Kiddy Sun's already noisy before).
- [x] Hack doc: `aiwide/tools/doc_body.md` now (make_doc.py writes body + sources, as mm2wide);
      regenerated here, to be copied to `zaxnes_zxpksources/docs/hacks/adventure_island`.
Open: a run in the app (owner); the harness PNG does not show the grey tint (the core does: 14
grey sprites at most in 1-1 at M = 248).

## Blaster Master (USA) — parity (2026-12-24)

Branch `feat/wp-blastermaster`; pack sources `zaxnes_zxpksources/blastermasterwide` (disassembly in
its `disasm`, local probes in its `probes`). USA only; Japan and Europe rebuilt, behaviour as before
(the new code assembled out of their builds, their options unchanged).
- [x] `margin_enemies` (bit 4, on), `margin_freeze` (bit 5, on: the hack's old behaviour; off, the
      enemies come out awake), `margin_freeze_tint` (bit 6, on: `$5101 + 4n` bit 0 on the asleep
      enemies' sprites), `jason_attacks_4_3` (bit 7, on), `margin_edge_spawns` (bit 8, on: the
      insects of the side view's generators `$A29E`, the overhead view's `$B50B`),
      `margin_reserve` (bit 9, on), `smooth_scroll` (bit 3, a component of its own, `$C3D5`).
- [x] Ghost hits: the game's hit boxes (`$7C + 3 slot`, `$D7A0`, tests `$D6CD`/`$D71F`) are 8-bit
      screen x; an enemy at x 440 took the shots at 179 (old pack, probe). Now 16-bit.
- [x] Left margin bug: the position test's right bound was unsigned, nothing showed in the left
      margin past (M - w/2) before the screen. Fixed.
- [x] Terrain window: the ring `$0500` holds 17 columns; an awake object in a margin reads the
      map's cells (decoded from the area's tables, cached) written around it for its routine.
- [x] Aim: an awake enemy in a margin sees the player's box x at their 16-bit distance (held to
      -128..127) while it runs.
- [x] `margin_reserve`: slots full 724 / 2388 frames of 6000 at margins 128 / 248 before, 86 / 460 after; list enemies seen on the 4:3 screen 21 / 19 (14 without).
Open: lag with No slowdown on in crowded places (29 frames over 6000 of area 1, the old pack 0),
the overhead view not played headless (the area select did not take the probe's inputs), the owner's run in the app.

## Excitebike (Japan, USA) — parity (2026-12-24)

Branch `feat/wp-excitebike` (worktree `wt-wp-excitebike`); pack sources `excitebikewide` (not
committed there, the coordinator commits). Studied from `excitebikewide/disasm/prg.asm`. The game
has riders, not enemies: 3 rival slots (rider 0 the player), made at x -96 (from behind, speed 4)
or 320 (ahead, speed 0) and kept from -112 to 367, the track they ride a ring of 64 columns in RAM
known from about -100 to 408. Both packs (USA, Europe: its race loop calls the drawing six bytes
earlier, `$C9ED`) rebuilt each step.
- [x] `margin_enemies` (bit 0, on): the riders in the margins (the pack had them always), now an
      option; off, the game's hiding and places (probe: made at -96 / 320, kept within -113 / 373).
- [x] Removal past the wide view (with `margin_enemies`): page 0 below max(min($90, 216-M), 8),
      page 2 from max($70, min(M+$30, $F8)) (the page never wraps: $FF or 3 would be the screen).
- [x] `margin_edge_spawns` (bit 8, on): riders made at the wide edges when farther than the game's
      places (-M-24 down to -232, 256+M up to 464), the track column moved as far.
- [x] `margin_freeze` (bit 5, on) / `margin_freeze_tint` (bit 6, on): a rider past the game's
      places (made at a wide edge, or gone past the game's removal) asleep: its 45 tables held
      (restored before each draw), only moved at its speed; wakes between the game's places. Grey
      through `$5101 + 4n` (9 sprites a rider).
- [x] `smooth_scroll` (bit 3, component): the 512-pixel scroll in 16 bits, the player's fraction
      `$0394`, after the race's camera move; probe: reported = drawn on every race frame.
- [x] Not applicable: `<hero>_attacks_4_3` (the player never leaves the screen; riders collide
      only on the screen's page), `invincible` (no damage), `level_select` (its own track select),
      `margin_reserve` / `margin_freeze_slotless` (3 slots, nothing waiting).
- [x] Portable states survey: no load refused, pictures the same.
Open: the finish-piece rider (`$DBC4`) pops at the game's place; past a margin of 208 riders are
made/removed inside the view; owner test in the app.

## Faxanadu (USA) — parity (2026-12-24)

Disassembly: `faxanaduwide/disasm` (byte-identical rebuild). The pack (`tools/build_pack.py`, a
small Python assembler, code in the execution zone) had only aids: level select, invincible,
infinite money; the widescreen is the margin decoder's (neighbouring rooms). Hack doc (new):
`rust/docs/hacks/faxanadu/WIDESCREEN-HACK.md`, from `tools/doc_body.md` + `tools/make_doc.py`.
- [x] `smooth_scroll` (bit 3, component, (USA) only): the frame's wait `$CA25` reports `$0D:$0C`
      (the slides carry/borrow into `$0D`: one 16-bit camera). The slides are 4 px a frame, which
      the core's motion filter (`< 4.0`) dropped as a jump: now `<= 4.0` (nes_core.rs). Probe:
      `picture_camera()` mod 512 = the scroll the PPU drew on every frame of a slide, 256 frames
      of 4 px motion on the walk, margin 128 and 0; Rev 1 the same.
- [x] `no_slowdown` (bit 4, on, component, (USA) only): the NMI's `LDA #0 / STA $2003` (`$C9A8`)
      calls code writing `$5006` = 255. No NMI-skip lag measured on the walk, but the multi-frame
      work speeds up (area entry slide 5 frames instead of 10, the first room slide 17 frames
      sooner).
- [x] States: on->off, off->on and on->on at a slide, 30 frames, RAM identical; the pack survey
      (ZAXNES_PACK_ROMS, Faxanadu) all 0.
- [x] Skipped (doc 3.3): every enemy option (`margin_enemies`, `margin_freeze`, `_tint`,
      `margin_reserve`, `_slotless`), attacks to 4:3, edge spawns, 8-bit distances: the game is
      one room of 256 px at a time; objects turn round at its edges (bank 14 `$8427`), are made
      from the room's list where they stand (`$C205`), the margins' rooms are made only on entry.
- Europe and Japan packs unchanged (no ROMs here to check the two new places); their builds still
      assemble the same 830 bytes of code. (USA) gets its own options list `FAXANADU_USA_OPTIONS`.
Open: the hack doc to copy into zaxnes_zxpksources/docs/hacks/faxanadu (coordinator); owner test
in the app (120 Hz display for the smooth scrolling).

## Final Fantasy (USA) — parity (2026-12-24)

Studied from the pack's disassembly (`ff1wide/disasm`, byte-identical rebuild). The pack (USA,
Japan for its code) already drew the people of the standard maps and the world map's vehicles,
bridge and canal in the margins, with `no_slowdown`. Hack doc: `docs/hacks/ff1/WIDESCREEN-HACK.md`.
- [x] `smooth_scroll` aid (bit 3, a component of its own): the world map loop's wait (`$C0D7`) and
      a standard map loop's (`$C8B6`, Japan `$C8B8`) report the camera (`$27`/`$28` or `$29`/`$2A`
      tiles x 16 + `$35`/`$36`), x and y, no fraction (the game moves by whole pixels: 1, 2 by
      ship, 4 by airship). Probe: the camera reported = the scroll the PPU draws on every picture
      (world 590, Coneria 1082 and 1199 pictures), margin 128 and 0, none with the option off; one
      picture held at a door's change of screen.
- [x] Not applicable, stated in the doc: enemies (none on the maps, battles at random on a screen
      of their own), freeze/tint (the game moves every person wherever they are: awake by its own
      rule), edge spawns and reserve (the 15 people are loaded with the map), attacks 4:3 (no
      attacks outside battles), level select (no levels), invincible (a cheat on the battle
      engine, not a testing aid).
- [x] Survey of portable states: unchanged (USA 0 differences, Japan as before).

## Zelda II (USA) — parity (2026-12-24)

Studied from the FiendsOfTheElements disassembly in `z2wide/src` (the game's source); the pack is
built from `z2pack` (`src/wide.s`, `tools/build.py`). USA only: the European and MMC5 packs are
rebuilt from the same source with `-D LEGACY_OPTIONS` (their old behaviour, their two aids).
Hack doc section 5.6; probes in `z2wide/probes/zz_z2_probe.rs` (states made from power-on).
- [x] `margin_enemies` (bit 0, on): `WV_EM` (the enemies' margin) 0 when off; no sprite past an
      edge in the field with it off.
- [x] `margin_freeze` (bit 5, on) / `margin_freeze_tint` (bit 6, on): the level list's enemies
      drawn through `LDE40`, not run, until on the 4:3 screen; generators, items, doors and
      elevators never asleep. Field encounter: 5 Bits/Bots asleep at -64..400, 0 moves asleep in
      600 frames, 6 grey sprites at most.
- [x] `link_attacks_4_3` (bit 7, on): off, the flying blade/flame flies to 358 at margin 112 and
      kills the Bot at 272 and the Bit at 320 (game's hit routine, 16-bit placement); on, gone at
      246, no hit.
- [x] `margin_edge_spawns` (bit 8, on): the existing edge spawns behind the option; a Moby
      generator put in the field makes its Mobys at 320/-64 on, 208/48 off.
- [x] `smooth_scroll` (bit 3, component, hook `$D545`): picture camera = drawn scroll + steady
      1.5 px steps, widescreen on and off.
- [x] Portable states survey (Zelda II packs): no change (all zeros).
- Skipped: `level_select` (open world), `margin_reserve`/`slotless` (6 slots, nothing made
  ahead), enemies' projectiles in the margins (the game ends them at the edge).
Open: an owner run in the app.

## Metal Force (Korea) — parity (2026-12-24)

Disassembly: `metalforcewide/disasm` (the owner's byte-identical one); the pack's places read
there and in a plain listing of banks 13-15. The existing pack had enemies spawning, asleep (by
screen x) and living in the margins, flyers at the wide edge, level select, invincibility and no
slowdown. Option bits: 0-2 as before, 3 `smooth_scroll`, 4 `margin_enemies`, 5 `margin_freeze`,
6 `margin_freeze_tint`, 7 `player_attacks_4_3`, 8 `margin_edge_spawns`, 9 `margin_reserve`.
- [x] `margin_enemies` (on): off, the objects keep the game's window (no sprite off the screen
      over 1500 frames of missions 1, 3, 6), the background stays wide.
- [x] `margin_freeze` (on): asleep until the entry's list column reaches the original spawn window
      (`$3C - 2` to `$3C + 18`): woken the very frame the original makes it (probe: every entry of
      missions 1 and 3 at 128 and 248); off, awake at once, kept as far as they spawn.
- [x] `margin_freeze_tint` (on): grey through `$5101 + 4n` (forward and backward OAM order), set
      per enemy in the game's drawing loop (bank 14); up to 18 grey sprites at 128, none at 0.
- [x] `player_attacks_4_3` (on): off, the player's shots go to x 382 at 128 (255 on) and hit the
      margins' enemies through the game's own 16-bit test; a sleeping one touched wakes; the
      enemies' shots live in the wide view too. The aim (`$A30C`) widened to 16 bits.
- [x] `margin_edge_spawns` (on): the flyers' move to the wide edge (it was always on): set off at
      315 instead of 187 at 128.
- [x] `margin_reserve` (on): a spawn in a margin needs two of the six slots, else waits (8 places)
      and is made when it can; at 248 an entry lost without it is made.
- [x] `smooth_scroll` (component, hook after the game's frame `$EAEC`): `$35:$34 + $3A`, the scroll
      the PPU draws on every play frame; no fraction (whole-pixel moves).
- [x] Edge timing: things that come from above come with the game's vertical rows (unchanged).
Skipped: `margin_freeze_slotless` (a sleeping enemy is the game's object in its slot).
Survey of portable states: better than the pack before (no difference from 1800 on).
Open: owner test in the app.

## Nova the Squirrel (feat/wp-nova)

Stopped at the first step: there is no widescreen hack to extend. The built-in pack
(`builtin_patches.rs` NOVA_THE_SQUIRREL, `patches/nova-the-squirrel.zxpk`, built by
`novawide/build_pack.py`) holds two hook-only components without code: `invincible`
(HurtPlayer `$D939` made an RTS) and `level_select` (two BEQ on LevelAvailable at bank 14
`$A0C2`/`$A0EC` made NOPs). `novawide/disasm` is a byte-identical rebuild with a widescreen plan
in HANDOFF.md (camera `$00`, scroll `$D901`) that was never started; no `src/wide.s`, no wide
code in `wide*.rs`. The margin options (`margin_enemies`, `margin_freeze`, tint, attacks 4:3,
edge spawns, reserve) need a widescreen hack first; `no_slowdown` and `smooth_scroll` would be
new code work too. Nothing changed in the pack.

  ahead).
- [x] Owner's play test (mv4-mv6, 2026-12-24): North Castle's torches kept in the margins; the
      desert's rocks made at the wide edges and living there (outdoor projectiles, banks 1-2);
      sprite high bytes only for the sprites a slot really wrote (the Horsehead popping in, the
      boss and its life bar jumping 256 px). Replayed: all four gone.
Open: the palaces' projectiles still end at the screen's edge.

2026-12-24: Zelda II (USA) validated by the owner in the app after the movie fixes (torches, desert rocks, outdoor projectiles, per-slot sprite high bytes). Open: palace projectiles still end at the 4:3 edge.
