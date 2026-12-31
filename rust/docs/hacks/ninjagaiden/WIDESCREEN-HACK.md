# Ninja Gaiden (USA): the widescreen hack

This document describes completely the modification of *Ninja Gaiden (USA)* that Zaxnes ships as
a built-in hack pack, and of its other builds. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces.

Studied from the disassembly in `ninjagaidenwide/disasm/0xe1f` (`SOURCE.txt`): 0xe1f's ca65
disassembly of the USA build, rebuilt here with our own ca65/ld65 to the ROM's SHA-1. Its
comments were written in part by an AI: the facts used below were checked against the code and
at run time with the probe.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Ninja Gaiden (USA)*, MMC1 (SLROM), 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `7C4A72D8` |
| Pack | `ng-widescreen.zxpk` (format 2, NTSC, MMC1); one pack per build (section 6) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC1: PRG banks 0-6 at `$8000`, bank 7 fixed at `$C000`; vertical mirroring in play. The bank
  at `$8000` is shadowed at `$5C` (`set_prg` `$C028`); the enemies run with bank 0 there
  (`run_enemies` maps it, `step_enemy` puts it back), the sprites are built with bank 2.
- The NMI (`$F91A`) copies the sprites, sends the queued packet, sets the scroll and banks, reads
  the pad twice (`JSR read_joy` at `$F9CC`; the two reads differ when a DPCM sample's DMA steals a
  cycle of a `$4016` read, and the game then keeps the last frame's buttons), plays the sounds
  (`JSR $8000` at `$F9FB`, bank 3) and sets `nmi_latch`. The play loop
  (`reset_cont`, `$C085`) waits for it (`wait_nmi`, `$F104`), splits the screen at sprite 0, tests
  the pause (`$C091`), runs Ryu (`player_control`), the scroll (`scroll_stage` `$F1AC`), the clock,
  the room's list (`spawn_enemies` `$E560`), the enemies (`run_enemies` `$DD32`), the lanterns and
  the weapons, then builds the sprites (`draw_all` `$EB64`: `clear_sprites`, Ryu, the enemies,
  the lanterns, the thrown weapons).
- A room (`room`, `$6E`) is a strip of columns of 32 pixels: its layout's address is the word at
  `$AC30` + 2 x the room in bank 0 (column c at that address + 6 c), its width in screens less
  one `$AD20` + room (low 7 bits, `scroll_pages` `$53`; bit 7: the room starts at its right end,
  `from_right` `$3D`). A column is 6 big blocks from the top. `queue_column` (`$F47E`) draws half
  a column (16 pixels) through the area's pointers in RAM into bank 1's tables. The playfield is
  nametable rows 8-29, the status bar rows 0-7.
- The ground: `load_ground` (`$F5EA`) copies each column of the layout into a ring of 192 bytes at
  `$0300` (32 columns of 16 pixels, 6 bytes each: a block's two ground bytes `($48)` + 2 x the
  block, its left and right 16 pixels, a nibble each 16 pixels down from y `$40`); `tile_at`
  (`$E792`) reads it back at screen x (the fine scroll `$A3 & $0F` added) and y `$02`. A room is
  loaded with 288 pixels of it; the scroll writes a column of 32 pixels as the camera reaches it.
- The camera is `stage_x` (`$51`/`$52`), its fraction `scroll_frac` (`$50`); `screen_col`
  (`$4E`) is its column of 16 pixels and `screen_right` (`$4F`) one screen further. `scroll_flags`
  (`$4C`) bit 7: the camera goes left. The scroll moves by Ryu's speed (`$AD`.`$AC`).
- **The enemies**: 8 slots (`enemy_bits` `$73`), per slot tables every 8 bytes from `$0400`
  (`enemy_type` `$0400`, `enemy_state` `$0410`, `enemy_pose` `$0438`, `slot_facing` `$0440`,
  `enemy_x_spd` `$0450`, `enemy_x` `$0460`, `enemy_y` `$0480`, `enemy_hp` `$0490`, `slot_flags`
  `$0498`, the list entry that made it `$04B0`). The x is an 8-bit screen x: the enemy's own move
  (`move_x` `$E054`) frees it outside `[8, 248)`, the scroll frees it when the x passes 0 or 255
  (`scroll_right` `$F284`, `scroll_left` `$F3B6`). A slot is taken by `alloc_enemy` (`$E2AF`),
  given back by `free_enemy` (`$E2C3`), which clears the entry's bit (`$B7`-`$BA`, a bit per entry
  of the room's list) so that the entry is made again when its column comes back.
- **The room's list** (bank 2, pointers `$96` columns, `$98` places: y in the high nibble, x / 16
  in the low one, `$9A` kinds; `$B4` entries): `spawn_enemies` looks at 8 entries a frame (`$B5`
  the next) and makes one whose column is the test's `$00` (`screen_col`; going against the room's
  own direction `screen_col - 13` or `+ 14`) at screen x 16 n (or `256 - 16 n` going back,
  `$04` bit 7). So an entry with n = 15 appears at the edge the camera goes to (the room's
  enemies), one with n = 1 at the edge behind it (the dogs and birds that come from behind Ryu),
  a few in between. Checked: 215 entries of n = 15, 147 of n = 1, 34 others in the 48 rooms.
- **An enemy's turn** (`enemy_turn` `$DD6C`): its behaviour (`actor_kind` `$C195`, by kind), its
  ground (`sense_floor` `$E07B`, four `tile_at` at its x plus the fine scroll and plus or minus its
  half width), gravity, its move, its animation (bank 2), then Ryu's touch (`hurt_ryu` `$E144`),
  the sword (`sword_hit` `$DECF`), the spinning sword or the fire wheel (`spin_hit` `$DE7B`) and the
  thrown weapons (`thrown_hit` `$E1CE`). All of them compare the enemy's 8-bit x with Ryu's
  (`$86`) or a weapon's: facing (`face_ryu`, an unsigned compare), chasing, distances, the touch.
  A shot an enemy makes (`alloc_enemy` then its kind's start, `gun_shot` `$CAA5` and the others)
  takes its maker's x.
- **The lanterns**: 4 slots (`$C0`), x `$04D9` (8-bit screen x), hung by `spawn_lanterns`
  (`$D8D5`, bank 2's list `$9C`, cursors `$C7` right and `$C6` left) when the edge column the
  camera goes to reaches the next one, at x `$FF` or 0; the scroll drops one whose x passes 0 or
  255; `move_lanterns` (`$D9E4`) breaks them (the sword, the weapons) and drops and gives the
  power-up; `draw_lanterns` (`$DC88`) draws them.
- **Ryu's thrown weapons**: 3 slots (`thrown` `$C8`), x `$04BB`, y `$04BE`, speed `$04C1`; lost
  outside `[8, 248)` (`move_one_thrown` `$D818`) or when the scroll carries them past 0 or 255.
- The sprites: `draw_sprite` (`$F77C`) places each piece at the object's x (`$36`) plus its
  offset (`$F7B3` right, `$F7BD` left, mirrored when the object faces left), a piece whose add
  carries hidden; each piece moves `sprite_slot` (`$3B`) half a page on (the game's flicker).
- `hurt_ryu` takes health (`$65`) by the enemy's kind (`SBC $B560,Y` at `$E1AC`): the only place
  health is taken. A pit (`height` `$F8`) and the timer kill.
- The game's hidden stage select (`pick_area` `$C0E9`) is called by nothing; a stage's exit tile
  (`$E8A0`) fades the music and the screen and loads the next area (`next_area`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/ninjagaiden.rs`): each margin tile is read from the room's
  layout and the area's tables as `queue_column` reads them, at the room column under it (the
  row's left edge on the ring of 64 columns placed near the camera). A row is decoded only when 26
  of its 32 visible tiles are the room's: the status bar, the cut scenes, the title and the act
  cards keep empty margins. Past the room's ends the margins show the backdrop. A room that
  starts at its right end (`$AD20` bit 7: rooms 5-8, `$17`, `$19`, `$1B`, `$1D`, `$1F`, `$23`-`$26`,
  `$2B`; `from_right` `$3D`, or `room_back` `$6F` for a room entered going back) is drawn by
  `load_room` from its last column at the nametable's column 30, so the nametable's column 0 is
  then the room's column of 8 pixels 32 x `scroll_pages` (mod 64): the decoder shifts the ring by
  that when
  `from_right` EOR `room_back` has bit 7 (a first build did not, and those rooms had empty
  margins).
- **The frame's settings**: the NMI's call of the sounds (`$F9FB`, in place of `JSR $8000`,
  `wide_nmi`, which goes on to it) asks for the margin M (the host's, whole tiles, up to 248) and
  the CPU time. It is after the NMI's two reads of the pad so that their timing is the game's (a
  first build hooked the call of `read_joy`, before them: its cycles moved the reads against the
  DPCM DMA, and at margin 0 some presses were read a frame apart from the original's, see section
  5). The sprite build's start (`$EB69`, in
  place of `JSR clear_sprites`, `wide_draw_start`) keeps the sprites' high bytes per page (`$5007`
  bit 5, the page `$02` declared at `$500C`) and works out what the next frame's enemies use: the
  objects' margin MO (M, 0 with `margin_enemies` off), K = MO / 16, the band `[8 - MO, 248 + MO)`
  and the options' flags; a thrown weapon no longer out gets its high byte back to 0.
- **Enemies in the margins** (`margin_enemies`). Each slot gets the high byte of a 16-bit screen x
  (`WX_HI`), 0 when the slot is taken (`alloc_enemy`'s end `$E2BA`, `wide_alloc`) and in a new
  room (`load_room` `$EA97`, `wide_room`):
  - the enemy's own move (`$E05E`, `wide_move_x`) and the scroll's (`$F28D`, `$F3BF`,
    `wide_scroll_right`/`left`) carry the high byte and free the enemy outside the band; with MO =
    0 the game's 8-bit tests, unchanged;
  - **the list read ahead** (`$E595`, `wide_match`; `$E5E2`, `wide_spawn_x`): an entry of the edge
    the camera goes to (its x as the game will place it at 128 or more going right, below 128
    going left) d = 1 to K columns before its column is made now, at the place the game will make
    it: `x + 16 d - fine` going right, `x - 16 d + 15 - fine` going left (fine = `stage_x & 15`),
    while that place is in a margin and in the band. Every column of the window is tested each
    time the game looks at the entry (8 entries a frame), so none is passed over; a new room, a
    turn back or a death start from the window's columns again. An entry made ahead is noted
    (`EARLY`, a bit per entry) and not made ahead again until it leaves the window: killed early,
    it comes back only at its own column, as in the game. At its own column the game makes it as
    before (its bit then clear, or the game's retry while its slot is busy): no entry is lost. An
    entry of the edge behind, or one whose place is still on the screen, waits for its own
    column. An entry made ahead and killed before its column (`slot_flags` bit 4 seen at its
    turn, its `EARLY` bit set: `KILLED`) is not made again by the game at its column (the original
    never has that copy) while its column stays the test's; the bit goes when the camera leaves the
    column (or in a new room). Before that, with `margin_freeze` off, the game made it a second
    time;
  - **the entries behind the camera** (`$E5E2`, `wide_spawn_x`; part of this option since the game
    has no generators): the list's entries the game makes at the edge behind the camera (x below 32
    going right, from 224 going left: the dogs and birds that run in from behind Ryu) are made at
    the same moment at the wide view's edge, MO further out: they keep the 8 pixels the game leaves
    them before its removal (made at 16, freed below 8: made at 16 - MO, freed below 8 - MO), so
    they come in from outside the wide view instead of appearing in the middle of it. They are the
    game's own spawns, as many as in the game, awake. (A first build had this as a separate
    option, `margin_edge_spawns`, bit 8; folded into `margin_enemies`, the bit is unused);
  - **the turn of an enemy outside the screen** (`$DD54`, `wide_turn`; outside means a 16-bit x
    outside `[8, 248)`, the game's own band, so an enemy at x 248-255 or 0-7 with a high byte of 0
    is translated too: a first build gave it the game's 8-bit turn, and Ryu at x 15 facing left hit
    one at x 248 across the screen with the sword, `ryu_x - reach - enemy_x` wrapping below `$20`
    at `$DEFA`, and the same for the spin, the weapons and Ryu's touch; with MO = 0 the game's own
    turn, so an enemy at x 239 can still be hit from x 15 as in the original): the game's tests are
    of 8-bit x, so for the time of the turn Ryu and the enemy are put on the screen the same
    distance apart (d = its 16-bit x less Ryu's, at most 120 either way: Ryu at `128 - d / 2`, the
    enemy d further, `translate`); the turn's move is added to its 16-bit x, Ryu put back, and the
    slots the turn took (its shots, which took its x) moved by the same offset (`untranslate`).
    Every 8-bit compare of the turn (facing, chasing, the distance tests, the touch of Ryu, which
    knocks him the right way) sees what it would see: the game's differences are signed 8-bit, so
    farther than 120 is far for all of them (a first build put them up to 240 apart: the
    weapons' test, `|x - weapon|` on 8 bits, then took a star at x 1 for one at 248 and woke a
    sleeper; fixed);
  - **the ground under it** (`$E0AF`, `$E0BD`, `$E0D2`, `$E0E0`, the four `JSR tile_at` of
    `sense_floor`, `wide_tile`): the probe is placed at the enemy's 16-bit x plus its offset from
    the enemy (the game adds them on 8 bits, and past 255 would read the other edge of the
    screen: an enemy at 250 now, which the game removes at 248, saw the ground of x 10); on the
    screen the game's ring, past it the room's layout read
    as `load_ground` copies it: the room's column of 16 pixels (clamped to its first and last),
    the ring's row as `tile_at` finds it (its row 7 the next column's row 1, that column the room's
    last at most: a first build stepped one past the clamp there), the block at the
    layout + 6 x its column of 32 pixels + the row, its byte for that half at `($48)` + 2 x the
    block, its nibble by the y's bit 4. Bank 0 is mapped for it if it was not (it always is). The
    screen's column, the room's last column and the layout's address are worked out once a frame,
    and the last byte read is kept;
  - **the sprites** (`$F18C`, `wide_draw_enemy`; `draw_sprite`'s `$F7B3` and `$F7BD`,
    `wide_piece_right`/`left`): an enemy's high byte goes with its pieces, each placed on 16 bits,
    drawn on the screen or in a margin of M (its high byte at `$5100` + its OAM offset), hidden
    past it as the game hides one past the edge; the other objects keep the game's test;
  - **the lanterns** (`$D8F2`, `$D90B`: the edges' tests; `$D92C`: the x; `$F2C9`, `$F402`: the
    scroll; `$DA17`: `move_lanterns`' slot test; `$DCE5`: their sprites): the next lantern hangs up
    to K columns before the game would, in the margin where it will hang it, when its slot is free
    (a busy slot waits: its own column is then the game's test), lives until it leaves `[-MO,
    256 + MO)` and is drawn there; one in a margin is skipped by `move_lanterns`, so it can be
    neither broken nor picked up there and its power-up waits in the air, until it is on the screen
    again.
  With MO = 0 (the option off, or margin 0) every hook does what the code it replaces does. Turned
  off in play, what is still in a margin goes the game's way: an enemy with a high byte is freed
  at its turn (`free_enemy`), a lantern with one is taken down at `move_lanterns`' test the way the
  scroll takes one down past that edge (`drop_lantern_left` past the right edge, `_right` before
  the left one, so that the list's cursor hangs it again when its column comes) and is not drawn,
  and a thrown weapon with one (the attacks no longer reaching the margins) is lost at its move or
  the scroll's (`lose_thrown`) and not drawn.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry made ahead sleeps
  (`SLEEP`): its first turn runs (its kind's start, so that its picture is its own), then its turns
  are skipped, the scroll still moving it, until it is on the screen (its high byte 0), where the
  game would have made it. Only the list's entries made ahead sleep: the enemies that walk off
  the screen, the shots and the ones made at the edge behind stay awake (translated turns). An
  asleep enemy touches nothing and is touched by nothing, but for Ryu's attacks when they reach
  the margins: then the sword, the spin and the thrown weapons are tested on it (translated, the
  end of `enemy_turn` `$DDE9` with its flags and facing), and one that is hit wakes. Greyed with
  the tint (`$5101` + 4 n bit 0). Off: the made-ahead enemies act in the margins from the start.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: its list
  entry, its place in the room (16-bit, so the scroll needs nothing), y, picture and facing are
  kept in a record (8 at most; none free: it keeps its slot), its slot freed by the game's
  `free_enemy` (the entry's bit cleared). The records are drawn after the game's enemies (`$EB6F`,
  `wide_draw_enemies`), as `draw_enemies` draws one (bank 2's pieces and colours for its picture),
  greyed with the tint; one past the band is dropped. The window does not make the entry again
  (its `EARLY` bit): the game makes it at its own column, at the place the picture is, and the
  record is dropped there (`wide_spawn_x`). With `margin_freeze` off there are no sleepers.
  With Ryu's attacks reaching the margins (`ryu_attacks_4_3` off) a picture can be hit: one that
  one of his attacks could reach (Ryu, or a thrown weapon out, within 64 pixels) is made again in a
  slot at its place (`record_slot`, after the records are drawn: `place_enemy` `$E5B3` for its
  entry, bank 2 mapped, the picture dropped by `wide_spawn_x`), its first turn run, then asleep, so
  that `hit_only` tests the attacks on it and a hit wakes it (with `margin_reserve`, only while three
  slots or more are free, as a spawn ahead); an asleep enemy is not made a picture
  while an attack could reach it. (A first build made the pictures before the hits' test: they
  could not be hit.)
- **The reserve** (`margin_reserve`). A spawn ahead needs three free slots of the eight: the
  margins leave two for the screen's enemies and their shots, and wait (tried again each time the
  game looks at the entry, made at the latest at its own column, where the game makes it as
  before). Checked with a test build in which every spawn ahead waits (`ALL_WAIT`, section 5).
- **Ryu's attacks** (`ryu_attacks_4_3`). On: as the original, his thrown weapons are lost at the
  screen's edge and nothing outside the screen is hit: an enemy's turn with a 16-bit x outside
  `[0, 256)` skips the sword, the spin and the thrown weapons' tests (`$DDF3`, `$DE02`,
  `$DE1D`); one at x 0-7 or 248-255, which can touch Ryu, is hit as on the screen (a first build
  skipped it too, by the translated turn's flag). Off: the thrown
  weapons fly on in the margins (`$D81F`, the scroll's `$F2A7` and `$F3E0`: a 16-bit x, lost
  outside the band; drawn there, `$D87B`), the sword and the spin hit what is beside Ryu across the
  screen's edge (the translated turn sees their true distance) and the weapons' test sees each
  weapon where it is from the target (16-bit x less the turn's offset; one in another margin put
  far away). Ryu's slots are his own (the weapons' 3 slots, the sword his pose): no enemy can take
  them.
- **Invincible** (component `invincible`): `SBC $B560,Y` made `SBC #$00` at `$E1AC`: a touch takes
  no health. It is the only place health is taken (enemies and their shots alike); the knockback
  stays (Ryu can still be knocked into a pit), and the pits and the timer still kill. The game has
  no invincibility flag of its own besides the hurt blinking (`$95`) and the fire wheel, neither
  of which keeps him from pits.
- **Smooth scrolling** (component `smooth_scroll`): at the play loop's wait (`$C085`, in place of
  `JSR wait_nmi`), the frame's work done, the camera (`stage_x`, its fraction) is reported. The
  game scrolls across only. A room's load (`wide_room`) leaves that frame and the next without a
  report, the camera jumping there.
- **Level select** (component `level_select`): the pause test (`$C091`, in place of `LDA $29 /
  BIT $1E`): paused, Select unpauses and goes to the next area the exit tiles' way (`$E8A0`),
  before the ending's areas (`$13` on). The game's own stage select (`pick_area`) was looked at:
  nothing calls it and it needs the sound test's screen; the pack keeps the exit tiles' way.
- **No slowdown** (`no_slowdown`, on): overclock 255. Off: no lines at margin 0 or with the enemies
  off, 128 with the enemies in the margins, 192 with them awake (`margin_freeze` off), which Zaxnes
  ends at the play loop's wait (`idle_loop` `$F104`-`$F108`). Measured again with the final build
  (the enemies in `[0, 8)` and `[248, 256)` translated too), a lag frame being the play loop not at
  its wait when the frame ends, after frame 520: stage 1-1 from power-on, 2500 frames, Right held
  and B every 24 frames, and the same throwing Throwing Stars every 24 frames (`$C9` = `$81`,
  ninpo 99): none in the original, none at margins 128 and 248 with the sleepers (128 lines) or
  awake (192 lines); with a test build of 32 lines (`HACK_LINES=32,HACK_LINES_AWAKE=32`) at 248,
  12 and 866. The whole game with level select (every area to `$12`, the walk below, 32 900
  frames): none in the original, none at 128 asleep and 248 awake. The cost is the margins'
  enemies themselves: up to eight at once instead of three or four, each running the game's turn,
  plus the translation and the layout's probes.

Not here, for this game, and why:

- *A true reserve* (extra slots in the extension's RAM for awake margin enemies): an enemy's state
  is 19 tables of the 8 slots plus the room list's bits, and the game's code reaches the slots by
  index everywhere (the shots by their maker's index, `$04A0`, the ring `ring_back`); the pack
  keeps two slots for the screen's enemies instead (the fallback of REQUIREMENTS.md C7), and
  asleep enemies take no slot (the pictures).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies and the lanterns made ahead, living and drawn in the margins; the enemies coming from behind made at the widescreen edge |
| `margin_freeze` | 5 | off | an enemy made ahead in a margin asleep until it reaches the screen |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `ryu_attacks_4_3` | 7 | off | Ryu's weapons lost at the screen's edge, nothing outside it hit (off: they fly on and hit there) |
| `margin_reserve` | 9 | on | a spawn ahead leaves two slots free, and waits when it cannot |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |
| `invincible` | 1 | off | no health lost to enemies and shots |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | paused, Select: the next area |

Bit 8 was `margin_edge_spawns` in a first build: the game has no generators, so what it did (the
entries made behind the camera at the widescreen edge) is part of `margin_enemies`, and the bit is
unused.

With a margin of 0, or every option off, every hook does what the code it replaces does (section
5: the camera the same on every frame; a few presses read a frame apart, the DPCM DMA hitting
other reads of the pad).

## 5. Checks

- The model against the nametables: stage 1-1 at its start and walked right (`stage_x` to
  `$028C`, `$035B`): the margins show the street, the buildings and the shops on both sides as
  the game draws them when they scroll in; the one-screen room of stage 1-2 (the bar) has empty
  margins.
- The enemies (M = 128, stage 1-1, from power-on, Right held and B every 24 frames): the first
  three entries (columns 2, 4, 6) made at the room's start in the right margin (x 272, 304, 336),
  asleep and made pictures; the game made them at their own columns (frames 818, 871, 937, x 239
  and 240), as without the pack (819, 872, 938); entry 3 made ahead at x 364 (frame 1104), made
  again by the game at its column (frame 1348; without the pack 1349); the dog of entry 4 (from
  behind) made at x -110 instead of 18 (frame 1487, the same frame and camera as without the pack
  but one). Enemies walking off the screen to the left go on in the left margin, and the boxers
  turn back toward Ryu there. Pictures at M = 128: sleepers greyed in the right margin, awake
  enemies in both, the lanterns hung in the right margin at the room's start (x 383 and 367).
- Every entry made (REVIEW.md point 2): the test build in which every spawn ahead waits
  (`ALL_WAIT`), M = 128, the same inputs: the entries 0 to 7 made at the same cameras, the same
  places (x 239-241) and frames (one frame apart: the frame the probe saw) as without the pack
  until Ryu's path parts (the enemies that live in the left margin come back at him).
- The translation and the layout (test builds): `FORCE_TRANSLATE,FORCE_LAYOUT` (every turn
  translated, every probe of a translated turn read from the layout), M = 128, the attacks into
  the margins, 2400 frames, every 50th frame: the RAM the normal pack's but for the probes'
  scratch bytes `$03`, `$05`, `$07`, the x of freed slots and the sprite page's rotation.
  `FORCE_TRANSLATE,LAYOUT_CHECK` (every probe on the screen read both ways): the ring and the
  layout the same on every probe of 3000 frames.
- An asleep enemy hit (M = 128, the attacks into the margins, `margin_freeze_slotless` off): the
  three sleepers of the room's start in the right margin, Throwing Stars thrown at them fly on
  into the margin and each one hit wakes and dies there (frames 670, 710, 750).
- The attacks off (M = 128): a Throwing Star thrown left from x 26 at the room's start flies on
  into the left margin (x -6 to -118, high byte `$FF`) and is lost at -120, the band's edge;
  on, it is lost at 8 as in the game.
- The options, each with the others at their defaults, 3000 frames: the game goes on (no hang)
  with each of them off and with every option of the margins changed together; with the enemies
  awake up to seven slots in use.
- Invincible: Right held through stage 1-1 for 2600 frames: health 16, 2 lives kept (without the
  option: health 9 and a life lost).
- Level select: paused in stage 1-1, Select: stage 1-2 (area 1, room 1) loads.
- Smooth scrolling (`SMOOTHLOG`, stage 1-1 with Right held, 2400 frames, M = 128): 976 moving
  frames, the reported camera the PPU's playfield scroll on all of them (offset 0).
- Parity (margin 0, every option off, against the ROM without the pack, from power-on through
  the title into stage 1-1, Right held and B every 24 frames, 2500 frames): the camera
  (`$51`/`$52`/`$50`) the same on every frame (a first build, with the NMI's hook on its call of
  `read_joy`, had it a frame apart on frames 1398-1413 and 1662-1677); Ryu, the enemies and the
  lanterns the same on every frame but around three presses (frames 500, 2238 and 2430), each
  read one frame apart, Ryu's swing then a frame apart until it ends. The cause, traced at frame
  2238: the NMI's first read of `$4016` was corrupted by a DPCM sample's DMA in the original
  (the bits shifted by one), the two reads differed and the game kept the last frame's buttons
  (`$F9DE`); in the pack's run the same reads were clean. Which reads the DMA hits depends on the
  NMI's entry within the play loop's wait (`BIT`/`BPL`, 7 cycles: the frame's work cycles modulo
  7), and the pack's hooks add cycles to the frame's work; the NMI's own reads are at the game's
  time since the hook moved after them. It is the original's own uncertainty (any change of the
  frame's work moves it, as the number of enemies does), not a lag frame (the play loop at its
  wait every frame in both runs), and no game rule differs; cycle-exact parity would need every
  hook's added cycles to be a multiple of 7 on every path.
- Item D22 (an enemy at x 248-255 with a high byte of 0): stage 1-1 at M = 128, Left from frame
  500 and B every 6 frames from 560, `margin_freeze` off: slot 7 walked from x 249 to 239 while
  Ryu stood at x 15 facing left and was not hit there (the first build killed it at x 248,
  frame 602); it died at x 239, which the original's 8-bit test does too (`$DEFA`).
- Every entry made (REVIEW.md point 2) per act: level select (every area `$00`-`$12`, the
  bosses' rooms and the rooms that start at their right end included), each area walked toward
  its far end for 1400 frames (Right turned into Left in those rooms), A every 40 frames, B every
  20, invincible, lives pinned, at margin 0 and 128, the union of the made bits `$B7`-`$BA` per
  room (from its first frame with none set): no entry made at margin 0 is missing at 128 in any
  room; the only extra entries at 128 are within the K = 8 columns ahead of the farthest column
  the camera reached (made ahead and not reached, or reached in one run and not the other): room
  0 entry 10 (column 54, reached 53), rooms 2 (4, 5, 7), 6 (0), `$0A` (6, 7), `$16` (5), `$17` (3),
  `$1B` (1), `$24` (4, 5: made ahead while the margin-0 run stood at column 68), `$29` (0, 1); the
  other rooms (1, 9, `$0B`-`$0D`, `$10`, `$11`, `$15`, `$22`, `$23`, `$2D`) the same.
- The rooms that start at their right end at M = 128 (level select): 2-2 (room 6), 5-2 (`$17`),
  5-3 (`$1B`), 6-1 (`$23`), 6-2 (`$24`): the left margin shows the room's columns, continuous with
  the screen, and its enemies; the right margin past the room's end its backdrop (the room ends
  there).
- Slotless pictures hit (M = 128, `ryu_attacks_4_3` off, Throwing Stars every 24 frames):
  the three pictures of stage 1-1's start are made again in a slot as a star comes near, and die
  in the right margin (x 271, 302, 334, frames 619-678); later pictures too (x 361, 368, 358).
- Killed before its column (`margin_freeze` off, the same throwing run): entries 0-2 made ahead
  and killed in the margin are not made again at their columns (the first build made each a
  second time there, frames 879-1093).
- Turned off in play (`OPTSAT`, the options changed at a frame): a lantern hung ahead in the
  right margin (x 383, high byte 1) is taken down the frame the margins go off, the list's right
  cursor `$C7` back from 1 to 0; a Throwing Star flying in the right margin (x 270) is lost that
  frame.
- Not checked in play: the lanterns' left edge, the stone man in a margin (his behaviour compares
  his x with fixed screen marks, `$C904`: translated, he compares his translated x), that an
  enemy farther than 120 pixels from Ryu outside the screen sees him 120 away (the game's tests
  of distance being 8-bit, it never saw farther), and the smooth scrolling's missing report on a
  room's load during play (the walk's room changes all had the play loop stopped for the fade).

## 6. The other builds

`BUILDS` of `tools/build.py`, each its own pack, the hooks' bytes checked by the builder. The
places of the other builds were found by the bytes of each USA place, ROM operands left out
(each one found once), and the builder checks every hook's bytes and every place the code jumps
to:

- the USA beta (`6EEA1B10`) and the European Virtual Console (`2FE4B645`, NTSC): the USA's code at
  the same places;
- Ninja Ryuuken Den (Japan, `D7CB398F`) and its Wii (`00EBEB79`) and Wii U (`7FBFD559`) Virtual
  Console builds: the code from `$D81F` to `$E30A` 9 bytes earlier, from `$E595` on 19 bytes earlier
  (`read_joy` `$E806` from `$F9B9`, `wait_nmi` `$F0F1`, `hurt_ryu` `$E1A3`, the exit `$E88D`);
- Shadow Warriors (Europe, PAL, `709C9399`): `$D81F`-`$DD6C` in place, `$DDE9`-`$E30A` 3 earlier,
  the list's test and spawn 112 earlier, `$E66F`-`$EA97` 136 later, the play's draw at `$EBEC`,
  `$F104` on 156 later, the NMI's call of `read_joy` at `$ECB5` (its call of the sounds at
  `$ECE4`).

The rooms' tables and the area's pointers are at the same places in all: one decoder. Japan,
Europe and the beta played into stage 1-1 at M = 128: the margins drawn, the enemies made ahead
and drawn in them, health kept as in the USA build.

### A. `src/wide.s`

```asm
; Ninja Gaiden (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, and the game's own ROM tables). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/ninjagaiden.rs): every room
; read from the game's own layouts in PRG banks 0 and 1.
;
; The enemies. The game keeps each enemy's x as an 8-bit screen x (enemy_x $0460, 8 slots): its
; own move removes it outside [8, 248) ($E064), the scroll when the x passes 0 or 255 ($F295,
; $F3C7). The hack keeps the high byte of a 16-bit screen x per slot (WX_HI), so:
;
;  * an enemy lives in [8 - MO, 248 + MO), MO the objects' margin (0: the option off);
;  * the room's list ($E595) makes an entry of the edge the camera goes to up to MO / 16 columns
;    before the game, at its place in the margin (made ahead), one already made ahead not twice;
;  * an enemy outside [0, 256) takes its turn translated: Ryu and it put on the screen the same
;    distance apart, so the game's 8-bit tests (facing, distances, its touch) see what they would
;    see, its move added to its 16-bit x, the shots it makes moved with it; the background under
;    it read from the room's layout past the screen (wide_tile);
;  * made ahead, with margin_freeze, it sleeps until it reaches the screen (its turn skipped,
;    moved by the scroll, greyed with the tint); with margin_freeze_slotless a sleeper is a
;    picture kept in the hack's RAM, its slot given back, the game making it again at its column;
;  * the sprites get the high byte of their 16-bit x;
;  * Ryu's attacks: limited to the original screen (option on), or reaching the margins (off:
;    the thrown weapons fly on there, and the hits of the sword and the weapons are tested
;    translated with the target).
; With MO = 0 every routine does what the code it replaces does.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 5, the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: ryu_attacks_4_3
OPT_HI_RESERVE  = $02           ; bit 9: margin_reserve
OPT_HI_SLOTLESS = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 128           ; overclock without no_slowdown, with the objects' margin
.endif
.ifndef HACK_LINES_AWAKE
HACK_LINES_AWAKE = 192          ; and with the margins' enemies awake (margin_freeze off)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; and without it (the hack then adds a few tests a frame)
.endif
RECORDS         = 8             ; the sleepers kept as pictures, at most
SPRITE_PAGE     = $02

; The game.
.ifndef READ_JOY
READ_JOY        = $E819         ; read_joy: the NMI's first call after the scroll and banks
.endif
.ifndef WAIT_NMI
WAIT_NMI        = $F104         ; wait_nmi: the play loop's wait
.endif
.ifndef EXIT_AREA
EXIT_AREA       = $E8A0         ; an exit tile's way to the next area
.endif
.ifndef ENEMY_TURN
ENEMY_TURN      = $DD6C         ; enemy_turn: one enemy's turn (X its slot)
.endif
.ifndef AFTER_TOUCH
AFTER_TOUCH     = $DDE9         ; enemy_turn after Ryu's touch: the sword, spin and weapons' hits
.endif
.ifndef SWORD_HIT
SWORD_HIT       = $DECF
.endif
.ifndef SPIN_HIT
SPIN_HIT        = $DE7B
.endif
.ifndef THROWN_HIT
THROWN_HIT      = $E1CE
.endif
.ifndef PLACE_ENEMY
PLACE_ENEMY     = $E5B3         ; place_enemy: entry Y made, unless it is out
.endif
.ifndef FREE_ENEMY
FREE_ENEMY      = $E2C3
.endif
.ifndef FREE_ALL
FREE_ALL        = $E30A         ; free_all_enemies
.endif
.ifndef TILE_AT
TILE_AT         = $E792         ; Y = the ground nibble at screen x A + fine, y $02
.endif
.ifndef LOSE_THROWN
LOSE_THROWN     = $D84C
.endif
.ifndef THROWN_PIC
THROWN_PIC      = $D8AD         ; draw_thrown_pic
.endif
.ifndef DRAW_SPRITE
DRAW_SPRITE     = $F77C
.endif
.ifndef DRAW_ENEMIES
DRAW_ENEMIES    = $F10D
.endif
.ifndef CLEAR_SPRITES
CLEAR_SPRITES   = $F768
.endif
.ifndef PIECE_TOP
PIECE_TOP       = $F7D3         ; draw_sprite: the piece's y
.endif
.ifndef HIDE_PIECE
HIDE_PIECE      = $F7CE         ; draw_sprite: the piece hidden
.endif
.ifndef BIT_MASK
BIT_MASK        = $E66F         ; 1 << n, n = 0-7
.endif
.ifndef SET_PRG
SET_PRG         = $C028
.endif
PLAY_SOUNDS     = $8000         ; bank 3: the sounds of the frame
ROOM_GROUND     = $AC30         ; bank 0: each room's layout, a word per room
SCROLL_FRAC     = $50           ; scroll_frac, stage_x, stage_x_hi: the camera in the room
STAGE_X         = $51
STAGE_X_HI      = $52
SCROLL_PAGES    = $53           ; the room's screens less one
PAD_EDGE        = $29           ; buttons newly pressed
PAUSED          = $1E           ; bit 7: paused
AREA            = $6D           ; area
ROOM            = $6E
PRG_BANK        = $5C           ; the bank at $8000
GROUND_TABLE    = $48           ; pointer (bank 0): each block's two ground bytes
SCROLL_FLAGS    = $4C           ; bit 7: the camera goes left
LIST_COLS       = $96           ; pointers (bank 2): the room's entries' columns,
LIST_PLACES     = $98           ; their places (y high nibble, x / 16 low)
ENEMY_BITS      = $73           ; the slots in use
ENEMY_FLAGS     = $79           ; the turn's copy of SLOT_FLAGS
FACING          = $7A           ; the turn's copy of SLOT_FACING
RYU_X           = $86
SPEED_X         = $AD           ; Ryu's (and the scroll's) speed, pixels
THROWN          = $C8           ; bits 0-2: the thrown weapons out
ENEMY_POSE      = $0438
SLOT_FACING     = $0440
ENEMY_XSPD      = $0450
ENEMY_X         = $0460
ENEMY_Y         = $0480
ENEMY_HP        = $0490
SLOT_FLAGS      = $0498         ; bit 4: dying
ENEMY_ENTRY     = $04B0         ; the list entry that made it
THROWN_X        = $04BB
THROWN_SPD      = $04C1
NMI_COUNT       = $BF           ; counts up every NMI
LAST_AREA       = $13           ; the ending's areas
BTN_SELECT      = $20
OAM_X           = $0203
LANTERN_COLS    = $9C           ; pointer (bank 0): the room's lanterns' columns
SCREEN_COL      = $4E           ; the screen's left column, 16 pixels each
SCREEN_RIGHT    = $4F           ; the column one screen further
LANTERN_BITS    = $C0           ; the lantern slots in use
LANTERN_X       = $04D9
.ifndef DROP_LEFT
DROP_LEFT       = $D989         ; drop_lantern_left
.endif
.ifndef DROP_RIGHT
DROP_RIGHT      = $D98E         ; drop_lantern_right
.endif

; The hack's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites)
WV_MOBJ         = EXT + $201    ; margin the enemies live in (0: the option off)
WV_K            = EXT + $202    ; columns of 16 pixels the list is read ahead
WV_LOL          = EXT + $203    ; the band objects live in: [LO, HI), signed 16-bit
WV_LOH          = EXT + $204
WV_HIL          = EXT + $205
WV_HIH          = EXT + $206
WV_AWAKE        = EXT + $207    ; non-zero: made ahead awake (margin_freeze off)
WV_REACH        = EXT + $208    ; non-zero: Ryu's attacks reach the margins
WV_TINT_ON      = EXT + $209    ; the tint of the sleepers
WV_RESERVE      = EXT + $20A    ; margin_reserve
WV_SLOTLESS     = EXT + $20B    ; margin_freeze_slotless (and asleep)
WV_EDGE         = EXT + $20C    ; the entries behind the camera made at the wide view's edge
WV_OH           = EXT + $20D    ; the drawn object's high byte of x
WV_D16          = EXT + $20E    ; non-zero while a margin-able object is drawn
WV_TINT         = EXT + $20F    ; its pieces' flags
WV_D            = EXT + $210    ; the match's columns ahead (0: the game's own)
WV_X8           = EXT + $211    ; the entry's x as the game places it
WV_TR           = EXT + $212    ; non-zero during a translated turn
WV_OFL          = EXT + $213    ; its offset: 16-bit x less the x the turn sees
WV_OFH          = EXT + $214
WV_SX           = EXT + $215    ; Ryu's x before it
WV_BITS         = EXT + $216    ; the slots in use before it
WV_HP           = EXT + $217
WV_T0           = EXT + $218    ; scratch
WV_T1           = EXT + $219
WV_T2           = EXT + $21A
WV_T3           = EXT + $21B
WV_BL           = EXT + $21C    ; a 16-bit x tested against the band
WV_BH           = EXT + $21D
WV_PO           = EXT + $21E    ; a piece's offset
WV_MX           = EXT + $21F    ; the list's registers kept
WV_MY           = EXT + $220
WV_XL           = EXT + $221    ; a made-ahead entry's 16-bit x
WV_XH           = EXT + $222
WV_ROW          = EXT + $223
WV_BANK         = EXT + $224
WV_S13          = EXT + $225
WV_S14          = EXT + $226
WV_RI           = EXT + $227
WV_DL           = EXT + $228
WV_DH           = EXT + $229
WV_TMASK        = EXT + $22A
WV_OUT          = EXT + $22B    ; non-zero during the turn of an enemy outside the screen
WV_LD           = EXT + $22C    ; a lantern's columns ahead (0: the game's own)
WX_HI           = EXT + $230    ; per slot: the high byte of its 16-bit screen x
SLEEP           = EXT + $238    ; per slot: 2 made ahead asleep (its first turn to run), 1 asleep
TH_HI           = EXT + $240    ; per thrown weapon: the high byte of its x
TS_X            = EXT + $244    ; their x kept during a hit test
EARLY           = EXT + $248    ; a bit per list entry: made ahead (not again in the window)
RC_E            = EXT + $250    ; per picture: its list entry + 1 (0: none),
RC_XL           = EXT + $258    ; its x in the room, 16-bit,
RC_XH           = EXT + $260
RC_Y            = EXT + $268    ; its y,
RC_P            = EXT + $270    ; picture
RC_F            = EXT + $278    ; and facing (flip, palette)
LH_HI           = EXT + $280    ; per lantern: the high byte of its x
WV_TF           = EXT + $284    ; the frame of the probes' values below
WV_SCL          = EXT + $285    ; the screen's left column in the room
WV_SCH          = EXT + $286
WV_WMAX         = EXT + $287    ; the room's last column of 16 pixels
WV_RBL          = EXT + $288    ; its layout's address
WV_RBH          = EXT + $289
WV_CW           = EXT + $28A    ; the last byte read: its column ($FF: none), row and byte
WV_CR           = EXT + $28B
WV_CB           = EXT + $28C
KILLED          = EXT + $290    ; a bit per list entry: made ahead and killed before its column
WV_RCH          = EXT + $294    ; frames left without a camera report after a room's load

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The NMI's call of the sounds ($F9FB, in place of JSR $8000, bank 3 mapped), after its two reads
; of the pad, so that their time is the game's: the margin and the CPU time.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @lines
    LDA      #$FF
    BNE      @clock
@lines:
    LDA      #HACK_LINES_0
    LDY      WV_MOBJ
    BEQ      @clock
    LDA      #HACK_LINES
    LDY      WV_AWAKE
    BEQ      @clock
    LDA      #HACK_LINES_AWAKE
@clock:
    STA      WIDE_OVERCLOCK
    JMP      PLAY_SOUNDS

; ---------------------------------------------------------------------------------------------
; The sprite build's start (draw_all $EB69, in place of JSR clear_sprites): the high bytes kept
; per sprite page and this page's cleared, then the settings the next frame's enemies use.
wide_draw_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @mo
    LDA      WV_M
@mo:
    STA      WV_MOBJ
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_K
    SEC                             ; LO = 8 - MO, HI = 248 + MO
    LDA      #$08
    SBC      WV_MOBJ
    STA      WV_LOL
    LDA      #$00
    SBC      #$00
    STA      WV_LOH
    CLC
    LDA      #$F8
    ADC      WV_MOBJ
    STA      WV_HIL
    LDA      #$00
    ADC      #$00
    STA      WV_HIH
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    STA      WV_TINT_ON
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    STA      WV_RESERVE
    LDA      #$00
    STA      WV_AWAKE
    STA      WV_REACH
    STA      WV_EDGE
    STA      WV_SLOTLESS
    LDA      WV_MOBJ
    BEQ      @flags
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    EOR      #OPT_FREEZE
    STA      WV_AWAKE
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    EOR      #OPT_ATTACKS_4_3
    STA      WV_REACH
    LDA      #$01                   ; the entries behind the camera at the wide view's edge (the
    STA      WV_EDGE                ; game has no generators: part of margin_enemies)
    LDA      WV_AWAKE
    BNE      @flags
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    STA      WV_SLOTLESS
@flags:
    LDY      #$02                   ; a thrown weapon no longer out: its high byte 0
@thrown:
    LDA      THROWN
    AND      BIT_MASK,y
    BNE      @out
    STA      TH_HI,y
@out:
    DEY
    BPL      @thrown
    JMP      CLEAR_SPRITES

; ---------------------------------------------------------------------------------------------
; C set when the 16-bit x WV_BH:WV_BL is outside [LO, HI).
band:
    LDA      WV_BL
    CMP      WV_LOL
    LDA      WV_BH
    SBC      WV_LOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @outside
    LDA      WV_BL
    CMP      WV_HIL
    LDA      WV_BH
    SBC      WV_HIH
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @outside
    CLC
    RTS
@outside:
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; A slot taken (alloc_enemy $E2BA, in place of LDA $E66F,X / ORA $73 / STA $73 / TXA / RTS): on
; the screen, awake.
wide_alloc:
    LDA      BIT_MASK,x
    ORA      ENEMY_BITS
    STA      ENEMY_BITS
    LDA      #$00
    STA      WX_HI,x
    STA      SLEEP,x
    TXA
    RTS

; A room loaded (load_room $EA97, in place of JSR free_all_enemies): no picture, no entry made
; ahead, every slot on the screen.
wide_room:
    LDX      #$07
    LDA      #$00
@slots:
    STA      WX_HI,x
    STA      SLEEP,x
    STA      RC_E,x
    DEX
    BPL      @slots
    STA      EARLY
    STA      EARLY + 1
    STA      EARLY + 2
    STA      EARLY + 3
    STA      KILLED
    STA      KILLED + 1
    STA      KILLED + 2
    STA      KILLED + 3
    LDA      #$02                   ; the room's frame and the next: no camera report
    STA      WV_RCH
    JMP      FREE_ALL

; ---------------------------------------------------------------------------------------------
; One enemy's turn (run_enemies $DD54, in place of JSR enemy_turn). On the screen, the game's
; turn (the probes of the ground under it are made 16-bit by wide_tile).
wide_turn:
    LDA      SLOT_FLAGS,x           ; dying (not a shot): its entry's made-ahead copy killed
    AND      #$12
    CMP      #$10
    BNE      @alive
    JSR      mark_killed
@alive:
    LDA      WX_HI,x
    BNE      @margin
    LDY      WV_MOBJ                ; with margins, x in [0, 8) or [248, 256) is outside too: the
    BEQ      @screen                ; game's 8-bit turn would wrap its distances across the screen
    LDA      ENEMY_X,x
    CMP      #$08
    BCC      @live
    CMP      #$F8
    BCS      @live
@screen:
    LDA      #$00
    STA      SLEEP,x                ; on the screen: awake
    STA      WV_OUT
.ifdef FORCE_TRANSLATE
    LDA      WV_MOBJ
    BEQ      @game
    JMP      translated_turn
.endif
@game:
    LDA      #$00
    STA      WV_TR
    JMP      ENEMY_TURN
@margin:
    LDY      WV_MOBJ
    BNE      @live
    JMP      FREE_ENEMY             ; the margins turned off
@live:
    LDA      #$01
    STA      WV_OUT
    LDA      SLEEP,x
    BEQ      translated_turn
    CMP      #$02
    BNE      @asleep
    LDA      #$01                   ; made asleep: its first turn (its start) runs
    STA      SLEEP,x
    JMP      translated_turn
@asleep:
    LDA      WV_SLOTLESS
    BEQ      @hits
    LDA      WV_REACH               ; the attacks reaching the margins: kept in its slot while
    BEQ      @picture               ; one could hit it
    LDA      ENEMY_X,x
    STA      WV_BL
    LDA      WX_HI,x
    STA      WV_BH
    JSR      attack_near
    BCS      @hits
@picture:
    JSR      capture
    BCS      @rts
@hits:
    LDA      WV_REACH
    BEQ      @rts
    JMP      hit_only
@rts:
    RTS

; Enemy X dying: its entry marked killed when it was made ahead (EARLY), so that the game does
; not make it again at its column (the original never has that copy). X kept.
mark_killed:
    STX      WV_T1
    LDA      ENEMY_ENTRY,x
    STA      WV_T0
    AND      #$07
    TAX
    LDA      BIT_MASK,x
    STA      WV_T2
    LDA      WV_T0
    LSR      A
    LSR      A
    LSR      A
    TAY
    LDA      EARLY,y
    AND      WV_T2
    BEQ      @back
    ORA      KILLED,y
    STA      KILLED,y
@back:
    LDX      WV_T1
    RTS

; The turn of enemy X translated: Ryu and it put on the screen the same distance apart.
translated_turn:
    JSR      translate
    LDA      #$01
    STA      WV_TR
    JSR      ENEMY_TURN
    LDA      #$00
    STA      WV_TR
    JMP      untranslate

; Ryu at 128 - d / 2 and enemy X d further (d its 16-bit x less Ryu's, at most 120 either way:
; the game's 8-bit differences are signed, farther is far for all of them);
; WV_OF = its 16-bit x less the x it is put at.
translate:
    LDA      RYU_X
    STA      WV_SX
    LDA      ENEMY_BITS
    STA      WV_BITS
    SEC
    LDA      ENEMY_X,x
    SBC      RYU_X
    STA      WV_DL
    LDA      WX_HI,x
    SBC      #$00
    STA      WV_DH
    BMI      @left
    BNE      @right_far
    LDA      WV_DL
    CMP      #121
    BCC      @placed
@right_far:
    LDA      #120
    STA      WV_DL
    LDA      #$00
    STA      WV_DH
    BEQ      @placed
@left:
    CMP      #$FF
    BNE      @left_far
    LDA      WV_DL
    CMP      #$88
    BCS      @placed
@left_far:
    LDA      #$88
    STA      WV_DL
    LDA      #$FF
    STA      WV_DH
@placed:
    LDA      WV_DH
    CMP      #$80
    LDA      WV_DL
    ROR      A
    STA      WV_T0
    SEC
    LDA      #$80
    SBC      WV_T0
    STA      RYU_X
    CLC
    ADC      WV_DL
    STA      WV_T1
    SEC
    LDA      ENEMY_X,x
    SBC      WV_T1
    STA      WV_OFL
    LDA      WX_HI,x
    SBC      #$00
    STA      WV_OFH
    LDA      WV_T1
    STA      ENEMY_X,x
    RTS

; After a translated turn: Ryu back, enemy X's 16-bit x from the x it moved to, the slots the
; turn took (its shots) moved by the same offset.
untranslate:
    LDA      WV_SX
    STA      RYU_X
    LDA      ENEMY_BITS
    AND      BIT_MASK,x
    BEQ      @made
    CLC
    LDA      ENEMY_X,x
    ADC      WV_OFL
    STA      ENEMY_X,x
    LDA      #$00
    ADC      WV_OFH
    STA      WX_HI,x
@made:
    LDA      WV_BITS
    EOR      #$FF
    AND      ENEMY_BITS
    STA      WV_T0
    BEQ      @rts
    STX      WV_T1
    LDX      #$07
@slot:
    LDA      WV_T0
    AND      BIT_MASK,x
    BEQ      @next
    CLC
    LDA      ENEMY_X,x
    ADC      WV_OFL
    STA      ENEMY_X,x
    LDA      #$00
    ADC      WV_OFH
    STA      WX_HI,x
@next:
    DEX
    BPL      @slot
    LDX      WV_T1
@rts:
    RTS

; An asleep enemy with the attacks reaching the margins: only the hits of Ryu's attacks, tested
; translated (enemy_turn's end, $DDE9, its flags and facing loaded as the turn loads them); hit,
; it wakes.
hit_only:
    JSR      translate
    LDA      SLOT_FLAGS,x
    STA      ENEMY_FLAGS
    LDA      SLOT_FACING,x
    STA      FACING
    LDA      ENEMY_HP,x
    STA      WV_HP
    LDA      #$01
    STA      WV_TR
    JSR      AFTER_TOUCH
    LDA      #$00
    STA      WV_TR
    JSR      untranslate
    LDA      ENEMY_BITS
    AND      BIT_MASK,x
    BEQ      @rts
    LDA      ENEMY_HP,x
    CMP      WV_HP
    BNE      @wake
    LDA      SLOT_FLAGS,x
    AND      #$10
    BEQ      @rts
@wake:
    LDA      #$00
    STA      SLEEP,x
@rts:
    RTS

; An asleep enemy made a picture (margin_freeze_slotless): its entry, place in the room, y,
; picture and facing kept, its slot freed as the game frees one (the entry's bit cleared: the
; game makes it again at its own column, where the picture goes). C set when done.
capture:
    LDY      #RECORDS - 1
@find:
    LDA      RC_E,y
    BEQ      @got
    DEY
    BPL      @find
    CLC
    RTS
@got:
    LDA      ENEMY_ENTRY,x
    CLC
    ADC      #$01
    STA      RC_E,y
    CLC
    LDA      ENEMY_X,x
    ADC      STAGE_X
    STA      RC_XL,y
    LDA      WX_HI,x
    ADC      STAGE_X_HI
    STA      RC_XH,y
    LDA      ENEMY_Y,x
    STA      RC_Y,y
    LDA      ENEMY_POSE,x
    STA      RC_P,y
    LDA      SLOT_FACING,x
    STA      RC_F,y
    JSR      FREE_ENEMY
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; An enemy's own move across (move_x $E05E, reached by JMP in place of LDA $0460,X / ADC $0450,X
; / CMP #$08 / BCC / CMP #$F8 / BCS / STA $0460,X / RTS; the carry of the fraction's add in):
; removed outside [LO, HI) of its 16-bit x.
wide_move_x:
    LDY      WV_MOBJ
    BNE      @wide
    LDA      ENEMY_X,x
    ADC      ENEMY_XSPD,x
    CMP      #$08
    BCC      @gone
    CMP      #$F8
    BCS      @gone
    STA      ENEMY_X,x
    RTS
@gone:
    JMP      FREE_ENEMY
@wide:
    PHP
    LDY      #$00
    LDA      ENEMY_XSPD,x
    BPL      @sign
    DEY
@sign:
    STY      WV_T2
    PLP
    LDA      ENEMY_X,x
    ADC      ENEMY_XSPD,x
    STA      WV_T0                  ; the new x (as the turn sees it)
    LDA      #$00
    LDY      WV_TR
    BNE      @high
    LDA      WX_HI,x
@high:
    ADC      WV_T2
    STA      WV_T1
    LDA      WV_T0                  ; its 16-bit x
    STA      WV_BL
    LDA      WV_T1
    STA      WV_BH
    LDY      WV_TR
    BEQ      @test
    CLC
    LDA      WV_T0
    ADC      WV_OFL
    STA      WV_BL
    LDA      WV_T1
    ADC      WV_OFH
    STA      WV_BH
@test:
    JSR      band
    BCS      @gone
    LDA      WV_T0
    STA      ENEMY_X,x
    LDY      WV_TR
    BNE      @rts
    LDA      WV_T1
    STA      WX_HI,x
@rts:
    RTS

; The scroll right moves enemy X left (scroll_right $F28D, in place of LDA $0460,X / SBC $AD /
; STA $0460,X / BCS / JSR free_enemy; the borrow of the fraction in): removed outside [LO, HI).
wide_scroll_right:
    LDY      WV_MOBJ
    BNE      @wide
    LDA      ENEMY_X,x
    SBC      SPEED_X
    STA      ENEMY_X,x
    BCS      @rts
    JMP      FREE_ENEMY
@wide:
    LDA      ENEMY_X,x
    SBC      SPEED_X
    STA      ENEMY_X,x
    STA      WV_BL
    LDA      WX_HI,x
    SBC      #$00
    STA      WX_HI,x
    STA      WV_BH
    JSR      band
    BCC      @rts
    JMP      FREE_ENEMY
@rts:
    RTS

; The scroll left (scroll_left $F3BF, in place of LDA $0460,X / ADC $AD / STA $0460,X / BCC /
; JSR free_enemy / CMP #$F8 / BCC / JSR free_enemy; the carry of the fraction in).
wide_scroll_left:
    LDY      WV_MOBJ
    BNE      @wide
    LDA      ENEMY_X,x
    ADC      SPEED_X
    STA      ENEMY_X,x
    BCS      @gone
    CMP      #$F8
    BCS      @gone
    RTS
@gone:
    JMP      FREE_ENEMY
@wide:
    LDA      ENEMY_X,x
    ADC      SPEED_X
    STA      ENEMY_X,x
    STA      WV_BL
    LDA      WX_HI,x
    ADC      #$00
    STA      WX_HI,x
    STA      WV_BH
    JSR      band
    BCS      @gone
    RTS

; ---------------------------------------------------------------------------------------------
; Ryu's thrown weapons. Their move (move_one_thrown $D81F, in place of LDA $04BB,X / ADC $04C1,X
; / CMP #$08 / BCC / CMP #$F8 / BCS / STA $04BB,X, the CLC before): C set when the weapon is
; lost. With the attacks reaching the margins, in [LO, HI) of a 16-bit x.
wide_thrown_move:
    LDY      WV_REACH
    BNE      @wide
    LDA      TH_HI,x                ; in a margin the attacks no longer reach: lost
    BNE      @lost
    LDA      THROWN_X,x
    ADC      THROWN_SPD,x
    CMP      #$08
    BCC      @lost
    CMP      #$F8
    BCS      @lost
    STA      THROWN_X,x
    CLC
    RTS
@lost:
    SEC
    RTS
@wide:
    LDY      #$00
    LDA      THROWN_SPD,x
    BPL      @sign
    DEY
@sign:
    STY      WV_T2
    CLC
    LDA      THROWN_X,x
    ADC      THROWN_SPD,x
    STA      WV_BL
    LDA      TH_HI,x
    ADC      WV_T2
    STA      WV_BH
    JSR      band
    BCS      @lost
    LDA      WV_BL
    STA      THROWN_X,x
    LDA      WV_BH
    STA      TH_HI,x
    CLC
    RTS

; The scroll right (scroll_right $F2A7, in place of LDA $04BB,X / SBC $AD / STA $04BB,X / BCS /
; JSR lose_thrown; SEC before).
wide_thrown_right:
    LDY      WV_REACH
    BNE      @wide
    LDA      TH_HI,x
    BNE      @lose
    LDA      THROWN_X,x
    SBC      SPEED_X
    STA      THROWN_X,x
    BCS      @rts
@lose:
    JMP      LOSE_THROWN
@wide:
    LDA      THROWN_X,x
    SBC      SPEED_X
    STA      THROWN_X,x
    STA      WV_BL
    LDA      TH_HI,x
    SBC      #$00
    STA      TH_HI,x
    STA      WV_BH
    JSR      band
    BCC      @rts
    JMP      LOSE_THROWN
@rts:
    RTS

; The scroll left (scroll_left $F3E0, in place of LDA $04BB,X / ADC $AD / STA $04BB,X / BCC /
; JSR lose_thrown; CLC before).
wide_thrown_left:
    LDY      WV_REACH
    BNE      @wide
    LDA      TH_HI,x
    BNE      @lose
    LDA      THROWN_X,x
    ADC      SPEED_X
    STA      THROWN_X,x
    BCC      @rts
@lose:
    JMP      LOSE_THROWN
@wide:
    LDA      THROWN_X,x
    ADC      SPEED_X
    STA      THROWN_X,x
    STA      WV_BL
    LDA      TH_HI,x
    ADC      #$00
    STA      TH_HI,x
    STA      WV_BH
    JSR      band
    BCC      @rts
    JMP      LOSE_THROWN
@rts:
    RTS

; Its drawing (draw_thrown $D87B, in place of JSR draw_thrown_pic; X its slot).
wide_thrown_draw:
    LDA      WV_REACH
    BEQ      @plain
    LDA      TH_HI,x
    STA      WV_OH
    LDA      #$00
    STA      WV_TINT
    LDA      #$01
    STA      WV_D16
    JSR      THROWN_PIC
    LDA      #$00
    STA      WV_D16
    RTS
@plain:
    LDA      TH_HI,x                ; in a margin just turned off: not drawn (lost at its move)
    BNE      @hidden
    JMP      THROWN_PIC
@hidden:
    RTS

; ---------------------------------------------------------------------------------------------
; The hits of Ryu's attacks on enemy X (enemy_turn): an enemy outside [0, 256) (a high byte) is
; hit only when the attacks reach the margins; one at x 0-7 or 248-255 (translated, so that the
; tests do not wrap) is hit as on the screen, as it can touch Ryu. The sword ($DDF3, in place of JSR
; sword_hit) and the spinning sword or fire wheel ($DE02, JSR spin_hit) see it translated.
wide_sword:
    LDA      WX_HI,x                ; outside [0, 256): the 4:3 attacks skip it
    BEQ      @hit
    LDA      WV_REACH
    BNE      @hit
    RTS
@hit:
    JMP      SWORD_HIT

wide_spin:
    LDA      WX_HI,x                ; outside [0, 256): the 4:3 attacks skip it
    BEQ      @hit
    LDA      WV_REACH
    BNE      @hit
    RTS
@hit:
    JMP      SPIN_HIT

; The thrown weapons ($DE1D, in place of JSR thrown_hit): their x put where the turn sees the
; target (16-bit x less the translation's offset), one in another margin put far from it.
wide_thrown_hit:
    LDA      WX_HI,x                ; outside [0, 256): the 4:3 attacks skip it
    BEQ      @test
    LDA      WV_REACH
    BNE      @test
    RTS
@test:
    LDA      WV_TR
    ORA      WV_REACH
    BNE      @wide
    JMP      THROWN_HIT
@wide:
    LDA      THROWN
    AND      #$07
    STA      WV_TMASK
    LDY      #$02
@put:
    LDA      WV_TMASK
    AND      BIT_MASK,y
    BEQ      @next
    LDA      THROWN_X,y
    STA      TS_X,y
    LDA      WV_TR
    BEQ      @screen
    SEC
    LDA      THROWN_X,y
    SBC      WV_OFL
    STA      WV_T0
    LDA      TH_HI,y
    SBC      WV_OFH
    JMP      @have
@screen:
    LDA      THROWN_X,y
    STA      WV_T0
    LDA      TH_HI,y
@have:
    STA      WV_T1
    SEC                             ; within 128 pixels of the target (as the turn sees it)
    LDA      WV_T0
    SBC      ENEMY_X,x
    LDA      WV_T1
    SBC      #$00
    BEQ      @right
    CMP      #$FF
    BNE      @far
    LDA      WV_T0
    SEC
    SBC      ENEMY_X,x
    BMI      @seen
    BPL      @far
@right:
    LDA      WV_T0
    SEC
    SBC      ENEMY_X,x
    BPL      @seen
@far:
    LDA      ENEMY_X,x              ; elsewhere: far from the target
    EOR      #$80
    STA      WV_T0
@seen:
    LDA      WV_T0
    STA      THROWN_X,y
@next:
    DEY
    BPL      @put
    JSR      THROWN_HIT
    LDY      #$02
@back:
    LDA      WV_TMASK
    AND      BIT_MASK,y
    BEQ      @kept
    LDA      TS_X,y
    STA      THROWN_X,y
@kept:
    DEY
    BPL      @back
    RTS

; ---------------------------------------------------------------------------------------------
; The background under enemy X (sense_floor $E0AF, $E0BD, $E0D2, $E0E0, in place of JSR
; tile_at): A its probe's x (the fine scroll, the enemy's x and a width), $02 its y; Y the
; ground nibble back. In a translated turn the probe is at the enemy's 16-bit x plus its offset
; from it; on the screen the game's ring of columns, past it the room's layout as load_ground
; copies it into the ring (bank 0: the room's columns of 32 pixels, 6 blocks each, a block's
; two bytes for its left and right 16 pixels, a nibble each 16 pixels down).
wide_tile:
    LDY      WV_MOBJ
    BNE      @wide
    JMP      TILE_AT
@wide:
    SEC
    SBC      ENEMY_X,x
    STA      WV_T0                  ; the probe's offset from the enemy (signed)
    LDY      #$00
    AND      #$80
    BEQ      @positive
    DEY
@positive:
    STY      WV_T1
    LDA      ENEMY_X,x              ; the enemy's 16-bit x (translated: plus the offset)
    STA      WV_BL
    LDA      #$00
    STA      WV_BH
    LDY      WV_TR
    BEQ      @offset
    CLC
    LDA      ENEMY_X,x
    ADC      WV_OFL
    STA      WV_BL
    LDA      #$00
    ADC      WV_OFH
    STA      WV_BH
@offset:
    CLC
    LDA      WV_BL
    ADC      WV_T0
    STA      WV_BL
    LDA      WV_BH
    ADC      WV_T1
    STA      WV_BH
.ifdef LAYOUT_CHECK
    BNE      @layout
    LDA      WV_BL                  ; a test build: the ring against the layout, on the screen
    STA      EXT + $2F1
    LDA      $02
    STA      EXT + $2F2
    LDA      WV_BL
    JSR      TILE_AT
    STY      EXT + $2F3
    LDA      #$00
    STA      WV_BH
    LDA      EXT + $2F1
    STA      WV_BL
    JSR      @layout
    STY      EXT + $2F4
    CPY      EXT + $2F3
    BEQ      @same
    INC      EXT + $2F0
    LDA      EXT + $2F1
    STA      EXT + $2F5
    LDA      EXT + $2F2
    STA      EXT + $2F6
    LDA      EXT + $2F3
    STA      EXT + $2F7
    LDA      EXT + $2F4
    STA      EXT + $2F8
@same:
    LDY      EXT + $2F3
    TYA
    RTS
.else
.ifndef FORCE_LAYOUT
    BNE      @layout
    LDA      WV_BL
    JMP      TILE_AT
.endif
.endif
@layout:
    LDA      WV_BH                  ; its column of 16 pixels on the screen (floor; the high
    ASL      A                      ; byte is $FF, 0 or 1)
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T0
    LDA      WV_BL
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_T0
    STA      WV_BL
    LDA      WV_BH
    BPL      @sign
    LDA      #$FF
    BNE      @signed
@sign:
    LDA      #$00
@signed:
    STA      WV_BH
    LDA      NMI_COUNT              ; the frame's screen column, last column and room's layout
    CMP      WV_TF
    BEQ      @frame
    JSR      tile_frame
@frame:
    CLC                             ; the room's column of 16 pixels
    LDA      WV_BL
    ADC      WV_SCL
    STA      WV_BL
    LDA      WV_BH
    ADC      WV_SCH
    BPL      @start                 ; before the room: its first column
    LDA      #$00
    STA      WV_BL
    BEQ      @row
@start:
    BNE      @last                  ; past its end: its last column
    LDA      WV_BL
    CMP      WV_WMAX
    BCC      @row
@last:
    LDA      WV_WMAX
    STA      WV_BL
@row:
    SEC                             ; the ring's row, as tile_at finds it (7: the next column's
    LDA      $02                    ; row 1)
    SBC      #$40
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      #$06
    BCC      @in
    SBC      #$06
    STA      WV_ROW
    LDA      WV_BL                  ; the next column, the room's last at most
    CMP      WV_WMAX
    BCS      @kept
    INC      WV_BL
@kept:
    LDA      WV_ROW
@in:
    STA      WV_ROW
    LDA      WV_BL                  ; the last one read again: its byte
    CMP      WV_CW
    BNE      @read
    LDA      WV_ROW
    CMP      WV_CR
    BNE      @read
    LDA      WV_CB
    JMP      @nibble
@read:
    LDA      WV_BL
    STA      WV_CW
    LDA      WV_ROW
    STA      WV_CR
    LDA      PRG_BANK
    STA      WV_BANK
    BEQ      @mapped
    LDA      #$00
    JSR      SET_PRG
@mapped:
    LDA      $13
    STA      WV_S13
    LDA      $14
    STA      WV_S14
    LDA      WV_BL                  ; the layout + 6 x its column of 32 pixels + the row
    AND      #$FE                   ; 2 c
    STA      WV_T0
    ASL      A
    STA      WV_T1                  ; 4 c (the low byte; c is at most 95)
    LDA      #$00
    ROL      A
    STA      WV_T2
    CLC
    LDA      WV_T0
    ADC      WV_T1
    STA      WV_T1
    LDA      WV_T2
    ADC      #$00
    STA      WV_T2                  ; 6 c
    CLC
    LDA      WV_T1
    ADC      WV_ROW
    STA      WV_T1
    BCC      @add
    INC      WV_T2
@add:
    CLC
    LDA      WV_RBL
    ADC      WV_T1
    STA      $13
    LDA      WV_RBH
    ADC      WV_T2
    STA      $14
    LDY      #$00
    LDA      ($13),y                ; the block
    ASL      A
    STA      WV_T0
    LDA      #$00
    ROL      A
    STA      WV_T1
    LDA      WV_BL                  ; its byte for this 16-pixel half
    AND      #$01
    ORA      WV_T0
    TAY
    LDA      GROUND_TABLE
    STA      $13
    CLC
    LDA      GROUND_TABLE + 1
    ADC      WV_T1
    STA      $14
    LDA      ($13),y
    STA      WV_CB
    LDA      WV_S13
    STA      $13
    LDA      WV_S14
    STA      $14
    LDA      WV_BANK
    BEQ      @mapped_back
    JSR      SET_PRG
@mapped_back:
    LDA      WV_CB
@nibble:
    STA      WV_T0
    LDA      $02
    AND      #$10
    BNE      @low
    LDA      WV_T0
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    RTS
@low:
    LDA      WV_T0
    AND      #$0F
    TAY
    RTS

; Once a frame (wide_tile): the screen's left column in the room (stage_x / 16), the room's
; last column of 16 pixels, its layout's address (bank 0 mapped), and no byte kept.
tile_frame:
    STA      WV_TF
    LDA      STAGE_X_HI
    STA      WV_SCH
    LDA      STAGE_X
    LSR      WV_SCH
    ROR      A
    LSR      WV_SCH
    ROR      A
    LSR      WV_SCH
    ROR      A
    LSR      WV_SCH
    ROR      A
    STA      WV_SCL
    LDA      SCROLL_PAGES
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ORA      #$0F
    STA      WV_WMAX
    LDA      #$FF
    STA      WV_CW
    LDA      PRG_BANK
    PHA
    BEQ      @mapped
    LDA      #$00
    JSR      SET_PRG
@mapped:
    LDA      ROOM
    ASL      A
    TAY
    LDA      ROOM_GROUND,y
    STA      WV_RBL
    LDA      ROOM_GROUND + 1,y
    STA      WV_RBH
    PLA
    BEQ      @back
    JSR      SET_PRG
@back:
    RTS


; ---------------------------------------------------------------------------------------------
; The room's list (spawn_enemies $E595, in place of LDA ($96),Y / CMP $00 / BNE): Z set when
; entry Y is made now. The game's own: its column the test's ($00). Ahead: an entry of the edge
; the camera goes to, d = 1 to K columns before the game's, while its place now (16 d pixels
; further, where the game will make it) is in a margin and in the band, not made ahead already
; since it came in the window, and (margin_reserve) three slots or more free. X, Y, $00-$06 kept.
wide_match:
    STX      WV_MX
    STY      WV_MY
    LDA      #$00
    STA      WV_D
    LDA      (LIST_COLS),y
    CMP      $00
    BNE      @not_own
    JMP      match_own
@not_own:
    LDX      WV_K
    BNE      @k_on
    JMP      match_no
@k_on:
    BIT      SCROLL_FLAGS
    BMI      @leftward
    SEC
    SBC      $00
    JMP      @ahead
@leftward:
    STA      WV_T0
    SEC
    LDA      $00
    SBC      WV_T0
@ahead:
    BCS      @not_passed
    JMP      match_clear
@not_passed:
    CMP      WV_K
    BEQ      @window
    BCC      @window
    JMP      match_clear
@window:
    STA      WV_D
    LDA      (LIST_PLACES),y        ; its x as the game will place it
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    BIT      $04
    BPL      @x8
    EOR      #$FF
    CLC
    ADC      #$01
@x8:
    STA      WV_X8
    LDA      WV_D                   ; 16 d
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T0
    LDA      STAGE_X
    AND      #$0F
    STA      WV_T1
    BIT      SCROLL_FLAGS
    BMI      @left
    LDA      WV_X8                  ; going right, the right edge's: x8 + 16 d - fine
    CMP      #$80
    BCS      @right_edge
    JMP      match_clear
@right_edge:
    CLC
    ADC      WV_T0
    STA      WV_XL
    LDA      #$00
    ADC      #$00
    STA      WV_XH
    SEC
    LDA      WV_XL
    SBC      WV_T1
    STA      WV_XL
    LDA      WV_XH
    SBC      #$00
    STA      WV_XH
    BNE      @place
    JMP      match_no
@left:
    LDA      WV_X8                  ; going left, the left edge's: x8 - 16 d + 15 - fine
    CMP      #$80
    BCC      @left_in
    JMP      match_clear
@left_in:
    SEC
    SBC      WV_T0
    STA      WV_XL
    LDA      #$00
    SBC      #$00
    STA      WV_XH
    CLC
    LDA      WV_XL
    ADC      #$0F
    STA      WV_XL
    LDA      WV_XH
    ADC      #$00
    STA      WV_XH
    SEC
    LDA      WV_XL
    SBC      WV_T1
    STA      WV_XL
    LDA      WV_XH
    SBC      #$00
    STA      WV_XH
    BPL      match_no
@place:
    LDA      WV_XL
    STA      WV_BL
    LDA      WV_XH
    STA      WV_BH
    JSR      band
    BCS      match_no
    JSR      early_bit
    AND      EARLY,x
    BNE      match_no
.ifdef ALL_WAIT
    JMP      match_no
.endif
    LDA      WV_RESERVE
    BEQ      @yes
    LDA      ENEMY_BITS             ; three free slots or more
    LDX      #$00
    LDY      #$08
@count:
    ASL      A
    BCS      @used
    INX
@used:
    DEY
    BNE      @count
    CPX      #$03
    BCC      match_no
@yes:
    LDX      WV_MX
    LDY      WV_MY
    LDA      #$00
    RTS
match_own:
    JSR      early_bit              ; made ahead and killed before it: the game's copy not made
    AND      KILLED,x               ; (kept while its column is the test's: cleared when the
    BEQ      @made                  ; camera leaves it, match_clear)
    JMP      match_no
@made:
    JSR      early_clear
    LDX      WV_MX
    LDY      WV_MY
    LDA      #$00
    RTS
match_clear:
    JSR      early_clear
    JSR      early_bit
    EOR      #$FF
    AND      KILLED,x
    STA      KILLED,x
match_no:
    LDX      WV_MX
    LDY      WV_MY
    LDA      #$01
    RTS

; Entry WV_MY's bit of EARLY: A its mask, X its byte.
early_bit:
    LDA      WV_MY
    AND      #$07
    TAX
    LDA      BIT_MASK,x
    PHA
    LDA      WV_MY
    LSR      A
    LSR      A
    LSR      A
    TAX
    PLA
    RTS

early_clear:
    JSR      early_bit
    EOR      #$FF
    AND      EARLY,x
    STA      EARLY,x
    RTS

; The x of an entry made (place_enemy $E5E2, in place of STA $0460,X; A the game's x, X the slot,
; Y the entry): made ahead, its place in the margin (asleep with margin_freeze); the game's own
; at the screen's edge behind the camera, with the objects' margin, at the wide view's edge (the
; 8 pixels the game leaves it before its removal kept); a picture of the entry dropped.
wide_spawn_x:
    STA      ENEMY_X,x
    LDA      #$00
    STA      WX_HI,x
    STA      SLEEP,x
    STY      WV_MY
    INY
    TYA
    LDY      #RECORDS - 1
@picture:
    CMP      RC_E,y
    BNE      @other
    PHA
    LDA      #$00
    STA      RC_E,y
    PLA
@other:
    DEY
    BPL      @picture
    LDY      WV_MY
    LDA      WV_D
    BNE      @ahead
    LDA      WV_EDGE
    BEQ      @rts
    LDA      ENEMY_X,x
    BIT      SCROLL_FLAGS
    BMI      @behind_right
    CMP      #$20                   ; going right, an entry at the left edge
    BCS      @rts
    SEC
    SBC      WV_MOBJ
    STA      ENEMY_X,x
    LDA      #$00
    SBC      #$00
    STA      WX_HI,x
@rts:
    RTS
@behind_right:
    CMP      #$E0                   ; going left, one at the right edge
    BCC      @rts
    CLC
    ADC      WV_MOBJ
    STA      ENEMY_X,x
    LDA      #$00
    ADC      #$00
    STA      WX_HI,x
    RTS
@ahead:
    LDA      WV_XL
    STA      ENEMY_X,x
    LDA      WV_XH
    STA      WX_HI,x
    STX      WV_T3
    JSR      early_bit
    ORA      EARLY,x
    STA      EARLY,x
    LDX      WV_T3
    LDY      WV_MY
    LDA      WV_AWAKE
    BNE      @rts
    LDA      #$02
    STA      SLEEP,x
    RTS

; ---------------------------------------------------------------------------------------------
; The enemies' sprites (draw_enemies $F18C, in place of JSR draw_sprite; X the slot): the
; enemy's high byte of x and its tint for draw_sprite's pieces.
wide_draw_enemy:
    LDA      WV_MOBJ
    BEQ      @plain
    LDA      WX_HI,x
    STA      WV_OH
    LDA      SLEEP,x
    BEQ      @tint
    LDA      WV_TINT_ON
    BEQ      @tint
    LDA      #$01
@tint:
    STA      WV_TINT
    LDA      #$01
    STA      WV_D16
    JSR      DRAW_SPRITE
    LDA      #$00
    STA      WV_D16
    RTS
@plain:
    JMP      DRAW_SPRITE

; A piece to the right of the origin (draw_sprite $F7B3, reached by JMP in place of CLC / ADC $36
; / STA $0203,X / BCS / BCC; A its offset, X its OAM offset).
wide_piece_right:
    STA      WV_PO
    LDA      WV_D16
    BNE      @wide
    LDA      WV_PO
    CLC
    ADC      $36
    STA      OAM_X,x
    BCS      @hide
    JMP      PIECE_TOP
@hide:
    JMP      HIDE_PIECE
@wide:
    CLC
    LDA      WV_PO
    ADC      $36
    STA      WV_BL
    LDA      WV_OH
    ADC      #$00
    STA      WV_BH
    JMP      piece_place

; A piece to the left (draw_sprite $F7BD, reached by JMP in place of EOR #$FF / CLC / ADC #1 /
; STA $3C / SEC / LDA $36 / SBC $3C / STA $0203,X / BCS; A its offset, negative).
wide_piece_left:
    STA      WV_PO
    LDA      WV_D16
    BNE      @wide
    LDA      WV_PO
    EOR      #$FF
    CLC
    ADC      #$01
    STA      $3C
    SEC
    LDA      $36
    SBC      $3C
    STA      OAM_X,x
    BCS      @top
    JMP      HIDE_PIECE
@top:
    JMP      PIECE_TOP
@wide:
    CLC
    LDA      $36
    ADC      WV_PO
    STA      WV_BL
    LDA      WV_OH
    ADC      #$FF
    STA      WV_BH
    ; falls through

; The piece at the 16-bit x WV_BH:WV_BL: on the screen or in a margin, its high byte and flags
; written; past the margins hidden as the game hides one past the edge.
piece_place:
    LDA      WV_BH
    BEQ      @show
    CMP      #$01
    BNE      @left
    LDA      WV_BL
    CMP      WV_M
    BCS      @hide
    BCC      @show
@left:
    CMP      #$FF
    BNE      @hide
    SEC
    LDA      #$F8
    SBC      WV_M
    BCC      @show                  ; a margin past 248: all of it
    STA      WV_T0
    LDA      WV_BL
    CMP      WV_T0
    BCC      @hide
@show:
    LDA      WV_BL
    STA      OAM_X,x
    LDA      WV_BH
    STA      WIDE_SPRHI,x
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,x
    JMP      PIECE_TOP
@hide:
    JMP      HIDE_PIECE

; The enemies drawn (draw_all $EB6F, in place of JSR draw_enemies), then the pictures of the
; sleepers kept without a slot, each at its place in the room less the camera, dropped past the
; band; drawn as draw_enemies draws an enemy (bank 2: the picture's pieces at $8000 + 2 n, its
; colours at $8200 + 2 n).
wide_draw_enemies:
    JSR      DRAW_ENEMIES
    LDX      #RECORDS - 1
@record:
    LDA      RC_E,x
    BEQ      @next
    LDA      WV_MOBJ
    BEQ      @drop
    SEC
    LDA      RC_XL,x
    SBC      STAGE_X
    STA      WV_BL
    LDA      RC_XH,x
    SBC      STAGE_X_HI
    STA      WV_BH
    JSR      band
    BCC      @draw
@drop:
    LDA      #$00
    STA      RC_E,x
    BEQ      @next
@draw:
    STX      WV_RI
    JSR      draw_record
    LDX      WV_RI
    LDA      WV_REACH               ; the attacks reaching the margins: one that could be hit
    BEQ      @next                  ; made again in a slot, asleep (hit_only tests it)
    JSR      record_slot
@next:
    DEX
    BPL      @record
    RTS

; Picture X back in a slot when one of Ryu's attacks could reach it: entry RC_E - 1 made the
; game's way (place_enemy, bank 2 mapped), at the picture's place, its first turn to run, then
; asleep. X kept.
record_slot:
    SEC
    LDA      RC_XL,x
    SBC      STAGE_X
    STA      WV_BL
    LDA      RC_XH,x
    SBC      STAGE_X_HI
    STA      WV_BH
    JSR      attack_near
    BCC      @rts
    LDA      ENEMY_BITS
    CMP      #$FF
    BEQ      @rts
    LDY      WV_RESERVE             ; margin_reserve: three free slots or more, as a spawn ahead
    BEQ      @free
    LDY      #$00
    STY      WV_T0
    LDY      #$08
@count:
    ASL      A
    BCS      @used
    INC      WV_T0
@used:
    DEY
    BNE      @count
    LDA      WV_T0
    CMP      #$03
    BCC      @rts
    LDA      ENEMY_BITS
@free:
    STA      WV_BITS
    LDA      WV_BL
    STA      WV_XL
    LDA      WV_BH
    STA      WV_XH
    LDA      $01
    PHA
    LDA      $02
    PHA
    LDA      $03
    PHA
    LDA      $04
    PHA
    LDA      #$00
    STA      WV_D
    LDY      RC_E,x
    DEY
    JSR      PLACE_ENEMY            ; wide_spawn_x drops the picture
    PLA
    STA      $04
    PLA
    STA      $03
    PLA
    STA      $02
    PLA
    STA      $01
    LDA      WV_BITS
    EOR      #$FF
    AND      ENEMY_BITS
    BEQ      @back
    LDX      #$00
@slot:
    LSR      A
    BCS      @got
    INX
    BNE      @slot
@got:
    LDA      WV_XL
    STA      ENEMY_X,x
    LDA      WV_XH
    STA      WX_HI,x
    LDA      #$02
    STA      SLEEP,x
@back:
    LDX      WV_RI
@rts:
    RTS

; C set when one of Ryu's attacks could reach the 16-bit screen x WV_BH:WV_BL: Ryu, or a thrown
; weapon out, within 64 pixels. X kept.
attack_near:
    SEC
    LDA      WV_BL
    SBC      RYU_X
    STA      WV_T0
    LDA      WV_BH
    SBC      #$00
    STA      WV_T1
    JSR      near_t
    BCS      @rts
    LDY      #$02
@weapon:
    LDA      THROWN
    AND      BIT_MASK,y
    BEQ      @next
    SEC
    LDA      WV_BL
    SBC      THROWN_X,y
    STA      WV_T0
    LDA      WV_BH
    SBC      TH_HI,y
    STA      WV_T1
    JSR      near_t
    BCS      @rts
@next:
    DEY
    BPL      @weapon
    CLC
@rts:
    RTS

; C set when the signed WV_T1:WV_T0 is in (-64, 64).
near_t:
    LDA      WV_T1
    BEQ      @positive
    CMP      #$FF
    BNE      @far
    LDA      WV_T0
    CMP      #$C1
    RTS
@positive:
    LDA      WV_T0
    CMP      #$40
    BCC      @near
@far:
    CLC
    RTS
@near:
    SEC
    RTS

draw_record:
    LDA      #$00
    STA      $00
    LDA      RC_P,x
    ASL      A
    ROL      $00
    STA      $01
    ADC      #$00
    STA      $17
    LDA      $00
    ADC      #$80
    STA      $18
    LDY      #$00
    LDA      ($17),y
    STA      $30
    INY
    LDA      ($17),y
    STA      $31
    CLC
    LDA      $01
    ADC      #$00
    STA      $17
    LDA      $00
    ADC      #$82
    STA      $18
    DEY
    LDA      ($17),y
    STA      $32
    INY
    LDA      ($17),y
    STA      $33
    LDA      RC_F,x
    TAY
    AND      #$E0
    STA      $34
    TYA
    AND      #$03
    STA      $35
    LDA      WV_BL
    STA      $36
    LDA      WV_BH
    STA      WV_OH
    SEC
    LDA      RC_Y,x
    SBC      #$08
    STA      $37
    LDY      #$00
    STY      $39
    LDA      ($30),y
    STA      $3A
    INY
    STY      $38
    LDA      #$00
    LDY      $35
    BEQ      @drawn
    CLC
@colour:
    ADC      $3A
    DEY
    BNE      @colour
    CLC
    ADC      $32
    STA      $32
    LDA      $33
    ADC      #$00
    STA      $33
@drawn:
    LDA      WV_TINT_ON
    BEQ      @tint
    LDA      #$01
@tint:
    STA      WV_TINT
    LDA      #$01
    STA      WV_D16
    JSR      DRAW_SPRITE
    LDA      #$00
    STA      WV_D16
    RTS

; ---------------------------------------------------------------------------------------------
; The lanterns (4 slots, an 8-bit screen x $04D9 too, hung at the edge the camera goes to when
; that edge's column reaches the next one of the room's list). With the enemies' margin they
; hang up to K columns earlier, in the margin where the game will hang them, when their slot is
; free, live until they leave [-MO, 256 + MO) and are drawn there. A lantern in a margin waits
; (move_lanterns skips it: nothing breaks it, its power-up does not fall nor can be taken)
; until it is on the screen again.

; The right edge's test (spawn_lanterns $D8F2, in place of LDA ($9C),Y / CMP $4F / BNE): Z set
; when lantern Y hangs now.
wide_lantern_right:
    LDA      #$00
    STA      WV_LD
    LDA      (LANTERN_COLS),y
    CMP      SCREEN_RIGHT
    BEQ      @rts
    LDX      WV_K
    BEQ      @no
    SEC
    SBC      SCREEN_RIGHT
    BCC      @no
    CMP      WV_K
    BEQ      @free
    BCS      @no
@free:
    STA      WV_LD
    JMP      lantern_free
@no:
    LDA      #$01
@rts:
    RTS

; The left edge's (spawn_lanterns $D90B, in place of LDX $4E / INX / TXA / CMP ($9C),Y / BNE).
wide_lantern_left:
    LDA      #$00
    STA      WV_LD
    LDX      SCREEN_COL
    INX
    TXA
    CMP      (LANTERN_COLS),y
    BEQ      @rts
    LDX      WV_K
    BEQ      @no
    SEC
    SBC      (LANTERN_COLS),y
    BCC      @no
    CMP      WV_K
    BEQ      @free
    BCS      @no
@free:
    STA      WV_LD
    JMP      lantern_free
@no:
    LDA      #$01
@rts:
    RTS

; Z set when lantern Y's slot (Y & 3) is free.
lantern_free:
    TYA
    AND      #$03
    TAX
    LDA      BIT_MASK,x
    AND      LANTERN_BITS
    EOR      BIT_MASK,x
    BEQ      @busy
    LDA      #$00
    RTS
@busy:
    LDA      #$01
    RTS

; Its x (hang_lantern $D92C, in place of TYA / STA $04D9,X; Y the game's x, $FF or 0): hung
; ahead, its place in the margin, 16 d pixels further less the fine scroll.
wide_lantern_x:
    TYA
    STA      LANTERN_X,x
    LDA      #$00
    STA      LH_HI,x
    LDA      WV_LD
    BEQ      @rts
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T0
    LDA      STAGE_X
    AND      #$0F
    STA      WV_T1
    CPY      #$00
    BEQ      @left
    CLC                             ; the right edge: $FF + 16 d - fine
    LDA      #$FF
    ADC      WV_T0
    STA      WV_BL
    LDA      #$00
    ADC      #$00
    STA      WV_BH
    SEC
    LDA      WV_BL
    SBC      WV_T1
    STA      LANTERN_X,x
    LDA      WV_BH
    SBC      #$00
    STA      LH_HI,x
@rts:
    RTS
@left:
    SEC                             ; the left edge: 15 - 16 d - fine
    LDA      #$0F
    SBC      WV_T0
    STA      WV_BL
    LDA      #$00
    SBC      #$00
    STA      WV_BH
    SEC
    LDA      WV_BL
    SBC      WV_T1
    STA      LANTERN_X,x
    LDA      WV_BH
    SBC      #$00
    STA      LH_HI,x
    RTS

; The scroll right (scroll_right $F2C9, in place of LDA $04D9,X / SBC $AD / BCS / STX $00 / JSR
; drop_lantern_right / LDX $00 / STA $04D9,X; the borrow of the fraction in): dropped below -MO.
wide_lantern_scroll_right:
    LDY      WV_MOBJ
    BNE      @wide
    LDA      LH_HI,x                ; in a margin turned off: left to move_lanterns' test
    BNE      @rts
    LDA      LANTERN_X,x
    SBC      SPEED_X
    BCS      @keep
    STX      $00
    JSR      DROP_RIGHT
    LDX      $00
@keep:
    STA      LANTERN_X,x
    RTS
@wide:
    LDA      LANTERN_X,x
    SBC      SPEED_X
    STA      LANTERN_X,x
    LDA      LH_HI,x
    SBC      #$00
    STA      LH_HI,x
    CLC
    LDA      LANTERN_X,x
    ADC      WV_MOBJ
    LDA      LH_HI,x
    ADC      #$00
    BPL      @rts
    STX      $00
    JSR      DROP_RIGHT
    LDX      $00
@rts:
    RTS

; The scroll left (scroll_left $F402, the same with ADC, BCC and drop_lantern_left): dropped from
; 256 + MO.
wide_lantern_scroll_left:
    LDY      WV_MOBJ
    BNE      @wide
    LDA      LH_HI,x
    BNE      @rts
    LDA      LANTERN_X,x
    ADC      SPEED_X
    BCC      @keep
    STX      $00
    JSR      DROP_LEFT
    LDX      $00
@keep:
    STA      LANTERN_X,x
    RTS
@wide:
    LDA      LANTERN_X,x
    ADC      SPEED_X
    STA      LANTERN_X,x
    LDA      LH_HI,x
    ADC      #$00
    STA      LH_HI,x
    SEC
    LDA      LANTERN_X,x
    SBC      WV_MOBJ
    LDA      LH_HI,x
    SBC      #$00
    BMI      @rts
    BEQ      @rts
    STX      $00
    JSR      DROP_LEFT
    LDX      $00
@rts:
    RTS

; move_lanterns' test of a slot ($DA17, in place of LDA $C0 / AND $E66F,X / BEQ): Z set (skipped)
; for a free slot and for a lantern in a margin; the margins turned off (or 0), one there is taken
; down the way the scroll takes one down at that edge (hung again when its column comes).
wide_lantern_live:
    LDA      LH_HI,x
    BNE      @margin
    LDA      LANTERN_BITS
    AND      BIT_MASK,x
    RTS
@margin:
    LDY      WV_MOBJ
    BNE      @skip
    STX      WV_T3
    STA      WV_T2
    LDA      LANTERN_BITS
    AND      BIT_MASK,x
    BEQ      @gone
    LDA      WV_T2
    BMI      @left_margin
    JSR      DROP_LEFT              ; past the right edge: as scroll_left drops it
    JMP      @gone
@left_margin:
    JSR      DROP_RIGHT             ; before the left edge: as scroll_right drops it
@gone:
    LDX      WV_T3
    LDA      #$00
    STA      LH_HI,x
@skip:
    LDA      #$00
    RTS

; Its sprite (draw_lanterns $DCE5, in place of JSR draw_sprite; the slot in $00).
wide_lantern_draw:
    LDA      WV_MOBJ
    BEQ      @plain
    LDX      $00
    LDA      LH_HI,x
    STA      WV_OH
    LDA      #$00
    STA      WV_TINT
    LDA      #$01
    STA      WV_D16
    JSR      DRAW_SPRITE
    LDA      #$00
    STA      WV_D16
    RTS
@plain:
    LDX      $00
    LDA      LH_HI,x                ; in a margin just turned off: not drawn (taken down)
    BNE      @hidden
    JMP      DRAW_SPRITE
@hidden:
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the play loop's wait for the NMI ($C085, in
; place of JSR $F104), its frame's work done: the camera of the next picture reported.
wide_smooth:
    LDA      WV_RCH                 ; a room loaded: its camera jumps, nothing reported
    BEQ      @report
    DEC      WV_RCH
    JMP      WAIT_NMI
@report:
    LDA      STAGE_X
    STA      REPORT + 1
    LDA      STAGE_X_HI
    STA      REPORT + 2
    LDA      SCROLL_FRAC
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      WAIT_NMI

; Level select (the component level_select): the play loop's pause test ($C091, in place of
; LDA $29 / BIT $1E): paused, Select unpauses and goes to the next area the way a stage's exit
; tile does ($E8A0: the music faded, the screen faded out, next_area), up to the last areas
; (the game's ending, $13 on, is left to it). The frame goes on as an unpaused one.
wide_pause:
    LDA      PAD_EDGE
    BIT      PAUSED
    BPL      @done
    AND      #BTN_SELECT
    BEQ      @restore
    LDA      AREA
    CMP      #LAST_AREA
    BCS      @restore
    LDA      #$00
    STA      PAUSED
    JSR      EXIT_AREA
    LDA      #$00
    STA      PAD_EDGE
@restore:
    LDA      PAD_EDGE
    BIT      PAUSED
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Ninja Gaiden (USA) widescreen hack pack.

Usage: python -I tools/build.py <Ninja Gaiden (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000). Each hook carries the game's bytes it replaces, checked by Zaxnes before it
applies them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 +
ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/ninjagaiden.rs), from the rooms' layouts.
"""

# The builds: the places of the game's code the hack hooks and calls, by the data's CRC-32. The
# USA build, its beta and the European Virtual Console (NTSC) have the same code; the Japanese
# builds (Ninja Ryuuken Den, its Wii and Wii U Virtual Console) and the European one (Shadow
# Warriors, PAL) moved it. The rooms' layouts and the area's pointers are at the same places in
# all (the decoder is the same).
USA = {'nmi': 0xF9CC, 'read_joy': 0xE819, 'wait_nmi': 0xF104, 'hurt': 0xE1AC, 'exit': 0xE8A0,
       # The enemies in the margins: the places hooked (USA code).
       'draw_start': 0xEB69, 'clear_sprites': 0xF768, 'draw_enemies_call': 0xEB6F,
       'draw_enemies': 0xF10D, 'alloc_end': 0xE2BA, 'room_free': 0xEA97, 'free_all': 0xE30A,
       'turn_call': 0xDD54, 'turn': 0xDD6C, 'move_x': 0xE05E, 'free': 0xE2C3,
       'scroll_r': 0xF28D, 'scroll_l': 0xF3BF, 'thrown_move': 0xD81F, 'lose_thrown': 0xD84C,
       'thrown_r': 0xF2A7, 'thrown_l': 0xF3E0, 'thrown_draw': 0xD87B, 'thrown_pic': 0xD8AD,
       'sword_call': 0xDDF3, 'sword': 0xDECF, 'spin_call': 0xDE02, 'spin': 0xDE7B,
       'thrown_hit_call': 0xDE1D, 'thrown_hit': 0xE1CE, 'after_touch': 0xDDE9,
       'tile_calls': (0xE0AF, 0xE0BD, 0xE0D2, 0xE0E0), 'tile_at': 0xE792,
       'match': 0xE595, 'match_next': 0xE5A6, 'place_enemy': 0xE5B3, 'spawn_x': 0xE5E2,
       'draw_call': 0xF18C, 'draw_sprite': 0xF77C, 'piece_r': 0xF7B3, 'piece_l': 0xF7BD,
       'piece_top': 0xF7D3, 'hide_piece': 0xF7CE, 'bit_mask': 0xE66F, 'set_prg': 0xC028,
       # The lanterns.
       'lantern_right': 0xD8F2, 'lantern_left': 0xD90B, 'lantern_none': 0xD965,
       'lantern_x': 0xD92C, 'lantern_sr': 0xF2C9, 'lantern_sl': 0xF402, 'drop_right': 0xD98E,
       'drop_left': 0xD989, 'lantern_live': 0xDA17, 'lantern_skip': 0xDA90,
       'lantern_draw': 0xDCE5}
def moved(places, ranges, own=None):
    """A build's places from the USA's: each moved by the delta of the range of USA addresses
    it is in (ranges: (first, last, delta)), or given by `own`."""
    def at(address):
        for first, last, delta in ranges:
            if first <= address <= last:
                return address + delta
        return address
    result = {key: (tuple(at(a) for a in value) if isinstance(value, tuple) else at(value))
              for key, value in places.items()}
    result.update(own or {})
    return result


# The Japanese builds: the code from $D81F to $E30A 9 bytes earlier, from $E595 on 19 bytes
# earlier (found by the bytes of each place, ROM operands left out; each place unique).
JAPAN = moved(USA, [(0xD81F, 0xE5A5 - 0x297, -9), (0xE595, 0xFFF9, -19)])
# Shadow Warriors (Europe, PAL): $D81F-$DD6C in place, $DDE9-$E30A 3 earlier, the list's
# test and spawn 112 earlier, $E66F-$EA97 136 later, the play's draw at $EBEC, $F104 on 156
# later, the NMI's call of read_joy at $ECB5.
EUROPE = moved(USA, [(0xDDE9, 0xE30A, -3), (0xE595, 0xE5E2, -112), (0xE66F, 0xEA97, 136),
                     (0xF104, 0xF7D3, 156)],
               {'nmi': 0xECB5, 'draw_start': 0xEBF1, 'draw_enemies_call': 0xEBF7})
BUILDS = {
    0x7C4A72D8: ('Ninja Gaiden (USA) widescreen', 'ntsc', USA),
    0x6EEA1B10: ('Ninja Gaiden (USA) (Beta) widescreen', 'ntsc', USA),
    0x2FE4B645: ('Shadow Warriors (Europe) (Virtual Console) widescreen', 'ntsc', USA),
    0xD7CB398F: ('Ninja Ryuuken Den (Japan) widescreen', 'ntsc', JAPAN),
    0x00EBEB79: ('Ninja Ryuuken Den (Japan) (Wii Virtual Console) widescreen', 'ntsc', JAPAN),
    0x7FBFD559: ('Ninja Gaiden (Japan) (Wii U Virtual Console) widescreen', 'ntsc', JAPAN),
    0x709C9399: ('Shadow Warriors (Europe) widescreen', 'pal', EUROPE),
}
SOURCE_CRC = 0x7C4A72D8         # Ninja Gaiden (USA), data without the header
NAME, REGION, PLACES = BUILDS[SOURCE_CRC]
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB


def configure(crc):
    """Sets the hooks, checks and aids of the build of data CRC `crc`."""
    global NAME, REGION, PLACES, HOOKS, CHECKS, AIDS
    NAME, REGION, PLACES = BUILDS[crc]
    at = PLACES
    jsr_bytes = lambda target: f'20 {target & 0xFF:02x} {target >> 8:02x}'
    # The NMI's call of the sounds (JSR $8000, 47 bytes after its first JSR read_joy): the frame's
    # settings, after the two reads of the pad (their time is the game's).
    HOOKS = [(at['nmi'] + 0x2F, '20 00 80', lambda s: jsr(s['wide_nmi']))]
    # The game's code the hack relies on: (place, length): read_joy, the NMI's go-on after it,
    # wait_nmi, the play loop's go-on after its wait, the pause test's branches after its hook,
    # an exit tile's way to the next area.
    CHECKS = [(at['read_joy'], 0x03), (at['nmi'], 0x2F), (at['wait_nmi'], 0x09),
              (0xC088, 0x06), (0xC095, 0x04), (at['exit'], 0x0B)]
    if 'turn' in at:
        HOOKS += enemy_hooks(at)
        # The game's code the enemies' hooks call or go on to: (place, length).
        CHECKS += [(at['clear_sprites'], 3), (at['draw_enemies'], 4), (at['free_all'], 4),
                   (at['turn'], 5), (at['free'], 5), (at['lose_thrown'], 5),
                   (at['thrown_pic'], 4), (at['sword'], 4), (at['spin'], 4),
                   (at['thrown_hit'], 4), (at['after_touch'], 6), (at['tile_at'], 5),
                   (at['match_next'], 4), (at['place_enemy'], 4), (at['draw_sprite'], 5),
                   (at['piece_top'], 4),
                   (at['hide_piece'], 3), (at['bit_mask'], 8), (at['set_prg'], 4),
                   (at['move_x'] - 0x0A, 0x0A), (at['spawn_x'] + 3, 2),
                   (at['lantern_none'], 1), (at['drop_right'], 2), (at['drop_left'], 3),
                   (at['lantern_skip'], 2), (at['lantern_right'] + 6, 8),
                   (at['lantern_left'] + 8, 6)]
    AIDS = [
        # Invincible: an enemy's or a shot's touch takes no health (hurt_ryu, SBC $B560,Y made
        # SBC #$00); the knockback stays, and so do the pits and the timer.
        ('invincible', 'Invincible (no health lost; pits and the timer still kill)',
         'Invincible (aucune perte de vie ; les trous et le chrono tuent encore)', [
             (at['hurt'], 'f9 60 b5', 'e9 00 ea'),
         ]),
        # Smooth scrolling: the play loop's wait for the NMI (JSR wait_nmi at reset_cont).
        ('smooth_scroll', 'Smooth scrolling (from game RAM)',
         'D\u00e9filement liss\u00e9 (RAM du jeu)', [
             (0xC085, jsr_bytes(at['wait_nmi']), lambda s: jsr(s['wide_smooth'])),
         ]),
        # Level select: the play loop's pause test (LDA $29 / BIT $1E): paused, Select goes to
        # the next area the exit tiles' way.
        ('level_select', 'Level select (pause, then Select: next area)',
         'S\u00e9lecteur de niveau (pause, puis Select : zone suivante)', [
             (0xC091, 'a5 29 24 1e', lambda s: jsr(s['wide_pause'])),
         ]),
    ]
    names = [('READ_JOY', 'read_joy'), ('WAIT_NMI', 'wait_nmi'), ('EXIT_AREA', 'exit')]
    if 'turn' in at:
        names += [('ENEMY_TURN', 'turn'), ('AFTER_TOUCH', 'after_touch'), ('SWORD_HIT', 'sword'),
                  ('SPIN_HIT', 'spin'), ('THROWN_HIT', 'thrown_hit'), ('FREE_ENEMY', 'free'),
                  ('FREE_ALL', 'free_all'), ('TILE_AT', 'tile_at'),
                  ('LOSE_THROWN', 'lose_thrown'), ('THROWN_PIC', 'thrown_pic'),
                  ('DRAW_SPRITE', 'draw_sprite'), ('DRAW_ENEMIES', 'draw_enemies'),
                  ('CLEAR_SPRITES', 'clear_sprites'), ('PIECE_TOP', 'piece_top'),
                  ('HIDE_PIECE', 'hide_piece'), ('BIT_MASK', 'bit_mask'), ('SET_PRG', 'set_prg'),
                  ('DROP_LEFT', 'drop_left'), ('DROP_RIGHT', 'drop_right'),
                  ('PLACE_ENEMY', 'place_enemy')]
    extra = [d for d in os.environ.get('WIDE_TEST', '').split(',') if d]
    os.environ['WIDE_DEFINES'] = ','.join(
        [f'{name}=${at[key]:04X}' for name, key in names] + extra)


def enemy_hooks(at):
    """The hooks of the enemies in the margins: (place, the game's bytes, the new ones)."""
    jsr_bytes = lambda target: f'20 {target & 0xFF:02x} {target >> 8:02x}'
    word = lambda target: f'{target & 0xFF:02x} {target >> 8:02x}'
    hooks = [
        # The sprite build's start: the page declared, the next frame's settings.
        (at['draw_start'], jsr_bytes(at['clear_sprites']), lambda s: jsr(s['wide_draw_start'])),
        # The enemies drawn, then the sleepers' pictures.
        (at['draw_enemies_call'], jsr_bytes(at['draw_enemies']),
         lambda s: jsr(s['wide_draw_enemies'])),
        # alloc_enemy's end (LDA $E66F,X / ORA $73 / STA $73 / TXA / RTS): a slot on the screen.
        (at['alloc_end'], f'bd {word(at["bit_mask"])} 05 73 85 73 8a 60',
         lambda s: jmp(s['wide_alloc'])),
        # load_room's JSR free_all_enemies: no picture nor entry made ahead.
        (at['room_free'], jsr_bytes(at['free_all']), lambda s: jsr(s['wide_room'])),
        # run_enemies' JSR enemy_turn.
        (at['turn_call'], jsr_bytes(at['turn']), lambda s: jsr(s['wide_turn'])),
        # move_x: LDA $0460,X / ADC $0450,X / CMP #8 / BCC / CMP #$F8 / BCS / STA $0460,X / RTS.
        (at['move_x'], 'bd 60 04 7d 50 04 c9 08 90 10 c9 f8 b0 0c 9d 60 04 60',
         lambda s: jmp(s['wide_move_x'])),
        # scroll_right's enemies: LDA $0460,X / SBC $AD / STA $0460,X / BCS / JSR free_enemy.
        (at['scroll_r'], f'bd 60 04 e5 ad 9d 60 04 b0 03 {jsr_bytes(at["free"])}',
         lambda s: jsr(s['wide_scroll_right'])),
        # scroll_left's: LDA / ADC $AD / STA / BCC / JSR free / CMP #$F8 / BCC / JSR free.
        (at['scroll_l'], f'bd 60 04 65 ad 9d 60 04 90 03 {jsr_bytes(at["free"])} c9 f8 90 03 '
         f'{jsr_bytes(at["free"])}', lambda s: jsr(s['wide_scroll_left'])),
        # move_one_thrown: LDA $04BB,X / ADC $04C1,X / CMP #8 / BCC / CMP #$F8 / BCS / STA.
        (at['thrown_move'], 'bd bb 04 7d c1 04 c9 08 90 23 c9 f8 b0 1f 9d bb 04',
         lambda s: jsr(s['wide_thrown_move'])
         + branch(0xB0, at['thrown_move'] + 3, at['lose_thrown'])),
        # The scroll's thrown weapons: LDA $04BB,X / SBC (ADC) $AD / STA / BCS (BCC) / JSR lose.
        (at['thrown_r'], f'bd bb 04 e5 ad 9d bb 04 b0 03 {jsr_bytes(at["lose_thrown"])}',
         lambda s: jsr(s['wide_thrown_right'])),
        (at['thrown_l'], f'bd bb 04 65 ad 9d bb 04 90 03 {jsr_bytes(at["lose_thrown"])}',
         lambda s: jsr(s['wide_thrown_left'])),
        (at['thrown_draw'], jsr_bytes(at['thrown_pic']), lambda s: jsr(s['wide_thrown_draw'])),
        # enemy_turn's hits: the sword, the spin, the thrown weapons.
        (at['sword_call'], jsr_bytes(at['sword']), lambda s: jsr(s['wide_sword'])),
        (at['spin_call'], jsr_bytes(at['spin']), lambda s: jsr(s['wide_spin'])),
        (at['thrown_hit_call'], jsr_bytes(at['thrown_hit']), lambda s: jsr(s['wide_thrown_hit'])),
        # The list: LDA ($96),Y / CMP $00 / BNE (go on); place_enemy's STA $0460,X.
        (at['match'], 'b1 96 c5 00 d0 0b', lambda s: jsr(s['wide_match'])
         + branch(0xD0, at['match'] + 3, at['match_next'])),
        (at['spawn_x'], '9d 60 04', lambda s: jsr(s['wide_spawn_x'])),
        # draw_enemies' JSR draw_sprite, draw_sprite's two x adds.
        (at['draw_call'], jsr_bytes(at['draw_sprite']), lambda s: jsr(s['wide_draw_enemy'])),
        (at['piece_r'], '18 65 36 9d 03 02 b0 13 90 16', lambda s: jmp(s['wide_piece_right'])),
        (at['piece_l'], '49 ff 18 69 01 85 3c 38 a5 36 e5 3c 9d 03 02 b0 05',
         lambda s: jmp(s['wide_piece_left'])),
    ]
    # The lanterns: the right edge's test (LDA ($9C),Y / CMP $4F / BNE), the left's (LDX $4E /
    # INX / TXA / CMP ($9C),Y / BNE), the x (TYA / STA $04D9,X), the scroll's moves (LDA $04D9,X /
    # SBC (ADC) $AD / BCS (BCC) / STX $00 / JSR drop / LDX $00 / STA $04D9,X), move_lanterns' slot
    # test (LDA $C0 / AND $E66F,X / BEQ), draw_lanterns' JSR draw_sprite.
    hooks += [
        (at['lantern_right'], 'b1 9c c5 4f d0 6d', lambda s: jsr(s['wide_lantern_right'])
         + branch(0xD0, at['lantern_right'] + 3, at['lantern_none'])),
        (at['lantern_left'], 'a6 4e e8 8a d1 9c d0 52', lambda s: jsr(s['wide_lantern_left'])
         + branch(0xD0, at['lantern_left'] + 3, at['lantern_none'])),
        (at['lantern_x'], '98 9d d9 04', lambda s: jsr(s['wide_lantern_x'])),
        (at['lantern_sr'], f'bd d9 04 e5 ad b0 07 86 00 {jsr_bytes(at["drop_right"])} a6 00 9d d9 04',
         lambda s: jsr(s['wide_lantern_scroll_right'])),
        (at['lantern_sl'], f'bd d9 04 65 ad 90 07 86 00 {jsr_bytes(at["drop_left"])} a6 00 9d d9 04',
         lambda s: jsr(s['wide_lantern_scroll_left'])),
        (at['lantern_live'], f'a5 c0 3d {word(at["bit_mask"])} f0 72',
         lambda s: jsr(s['wide_lantern_live'])
         + branch(0xF0, at['lantern_live'] + 3, at['lantern_skip'])),
        (at['lantern_draw'], jsr_bytes(at['draw_sprite']), lambda s: jsr(s['wide_lantern_draw'])),
    ]
    # sense_floor's four JSR tile_at.
    hooks += [(place, jsr_bytes(at['tile_at']), lambda s: jsr(s['wide_tile']))
              for place in at['tile_calls']]
    return hooks


# ---------------------------------------------------------------------------------------------
# The builder (the same for the games of bank-switched PRG in 16 KiB banks, the last one fixed at
# $C000: a hook's place is a CPU address there, or (bank, address) in a switchable bank).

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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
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
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Ninja Gaiden'
    configure(crc)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
