# Super C (USA): the widescreen hack

This document describes completely the hack pack Zaxnes ships for *Super C (USA)*, its widescreen.
The appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces: with them the pack can be rebuilt identically.

The background of the margins is decoded by Zaxnes from the level's screens in PRG-ROM
(`wide_decode/superc.rs`, below), up to 248 pixels each side, in every level: those that scroll
across (1, 3, 4, 8 and the top of 5), those that climb (5 and 7) and the overhead ones (2 and 6). The hack does the rest: it
asks for those margins where they are the level, and it brings the objects there (the enemies with
a 16-bit screen x, the level's list read ahead of the scroll, the soldiers of the generator coming in
from the wide view's edges, the players' shots with the option `superc_attacks_4_3` off).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Super C (USA)*, MMC3 (mapper 4), 128 KiB PRG (16 banks of 8 KiB, PRG mode 0: banks 14 and 15 fixed at `$C000` and `$E000`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `305B4E62` |
| Pack | `superc-usa-widescreen.zxpk` (`python -I tools/build.py <rom> --pack <out.zxpk>`, `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`), format 2, NTSC, MMC3 |
| Code | in the extension's execution zone at `$2000` (the zone fantôme, shown to instruction fetches only, from power-on), 4070 bytes in page 0 (the resident 2 KiB and page 0's 2 KiB) and 443 in page 1 (file `$2000`, shown at `$2800`-`$2FFF` while `$500B` is `$C1`: the routines called once a level, on a change or once a frame's settings, `wide_mode_change`, `wide_reset_tables`, `wide_level_tables`, `wide_game_owns`, `wide_options`, `wide_mark`, the kinds' pictures' seed, through resident calls that switch the page and back); its registers and RAM at `$3000`-`$3FFF` (widescreen MMC5); the ROM keeps its size |
| Catalogue | `SUPERC_USA` in `rust/crates/zax-nes/src/builtin_patches.rs`, options `SUPERC_USA_OPTIONS`, idle loop `$FB5C`-`$FB66` |
| Other builds | *Super C (World) (Contra Anniversary Collection)* (`6CA0B45C`, entry `SUPERC_WORLD`) and *Super C (World) (Konami Collector's Series)* (`69603DB7`, entry `SUPERC_WORLD_KCS`) by the USA pack's signatures: the same code, only bank 0's title graphics differ (38 and 111 bytes), nowhere the hack hooks, checks, or the decoder reads. *Probotector II: Return of the Evil Forces (Europe)* (`37A5EB52`, PAL) its own pack `probotector2-europe-widescreen.zxpk` (`-D PROBOTECTOR`, entry `PROBOTECTOR2_EUROPE`), which *(World) (Contra Anniversary Collection)* (`54BCF00C`, `PROBOTECTOR2_WORLD`, 19 bytes of bank 0's title differ) takes by its signatures; *Super Contra (Japan)* (`B1250D0C`) its own pack `supercontra-japan-widescreen.zxpk` (`-D JAPAN`, `SUPERCONTRA_JAPAN`). The decoder registered for every CRC, with each build's place of `level_graphic_bank_tbl` (section 9) |

Disassembly: `disasm/vermiceli` (vermiceli's annotated *nes-super-c*, rebuilt byte for byte with
ca65/ld65, CRC `305B4E62`; its labels, `docs/` its notes) and `disasm/cyneprepou4uk` (the second
disassembly, for cross-checks). The addresses below are vermiceli's.

The pack's widescreen component holds one hook: the reset vector (`wide_boot`, the margin asked
for once, the game's reset reaching its wait for the vertical blank on the same cycle). Everything
else is in the component `margin_enemies`, applied only while that option is on (bit 0): its group
"margin_enemies" (the settings each frame, the sprites, the shots' drawing) and its group
"margin_enemies_objects" (the enemies, the list, the generator, the shots, needing it), with checks
of the game's code the hack's code calls or repeats (`CHECKS` in `tools/build.py`). With
`margin_enemies` off the pack costs the game nothing: no code runs each frame, the overclock stays 0,
and the margins are the decoder's background (the extents as at power-on; the sprites the game's own,
on the original screen). The options of the margins (bits 5-10) are read by that component's code.
"No slowdown", "Smooth scrolling", "Invincible" and "Level select" are components of their own,
applied while their option is on, with or without the widescreen. Portable savestates: the pack declares that a state made with it loads
without it and the other way (`states(to_off, to_on)`); the hack's tables are set up again when it
finds them unset (`WV_MAGIC`, a state made without it).

---

## 2. The game's engine, as far as the hack is concerned

* **Frame.** The whole game runs in its NMI (`$FB67`): the PPU's updates, the scroll, the sound, the
  controllers, then `JSR exe_game_routine` (`$FBBC` calling `$E3B9`, `$18` the game's routine: 4 in
  a game, `$38` the level's: 3 in play) and the sprites (`$FBBF`, `JSR $FE17`: bank 6
  `load_sprites_to_oam_buffer`). The main loop (`forever_loop`, `$FB5C`-`$FB66`) only stirs the
  random number `$23`. An NMI that finds the previous one running does the PPU and the sound only (a
  lag frame).
* **Camera.** `$63` the screen across, `$FD` the pixel in it (`X_SCROLL`); `$82` the screen down,
  `$FC` the line in it (`Y_SCROLL`); `$61` the scroll's type (0 across, 1 up or overhead, 2 a boss's
  screen). The level's layout is a grid of `$89` x `$88` screens at `($30)`, each screen 8 x 8
  super-tiles from `($32)`, each super-tile 4 x 4 tiles from `($34)`, its palettes `($36)`; the
  level's banks are `level_graphic_bank_tbl` (`$FF07`).
* **Levels.** 1, 3, 4, 8 scroll across (indices 0, 2, 3, 7); 5 climbs and, at its top (its Y
  screen 0), scrolls across (bank 6 `level_5_run_y_tile_routine` sets `$61` to 0 there; the top
  row's screens 07-09 have enemy lists and the generator runs); 7 climbs; 2 and 6 are overhead.
  The climbing and overhead parts are one screen across: level 2's second layout column holds the
  screens `$0E`/`$0F` beside it (Probotector II's level 2 repeats over 4 columns), the others the
  empty screen 0. The hack decides from `$61` (0 across, 1 up and down, 2 a boss's screen keeps the
  way the level had), not from the level's number.
* **Objects.** 14 enemy slots, the routine `$0668`, the type `$06D8`, the sprite `$0508`, y `$0522`,
  x `$053C` (`ENEMY_X_POS`) and attributes `$0556`. An enemy's x and y are **screen** coordinates of
  8 bits: its routine adds its speed and takes the scroll away (bank 3 `update_enemy_pos` `$A6B7`,
  `apply_x_velocity` `$A6ED`), which remove it below x 6 (`CMP #$06 / BCC` at `$A6C0`, `$A702`; past
  255 the x wraps to 0-5, which the same test catches).
* **Enemy loop** (bank 3 `exe_enemy_routines` `$A22C`): for each slot with a routine, its routine
  (`exe_enemy_routine` `$A255`), its touches of the players (`test_player_fg_collision` `$A0E0`) and
  of their shots (`test_player_bullet_collision` `$A196`), 8-bit screen tests. A new enemy: a free
  slot (`find_next_enemy_slot` `$F711`, the search `$F713`), its set up (`initialize_enemy`, routine 1
  at `$F742`).
* **The level's list** (bank 4 `create_screen_enemies` `$9148`, the horizontal levels' part `$91D5`
  from `$9150`): each screen of the grid has a list of 3-byte entries (x nibble and y nibble, the
  attributes, the type); an entry is made when the scroll reaches its 16-pixel column, at
  `x = column x 16 + 8 - X_SCROLL` (the screen's right edge), through `create_lvl_defined_enemy`
  (`$9257`), the screen's list found by `get_enemy_screen_data_addr` (`$9229`).
* **The generator** (bank 0 `enemy_gen_routine` `$9401`, through `$E91A`): soldiers run in from the
  screen's edges, the ground looked for there (`find_gen_enemy_pos` `$95BF`), the side from the
  players (`gen_enemy_player_edge_check` `$958E`), the place set at `$9517`.
* **Background.** bank 3 `get_bg_collision` (`$BAC0`) looks a screen x up in the collision map of the
  two nametables, the ring's half from `$BAFA`.
* **The players' shots** (bank 0, through `$E914` `JSR $FE4D`): `$0588` the x (screen, 8-bit), removed
  below x 8 (`$9227`), drawn by `cp_bullet_to_sprite_buffers` (`$91A5`).
* **The players' death** `kill_player_x` (`$F6AC`): the touch of an enemy or of its bullet
  (bank 3 `$A13C`). The USA build has a NOP at its start where the European build tests its testing
  flag `$07FF`. The fall off the screen's bottom and a player crushed in the background kill through
  `kill_player`.
* **The hidden level select** (game_routine_02, `$E4AE`): the Japanese build's AREA menu after the
  title, left in the USA build behind `DEX / BNE` that skips it.

---

## 3. What changes

| Game routine | Original | Hack |
|---|---|---|
| the reset vector (`$FFFC`, widescreen) | `$FACA` | `wide_boot`: the game's CLD / SEI, the margin asked for, then the game's reset at `$FACC` (14 cycles more: two polls of its wait, which ends on the same cycle) |
| the frame's logic (`$FBBC`, `JSR $E3B9`; component `margin_enemies` from here on) | | `wide_frame`: the extension's settings, then the game's |
| enemy loop (bank 3 `$A22C`) | each enemy's routine, then its touches | `wide_enemies`: the same, each enemy's 16-bit x worked out before and after its routine; an enemy asleep in a margin moved by the scroll only; no touch outside the original screen (the shots' with them in the margins, moved, below). The flying capsule's first frame (type `$01`, routine 1) runs from mid-screen (`PL` `$80`, `PH` 0): the screen's x it sets (8, or 248) taken as it is. With no enemy in the margins (`MOBJ = 0`) the game's own loop |
| new enemy (`$F742`) | routine 1 | the same; its 16-bit x starts at its maker's (an enemy's routine making it: its bullet, its part), at x 256 for the game's own read of the list (it makes them at x 0 of the 8-bit screen, the right edge plus one), or on the screen; awake |
| slot search (`$F713`) | the last free slot, none: `$FF` | the same; none free, a margin's enemy (one past the left edge first, then the right, never the one running) gives its slot to the game's own: only a list entry the hack made (unmarked, the game makes it again at its own column) or an enemy that has been on the original screen; never a part or a shot an enemy made, nor an enemy that made one, nor a soldier the generator pushed to the wide edge, nor the game's own still right of the screen (`FL_GAME`; `FLAGS`, `$35F0` + slot). The game's spawns are not refused for the margins while such a victim exists |
| movers' removal (bank 3 `$A6C0`, `$A702`) | below x 6 (and past 255, wrapped) | past the wide view's edges: `x < 6 - MOBJ` or `x >= 256 + MOBJ` |
| level's list (bank 4 `$9150`) | read at the screen's right edge | `wide_spawn` (horizontal levels): the records moved first, then the list read ahead to the camera + 248 + `MOBJ` (two 16-pixel columns a frame at most, every column passed since the last read), the enemy made at its true place in the right margin, 16-bit (`column x 16 + 8 - camera`, up to 384), its entry marked made; the game's own read then skips the marked entries (`$9257`, `wide_list_entry`), and from then on that enemy is the game's own (`FL_GAME`, `p1_game_owns`: still right of the screen, an enemy that does not follow the scroll, it is put at 256, where the original makes it). An entry the hack cannot make (no slot to spare, not in the game's vertical window then) is made by the game at its own column, as the original does; the flying capsule (type `$01`) is always left to the game's read |
| the generator (`$E91A`, bank 0 `$95BF`, `$958E`, `$9517`) | from the screen's edges | from the wide view's edges (`margin_edge_spawns`: `MEDGE = MOBJ` on the right, `min(MEDGE, 208 - MOBJ)` on the left, where the collision map still holds the level, below), the ground looked for there, the side kept, the place 16-bit |
| the game's columns of supertiles (bank 0 set_level_scroll_screen `$9CC8`, its test of the camera against `SCREENS_DRAWN:X_SCROLL_DRAW_POINT`) | a 32-pixel column drawn when the camera reaches the draw point, 288 pixels past it | `wide_draw_ahead`: the camera taken `MOBJ - 32` ahead (none under a stomping ceiling): the nametables and their collision map `BG_COLLISION_DATA` hold the level from about `MOBJ - 224` to `256 + MOBJ` instead of -192 to 320 |
| the rows of the vertical scroll (`prep_y_scroll_write` `$EE43`) | the tiles past the screen: 8 when the level scrolls across | `wide_row_lead`: `8 + (MOBJ - 32) / 8`, as far as the columns drawn ahead |
| background lookup (bank 3 `$BAFA`) | the screen x in the ring | in an enemy's routine, for a soldier coming in, for a shot: the half of the ring its 16-bit x falls on (the nearest high byte) |
| a background-drawn enemy's supertiles (`$F0A9` update_nametable_supertile, bank 3 `$BC08` update_nametable_for_pos) | the x plus the scroll, the nametable half from the 8-bit sum's carry | `wide_nt_supertile`, `wide_nt_square`: in an enemy's frame, written only when its true x (S taken back) is on the original screen; outside, nothing written (the margins show the level's tiles), the caller told it was done |
| shots' frame (`$E914`), removal (bank 0 `$9227`), drawing (bank 0 `$91A5`) | | with `superc_attacks_4_3` off: their 16-bit x, removed past `8 - MOBJ` and `256 + MOBJ`, drawn there |
| the sprites (bank 6 `$80BE`, `$8141`, `$81A0`, `$81A7`, `$81B1`, `$81B7`, `$81C7`, `$81E7`, `$8155`) | 8-bit x + signed offset, a piece dropped when it carries; the loop stops at 64 sprites | 16-bit x, a piece shown within `[-M, 256 + M)` with its high byte (`$5100 + 4n`) and the asleep tint (`$5101 + 4n` bit 0); past the console's 64 the pieces go to the extension's second page (`$5300`, `$5400 + 4n`, only with a margin); the records (below) drawn after the game's objects |
| the logic's start (`$E3B9`, component `no_slowdown`) | `INC $1B / LDA $18` | `JSR wide_clock`: the overclock at 255 lines, then the same |
| the NMI's sprites (`$FBBF`, component `smooth_scroll`) | `JSR $FE17` | `JSR wide_smooth`: the camera reported, then the same |
| `kill_player_x` (`$F6AC`, component `invincible`) | `NOP` | `RTS` (as the European build's testing flag makes it) |
| game_routine_02 (`$E4AE`, component `level_select`) | `DEX / BNE` past the menu | `DEX / BPL`: the AREA menu always shown |

**The 16-bit x.** The hack keeps each enemy's screen x in 16 bits (`PL`/`PH`, `$3500`/`$3510` +
slot): the nearest value to the last one whose low byte is the game's x. An enemy moves less than
128 pixels a frame, so this follows it across 0 and 255 whatever its routine does to its x; the
routine itself runs on the low byte, as the game's. With the enemies kept to the original screen
(`margin_enemies` off, a margin of 0, or a level that does not scroll across) the high byte is
always 0 and the original's code runs: every routine does what the code it replaces does.

**Asleep.** With `margin_freeze` (off by default) an enemy the list makes in the right margin runs its
first frame (its set up), then sleeps: drawn (in grey with `margin_freeze_tint`), not run, moved by
the scroll only, removed past the wide view's edge, until it reaches the original screen
(`PH = 0`); then it is awake for good. An enemy awake in a margin (one that walked off the screen, a
soldier coming in, everything with `margin_freeze` off) runs its routine with its own true place
(below): its moves, its removal, the background it looks at and what it decides from where the
players are (its aim, its facing) are those of its 16-bit x.

**A margin enemy's aim (D22).** The game's enemies decide from 8-bit screen x: the distance to the
players (`player_enemy_x_dist`, bank 3 `$AB0B`), the facing tests inlined in their routines
(`LDA PLAYER_SPRITE_X_POS,Y / CMP ENEMY_X_POS,X` and the reverse: some twenty, banks 2, 3, 4, 8 and
10), the aim of their bullets (`get_quadrant_aim_dir`, from the source `$09` and the target `$0B`).
A soldier at x -20 would see the player at 128 as 108 pixels to its left (236 - 128) and fire away
from him. So for the frame of an awake enemy outside the original screen (`wide_shift_on`), the
enemy and the players' x (`PLAYER_SPRITE_X_POS`, `$054C`/`$054D`) are moved by the same amount S
(16-bit) that puts the enemy on the screen (x 16 on the left, 239 on the right): every distance and
side the game works out is then the true one, whatever routine computes it (a player farther than
the screen allows is put at its edge: the side stays right, the aim's angle is the nearest the
8-bit x allows). The movers' removal (`wide_xcheck`) and the background lookups (`wide_bg_shifted`)
take S back to test the true x; after the frame (`wide_shift_off`) the enemy, the players and what
it made (its bullets, from the moved frame's `$09`; four a frame at most, `WV_SNEW`: a fifth would
keep the moved frame's x) are moved back. A projectile (the bullets `$02`/`$0E`, the grenade `$06`,
the mortar round `$29`, the tank soldier's bullet `$30`, the metal bullet `$33`, the spider's bullet
`$3A`, Manooki's projectile `$3C`, the Wadder's red blob `$46`, the vent's bubbles `$6B`) copies its
maker's place at its birth only: it and its maker are moved for their aim (a red blob homes on the
player from its true place), the plain bullets excepted (they never look at the players). Not for
a part that follows its maker (`FL_TRACK`) nor for its maker (`FL_PARTS`); "never a victim of the
slot search" is a bit of its own (`FL_PART`, every enemy another one made). Not for a part of another enemy
nor an enemy with parts (other than its bullets): their positions are each other's.

**A sleeper's picture.** Most of the game's enemies set their sprite in their second routine, not in
their set up (a sniper's aim, `sniper_routine_01`): asleep after their first frame, they would show
nothing. Such a sleeper (`ENEMY_SPRITE` 0) is drawn with its kind's picture (`SEEN_SPR`/`SEEN_ATTR`,
`$3800`/`$3880` + type), from `wide_obj` (a slot) or `wide_records_draw` (a record, its type kept in
`RS_TYPE`); the game's own state is not touched (its sprite stays 0, so its first awake frame is the
original's). The kinds' pictures are emptied at each level, seeded with the first sprite and
attributes each kind of the horizontal levels draws in the original (measured with the probes,
`TYPELOG`, levels 1-8 played from their start at margin 0: the flying capsule `$07`, the grenade
thrower `$27`, the sandbag sniper `$26`, the sniper `$25`, the hiding sniper `$5A`, the red bubble
`$A8`, the soldier by level `$1B`, `$1D`, `$31`), then learned from the first frame any awake enemy
of an unseeded kind draws (`wide_seen_learn`). A kind that never draws a sprite (the generators,
the enemies the game draws in the background: the grass-covered turret, the ceiling vent) stays
without one, as the original shows it.

**Asleep without a slot** (`margin_freeze_slotless`, off by default). An asleep enemy waits as a record: when the
first frame of an enemy the hack made in the margin is done (and that frame made no other enemy, so
that no link between slots is left), the hack keeps its picture (sprite, attributes, y, its 16-bit
x, its list entry) in a record (`RS`, 16 records) and frees its slot. The record is drawn every
frame and moved by the scroll; when it reaches the original screen it is made again, in a free slot,
by the game's own `create_lvl_defined_enemy` from its list entry, at its place: the game's enemy
from then on. A record that finds no slot there gives its entry back to the game (unmarked), which
makes it at its own column as the original does. Off: the asleep enemy keeps its slot.

**The reserve** (`margin_reserve`, on). A margin's enemy takes a slot only while two stay free for
the game's own (`RESERVE_FREE`); past that, with the reserve, the entry goes to a record at once
(asleep or not, drawn, moved, made again as above when it reaches the screen and three slots are
free); off, the entry waits until it fits (the list's read stops at that column, `WV_WAIT`).

**The players' shots in the margins** (`superc_attacks_4_3` off): their x in 16 bits (`BL`/`BH`,
`$3530`/`$3540`), removed past the wide view's edges. For the enemy loop the shots outside the
original screen are parked (`wide_park`: their collision code `$0638` kept in `PARK`, `$3700`, 0 in
the game's table; given back after the loop): an enemy on the screen runs the game's own test
(`$A196`), which sees the shots on the screen only. An awake enemy in a margin with a live shot
within 128 pixels runs the game's test with itself moved to x 128 and the live shots by as much
(the parked ones made live for it, free slots skipped; a shot farther than 127 pixels put 128
away, which the test refuses), then put back and parked again (a shot the touch used stays used);
a shot the touch makes (the F weapon's flames) is moved back too, parked when outside the screen.
An asleep enemy is out of every touch.

**Margin.** `M = min($5002, 248)` (`& $F8`); with `margin_enemies` on, the background's extents
are `M` in a game (`$18 = 4`), 0 on the title, the demo and the screens between levels (off, as
at power-on; the decoder leaves the margins empty out of play, `$18` not 4 or `$38` not 3: the
title, the demo, the continue screen). The sprites show within `[-M, 256 + M)`
whatever the extents (`$5007` bit 1). The enemies live within `MOBJ = min(M, 128)` of the screen,
while the level scrolls across (`$61`: levels 1, 3, 4, 8 and the top of level 5), with the group
"margin_enemies_objects" applied (`wide_settings` reads `$F742` and keeps the enemies to the
original screen unless the hack's `JSR` is there): their
background lookups read the nametables, which hold 512 pixels around the screen (the game's
columns drawn `MOBJ - 32` ahead, so that the right margin's are the level's, `wide_draw_ahead`;
section 7, the owner's movie mv3). When that
margin changes (the scroll turns from across to up and down, the option or the margin changes, a
frame of the component missed: `$1B` not one more than at the last settings) `wide_mode_change`
removes the enemies outside the original screen (their list entries given back to the game, the
records emptied the same way) and sets every 16-bit x again from the game's. The game's own
(`FL_GAME`: made by its read of the list, or an entry of the lead its read has passed) stay, at
the game's x: the original has them (level 1's helicopter core, section 7, the owner's movie mv4).

**The decoder** (`wide_decode/superc.rs`, by the ROM's data CRC and by the patch's name). The layout
grid `($30)` (`$89` screens across), the screens `($32)`, the super-tiles `($34)` and their
palettes `($36)`, read from the level's banks (`$FF07`: its low nibble `n` gives banks `n` and
`n + 1`). Each nametable row is a row of the screen at the camera (`$63`, `$82`): the rows above the
scroll's row belong to the next screen up, the boundary row tried both ways; a row is decoded when 16
of its centre's columns match the level, tile and palette both (a blank row of another screen
matches the level's empty tiles but not their colours). A margin column the nametables still hold for its place
(the ring is 512 pixels) is taken from them, as the game drew it. Left of the level's start and
across the one-screen levels' sides the margins are empty (their second layout column holds the
bosses' pictures, section 7 mv11). On a boss's screen the rows of the boss's own scroll (level 1's
helicopter above its split, level 2's tank) and the screens right of the arena are empty, and with
the horizontal mirroring no column is taken from the nametables (section 7, mv9 to mv12).

**CPU time.** With `margin_enemies` off, none: the overclock stays 0 and the game's frames run as
the original's. With it on, `$5006` is written every frame by `wide_settings`, the fewest lines that
keep the pack at or just under the original's lag frames in each configuration (measured below): 130
with no enemy in the margins (the climbing and overhead parts, margin 0: the hooks' own work on
every sprite), 205 with the margins' enemies (230 for Probotector II, whose 50 Hz frames do more), 250 with the players' shots off 4:3 as well; 255 with "No slowdown" (on by default, set at the logic's start so that a frame
running past line 240 has it). The idle loop `$FB5C`-`$FB66` ends it. A component turned off clears
the overclock (Zaxnes).

---

## 4. The extension

At the reset `wide_boot` asks for 248 (`$5003`). With `margin_enemies` on, set every frame by
`wide_settings` (from `wide_frame`, before the game's logic): `$5003 = M`,
`$5004`/`$5005` the extents above, `$5007 = $22`, `$26` from the frame's sprite build
(`wide_draw_start`: the second page shown only on a frame that builds the sprites; its 64 entries
hidden, y `$F4`, whenever the tables are set up, a state made without the pack included) (sprites
free of the extents, second sprite page,
its own high bytes), `$5006` the overclock. The hack's variables (extension RAM, `$3200`-`$3233`):
the margin `WV_M`, the enemies' `WV_MOBJ`, the soldiers' `WV_MEDGE`, the shots' `WV_MSHOT`, the
options' flags, the background lookups' place `WV_CTX` (1 an enemy's routine, 2 the generator, 3 a
shot), the drawn object's 16-bit x `WV_OL`/`WV_OH` and tint, the second page's next entry `WV_P2`,
the list's next column `WV_NEXTL`/`H` and its target, the generator's x, the made list's next entry,
`WV_MAGIC`. Tables: `PL`/`PH`/`DORM` (`$3500`/`$3510`/`$3520` + slot), `BL`/`BH` (`$3530`/`$3540` +
shot), `OBJH` (`$3550`), `CAP` (`$3558` + slot: a slot to put in the records after its first frame),
`BSAVE`/`BSTATE` (`$3570`/`$3580`), the made list `MADE_S`/`MADE_O` (`$3590`/`$35B0`, 32 entries:
screen and place in its list), `RS_USED` (`$35D0`), `SLOT_MADE` (`$35E0` + slot), the records `RS`
(`$3600 + 16 k`: screen, place, PL, PH, y, sprite, attributes).

---

## 5. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. A bank is an
8 KiB bank of the file; an address alone is of the fixed banks. The group is the component's:
`widescreen` the reset alone; `margin_enemies` and `margin_enemies_objects` (needing it) the
component `margin_enemies`, applied only while that option is on.

| Group | Address | Replaces | With |
|---|---|---|---|
| widescreen | `$FFFC` (the reset vector) | `$FACA` | `wide_boot` |
| margin_enemies | `$FBBC` | `JSR $E3B9` | `JSR wide_frame` |
| margin_enemies | bank 6 `$80BE` | `LDA $24 / CLC / ADC #$4C` | `JSR wide_draw_start` |
| margin_enemies | bank 6 `$8141` | `LDA $0534,Y / STA $02` | `JSR wide_obj` |
| margin_enemies | bank 6 `$81A0` | `CLC / BPL / ADC $02 / BCC` | `JSR wide_piece / BCS` (to the next sprite) |
| margin_enemies | bank 6 `$81A7`, `$81B1`, `$81B7`, `$81C7` | `STA $0203,X`, `$0202,X`, `$0201,X`, `$0200,X` | `JSR wide_put3`, `wide_put2`, `wide_put1`, `wide_put0` |
| margin_enemies | bank 6 `$81E7` | `SEC / ROL A / STA` (a one-tile sprite) | `JMP wide_small` |
| margin_enemies | bank 6 `$8155` | `LDY $07 / LDA $0201,Y` | `JSR wide_records_draw` |
| margin_enemies | bank 0 `$91A5` | `LDA $0588,X / STA $0534,Y` | `JSR wide_shot_copy` |
| margin_enemies_objects | bank 3 `$A22C` | `LDX #$0D / STX $10` | `JMP wide_enemies` |
| margin_enemies_objects | `$F742` | `LDA #$01 / STA $0668,X` | `JSR wide_new` |
| margin_enemies_objects | `$F713` | the slot search's loop | `JMP wide_find_slot` |
| margin_enemies_objects | bank 3 `$A6C0`, `$A702` | `CMP #$06 / BCC` | `JSR wide_xcheck` |
| margin_enemies_objects | bank 3 `$BAFA` | `LDA $04 / CLC / ADC $00 / STA $00 / BCC / INY` | `JSR wide_bg` |
| margin_enemies_objects | bank 4 `$9150` | `JSR $91D5` | `JSR wide_spawn` |
| margin_enemies_objects | bank 4 `$9257` | `LDA ($0A),Y / STA $0C / INY` | `JSR wide_list_entry` |
| margin_enemies_objects | `$E91A` | `JSR $FE2D` | `JSR wide_gen_call` |
| margin_enemies_objects | bank 0 `$95BF` | `LDA $9640,Y / STA $11` | `JSR wide_gen_pick` |
| margin_enemies_objects | bank 0 `$958E` | `LDA $11 / BPL / INY` | `JSR wide_gen_side` |
| margin_enemies_objects | bank 0 `$9517` | `LDA $11 / STA $053C,X` | `JSR wide_gen_place` |
| margin_enemies_objects | `$E914` | `JSR $FE4D` | `JSR wide_shots` |
| margin_enemies_objects | bank 0 `$9227` | `STA $0588,X / CMP #$08` | `JSR wide_shot_x` |
| margin_enemies_objects | `$F0A9` | `LDX $1E / CLC / ADC $FD` | `JSR wide_nt_supertile` |
| margin_enemies_objects | bank 3 `$BC08` | `CLC / ADC $FD` | `JSR wide_nt_square` |
| margin_enemies_objects | bank 0 `$9CC8` | `CMP $6C / BEQ / BCS / LDA $6C / BMI / BCC / LDA $FD / CMP $6B / BCC` | `JSR wide_draw_ahead / BCC` (to the exit `$9CE2`) |
| margin_enemies_objects | `$EE43` | `LDA #$08 / BCC / LDA #$00` | `JSR wide_row_lead` |
| no_slowdown | `$E3B9` | `INC $1B / LDA $18` | `JSR wide_clock` |
| smooth_scroll | `$FBBF` | `JSR $FE17` | `JSR wide_smooth` |
| invincible | `$F6AC` | `NOP` | `RTS` |
| level_select | `$E4AE` | `DEX / BNE` | `DEX / BPL` |

Checks (the game's code the hack calls or repeats): the reset's `$FACC` (11 bytes, widescreen);
`$FE17`, `$FE4D`, `$FE2D`, `$F74E`, `$F711`,
bank 3 `$A0E0`, `$A196`, `$A255`, `$A275`, bank 4 `$911E`, `$91D5`, `$9229`, `$925C`, bank 6 `$816B`,
`$81CE`, bank 0 `$9640` (the generator's table).

---

## 6. Options

Zaxnes writes their bits at `$500A` (bits 0-7) and `$501D` (bits 8-15) every frame.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off: `MOBJ = 0`, the enemies, the list and the soldiers are the game's (the background of the margins stays) |
| 1 | `invincible` | Invincible (pits and crushing walls still kill) / Invincible (les trous et les murs qui écrasent tuent toujours) | off | an aid: an enemy's touch or bullet kills no more |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock (else 0, or with `margin_enemies` on 130 / 205 / 250: section 3) |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the camera reported before the sprites (`$FBBF`): x `$63:$FD`, y `$82 x 240 + $FC`, status 5, in play (`$18 = 4`, `$38 = 3`) out of the boss screens |
| 4 | `level_select` | Level select (the game's hidden AREA menu after the title: Up/Down, then Start) / Choix du niveau (le menu AREA caché du jeu après le titre : Haut/Bas, puis Start) | off | the game's own menu, levels 1 to 8 |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis endormis dans les marges | off | an enemy the list makes in the right margin sleeps there until the original screen |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis endormis en gris | off | the sleeping enemies' sprites flagged grey |
| 7 | `superc_attacks_4_3` | The players' shots limited to 4:3 / Tirs des joueurs limités au 4:3 | off | off: the shots fly on into the margins and hit the enemies there |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord du widescreen | on | the soldiers come in from the wide view's edges |
| 9 | `margin_reserve` | Extra room for the margins' enemies / Place en plus pour les ennemis des marges | on | an enemy of the list made in a margin past the two slots kept for the game's own goes to the records; off, it waits until it fits |
| 10 | `margin_freeze_slotless` | Asleep enemies take no slot (pictures until they wake) / Ennemis endormis sans case (images jusqu'au réveil) | off | an asleep enemy waits as a record (its picture), its slot freed, made again by the game's spawn on the screen |

Not here, for this game: nothing. Every option of the Options window is in the pack. The
enemies of the margins apply while the level scrolls across (`$61` = 0: levels 1, 3, 4, 8 and the
top of level 5), for a reason of the game's layout: the climbing and overhead parts are one screen
across (their other layout columns hold the empty screen 0, or on level 2 the screens `$0E`/`$0F`
beside it), the game reads their lists up and down (bank 4 `$9153`) and no enemy is placed past
their sides.

---

## 7. Measurements (the probes, `probes/`)

* **Parity** (2026-12-27, `probes/zz_judge.rs`: two cores side by side, the original and the pack,
  every byte of RAM but the stack compared each frame; 6000 frames from power-on, the judge's
  script of play `probes/press.txt`: the title, level 1 with deaths, game over, the demo): every
  option off, margin 0 and margin 128, the random number `$23` pinned at each frame's start: no
  byte differs on any frame, the same lag frames (7 and 7); unpinned at margin 128, the same (7 and
  7). The same at margin 0 for Probotector II (Europe) and Super Contra (Japan), 6000 frames (8 and
  8, 7 and 7; round 4, the judge's script: Probotector II at margin 128 too, the same). With `margin_enemies` on at margin 0 the RAM is not the original's: its 130 lines
  finish frames earlier, and the main loop stirs the random number `$23` as long as a frame leaves
  time (the play then differs as two plays do); the component's code otherwise does what the code
  it replaces does there. With `margin_enemies` off the pack runs no code each frame: the reset's 14 cycles
  end on the same cycle of the game's wait, and nothing else is hooked. (The first pack's core ran
  each frame with 64 lines: it finished frames early, which moved the random number, and lagged
  where the original did not; that is why the widescreen is now the component.)
* **Background**: every nametable row of levels 1, 2, 5, 7, 8 decoded 32 of 32 against the game's
  own drawing (`model.py`); the probe's pictures at margin 128 continuous on levels 1 to 8, the
  one-screen levels' sides and the left of a level's start empty.
* **Enemies**: born in the right margin at up to `dx` 383 (`OBJLOG`), asleep (`DORM`) and in grey
  (level 3, a sandbag sniper drawn in grey at frame 1335); soldiers of the generator born at x 375 to
  378 (`margin_edge_spawns`).
* **The same enemies as 4:3** (REVIEW 2, `made.ps1`, the pack of this version): the unique list
  entries made by the original (margin 0, only "Invincible" on: no other code of the pack runs) and
  by the pack at margin 128 equal on levels 1 (6), 3 (21) and 4 (14). Level 8 adds one entry, `34/2F`
  (a wadder at screen `$34`, column F): the game reads screen `N + 1`'s column `c` when its camera
  is at `N:c8` (bank 4 `$91D5`), so this entry when the camera reaches `$3F8`; the scripted run's
  player stops at `$38A` (the level turns down there, `level_8_x_tile_routine_00` at `3:80`), and
  the read ahead reaches the column at `$378`. The original makes it too in a play that goes on to
  the right: the exploration of the level with the original (`zz_climb.rs`, `OPTSX=2`, 1800 frames in
  `probes/lv8path0.txt`) makes `34/2F` at frame 1735, the camera past `$3F8`. The margins only show
  it earlier. The top of level 5 (reached
  by `probes/zz_climb.rs`, an exploration that climbs the level, then runs along the top, 1170 frames
  of found play in `probes/lv5path.txt`): no list entry made at either margin in that run (the
  generator's soldiers and the enemies the others make), the same set. A test build counting 9 slots fewer (`-D FEW_SLOTS`) on level 3: the
  reserve's records seen, the entries made equal to the 4:3 run's.
* **Shots** (`superc_attacks_4_3` off, `767`): shots reach x 380 and are drawn in the right margin;
  3 enemies destroyed there (at `dx` 322-344) against 0 with the option on (the first pack's moved
  touch). On level 5's top the shots fly into the right margin (frame 800).
* **Edge spawns on level 5's top**: the generator's soldiers born at x 375 (1 with every option, 2
  with the shots off 4:3), none in the margins with `margin_edge_spawns` off (`6E7`).
* **Smooth scrolling**: level 3, Right held, 1200 frames: the reported x right on 394 of 394 moving
  frames at margin 128 (234 of 234 at margin 0); level 7 (climbing), 1500 frames: the reported y
  right (modulo 240) on 69 of 69 moving frames; the overhead levels, Up with Left and Right in turn:
  level 2 185 of 185 (the y from 2880 to 2695), level 6 988 of 988 (2880 to 1892, four screens up)
  (`smy.py`: the report of each frame is the next picture's scroll); level 5's climb, 156 of 156
  (1440 to 1162) and its top, across 646 of 646 at margin 128 (648 of 648 at margin 0) and the y
  133 of 133 (`smx.py`, `smy.py`).
* **Invincible**: level 1, 2400 frames of scripted play: 2 lives kept against 0 without, at margin
  128 and in 4:3.
* **Level select**: from power-on, Down three times then Start on the AREA menu: level 4 (`$50 = 3`);
  without the option the title goes to level 1.
* **CPU time** (lag frames; `lag.ps1` 2400 frames from the levels' states, firing, Right held; the
  judge's 6000 frames from power-on). The original: levels 1, 3, 4, 8: 2, 1, 5, 1; from power-on
  7. `margin_enemies` on, "No slowdown" off, the lines kept (130 / 205 / 250): every option
  (`7E3`) 0, 0, 0, 0; the shots off 4:3 (`763`) 0, 1, 1, 0 (230 gave 0, 2, 6, 2 once the
  projectiles' makers were moved for their aim too; 240: 0, 2, 1, 2); margin 0 (no enemy in the
  margins, 120 then) 0, 0, 0, 0; from power-on 6 (`7E3`, margin 0 and 128) and 5 (`763`, `7E7`); level 5's top
  0. The sweep: margins' enemies at 180 / 190 / 200 / 210 lines: level 3 4 / 2 / 2 / 0 and level 4
  6 / 2 / 1 / 0 (205 kept, level 3 1); shots off 4:3 at 190 / 200 / 210 / 230: level 3 24 / 11 / 7 / 1,
  level 8 8 / 3 / 1 / 0 (230 kept); no enemy in the margins at 64 / 96 / 112 / 120 / 128: level 3
  126 / 7 / 3 / 1 / 1 (120 kept). The aim's move (D22) costs a few lines with the margins' enemies
  (205 against 200 before it). Round 4 (the judge's `lagj.ps1`, 3000 frames from power-on, the
  level picked with "Level select", firing): USA levels 1, 3, 4, 8 at `7F3` margin 0 with 130
  lines 6, 6, 6, 6 (120 gave 8 on level 8; the original 7); margin 128 5, 6, 5, 5. Probotector II
  (Europe), margin 128: `7F3` 5, 6, 5, 5, `7F7` 4, 4, 4, 4, `763` 5, 5, 5, 5, `31` 5 (the original
  7, 7 on each level); its margins' enemies at 205 lines lagged 17 on level 3 and 13 on level 8,
  at 225 6 and 7 (230 kept).
* **Probotector II's IRQ** (the Europe build only): its scanline IRQ handler (`$E129`) calls
  clear_pattern_tbls (`$FFA0`), which writes `$8000` with 0 to 5 and does not restore the bank
  select (the game's copy `$25`); an IRQ landing inside the NMI's bank switch (`$FDC4`-`$FDD2`,
  between `STX $8000` and `STA $8001`) sends the switch to a CHR register, and the NMI then runs
  the wrong bank: a black screen. The original's frames rarely reach the IRQ's line there; the
  component's longer frames did (5 of 14 runs at margin 128, levels 1, 4 and 8). The component
  hooks `$FFCA` (`STA $8001` / `RTS`) to `wide_irq_banks`, which puts `$25` back in `$8000` as
  set_left_pattern_tbl_banks does. The judge's repro (`7F3`, margin 128, level 1) lagged 644 and
  stalled; now 5, and levels 1, 3, 4, 8 at `7F3`, `7F7`, `763` run 3000 frames without a stall
  (numbers above). USA and Japan call set_chr_banks there and do not have the race.
  The shots off 4:3 cost little since the shots outside the screen are parked for the enemy loop and
  only an awake margin enemy with a live shot within 128 pixels runs the moved test (the first
  pack's moved touch of every enemy, all 16 slots each, gave 140 lag frames from power-on with
  `$765`).
* **Background-drawn enemies** (a Wadder `$45`, the wall cannon `$20`, the turrets `$27`/`$28`):
  their supertile writes go through `$F0A9` and bank 3 `$BC02`, which take the 8-bit x plus the
  scroll; a margin enemy's 8-bit x (or a moved frame's 16 or 239) wrote its mouth on the visible
  screen (level 8, frame 1500: a Wadder at x -115 drew it in the sky at x 135). The hooks write only
  for a true x on the original screen. Level 8 frame 1500 again: no stray mouth; the screen's own
  Wadders in their ledges.
* **Projectiles and their makers** (`TYPEDIR`, level 8, 2400 frames): the red blobs `$46` while they
  home (routine 03, re-targets left): from the left margin 987 frames toward the player, 52 away
  (on the screen 1373 / 906, its own aim's overshoot); none homing in the right margin (the blobs
  there have stopped homing, as on the screen). The Wadders keep `FL_SEEN` only (no `FL_PARTS`) and
  are moved for their aim; the turret `$28` too (level 3).
* **The second sprite page**: from power-on with every option on and margin 0 (the judge's script,
  frame 3100), the picture equal to the original's pixel for pixel (the stray sprite at the top-left
  gone).
* **Margin shooters' aim** (`BULLETLOG`, `probes/aim.ps1`: each enemy bullet at its birth, its
  16-bit x, the player's, its horizontal speed; levels 1, 3, 4, 8, 2400 frames, firing, Right then
  Left then Right): with every option, 42 bullets from the left margin toward the player, 0 away (7
  vertical); with `margin_freeze` off (awake in the right margin too), 10 from the left and 13 from
  the right toward him, 0 away. A test build without the move (`-D NOSHIFT`): 45 and 7 away, 0
  toward. Pictures: level 1 frame 250, a sniper at the left margin facing right, its bullet flying to
  the player; frame 215 (`7C7`), one at the right margin firing left.
* **Sleepers' pictures** (`SLEEPLOG`, levels 1, 3, 4, 8, 2400 frames, slotless on and off): every
  asleep slot or record whose own sprite is 0 has its kind's picture but the kinds that draw nothing
  in the original (types `$10`, `$27`, `$45`, `$6C`); level 3 frame 310, a hiding sniper drawn in the
  right margin.
* **Other builds**: both Super C (World) dumps take every group of the USA pack (29 + 14 places, the
  four aids) and play their first level with margins and enemies (frame 1400 from power-on).
  Probotector II (Europe and World) and Super Contra (Japan): every place found (29 + 14, the four
  aids), their first level played at margin 128 with the margins' background and enemies (births in
  the right margin to x 376, `OBJLOG`), invincible (2 lives kept against 0, 3000 frames), the level
  select (level 4 picked; the title's AREA menu), the smooth scrolling (x right on 486 of 486 moving
  frames each); their parity above.
* **The owner's movie mv3** (2026-12-31, the 0.8.0 app, margin 128, options `783`: the
  margins' enemies, invincible, no slowdown, smooth scrolling, the edge spawns and the reserve; the
  sleepers off). Seven notes, all in level 1, against the reference movie mv1 (the same level at
  margin 0, no pack). Three causes, every note one of them:
  * *The list's enemies a screen early on the screen* (notes at frames 290, 714 and 1459: "this
    enemy does not appear without widescreen", "he pops above my head, not ahead"; 2899 and 3840:
    a wall cannon "appeared after I passed", no rising animation, its ground's join wrong).
    `wide_make` worked out the 16-bit x `column x 16 + 8 - camera` with the column's shifts
    between the two subtractions: the low byte's borrow was lost, the high byte one less whenever
    the low byte did not borrow, which the lead's read at the scroll's x 8 of a column always
    gives (the enemy made at x 384 was put at 128, PH 0). A sniper of column 27 (x 439 in the
    level, made by the original at camera 184) was made at camera 56 in the screen's middle, the
    wall cannons of columns 153, 161 and 191 256 pixels behind their place (behind the player,
    drawn on the wrong ground). Fixed: the column's pixel worked out first. Check (the scripted
    play below, the probe's trace of `PH` in a test build): every list entry made by the lead at
    x 382-384 (PH 1), in the right margin, drawn there (the sniper on its pillar at frame 290 of
    the movie's replay); the wall cannons rise on the screen ahead of the player (frames 2424,
    2470, 3130).
  * *The game's own list entries a screen left* (1459: no soldier stands on the tower; 2032: "a
    grenade thrower in the void"). An entry the lead leaves to the game (its row not in the
    game's vertical window yet: the soldier generator `$10` on the tower, the grenade thrower
    `$05`, the sniper of column 102) is made by `create_lvl_defined_enemy` at x 0 of the 8-bit
    screen, which is 256 (the read at the scroll's x 8); `wide_new` set its 16-bit x to `$80`, from
    which 0 unwrapped to 0 and the first move to 252 to -4: the enemy taken for one in the left
    margin, drawn there (the thrower in the sky), moved for its aim (D22) as from there, and the
    tower's generator made its soldiers there: they looked at the left margin's ground, fell off
    the tower and ran away from the player. Fixed: during the game's own read (`wide_spawn`,
    `WV_GLIST`) a new enemy starts at 256 (PL 0, PH 1). Check: the generator `$10` PH 0 at x 251,
    its soldiers on the tower's platform (y 71) running to the player (the movie's replay, frame
    1459); the thrower on the tower (frame 1700).
  * *The right margin's ground was the left margin's* (1240: "the generators' push sends them into
    the walls"). The background lookups read the collision map `BG_COLLISION_DATA` of the two
    nametables, a ring of 512 pixels; the game draws a 32-pixel column of supertiles when the
    camera reaches its draw point, 288 pixels past it, so the ring holds the level from about -192
    to +320 and a soldier pushed to x 375 found the ground of x -137 (in the building's wall).
    Fixed: the game's columns drawn `MOBJ - 32` ahead (`wide_draw_ahead`, bank 0 `$9CC8`: the
    camera plus that lead in its test of the draw point; the trace: the next column 413 pixels
    ahead instead of 317, reached within 40 frames of the level's start) and the vertical scroll's
    rows written as far (`wide_row_lead`, `$EE43`: else the columns drawn ahead kept the rows of
    the other vertical screen and showed them, seen on the towers at camera 2101); the left's
    soldiers pushed `min(M, 208 - MOBJ)` (80 at margin 128: born at x -72) where the ring still
    holds the level. Check: the soldiers born at x 373 on the right run on the floor (frame 1640),
    the ones at -72 on the left; the decoder's margins, which take a column from the nametables
    only when it is the level's (`column_is_current`), continuous.
  * The scripted play (the movie's start state, Right held, fire and jump in turn, `783`, 3000
    frames of level 1): every list entry made at margin 0 (20 kinds and columns) made at margin
    128, the lead's 128 pixels earlier (two more past margin 0's last camera); with the default
    options (`7E7`: sleepers, slotless) the same entries as far as the run went (18), the sleepers kept as records and made again at the screen's edge
    (`wide_record_make`), which the lost borrow had kept from running before. Levels 3, 4 and 8
    played 2400 frames from their start (the level select): no wrong tile on the screen, the
    margins continuous; level 8's run loses its lives at camera 906 with the old pack and at margin
    0 the same.
  * Parity: every option off, margin 0 and margin 128, 3000 frames from the movie's start state:
    the RAM equal to the original's (`--no-builtin-patches`) on every frame. `783` at margin 0,
    the random number `$23` pinned at each frame's start (2200 frames): the RAM of the old pack
    and of this one equal on every frame but `$23` itself (the hooks' own cycles stir it more or
    less, D11); from power-on, every option off, the same with Probotector II (Europe) and Super
    Contra (Japan) against their previous packs (2000 frames). Lag frames (`779`, no slowdown off,
    2400 frames): levels 1, 3, 8 0/5/0 with the old pack, 1/3/0 with this one (the plays differ).
  * Other builds: the two new places found by their code in Probotector II (bank 0 `$9CB4`,
    `$EECD`) and Super Contra (`$9C9A`, `$EE56`); both and Super C (World) played into level 1
    at margin 128 with the margins' enemies made in the right margin (2000 frames from power-on).
  * Not re-checked: level 5's top (the probes' exploration of the climb does not replay from a
    level select start), two players.
* **The owner's movie mv4** (2026-12-31, the pack of 55b5a06b, margin 128, options `783`): 969
  frames at level 1's end, the camera at `$0C00`, the scroll turned up (`$61` 1), no enemy, no
  boss: stuck. The reference mv1 (margin 0, no pack) has the helicopter core (`$21`) from camera
  `$0B18` (x 0, the screen's right edge plus one) to the boss.
  * *The cause.* The core (bank 2 `helicopter_core_routine_00`/`01`) is a list entry that never
    moves: it waits at the x it was made at until `SCREEN_SCROLL_TYPE` is 1, then sets itself up
    (x `$A0`, y `$B8`, the turrets and the bay, the IRQ). The lead made it 128 pixels ahead, at x
    384 (PH 1, low byte `$80`), where it stayed. When the game turned the scroll up at `$0C00`,
    `WV_MOBJ` went to 0 and `p1_mode_change` removed every enemy with PH not 0: the core, its
    entry given back to a read the game had passed long before. The level never ended. (mv1
    replayed at margin 128 `783`: with the harness's built-in pack the core removed at the frame
    `$61` turned 1; with the pack of 55b5a06b earlier, by the slot search, which gave its slot to
    an enemy's bullet at camera `$0B20`, its column long passed.) The same on level 3: the fortress wall's `$4E` never came at its end.
  * *The fix.* `FL_GAME` (`$10` of `FLAGS`): the original has this enemy. Set by `wide_new` for an
    enemy of the game's own read (`WV_GLIST`, at 256) and by `p1_game_owns` when the game's read
    passes an entry the lead made (`wide_list_entry`): the enemy is the game's from then on (its
    `SLOT_MADE` cleared), and one still right of the screen is put where the original makes it
    (x 0, 256: the core at camera `$0B18`, as mv1's), unless it has parts. `p1_mode_change` keeps
    those (PH 0, the game's x); the slot search never takes them; `wide_enemy` clears the flag once
    the enemy is on the screen (to the left it is an ordinary victim again). Page 0 being full,
    the options' flags of `wide_settings` moved to page 1 (`p1_options`).
  * *Checks* (mv1's inputs to camera `$0C00`, margin 128, then 12000 frames of scripted play,
    `Up` + fire, left and right in turn, and 1500 more): with `783`, `7E7` (sleepers, slotless,
    tint) and `767` (the shots off 4:3 as well) the core is there when the scroll turns up, the
    turrets and the bay made, the helicopter shot down, `$38` 4, then level 2 (`$50` 1) in each.
    `3E7` (sleepers in their slots): the core there at `$0C00`. From the probes' states (`783`,
    `7E7`, `767`, Right held, fire and jump): level 3's end the fortress `$4E` (with its spider
    bullets `$3A`) as at margin 0; level 5's end the Krypto-Crustacean `$59`, the scroll turned
    up, as at margin 0; level 8's Jameera `$47` on its boss screen (`$61` 2), the same kinds as at
    margin 0. The old pack lacked `$4E` and the core.
  * *Parity.* Every option off, margin 0 and 128: the RAM equal to the previous pack's on every
    frame (6000 frames of the judge's script from power-on, USA, Probotector II, Super Contra,
    Super C (World); mv1's replay, 5390 frames). `783` at margin 0: the same but for the random
    number `$23` (the hooks' own cycles, D11; the first 85 frames differ only there). In this
    harness both packs differ from `--no-builtin-patches` from frame 5 (`$23`), the same before
    this change: not looked into here.
  * *The movie itself.* Its start state is past the point: the core is already gone there, so
    the replay stays stuck with any pack; a new play is needed.
  * Other builds: Probotector II and Super Contra built (the same code) and played into level 1
    at margin 128, `783` (2000 frames from power-on).

* **The owner's movies mv5 and mv8** (2026-12-31, the 0.8.0 app, pack `CB8CC6A5`, margin 128,
  options 783 decimal (`30F`: the margins' enemies, invincible, no slowdown, smooth scrolling,
  the shots off 4:3, the edge spawns, the reserve)).
  * *mv5, one note at level 1's boss (frame 210 of 210, "the margins with the boss"): a copy of
    the helicopter in the left margin, cut at the 4:3 edge.* The helicopter (scanline IRQ set 1,
    `IRQ_TYPE` `$27`) is drawn in the nametables and moved by `X_SCROLL`/`Y_SCROLL` (`$FD`/`$FC`
    run from `$DF`/`$48` to `$9E`/`$31` across the movie while the camera's screen stays `$0C`);
    the floor below the split is shown with the screen's own scroll. The decoder (Zaxnes
    `wide_decode/superc.rs`) tried the helicopter's rows 12 to 26 against the level (0 of 32
    columns match: they are not the level) and the floor's rows only as the screen `Y_SCREEN`
    (they match 32 of 32 as the next one, `Y_SCREEN + 1`, the split's), handed both back, and the
    core showed the captured nametables in the margins: copies of the helicopter left and right
    and of the floor. *Fix (core):* a row that does not match its expected screen is tried as the
    other one (the floor decoded, the level's); on a boss's screen (`IRQ_TYPE` 1, 4, 5, 7 to 13,
    15) a row that is not the level's has its margins empty, as the original shows nothing past
    the screen; elsewhere (level 4's elevator 2, level 8's stomping ceiling 6) it is handed back as
    before. *Check:* the movie's replay, frames 30, 120 and 210: no helicopter in the margins, the
    helicopter cut at the 4:3 edges, the floor continuous in both margins (a test build's trace of
    the decoder: rows 12-26 of the helicopter 0 of 32, the floor's rows 32 of 32 as `Y_SCREEN +
    1`). The original's own picture (`--no-builtin-patches`, margin 0) shows the helicopter's mast
    in its first column; the wide picture shows it there too (the fine scroll's first tile).
    Level 5's boss (`lv5end`, scanline set 11, 1600 frames, Right, fire, jump): the floor decoded,
    nothing in the margins at the boss's rows; past the level's last screen the right margin empty
    as the layout says.
  * *mv8, one note at level 1's start (frame 108 of 108, "this flying bonus appears right here; it
    should appear further back"): the flying capsule in the right margin, near the top.* The
    capsule (type `$01`, bank 3 `flying_capsule_routine_00`) sets its x in its first frame: 8 (the
    screen's left edge, flying right; 248 for the right to left path of levels 2 and 6), whatever x
    it was made at. Made by the game's read at x 0 of the 8-bit screen (256, `PH` 1), the hack
    unwrapped the 8 to 264 and the moved frame (D22, `PH` not 0) added 17: born at 282 in the right
    margin (the movie's replay: x low byte 26 at frame 105 against the original's 9); made by the
    lead 128 pixels early (x 384), it flew in from there a screen early or was lost (the old pack,
    every option: none of level 3's four capsules and one of level 8's five born). *Fix (pack):*
    `wide_enemy` runs the capsule's first frame from mid-screen (`PL` `$80`, `PH` 0, so not moved
    for its aim): the x it sets is the screen's; `wide_column` leaves the capsule's entries to the
    game's own read (its first step puts it on the screen's edge, on the original's path). Page 0
    being full, `wide_mark` moved to page 1 (`p1_mark`, through a resident call). *Check:* the
    movie's replay: the capsule born at frame 105 at x 9, 10, 11 as the original's
    (`--no-builtin-patches`, margin 0); every capsule's birth (frame, camera, x, y) from the probes'
    level states (Right held, firing, 2400 frames) equal to the original's (margin 0, invincible):
    level 1 two (frames 47 and 319, x 9), level 3 four, level 4 one, level 8 five, at `783`
    (hex), `30F` and `7E7` (level 3's last two at the same cameras four frames earlier, level 4's one frame
    later: the plays differ before them).
  * *Margin 0.* Every option off, 3000 frames from level 1's state (Right, fire): the RAM equal to
    the previous pack's (and core's) on every frame; against `--no-builtin-patches` the random
    number `$23` and what follows from it, as the previous pack (section 7, mv4). `783` (hex) at
    margin 0 against the previous pack: `$23` only until the plays part (the hooks' own cycles
    moved with the code, D11).
  * Lag frames (`77B`, no slowdown off, margin 128, 2400 frames, Right, fire): levels 1, 3, 4, 8
    0, 0, 0, 0 with the previous pack, 0, 1, 0, 0 with this one (the capsules now made, the plays
    differ). Core tests (`cargo test -p zax-nes --lib`): 268 passed.
  * Other builds: Probotector II and Super Contra built from the same source (page 0 4081 and
    4070 bytes); not replayed.
  * Not checked: level 3's fortress, level 4's chandelier, level 7's and 8's bosses, level 8's
    stomping ceiling (not reached by the scripted runs); the boss screens' rule covers the
    first five, the ceiling keeps the previous behaviour.

* **The owner's movies mv9 to mv12** (2026-12-31, the 0.8.0 app, pack `C89163FF`, margin 128,
  options 783 decimal). The pack is unchanged; the fixes are the decoder's (Zaxnes
  `wide_decode/superc.rs`) and one core hook (`MarginDecoder::clips_empty_rows`, `ppu/tiles.rs`).
  Checked with `zax-harness render --movie`, the wide pictures (`--png-nes`) against the original
  (`--no-builtin-patches`, margin 0) at the same frames.
  * *mv9, level 1's helicopter, notes at frames 0, 197, 477, 800, 988 ("still problems with the
    boss and the margins").* A block of wrong tiles in the right margin at mid height (197), pieces
    of the helicopter in both margins under it (477, 800: its top row), a sliver of it left of the
    screen (800, 988). Causes: above the scanline split (`SCANLINE_IRQ_1` `$45` = 162) the frame's
    own scroll (`$FD`/`$FC`) moves the helicopter; its blank sky matched both the empty screen
    above the arena (layout `(12,0)` = 0) and the arena's screen `$10` (18 to 27 of 32 columns), and
    the rows taken as `$10` showed the layout's next screen `$11` (the checker); with the
    horizontal mirroring (`$26` = 1) the margin columns of the nametables are the centre's own, and
    `column_is_current` took the helicopter's tiles there; with the fine scroll the centre's first
    column starts up to 7 pixels left of the screen and the core drew its whole tile. *Fixes:* on
    `IRQ_TYPE` 1 the rows above the split have empty margins; with `$26` = 1 no margin column comes
    from the nametables; on a boss's screen (`IRQ_TYPE` 1, 4, 5, 7-13, 15) nothing right of the
    arena's screen (`X_SCREEN + 1` on: level 1's `$11`, level 5's `$11`, never shown while the boss
    stands); a row with empty margins (`clips_empty_rows`) has the pixels of its first and 33rd
    columns past the screen's edges cleared. *Check:* the replay every 24 frames through the fight
    (frames 24 to 1200): no tile in either margin above the floor, the floor on the left (the level
    the players came through), the helicopter cut at the 4:3 edges; the 4 pixels of it at the
    screen's left edge at frame 988 are the original's own (`--no-builtin-patches`: the same 4
    pixels at x 0-3).
  * *mv11, level 2's tank, notes at 180 and 362 ("not sure it should go out into the margins; it
    moves a whole platform that sometimes overflows"); mv10 (no note) the same level before it.*
    The tank and its brown platform are drawn in the other nametable and moved by the IRQs of
    `irq_handler_0c_ptr_tbl` (`IRQ_Y_SCROLL`, a horizontal scroll); level 2 is one screen across
    (layout 2 x 13, its second column 0 but `$0E` beside the arena and `$0F` beside the start). The
    platform rows moved by 40 pixels matched the arena's floor on 27 columns and the floor's columns
    past the screen filled the right margin (the overflow); the right margin showed `$0E` (the
    platform and the tank's top, mv10) at the walls' rows; a 5-pixel sliver of the platform left of
    the screen. *Choice:* the original game never scrolls this level across, its sides are not
    level: margins empty (the walls stop at the 4:3 edges, as the layout's screen 0 left of them
    says); the platform is the boss's picture, never extended. *Fixes:* in a level two screens wide
    (2, 6, 7) only the camera's screen column is decoded, and a row whose x scroll is not the
    camera's (`ring & $FF` against `$FD`) is a boss's layer, margins empty; the sliver by
    `clips_empty_rows`. *Check:* the replay every 25 frames (25-700): both margins empty, the tank
    and platform inside the 4:3 picture; mv10 frame 119: the right margin empty.
  * *mv12, level 3's fortress wall, notes at 386 and 495 ("drawing problem on this boss", "again
    a margins and boss problem").* A copy of the right cannon (drawn by the game in the
    nametables) 256 pixels to the left, a checker of wrong tiles in both margins at the floor's
    height. Causes: bank 6 `level_3_run_tile_routine`, screen `$0E`: `SCREEN_SCROLL_TYPE` 1 (the
    scroll waits for the wall, horizontal mirroring), the background's CHR banks `$12`/`$14` and
    the fight's palettes, the level's bottom bank given back at `$0E02` once the wall falls
    (`X_TILE_ROUTINE` `$8C` 3 meanwhile). The rows of the cannons did not match (`IRQ_TYPE` 0, not
    a boss's set) and were handed back: the core showed the nametables, a 256-pixel ring with that
    mirroring, so the cannon again; the floor's rows showed the level's other screens (the jungle
    behind, the rocks of `$0D` past the wall) drawn with the fight's tiles. *Fix:* level 3 (the one
    level one screen high) with `SCREEN_SCROLL_TYPE` not 0 or `X_TILE_ROUTINE` 3: margins empty.
    *Check:* the replay every 50 frames (50-1299): before the wall (frame 280) the rocks of `$0D`
    in the right margin, during the fight nothing in either margin, the cannon only at the 4:3
    edge as in the original (frame 495); after it (1165-1200) the rocks again, grey as the original
    draws them coming in at its edge.
  * *Other bosses.* Level 5's Krypto-Crustacean (`lv5end`, Right and fire, 1600 frames, scanline
    set 11): the floor on the left, nothing past the arena on the right (before: two rows of wrong
    tiles of `$11`), nothing at the boss's rows. Levels 4, 6, 7 and 8's bosses not reached by the
    scripted runs (8000 frames of Up or Right with fire and jumps from the levels' states); the
    rules cover them by their data: 6 and 7 are two screens wide (one column), 4's and 8's arenas
    are on the layout's last screens (nothing right of them), their IRQ sets in the boss list.
  * *Normal play*: levels 1 to 8 from their states (400 frames, fire, Up or Right): the margins
    continuous, no wrong tile (level 4's start the level in the right margin, the one-screen levels'
    sides empty).
  * *Margin 0.* The core's change runs only with a margin (`decode_margins` returns before it at
    margin 0) and the pack is unchanged. Level 1's state, 3000 frames of scripted play (Right,
    fire, jumps), every option off: the RAM at margin 0 and at margin 128 equal on every frame; both
    against `--no-builtin-patches` differ from frame 1 in the random number `$23` only (the
    harness's known difference, section 7 mv4), the plays parting at frame 314. Core tests: 269
    passed.

---

## 8. Limits

* Margins of 248 pixels at most. The enemies live 128 pixels past the screen at most: one further
  out is removed (its sprite with it) though the background goes on.
* A part of a multi-slot enemy awake in a margin still decides from its 8-bit x (its position is
  its maker's); a player farther from an awake margin enemy than the screen's 256 pixels is seen at
  the screen's edge (the right side, a flatter aim).
* An enemy outside the original screen never touches the players (they never leave it); with the
  shots kept to 4:3 nothing touches it there.
* With `margin_enemies` turned off during play, an overclock set by it is cleared by Zaxnes; the
  margin asked for stays the reset's 248 (the extension gives the host's when less).
* A sleeper of a kind not yet seen awake in the level and not seeded shows nothing until one of its
  kind has drawn a frame (none in the measured runs of levels 1, 3, 4 and 8).
* A record is made again by the game's spawn: its first frame runs on the screen's edge, as the
  original makes that entry.
* Pits and crushing walls still kill with "Invincible" (they go through `kill_player`, not the
  touch).
* The overclock removes lag frames, so a replay of the original's inputs may drift.
* The bosses drawn in the nametables (level 1's helicopter and the others with a scanline split)
  are cut at the 4:3 edges: the margins are empty at their rows (the original shows nothing past
  the screen); on a boss's screen nothing right of the arena (level 1's floor ends at the right
  edge), level 2's sides and level 3's fortress wall empty. Level 4's elevator and level 8's
  stomping ceiling, when a row is not the level's, still show the captured nametables (not
  checked). Levels 4, 6, 7 and 8's bosses not reached in the checks.
* The margins draw the level's other screens with the CHR banks and palettes in place: once level
  3's fortress wall falls, the jungle behind it keeps the fight's top bank (`$12`) in the left
  margin until it scrolls out (128 pixels).
* Not checked: level 5's smooth y (the scripted play did not move the player there; levels 2, 6 and
  7 checked), two players, every boss's screen with the enemies of the margins, the hardware look of
  the grey tint (the extension's flag is write-only; seen in the probe's pictures), the ports' later
  levels (their first level only).

---

## 9. The ports

The places were found by the code, not by the addresses: each 8 KiB bank of the build aligned with
the USA's (`probes/port.py`, `difflib` on the bank's bytes), then each place of the fixed bank, where
the routines move by small steps, checked by the routine it is in (`probes/port2.py`, `dump.py`): the
caller's operand naming the routine (the NMI's `JSR exe_game_routine`, the logic's calls of the shots
and the generator, whose order differs in Probotector II), the routine's own bytes. A place whose
bytes differ only by a moved operand is given with the build's bytes (`PROBOTECTOR_PLACES`,
`JAPAN_PLACES` in `tools/build.py`); the routines the hack calls take the build's addresses in
`src/wide.s` (`-D PROBOTECTOR`, `-D JAPAN`). The RAM is the same in the three builds (the code around
every place equal but for its operands to code).

| Place | USA | Probotector II | Super Contra |
|---|---|---|---|
| NMI's logic call | `$FBBC` | `$FC04` | `$FB80` |
| NMI's sprites call (`smooth_scroll`) | `$FBBF` | `$FC07` | `$FB83` |
| `exe_game_routine` (`no_slowdown`) | `$E3B9` | `$E431` | `$E3B9` |
| the shots' call | `$E914` | `$E999` | `$E927` |
| the generator's call | `$E91A` | `$E99F` | `$E92D` |
| `initialize_enemy`, the slot search | `$F742`, `$F713` | `$F782`, `$F753` | `$F706`, `$F6D7` |
| `kill_player_x` (`invincible`) | `$F6AC` | `$F6EC` (after its testing flag's `LDA $07FF / BMI`) | `$F670` |
| the level select | `$E4AE` | `$E526` | `$E4BC` |
| `load_bank_6_...sprites`, the shots, the generator | `$FE17`, `$FE4D`, `$FE2D` | `$FE65`, `$FE9B`, `$FE7B` | `$FDDB`, `$FE11`, `$FDF1` |
| `clear_enemy`, `find_next_enemy_slot` | `$F74E`, `$F711` | `$F78E`, `$F751` | `$F712`, `$F6D5` |
| bank 3 `get_bg_collision`'s hook | `$BAFA` | `$BB15` | `$BAEC` |
| bank 4 the list (`$9150`, `$9257`, `$911E`, `$91D5`, `$9229`, `$925C`) | as listed | each `+6` | as the USA's |
| `level_graphic_bank_tbl` (the decoder) | `$FF07` | `$FF55` | `$FECB` |
| bank 0 set_level_scroll_screen's draw test, prep_y_scroll_write's tiles | `$9CC8`, `$EE43` | `$9CB4`, `$EECD` | `$9C9A`, `$EE56` |
| update_nametable_supertile, bank 3 update_nametable_for_pos's sum | ``, `` | ``, `` | ``, `` |
| the reset vector's game (past CLD / SEI) | `` | `` | `` |
| the idle loop | `$FB5C`-`$FB66` | `$FB9F`-`$FBA9` | `$FB20`-`$FB2A` |

Banks 0, 3 (but the background lookup), 6 and the others the hack uses are where the USA's are in
both builds.

### A. `src/wide.s`

```asm
; Super C (USA): the widescreen hack (Zaxnes, a hack pack).
;
; The code is assembled for $2000, the zone fantome: Zaxnes shows it to instruction fetches only
; from power-on, the extension unlocked; the game's data reads there still reach the PPU, so the
; code reads no data of its own (its variables and tables are in the extension's RAM, at
; $3000-$3FFF for its own instructions: widescreen MMC5). The game reaches it through hooks in its
; own code (tools/build.py), each checked by Zaxnes against the bytes it replaces. The addresses
; are those of vermiceli's disassembly (disasm/vermiceli), rebuilt with its labels.
;
; The background of the margins is the core's decoder's (zax-nes wide_decode/superc.rs): the
; level's screens and super-tiles read from PRG-ROM through the layout grid, as the game's own
; draw routines read them.
;
; The objects (the game's engine is Contra's: an enemy's x is a screen x of 8 bits):
;
;  * the game keeps an enemy's x as a screen x of 8 bits (ENEMY_X_POS $053C + slot, 14 slots),
;    moved by its speed and by the scroll each frame (bank 3 update_enemy_pos $A6B7 and
;    apply_x_velocity $A6ED), and removes it below x 6 (and past 255, which wraps to 0-5): the
;    hack follows each enemy's 16-bit screen x (PL/PH), the nearest value to the last one with the
;    game's low byte, and removes it past the wide view's edges instead;
;  * the level's list makes an enemy when the scroll reaches its 16-pixel column, at the screen's
;    right edge (bank 4 create_screen_enemies $9148): the hack reads the list as far ahead as the
;    margin, each column once (every column passed since its last read), the enemy made at its
;    true place in the right margin; with margin_freeze it sleeps there (drawn, its first frame
;    run, not moved but by the scroll) until it reaches the original screen, in grey with
;    margin_freeze_tint. An entry the hack could not make (no slot, or not in the vertical window
;    then) is made by the game at its own column, as the original does;
;  * the soldiers the generator runs in from the screen's edges (bank 0 enemy_gen_routine $9401)
;    come from the wide view's edges (margin_edge_spawns), the ground found there;
;  * an enemy's look at the background (bank 3 get_bg_collision $BAC0, the collision map of the
;    two nametables) reads the half of the ring its 16-bit x falls in;
;  * an enemy outside the original screen touches neither the players (they never leave it) nor
;    their shots kept to 4:3; with the option superc_attacks_4_3 off the shots fly on into the
;    margins and their touch of an enemy is tested with 16-bit distances;
;  * the sprites of every object get the high byte of their 16-bit x, and those that no longer fit
;    in the console's 64 go to the extension's second page.
;
; With a margin of 0, or the option margin_enemies off, every routine does what the code it
; replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; how far left of x = 0 the background shows
WIDE_RIGHT      = EXT + $005    ; and right of x = 255
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 2 second page, bit 5 per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_SPRPAGE    = EXT + $00C    ; W: the sprite page being built (its high bytes cleared)
WIDE_OPTIONS2   = EXT + $01D    ; R: bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: enemies in the margins
OPT_FREEZE      = $20           ; bit 5: the list's enemies made in a margin sleep there
OPT_TINT        = $40           ; bit 6: the sleeping enemies in grey
OPT_ATTACKS_4_3 = $80           ; bit 7: the players' shots kept to the original screen
OPT2_EDGE       = $01           ; bit 8: the soldiers run in from the wide view's edges
OPT2_RESERVE    = $02           ; bit 9: extra slots for the margins' enemies (the reserve)
OPT2_SLOTLESS   = $04           ; bit 10: an asleep enemy waits as a picture, taking no slot

MAX_MARGIN      = 248
MAX_ENEMIES     = 128           ; the most the enemies live in: the collision map holds the two
                                ; nametables, 512 pixels around the screen
RESERVE_FREE    = 2             ; the slots a margin enemy leaves free for the game's own
SLOTS           = 14
.ifndef OVERCLOCK_NONE
OVERCLOCK_NONE  = 130           ; the component on, no enemy in the margins
.endif
.ifndef OVERCLOCK_LINES
.ifdef PROBOTECTOR
OVERCLOCK_LINES = 230           ; the margins' enemies (Probotector II: its frames for the 50 Hz
                                ; speed do more, 205 lags at levels 3 and 8)
.else
OVERCLOCK_LINES = 205           ; the margins' enemies
.endif
.endif
.ifndef OVERCLOCK_SHOTS
OVERCLOCK_SHOTS = 250           ; and the players' shots off 4:3
.endif
DRAW_SLACK      = 32            ; the game's columns drawn MOBJ - DRAW_SLACK ahead (wide_draw_ahead)
DRAW_LEFT       = 208           ; the left soldiers pushed min(M, DRAW_LEFT - MOBJ) (wide_gen_pick)
LEAD_COLUMNS    = 2             ; the list's columns read a frame at most

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites)
WV_MOBJ         = EXT + $201    ; the margin the enemies live in (0: the original's edges)
WV_MEDGE        = EXT + $202    ; how far past the edges the soldiers come from
WV_FREEZE_ON    = EXT + $203
WV_TINT_ON      = EXT + $204
WV_CTX          = EXT + $205    ; the background lookups' place: 0 the game's, 1 an enemy's
                                ; routine ($10), 2 the generator's soldier, 3 a shot (X)
WV_MSHOT        = EXT + $206    ; the margin the players' shots live in (0: kept to 4:3)
WV_T0           = EXT + $207
WV_T1           = EXT + $208
WV_T2           = EXT + $209
WV_X            = EXT + $20A
WV_Y            = EXT + $20B
WV_A            = EXT + $20C
WV_OL           = EXT + $20D    ; the 16-bit screen x of the object being drawn
WV_OH           = EXT + $20E
WV_TINT         = EXT + $20F    ; 1: its sprites in grey
WV_P2           = EXT + $210    ; the second page's next entry (4 n)
WV_P2LAST       = EXT + $211    ; the entries it held last frame
WV_NSPR         = EXT + $212    ; the console sprites placed this frame
WV_K0           = EXT + $213    ; 0 until counted from the OAM place
WV_PAGE2        = EXT + $214    ; non-zero: this sprite goes to the second page
WV_HI           = EXT + $215    ; this sprite's high byte
WV_GENL         = EXT + $216    ; the generator's x, 16-bit
WV_GENH         = EXT + $217
WV_NEXTL        = EXT + $218    ; the list's next column to read (16 pixels), 16-bit
WV_NEXTH        = EXT + $219
WV_OWN          = EXT + $21A    ; non-zero: the hack makes the list's entry
WV_SHOTS_OUT    = EXT + $21B    ; non-zero: a shot is outside the original screen this frame
WV_RESERVE_ON   = EXT + $21C
WV_SLOTLESS_ON  = EXT + $21D
WV_MAGIC        = EXT + $21E
MAGIC           = $5C
WV_COLL         = EXT + $21F    ; the column being read: 16-bit
WV_COLH         = EXT + $220
WV_TGTL         = EXT + $221    ; the last column the lead reaches
WV_TGTH         = EXT + $222
WV_GAMEL        = EXT + $223    ; the game's own column
WV_GAMEH        = EXT + $224
WV_MADEN        = EXT + $225    ; the made list's next entry
WV_FREE         = EXT + $226    ; free slots counted
WV_ROW          = EXT + $227    ; the list's row being read: 0 or 1
WV_ONLY         = EXT + $228    ; the game's $02: 2 when one row only
WV_SCR          = EXT + $229    ; the screen being read
WV_CAPN         = EXT + $22A    ; non-zero: a slot waits to be put in the records
WV_LEVEL        = EXT + $22B    ; the level the made list is of
WV_EL           = EXT + $22C    ; an enemy's 16-bit x for the moved touch
WV_EH           = EXT + $22D
WV_WAIT         = EXT + $22E    ; non-zero: the read stops at this column (slots short)
WV_RN           = EXT + $22F    ; the record being drawn
WV_ST0          = EXT + $230    ; the smooth scrolling's scratch
WV_ST1          = EXT + $231
WV_FY           = EXT + $232    ; Y kept by the slot search
WV_NEWN         = EXT + $233    ; the enemies made since it was cleared
WV_HORIZ        = EXT + $234    ; non-zero while the level scrolls across
WV_LASTF        = EXT + $235    ; the frame counter at the last frame's settings
WV_PREVMOBJ     = EXT + $236    ; the enemies' margin of the last frame
WV_ANYSHOT      = EXT + $237    ; non-zero: a player's shot is live (enemy loop)
WV_SHIFTED      = EXT + $238    ; non-zero during an enemy's frame moved by S
WV_SL           = EXT + $239    ; S, 16-bit
WV_SH           = EXT + $23A
WV_SP           = EXT + $23B    ; + player: its x before the move (2)
WV_SNEWN        = EXT + $23D    ; the slots made in the moved frame (WV_SNEW, 4)
WV_SNEW         = EXT + $23E
WV_GLIST        = EXT + $242    ; non-zero while the game's own read of the list makes its enemies
PARK            = EXT + $700    ; + shot: the collision code of a shot parked (outside the screen)
BMOV            = EXT + $710    ; + shot: non-zero while it is moved for a margin enemy's touch

PL              = EXT + $500    ; + slot: an enemy's 16-bit screen x
PH              = EXT + $510
DORM            = EXT + $520    ; + slot: non-zero while it sleeps in a margin
BL              = EXT + $530    ; + shot: a player's shot's 16-bit screen x
BH              = EXT + $540
OBJH            = EXT + $550    ; + object 0-7: the high byte of the shot drawn there
CAP             = EXT + $558    ; + slot: 1 asleep picture, 2 reserve, once its first frame ran
BSAVE           = EXT + $570    ; + shot: its x while a touch is moved
BSTATE          = EXT + $580    ; + shot: its state then
MADE_S          = EXT + $590    ; 32 entries: the screen of an entry the hack made
MADE_O          = EXT + $5B0    ; and its place in that screen's list
RS_USED         = EXT + $5D0    ; + record: 0 free, 1 asleep picture, 2 reserve
SLOT_MADE       = EXT + $5E0    ; + slot: its entry in the made list, $FF none
FLAGS           = EXT + $5F0    ; + slot: FL_SEEN on the original screen once, FL_PART made by
                                ; another enemy's frame, FL_PARTS it made one
FL_SEEN         = $01
FL_PART         = $02
FL_PARTS        = $04
FL_TRACK        = $08               ; a part that follows its maker (not a projectile)
FL_GAME         = $10               ; the original has it (the game's own read made it, or passed
                                    ; its entry the hack made), right of the screen still: kept at a
                                    ; change of the margin, never a victim (owner's movie mv4)
RS              = EXT + $600    ; the records' fields, 16 each (below)
RECORDS         = 16

; The game (vermiceli's names).
OAM             = $0200
SPRITES         = $0500
SPRITE_X        = $0534
ENEMY_SPRITE    = $0508
ENEMY_Y         = $0522
ENEMY_X         = $053C
ENEMY_SATTR     = $0556
ENEMY_ROUTINE   = $0668
ENEMY_TYPE      = $06D8
CAPSULE         = $01           ; the flying capsule's enemy type
ENEMY_COLL      = $073A
BULLET_X        = $0588
BULLET_STATE    = $05A8
PLAYER_X        = $054C         ; PLAYER_SPRITE_X_POS (p1, p2)
BULLET_COLL     = $0638         ; PLAYER_BULLET_COLLISION_CODE: 0 no shot to test
SLOT            = $10           ; ENEMY_CURRENT_SLOT
GAME_ROUTINE    = $18           ; 4 in a game
LEVEL_ROUTINE   = $38           ; 3 in play
FRAME_COUNT     = $1B           ; counted by exe_game_routine, once a logic frame
CURRENT_LEVEL   = $50
SCROLL_TYPE     = $61           ; 0 horizontal, 1 vertical or overhead, 2 the boss screens
X_SPEED         = $62
X_SCREEN        = $63
Y_SPEED         = $72
Y_SCREEN        = $82
STOMP           = $85
DRAW_POINT      = $6B           ; X_SCROLL_DRAW_POINT: the scroll that starts the next column
SCREENS_DRAWN   = $6C           ; the screen of that point
LEVEL_WIDTH     = $89
Y_SCROLL        = $FC
X_SCROLL        = $FD
GFX_OFFSET      = $1E           ; GRAPHICS_BUFFER_OFFSET

; The game's routines: the USA build's (and the two World builds'), or moved in the fixed bank
; and bank 4 for Probotector II (-D PROBOTECTOR) and Super Contra (-D JAPAN), found there by their
; code (tools/build.py, BUILDS); the other banks' routines are where the USA's are.
.if .defined(PROBOTECTOR)
EXE_GAME        = $E431
SPRITES_LOAD    = $FE65
BULLETS_RUN     = $FE9B
GEN_RUN         = $FE7B
CLEAR_ENEMY     = $F78E
FIND_SLOT       = $F751
ENEMY_HOOK      = $F782
HORIZONTAL      = $91DB
SCREEN_ADDR     = $922F
CREATE_LIST     = $9262
CALC_SCREEN     = $9124
RESET_REST      = $FB0C
.elseif .defined(JAPAN)
EXE_GAME        = $E3B9
SPRITES_LOAD    = $FDDB
BULLETS_RUN     = $FE11
GEN_RUN         = $FDF1
CLEAR_ENEMY     = $F712
FIND_SLOT       = $F6D5
ENEMY_HOOK      = $F706
HORIZONTAL      = $91D5
SCREEN_ADDR     = $9229
CREATE_LIST     = $925C
CALC_SCREEN     = $911E
RESET_REST      = $FA90
.else
EXE_GAME        = $E3B9         ; exe_game_routine
SPRITES_LOAD    = $FE17         ; load_bank_6_load_sprites_to_oam_buffer
BULLETS_RUN     = $FE4D         ; load_banks_handle_player_bullets
GEN_RUN         = $FE2D         ; load_banks_enemy_gen_routine
CLEAR_ENEMY     = $F74E
FIND_SLOT       = $F711         ; find_next_enemy_slot: X a free slot (Z set), else $FF
ENEMY_HOOK      = $F742         ; where the group "enemies" puts its JSR (fixed bank)
HORIZONTAL      = $91D5         ; create_screen_enemies' horizontal level (bank 4)
SCREEN_ADDR     = $9229         ; get_enemy_screen_data_addr: ($0A) the list of screen $03
CREATE_LIST     = $925C         ; create_lvl_defined_enemy, past its first two instructions
CALC_SCREEN     = $911E         ; calc_screen_number (bank 4)
RESET_REST      = $FACC         ; reset_vector past its CLD / SEI
.endif
TEST_FG         = $A0E0         ; test_player_fg_collision (bank 3)
TEST_BULLETS    = $A196         ; test_player_bullet_collision
EXE_ENEMY       = $A255         ; exe_enemy_routine
REMOVE_ENEMY    = $A275
ENEMY_META      = $816B         ; load_enemy_metasprite_to_oam_buffer (bank 6)
META_NEXT       = $81CE         ; its next sprite
GEN_TABLE       = $9640         ; the generator's x table (bank 0)

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The reset (the vector at $FFFC points here; the widescreen's only hook outside its components):
; the game's CLD and SEI, the margin asked for (the most the decoder fills: the extension gives
; the host's when it is less), then the game's reset. Its wait for the vertical blank polls $2002
; every 7 cycles (BIT 4, BPL 3); this path takes 14 cycles more than the game's CLD and SEI (the
; stores 6, NOP 2, BIT 3, JMP 3): two polls exactly, the wait ends on the same cycle. No code of
; the widescreen runs each frame unless the component margin_enemies is on: the background of
; the margins is the decoder's, the extents as at power-on.
wide_boot:
    CLD
    SEI
    LDA     #MAX_MARGIN
    STA     WIDE_REQ
    NOP
    BIT     $00
    JMP     RESET_REST

; ---------------------------------------------------------------------------- ;
; The calls into the code's page 1 (resident: the first 2 KiB of the zone): the zone shows page 1
; at $2800-$2FFF for the call (`$500B` = `$C1`, the extension's data kept), then page 0 again.
ZONE            = EXT + $00B
ZONE_PAGE0      = $C0
ZONE_PAGE1      = $C1

wide_mode_change:
    JSR     wide_page1
    JSR     p1_mode_change
    JMP     wide_page0
wide_reset_tables:
    JSR     wide_page1
    JSR     p1_reset_tables
    JMP     wide_page0
wide_level_tables:
    JSR     wide_page1
    JSR     p1_level_tables
    JMP     wide_page0
wide_game_owns:
    JSR     wide_page1
    JSR     p1_game_owns
    JMP     wide_page0
wide_options:
    JSR     wide_page1
    JSR     p1_options
    JMP     wide_page0
wide_mark:
    JSR     wide_page1
    JSR     p1_mark
    JMP     wide_page0
wide_page1:
    LDA     #ZONE_PAGE1
    STA     ZONE
    RTS
wide_page0:
    LDA     #ZONE_PAGE0
    STA     ZONE
    RTS

; Probotector II only (its IRQ handler's clear_pattern_tbls, $FFA0, in place of its last
; STA $8001 / RTS): MMC3's bank select ($8000) put back as the game's copy $25 says, as
; set_left_pattern_tbl_banks does. The scanline IRQ can land inside the NMI's bank switch
; ($FDC4-$FDD2, between STX $8000 and STA $8001); without this the switch then goes to a CHR
; register and the NMI runs the wrong bank (a black screen). The original's frames rarely reach
; the IRQ's line there; the component's longer frames do. Resident (an IRQ may come while page 1
; is shown); A kept.
.ifdef PROBOTECTOR
wide_irq_banks:
    STA     $8001
    PHA
    LDA     $25
    STA     $8000
    PLA
    RTS
.endif

; The frame's logic (the NMI's JSR exe_game_routine at $FBBC, component margin_enemies): the
; extension's settings first.
wide_frame:
    JSR     wide_settings
    JMP     EXE_GAME

; The settings: the margin, the extents, the layout, the overclock and the options; the tables
; set up the first time (power-on, or a state made without the hack).
wide_settings:
    LDA     WV_MAGIC
    CMP     #MAGIC
    BEQ     @set
    JSR     wide_reset_tables
    LDA     #MAGIC
    STA     WV_MAGIC
@set:
    LDA     #$00                        ; (a state saved inside the game's read of the list)
    STA     WV_GLIST
    LDA     SCROLL_TYPE                 ; the scroll's way: across (0) or up and down (1); a
    CMP     #$02                        ; boss's screen (2) keeps the way the level had
    BEQ     @way
    EOR     #$01
    AND     #$01
    STA     WV_HORIZ
@way:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN + 1
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    AND     #$F8
    STA     WV_M
    STA     WIDE_REQ
    LDX     #$00
    LDA     GAME_ROUTINE                ; the extents: the level's in a game (the decoder keeps
    CMP     #$04                        ; the rows that are not the level empty)
    BNE     @extents
    LDX     WV_M
@extents:
    STX     WIDE_LEFT
    STX     WIDE_RIGHT
    LDA     #$00
    STA     WV_MOBJ
    STA     WV_MEDGE
    CPX     #$00
    BEQ     @options
    LDA     WIDE_OPTIONS                ; the enemies in the margins: on, while the level scrolls
    AND     #OPT_ENEMIES                ; across (levels 1, 3, 4 and 8, the top of level 5; the
    BEQ     @options                    ; others go up or down one screen across)
    LDA     ENEMY_HOOK                  ; and the group "enemies" applied (its JSR in the
    CMP     #$20                        ; fixed bank's initialize_enemy)
    BNE     @options
    LDA     WV_HORIZ
    BEQ     @options
@horizontal:
    LDA     WV_M
    CMP     #MAX_ENEMIES + 1
    BCC     @enemies
    LDA     #MAX_ENEMIES
@enemies:
    STA     WV_MOBJ
    LDA     WIDE_OPTIONS2
    AND     #OPT2_EDGE
    BEQ     @options
    LDA     WV_MOBJ
    STA     WV_MEDGE
@options:
    JSR     wide_options                ; the options' flags (page 1)
    LDA     #$22                       ; sprites free of the extents, high bytes kept per page;
    STA     WIDE_LAYOUT                 ; the second page only on a frame that builds the sprites
    LDA     #OVERCLOCK_NONE             ; the component's lines: none in the margins (the climbing
    LDX     WV_MOBJ                     ; and overhead parts, margin 0), the margins' enemies, and
    BEQ     @clock                      ; with the shots off 4:3 (measured: tools/doc_body.md)
    LDA     #OVERCLOCK_LINES
    LDX     WV_MSHOT
    BEQ     @clock
    LDA     #OVERCLOCK_SHOTS
@clock:
    STA     WIDE_OVERCLOCK
    LDX     WV_LASTF                    ; a frame missed (the component was off) or the enemies'
    INX                                 ; margin changed: every enemy back on the original screen
    STX     WV_T0
    LDA     FRAME_COUNT
    STA     WV_LASTF
    CMP     WV_T0
    BNE     @mode
    LDA     WV_MOBJ
    CMP     WV_PREVMOBJ
    BEQ     @level
@mode:
    LDA     WV_MOBJ
    STA     WV_PREVMOBJ
    JSR     wide_mode_change
@level:
    LDA     CURRENT_LEVEL               ; a new level: the made list and the records emptied
    CMP     WV_LEVEL
    BEQ     @rts
    STA     WV_LEVEL
    JMP     wide_level_tables
@rts:
    RTS

; Enemy X ran awake: its kind's picture learned from its first drawn frame.
wide_seen_learn:
    LDA     ENEMY_SPRITE,x
    BEQ     @rts
    LDY     ENEMY_TYPE,x
    BMI     @rts
    LDA     SEEN_SPR,y
    BNE     @rts
    LDA     ENEMY_SPRITE,x
    STA     SEEN_SPR,y
    LDA     ENEMY_SATTR,x
    STA     SEEN_ATTR,y
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; An enemy's 16-bit screen x (slot X): the nearest value to PH:PL whose low byte is the game's x;
; with the enemies kept to the original screen, the game's x itself.
wide_unwrap:
    LDA     WV_MOBJ
    BEQ     @plain
    LDA     ENEMY_X,x
    SEC
    SBC     PL,x
    BEQ     @done
    BMI     @left
    LDA     ENEMY_X,x                   ; moved right: past 255 when the low byte went down
    CMP     PL,x
    BCS     @store
    INC     PH,x
    BNE     @store
@left:
    LDA     ENEMY_X,x                   ; moved left: past 0 when it went up
    CMP     PL,x
    BCC     @store
    DEC     PH,x
@store:
    LDA     ENEMY_X,x
    STA     PL,x
@done:
    RTS
@plain:
    STA     PH,x
    LDA     ENEMY_X,x
    STA     PL,x
    RTS

; Whether enemy X is past the wide view's edges: C set when it is (x < 6 - M or x >= 256 + M).
wide_out:
    LDA     PH,x
    BEQ     @screen
    BMI     @left
    CMP     #$01
    BNE     @out
    LDA     PL,x
    CMP     WV_MOBJ
    BCS     @out
@in:
    CLC
    RTS
@screen:
    LDA     PL,x
    CMP     #$06
    BCS     @in
    LDA     WV_MOBJ
    BNE     @in
    SEC
    RTS
@left:
    CMP     #$FF
    BNE     @out
    LDA     PL,x
    CLC
    ADC     WV_MOBJ
    BCC     @out
    CMP     #$06
    BCS     @in
@out:
    SEC
    RTS

; The movers' test of an enemy's x (bank 3 $A6C0 and $A702, in place of CMP #$06 / BCC remove):
; removed past the wide view's edges instead of below x 6. A the game's x, kept; C set when it
; stays, as the game's test leaves it.
wide_xcheck:
    STA     WV_A
    LDA     WV_MOBJ
    BNE     @wide
    LDA     WV_A
    CMP     #$06
    BCC     @remove
    RTS
@wide:
    JSR     wide_unwrap
    LDA     WV_SHIFTED                  ; a moved frame: its true x tested
    BEQ     @test
    CPX     SLOT
    BNE     @test
    LDA     PL,x
    PHA
    LDA     PH,x
    PHA
    JSR     wide_unshift
    JSR     wide_out
    PLA
    STA     PH,x
    PLA
    STA     PL,x
    LDA     WV_A                        ; the game's x of the moved frame kept
    STA     ENEMY_X,x
    BCS     @remove
    SEC
    RTS
@test:
    JSR     wide_out
    BCS     @remove
    LDA     WV_A
    SEC
    RTS
@remove:
    PLA                                 ; the mover's caller: the enemy removed, as the game's
    PLA                                 ; JMP remove_enemy
    JMP     REMOVE_ENEMY

; ---------------------------------------------------------------------------- ;
; The enemy loop (bank 3 $A22C, in place of LDX #$0D / STX $10; the game's $A22C-$A254 done
; here): each enemy's touch and frame, or its sleep in a margin; the touch only on the original
; screen (or by the shots in the margins).
wide_enemies:
    LDA     WV_MOBJ
    BNE     @wide
    LDX     #SLOTS - 1                  ; the game's loop
@plain:
    STX     SLOT
    LDA     ENEMY_SPRITE,x
    BEQ     @plain_run
    JSR     wide_touch_args
    JSR     TEST_FG
    LDX     SLOT
    JSR     TEST_BULLETS
    LDX     SLOT
@plain_run:
    JSR     EXE_ENEMY
    DEX
    BPL     @plain
    RTS
@wide:
    JSR     wide_records
    JSR     wide_park
    LDX     #SLOTS - 1
@loop:
    STX     SLOT
    JSR     wide_enemy
    LDX     SLOT
    DEX
    BPL     @loop
    JMP     wide_unpark

; The players' shots outside the original screen parked for the enemy loop (their collision code
; kept aside, 0 in the game's table): an enemy on the screen runs the game's own test of the
; shots, which then sees those on the screen only. WV_ANYSHOT: a shot is live (an enemy in a
; margin tests them, moved). Nothing with the shots kept to 4:3.
wide_park:
    LDA     #$00
    STA     WV_ANYSHOT
    LDX     #$0F
@loop:
    LDA     #$00
    STA     PARK,x
    LDA     WV_MSHOT
    BEQ     @next
    LDA     BULLET_COLL,x
    BEQ     @next
    STA     WV_ANYSHOT
    LDY     BH,x
    BEQ     @next
    STA     PARK,x
    LDA     #$00
    STA     BULLET_COLL,x
@next:
    DEX
    BPL     @loop
    RTS

wide_unpark:
    LDX     #$0F
@loop:
    LDA     PARK,x
    BEQ     @next
    STA     BULLET_COLL,x
    LDA     #$00
    STA     PARK,x
@next:
    DEX
    BPL     @loop
    RTS

; The touch's arguments, as the game's loop sets them: $06 y, $05 x, $07 the collision box.
wide_touch_args:
    LDA     ENEMY_Y,x
    STA     $06
    LDA     ENEMY_X,x
    STA     $05
    LDA     ENEMY_COLL,x
    STA     $07
    RTS

; One enemy's frame, X its slot.
wide_enemy:
    JSR     wide_unwrap
    LDA     PH,x                        ; on the original screen once: a victim the slot search
    BNE     @flags                      ; may take back past it (the game's own no longer right
    LDA     FLAGS,x                     ; of the screen)
    ORA     #FL_SEEN
    AND     #<~FL_GAME
    STA     FLAGS,x
@flags:
    LDA     DORM,x
    BEQ     @awake
    LDA     ENEMY_ROUTINE,x             ; its first frame runs (it sets the enemy up)
    CMP     #$02
    BCC     @awake
    LDA     PH,x
    BEQ     @wake
    JMP     wide_sleep
@wake:
    STA     DORM,x
@awake:
    LDA     ENEMY_SPRITE,x
    BEQ     @run
    LDA     PH,x                        ; outside the original screen: no touch, but by the
    BNE     @margin                     ; shots that fly there
    JSR     wide_touch_args
    LDA     #$01
    STA     WV_CTX
    JSR     TEST_FG
    LDX     SLOT
    JSR     TEST_BULLETS                ; the shots in the margins parked: the game's own test
    JMP     @touched
@margin:
    LDA     WV_ANYSHOT
    BEQ     @run
    LDA     #$01
    STA     WV_CTX
    JSR     wide_moved_touch
@touched:
    LDX     SLOT
@run:
    LDA     WV_MOBJ
    BEQ     @call
    LDY     ENEMY_ROUTINE,x             ; the flying capsule's first step (bank 3
    DEY                                 ; flying_capsule_routine_00) puts it at a place of the
    BNE     @shift                      ; screen (x 8, or 248 for the right to left path), whatever
    LDA     ENEMY_TYPE,x                ; x it was made at: its 16-bit x taken from mid-screen, so
    CMP     #CAPSULE                    ; that the new x is the screen's (from 256 it unwrapped to
    BNE     @shift                      ; 264, in the right margin, and the moved frame put it at
    TYA                                 ; 282: the owner's movie mv8, "it should appear further
    STA     PH,x                        ; back"); on the screen, it is never moved for its aim
    LDA     #$80
    STA     PL,x
@shift:
    JSR     wide_shift_on
    LDA     #$01
@call:
    STA     WV_CTX
    JSR     EXE_ENEMY
    LDA     #$00
    STA     WV_CTX
    LDX     SLOT
    JSR     wide_shift_off
    JSR     wide_seen_learn
    JMP     wide_unwrap

; ---------------------------------------------------------------------------- ;
; An awake enemy outside the original screen sees the players as from its true place (D22): for
; its frame, it and the players are moved by the same amount S (16-bit) so that the enemy is on
; the screen (x 16 on the left, 239 on the right) and every distance the game works out from
; the 8-bit x (player_enemy_x_dist, the facing tests, get_quadrant_aim_dir's aim) is the true one
; (a player farther than the screen allows is put at its edge: the side stays right). Its 16-bit
; x follows the moved frame during its routine (the movers' removal and the background lookups
; take S back); after it, it, the players and what it made (its bullets) are moved back. Not for
; an asleep enemy (not run), nor for a part of another enemy or an enemy with parts (their
; positions are each other's); a projectile (its bullet, grenade, blob) and its maker are.
wide_shift_on:
    LDA     #$00
    STA     WV_SHIFTED
    STA     WV_SNEWN
.ifdef NOSHIFT
    RTS                                 ; a test build: the 8-bit view of the original
.endif
    LDA     PH,x
    BEQ     @rts
    LDA     FLAGS,x                     ; not a part that follows its maker, nor its maker
    AND     #FL_TRACK | FL_PARTS
    BNE     @rts
    LDA     ENEMY_TYPE,x                ; nor a plain bullet (it never looks at the players)
    CMP     #$02
    BEQ     @rts
    CMP     #$0E
    BEQ     @rts
    LDY     #16                         ; the left margin: the enemy at 16
    LDA     PH,x
    BMI     @target
    LDY     #239                        ; the right margin: at 239
@target:
    TYA                                 ; S = target - x16
    SEC
    SBC     PL,x
    STA     WV_SL
    LDA     #$00
    SBC     PH,x
    STA     WV_SH
    TYA
    STA     ENEMY_X,x
    STA     PL,x
    LDA     #$00
    STA     PH,x
    LDY     #$01                        ; the players, clamped to the screen
@player:
    LDA     PLAYER_X,y
    STA     WV_SP,y
    CLC
    ADC     WV_SL
    STA     WV_T0
    LDA     #$00
    ADC     WV_SH
    BEQ     @store
    BMI     @low
    LDA     #$FF
    BNE     @clamped
@low:
    LDA     #$00
@clamped:
    STA     WV_T0
@store:
    LDA     WV_T0
    STA     PLAYER_X,y
    DEY
    BPL     @player
    LDA     #$01
    STA     WV_SHIFTED
@rts:
    RTS

; Its frame done: everything moved back by S. X the enemy's slot (SLOT).
wide_shift_off:
    LDA     WV_SHIFTED
    BEQ     @rts
    LDA     #$00
    STA     WV_SHIFTED
    LDY     #$01
@player:
    LDA     WV_SP,y
    STA     PLAYER_X,y
    DEY
    BPL     @player
    LDA     ENEMY_ROUTINE,x
    BEQ     @made
    JSR     wide_unwrap                 ; its 16-bit x in the moved frame, then the true one
    JSR     wide_unshift
@made:
    LDY     WV_SNEWN                    ; what it made, from the moved frame's x
@new:
    DEY
    BMI     @done
    STY     WV_Y
    LDX     WV_SNEW,y
    LDA     ENEMY_ROUTINE,x
    BEQ     @next
    LDA     ENEMY_X,x
    STA     PL,x
    LDA     #$00
    STA     PH,x
    JSR     wide_unshift
@next:
    LDY     WV_Y
    JMP     @new
@done:
    LDX     SLOT
@rts:
    RTS

; PH:PL,x (the moved frame) back to the true 16-bit x, the game's x its low byte.
wide_unshift:
    LDA     PL,x
    SEC
    SBC     WV_SL
    STA     PL,x
    STA     ENEMY_X,x
    LDA     PH,x
    SBC     WV_SH
    STA     PH,x
    RTS

; An enemy asleep in the right margin: not run, moved by the scroll only (across and down, as
; update_enemy_pos moves it), removed past the bottom or the wide view's left edge.
wide_sleep:
    SEC
    LDA     PL,x
    SBC     X_SPEED
    STA     PL,x
    STA     ENEMY_X,x
    LDA     PH,x
    SBC     #$00
    STA     PH,x
    LDA     ENEMY_Y,x
    SEC
    SBC     Y_SPEED
    STA     ENEMY_Y,x
    CMP     #$F0
    BCS     @remove
    JSR     wide_out
    BCC     @rts
@remove:
    JMP     REMOVE_ENEMY
@rts:
    RTS

; A new enemy (initialize_enemy $F742, in place of LDA #$01 / STA $0668,X): awake, at its maker's
; place (an enemy's frame making it) or on the original screen. A = 1 on return, Y kept.
wide_new:
    INC     WV_NEWN
    LDA     #$FF
    STA     SLOT_MADE,x
    LDA     #$00
    STA     DORM,x
    STA     CAP,x
    STA     FLAGS,x
    LDA     WV_CTX
    CMP     #$01
    BNE     @plain
    STY     WV_Y
    LDY     SLOT
    LDA     PL,y
    STA     PL,x
    LDA     PH,y
    STA     PH,x
    LDA     #FL_PART                    ; made by an enemy: never a victim of the slot search
    STA     FLAGS,x
    JSR     wide_launched                ; a projectile takes its maker's place at its birth only:
    BCS     @launched                   ; both stay alone (moved for their aim)
    LDA     FLAGS,y                     ; a part that follows its maker: neither moved, nor the
    ORA     #FL_PARTS                   ; maker a victim
    STA     FLAGS,y
    LDA     #FL_PART | FL_TRACK
    STA     FLAGS,x
@launched:
    LDA     WV_SHIFTED                  ; made in a moved frame: moved back after it
    BEQ     @own
    LDY     WV_SNEWN
    CPY     #$04
    BCS     @own
    TXA
    STA     WV_SNEW,y
    INC     WV_SNEWN
@own:
    LDY     WV_Y
    JMP     @done
@plain:
    LDA     WV_GLIST                    ; the game's own read of the list (create_lvl_defined_enemy
    BEQ     @screen                     ; at the scroll's x 8 of a column): x = column x 16 + 8 -
    LDA     #FL_GAME                    ; (the original's own: kept at a change of the margin)
    STA     FLAGS,x
    LDA     #$00                        ; X_SCROLL = 0, which is 256, the screen's right edge; from
    STA     PL,x                        ; $80 it unwrapped to 0, then its first move to 252 read
    LDA     #$01                        ; as -4: a whole screen left, in the left margin (drawn
    STA     PH,x                        ; in the sky, its soldiers looking at the wrong ground and
    BNE     @done                       ; running away, owner's movie mv3)
@screen:
    LDA     #$80
    STA     PL,x
    LDA     #$00
    STA     PH,x
@done:
    LDA     #$01
    STA     ENEMY_ROUTINE,x
    RTS

; C set when enemy X's type is a projectile: it copies its maker's place at its birth and then
; moves on its own (the bullets $02, $0E, the grenade $06, the mortar round $29, the overhead tank
; soldier's bullet $30, the turret's metal bullet $33, the robot spider's bullet $3A, Manooki's
; projectile $3C, the Wadder's red blob $46, the ceiling vent's bubbles $6B).
wide_launched:
    LDA     ENEMY_TYPE,x
    CMP     #$02
    BEQ     @yes
    CMP     #$0E
    BEQ     @yes
    CMP     #$06
    BEQ     @yes
    CMP     #$29
    BEQ     @yes
    CMP     #$30
    BEQ     @yes
    CMP     #$33
    BEQ     @yes
    CMP     #$3A
    BEQ     @yes
    CMP     #$3C
    BEQ     @yes
    CMP     #$46
    BEQ     @yes
    CMP     #$6B
    BEQ     @yes
    CLC
    RTS
@yes:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; An enemy drawn in the background (a wall cannon, a Wadder's mouth, a turret: its supertiles
; written to the nametables, update_nametable_supertile $F0A9 and update_nametable_for_pos bank 3
; $BC02, the x plus the scroll, the nametable half from that 8-bit sum's carry): in an enemy's
; frame, the write is made only where the original makes it, its true x on the original screen
; (S taken back in a moved frame); outside, nothing is written (the margins show the level's own
; tiles), as if it was done.
wide_nt_check:
    STA     WV_T0
    LDA     WV_CTX
    CMP     #$01
    BNE     @keep
    LDA     WV_SHIFTED
    BEQ     @plain
    LDA     WV_T0                       ; the moved frame: x - S
    SEC
    SBC     WV_SL
    STA     WV_T0
    LDA     #$00
    SBC     WV_SH
    BNE     @skip
    BEQ     @keep
@plain:
    STX     WV_X                        ; the nearest 16-bit x to the enemy's own
    LDX     SLOT
    LDA     PH,x
    STA     WV_T2
    LDA     WV_T0
    SEC
    SBC     PL,x
    BMI     @below
    LDA     WV_T0
    CMP     PL,x
    BCS     @high
    INC     WV_T2
    JMP     @high
@below:
    LDA     WV_T0
    CMP     PL,x
    BCC     @high
    DEC     WV_T2
@high:
    LDX     WV_X
    LDA     WV_T2
    BNE     @skip
@keep:
    LDA     WV_T0
    CLC
    RTS
@skip:
    SEC
    RTS

; $F0A9, in place of LDX $1E / CLC / ADC X_SCROLL.
wide_nt_supertile:
    JSR     wide_nt_check
    BCS     wide_nt_skip
    LDX     GFX_OFFSET
    CLC
    ADC     X_SCROLL
    RTS
; Nothing written: the routine's caller gets C clear (done).
wide_nt_skip:
    PLA
    PLA
    CLC
    RTS

; bank 3 $BC08, in place of CLC / ADC X_SCROLL (X the graphics buffer's offset, kept).
wide_nt_square:
    JSR     wide_nt_check
    BCS     wide_nt_skip
    CLC
    ADC     X_SCROLL
    RTS

; ---------------------------------------------------------------------------- ;
; A look at the background (bank 3 $BAFA, in place of LDA $04 / CLC / ADC $00 / STA $00 / BCC /
; INY: the test's x plus the scroll, the nametable to the right on its carry): in an enemy's
; frame, for the generator's soldier or for a shot, the half of the ring of two nametables the
; test's 16-bit x falls in (the nearest to the object's own 16-bit x). X kept, A = $00.
wide_bg:
    LDA     $00
    STA     WV_T0
    LDA     WV_CTX                      ; an enemy's frame moved by S: the true test x
    CMP     #$01
    BNE     @plain
    LDA     WV_SHIFTED
    BEQ     @plain
    JMP     wide_bg_shifted
@plain:
    LDA     WV_T0
    CLC
    ADC     $04
    STA     $00
    BCC     @ctx
    INY
@ctx:
    LDA     WV_CTX
    BEQ     @done
    STX     WV_X
    CMP     #$02
    BEQ     @gen
    CMP     #$03
    BEQ     @shot
    LDX     SLOT
    LDA     PL,x
    STA     WV_T1
    LDA     PH,x
    JMP     @centre
@gen:
    LDA     WV_GENL
    STA     WV_T1
    LDA     WV_GENH
    JMP     @centre
@shot:
    LDA     BL,x
    STA     WV_T1
    LDA     BH,x
@centre:
    STA     WV_T2                       ; the test's high byte: the object's, one more or less
    LDA     WV_T0                       ; as the test's x is past the object's by 128 or more
    SEC
    SBC     WV_T1
    BMI     @below
    LDA     WV_T0
    CMP     WV_T1
    BCS     @flip
    INC     WV_T2
    JMP     @flip
@below:
    LDA     WV_T0
    CMP     WV_T1
    BCC     @flip
    DEC     WV_T2
@flip:
    LDA     WV_T2
    LSR     A
    BCC     @back
    TYA
    EOR     #$01
    TAY
@back:
    LDX     WV_X
@done:
    LDA     $00
    RTS

; The look at the background of an enemy whose frame is moved by S: the test's true screen x
; (16-bit), its low byte plus the scroll for the collision map, the ring's half from its high
; byte and the carry. Y the nametable as the game set it before the sum; X kept, A = $00.
wide_bg_shifted:
    LDA     WV_T0
    SEC
    SBC     WV_SL
    STA     WV_T0
    LDA     #$00
    SBC     WV_SH
    STA     WV_T2
    LDA     WV_T0
    CLC
    ADC     $04
    STA     $00
    BCC     @half
    INY
@half:
    LDA     WV_T2
    LSR     A
    BCC     @done
    TYA
    EOR     #$01
    TAY
@done:
    LDA     $00
    RTS

; ---------------------------------------------------------------------------- ;
; The level's list read ahead (bank 4 $9150, in place of JSR $91D5, create_screen_enemies'
; horizontal level): the columns of the lead, then the game's own read, which makes at its column
; what the hack did not.
wide_spawn:
    LDA     WV_MOBJ
    BEQ     @game
    LDA     STOMP
    BNE     @game
    LDA     SCROLL_TYPE
    BNE     @game
    JSR     wide_records_move
    JSR     wide_lead
@game:
    LDA     #$00
    STA     WV_OWN
    LDA     WV_MOBJ                     ; the game's own read: its enemies are made at x 0, the
    STA     WV_GLIST                    ; screen's right edge plus one (wide_new)
    JSR     HORIZONTAL
    LDA     #$00
    STA     WV_GLIST
    RTS

; The game's next column of supertiles (bank 0 set_level_scroll_screen $9CC8, in place of its
; test of the camera against the draw point SCREENS_DRAWN:X_SCROLL_DRAW_POINT, $6C:$6B, the
; scroll's way across): the camera taken MOBJ - DRAW_SLACK ahead. The game draws a 32-pixel
; column when the camera reaches its point, 288 pixels past it, so the two nametables (512
; pixels) and their collision map BG_COLLISION_DATA hold the level from about -192 to +320 of the
; screen: a soldier in the right margin looked at the left margin's ground (in the walls, owner's
; movie mv3). Drawn ahead, they hold it from MOBJ - 224 to 256 + MOBJ (the column being drawn
; aside): the enemies' band on the right, the left's soldiers pushed less (wide_gen_pick). A
; the camera's screen (X_SCREEN), compared below the level's last screen already; C set: the
; column starts (the game's @set_x_draw_routine), clear: not yet. X, Y kept.
wide_draw_ahead:
    STA     WV_T1                       ; E = camera + lead (none under a stomping ceiling,
    LDA     STOMP                       ; whose tiles the game keeps right itself)
    BNE     @none
    LDA     WV_MOBJ
    SEC
    SBC     #DRAW_SLACK
    BCS     @lead
@none:
    LDA     #$00
@lead:
    CLC
    ADC     X_SCROLL
    STA     WV_T0
    LDA     WV_T1
    ADC     #$00
    CMP     SCREENS_DRAWN               ; the game's test, E for the camera: its screen against
    BEQ     @point                      ; SCREENS_DRAWN, its scroll against the draw point
    BCS     @rts
    LDA     SCREENS_DRAWN               ; behind: a draw only when nothing is drawn yet ($FF)
    ASL     A
    RTS
@point:
    LDA     WV_T0
    CMP     DRAW_POINT
@rts:
    RTS

; A row of the vertical scroll (prep_y_scroll_write $EE43, in place of LDA #$08 / BCC / LDA #$00:
; the tiles written past the screen's 32, 8 when the level scrolls across, C clear, else none):
; as far as the columns drawn ahead, 8 + (MOBJ - DRAW_SLACK) / 8 tiles, or the rows of those
; columns keep the other vertical screen's and show when they reach the screen. A the count.
wide_row_lead:
    LDA     #$00
    BCS     @rts
    LDA     WV_MOBJ
    SEC
    SBC     #DRAW_SLACK
    BCS     @lead
    LDA     #$00
@lead:
    LSR     A
    LSR     A
    LSR     A
    CLC
    ADC     #$08
@rts:
    RTS

; The lead: the columns from the hack's next one to the one the margin reaches (each a 16-pixel
; column of the list, the entry made when its x reaches the screen's edge plus the margin).
wide_lead:
    CLC                                 ; the game's own column: (camera + 248) / 16
    LDA     X_SCROLL
    ADC     #$F8
    STA     WV_GAMEL
    LDA     X_SCREEN
    ADC     #$00
    STA     WV_GAMEH
    LDA     WV_GAMEL                    ; the lead's: (camera + 248 + M) / 16
    CLC
    ADC     WV_MOBJ
    STA     WV_TGTL
    LDA     WV_GAMEH
    ADC     #$00
    STA     WV_TGTH
    LDX     #$04
@shift:
    LSR     WV_GAMEH
    ROR     WV_GAMEL
    LSR     WV_TGTH
    ROR     WV_TGTL
    DEX
    BNE     @shift
    LDA     WV_GAMEL                    ; the hack's next column at most the lead's + 1 and
    SEC                                 ; past the game's: else a new start (a level begun, a
    SBC     WV_NEXTL                    ; continue, the camera back or ahead), from the game's
    LDA     WV_GAMEH                    ; next one
    SBC     WV_NEXTH
    BPL     @restart                    ; the game's column >= the next: the game made those
    LDA     WV_TGTL
    CLC
    ADC     #$01
    STA     WV_T0
    LDA     WV_TGTH
    ADC     #$00
    STA     WV_T1
    LDA     WV_T0
    SEC
    SBC     WV_NEXTL
    LDA     WV_T1
    SBC     WV_NEXTH
    BPL     @columns
@restart:
    LDA     WV_GAMEL
    CLC
    ADC     #$01
    STA     WV_NEXTL
    LDA     WV_GAMEH
    ADC     #$00
    STA     WV_NEXTH
@columns:
    LDA     #LEAD_COLUMNS
    STA     WV_T2
@column:
    LDA     WV_TGTL                     ; while the next column is at most the lead's
    SEC
    SBC     WV_NEXTL
    LDA     WV_TGTH
    SBC     WV_NEXTH
    BMI     @done
    JSR     wide_column
    LDA     WV_WAIT                     ; slots short: the same column the next frame
    BNE     @done
    INC     WV_NEXTL
    BNE     @next
    INC     WV_NEXTH
@next:
    DEC     WV_T2
    BNE     @column
@done:
    RTS

; Column WV_NEXTL/H of the list: its screen across (column / 16) and its place (column & 15), in
; the screens of the camera's row and the row below, as the game reads them (calc_screen_number
; $911E, the vertical window of $01 and $02).
wide_column:
    LDA     #$00
    STA     WV_WAIT
    LDA     WV_NEXTL
    STA     WV_COLL
    LDA     WV_NEXTH
    STA     WV_COLH
    LDX     #$04
@shift:
    LSR     WV_COLH
    ROR     WV_COLL
    DEX
    BNE     @shift
    LDA     WV_COLH                     ; the screen across, inside the level
    BNE     @rts
    LDA     WV_COLL
    CMP     LEVEL_WIDTH
    BCS     @rts
    LDY     #$02                        ; the game's calc_screen_number: $00, $01, $02, $03
    JSR     CALC_SCREEN
    LDA     $02
    STA     WV_ONLY
    LDA     $03                         ; its screen less the camera's across, plus this one's
    SEC
    SBC     X_SCREEN
    CLC
    ADC     WV_COLL
    STA     WV_SCR
    LDA     #$00
    STA     WV_ROW
@row:
    LDA     WV_SCR
    STA     $03
    JSR     SCREEN_ADDR
    LDY     #$00
@entry:
    LDA     ($0A),y
    CMP     #$FF
    BEQ     @next_row
    CMP     $01                         ; the vertical window: the game's own test
    ROL     A
    EOR     WV_ROW
    LSR     A
    BCC     @skip
    LDA     ($0A),y
    AND     #$0F
    STA     WV_T0
    LDA     WV_NEXTL
    AND     #$0F
    CMP     WV_T0
    BNE     @skip
    INY                                 ; its type: the flying capsule is left to the game's own
    INY                                 ; read (its first step puts it at the screen's left edge,
    LDA     ($0A),y                     ; on the original's path; made 128 pixels early it flew
    DEY                                 ; in a screen early, owner's movie mv8)
    DEY
    CMP     #CAPSULE
    BEQ     @skip
    JSR     wide_make
    LDA     WV_WAIT
    BNE     @rts
@skip:
    INY
    INY
    INY
    BNE     @entry
@next_row:
    LDA     WV_ONLY                     ; the row below, unless the scroll shows only this one
    BNE     @rts
    LDA     WV_ROW
    BNE     @rts
    INC     WV_ROW
    LDA     WV_SCR
    CLC
    ADC     LEVEL_WIDTH
    STA     WV_SCR
    JMP     @row
@rts:
    RTS

; The entry at Y of screen WV_SCR's list ($0A) made by the hack, unless it already did; in the
; right margin while two slots stay free for the game's own, else it waits (or, with
; margin_reserve, is kept in the records once its first frame ran). Y kept.
wide_make:
    STY     WV_Y
    JSR     wide_is_made
    BCC     @new
    LDY     WV_Y
    RTS
@new:
    JSR     wide_free_slots             ; the free slots
    STA     WV_FREE
    BNE     @room
    JMP     @wait
@room:
    LDA     #$00                        ; what becomes of it once made
    STA     WV_T2
    LDA     WV_SLOTLESS_ON
    BEQ     @reserve
    LDA     WV_FREEZE_ON
    BEQ     @reserve
    LDA     #$01                        ; asleep, a picture taking no slot
    STA     WV_T2
    BNE     @make
@reserve:
    LDA     WV_FREE
    CMP     #RESERVE_FREE + 1
    BCS     @make
    LDA     WV_RESERVE_ON               ; slots short: kept in the records, or waits
    BEQ     @wait
    JSR     wide_record_room
    BCC     @wait
    LDA     #$02
    STA     WV_T2
@make:
    LDA     #$01
    STA     WV_OWN
    LDY     WV_Y
    LDA     ($0A),y                     ; the game's two instructions replaced at $9257
    STA     $0C
    INY
    JSR     CREATE_LIST
    LDA     #$00
    STA     WV_OWN
    BCC     @done                       ; no slot after all: the game's own column
    LDA     WV_MADEN
    STA     SLOT_MADE,x
    JSR     wide_mark
    LDA     WV_NEXTL                    ; its 16-bit x: (column x 16 + 8) - camera, the column's
    LSR     A                           ; pixel worked out first (the shifts' carries are not the
    LSR     A                           ; subtraction's borrow: a borrow lost put the enemy a whole
    LSR     A                           ; screen left, on the screen or behind the player, owner's
    LSR     A                           ; movie mv3)
    STA     WV_T1
    LDA     WV_NEXTH
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    ORA     WV_T1
    STA     WV_T1
    LDA     WV_NEXTL
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    ORA     #$08
    SEC
    SBC     X_SCROLL
    STA     PL,x
    LDA     WV_T1
    SBC     X_SCREEN
    STA     PH,x
    BEQ     @done                       ; on the screen: the game's own
    LDA     WV_FREEZE_ON
    STA     DORM,x
    LDA     WV_T2
    STA     CAP,x
    BEQ     @done
    INC     WV_CAPN
@done:
    LDY     WV_Y
    RTS
@wait:
    LDA     #$01
    STA     WV_WAIT
    LDY     WV_Y
    RTS

; Whether the entry at WV_Y of screen WV_SCR is in the made list: C set when it is (X its index).
wide_is_made:
    LDX     #$1F
@loop:
    LDA     MADE_S,x
    CMP     WV_SCR
    BNE     @next
    LDA     MADE_O,x
    CMP     WV_Y
    BEQ     @found
@next:
    DEX
    BPL     @loop
    CLC
    RTS
@found:
    SEC
    RTS

; The list's entry made by the game (create_lvl_defined_enemy $9257, in place of LDA ($0A),Y /
; STA $0C / INY): one the hack made already is passed over once (its mark taken off), as the
; game passes an entry it made: Y past it, C set, back to the game's loop.
wide_list_entry:
    LDA     WV_OWN
    BNE     @game
    LDA     $03
    STA     WV_SCR
    STY     WV_Y
    JSR     wide_is_made
    BCC     @game
    LDA     #$FF
    STA     MADE_S,x
    JSR     wide_game_owns              ; its enemy the original's from now on
    PLA
    PLA
    LDY     WV_Y
    INY
    INY
    INY
    SEC
    RTS
@game:
    LDA     ($0A),y
    STA     $0C
    INY
    RTS

; A free slot (find_next_enemy_slot_x_to_0 $F713, in place of its loop: X the highest slot): the
; game's search; none free, with the enemies in the margins, a margin's enemy gives its slot to the
; game's own (one past the left edge first, then one ahead on the right, its entry unmarked for
; the game to make at its column), never to the hack's read ahead. X the slot and Z set, else
; X = $FF and Z clear.
wide_find_slot:
    STX     WV_T1
@loop:
    LDA     ENEMY_ROUTINE,x
    BEQ     @found
    DEX
    BPL     @loop
    LDA     WV_MOBJ
    BEQ     @none
    LDA     WV_OWN
    BNE     @none
    LDA     #$FF                        ; the left margin's first, then the right's
    STA     WV_T2
@side:
    LDX     WV_T1
@victim:
    LDA     PH,x
    CMP     WV_T2
    BNE     @next
    LDA     FLAGS,x                     ; never a part, nor an enemy with parts, nor the game's own
    AND     #FL_PART | FL_PARTS | FL_GAME
    BNE     @next
    LDA     SLOT_MADE,x                 ; a list entry the game makes again, or one that has
    BPL     @made                       ; crossed the original screen (not a soldier the
    LDA     FLAGS,x                     ; generator pushed to the wide edge)
    AND     #FL_SEEN
    BEQ     @next
@made:
    LDA     WV_CTX                      ; never the enemy whose frame asks
    CMP     #$01
    BNE     @take
    CPX     SLOT
    BEQ     @next
@take:
    STY     WV_FY                       ; Y kept (the type the caller makes)
    LDY     SLOT_MADE,x
    BMI     @clear
    LDA     #$FF
    STA     MADE_S,y
@clear:
    STX     WV_T2
    JSR     CLEAR_ENEMY
    LDX     WV_T2
    LDY     WV_FY
    LDA     #$00
    STA     DORM,x
    STA     CAP,x
@found:
    RTS
@next:
    DEX
    BPL     @victim
    LDA     WV_T2
    CMP     #$01
    BEQ     @none
    LDA     #$01
    STA     WV_T2
    BNE     @side
@none:
    LDX     #$FF
    RTS

; ---------------------------------------------------------------------------- ;
; The records (margin_freeze_slotless, margin_reserve): enemies of the list made in a margin, their
; first frame run in the slot they were made in, then kept as a picture (their sprite, attributes,
; y and 16-bit x) with their list entry, the slot given back; moved by the scroll, drawn from there,
; taking no slot; made again by the game's own spawn of that entry (create_lvl_defined_enemy) when
; they reach the original screen (an asleep picture, woken) or, a reserve's, as soon as two slots
; stay free. One whose first frame made a part or a shot (their links name its slot) stays asleep
; in its slot.
RS_SCR          = RS            ; + record: the entry's screen
RS_OFF          = RS + $10      ; its place in that screen's list
RS_MADE         = RS + $20      ; its index in the made list
RS_PL           = RS + $30      ; its 16-bit x
RS_PH           = RS + $40
RS_Y            = RS + $50
RS_SPR          = RS + $60      ; its sprite and attributes after its first frame
RS_ATTR         = RS + $70
RS_TYPE         = RS + $80      ; its enemy type
SEEN_SPR        = EXT + $800    ; + type ($00-$7F): the kind's picture, the first sprite it drew (0: none known)
SEEN_ATTR       = EXT + $880    ; and its attributes

; Whether a record is free: C set when one is (Y it).
wide_record_room:
    LDY     #RECORDS - 1
@loop:
    LDA     RS_USED,y
    BEQ     @free
    DEY
    BPL     @loop
    CLC
    RTS
@free:
    SEC
    RTS

; The enemy loop's start (enemies in the margins): the slots waiting run their first frame and go
; to the records.
wide_records:
    LDA     WV_CAPN
    BEQ     @done
    LDA     #$00
    STA     WV_CAPN
    LDX     #SLOTS - 1
@cap:
    LDA     CAP,x
    BEQ     @next
    STX     SLOT
    JSR     wide_capture
    LDX     SLOT
    LDA     #$00
    STA     CAP,x
@next:
    DEX
    BPL     @cap
@done:
    RTS

; Slot X (SLOT) waiting: its first frame, then the record.
wide_capture:
    LDA     #$00
    STA     WV_NEWN
    LDA     ENEMY_ROUTINE,x             ; its first frame
    CMP     #$02
    BCS     @take
    LDA     #$01
    STA     WV_CTX
    JSR     EXE_ENEMY
    LDA     #$00
    STA     WV_CTX
    LDX     SLOT
    JSR     wide_unwrap
@take:
    LDA     WV_NEWN                     ; it made a part or a shot: it stays in its slot
    BNE     @clear
    LDA     ENEMY_ROUTINE,x             ; gone in its first frame
    BEQ     @clear
    LDA     PH,x                        ; still in a margin, its entry known, a record free
    BEQ     @clear
    LDA     SLOT_MADE,x
    BMI     @clear
    JSR     wide_record_room
    BCC     @clear
    LDA     CAP,x
    STA     RS_USED,y
    LDA     SLOT_MADE,x
    STA     RS_MADE,y
    STX     WV_X
    TAX
    LDA     MADE_S,x
    STA     RS_SCR,y
    LDA     MADE_O,x
    STA     RS_OFF,y
    LDX     WV_X
    LDA     PL,x
    STA     RS_PL,y
    LDA     PH,x
    STA     RS_PH,y
    LDA     ENEMY_Y,x
    STA     RS_Y,y
    LDA     ENEMY_SPRITE,x
    STA     RS_SPR,y
    LDA     ENEMY_SATTR,x
    STA     RS_ATTR,y
    LDA     ENEMY_TYPE,x
    STA     RS_TYPE,y
    LDA     #$00
    STA     DORM,x
    LDA     #$FF
    STA     SLOT_MADE,x
    JMP     CLEAR_ENEMY
@clear:
    RTS

; The records each frame (wide_spawn, the list's bank mapped): moved by the scroll, removed past
; the bottom or the wide view's left edge, made again at the original screen (or, a reserve's,
; when two slots stay free).
wide_records_move:
    LDY     #RECORDS - 1
@loop:
    LDA     RS_USED,y
    BEQ     @next
    SEC                                 ; moved by the scroll
    LDA     RS_PL,y
    SBC     X_SPEED
    STA     RS_PL,y
    LDA     RS_PH,y
    SBC     #$00
    STA     RS_PH,y
    LDA     RS_Y,y
    SEC
    SBC     Y_SPEED
    STA     RS_Y,y
    CMP     #$F0
    BCS     @drop
    LDA     RS_PH,y                     ; past the wide view's left edge: removed
    BPL     @placed
    LDA     RS_PL,y
    CLC
    ADC     WV_MOBJ
    BCC     @drop
@placed:
    LDA     RS_PH,y                     ; on the original screen: made again
    BEQ     @make
    LDA     RS_USED,y                   ; a reserve's: as soon as two slots stay free
    CMP     #$02
    BNE     @next
    JSR     wide_free_slots
    CMP     #RESERVE_FREE + 1
    BCC     @next
@make:
    JSR     wide_record_make
    BCS     @made
    LDA     RS_PH,y                     ; no slot: a reserve's waits; at the original screen
    BNE     @next                       ; its entry is the game's again
    LDX     RS_MADE,y
    LDA     #$FF
    STA     MADE_S,x
@made:
@drop:
    LDA     #$00
    STA     RS_USED,y
@next:
    DEY
    BPL     @loop
    RTS

; Record Y's entry made again by the game's spawn, at its place: C set when made. Y kept.
wide_record_make:
    STY     WV_RN
    LDA     RS_SCR,y
    STA     $03
    JSR     SCREEN_ADDR
    LDY     WV_RN
    LDA     RS_PH,y                     ; at the original screen it is the game's own spawn
    STA     WV_OWN                      ; (a margin's enemy may give way to it)
    LDA     RS_OFF,y
    TAY
    LDA     ($0A),y                     ; the game's two instructions replaced at $9257
    STA     $0C
    INY
    JSR     CREATE_LIST
    LDA     #$00
    STA     WV_OWN
    LDY     WV_RN
    BCC     @rts
    LDA     RS_PL,y
    STA     PL,x
    LDA     RS_PH,y
    STA     PH,x
    BEQ     @awake
    LDA     WV_FREEZE_ON
@awake:
    STA     DORM,x
    LDA     RS_MADE,y
    STA     SLOT_MADE,x
    SEC
@rts:
    RTS
; The free slots in A. Y kept.
wide_free_slots:
    STY     WV_T1
    LDA     #$00
    STA     WV_T0
    LDX     #SLOTS - 1
@count:
    LDA     ENEMY_ROUTINE,x
    BNE     @taken
    INC     WV_T0
@taken:
    DEX
    BPL     @count
.ifdef FEW_SLOTS
    LDA     WV_T0                       ; (a test build: 9 slots fewer for the margins' choice)
    SEC
    SBC     #9
    BCS     :+
    LDA     #$00
:   STA     WV_T0
.endif
    LDY     WV_T1
    LDA     WV_T0
    RTS

; ---------------------------------------------------------------------------- ;
; The soldiers the generator runs in from the screen's edges (bank 0 enemy_gen_routine, called at
; $E91A in place of JSR $FE2D): their ground looked for and their x at the wide view's edges.
wide_gen_call:
    LDA     WV_MEDGE
    BEQ     @call
    LDA     #$02
@call:
    STA     WV_CTX
    JSR     GEN_RUN
    LDA     #$00
    STA     WV_CTX
    RTS

; The x tried (bank 0 $95BF, in place of LDA $9640,Y / STA $11): the game's edge, past it by the
; margin (left: x - M, right: x + M). A and $11 its low byte.
wide_gen_pick:
    LDA     GEN_TABLE,y
    STA     WV_GENL
    LDA     #$00
    STA     WV_GENH
    LDA     WV_MEDGE
    BEQ     @done
    LDA     WV_GENL
    BMI     @right
    LDA     #DRAW_LEFT                  ; the left: x - min(M, DRAW_LEFT - MOBJ), where the
    SEC                                 ; collision map still holds the level with the game's
    SBC     WV_MOBJ                     ; columns drawn ahead (wide_draw_ahead)
    CMP     WV_MEDGE
    BCC     @left
    LDA     WV_MEDGE
@left:
    STA     WV_T0
    LDA     WV_GENL
    SEC                                 ; x - that, its high byte from the borrow
    SBC     WV_T0                       ; ($08 - 8 = 0 stays on the screen's high byte 0)
    STA     WV_GENL
    LDA     #$00
    SBC     #$00
    STA     WV_GENH
    JMP     @done
@right:
    CLC                                 ; the right: x + M, its high byte from the carry
    ADC     WV_MEDGE
    STA     WV_GENL
    LDA     #$00
    ADC     #$00
    STA     WV_GENH
@done:
    LDA     WV_GENL
    STA     $11
    RTS

; Which edge (bank 0 $958E, in place of LDA $11 / BPL / INY): Y one more on the right.
wide_gen_side:
    JSR     wide_gen_right
    BCC     @left
    INY
@left:
    RTS

; C set when the soldier is on the right.
wide_gen_right:
    LDA     WV_GENH
    BEQ     @screen
    BMI     @no
    SEC
    RTS
@no:
    CLC
    RTS
@screen:
    LDA     $11
    CMP     #$80
    RTS

; The soldier placed (bank 0 $9517, in place of LDA $11 / STA $053C,X; the game's BMI next): its
; 16-bit x the one found; N set on the right.
wide_gen_place:
    LDA     $11
    STA     ENEMY_X,x
    STA     PL,x
    LDA     #$00
    STA     PH,x
    LDA     WV_MEDGE
    BEQ     @side
    LDA     WV_GENH
    STA     PH,x
@side:
    JSR     wide_gen_right
    LDA     #$00
    ROR     A
    RTS

; ---------------------------------------------------------------------------- ;
; The players' shots: their 16-bit screen x (BL/BH), with the option superc_attacks_4_3 off;
; else the game's x.
wide_shot_unwrap:
    LDA     WV_MSHOT
    BEQ     @plain
    LDA     BULLET_X,x
    SEC
    SBC     BL,x
    BEQ     @done
    BMI     @left
    LDA     BULLET_X,x
    CMP     BL,x
    BCS     @store
    INC     BH,x
    BNE     @store
@left:
    LDA     BULLET_X,x
    CMP     BL,x
    BCC     @store
    DEC     BH,x
@store:
    LDA     BULLET_X,x
    STA     BL,x
@done:
    RTS
@plain:
    STA     BH,x
    LDA     BULLET_X,x
    STA     BL,x
    RTS

; The shots' frame (at $E914, in place of JSR $FE4D): their background lookups from their 16-bit
; x, then each one's x brought up to date (a free one back on the screen) and whether one is in a
; margin.
wide_shots:
    LDA     WV_MSHOT
    BEQ     @call
    LDA     #$03
@call:
    STA     WV_CTX
    JSR     BULLETS_RUN
    LDA     #$00
    STA     WV_CTX
    STA     WV_SHOTS_OUT
    LDX     #$0F
@shot:
    LDA     BULLET_STATE,x
    BNE     @live
    LDA     #$80
    STA     BL,x
    LDA     #$00
    STA     BH,x
    BEQ     @next
@live:
    JSR     wide_shot_unwrap
    LDA     BH,x
    ORA     WV_SHOTS_OUT
    STA     WV_SHOTS_OUT
@next:
    DEX
    BPL     @shot
    RTS

; A shot's move (bank 0 $9227, in place of STA $0588,X / CMP #$08; the game's BCC removes it):
; C clear when it goes, past the wide view's edges instead of below x 8 (and past 255).
wide_shot_x:
    STA     BULLET_X,x
    STA     WV_A
    LDA     WV_MSHOT
    BNE     @wide
    LDA     WV_A
    CMP     #$08
    RTS
@wide:
    JSR     wide_shot_unwrap
    LDA     BH,x
    BEQ     @screen
    BMI     @left
    CMP     #$01                        ; right: x - 256 < M
    BNE     @out
    LDA     BL,x
    CMP     WV_MSHOT
    BCS     @out
@in:
    SEC
    RTS
@screen:
    LDA     BL,x
    CMP     #$08
    BCS     @in
    LDA     WV_MSHOT
    BNE     @in
@out:
    CLC
    RTS
@left:
    CMP     #$FF
    BNE     @out
    LDA     BL,x
    CLC
    ADC     WV_MSHOT
    BCC     @out
    CMP     #$08
    BCS     @in
    BCC     @out

; The shots drawn (bank 0 $91A5, in place of LDA $0588,X / STA $0534,Y): the high byte of their x
; kept for the drawing (object Y).
wide_shot_copy:
    LDA     BH,x
    STA     OBJH,y
    LDA     BULLET_X,x
    STA     SPRITE_X,y
    RTS

; An enemy's touch by the shots (the game's test_player_bullet_collision) for an enemy in a
; margin: the enemy put at x 128 and every live shot by as much (the parked ones made live for the
; test; one farther than 127 pixels put 128 away, which no collision box reaches), then put back
; and the parked ones parked again (a shot the touch used stays used); a shot the touch makes (the
; F weapon's flames) moved back too, parked when outside the screen. Free shot slots are skipped.
wide_moved_touch:
    LDX     SLOT
    JSR     wide_touch_args
    LDA     PL,x
    STA     WV_EL
    LDA     PH,x
    STA     WV_EH
    LDX     #$0F                        ; a live shot within 128 pixels, else nothing to test
@near_any:
    LDA     BULLET_COLL,x
    ORA     PARK,x
    BEQ     @far
    LDA     BL,x
    SEC
    SBC     WV_EL
    TAY
    LDA     BH,x
    SBC     WV_EH
    STA     WV_T1
    TYA
    CLC
    ADC     #$80
    LDA     WV_T1
    ADC     #$00
    BEQ     @test
@far:
    DEX
    BPL     @near_any
    LDX     SLOT
    RTS
@test:
    LDX     #$0F
@move:
    LDA     BULLET_STATE,x
    STA     BSTATE,x
    LDA     #$00
    STA     BMOV,x
    LDA     PARK,x
    BEQ     @live
    STA     BULLET_COLL,x
@live:
    LDA     BULLET_COLL,x
    BEQ     @skip
    INC     BMOV,x
    LDA     BULLET_X,x
    STA     BSAVE,x
    LDA     BL,x                        ; d = shot - enemy, 16-bit
    SEC
    SBC     WV_EL
    STA     WV_T0
    LDA     BH,x
    SBC     WV_EH
    STA     WV_T1
    LDA     WV_T0                       ; within -128..127 (d + 128 under 256): x 128 + d
    CLC
    ADC     #$80
    STA     WV_T0
    LDA     WV_T1
    ADC     #$00
    BEQ     @near
    LDA     #$00
    STA     WV_T0
@near:
    LDA     WV_T0
    STA     BULLET_X,x
@skip:
    DEX
    BPL     @move
    LDA     #$80
    STA     $05
    LDX     SLOT
    JSR     TEST_BULLETS
    LDX     #$0F
@back:
    LDA     BSTATE,x
    BNE     @existing
    LDA     BULLET_STATE,x
    BEQ     @next
    LDA     BULLET_X,x                  ; made during the touch: x + enemy - 128, 16-bit
    EOR     #$80
    STA     WV_T0
    CLC
    ADC     WV_EL
    STA     BL,x
    STA     BULLET_X,x
    LDA     #$00
    ADC     WV_EH
    STA     BH,x
    LDA     WV_T0
    BPL     @made
    DEC     BH,x
@made:
    LDA     BH,x                        ; outside the screen: parked with the others
    BEQ     @next
    LDA     BULLET_COLL,x
    STA     PARK,x
    LDA     #$00
    STA     BULLET_COLL,x
    JMP     @next
@existing:
    LDA     BMOV,x
    BEQ     @park
    LDA     BSAVE,x
    STA     BULLET_X,x
@park:
    LDA     PARK,x
    BEQ     @next
    LDA     BULLET_COLL,x
    STA     PARK,x
    LDA     #$00
    STA     BULLET_COLL,x
    LDA     PARK,x                      ; used up: a parked 0 is no shot to give back
@next:
    DEX
    BPL     @back
    LDX     SLOT
    RTS

; ---------------------------------------------------------------------------- ;
; The sprites (bank 6). The drawing's start ($80BE, in place of LDA $24 / CLC / ADC #$4C): the
; page declared (its high bytes cleared), the second page's last entries hidden, the count reset.
wide_draw_start:
    LDA     #$26                        ; the second page on: this frame builds the sprites
    STA     WIDE_LAYOUT
    LDA     #$02
    STA     WIDE_SPRPAGE
    LDA     #$00
    STA     WV_K0
    STA     WV_NSPR
    LDY     WV_P2LAST
    BEQ     @empty
    LDA     #$F4
@hide:
    DEY
    DEY
    DEY
    DEY
    STA     EXTRA_OAM,y
    BNE     @hide
@empty:
    LDA     WV_P2
    STA     WV_P2LAST
    LDA     #$00
    STA     WV_P2
    LDA     $24
    CLC
    ADC     #$4C
    RTS

; An object's x ($8141, in place of LDA $0534,Y / STA $02; Y the object 0-23, X the next OAM
; place): its 16-bit x and tint for its sprites; the console sprites placed so far counted at the
; first object (the OAM is filled 49 sprites apart: place p is sprite (p - start) / 4 x 17).
wide_obj:
    LDA     WV_K0
    BNE     @counted
    INC     WV_K0
    TXA
    SEC
    SBC     $24
    LSR     A
    LSR     A
    STA     WV_T0
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    CLC
    ADC     WV_T0
    AND     #$3F
    STA     WV_NSPR
@counted:
    LDA     #$00
    STA     WV_OH
    STA     WV_TINT
    CPY     #$08
    BCS     @enemy
    LDA     OBJH,y                      ; a shot
    STA     WV_OH
    JMP     @x
@enemy:
    CPY     #$08 + SLOTS
    BCS     @x
    STX     WV_X
    TYA
    SEC
    SBC     #$08
    TAX
    LDA     PH,x
    STA     WV_OH
    LDA     DORM,x
    BEQ     @awake
    LDA     WV_TINT_ON
    STA     WV_TINT
    LDA     ENEMY_SPRITE,x              ; asleep with nothing drawn yet: its kind's picture
    BNE     @awake
    STY     WV_Y
    LDY     ENEMY_TYPE,x
    BMI     @none
    LDA     SEEN_SPR,y
    BEQ     @none
    STA     WV_A
    LDA     SEEN_ATTR,y
    LDY     WV_Y
    LDX     WV_X
    JSR     wide_attr_args
    LDA     SPRITE_X,y
    STA     WV_OL
    STA     $02
    STY     $05
    LDA     WV_A
    JSR     ENEMY_META                  ; drawn here: the game's loop then skips its sprite 0
    LDY     $05
    LDA     SPRITE_X,y
    STA     $02
    RTS
@none:
    LDY     WV_Y
@awake:
    LDX     WV_X
@x:
    LDA     SPRITE_X,y
    STA     WV_OL
    STA     $02
    RTS

; A picture's attributes A as the game's loop sets them for load_enemy_metasprite: $00 without
; the background priority, $0B the recoil bit, $0A the flips.
wide_attr_args:
    PHA
    AND     #$3F
    STA     $00
    LSR     A
    LSR     A
    STA     $0B
    PLA
    AND     #$C0
    STA     $0A
    RTS

; A sprite's x ($81A0, in place of CLC / BPL / ADC $02 / BCC / [BPL path ADC $02 / BCC]; A its
; signed offset from the object's x; the hook's BCS skips it): placed when it shows within the
; wide view (the original screen with no margin); its page chosen.
wide_piece:
    STA     WV_T0
    LDA     #$00
    STA     WV_PAGE2
    LDA     WV_T0
    BPL     @plus
    LDA     #$FF
    BNE     @high
@plus:
    LDA     #$00
@high:
    STA     WV_T1                       ; the offset's high byte
    CLC
    LDA     WV_T0
    ADC     WV_OL
    STA     WV_T0
    LDA     WV_T1
    ADC     WV_OH
    STA     WV_HI
    JMP     wide_visible

; Whether the sprite at WV_HI:WV_T0 shows (within the wide view): on to wide_page when it does, C
; set when it does not.
wide_visible:
    LDA     WV_HI
    BEQ     @shown
    LDA     WV_M
    BEQ     @hidden
    LDA     WV_HI
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @hidden
    LDA     WV_T0
    CLC
    ADC     WV_M
    BCS     @shown
    BCC     @hidden
@right:
    LDA     WV_T0
    CMP     WV_M
    BCC     @shown
@hidden:
    SEC
    RTS
@shown:
    JMP     wide_page

; The page of the sprite placed (C clear, A its low byte): the second one when the console's 64
; are placed and the margin is on (no margin: the game's own, which writes over the first ones).
wide_page:
    LDA     WV_M
    BEQ     @console
    LDA     WV_NSPR
    CMP     #$40
    BCC     @console
    LDA     WV_P2
    CMP     #$FC + 1
    BCS     @full
    LDA     #$01
    STA     WV_PAGE2
@console:
    LDA     WV_T0
    CLC
    RTS
@full:
    SEC
    RTS

; A sprite's x, attributes and tile ($81A7, $81B1, $81B7, in place of STA $0203,X, STA $0202,X,
; STA $0201,X): to the page chosen; the x with its high byte and tint. Y kept.
wide_put3:
    STY     WV_Y
    LDY     WV_PAGE2
    BNE     @second
    STA     OAM + 3,x
    LDA     WV_HI
    STA     WIDE_SPRHI,x
    LDA     WV_TINT
    STA     WIDE_SPRHI + 1,x
    LDY     WV_Y
    RTS
@second:
    LDY     WV_P2
    STA     EXTRA_OAM + 3,y
    LDA     WV_HI
    STA     EXTRA_SPRHI,y
    LDA     WV_TINT
    STA     EXTRA_SPRHI + 1,y
    LDY     WV_Y
    RTS

wide_put2:
    STY     WV_Y
    LDY     WV_PAGE2
    BNE     @second
    STA     OAM + 2,x
    LDY     WV_Y
    RTS
@second:
    LDY     WV_P2
    STA     EXTRA_OAM + 2,y
    LDY     WV_Y
    RTS

wide_put1:
    STY     WV_Y
    LDY     WV_PAGE2
    BNE     @second
    STA     OAM + 1,x
    LDY     WV_Y
    RTS
@second:
    LDY     WV_P2
    STA     EXTRA_OAM + 1,y
    LDY     WV_Y
    RTS

; A sprite's y ($81C7, in place of STA $0200,X; C clear, the game's next place X + $C4 after):
; the console's counted; one of the second page there, its next entry, and the game's place kept
; (on to its next sprite, $81CE).
wide_put0:
    STY     WV_Y
    LDY     WV_PAGE2
    BNE     @second
    STA     OAM,x
    INC     WV_NSPR
    LDY     WV_Y
    CLC
    RTS
@second:
    LDY     WV_P2
    STA     EXTRA_OAM,y
    INY
    INY
    INY
    INY
    STY     WV_P2
    LDY     WV_Y
    PLA
    PLA
    JMP     META_NEXT

; A one-tile sprite ($81E7, in place of SEC / ROL / STA $0201,X ... TAX / RTS: tile A, at the
; object's x - 4 and y - 8): with no margin the game's own; else placed within the wide view, its
; page chosen.
wide_small:
    LDY     WV_M
    BNE     @wide
    SEC
    ROL     A
    STA     OAM + 1,x
    LDA     $00
    STA     OAM + 2,x
    LDA     $01
    SBC     #$08
    STA     OAM,x
    LDA     $02
    SBC     #$04
    STA     OAM + 3,x
    TXA
    CLC
    ADC     #$C4
    TAX
    RTS
@wide:
    SEC
    ROL     A
    STA     WV_A
    LDA     $01
    SBC     #$08
    STA     WV_T2
    LDA     WV_OL
    SBC     #$04
    STA     WV_T0
    LDA     WV_OH
    SBC     #$00
    STA     WV_HI
    LDA     #$00
    STA     WV_PAGE2
    JSR     wide_visible
    BCS     @rts
    LDA     WV_A
    JSR     wide_put1
    LDA     $00
    JSR     wide_put2
    LDA     WV_T0
    JSR     wide_put3
    LDA     WV_PAGE2
    BNE     @second
    LDA     WV_T2
    STA     OAM,x
    INC     WV_NSPR
    TXA
    CLC
    ADC     #$C4
    TAX
    RTS
@second:
    LDY     WV_P2
    LDA     WV_T2
    STA     EXTRA_OAM,y
    INY
    INY
    INY
    INY
    STY     WV_P2
@rts:
    RTS

; The objects' loop's end ($8155, in place of LDY $07 / LDA $0201,Y): the records' pictures drawn
; after the game's objects, as the loop draws an enemy; then the game's two instructions.
wide_records_draw:
    LDA     WV_MOBJ
    BEQ     @end
    LDY     #RECORDS - 1
@loop:
    LDA     RS_USED,y
    BEQ     @next
    STY     WV_RN
    LDA     RS_SPR,y
    BNE     @own
    LDA     RS_TYPE,y                   ; nothing drawn yet: its kind's picture
    BMI     @next
    TAY
    LDA     SEEN_SPR,y
    BEQ     @none
    STA     WV_T1
    LDA     SEEN_ATTR,y
    LDY     WV_RN
    JMP     @args
@none:
    LDY     WV_RN
    JMP     @next
@own:
    STA     WV_T1
    LDA     RS_ATTR,y
@args:
    JSR     wide_attr_args
    LDA     RS_Y,y
    STA     $01
    LDA     RS_PL,y
    STA     $02
    STA     WV_OL
    LDA     RS_PH,y
    STA     WV_OH
    LDA     WV_TINT_ON
    STA     WV_TINT
    LDA     WV_T1
    JSR     ENEMY_META
    LDY     WV_RN
@next:
    DEY
    BPL     @loop
@end:
    LDY     $07
    LDA     OAM + 1,y
    RTS

; ---------------------------------------------------------------------------- ;
; The aids, components of their own.

; Smooth scrolling (component smooth_scroll): the NMI's call of the sprites ($FBBF, in place of
; JSR $FE17), the frame's logic done: the camera the next picture is scrolled to (the next NMI
; writes $FD and $FC), in play only: across $63:$FD, down $82 screens of 240 lines plus $FC.
wide_smooth:
    LDA     GAME_ROUTINE
    CMP     #$04
    BNE     @none
    LDA     LEVEL_ROUTINE
    CMP     #$03
    BNE     @none
    LDA     SCROLL_TYPE
    CMP     #$02
    BEQ     @none
    LDA     X_SCROLL
    STA     REPORT + 1
    LDA     X_SCREEN
    STA     REPORT + 2
    LDA     Y_SCREEN                    ; y = $82 x 256 - $82 x 16 + $FC
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    STA     WV_ST0
    LDA     Y_SCREEN
    LSR     A
    LSR     A
    LSR     A
    LSR     A
    STA     WV_ST1
    LDA     #$00
    SEC
    SBC     WV_ST0
    STA     REPORT + 4
    LDA     Y_SCREEN
    SBC     WV_ST1
    STA     REPORT + 5
    LDA     REPORT + 4
    CLC
    ADC     Y_SCROLL
    STA     REPORT + 4
    LDA     REPORT + 5
    ADC     #$00
    STA     REPORT + 5
    LDA     #$05                        ; x and y
    STA     REPORT
    JMP     SPRITES_LOAD
@none:
    LDA     #$00
    STA     REPORT
    JMP     SPRITES_LOAD

; No slowdown (component no_slowdown): the game's logic's start (exe_game_routine $E3B9, in place
; of INC $1B / LDA $18; the game's CMP next), after the core's settings: nearly a frame more of CPU
; time (overclock 255), in place before the frame's work, so that a frame still running at the
; next line 240 (where the extension arms it) has it.
wide_clock:
    LDA     #$FF
    STA     WIDE_OVERCLOCK
    INC     $1B
    LDA     $18
    RTS

wide_end:

; ---------------------------------------------------------------------------- ;
; Page 1 of the code (file offset $2000, shown at $2800-$2FFF while `$500B` says page 1): the
; routines called once a level or on a change, through the resident calls above. They call
; nothing in page 0.
.segment "PAGE1"
.org $2800
; The enemies' margin changed (the level's scroll turned from across to up, the option or the
; margin changed, or the component was off for a while): an enemy outside the original screen
; is removed, its list entry given back to the game (which makes it at its own column), the
; records emptied the same way; every 16-bit x set again from the game's. The game's own
; (FL_GAME: its read made it, or passed its entry) stays, at the game's x: the original has it.
; (Level 1's end, owner's movie mv4: the helicopter core $21, a list entry that never moves,
; waits at the screen's right edge for the scroll to turn up, SCREEN_SCROLL_TYPE 1, then sets up
; the boss; removed here, the boss never came and the player was stuck.)
p1_mode_change:
    LDX     #SLOTS - 1
@slot:
    LDA     PH,x
    BEQ     @screen
    LDA     ENEMY_ROUTINE,x
    BEQ     @screen
    LDA     FLAGS,x
    AND     #FL_GAME
    BNE     @screen
    LDY     SLOT_MADE,x
    BMI     @gone
    LDA     #$FF
    STA     MADE_S,y
@gone:
    STX     WV_T1
    JSR     CLEAR_ENEMY
    LDX     WV_T1
@screen:
    LDA     ENEMY_X,x
    STA     PL,x
    LDA     #$00
    STA     PH,x
    STA     DORM,x
    STA     CAP,x
    LDA     #$FF
    STA     SLOT_MADE,x
    DEX
    BPL     @slot
    LDX     #$0F
@shot:
    LDA     BULLET_X,x
    STA     BL,x
    LDA     #$00
    STA     BH,x
    DEX
    BPL     @shot
    LDY     #RECORDS - 1
@record:
    LDA     RS_USED,y
    BEQ     @next
    LDA     RS_MADE,y
    TAX
    LDA     #$FF
    STA     MADE_S,x
    LDA     #$00
    STA     RS_USED,y
@next:
    DEY
    BPL     @record
    RTS

; The game's own read of the list passed an entry the hack made (wide_list_entry, X its index in
; the made list): where the original makes it now, at x 0 of the 8-bit screen (256). Its enemy,
; still in its slot, is the game's from now on (FL_GAME, its entry no longer the hack's); one
; still right of the screen (an enemy that does not follow the scroll: the helicopter core, made
; by the lead 128 pixels ahead at 384) is put where the original has it, at 256 (x 0), unless
; it has parts (their places are its). X, Y not kept.
p1_game_owns:
    STX     WV_T0
    LDX     #SLOTS - 1
@slot:
    LDA     ENEMY_ROUTINE,x
    BEQ     @next
    LDA     SLOT_MADE,x
    CMP     WV_T0
    BNE     @next
    LDA     #$FF
    STA     SLOT_MADE,x
    LDA     PH,x
    BEQ     @next
    BMI     @next
    LDA     FLAGS,x
    AND     #FL_PART | FL_PARTS
    BNE     @own
    LDA     #$00
    STA     ENEMY_X,x
    STA     PL,x
    LDA     #$01
    STA     PH,x
@own:
    LDA     FLAGS,x
    ORA     #FL_GAME
    STA     FLAGS,x
@next:
    DEX
    BPL     @slot
    RTS

; The options' flags of the frame (wide_settings, each frame): the players' shots' margin, the
; sleepers, their tint, the reserve, the slotless sleepers (moved here from wide_settings when
; FL_GAME filled page 0).
p1_options:
    LDA     WV_MOBJ                     ; the players' shots in the margins, unless kept to 4:3
    LDY     WIDE_OPTIONS
    BPL     @shots
    LDA     #$00
@shots:
    STA     WV_MSHOT
    LDA     WIDE_OPTIONS
    AND     #OPT_FREEZE
    STA     WV_FREEZE_ON
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    BEQ     @tint
    LDA     #$01
@tint:
    STA     WV_TINT_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_RESERVE
    STA     WV_RESERVE_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_SLOTLESS
    STA     WV_SLOTLESS_ON
    RTS

; Every enemy and shot on the original screen, awake; no record, nothing made yet.
p1_reset_tables:
    LDX     #$00                        ; the second sprite page: every entry hidden (y $F4)
    LDA     #$F4
@page:
    STA     EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE     @page
    STX     WV_P2LAST
    STX     WV_P2
    LDX     #$0F
@clear:
    LDA     #$80
    STA     PL,x
    STA     BL,x
    LDA     #$00
    STA     PH,x
    STA     BH,x
    STA     DORM,x
    STA     CAP,x
    STA     RS_USED,x
    LDA     #FL_SEEN
    STA     FLAGS,x
    DEX
    BPL     @clear
    LDA     #$FF
    STA     WV_LEVEL
p1_level_tables:
    LDX     #$1F
    LDA     #$FF
@made:
    STA     MADE_S,x
    DEX
    BPL     @made
    LDX     #RECORDS - 1
    LDA     #$00
    STA     WV_NEXTL
    STA     WV_NEXTH
    STA     WV_CAPN
@records:
    STA     RS_USED,x
    DEX
    BPL     @records
    JMP     p1_seen_seed

; The kinds' pictures, for a sleeper that has drawn nothing yet (its set up done, its sprite set
; by its next routine): emptied at each level, seeded with the first sprite and attributes each
; kind of the horizontal levels draws in the original (measured with the probes, the levels
; played from their start), then learned from every awake enemy's first drawn frame
; (wide_enemy). A kind that never draws a sprite (the generators, the enemies drawn in the
; background) stays without one, as the original shows it.
p1_seen_seed:
    LDX     #$7F
    LDA     #$00
@clear:
    STA     SEEN_SPR,x
    STA     SEEN_ATTR,x
    DEX
    BPL     @clear
    LDA     #$07                        ; flying capsule
    STA     SEEN_SPR + $01
    LDA     #$01
    STA     SEEN_ATTR + $01
    LDA     #$27                        ; grenade thrower
    STA     SEEN_SPR + $05
    LDA     #$01
    STA     SEEN_ATTR + $05
    LDA     #$26                        ; sandbag sniper
    STA     SEEN_SPR + $07
    LDA     #$41
    STA     SEEN_ATTR + $07
    LDA     #$25                        ; sniper
    STA     SEEN_SPR + $09
    LDA     #$41
    STA     SEEN_ATTR + $09
    LDA     #$5A                        ; hiding sniper
    STA     SEEN_SPR + $26
    LDA     #$01
    STA     SEEN_ATTR + $26
    LDA     #$A8                        ; red bubble
    STA     SEEN_SPR + $2A
    LDA     #$02
    STA     SEEN_ATTR + $2A
    LDA     #$43                        ; the soldier: by level
    STA     SEEN_ATTR + $03
    LDY     #$1B                        ; level 1 (and 4: its palette 3 unflipped)
    LDA     CURRENT_LEVEL
    CMP     #$02
    BNE     @not3
    LDY     #$1D                        ; level 3
@not3:
    CMP     #$03
    BNE     @not4
    LDX     #$03
    STX     SEEN_ATTR + $03
@not4:
    CMP     #$07
    BNE     @soldier
    LDY     #$31                        ; level 8's
@soldier:
    STY     SEEN_SPR + $03
    RTS


; The entry made, in the made list (the oldest replaced). X kept (page 1, through wide_mark: A not kept).
p1_mark:
    STX     WV_X
    LDX     WV_MADEN
    LDA     WV_SCR
    STA     MADE_S,x
    LDA     WV_Y
    STA     MADE_O,x
    INX
    TXA
    AND     #$1F
    STA     WV_MADEN
    LDX     WV_X
    RTS

p1_end:
```

### B. `tools/build.py`

```python
"""Builds the Super C (USA) widescreen hack pack.

Usage: python -I tools/build.py <Super C (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/superc.rs).

The addresses are those of vermiceli's disassembly (disasm/vermiceli), rebuilt with its labels.
Bank 3 is at $A000 while the enemies run (load_prg_bank_3_and_level_bank), bank 4 at $8000 while
the level's list is read, bank 6 while the sprites are drawn, bank 0 for the players' shots and
the generator.
"""

NAME = 'Super C (USA) widescreen'
SOURCE_CRC = 0x305B4E62         # Super C (USA), data without the header
# Probotector II: Return of the Evil Forces (Europe, PAL): the same code with its fixed banks'
# routines moved (+$40 to +$88) and bank 4's list by 6 bytes, bank 3's background lookup by $1B.
# Every place found by its code: the large banks by alignment with the USA's, each of the fixed
# bank's by the routine it is in (its callers' operands, the routine's own bytes). A place given
# with bytes: the game's there, its operands moved (the call of a moved routine).
PROBOTECTOR_PLACES = {
    0xFFFC: (0xFFFC, '0a fb'),
    0xFACC: 0xFB0C,
    0xFBBC: (0xFC04, '20 31 e4'),
    0xF742: 0xF782,
    0xF713: 0xF753,
    (3, 0xBAFA): (3, 0xBB15),
    (4, 0x9150): ((4, 0x9156), '20 db 91'),
    (4, 0x9257): (4, 0x925D),
    0xE91A: (0xE99F, '20 7b fe'),
    0xE914: (0xE999, '20 9b fe'),
    0xE3B9: 0xE431,
    0xFBBF: (0xFC07, '20 65 fe'),
    # kill_player_x: Probotector tests its testing flag $07FF first (LDA $07FF / BMI), then the NOP.
    0xF6AC: 0xF6EC,
    0xE4AE: 0xE526,
    0xF0A9: 0xF0E4,
    (3, 0xBC08): (3, 0xBC23),
    0xFE17: 0xFE65, 0xFE4D: 0xFE9B, 0xFE2D: 0xFE7B, 0xF74E: 0xF78E, 0xF711: 0xF751,
    (4, 0x911E): (4, 0x9124), (4, 0x91D5): (4, 0x91DB), (4, 0x9229): (4, 0x922F),
    (4, 0x925C): (4, 0x9262),
    # The game's column draw test (bank 0 set_level_scroll_screen, 20 bytes nearer) and the rows'
    # tiles past the screen (prep_y_scroll_write), found by their code.
    (0, 0x9CC8): (0, 0x9CB4),
    0xEE43: 0xEECD,
}
# Super Contra (Japan): its fixed bank's routines $3C nearer (the logic's start where the USA's is,
# the shots' and the generator's calls $13 further), the level select $0E further, bank 3's
# background lookup $0E nearer; bank 4 as the USA's.
JAPAN_PLACES = {
    0xFFFC: (0xFFFC, '8e fa'),
    0xFACC: 0xFA90,
    0xFBBC: 0xFB80,
    0xF742: 0xF706,
    0xF713: 0xF6D7,
    (3, 0xBAFA): (3, 0xBAEC),
    0xE91A: (0xE92D, '20 f1 fd'),
    0xE914: (0xE927, '20 11 fe'),
    0xFBBF: (0xFB83, '20 db fd'),
    0xF6AC: 0xF670,
    0xE4AE: 0xE4BC,
    0xF0A9: 0xF06D,
    (3, 0xBC08): (3, 0xBBFA),
    0xFE17: 0xFDDB, 0xFE4D: 0xFE11, 0xFE2D: 0xFDF1, 0xF74E: 0xF712, 0xF711: 0xF6D5,
    # The column draw test (bank 0, 46 bytes nearer) and the rows' tiles (prep_y_scroll_write).
    (0, 0x9CC8): (0, 0x9C9A),
    0xEE43: 0xEE56,
}
# Hooks of one build only, in the group margin_enemies: Probotector II's IRQ handler calls
# clear_pattern_tbls ($FFA0), which leaves MMC3's bank select on a CHR register; an IRQ inside
# the NMI's bank switch ($FDC4-$FDD2) then sends the switch there (src/wide.s wide_irq_banks).
BUILD_CORE = {
    'Probotector II (Europe) widescreen': [
        (0xFFCA, '8d 01 80 60', lambda s: jmp(s['wide_irq_banks'])),
    ],
}
# The builds: (name, region, places moved from the USA's, the assembler's defines).
BUILDS = {
    0x305B4E62: (NAME, 'ntsc', {}, ()),
    # Super C (World) (Contra Anniversary Collection), (Konami Collector's Series): the same code,
    # the USA pack by its signatures (bank 0's title graphics differ).
    0x6CA0B45C: (NAME, 'ntsc', {}, ()),
    0x69603DB7: (NAME, 'ntsc', {}, ()),
    # Probotector II (Europe) and (World) (its title's bytes in bank 0 differ only): one pack.
    0x37A5EB52: ('Probotector II (Europe) widescreen', 'pal', PROBOTECTOR_PLACES, ('PROBOTECTOR',)),
    0x54BCF00C: ('Probotector II (Europe) widescreen', 'pal', PROBOTECTOR_PLACES, ('PROBOTECTOR',)),
    0xB1250D0C: ('Super Contra (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes), in two groups. "core": the
# frame's settings (the NMI's call of the game's logic) and the sprites (bank 6
# load_sprites_to_oam_buffer: the start, each object's x, each sprite's x and its stores, the
# one-tile sprites, the loop's end for the records), the shots' drawing (bank 0
# cp_bullet_to_sprite_buffers).
# The widescreen's own hook: the reset vector, through the hack's code (the margin asked for
# once). Everything else is in the component margin_enemies, applied only while that option is
# on: with it off the pack costs nothing to the game (its frames run as the original's).
BOOT = [
    (0xFFFC, 'ca fa', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
CORE = [
    (0xFBBC, '20 b9 e3', lambda s: jsr(s['wide_frame'])),
    ((6, 0x80BE), 'a5 24 18 69 4c', lambda s: jsr(s['wide_draw_start'])),
    ((6, 0x8141), 'b9 34 05 85 02', lambda s: jsr(s['wide_obj'])),
    # The sprite's x (CLC / BPL / ADC $02 / BCC): the hack's test, BCS to @skip_sprite ($81DE).
    ((6, 0x81A0), '18 10 37 65 02 90 37', lambda s: jsr(s['wide_piece']) + bytes.fromhex('b0 39')),
    ((6, 0x81A7), '9d 03 02', lambda s: jsr(s['wide_put3'])),
    ((6, 0x81B1), '9d 02 02', lambda s: jsr(s['wide_put2'])),
    ((6, 0x81B7), '9d 01 02', lambda s: jsr(s['wide_put1'])),
    ((6, 0x81C7), '9d 00 02', lambda s: jsr(s['wide_put0'])),
    ((6, 0x81E7), '38 2a 9d', lambda s: jmp(s['wide_small'])),
    ((6, 0x8155), 'a4 07 b9 01 02', lambda s: jsr(s['wide_records_draw'])),
    ((0, 0x91A5), 'bd 88 05 99 34 05', lambda s: jsr(s['wide_shot_copy'])),
]
# "enemies" (margin_enemies and the options of the margins, their bits read by the code): the
# enemy loop (bank 3 exe_enemy_routines), a new enemy (initialize_enemy), the movers' removal
# (bank 3 update_enemy_pos, apply_x_velocity), the background lookup (bank 3 get_bg_collision),
# the level's list (bank 4 create_screen_enemies, create_lvl_defined_enemy), the generator (bank 0
# enemy_gen_routine: its call, find_gen_enemy_pos, gen_enemy_player_edge_check,
# set_enemy_pos_init_gen_routine_exit), the players' shots (their frame's call, their move).
ENEMIES = [
    ((3, 0xA22C), 'a2 0d 86 10', lambda s: jmp(s['wide_enemies'])),
    (0xF742, 'a9 01 9d 68 06', lambda s: jsr(s['wide_new'])),
    # The slot search (find_next_enemy_slot_x_to_0): a margin's enemy gives way to the game's own.
    (0xF713, 'bd 68 06 f0 03 ca 10 f8 60', lambda s: jmp(s['wide_find_slot'])),
    ((3, 0xA6C0), 'c9 06 90 0c', lambda s: jsr(s['wide_xcheck'])),
    ((3, 0xA702), 'c9 06 90 ca', lambda s: jsr(s['wide_xcheck'])),
    ((3, 0xBAFA), 'a5 04 18 65 00 85 00 90 01 c8', lambda s: jsr(s['wide_bg'])),
    ((4, 0x9150), '20 d5 91', lambda s: jsr(s['wide_spawn'])),
    ((4, 0x9257), 'b1 0a 85 0c c8', lambda s: jsr(s['wide_list_entry'])),
    (0xE91A, '20 2d fe', lambda s: jsr(s['wide_gen_call'])),
    ((0, 0x95BF), 'b9 40 96 85 11', lambda s: jsr(s['wide_gen_pick'])),
    ((0, 0x958E), 'a5 11 10 01 c8', lambda s: jsr(s['wide_gen_side'])),
    ((0, 0x9517), 'a5 11 9d 3c 05', lambda s: jsr(s['wide_gen_place'])),
    (0xE914, '20 4d fe', lambda s: jsr(s['wide_shots'])),
    ((0, 0x9227), '9d 88 05 c9 08', lambda s: jsr(s['wide_shot_x'])),
    # The background-drawn enemies' supertiles (update_nametable_supertile, bank 3
    # update_nametable_for_pos): written only where the enemy's true x is on the screen.
    (0xF0A9, 'a6 1e 18 65 fd', lambda s: jsr(s['wide_nt_supertile'])),
    ((3, 0xBC08), '18 65 fd', lambda s: jsr(s['wide_nt_square'])),
    # The game's columns of supertiles drawn ahead (bank 0 set_level_scroll_screen, its test of
    # the camera against SCREENS_DRAWN:X_SCROLL_DRAW_POINT): the collision map holds the right
    # margin's level. BCC to its exit ($9CE2), else on to @set_x_draw_routine ($9CDA).
    ((0, 0x9CC8), 'c5 6c f0 08 b0 0c a5 6c 30 08 90 0e a5 fd c5 6b 90 08',
     lambda s: jsr(s['wide_draw_ahead']) + bytes.fromhex('90 15')),
    # The rows of the vertical scroll written as far (prep_y_scroll_write, the tiles past the
    # screen: 8 when the level scrolls across).
    (0xEE43, 'a9 08 90 02 a9 00', lambda s: jsr(s['wide_row_lead'])),
]
# The game's code the hack calls or relies on: (place, length).
CHECKS = [
    (0xFE17, 8), (0xFE4D, 3), (0xFE2D, 8), (0xF74E, 3), (0xF711, 2),
    ((3, 0xA0E0), 3), ((3, 0xA196), 3), ((3, 0xA255), 3), ((3, 0xA275), 3),
    ((4, 0x911E), 3), ((4, 0x91D5), 4), ((4, 0x9229), 3), ((4, 0x925C), 3),
    ((6, 0x816B), 3), ((6, 0x81CE), 3), ((0, 0x9640), 16),
]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the game's logic's first instructions (exe_game_routine $E3B9, INC $1B /
    # LDA $18), after the core's settings: the overclock at 255 before the frame's work, so that a
    # frame running past the next line 240 has it.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE3B9, 'e6 1b a5 18', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's call of the sprites (JSR $FE17), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xFBBF, '20 17 fe', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, one byte: kill_player_x ($F6AC), which the touch of an enemy or of its bullet
    # calls (bank 3 $A13C), returns at once, as the Probotector build's own testing flag $07FF
    # makes it (the USA build left a NOP in its place). The fall off the screen's bottom and a
    # player stuck inside the background (a crushing wall) still kill (kill_player).
    ('invincible', 'Invincible (pits and crushing walls still kill)',
     'Invincible (les trous et les murs qui écrasent tuent toujours)', [
        (0xF6AC, 'ea', '60'),
    ]),
    # Level select: the game's own hidden AREA menu (the Japanese build's, game_routine_02's
    # @level_select, $E4BA) after the title: DEX / BNE made DEX / BPL, always taken.
    ('level_select', 'Level select (the game\'s hidden AREA menu after the title: Up/Down, then Start)',
     'Choix du niveau (le menu AREA caché du jeu après le titre : Haut/Bas, puis Start)', [
        (0xE4AE, 'ca d0 09', 'ca 10 09'),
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
    # The zone's code: page 0 (the resident 2 KiB and page 0's 2 KiB, file $0000-$0FFF), the
    # unshown rest of page 0 ($1000-$1FFF), page 1 (file $2000, shown at $2800-$2FFF).
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        '         GAP: start = $0000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE1: start = $2800, size = $0800, fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; PAGE1: load = PAGE1, type = ro; }\n')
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


def moved_place(moved, place, original):
    """A USA place in the build: (its place, the game's bytes there)."""
    value = moved.get(place, place)
    if isinstance(value, tuple) and len(value) == 2 and isinstance(value[1], str):
        return value
    return value, original


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    name, region, moved, defines = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    assert used <= PACK_SIZE, f'the code takes {used} bytes'
    page1 = sym['p1_end'] - 0x2800
    assert page1 <= 0x800, f'page 1 takes {page1} bytes'
    used = 0x2000 + ((page1 + 0xFF) & ~0xFF)
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        place, original = moved_place(moved, place, original)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    boot = result.component('widescreen').group('core', label='Base', label_fr='Base')
    boot.check(*pack_place(moved_place(moved, RESET_REST, '')[0]), 11)
    for place, original, new in BOOT:
        hook(boot, place, original, new)
    component = result.component('margin_enemies')
    core = component.group('margin_enemies', label='Enemies in the margins',
                           label_fr='Ennemis dans les marges')
    for place, length in CHECKS:
        core.check(*pack_place(moved_place(moved, place, '')[0]), length)
    for place, original, new in CORE + BUILD_CORE.get(name, []):
        hook(core, place, original, new)
    enemies = component.group('margin_enemies_objects', label='Enemies in the margins (objects)',
                              label_fr='Ennemis dans les marges (objets)',
                              requires=['margin_enemies'])
    for place, original, new in ENEMIES:
        hook(enemies, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack's tables are set up again when it finds them unset).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes (page 0 {sym["wide_end"] - PACK_START}, page 1 {page1} bytes of '
          f'code, {len(core.hooks) + len(enemies.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


RESET_REST = 0xFACC              # reset_vector past CLD / SEI (checked: its 11 bytes to the wait)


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
