# Rygar (USA): the widescreen hack

This document describes completely the modification of *Rygar (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `rygarwide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: several of
their names are wrong, see section 2). Much of the code is left as data there; it was read from
the ROM's bytes with a 6502 disassembler, at the addresses this document gives.

Every option of the list is here, for the USA builds, Europe (PAL) and Japan (section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Rygar (USA)*, UNROM (mapper 2), 128 KiB PRG, CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `B3783F2A` |
| Pack | `rygar-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Other builds | *Rygar (USA) (Rev 1)* `37C474D5` (the USA pack), *Rygar (Europe)* `8F197B0A` (`rygar-europe-widescreen.zxpk`, PAL), *Argos no Senshi (Japan)* `E1B260DA` (`rygar-japan-widescreen.zxpk`) |
| Changes | new code in the zone fantome (`$2000`-`$3FFF`, 8 KiB, no zone data; the extension's registers and RAM at `$5000`-`$57FF`, which the UNROM board leaves unused), hooks in the fixed bank and in banks 3, 5 and 6, and the word of task 4 in the tasks' table; nothing in the game's free space |

## 2. The game

- UNROM: the bank at `$8000` is selected through `$C0EC` (`LDA $C0D3,X / STA $C0D3,X`); the
  last bank is fixed at `$C000`. The reset (`$C000`) ends in `JMP $C08F` to itself: the idle
  loop. Everything runs in the NMI (`$C0F6`): the sprites' DMA (`$C10A`), the PPU writes queued
  by the last frame (bank 6 `$8CA9`), the scroll from `$10`/`$11`, then the tasks (`$C15B`,
  called at `$C132`), the sound (`$E000`) and the sprites (bank 3 `$8000`).
- **The tasks.** `$0300`-`$030F`, each run while its byte is positive, from the tables `$C193`
  (bank) and `$C1A8` (address): 0 the pad (bank 6 `$8000`), 1 the game's flow (`$804C`, the
  state `$0301`), 2 the play (bank 5 `$9900`; `$0302` 1 in a side view, 2 in a view from above),
  3 the camera and the strips (bank 6 `$90DE`), 4 the area's list (bank 6 `$9600`), 5 the
  sprite decorations (bank 6 `$9C51`), 8 the timed generator (bank 6 `$AB0F`), 9 the enemies
  (bank 5 `$AF66`). Each adds its cost to `$13` (`$C155`); the tasks past `$68` (`$C163`) and
  the enemies past `$60` (`$AF7F`) wait for the next frame: the game's own slowdown.
- **The camera.** Across: `$15` (high nibble the fraction, low nibble the screen) and `$17`
  (pixels); down: `$14` and `$16` (screens of 240 lines). `ram.inc` calls `$14`/`$15` the x and
  `$16`/`$17` the y: wrong, the move at bank 6 `$9167` and the pushes at `$91EB` show it. The
  move is taken from every object with bit 5 of its flags each frame (`$910E`-`$9165`).
- **The background.** One strip at a time when the camera enters another 8-pixel row or column
  (`$91AE`): its place pushed on the game's stack `$0100,X` (`$FF` the top), then the fixed
  bank's `$C1D4`: the area's map of 128-pixel cells (bank 4), the single blocks over them (the
  lists at `$C922`), the blocks' tiles (bank 6 `$B000`) and colours (bank 4 `$803C`), queued as
  PPU writes in `$0320`/`$0330`.
- **The objects.** 16 slots: 0 Rygar, 1 his weapon (the Diskarmor), 2-15 the enemies and their
  shots. The flags `$0492`: bit 7 kept, bit 6 shown, bit 5 moved with the camera, bit 4 counted
  in the area's limit, bit 0 the x page, bit 1 the y page. The place is on the screen, 9 bits:
  x `$0512` (fraction `$0502`), y `$04F2` (`$04E2`). The kind `$04A2` picks the routine. Each
  kind is kept while its x and y halved fall in a band of its own (bank 5 `$B0E1`, tables
  `$B13B`-`$B222`; across at most from -32 to 288) and shown on the screen.
- **The spawns.** Task 4 makes the list's entries of the strip at the screen's edge (`$9696`,
  `$9786` the place, `$CD46` the spawn in free slots, the area's limit `$31`, the made flags
  `$A0`); task 8 makes a timed enemy at a random edge (`$AB7E`: x 0 or 256 in a side view).
- **The touches.** The player's (bank 5 `$AD8D`) and his weapon's (`$ACFF`) loops compare the
  low bytes of x only. The life is `$CB`; its only loss is bank 5 `$AEAD`.
- **The pad.** Held `$28`, pressed `$2A` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up `$08`,
  Down `$04`). Select in play toggles the pause (bank 6 `$802D`, bit 5 of `$20`); Start opens the
  status screen (bank 5 `$9900`). A door goes to entrance `$1D` with the state 6 (bank 5 `$9B38`);
  the entrance gives the area `$1C` (bank 6 `$867E`).

## 3. The hack

### Options

| Option | Key | Bit | Default | What it does in Rygar |
|---|---|---|---|---|
| Enemies in the margins | `margin_enemies` | 0 | on | objects kept, drawn and active in the margins up to 88 pixels (their routine run as on the screen, their terrain from the decoder) |
| Enemies asleep in the margins | `margin_freeze` | 5 | off | an entry made ahead waits until it reaches the place the game makes it at |
| Asleep enemies in grey | `margin_freeze_tint` | 6 | off | their sprites greyed |
| Asleep enemies take no slot | `margin_freeze_slotless` | 10 | off | a sleeper is a picture in hack RAM, made again by the game's spawn where it wakes |
| Attacks limited to 4:3 | `rygar_attacks_4_3` | 7 | off | the Diskarmor drawn back at the screen's edges as by the game, never touching the margins' objects; off: it reaches into the margins |
| Enemy generators pushed to the widescreen edge | `margin_edge_spawns` | 8 | on | the timed generator's enemy made at the game's edge, then pushed out: along the ground for a walker, to the wide edge for a flyer (A5) |
| Extra room for the margins' enemies | `margin_reserve` | 9 | on | the margins' objects not counted in the area's limit, three slots left to the game |
| No slowdown | `no_slowdown` | 2 | on | overclock 255, every task and enemy run each frame |
| Smooth scrolling (from game RAM) | `smooth_scroll` | 3 | off | the camera reported after the tasks |
| Invincible (pits still kill) | `invincible` | 1 | off | the loss of life takes nothing |
| Level select (hold Up or Down, press Select: next or previous area) | `level_select` | 4 | off | the 16 areas' first entrances, through the doors' way |

### Margins (A1)

The decoder (`wide_decode/rygar.rs`) runs the game's own strip routine `$C1D4` in a sandbox (a
copy of the console RAM and the PRG-ROM, UNROM banks) for each margin column, pushing the place
as the game pushes it for a column (`$91EB`-`$9223`, the camera's y) and reading the PPU writes it
queues (the NMI's format, `$8CA9`): the tiles and attribute bytes the game would put there. The
same for the side views and the views from above. A row keeps its margins only when the decoded
edge columns match the nametables (title, menus, status screen, transitions keep empty margins).
Checked: the right margin of a frame against the centre of a later frame at the same world
place, side view of the first area: 23391 of 24000, 28489 of 30720, 23520 of 23520 pixels the
same (the others are sprites). In the views from above the camera does not move across: the
margins show the area map's neighbouring cells, which the game never scrolls to.

### Objects (A2)

- `wide_frame` (`$C132`): the objects' margin OM, the host's margin at most 88 (a 9-bit x then
  tells left from right over [-128, 384)).
- `wide_keep` (bank 5 `$B107`): each kind's band across widened by OM each side (a kind without
  a band stays never kept).
- `wide_spr_start`, `wide_obj_vis`, `wide_spr_x` (bank 3): a kept object off the screen, on the
  screen's height, is drawn too; each sprite's x on 16 bits, its high byte in `WIDE_SPRHI`, kept
  per sprite page (`$5007` bit 5). Two left out of the margins when not shown (owner's movies
  mv1-mv3 of 2026-12-30): one its routine hides (the burrowing crawler, kind 2, clears its shown
  bit each frame while under the ground: bank 5 `$BE64`, Japan `$BB5D`, hooked by `wide_hidden`),
  and the timed enemy (kind 4), which lives only shown (bank 5 `$BCF0`).
- Active in the margins (`margin_side`, `margin_run`, from the enemies' loop `$AF7A`). The game
  runs an object's whole logic only while it is shown, inside a band of its own (bank 5
  `$B201`/`$B222`: x below 232 for the walkers), and on an 8-bit x: its walls, floors and ground
  (`$9273`, `$90CF`), the crawler's rush at Rygar (`$BE64`), the ball's life (`$BCF0`), their
  direction tests. An awake object of the objects' margin (x page 1 within OM of an edge, or on
  the screen from 232 to 255, the strip right of the shown band where an object coming in from
  the right margin would hide or vanish; on the screen's height; linked to no other slot) has its
  routine run with the world moved by D: the object and Rygar on by D, the camera back by D (12
  bits, its screen nibble kept), so that the game sees it on the screen where it is in the world.
  D puts the middle of Rygar and the object at 128 (their low bytes then compare as the 9-bit
  places do, below 256 apart), the object kept in the shown band [0, 231]. Its terrain: the
  collision rings `$038A`/`$040E` (33 columns of 8 pixels, slot = column mod 33, `$C55D`; 4 bytes
  a column, a bit per 8-pixel row) hold the screen's columns only (bank 6 `$9235`, called by the
  strip routine through `$C531`); for 8 columns around the object (its column -2 to +5) past the
  screen's 33 and within the area's 16 screens, the slots are filled from the decoder's terrain
  port (`$500D`-`$5017`: `wide_decode/rygar.rs` runs the strip routine for that column and reads
  the slot it sets), the screen's bytes put back after the run. Everything is moved back after
  it (Rygar always: bit 7 of his flags is not his life), and the objects the run made. Each run
  adds 12 lines to the frame's overclock (`MRUN_LINES`). At margin 0 nothing runs: CPU RAM equal
  to the original game's on every frame of a 2400-frame play (walking right, B and A pressed
  through the first area). Checked (owner's movies mv5/mv6 replayed, they diverge once the
  margins' enemies act): crawlers made at -88 come out of the ground in the left margin and run
  along it at Rygar (reached him), balls made in the margins roll on the ground at him (a picture
  of frame 440 of mv6: the ball in the left margin on the ground), Rygar's x never jumps.
  Judge (2026-12-30): D is capped at the camera's x (near an area's start a larger D wrapped the
  camera's screen nibble to 15: the rings read 512 columns off, slot + 17); `WV_PUSH` cleared at
  every generator spawn (a view from above kept a stale push); a dead slot's stale link no longer
  keeps an object out. After the fixes, margin 0: CPU RAM equal to the original on 2400 frames but
  one stack byte below the stack pointer (`$01F6`, the low byte of a return address of the pack's
  code, which moved). Checked too: no object routine leaves through a `PLA`/`PLA` escape (those of
  bank 5 `$99FD`, `$9B43`, `$9B8B` are in the play's task `$9900`, not reached from `$B243`).
  Owner's movies mv9/mv10 (2026-12-31): crawlers half drawn, balls "sinking" or vanishing at the
  screen's left side. Last frames' sprites left in the page: the build counts a sprite it leaves
  out (bank 3 `$8126`: `DEC $2C`, no slot taken), and with the margins' objects active (shown) the
  screen's pass leaves out all their margin sprites and the margins' pass their screen ones, so the
  leftover slots the build hides after it (`$8040`, `$2C` of them) were too few: older sprites stayed,
  their high bytes cleared, at their low x on the screen. With an objects' margin, `wide_spr_x` now
  gives back the count of every sprite it leaves out (`INC $2C`). Checked: mv9 frame 626 and mv10
  frame 217 (the stale sprites gone, the margins' objects drawn in the margins), margin 0 RAM equal
  to the original on 2400 frames.
  Owner's movies mv12/mv13 (2026-12-31): enemies still came and went at both sides. The objects'
  margin was 88 (OM_MAX) in a margin of 128: they were made at 344 or -88 and removed there, inside
  the view. OM_MAX is now 120: the kept band (the game's, widened by OM) is capped at KEEP_MAX, 252
  halves, its excess taken as much off each side (the 9-bit x tells left from right over [-128,
  384) only), so the walkers' band of -32 to 288 becomes [-124, 380): the game's slack past the
  margin shrinks to 4 pixels, an object removed at the view's edge. The generator's push reaches
  120 too; the decorations (the ropes) keep 88 (DECO_MAX). Checked: mv12 replayed, enemies made at
  376 and -120 (or where the ground ends) and gone at 376/377 and -120, Rygar's x steady; margin 0
  RAM equal to the original on 2400 frames but the stack byte `$01F6` (a return address of the
  pack's code).
- `wide_touch`, `wide_weapon` (bank 5 `$AD98`, `$AD0A`): an object past the original's band is
  left out of the touches (its low byte would match a place on the screen); with an objects'
  margin, any object off the screen (x page 1), now active there: the touch compares the low bytes
  (`$05BE` its test, not the shown bit), an object at 256 + x would touch Rygar at x.
- The list read ahead: task 4's word in the tasks' table points to `wide_spawn_task`, which runs
  the game's task, then the list's entries (`$9696`) of every column passed up to OM / 16 cells
  past the game's (a new area, a turn or a jump starts again from the game's column). An entry
  made ahead is not made again at the game's column (`wide_spawn` at `$9779`); one that could not
  be made ahead is made there by the game. `wide_neg` (`$97CE`) places a column read left of the
  screen across without the game's wrap of 15 cells.

### Asleep enemies (A3)

An object made ahead sleeps (`WV_SLEEP` per slot, its kind kept): the enemies' loop (bank 5
`$AF7A`) skips its routine until it reaches the place the game makes it at, still runs its band
test and removes it past it. That place is the game's: the list's places are whole cells from the
camera's (bank 6 `$9786`), so the game makes a right entry at x 256 and a left one at 0 (checked:
at margin 0 the first area's entries are made at x 256). A sleeper's routine never ran, so its
frame (`$0562`) is the slot's last occupant's: its picture is the frame its first run gives (the
frame the original shows), taken by running the routine once on a copy and putting back
everything it may change (the zero page, the objects' tables `$0492`-`$0606`). Its sprites take the tint. Checked: in area `$14` (the third level
select), frame 1730 with and without the tint: 465 pixels differ, all in the right margin, on the
sleepers.

### Slotless sleepers (A6)

An asleep object gives its slots back: it becomes a record in hack RAM (8 of them: its spawn id
`$05E9` and list id `$05F8`, the two the game's spawn `$CD46` makes it from with its place; its
list entry; its place in the area; its picture), its slots freed by the game's removal `$B0CB`
(the object and those linked to it). Each sprite build draws the records through the game's own
build (`$80AA`), each in a free slot lent for the build alone (kept, x page 1, the picture, asleep
for the tint), its bytes put back after. The enemies' task's word (`$C1BA`) points to a wrapper
that first wakes or drops the records (after the camera's task, as a sleeper wakes in the
enemies' loop): one that reaches 256 (or 0 scrolling left) is made in slots by `$CD46` from its
two ids at its place, its x and y to the pixel: every byte the game sets when it makes the object
at its column (the object's routine then runs that frame as for a woken sleeper); with no room it
is tried again for a cell; one left behind past the band, or passed, is dropped and its entry left
for the game's column. A record of an entry the game reads again after a new start is dropped and
the game makes it. Checked: slot dump at the hand-over (area `$14`, frame 1685): the made slot has
the game's fresh bytes (timer `$0542` 0, `$05BC` `$C0`, x 7 page 1); the in-slot sleeper had aged
(its timers run in the NMI, `$C139`); the objects made at the wake places in that area (world 1311,
1392, 1423) are those the game makes at margin 0 (world 1313, 1392, 1424).

### Attacks (A4)

The Diskarmor (slot 1) is the player's x plus its chain's; the game draws it back once its 8-bit x
reaches 240 or passes 0 (bank 5 `$AC6D`), and the player stays within x 47 to 199 when the camera
stops: in the original it never leaves the screen. On: the game's, and it never
touches an object past the original's band. Off (the default): its x followed on 9 bits (bank 5 `$AC6A`, its
page in bit 0 of its flags), drawn back from -OM or 240 + OM on, drawn in the margins and touching
the margin's objects on its own page. Checked: area `$0E`, the chain lengthened (`$C0` bit 4), the
player at the area's left wall, B thrown left: on, drawn back at x -1; off, it goes to -9 and is
drawn in the left margin.

### Edge spawns (A5)

Task 8's enemy is pushed out from the game's edge in a side view (`$AB7E`, `$AB97`; below), never
past the area's scroll ends nor OM (the wide band keeps the game's 32 pixels of slack past it); the
game's limit `$31` caps it. The ends come from the camera's own limits: the player's move (bank 5 `$A46B`-`$A4BE`)
stops the camera at a screen marked in the area's table of its row (bank 5 `$A5EF` by the area, 4
bytes a row: the y stops, then the x stops, a bit per screen), so the camera stays within
[L x 256, (E - 1) x 256], L the last marked screen at or left of its own, E the first marked past
it, and the area shown is [L x 256, E x 256) (checked: the camera stops at `$0600` in area `$0E`,
at `$0400` in area `$12`; a marked screen is a locked room the camera pans into whole, as area
`$10` from `$0C00` to `$0D00`). The table is read with bank 5 selected by the game's `$C0EC`, the
task's bank selected again from `$12` (the extension's PRG window shows the pack's code, not the
ROM). Checked with a test build forcing E: the right spawns made at the game's 256.

The enemy is made at the game's edge (x 0 or 256; the ball, kind 4, 48 pixels inside it), then
pushed out (`gen_push`, after `$CD46` in `wide_gen_spawn`), at most the room to the area's end and
OM, when the option, an objects' margin and the reserve allow it (as Castlevania III's zombies,
`cv3wide`). A walker (ground found in the rings or the terrain port under it, within 5 rows of its
middle, at its column) goes out 8 pixels at a time as long as the column there has that ground and
its two rows above free: it stays on the platform it is made on. A flyer (no ground under it: it
never reads the terrain) goes the whole room. Its group (its links) moved as much. Before
(2026-12-30), the crawler and the ball kept the game's edge and the others were made at the wide
edge: the margins' enemies were not active, so the crawlers made at -88 fell behind and the balls
vanished (owner's movies mv4/mv5).
Checked (mv5/mv6 replayed): crawlers made at -88 and 336/344, balls at -48, -60, 304 (from the game's
48 and 304); the crawlers made at -88 reach Rygar; the generator's flyers (kind `$0A`, y 48) at the
wide edge as before.

### Reserve (A6)

`wide_count` (bank 6 `$9114`): an object past the original's band is not counted in `$31`, so
the game's own spawns find the limit the original gives them. The hack's spawns (ahead, at the
wide edge) leave three enemy slots free; when they cannot, the read-ahead's entry is made by the
game at its column and the generator's at the screen's edge. Checked with a test build where
every hack spawn waits (`RES_KEEP=14`): the objects made over 1000 frames of the first area are
the original's (kind, frame, place), but two slot numbers (an object the wider band keeps) and
one object the original removes the frame it makes it.

### Decorations (the ropes)

Task 5 (bank 6 `$9C51`) draws the lines of the area's decoration list (the ropes the player
hangs on: entries of four cells x1 y1 x2 y2, the list at bank 6 `$A0B7` by the area, two of them
kept in `$0608`-`$060F` while one reaches the screen) as sprites, two per 16-pixel cell (`$9D8D`,
the cells 0 to 16 of the screen; `$9F6B` a cell's sprites); the player's touch is `$9F13`
(`$0612`). The task is left as it is (its records, its touch, its sprites on the screen). After
the objects' sprites (from the build's leftover sprites, so that no sprite of the screen is lost
for them), a pass draws the margin cells of every entry of the list reaching a margin, each
through the game's `$9D8D` with the entry put in record 0 for the call alone, in the hack's mode
(hooks at `$9DD0`, `$9DF7`, `$9FA2`, `$9E41`, `$9F13`, `$9E78`): the cells from -DC to 16 + DC,
only the sprites past the screen's edges and within the margin, with their high bytes; no touch.
Checked: area `$14`, frame 950, the rope at x -56 drawn in the left margin (absent from a test
build without the pass); with no_slowdown (no lag), the RAM at frame 1200 is the same with and
without the pass but the stack.

### Terrain (D31)

Wrong until 2026-12-30: the objects do read the terrain, through bank 5 `$9273` (their box from the
tables `$95E4`-`$962A` by kind) and `$90CF`, shown only, from the collision rings `$038A`/`$040E`
(16 reads in bank 5 `$93A7`-`$95A0`), which bank 6 `$9235` fills for the screen's columns as the
strip routine draws them (bank 6 `$92EB`/`$92F6` and `$9409`/`$9416`; the same rings in the Europe
and Japan builds). The margins' objects get theirs through the terrain port (A2). Checked: the
port's 8 bytes equal the rings for every column on the screen, every 15 frames of a 2400-frame
play (USA: 4320 columns; Europe and Japan: 2520 each over 1500 frames).

### Aids

- No slowdown: `$C10A` (overclock 255 before the DMA), `$C163` and `$AF7F` (the budgets made
  `$FF`).
- Smooth scrolling: `$C135`, after the tasks, in play only (`$0301` 0, `$0302` 1 or 2): x and its
  fraction, y and its fraction. Checked with `SMOOTHLOG`: 448 moving frames of 448 at offset 0.
- Invincible: bank 5 `$AEAF` `SBC $AEDE,X` made `SBC #$00`. Checked: `$CB` 6 kept to frame 900
  walking into the first area's enemies, 0 without. The pits still kill (bank 5 `$A343`).
- Level select: bank 6 `$802D`: Up or Down held and Select pressed, not paused, set `$1D` to the
  next or previous of the areas' first entrances (`$00`, `$0C`, `$13`, `$17`, `$19`, `$20`,
  `$22`, `$26`, `$28`, `$31`, `$33`, `$39`, `$3B`, `$43`, `$40`, `$49`) and the state 6, as a
  door does; the Select is eaten. Checked: all 16 areas reached in turn. Story items are not
  given: an area reached early is as walked to.

### CPU time and parity (A8, A11)

The game runs all its logic in the NMI: the tasks past the budget `$68` wait for the next frame,
and an NMI that runs past the frame takes the next one (the frame counter `$32`, one per NMI at
`$C135`, then falls behind). The pack's core is the reset vector alone; every hook that runs each
frame is in the `margin_enemies` component, applied only with that option on: with it off no code
of the pack runs in a frame. Checked: margin 0, options 0, the judge's 6000 frames of inputs
(`par.sh`): the RAM equal to the ROM without the pack at every sampled frame (the stack page
aside). With margin_enemies on and no_slowdown off, the pack asks for the lines that pay for its hooks, so
that the game lags as the original: 52 without an objects' margin, 68 with one, 192 a frame that
takes a sleeper's picture. Measured with the judge's `lagj.sh` scenario (area `$0E`, the player
standing, life pinned, missed NMIs over frames 300-2400 from `$32` every 10 frames): the original
76. Margin 0, options `7E1`: 148 with 40 lines, 134 with 44, 91 with 48, 74 with 52; options `001`:
77 with 44, 65 with 52. Margin 128, options `7E1`: 84 with 64 lines, 68 with 68, 66 with 72;
options `001`: 65 with 68. No_slowdown (overclock 255): 63. With margin_enemies off no code runs
and no line is asked: the parity above.
### Judge round 1 (fixes)

- Parity: above.
- The weapon's touch with rygar_attacks_4_3 off: the weapon's and each object's x on 9 bits; the
  game's low-byte test is taken only when they are less than 128 apart (otherwise a low byte
  matches through the wrap of 256).
- The area's special cell (`$44`/`$45`, set by `$96B5`-`$96C2` from a column at the screen's
  edge): kept around the read-ahead's calls of `$9696`. Checked: area `$0E` at margin 0 and 128 (no
  slowdown both), the game sets it on the same frame (1728); the read-ahead's own setting is put
  back.
- The sprites: the build runs as the game's first (the screen's sprites, its budget `$2C`), then a
  second pass of its loop (`$80B2`, from slot 15) draws only the margins' sprites with the sprites
  left (the slotless records lent their slots for that pass), then the ropes' pass.
- The reserve: a generator's object (marked by kind at its spawn, its whole group) is always
  counted in `$31`; the hack's spawns leave RES_KEEP free slots more than their group (`$D067` by
  `$D088`, free as `$CD1F` counts them: bit 4 of the flags clear). Checked (the judge's `gen.sh`
  scenario, area `$0E`): at most 4 alive with the reserve, as without it and as at margin 0.
- A sleeper's picture puts back also `$0300`-`$030F`, `$0607`-`$061F` and `$0740`-`$077F` (the
  sound's requests of `$CD00`).
- Level select: not while a state of the game's flow runs (`$0301`: a pit's death 8, a door 6),
  nor while Rygar dies of a hit (bit 4 of `$0492` set by bank 5 `$AEB6`, or `$CB` below 0, until
  `$A343`). Checked: Up and Select during a pit's death, and at frame 750 of a death by a hit (area
  `$0E` standing, `$CB` `$FE`), leave the run as it is without them; in play it still warps.
- The overclock without no_slowdown: the measured lines again (CPU time section).
- The decoder's self-check compares the edge columns' colours as well as their tiles (a screen of
  blank tiles, the status screen, no longer passes). The status screen at margin 128: margins
  empty. Its leftmost 8 pixels show the area's tiles in the probe's picture: the game masks them
  (`$2001` bit 1 clear); the core reports the mask (`left_column_masked`, maskX at least 8) for the
  host to apply; the probe's raw picture does not apply it. Not the pack.
### Other builds (A12)

- *Rygar (USA) (Rev 1)* (`37C474D5`) takes the USA pack by its signatures: two bytes differ (bank
  3 `9DBE`, the fixed bank's `D04C`), outside every hooked or checked place.
- *Rygar (Europe)* (`8F197B0A`, PAL): its own pack, ported by role (each hooked or checked place and
  each address the code calls or reads, its USA bytes looked for in the same bank,
  `tools/build.py` `BUILDS`). The fixed bank is moved by six bytes from `$C15B` on: the tasks'
  banks at `$C199`, their words at `$C1AE` (task 4 at `$C1B6`, task 9 at `$C1C0`), the strip
  routine at `$C1DA` (the decoder's, `wide_decode/rygar.rs` `EUROPE`); the count of the area's
  enemies at bank 6 `$90FA`. Its tasks' loop has no budget (every task runs each frame; the pause
  stops it through `$22`): no_slowdown keeps the enemies' budget `$AF7F` only.
- *Argos no Senshi (Japan)* (`E1B260DA`): its own pack: the generator's edge and spawn one byte
  earlier (bank 6 `$AB7D`, `$AB96`), the count at bank 6 `$909A`, the stops' tables at bank 5
  `$A5E6`; its strip routine at the USA's `$C1D4` (seven bytes differ in it).
- Each was played into the first area at margin 128, every part of its pack found, the margins
  drawn.

### Not here, for this game

- The decoration lines are drawn in the margins, but their two records stay the game's: a rope is
  hung on (`$0612`) only while the game keeps it, as in the original.
- Views from above: the camera does not move across there; the margins show the area map's
  neighbouring cells (the game's own data) and the read-ahead, the edge spawns and the ropes' pass
  stay off.
- Nothing else: every option of the list is here.

### A. `src/wide.s`

```asm
; Rygar (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome (8 KiB, $2000-$3FFF, no zone data), which Zaxnes shows
; to instruction fetches only from power-on, the extension unlocked; the game's data reads there
; still reach the PPU, so the code reads no data of its own (immediates and the extension's RAM).
; Its registers and RAM are at $5000-$57FF (the UNROM board leaves $5000-$5FFF unused). Talks to
; the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/rygar.rs): the game's own
; strip routine ($C1D4) run in a sandbox for each margin column.
;
; The game runs everything in its NMI ($C0F6): the sprites' DMA, the PPU writes queued by the
; last frame (bank 6 $8CA9), the scroll ($10/$11), the tasks ($C15B: up to 16, $0300-$030F, each
; adding its cost to $13, those past $68 left for the next frame), the sound, the sprites (bank 3
; $8000). The reset ends in JMP $C08F to itself: the idle loop.

EXT             = $5000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, +4n+1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder draws any margin the host offers
.endif

; The game.
RESET_GO        = $C002         ; the reset after its SEI and CLD
TASKS           = $C15B         ; the NMI's run of the tasks
CAMERA_Y_SCREEN = $14           ; high nibble: the fraction of y; low: the screen down (240 lines)
CAMERA_X_SCREEN = $15           ; high nibble: the fraction of x; low: the screen across
CAMERA_Y        = $16           ; the camera's pixels in its screen
CAMERA_X        = $17
FRAME_COUNT     = $32
TASK_PLAY       = $0302         ; the play's task (bank 5 $9900): 1 while an area is played

; Scratch of the hack.
WV_LO           = EXT + $201
WV_HI           = EXT + $202

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $C000): the game's SEI and CLD, the
; margin asked for, then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (LDA 4,
; BPL 3); this path takes 14 cycles more than the game's (LDA zp 3, NOP 2, LDA #2, STA 4, JMP 3):
; the wait ends on the same cycle.
wide_boot:
    SEI
    CLD
    LDA      $00
    NOP
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; The frame's settings (the NMI's JSR $C15B at $C132): the margin asked for, the objects'
; margin of this frame, then the tasks.
wide_frame:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JSR      objects_margin
    STA      WV_OM
    LSR      A
    STA      WV_OMH
    JMP      TASKS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; An object's place is on the screen, 9 bits across and down: $0512 and bit 0 of its flags
; $0492 (x), $04F2 and bit 1 (y); the camera's move is taken from it each frame (bank 6
; $910E-$9165). Each kind of object is kept (bit 7) while its x and y halved fall in a band of
; its own (bank 5 $B0E1, the tables $B13B-$B222: x from -32 to 288 at most) and shown (bit 6)
; on the screen; the sprites are built for the shown ones only (bank 3 $80AA), a sprite past
; the screen's edge left out ($8107). The touch of the player and of his weapon (slot 1) compare
; the low bytes of x only (bank 5 $AD8D, $ACFF).
;
; The hack widens the bands across by the objects' margin OM (the host's margin, at most
; OM_MAX: a 9-bit x then still tells the left from the right, [-128, 384)), draws the kept
; objects in the margins (on the screen's height), and keeps the objects past the original's
; band out of the touches (their low byte would match a place on the screen).

WIDE_LAYOUT_PAGES = $20
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_ATTACKS     = $80           ; bit 7: rygar_attacks_4_3
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
.ifndef HACK_LINES
HACK_LINES      = 68            ; with an objects' margin (measured, see the doc)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 52            ; without one
.endif
.ifndef HACK_LINES_PIC
HACK_LINES_PIC  = 192           ; a frame that takes a sleeper's picture
.endif
WV_BIG          = EXT + $2E3    ; a picture taken this frame
OM_MAX          = 120          ; the objects' margin (owner's movies mv12/mv13 of 2026-12-31: at 88
                                ; they came and went inside a margin of 128); the kept band capped
                                ; below 256 halves (KEEP_MAX, wide_keep)
KEEP_MAX        = 252           ; the widest kept band across, in halves: [-124, 380) at most
DECO_MAX        = 88            ; the decorations' margin (the ropes), as before
WV_OM           = EXT + $203    ; the objects' margin of this frame
WV_OMH          = EXT + $204    ; its half
WV_MPASS        = EXT + $215    ; the sprite build's pass: 0 the screen's, 1 the margins'
WV_PAGE         = EXT + $205    ; the object being drawn: its x page
WV_X            = EXT + $206    ; scratch: its x's high byte
OBJ_FLAGS       = $0492
OBJ_X           = $0512
BAND_X_LOW      = $B17D         ; bank 5: the bands across, per kind (start, width, in halves)
BAND_X_WIDTH    = $B19E

; OM: the host's margin, at most OM_MAX, rounded to 8; 0 with margin_enemies off.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :++
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
:   RTS

; The band across (bank 5 $B107, in place of LDA $0001 / SBC $B17D,Y / CMP $B19E,Y; the SEC
; before it, the BCC after it): x / 2 less the band's start less OM / 2, against its width plus
; OM; carry clear: kept. A kind without a band (width 0) is never kept, as in the game. A band
; wider than KEEP_MAX halves (the 9-bit x tells left from right over [-128, 384) only) is
; narrowed to it, as much off each side: the game's slack past the margin shrinks (with OM 120,
; the walkers' band of -32 to 288 becomes [-124, 380): removed 4 pixels from the view's edge).
; First, the frame's start of the slot: its routine has not hidden it yet (WV_HIDDEN, set by
; wide_hidden after this test).
wide_keep:
    LDA      #$00
    STA      WV_HIDDEN,X
    LDA      BAND_X_WIDTH,Y
    BNE      :+
    LDA      $01                    ; the game's: never below 0
    SEC
    SBC      BAND_X_LOW,Y
    CMP      #$00
    RTS
:   CLC                             ; the width: the band's plus OM, at most KEEP_MAX; its
    ADC      WV_OM                  ; excess, halved, moves the start in (WV_N)
    BCS      @narrow
    CMP      #KEEP_MAX + 1
    BCC      @fits
@narrow:
    SEC
    SBC      #KEEP_MAX
    LSR      A
    STA      WV_N
    LDA      #KEEP_MAX
    BNE      @width
@fits:
    PHA
    LDA      #$00
    STA      WV_N
    PLA
@width:
    STA      WV_T
    LDA      BAND_X_LOW,Y
    SEC
    SBC      WV_OMH
    CLC
    ADC      WV_N
    STA      WV_LO
    LDA      $01
    SEC
    SBC      WV_LO
    STA      WV_HI
    LDA      WV_T
    STA      WV_LO
    LDA      WV_HI
    CMP      WV_LO
    RTS

; An object's routine hiding it (bank 5 $BE64, in place of LDA $0492,X / STA $00 / AND #$BF /
; STA $0492,X; the BIT $00 after it): the burrowing crawler (kind 2) clears its shown bit each
; frame while under the ground, the band's verdict kept in $00. Noted for the slot: wide_obj_vis
; draws no hidden object in a margin (it showed there under the ground, owner's movies mv1/mv2
; of 2026-12-30).
wide_hidden:
    LDA      OBJ_FLAGS,X
    STA      $00
    AND      #$BF
    STA      OBJ_FLAGS,X
    LDA      #$01
    STA      WV_HIDDEN,X
    RTS

; The sprite build's start (bank 3 $8000, in place of LDA #$1C / STA $08): the high bytes kept
; per sprite page, the page built (its high bytes start from 0), the hack's CPU time.
wide_spr_start:
    LDA      #WIDE_LAYOUT_PAGES
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255): the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work, measured so that the game lags as the
    BNE      @after                 ; original (Zaxnes ends them at the idle loop)
    LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   LDY      WV_BIG                 ; a sleeper's picture taken this frame
    BEQ      :+
    LDA      #HACK_LINES_PIC
:   LDY      WV_MRUNS               ; the routines run in a margin (margin_run)
    BEQ      @set
@more:
    CLC
    ADC      #MRUN_LINES
    BCS      @full
    DEY
    BNE      @more
    BEQ      @set
@full:
    LDA      #$FF
@set:
    STA      WIDE_OVERCLOCK
@after:
    LDA      #$00
    STA      WV_BIG
    STA      WV_MRUNS
    LDA      #$1C
    STA      $08
    RTS

; An object's test in the sprite build (bank 3 $80B4, in place of LDA $0492,X / ASL A, its
; BPL kept): the game's for a shown object. A kept one, not shown, on the screen's height (y
; page 0), is drawn too with an objects' margin: its sprites in a margin are placed there
; (wide_spr_x), the others left out. Its x page is kept for wide_spr_x and cleared from what
; the build keeps ($06, $07), as for a shown object.
wide_obj_vis:
    LDA      OBJ_FLAGS,X
    AND      #$01
    STA      WV_PAGE
    LDA      OBJ_FLAGS,X
    ASL      A
    BMI      @shown                 ; shown: the game's
    BCC      @done                  ; not kept: nothing
    LDY      WV_MPASS
    BEQ      @done                  ; the screen's pass: the game's (not shown: nothing)
    PHA
    LDA      WV_OM
    BEQ      @no
    CPX      #$01                   ; Rygar's weapon with rygar_attacks_4_3: the game's
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @no
:
    LDA      OBJ_FLAGS,X
    AND      #$02
    BNE      @no                    ; above or below the screen
    LDA      WV_HIDDEN,X
    BNE      @no                    ; hidden by its routine (the crawler under the ground)
    LDA      WV_SLEEP,X
    BNE      :+                     ; a sleeper or a record's lent slot: its picture
    LDA      OBJ_KIND,X
    CMP      #$04
    BEQ      @no                    ; the timed enemy: alive only shown (bank 5 $BCF0); not shown
                                    ; in a margin it rose and vanished there (owner's mv2)
:   PLA
    ORA      #$80
    AND      #$FD
    SEC
    RTS
@no:
    PLA
@done:
    RTS
@shown:
    AND      #$FD                   ; (the Diskarmor in a margin, rygar_attacks_4_3 off: shown
    LDY      WV_MPASS               ; on x page 1; the page left to wide_spr_x)
    BEQ      @game
    LDY      WV_PAGE                ; the margins' pass: a shown object only when it may reach a
    BNE      @game                  ; margin (x page 1, or within 32 of an edge)
    LDY      OBJ_X,X
    CPY      #$20
    BCC      @game
    CPY      #$E0
    BCS      @game
    LDA      #$00                   ; left out (the build's BPL)
    RTS
@game:
    ORA      #$00                   ; the game's flags: N set (shown), carry set (kept)
    SEC
    RTS
; A sprite's x (bank 3 $80F8, in place of LDA ($00),Y / CLC / ADC $03 / STA $0203,X /
; LDA ($00),Y / INY / ROL A / ADC $06 / LSR A; the BCS after it leaves the sprite out): the
; object's x on 16 bits ($03, its page: right of the screen below $80, left from it) plus the
; sprite's signed offset. On the screen: the game's x, carry clear; in a margin of OM: placed
; there, its high byte set; past it, carry set: left out, as the game leaves out a sprite past
; the edge. X is the sprite's place in the page, $09 the object.
wide_spr_x:
    LDA      ($00),Y
    INY
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_PAGE
    BEQ      :++
    LDA      $03
    CMP      #$80
    LDA      #$01
    BCC      :+
    LDA      #$FF
:
:   STA      WV_X
    LDA      WV_LO
    CLC
    ADC      $03
    STA      WV_LO
    STA      $0203,X
    LDA      WV_HI
    ADC      WV_X
    BEQ      @onscr
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_LO                  ; left: x + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @hide
    LDA      #$FF
    BNE      @margin
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @hide
    LDA      #$01
@margin:
    PHA
    LDA      WV_MPASS               ; the screen's pass: left out, as the game leaves it out
    BEQ      @mhide
    LDA      $09                    ; Rygar's weapon with rygar_attacks_4_3: left out past the
                                    ; screen's edge, as in the game
    CMP      #$01
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BEQ      :+
    PLA
    JMP      @hide
:   PLA
    STA      WIDE_SPRHI,X
@screen:
    LDA      WIDE_OPTIONS           ; an asleep object's sprites greyed with the tint
    AND      #OPT_TINT
    BEQ      :+
    STX      WV_N
    LDX      $09
    LDA      WV_SLEEP,X
    LDX      WV_N
    ORA      #$00
    BEQ      :+
    LDA      #$01
    STA      WIDE_SPRHI + 1,X
:   CLC
    RTS
@hide:
    LDA      WV_OM                  ; with an objects' margin, a sprite left out takes no sprite of
    BEQ      :+                     ; the budget ($2C, which bank 3 $8127 counts down for it too):
    INC      SPR_LEFT               ; the leftover slots the build hides after it ($8040) would
:   SEC                             ; miss as many and keep last frames' sprites, their high bytes
    RTS                             ; cleared, on the screen (owner's movies mv9/mv10 of 2026-12-31:
@mhide:                             ; half crawlers, balls at the left edge). Margin 0: the game's.
    PLA
    INC      SPR_LEFT               ; (only with an objects' margin)
    SEC
    RTS
@onscr:
    LDA      WV_MPASS               ; the margins' pass: the screen's sprites drawn already
    BNE      @hide
    JMP      @screen

; The touches (bank 5 $AD98 the player's, $AD0A his weapon's, in place of LDX $04A4,Y): an
; object of slot Y + 2 past the original's band (x page 1 and its low byte from $20 to $DF:
; from 288 on, or left of -32) is left out (the loop's next, $ADFD or $AD43); otherwise the
; game's load of its kind.
TOUCH_NEXT      = $ADFD
WEAPON_NEXT     = $AD43
OBJ_KIND2       = $04A4
wide_touch:
    LDA      WV_OM                  ; with an objects' margin, no object off the screen (x page 1):
    BEQ      :+                     ; the touch compares the low bytes (an object active in a
    LDA      OBJ_FLAGS + 2,Y        ; margin, 256 + x, would touch Rygar at x)
    LSR      A
    BCS      :++
:   JSR      past_band
    BCS      :+
    LDX      OBJ_KIND2,Y
    RTS
:   PLA
    PLA
    JMP      TOUCH_NEXT

wide_weapon:
    LDA      WIDE_OPTIONS           ; rygar_attacks_4_3 off: the weapon's and the object's x on
    AND      #OPT_ATTACKS           ; 9 bits, for every object
    BEQ      @off
    JSR      past_band              ; on: an object past the original's band left out
    BCC      @hit
    BCS      @skip
@off:
    LDA      WV_OM
    BEQ      @hit                   ; no objects' margin: the game's
    LDX      #$01                   ; the weapon's x on 16 bits
    JSR      screen_x
    LDA      WV_X
    STA      WV_HI
    LDA      OBJ_X + 1
    STA      WV_LO
    TYA                             ; the object's (slot Y + 2)
    CLC
    ADC      #$02
    TAX
    JSR      screen_x
    LDA      WV_LO                  ; their distance: the game's low-byte test stands for it
    SEC                             ; only below 128 (otherwise a low byte matches through
    SBC      OBJ_X,X                ; the wrap of 256)
    STA      WV_N
    LDA      WV_HI
    SBC      WV_X
    BEQ      :+
    CMP      #$FF
    BNE      @skip
    LDA      WV_N
    BMI      @hit
    BPL      @skip
:   LDA      WV_N
    BMI      @skip
@hit:
    LDX      OBJ_KIND2,Y
    RTS
@skip:
    PLA
    PLA
    JMP      WEAPON_NEXT

; ---------------------------------------------------------------------------------------------
; The area's list read ahead. The game makes an area's objects as its strips come in: task 4
; (bank 6 $9600, run when the camera enters another 16-pixel cell, $0304 its direction: 1 up, 2
; down, 3 left, 4 right) takes the strip at the screen's edge ($08 the cell down, $09 across:
; the camera's, plus 16 across scrolling right), the generators of that strip ($962E-$9693, two
; records at $0608) then the list's entries in it ($9696: a range test $984D, the area's limit
; $31, the made flags $A0 for ids from $40), each made by $CD46 at its place from the camera
; ($9786: 8 pixels per cell). The task's address in the tasks' table ($C1B0) points to
; wide_spawn_task: the game's task, then, scrolling across with an objects' margin, the same
; list's entries ($9696) for the columns up to OM / 16 cells past the game's: every column passed
; since the last read-ahead (a new area, a turn or a jump of the camera starts from the game's
; own column). An entry made ahead is not made again at the game's column (wide_spawn); one that
; could not be made ahead (no slot, the limit) is made there by the game, as in the original.

WV_DIR          = EXT + $207    ; this read-ahead's direction
WV_SDIR         = EXT + $208    ; the last read-ahead's direction, area, game's column, wide one
WV_SAREA        = EXT + $209
WV_SCOL         = EXT + $20A
WV_WCOL         = EXT + $20B
WV_HACKCOL      = EXT + $20C    ; the list read at a column ahead of the game's
WV_COL          = EXT + $20D    ; the column being read
WV_YCELL        = EXT + $20F    ; the camera's cell down
WV_GCOL         = EXT + $210    ; the game's column of this read-ahead
WV_ALIVE_LO     = EXT + $211    ; the slots alive before a spawn (2-9, 10-15)
WV_ALIVE_HI     = EXT + $212
WV_ENTRY        = EXT + $213    ; the entry being made
WV_N            = EXT + $214    ; scratch
WV_SLEEP        = EXT + $220    ; per slot: 0 awake, 1 asleep right of the screen, 2 left
WV_STYPE        = EXT + $230    ; per slot: the kind it was put to sleep with
WV_DONE         = EXT + $240    ; 16 entries made ahead (the entry + 1, 0 free)
SPAWN_TASK      = $9600
SPAWN_LIST      = $9696
SPAWN_MAKE      = $CD46
STRIP_DIR       = $0304

wide_spawn_task:
    LDA      STRIP_DIR
    STA      WV_DIR
    LDA      #$00
    STA      WV_HACKCOL
    JSR      SPAWN_TASK
    LDA      WV_OM
    BEQ      @out
    LDA      WV_DIR
    CMP      #$03
    BCS      :+                     ; down or up: the game's only
@out:
    RTS
:
    ; The game's column: the camera's cell across, plus 16 scrolling right.
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      WV_N
    LDA      CAMERA_X
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ORA      WV_N
    LDX      WV_DIR
    CPX      #$04
    BNE      :+
    CLC
    ADC      #$10
:   STA      WV_GCOL
    LDA      CAMERA_Y_SCREEN
    AND      #$0F
    STA      WV_N
    LDA      CAMERA_Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ASL      WV_N
    ORA      WV_N
    STA      WV_YCELL
    ; A new start: another area or direction, or the camera moved more than a cell.
    LDA      AREA
    CMP      WV_SAREA
    BNE      @new
    LDA      WV_DIR
    CMP      WV_SDIR
    BNE      @new
    LDA      WV_GCOL
    SEC
    SBC      WV_SCOL
    CLC
    ADC      #$01
    CMP      #$03
    BCS      @new
    LDA      WV_WCOL                ; from the last wide column on
    STA      WV_COL
    JMP      @sweep
@new:
    LDA      #$00                   ; the entries made ahead forgotten, the sleepers kept
    LDX      #$0F
:   STA      WV_DONE,X
    DEX
    BPL      :-
    LDA      WV_GCOL                ; from the game's own column on
    STA      WV_COL
@sweep:
    LDA      AREA
    STA      WV_SAREA
    LDA      WV_DIR
    STA      WV_SDIR
    LDA      WV_GCOL
    STA      WV_SCOL
    LDA      WV_OM                  ; the wide column: OM / 16 cells past the game's
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_N
    LDA      WV_DIR
    CMP      #$04
    BNE      @leftward
    LDA      WV_GCOL
    CLC
    ADC      WV_N
    BCC      :+
    LDA      #$FF
:   STA      WV_WCOL
@right:
    LDA      WV_COL
    CMP      WV_WCOL
    BCS      @done
    INC      WV_COL
    JSR      read_column
    JMP      @right
@leftward:
    LDA      WV_GCOL
    SEC
    SBC      WV_N
    BCS      :+
    LDA      #$00
:   STA      WV_WCOL
@left:
    LDA      WV_WCOL
    CMP      WV_COL
    BCS      @done
    DEC      WV_COL
    JSR      read_column
    JMP      @left
@done:
    RTS

; The list's entries of column WV_COL, read by the game's own code from $9696.
read_column:
    LDA      WV_YCELL
    STA      $08
    LDA      WV_COL
    STA      $09
    LDA      WV_DIR
    STA      STRIP_DIR
    LDA      #$01
    STA      WV_HACKCOL
    LDA      $44                    ; the area's special cell ($96B5-$96C2 sets it from a column
    PHA                             ; at the screen's edge): the game's own column's, kept
    LDA      $45
    PHA
    JSR      SPAWN_LIST
    PLA
    STA      $45
    PLA
    STA      $44
    LDA      #$00
    STA      WV_HACKCOL
    RTS

; An entry's spawn (bank 6 $9779, in place of JSR $CD46). At the game's column: not made again
; when the hack made it ahead (once; it is forgotten then); otherwise the game's spawn, the
; slots it took awake. Ahead: the game's spawn, the entry remembered when made, its slots asleep
; with margin_freeze.
wide_spawn:
    LDX      $0A
    LDA      $0100,X
    STA      WV_ENTRY
    JSR      alive_snapshot
    LDA      WV_HACKCOL
    BNE      @ahead
    LDX      #$0F
:   LDA      WV_DONE,X
    SEC
    SBC      #$01
    CMP      WV_ENTRY
    BEQ      @made_ahead
    DEX
    BPL      :-
    JSR      record_of_entry        ; a picture of it forgotten by a new start: the game's
    JSR      SPAWN_MAKE
    LDA      #$00
    JMP      new_slots
@made_ahead:
    LDA      #$00
    STA      WV_DONE,X
    RTS
@ahead:
    LDA      $02                    ; the reserve: the slots left to the game (its spawn id)
    JSR      reserve_full
    BCS      @done
    JSR      SPAWN_MAKE
    BCC      @done                  ; not made: the game's column makes it
    LDX      #$0F
:   LDA      WV_DONE,X
    BEQ      :+
    DEX
    BPL      :-
    BMI      :++                    ; the list full: not remembered
:   LDA      WV_ENTRY
    CLC
    ADC      #$01
    STA      WV_DONE,X
:   LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_DIR                 ; asleep: 1 right (direction 4), 2 left (3)
    AND      #$01
    CLC
    ADC      #$01
    JMP      new_slots
@done:
    RTS

; The enemy slots alive (2-15), as two bitmaps.
alive_snapshot:
    LDX      #$0F
    LDA      #$00
    STA      WV_ALIVE_LO
    STA      WV_ALIVE_HI
:   LDA      OBJ_FLAGS,X
    ASL      A
    ROL      WV_ALIVE_LO
    ROL      WV_ALIVE_HI
    DEX
    CPX      #$01
    BNE      :-
    RTS

; The slots made since alive_snapshot get sleep state A (0 awake), and their kind.
new_slots:
    STA      WV_N
    LDX      #$02
@slot:
    LDA      OBJ_FLAGS,X
    BPL      @next
    TXA                             ; alive before? its bit in the snapshot (slot 15 first)
    PHA
    LDA      WV_ALIVE_LO
    STA      WV_LO
    LDA      WV_ALIVE_HI
    STA      WV_HI
    CPX      #$02
    BEQ      :++
:   LSR      WV_HI
    ROR      WV_LO
    DEX
    CPX      #$02
    BNE      :-
:   PLA
    TAX
    LDA      WV_LO
    LSR      A
    BCS      @next                  ; alive before
    LDA      WV_N
    STA      WV_SLEEP,X
    LDA      OBJ_KIND,X
    STA      WV_STYPE,X
    LDA      #$00                   ; its picture not taken yet
    STA      WV_PIC,X
    LDA      WV_ENTRY               ; its list entry (for a sleeper)
    STA      WV_ENTRYS,X
@next:
    INX
    CPX      #$10
    BNE      @slot
    RTS

; The place of a list's object across (bank 6 $97CE, in place of EOR #$0F / ORA #$10, after a
; place below the camera's cell): for y (a view from above: the second axis), the game's wrap of
; 15 cells, as the game's; across (X = 1, a side view) for a column the hack reads left of the screen,
; the cells less as they are (the game's own reads keep its wrap).
wide_neg:
    CPX      #$01
    BNE      :+
    PHA
    LDA      WV_HACKCOL
    BEQ      @game
    PLA
    RTS
@game:
    PLA
:   EOR      #$0F
    ORA      #$10
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An object made ahead by the hack
; waits, its routine not run, until it reaches the place the game makes it at (x 256 right of the
; screen, 0 left of it: the list's places are whole cells from the camera's, bank 6 $9786); it moves with the scroll as the others
; and is removed past the band as the game removes it. Its sprites are greyed with the tint.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OBJ_KIND        = $04A2
OBJ_RUN         = $B243         ; bank 5: an object's routine, for slot X
OBJ_BAND        = $B0E1         ; bank 5: its bands' test
OBJ_REMOVE      = $B0CB         ; bank 5: removes slot $1E and those linked to it

; The enemies' loop's call (bank 5 $AF7A, in place of JSR $B243).
wide_ai:
    LDA      WV_SLEEP,X
    BEQ      @run
    LDA      OBJ_KIND,X
    CMP      WV_STYPE,X
    BNE      @wake                  ; another object in the slot
    JSR      screen_x
    LDA      WV_SLEEP,X
    CMP      #$01
    BNE      @left
    LDA      WV_X                   ; right: awake from 256 down
    BEQ      @wake
    CMP      #$01
    BNE      @wake
    LDA      OBJ_X,X
    CMP      #$01
    BCC      @wake
    BCS      @asleep
@left:
    LDA      WV_X                   ; left: awake from 0 on
    BEQ      @wake
    CMP      #$FF
    BNE      @wake
@asleep:
    JSR      OBJ_BAND
    LDA      OBJ_FLAGS,X
    BMI      :+
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      OBJ_REMOVE
:   LDA      WV_PIC,X               ; its picture: the frame its first run shows
    BNE      :+
    JSR      take_picture
:   LDA      WV_SFRAME,X
    STA      OBJ_FRAME,X
    LDA      WIDE_OPTIONS_HI        ; slotless: a record in hack RAM, its slots freed
    AND      #OPT_SLOTLESS
    BEQ      :+
    JSR      capture
:   RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JSR      margin_side
    BNE      :+
    JMP      OBJ_RUN
:   JMP      margin_run

; The high byte of slot X's x into WV_X (0 on the screen, 1 right, $FF left).
screen_x:
    LDA      #$00
    STA      WV_X
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      :++
    LDA      OBJ_X,X
    CMP      #$80
    LDA      #$01
    BCC      :+
    LDA      #$FF
:   STA      WV_X
:   RTS

; ---------------------------------------------------------------------------------------------
; Enemies active in the margins. The game runs an object's whole logic (its walls, floors and
; ground: bank 5 $9273, $90CF; the crawler's rush at Rygar, $BE64; the timed enemy's life, $BCF0)
; only while it is shown, that is on the screen (the shown band, bank 5 $B201/$B222), and on an
; 8-bit x with the screen's terrain. An awake object of the objects' margin (x page 1, within OM
; of an edge, y on the screen's height, linked to no other) has its routine run with the world
; moved by 128 pixels: the camera 128 farther its way, the object and Rygar 128 back (their x
; on 9 bits), so that the game sees it on the screen, where it is in the world; its terrain read
; from the collision rings ($038A, $040E: 33 columns of 8 pixels, the screen's, bank 6 $9235)
; filled for its columns past the screen from the decoder's terrain port ($500D-$5017: the game's
; own strip routine run for that column), the screen's bytes put back after. The objects it
; makes come back with it.

MRUN_LINES      = 12            ; the overclock per routine run in a margin
TER_LO          = EXT + $00D    ; the terrain port: a world column of 8 pixels (low, high: asks)
TER_HI          = EXT + $00E
TER_OK          = EXT + $00F    ; 1: known
TER_DATA        = EXT + $010    ; its $038A bytes, then its $040E bytes
RING_A          = $038A
RING_B          = $040E
WV_SIDE         = EXT + $780    ; the margin of the run: 1 right, $FF left
WV_C15          = EXT + $781    ; the camera kept
WV_C17          = EXT + $782
WV_MSLOT        = EXT + $785    ; the object run
WV_NSV          = EXT + $786    ; the ring's slots replaced
WV_K            = EXT + $787    ; scratch
WV_CL           = EXT + $788    ; a world column
WV_CH           = EXT + $789
WV_CCL          = EXT + $78A    ; the camera's column
WV_CCH          = EXT + $78B
WV_MRUNS        = EXT + $78C    ; the routines run in a margin this frame
WV_T            = EXT + $78D
WV_SVIX         = EXT + $790    ; per slot replaced: its offset in the rings, its 8 bytes
WV_SV           = EXT + $798
WV_PRE          = EXT + $7D8    ; the flags before the run (16)
WV_DL           = EXT + $783    ; the move D of the run (signed)
WV_DH           = EXT + $784
WV_AL           = EXT + $78E    ; a 9-bit x (signed)
WV_AH           = EXT + $78F

; A = the margin slot X's object is active in (1 right, $FF left), 0 when the game's (Z set).
margin_side:
    LDA      WV_OM
    BEQ      @no
    LDA      OBJ_FLAGS,X
    AND      #$03
    BEQ      @screen                ; on the screen: its strip right of the shown band
    CMP      #$01
    BNE      @no                    ; above or below the screen
@page:
    LDA      OBJ_LINK,X
    BNE      @no                    ; linked to another slot
    LDY      #$0F
:   LDA      OBJ_FLAGS,Y            ; another live slot linked to it
    BPL      :+
    TXA
    CMP      OBJ_LINK,Y
    BEQ      @no
:   DEY
    BPL      :--
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      @right                 ; on the screen (232-255)
    LDA      OBJ_X,X
    BMI      @left
    CMP      WV_OM                  ; right: 256 + x below 256 + OM
    BCS      @no
@right:
    LDA      #$01
    BNE      @set
@left:
    CLC                             ; left: x - 256 from -OM on
    ADC      WV_OM
    BCC      @no
    LDA      #$FF
@set:
    STA      WV_SIDE
    RTS
@screen:
    LDA      OBJ_X,X                ; x 232-255: on the screen, out of the shown band (bank 5
    CMP      #232                   ; $B201/$B222: x / 2 below $74 for the walkers), where a
    BCS      @page                  ; walker coming in from a margin would hide, a ball vanish
@no:
    LDA      #$00
    RTS

margin_run:
    STX      WV_MSLOT
    LDA      CAMERA_X_SCREEN
    STA      WV_C15
    LDA      CAMERA_X
    STA      WV_C17
    JSR      margin_fill
    LDY      #$0F
:   LDA      OBJ_FLAGS,Y
    STA      WV_PRE,Y
    DEY
    BPL      :-
    LDX      #$00                   ; the move D: the middle of Rygar and the object at 128 (the
    JSR      get9                   ; game's tests compare their low bytes), the object kept in
    LDA      WV_AL                  ; the shown band, [0, 231]
    STA      WV_DL
    LDA      WV_AH
    STA      WV_DH
    LDX      WV_MSLOT
    JSR      get9
    LDA      WV_AL                  ; D = 128 - (object + Rygar) / 2
    CLC
    ADC      WV_DL
    STA      WV_DL
    LDA      WV_AH
    ADC      WV_DH
    CMP      #$80
    ROR      A
    ROR      WV_DL
    STA      WV_DH
    LDA      #$80
    SEC
    SBC      WV_DL
    STA      WV_DL
    LDA      #$00
    SBC      WV_DH
    STA      WV_DH
    LDA      WV_AL                  ; the object then: below 0, at 0; past 231, at 231
    CLC
    ADC      WV_DL
    LDA      WV_AH
    ADC      WV_DH
    BEQ      @inside
    BPL      @past
    LDA      #$00                   ; D = 0 - object
    SEC
    SBC      WV_AL
    STA      WV_DL
    LDA      #$00
    SBC      WV_AH
    STA      WV_DH
    JMP      @move
@inside:
    LDA      WV_AL
    CLC
    ADC      WV_DL
    CMP      #232
    BCC      @move
@past:
    LDA      #231                   ; D = 231 - object
    SEC
    SBC      WV_AL
    STA      WV_DL
    LDA      #$00
    SBC      WV_AH
    STA      WV_DH
@move:
    LDA      WV_DH                  ; D up to the camera's x (12 bits): the camera never wraps
    BMI      @go                    ; below 0 (its screen nibble to 15 would put the ring's
    LDA      CAMERA_X_SCREEN        ; reads 512 columns off, slot + 17); the object then at its
    AND      #$0F                   ; x in the area, from 0
    BNE      @go
    LDA      CAMERA_X
    CMP      WV_DL
    BCS      @go
    STA      WV_DL
@go:
    JSR      add_delta              ; the object and Rygar on by D, the camera back by D
    LDX      #$00
    JSR      add_delta
    LDA      CAMERA_X
    SEC
    SBC      WV_DL
    STA      CAMERA_X
    LDA      CAMERA_X_SCREEN
    AND      #$F0
    STA      WV_T
    LDA      CAMERA_X_SCREEN
    SBC      WV_DH
    AND      #$0F
    ORA      WV_T
    STA      CAMERA_X_SCREEN
    INC      WV_MRUNS
    LDX      WV_MSLOT
    JSR      OBJ_RUN
    LDA      WV_C15
    STA      CAMERA_X_SCREEN
    LDA      WV_C17
    STA      CAMERA_X
    JSR      margin_unfill
    LDX      #$00                   ; Rygar (his flags' bit 7 is not his life), the object,
    BEQ      @back                  ; the objects it made: back
@slot:
    LDA      OBJ_FLAGS,X
    BPL      @next
    CPX      WV_MSLOT
    BEQ      @back
    CPX      #$02
    BCC      @next
    LDA      WV_PRE,X
    BMI      @next
@back:
    JSR      sub_delta
@next:
    INX
    CPX      #$10
    BNE      @slot
    LDX      WV_MSLOT
    RTS

; Slot X's x on 9 bits (its flags' bit 0: right of the screen below $80, left from it) into
; WV_AL / WV_AH (signed), and back.
get9:
    JSR      screen_x
    LDA      OBJ_X,X
    STA      WV_AL
    LDA      WV_X
    STA      WV_AH
    RTS
put9:
    LDA      WV_AL
    STA      OBJ_X,X
    LDA      WV_AH
    BEQ      :+
    LDA      #$01
:   STA      WV_N
    LDA      OBJ_FLAGS,X
    AND      #$FE
    ORA      WV_N
    STA      OBJ_FLAGS,X
    RTS

; Slot X's x on 9 bits plus D, minus D.
add_delta:
    JSR      get9
    LDA      WV_AL
    CLC
    ADC      WV_DL
    STA      WV_AL
    LDA      WV_AH
    ADC      WV_DH
    STA      WV_AH
    JMP      put9
sub_delta:
    JSR      get9
    LDA      WV_AL
    SEC
    SBC      WV_DL
    STA      WV_AL
    LDA      WV_AH
    SBC      WV_DH
    STA      WV_AH
    JMP      put9

; The rings filled for 8 columns around slot X's object (its column - 2 to + 5), those past the
; screen's 33 (the camera's column on) and in the area's 16 screens, from the terrain port;
; the bytes replaced kept for margin_unfill.
margin_fill:
    LDA      #$00
    STA      WV_NSV
    LDA      CAMERA_X_SCREEN        ; the camera on 12 bits, its column
    AND      #$0F
    STA      WV_CH
    STA      WV_CCH
    LDA      CAMERA_X
    STA      WV_CL
    LSR      WV_CCH
    ROR      A
    LSR      WV_CCH
    ROR      A
    LSR      WV_CCH
    ROR      A
    STA      WV_CCL
    JSR      screen_x               ; the object in the world: the camera + its x on 9 bits
    LDA      WV_CL
    CLC
    ADC      OBJ_X,X
    STA      WV_CL
    LDA      WV_CH
    ADC      WV_X
    STA      WV_CH
    LDY      #$03                   ; its column (signed)
:   LDA      WV_CH
    CMP      #$80
    ROR      WV_CH
    ROR      WV_CL
    DEY
    BNE      :-
    LDA      WV_CL
    SEC
    SBC      #$02
    STA      WV_CL
    LDA      WV_CH
    SBC      #$00
    STA      WV_CH
    LDA      #$08
    STA      WV_K
@col:
    LDA      WV_CH
    BMI      @skip                  ; left of the area
    CMP      #$02
    BCS      @skip                  ; past its 16 screens
    LDA      WV_CL
    SEC
    SBC      WV_CCL
    STA      WV_T
    LDA      WV_CH
    SBC      WV_CCH
    BNE      @port
    LDA      WV_T
    CMP      #33
    BCC      @skip                  ; the screen's: the ring holds it
@port:
    LDA      WV_CL
    STA      TER_LO
    LDA      WV_CH
    STA      TER_HI
    LDA      TER_OK
    BEQ      @skip
    LDA      WV_CL                  ; its slot: the column mod 33 ($C55D)
    STA      WV_T
    LDY      WV_CH
@mod:
    CPY      #$00
    BNE      @sub
    LDA      WV_T
    CMP      #33
    BCC      @have
@sub:
    LDA      WV_T
    SEC
    SBC      #33
    STA      WV_T
    BCS      @mod
    DEY
    JMP      @mod
@have:
    JSR      margin_put
@skip:
    INC      WV_CL
    BNE      :+
    INC      WV_CH
:   DEC      WV_K
    BNE      @col
    RTS

; Ring slot A (a column mod 33) given the port's bytes, its own kept.
margin_put:
    ASL      A
    ASL      A
    TAY
    LDX      WV_NSV
    TYA
    STA      WV_SVIX,X
    TXA
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDA      RING_A + 0,Y
    STA      WV_SV + 0,X
    LDA      TER_DATA + 0
    STA      RING_A + 0,Y
    LDA      RING_A + 1,Y
    STA      WV_SV + 1,X
    LDA      TER_DATA + 1
    STA      RING_A + 1,Y
    LDA      RING_A + 2,Y
    STA      WV_SV + 2,X
    LDA      TER_DATA + 2
    STA      RING_A + 2,Y
    LDA      RING_A + 3,Y
    STA      WV_SV + 3,X
    LDA      TER_DATA + 3
    STA      RING_A + 3,Y
    LDA      RING_B + 0,Y
    STA      WV_SV + 4,X
    LDA      TER_DATA + 4
    STA      RING_B + 0,Y
    LDA      RING_B + 1,Y
    STA      WV_SV + 5,X
    LDA      TER_DATA + 5
    STA      RING_B + 1,Y
    LDA      RING_B + 2,Y
    STA      WV_SV + 6,X
    LDA      TER_DATA + 6
    STA      RING_B + 2,Y
    LDA      RING_B + 3,Y
    STA      WV_SV + 7,X
    LDA      TER_DATA + 7
    STA      RING_B + 3,Y
    INC      WV_NSV
    LDX      WV_MSLOT
    RTS

; The rings' bytes margin_fill replaced, put back.
margin_unfill:
    LDX      WV_NSV
    BEQ      @done
@n:
    DEX
    STX      WV_T
    LDY      WV_SVIX,X
    TXA
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDA      WV_SV + 0,X
    STA      RING_A + 0,Y
    LDA      WV_SV + 1,X
    STA      RING_A + 1,Y
    LDA      WV_SV + 2,X
    STA      RING_A + 2,Y
    LDA      WV_SV + 3,X
    STA      RING_A + 3,Y
    LDA      WV_SV + 4,X
    STA      RING_B + 0,Y
    LDA      WV_SV + 5,X
    STA      RING_B + 1,Y
    LDA      WV_SV + 6,X
    STA      RING_B + 2,Y
    LDA      WV_SV + 7,X
    STA      RING_B + 3,Y
    LDX      WV_T
    BNE      @n
@done:
    LDX      WV_MSLOT
    RTS

; ---------------------------------------------------------------------------------------------
; An asleep object's picture. A sleeper's routine never ran: its frame ($0562) is the slot's
; last occupant's. Its picture is the frame its first run gives (the frame the original shows
; when it makes the object): the routine run once on a copy, everything it may change put back
; (the zero page, the objects' tables $0492-$0606), only that frame kept.

OBJ_FRAME       = $0562
OBJ_TABLES      = $0492         ; the objects' tables, $0492-$0606
SNAP_ZP         = EXT + $300    ; the copy: the zero page, then the tables at their own low bytes
SNAP_04         = EXT + $400
SNAP_05         = EXT + $500
SNAP_06         = EXT + $600
WV_PIC          = EXT + $250    ; per slot: its picture taken
WV_SFRAME       = EXT + $260    ; per slot: its picture's frame
WV_ENTRYS       = EXT + $2F0    ; per slot: the list entry a sleeper was made from
WV_SLOTP        = EXT + $2E1    ; scratch: the slot
WV_PFRAME       = EXT + $2E2

take_picture:
    STX      WV_SLOTP
    LDY      #$00
:   LDA      $0000,Y
    STA      SNAP_ZP,Y
    LDA      $0500,Y
    STA      SNAP_05,Y
    INY
    BNE      :-
    LDY      #<OBJ_TABLES
:   LDA      $0400,Y
    STA      SNAP_04,Y
    INY
    BNE      :-
:   LDA      $0600,Y
    STA      SNAP_06,Y
    INY
    CPY      #$20                   ; and $0607-$061F (the player's $0610-$061C)
    BNE      :-
    LDY      #$0F                   ; the tasks' states $0300-$030F ($0301, $0306-$030A) and the
:   LDA      $0300,Y                ; sound's requests $0740-$077F ($CD00), at the free low bytes
    STA      SNAP_04,Y              ; of SNAP_04
    DEY
    BPL      :-
    LDY      #$3F
:   LDA      $0740,Y
    STA      SNAP_04 + $40,Y
    DEY
    BPL      :-
    JSR      OBJ_RUN
    LDX      WV_SLOTP
    LDA      OBJ_FRAME,X
    STA      WV_PFRAME
    LDY      #$00
:   LDA      SNAP_ZP,Y
    STA      $0000,Y
    LDA      SNAP_05,Y
    STA      $0500,Y
    INY
    BNE      :-
    LDY      #<OBJ_TABLES
:   LDA      SNAP_04,Y
    STA      $0400,Y
    INY
    BNE      :-
:   LDA      SNAP_06,Y
    STA      $0600,Y
    INY
    CPY      #$20
    BNE      :-
    LDY      #$0F
:   LDA      SNAP_04,Y
    STA      $0300,Y
    DEY
    BPL      :-
    LDY      #$3F
:   LDA      SNAP_04 + $40,Y
    STA      $0740,Y
    DEY
    BPL      :-
    LDX      WV_SLOTP
    LDA      WV_PFRAME
    STA      WV_SFRAME,X
    LDA      #$01
    STA      WV_PIC,X
    STA      WV_BIG
    RTS

; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). An asleep object gives its slots back: it becomes a
; record in hack RAM (its spawn id $05E9 and list id $05F8, the two the game's spawn $CD46 makes
; it from, its list entry, its place in the area, its picture), its slots freed as the game frees
; them ($B0CB, the object and those linked to it). Each sprite build draws the records through
; the game's own build ($80AA), each in a free slot lent for the build alone and put back after.
; Each frame, before the tasks, a record that reaches the place the game makes its objects at
; (as a sleeper wakes) is made in slots by the game's spawn $CD46 from its two ids at its place:
; every byte the game reads, as the game makes it at its column; one past the band behind is
; dropped (its entry left for the game's column).

OPT_SLOTLESS    = $04           ; bit 10 (the options' second byte): margin_freeze_slotless
REC_N           = 8
WR_USE          = EXT + $270    ; per record: 0 free, 1 right of the screen, 2 left
WR_SPAWN        = EXT + $278    ; the spawn id ($02 of $CD46)
WR_LIST         = EXT + $280    ; the list id ($03)
WR_ENTRY        = EXT + $288    ; the list entry
WR_XLO          = EXT + $290    ; the x in the area (the screen's plus the camera's)
WR_XHI          = EXT + $298
WR_YLO          = EXT + $2A0    ; the y in the area (the camera's y in lines: screens of 240)
WR_YHI          = EXT + $2A8
WR_FRAME        = EXT + $2B0    ; the picture
WR_AREA         = EXT + $2B8    ; the area of the records
WR_IX           = EXT + $2B9    ; scratch: the record
WV_CXLO         = EXT + $2BA    ; the camera in the area
WV_CXHI         = EXT + $2BB
WV_CYLO         = EXT + $2BC
WV_CYHI         = EXT + $2BD
WV_SXLO         = EXT + $2BE    ; a record's place on the screen
WV_SXHI         = EXT + $2BF
WV_SYLO         = EXT + $2C0
WV_SYHI         = EXT + $2C1
WL_N            = EXT + $2C2    ; the slots lent for the build: count, then per lent slot its
WL_SLOT         = EXT + $2C8    ; number and the bytes put back
WL_FRAME        = EXT + $2D0
WL_Y            = EXT + $2D8
WL_X            = EXT + $2E8
OBJ_Y           = $04F2
OBJ_SPAWN       = $05E9
OBJ_LIST        = $05F8
OBJ_LINK        = $05AD

; The camera's place in the area: x = screens x 256 + pixels, y = screens x 240 + lines.
camera16:
    LDA      CAMERA_X
    STA      WV_CXLO
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      WV_CXHI
    LDA      CAMERA_Y_SCREEN
    AND      #$0F
    STA      WV_CYHI                ; s x 256 - s x 16 + lines
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_N
    LDA      #$00
    SEC
    SBC      WV_N
    STA      WV_CYLO
    LDA      WV_CYHI
    SBC      #$00
    STA      WV_CYHI
    LDA      WV_CYLO
    CLC
    ADC      CAMERA_Y
    STA      WV_CYLO
    LDA      WV_CYHI
    ADC      #$00
    STA      WV_CYHI
    RTS

; Record X's place on the screen into WV_SX / WV_SY.
record_screen:
    LDA      WR_XLO,X
    SEC
    SBC      WV_CXLO
    STA      WV_SXLO
    LDA      WR_XHI,X
    SBC      WV_CXHI
    STA      WV_SXHI
    LDA      WR_YLO,X
    SEC
    SBC      WV_CYLO
    STA      WV_SYLO
    LDA      WR_YHI,X
    SBC      WV_CYHI
    STA      WV_SYHI
    RTS

; Slot X (asleep, kept) into a free record, its slots freed; none free: it stays in its slot.
capture:
    LDY      #REC_N - 1
:   LDA      WR_USE,Y
    BEQ      @free
    DEY
    BPL      :-
    RTS
@free:
    STX      WV_SLOTP
    JSR      camera16
    LDX      WV_SLOTP
    LDA      WV_SLEEP,X
    STA      WR_USE,Y
    LDA      OBJ_SPAWN,X
    STA      WR_SPAWN,Y
    LDA      OBJ_LIST,X
    STA      WR_LIST,Y
    LDA      WV_ENTRYS,X
    STA      WR_ENTRY,Y
    LDA      WV_SFRAME,X
    STA      WR_FRAME,Y
    LDA      AREA
    STA      WR_AREA
    JSR      screen_x               ; x: the screen's 9 bits signed, plus the camera's
    LDA      OBJ_X,X
    CLC
    ADC      WV_CXLO
    STA      WR_XLO,Y
    LDA      WV_X
    ADC      WV_CXHI
    STA      WR_XHI,Y
    LDA      #$00                   ; y: the same with its page (bit 1)
    STA      WV_X
    LDA      OBJ_FLAGS,X
    AND      #$02
    BEQ      :++
    LDA      OBJ_Y,X
    CMP      #$80
    LDA      #$01
    BCC      :+
    LDA      #$FF
:   STA      WV_X
:   LDA      OBJ_Y,X
    CLC
    ADC      WV_CYLO
    STA      WR_YLO,Y
    LDA      WV_X
    ADC      WV_CYHI
    STA      WR_YHI,Y
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      $1E                    ; the game's removal of the object and those linked to it
    PHA
    STX      $1E
    JSR      OBJ_REMOVE
    PLA
    STA      $1E
    LDX      WV_SLOTP
    RTS

; The enemies' task (task 9, its word in the tasks' table at $C1BA): the records woken or
; dropped (after the camera's task, as a sleeper wakes in the enemies' loop), in play only, then
; the game's task.
wide_enemy_task:
    JSR      records_update
    JMP      ENEMY_TASK

ENEMY_TASK      = $AF66

records_update:
    LDA      AREA                   ; another area: the records dropped
    CMP      WR_AREA
    BEQ      :+
    JMP      records_clear
:   LDA      STATE                  ; a door, a menu: they wait
    BNE      @out
    LDA      TASK_PLAY
    BEQ      @out
    CMP      #$03
    BCS      @out
    JSR      camera16
    LDX      #REC_N - 1
@record:
    STX      WR_IX
    LDA      WR_USE,X
    BEQ      @next
    JSR      record_screen
    LDA      WR_USE,X
    CMP      #$01
    BNE      @left
    ; Right: dropped past 256 + OM + 32 (the camera went back) or once passed below 240 (no
    ; room for it a cell long: the game's column is gone), made from 256 down.
    LDA      WV_SXHI
    BMI      @drop
    BEQ      @rlow
    CMP      #$01
    BNE      @drop
    LDA      WV_SXLO
    BEQ      @wake
    LDA      WV_OM
    CLC
    ADC      #$20
    CMP      WV_SXLO
    BCC      @drop
    BCS      @next
@rlow:
    LDA      WV_SXLO
    CMP      #$F0
    BCS      @wake
    BCC      @drop
@left:
    ; Left: dropped left of -OM - 32 or once passed from 16 on, made from 0 up.
    LDA      WV_SXHI
    BEQ      @llow
    CMP      #$FF
    BNE      @drop
    LDA      #$E0
    SEC
    SBC      WV_OM
    CMP      WV_SXLO
    BEQ      @next
    BCC      @next
    BCS      @drop
@llow:
    LDA      WV_SXLO
    CMP      #$10
    BCC      @wake
@drop:
    JSR      record_drop
@next:
    LDX      WR_IX
    DEX
    BPL      @record
@out:
    RTS
@wake:
    JSR      record_make
    JMP      @next

; Record X dropped, its entry left for the game's column.
record_drop:
    LDA      #$00
    STA      WR_USE,X
    LDA      WR_ENTRY,X
    CLC
    ADC      #$01
    LDY      #$0F
:   CMP      WV_DONE,Y
    BNE      :+
    LDA      #$00
    STA      WV_DONE,Y
    RTS
:   DEY
    BPL      :--
    RTS

; Every record dropped.
records_clear:
    LDA      AREA
    STA      WR_AREA
    LDX      #REC_N - 1
    LDA      #$00
:   STA      WR_USE,X
    DEX
    BPL      :-
    RTS

; Record WR_IX made in slots by the game's spawn at its place (WV_SX, WV_SY); no room: tried
; again the next frame.
record_make:
    LDA      WV_SXHI                ; x / 2 and y / 2 on 9 bits, as the game's list gives them
    LSR      A
    LDA      WV_SXLO
    ROR      A
    STA      $01
    LDA      WV_SYHI
    LSR      A
    LDA      WV_SYLO
    ROR      A
    STA      $00
    LDX      WR_IX
    LDA      WR_SPAWN,X
    STA      $02
    LDA      WR_LIST,X
    STA      $03
    JSR      alive_snapshot
    JSR      SPAWN_MAKE
    BCC      @wait
    LDY      $03                    ; the group's head: its places to the pixel, along its links
:   LDA      WV_SXLO
    STA      OBJ_X,Y
    LDA      WV_SYLO
    STA      OBJ_Y,Y
    LDA      OBJ_LINK,Y
    TAY
    BNE      :-
    LDA      #$00                   ; awake
    JSR      new_slots
    LDX      WR_IX
    LDA      #$00
    STA      WR_USE,X
@wait:
    RTS

; The sprite build's objects (bank 3 $803D, in place of JSR $80AA): the records lent free slots
; (kept, x page 1 in a margin, the picture, asleep for the tint), the game's build, the slots
; put back.
wide_spr_objs:
    LDA      #$00
    STA      WV_MPASS
    STA      WL_N
    JSR      $80AA                  ; the screen's pass: the game's build as it is
    LDA      WV_OM
    BEQ      :+
    LDA      SPR_LEFT               ; the margins' pass with the sprites left
    BPL      :++
:   JMP      deco_pass
:
    JSR      camera16
    LDX      #REC_N - 1
@record:
    STX      WR_IX
    LDA      WR_USE,X
    BEQ      @next
    JSR      record_screen
    LDA      WV_SYHI                ; on the screen's height
    BNE      @next
    LDY      #$02                   ; a free slot
:   LDA      OBJ_FLAGS,Y
    BEQ      @lend
    INY
    CPY      #$10
    BNE      :-
    BEQ      @build
@lend:
    TYA
    LDY      WL_N
    STA      WL_SLOT,Y
    TAY
    LDA      #$C0                   ; on the screen: kept and shown
    LDX      WV_SXHI
    BEQ      :+
    LDA      #$81                   ; in a margin: kept, x page 1
:   STA      OBJ_FLAGS,Y
    LDA      #$00                   ; the free slot's last occupant's mark left out
    STA      WV_HIDDEN,Y
    LDX      WL_N
    LDA      OBJ_FRAME,Y
    STA      WL_FRAME,X
    LDA      OBJ_Y,Y
    STA      WL_Y,X
    LDA      OBJ_X,Y
    STA      WL_X,X
    INC      WL_N
    LDX      WR_IX
    LDA      WR_FRAME,X
    STA      OBJ_FRAME,Y
    LDA      WV_SYLO
    STA      OBJ_Y,Y
    LDA      WV_SXLO
    STA      OBJ_X,Y
    LDA      WR_USE,X
    STA      WV_SLEEP,Y
@next:
    LDX      WR_IX
    DEX
    BPL      @record
@build:
    LDA      #$01                   ; the margins' pass: the build's loop again from slot 15, its
    STA      WV_MPASS               ; sprites after the screen's
    LDA      #$0F
    STA      $09
    JSR      $80B2
    LDA      #$00
    STA      WV_MPASS
    LDX      WL_N
    BEQ      @done
@put:
    DEX
    LDY      WL_SLOT,X
    LDA      #$00
    STA      OBJ_FLAGS,Y
    STA      WV_SLEEP,Y
    LDA      WL_FRAME,X
    STA      OBJ_FRAME,Y
    LDA      WL_Y,X
    STA      OBJ_Y,Y
    LDA      WL_X,X
    STA      OBJ_X,Y
    TXA
    BNE      @put
@done:
    JMP      deco_pass

; ---------------------------------------------------------------------------------------------
; The sprite decorations in the margins. Task 5 (bank 6 $9C51) draws the lines of the area's
; decoration list (the ropes and chains: entries of 4 cells, x1 y1 x2 y2, the list from bank 6
; $A0B7 by the area; two of them kept in $0608-$060F while one reaches the screen) as sprites,
; two per 16-pixel cell (bank 6 $9D8D, the cells 0 to 16 of the screen across, $9F6B a cell's
; sprites); the player hangs on them ($9E78 on, $9F13: $0612). The game's task is left as it is.
; After the objects' sprites (the build's leftover sprites, so that no sprite of the screen is
; lost for them), a pass draws the margin cells of every entry of the list that reaches a margin,
; each through the game's own line drawing ($9D8D) put in the record 0 for the call alone and
; given back, in the hack's mode: the cells from -DC to 16 + DC (DC the margin in cells), only
; the sprites past the screen's edges and within the margin, each with its high byte; neither
; the player's touch ($9F13) nor the rest of the task's line ($9E78 on) runs.

DECO_LINE       = $9D8D         ; bank 6: draws record X's line
DECO_LIST       = $A0B7         ; bank 6: the areas' decoration lists
DECO_X1         = $0608         ; the two records: x1, y1, x2, y2 (cells)
DECO_Y1         = $060A
DECO_X2         = $060C
DECO_Y2         = $060E
SPR_NEXT        = $08           ; the sprite build's next sprite (bank 3)
SPR_LEFT        = $2C           ; the sprites left, less one
SPR_START       = $2D           ; the first sprite of the frame's rotation
WV_DM           = EXT + $740    ; the decorations' margin (pixels) and in cells
WV_DC           = EXT + $741
WV_DMODE        = EXT + $742    ; 1 while the pass draws
WV_DBUD         = EXT + $743    ; sprites the pass may still place
WV_DSTART       = EXT + $744    ; the build's $2D kept
WV_DLIM         = EXT + $745    ; the cells' limit: 17 + 2 x DC
WV_DLO          = EXT + $746    ; the margins' cells: left from, right to
WV_DHI          = EXT + $747
WV_DY           = EXT + $748    ; the entry being read
WV_DSAVE        = EXT + $750    ; record 0 kept ($0608, $060A, $060C, $060E at +0, +2, +4, +6)

deco_pass:
    .ifdef NO_DECO                  ; a test build: no pass
    RTS
    .endif
    LDA      WIDE_HOST              ; the decorations' margin: the host's, at most DECO_MAX
    CMP      #DECO_MAX
    BCC      :+
    LDA      #DECO_MAX
:   AND      #$F8
    STA      WV_DM
    BNE      :+
@out:
    RTS
:   CLC
    ADC      #$0F
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_DC
    ASL      A
    ADC      #$11
    STA      WV_DLIM
    LDA      STATE                  ; in play only
    BNE      @out
    LDA      TASK_PLAY
    CMP      #$01
    BNE      @out                   ; side views
    LDA      SPR_LEFT
    BMI      @out                   ; no sprite left
    CLC
    ADC      #$01
    STA      WV_DBUD
    LDA      SPR_START
    STA      WV_DSTART
    LDA      $09                    ; the zero page the pass takes, given back after it
    PHA
    LDA      $0E
    PHA
    LDA      $0F
    PHA
    LDA      SPR_NEXT               ; the line drawing places from $0B, fills from $2D
    STA      $0B
    STA      SPR_START
    LDX      #$06
    JSR      BANK_SELECT
    LDX      #$01                   ; the camera's cells, as task 5 ($9C54): $09 across, $08 down
:   LDA      $16,X
    AND      #$F0
    ASL      A
    STA      $08,X
    LDA      $14,X
    AND      #$0F
    ORA      $08,X
    ROL      A
    ROL      A
    ROL      A
    ROL      A
    STA      $08,X
    DEX
    BPL      :-
    LDA      $09                    ; the margins' cells: [cc - DC, cc + 16 + DC]
    SEC
    SBC      WV_DC
    BCS      :+
    LDA      #$00
:   STA      WV_DLO
    LDA      $09
    CLC
    ADC      #$10
    BCS      :+
    ADC      WV_DC
    BCC      :++
:   LDA      #$FF
:   STA      WV_DHI
    LDX      #$06                   ; record 0 kept (record 1 is at the odd bytes)
:   LDA      DECO_X1,X
    STA      WV_DSAVE,X
    DEX
    DEX
    BPL      :-
    LDA      #$01
    STA      WV_DMODE
    LDA      AREA
    AND      #$FE
    TAY
    LDA      DECO_LIST,Y
    STA      $0E
    LDA      DECO_LIST + 1,Y
    STA      $0F
    LDY      #$00
@entry:
    LDA      ($0E),Y
    BEQ      @end
    STY      WV_DY
    ; Its cells across [min, max] against the margins' [DLO, DHI].
    STA      WV_N                   ; x1
    INY
    INY
    LDA      ($0E),Y                ; x2
    CMP      WV_N
    BCS      :+
    TAX                             ; x2 < x1: min x2, max x1
    LDA      WV_N
    JMP      :++
:   LDX      WV_N                   ; min x1, max x2
:   CMP      WV_DLO                 ; A = max, X = min
    BCC      @next
    CPX      WV_DHI
    BEQ      :+
    BCS      @next
:   JSR      deco_draw
    LDA      WV_DBUD
    BEQ      @end
@next:
    LDY      WV_DY
    INY
    INY
    INY
    INY
    BNE      @entry
@end:
    LDA      #$00
    STA      WV_DMODE
    LDX      #$06                   ; record 0 given back
:   LDA      WV_DSAVE,X
    STA      DECO_X1,X
    DEX
    DEX
    BPL      :-
    LDA      $0B                    ; the build goes on after the pass's sprites
    STA      SPR_NEXT
    LDA      WV_DSTART
    STA      SPR_START
    PLA
    STA      $0F
    PLA
    STA      $0E
    PLA
    STA      $09
    LDX      #$03
    JMP      BANK_SELECT

; Entry WV_DY of the list drawn as record 0.
deco_draw:
    LDY      WV_DY
    LDA      ($0E),Y
    STA      DECO_X1
    INY
    LDA      ($0E),Y
    STA      DECO_Y1
    INY
    LDA      ($0E),Y
    STA      DECO_X2
    INY
    LDA      ($0E),Y
    STA      DECO_Y2
    LDA      $0E
    PHA
    LDA      $0F
    PHA
    LDA      $0B                    ; the line's sprites filled from here
    STA      SPR_START
    LDX      #$00
    JSR      DECO_LINE
    PLA
    STA      $0F
    PLA
    STA      $0E
    RTS

; A cell of a line (bank 6 $9DD0, in place of LDA $01 / SEC / SBC $09 / STA $05 / STA $06 / BEQ /
; CMP #$11 / BCS: the BCS to $9E00 kept after the call): its offset from the camera's cell in $05
; and $06, carry set when left out. The game's: 0 to 16. The pass: from -DC to 16 + DC, shifted
; by DC.
wide_deco_cell:
    LDA      WV_DMODE
    BNE      :++
    LDA      $01
    SEC
    SBC      $09
    STA      $05
    STA      $06
    BEQ      :+
    CMP      #$11
    RTS
:   CLC
    RTS
:   LDA      $01
    SEC
    SBC      $09
    CLC
    ADC      WV_DC
    STA      $05
    STA      $06
    CMP      WV_DLIM
    RTS

; The sprites left before a cell (bank 6 $9DF7, in place of LDX $2C / CPX #$29): the game's room
; of 41; the pass counts its own (WV_DBUD).
wide_deco_budget:
    LDX      SPR_LEFT
    LDA      WV_DMODE
    BNE      :+
    CPX      #$29
    RTS
:   LDA      WV_DBUD
    CMP      #$02
    RTS

; The player's touch of a line's sprite (bank 6 $9F13, in place of CLC / LDA $0512): not for the
; pass's sprites.
wide_deco_touch:
    LDA      WV_DMODE
    BNE      :+
    CLC
    LDA      OBJ_X
    RTS
:   PLA
    PLA
    RTS

; The tiles of a line's sprites (bank 6 $9E41, in place of LDX $2D / CPX $0B, the BEQ to $9E95
; kept after the call): the pass returns to its caller when it placed none (the game goes on to
; the player's touch).
wide_deco_fill:
    LDA      WV_DMODE
    BEQ      :+
    LDX      SPR_START
    CPX      $0B
    BNE      :++
    PLA
    PLA
:   LDX      SPR_START
    CPX      $0B
:   RTS

; The rest of the task's line after its sprites (bank 6 $9E78, in place of CLC / LDX $15): the
; pass returns to its caller.
wide_deco_stop:
    LDA      WV_DMODE
    BNE      :+
    CLC
    LDX      CAMERA_X_SCREEN
    RTS
:   PLA
    PLA
    RTS

; A cell's two sprites across (bank 6 $9FA2, a JMP in place of LDA $05 / ASL A; $9F6B before it
; placed the y and took one from $04 and $05). The game's: its own code. The pass: x on 16 bits
; = ($05 - DC) x 16 + the camera's fine offset, only the sprites past the screen's edges and
; within the margin placed, their high bytes set.
wide_deco_x:
    LDA      WV_DMODE
    BNE      :+
    LDA      $05
    ASL      A
    JMP      $9FA5
:   LDA      $05
    SEC
    SBC      WV_DC
    STA      WV_LO
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDY      #$04
:   ASL      WV_LO
    ROL      WV_HI
    DEY
    BNE      :-
    LDA      #$10                   ; the fine offset ($9FAA)
    SEC
    SBC      CAMERA_X
    AND      #$0F
    BNE      :+
    LDA      #$10
:   CLC
    ADC      WV_LO
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    LDA      $02                    ; one sprite ($02 below 2): centred by 4
    CMP      #$02
    BCS      :+
    LDA      WV_LO
    CLC
    ADC      #$04
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
:   LDA      WV_LO
    STA      $05
    JSR      deco_sprite
    LDA      $02                    ; the second sprite ($02 2 and up), 8 to the right, its y
    CMP      #$02                   ; $04 - 4 (2) or + 4 ($9FDA)
    BCC      @done
    BNE      :+
    LDY      #$FB
    BNE      :++
:   LDY      #$03
:   TYA
    SEC
    ADC      $04
    STA      $0200,X
    LDA      WV_LO
    CLC
    ADC      #$08
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    JSR      deco_sprite
@done:
    JMP      $9FFD

; The pass's sprite at x WV_HI:WV_LO in sprite X: placed (its high byte, the next sprite) when
; past the screen's edges and within the margin, and while the pass has sprites left.
deco_sprite:
    LDA      WV_LO
    STA      $0203,X
    LDA      WV_HI
    BEQ      @no                    ; on the screen: the game's
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @no
    LDA      WV_LO                  ; left: x + DM >= 0
    CLC
    ADC      WV_DM
    BCC      @no
    BCS      @yes
@right:
    LDA      WV_LO                  ; right: x - 256 < DM
    CMP      WV_DM
    BCS      @no
@yes:
    LDA      WV_DBUD
    BEQ      @no
    DEC      WV_DBUD
    LDA      WV_HI
    STA      WIDE_SPRHI,X
    JMP      $A000                  ; the next sprite (bank 6)
@no:
    RTS

; At the game's column (wide_spawn): a record of entry WV_ENTRY (an entry forgotten by a new
; start) dropped, the game makes the object.
record_of_entry:
    LDX      #REC_N - 1
:   LDA      WR_USE,X
    BEQ      :+
    LDA      WR_ENTRY,X
    CMP      WV_ENTRY
    BNE      :+
    LDA      #$00
    STA      WR_USE,X
:   DEX
    BPL      :--
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The area's timed generator (task 8, bank 6 $AB0F: the area's
; program of waves $AB9B by $0308, an enemy every so many frames while the area's limit $31
; allows it) makes its enemy at a random edge of the screen: in a side view x = 0 or 256 (x / 2
; in $01: 0 or $80, $AB7E), in a view from above at the top or the bottom (the y, $00). With the
; option and an objects' margin, a side view's enemy is made at the wide view's edge instead:
; -OM or 256 + OM, the band moved out by as much, so that it keeps the game's slack before its
; removal (capped by the game's limit).

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns

; The generator's edge (bank 6 $AB7E, in place of LDA #$00 / BCS / LDA #$80 / STA $00,X; the
; carry the random edge, X the axis: 1 across in a side view). The game's edge always (x 0 or
; 256; the ball, kind 4, is made 48 pixels inside it): the enemy is pushed out once made
; (gen_push), noted here when the option, an objects' margin and the reserve allow it.
wide_edge:
    LDA      #$00                   ; no push unless noted below (a view from above, no margin)
    STA      WV_PUSH
    BCS      :+
    LDA      #$80
:   CPX      #$01
    BNE      @store
    PHA
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @game
    LDA      WV_OM
    BEQ      @game
    TYA
    PHA
    LDA      $08                    ; the reserve: at the screen's edge when short (the spawn id,
    JSR      reserve_full           ; $AB8F)
    PLA
    TAY
    LDX      #$01
    BCS      @game
    PLA
    PHA
    ORA      #$01                   ; $01 the left edge, $81 the right one
    STA      WV_PUSH
@game:
    PLA
@store:
    STA      $00,X
    RTS

; The generator's enemy pushed out (wide_gen_spawn, its group's head in $03), from the game's edge
; towards the wide view's, at most the room to the area's end (area_bounds, at most OM). A walker
; (ground found under it within 5 rows of its middle, at its column) goes 8 pixels at a time as
; long as the column there has that ground and its two rows above free (as Castlevania III's
; zombies, cv3wide ZOMBIE_PUSH); a flyer (no ground under it: it never reads the terrain) goes the
; whole room. Its group moved as much.
gen_push:
    JSR      area_bounds
    LDA      WV_LO
    BIT      WV_PUSH
    BPL      :+
    LDA      WV_HI
:   LSR      A
    LSR      A
    LSR      A
    BNE      :+
    JMP      @done                  ; no room
:   STA      WV_STEPS
    LDX      $03
    JSR      head_column            ; its middle's column in WV_CL / WV_CH
    LDA      OBJ_Y,X                ; the row of its middle, then 5 rows down for the ground
    CLC
    ADC      #$08
    JSR      row_of
    STA      WV_ROW
    LDA      #$05
    STA      WV_K2
@ground:
    JSR      cell_at
    BNE      @walker
    JSR      row_next
    DEC      WV_K2
    BNE      @ground
    LDA      WV_STEPS               ; a flyer: the whole room
    STA      WV_K2
    JMP      @move
@walker:
    LDA      WV_ROW
    STA      WV_G
    LDA      #$00
    STA      WV_K2
@step:
    BIT      WV_PUSH                ; the next column out
    BMI      :+
    LDA      WV_CL
    SEC
    SBC      #$01
    STA      WV_CL
    LDA      WV_CH
    SBC      #$00
    STA      WV_CH
    JMP      :++
:   INC      WV_CL
    BNE      :+
    INC      WV_CH
:   LDA      WV_G
    STA      WV_ROW
    JSR      cell_at
    BEQ      @move                  ; no ground: it stops
    JSR      row_prev
    JSR      cell_at
    BNE      @move                  ; a wall
    JSR      row_prev
    JSR      cell_at
    BNE      @move
    INC      WV_K2
    LDA      WV_K2
    CMP      WV_STEPS
    BNE      @step
@move:
    LDA      WV_K2                  ; 8 pixels a step
    BEQ      @done
    ASL      A
    ASL      A
    ASL      A
    STA      WV_DELTA
    LDX      $03
@obj:
    JSR      push_x
    LDA      OBJ_LINK,X
    TAX
    BNE      @obj
@done:
    RTS

; Slot X's x on 9 bits moved WV_DELTA out (WV_PUSH: left or right).
push_x:
    JSR      screen_x               ; WV_X: 0, 1 or $FF
    LDA      OBJ_X,X
    BIT      WV_PUSH
    BMI      @right
    SEC
    SBC      WV_DELTA
    STA      OBJ_X,X
    LDA      WV_X
    SBC      #$00
    JMP      @page
@right:
    CLC
    ADC      WV_DELTA
    STA      OBJ_X,X
    LDA      WV_X
    ADC      #$00
@page:
    BEQ      :+                     ; 0: on the screen; otherwise page 1
    LDA      #$01
:   STA      WV_N
    LDA      OBJ_FLAGS,X
    AND      #$FE
    ORA      WV_N
    STA      OBJ_FLAGS,X
    RTS

; The column of slot X's middle (x + 8) in the area, in WV_CL / WV_CH (signed).
head_column:
    JSR      screen_x
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      WV_CH
    LDA      OBJ_X,X
    CLC
    ADC      #$08
    STA      WV_CL
    LDA      WV_X
    ADC      #$00
    STA      WV_N
    LDA      WV_CL
    CLC
    ADC      CAMERA_X
    STA      WV_CL
    LDA      WV_CH
    ADC      WV_N
    STA      WV_CH
    LDY      #$03
:   LDA      WV_CH
    CMP      #$80
    ROR      WV_CH
    ROR      WV_CL
    DEY
    BNE      :-
    RTS

; The terrain row (0-29) of screen y A: the camera's y in its screen of 240 lines plus A.
row_of:
    CLC
    ADC      CAMERA_Y
    BCS      :+
    CMP      #$F0
    BCC      :++
:   SBC      #$F0
:   LSR      A
    LSR      A
    LSR      A
    RTS

row_next:
    INC      WV_ROW
    LDA      WV_ROW
    CMP      #30
    BCC      :+
    LDA      #$00
    STA      WV_ROW
:   RTS

row_prev:
    DEC      WV_ROW
    BPL      :+
    LDA      #29
    STA      WV_ROW
:   RTS

; The terrain of row WV_ROW at column WV_CL / WV_CH: the rings' bits there (the screen's 33
; columns) or the port's (past them), Z set when free. Off the area's 16 screens, or unknown: free.
cell_at:
    LDA      WV_CH
    BMI      :+
    CMP      #$02
    BCC      :++
:   LDA      #$00
    RTS
:
    LDA      WV_ROW                 ; the row's bit (the game's $C555: 1 << (row & 7)) and byte
    AND      #$07
    TAY
    LDA      #$01
    CPY      #$00
    BEQ      :++
:   ASL      A
    DEY
    BNE      :-
:   STA      WV_MASK
    LDA      WV_ROW
    LSR      A
    LSR      A
    LSR      A
    AND      #$03
    STA      WV_BYTE
    JSR      camera_column
    LDA      WV_CL
    SEC
    SBC      WV_CCL
    STA      WV_T
    LDA      WV_CH
    SBC      WV_CCH
    BNE      @port
    LDA      WV_T
    CMP      #33
    BCS      @port
    LDA      WV_CL                  ; the ring: slot column mod 33
    STA      WV_T
    LDY      WV_CH
@mod:
    CPY      #$00
    BNE      @sub
    LDA      WV_T
    CMP      #33
    BCC      @have
@sub:
    LDA      WV_T
    SEC
    SBC      #33
    STA      WV_T
    BCS      @mod
    DEY
    JMP      @mod
@have:
    ASL      A
    ASL      A
    ORA      WV_BYTE
    TAY
    LDA      RING_A,Y
    ORA      RING_B,Y
    AND      WV_MASK
    RTS
@port:
    LDA      WV_CL
    STA      TER_LO
    LDA      WV_CH
    STA      TER_HI
    LDA      TER_OK
    BEQ      @free
    LDY      WV_BYTE
    LDA      TER_DATA,Y
    ORA      TER_DATA + 4,Y
    AND      WV_MASK
    RTS
@free:
    LDA      #$00
    RTS

; The camera's column of 8 pixels in WV_CCL / WV_CCH.
camera_column:
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      WV_CCH
    LDA      CAMERA_X
    LSR      WV_CCH
    ROR      A
    LSR      WV_CCH
    ROR      A
    LSR      WV_CCH
    ROR      A
    STA      WV_CCL
    RTS

WV_PUSH         = EXT + $7E8    ; the generator's push: 0 none, $01 left, $81 right
WV_STEPS        = EXT + $7E9    ; the room in steps of 8 pixels
WV_K2           = EXT + $7EA    ; the steps taken
WV_G            = EXT + $7EB    ; the ground's row
WV_ROW          = EXT + $7EC    ; the row tested
WV_DELTA        = EXT + $7ED    ; the push in pixels
WV_MASK         = EXT + $7EE    ; the row's bit and byte in a ring slot
WV_BYTE         = EXT + $7EF

; The area's ends across. The camera stops at a screen of the area's map marked in the table of
; its row (bank 5 $A5EF by the area, 4 bytes a row of screens down: the y stops, then the x
; stops, a bit per screen from $C555; read by the player's move, bank 5 $A46B-$A4BE): the
; camera stays within [L x 256, (E - 1) x 256], L the last marked screen at or left of its own,
; E the first marked right of it (checked: area $0E, its row 0 marking screens 0 and 7 on, the
; camera stops at $0600). The area shown is thus [L x 256, E x 256). Bank 5 is read as the game
; reads another bank in a task ($C805): selected by $C0EC, then the task's own bank selected again
; from $12 ($C7FC). Out: WV_LO the room left of the screen to L x 256, WV_HI the room right of it
; to E x 256, each at most OM; X = 1.
BANK_SELECT     = $C0EC         ; selects bank X at $8000
.ifndef TASK_BANKS
TASK_BANKS      = $C193         ; the tasks' banks, by the task running ($12; Europe $C199)
.endif
TASK_NOW        = $12
.ifndef STOPS
STOPS           = $A5EF         ; bank 5: the areas' tables of stops (Japan $A5E6)
.endif
WV_STLO         = EXT + $2E4    ; the row's x stops, screens 0-7 and 8-15
WV_STHI         = EXT + $2E5
WV_LSCR         = EXT + $2E6    ; L and E
WV_ESCR         = EXT + $2E7

area_bounds:
    LDA      $0E                    ; two bytes of the zero page lent for the reads
    PHA
    LDA      $0F
    PHA
    LDX      #$05
    JSR      BANK_SELECT
    LDA      AREA
    AND      #$FE
    TAY
    LDA      STOPS,Y
    STA      $0E
    LDA      STOPS + 1,Y
    STA      $0F
    LDA      CAMERA_Y_SCREEN        ; the camera's row
    AND      #$0F
    ASL      A
    ASL      A
    TAY
    INY
    INY
    LDA      ($0E),Y
    STA      WV_STLO
    INY
    LDA      ($0E),Y
    STA      WV_STHI
    LDY      TASK_NOW               ; the task's bank again
    LDX      TASK_BANKS,Y
    JSR      BANK_SELECT
    PLA
    STA      $0F
    PLA
    STA      $0E
    LDA      #$00                   ; L: the last marked screen up to the camera's; E: the first
    STA      WV_LSCR                ; marked past it (16: none)
    LDA      #$10
    STA      WV_ESCR
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      WV_N
    LDX      #$00
@screen:
    LSR      WV_STHI
    ROR      WV_STLO
    BCC      @next
    CPX      WV_N
    BEQ      :+
    BCS      @past
:   STX      WV_LSCR
    BCC      @next
    BCS      @next
@past:
    LDA      WV_ESCR
    CMP      #$10
    BNE      @next
    STX      WV_ESCR
@next:
    INX
    CPX      #$10
    BNE      @screen
    .ifdef TEST_E                   ; a test build: E forced
    LDA      #TEST_E
    STA      WV_ESCR
    .endif
    ; Left: the camera less L x 256; right: E x 256 less the camera, less 256.
    LDA      WV_N
    SEC
    SBC      WV_LSCR
    BNE      :+                     ; a screen or more: OM
    LDA      CAMERA_X
    CMP      WV_OM
    BCC      :++
:   LDA      WV_OM
:   STA      WV_LO
    LDA      WV_ESCR
    CLC
    SBC      WV_N                   ; E - screen - 1, less the borrow of 0 - x
    STA      WV_HI
    LDA      #$00
    SEC
    SBC      CAMERA_X
    STA      WV_X
    LDA      WV_HI
    SBC      #$00
    BMI      @none
    BNE      @om
    LDA      WV_X
    CMP      WV_OM
    BCC      :+
@om:
    LDA      WV_OM
:   STA      WV_HI
    LDX      #$01
    RTS
@none:
    LDA      #$00
    STA      WV_HI
    LDX      #$01
    RTS

; The generator's spawn (bank 6 $AB97, in place of JSR $CD46): the game's, the slots it took
; awake.
wide_gen_spawn:
    JSR      alive_snapshot
    JSR      SPAWN_MAKE
    PHP
    BCC      :++
    LDY      $03                    ; the group (its head, along its links) marked the
:   LDA      OBJ_KIND,Y             ; generator's: counted in $31 wherever it goes
    CLC
    ADC      #$01
    STA      WV_GEN,Y
    LDA      OBJ_LINK,Y
    TAY
    BNE      :-
    LDA      WV_PUSH                ; pushed out from the game's edge
    BEQ      :+
    JSR      gen_push
:   LDA      #$00
    JSR      new_slots
    PLP
    RTS

WV_GEN          = EXT + $760    ; per slot: the kind + 1 of a generator's object
WV_HIDDEN       = EXT + $770    ; per slot: non-zero when its routine hid it this frame
SPAWN_KIND      = $D088         ; the fixed bank: a spawn id's first kind, its group's size
SPAWN_GROUP     = $D067

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve). The area's limit of enemies ($31, the objects with bit 4 of their
; flags, counted each frame at bank 6 $9110) and the 14 enemy slots are the game's: with the
; reserve, the objects past the original's band are not counted (the game's own spawns, its list
; at its column and its generator, find the room the original gives them), and a spawn the hack
; makes ahead or at the wide edge leaves RES_KEEP slots free: when it cannot, the read-ahead's
; entry is made by the game at its own column and the generator's at the screen's edge.

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
.ifndef RES_KEEP
RES_KEEP        = 3             ; (a test build sets 14: every spawn of the hack waits)
.endif

; The count of the area's enemies (bank 6 $9114, in place of AND #$10 / BEQ $911A / INC $31; Y the
; flags, X the slot).
wide_count:
    TYA
    AND      #$10
    BEQ      @done
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @counted
    LDA      WV_OM
    BEQ      @counted
    LDA      OBJ_KIND,X             ; a generator's object: counted as the game counts it (its
    SEC                             ; spawns at the wide edge are past the band, never left
    ADC      #$00                   ; out of the limit)
    CMP      WV_GEN,X
    BEQ      @counted
    TYA
    LSR      A
    BCC      @counted               ; x page 0: on the screen
    LDA      OBJ_X,X
    CMP      #$20
    BCC      @counted
    CMP      #$E0
    BCC      @done                  ; past the band: not counted
@counted:
    INC      $31
@done:
    RTS

; Carry set when the hack's spawn (spawn id A, its group of $D067 slots by $D088) must leave the
; slots to the game (the reserve on): free slots (bit 4 of the flags clear, as $CD1F counts them)
; fewer than the group plus RES_KEEP.
reserve_full:
    TAY
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @room
    LDX      SPAWN_KIND,Y
    LDA      SPAWN_GROUP,X
    CLC
    ADC      #RES_KEEP
    STA      WV_N
    LDY      #$00
    LDX      #$0F
:   LDA      OBJ_FLAGS,X
    AND      #$10
    BNE      :+
    INY
:   DEX
    CPX      #$01
    BNE      :--
    CPY      WV_N
    BCC      @full
@room:
    CLC
    RTS
@full:
    SEC
    RTS

; The Diskarmor's reach (bank 5 $AC6A, in place of STA $0513 / SBC #$F0 / CMP #$10, its BCC to
; $AC92 kept after the call: the weapon drawn back). Its x is the player's plus its chain's, 8
; bits: the game draws it back once it reaches 240 or passes 0 (x - 240 below 16). With
; rygar_attacks_4_3, or no objects' margin, or a view from above: the game's, its x page 0. Off:
; its x on 9 bits (its page in bit 0 of its flags, followed from its last x: the chain moves at
; most 8 pixels a frame), drawn back past the margin: from -OM or 240 + OM on.
wide_disk:
    PHP                             ; the carry of the chain's sum, for the game's SBC
    PHA
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @game
    LDA      WV_OM
    BEQ      @game
    LDA      TASK_PLAY
    CMP      #$01
    BEQ      @wide
@game:
    PLA
    PLP
    STA      OBJ_X + 1
    SBC      #$F0
    CMP      #$10
    RTS
@wide:
    PLA
    STA      WV_LO                  ; the new x's low byte
    PLA                             ; the game's flags
    LDX      #$01                   ; the last x's high byte
    JSR      screen_x
    LDA      WV_LO                  ; the step, signed
    SEC
    SBC      OBJ_X + 1
    STA      WV_N
    LDA      #$00
    BIT      WV_N
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      OBJ_X + 1              ; the last x plus the step: the new high byte
    CLC
    ADC      WV_N
    LDA      WV_X
    ADC      WV_HI
    STA      WV_X
    LDA      WV_LO
    STA      OBJ_X + 1
    LDA      OBJ_FLAGS + 1          ; its page
    AND      #$FE
    LDY      WV_X
    BEQ      :+
    ORA      #$01
:   STA      OBJ_FLAGS + 1
    LDA      WV_X
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @back
    LDA      OBJ_X + 1              ; left: kept from -OM on
    CLC
    ADC      WV_OM
    BCS      @keep
    BCC      @back
@right:
    LDA      OBJ_X + 1              ; right: kept below 240 + OM (256 + OM - 16)
    CLC
    ADC      #$10
    BCS      @back
    CMP      WV_OM
    BCC      @keep
@back:
    LDA      OBJ_FLAGS + 1          ; drawn back: its page cleared
    AND      #$FE
    STA      OBJ_FLAGS + 1
    CLC
    RTS
@keep:
    SEC
    RTS
@screen:
    LDA      OBJ_X + 1              ; on the screen: kept below 240 + OM
    CMP      #$F0
    BCC      @keep
    SBC      #$F0
    CMP      WV_OM
    BCC      @keep
    BCS      @back
; Carry set when the object of slot Y + 2 is past the original's band across.
past_band:
    LDA      WV_OM                  ; no objects' margin: the game's touches
    BEQ      :+
    LDA      OBJ_FLAGS + 2,Y
    LSR      A
    BCC      :+
    LDA      OBJ_X + 2,Y
    CMP      #$20
    BCC      :+
    CMP      #$E0
    BCS      :+
    SEC
    RTS
:   CLC
    RTS

; No slowdown (the component no_slowdown): the NMI's sprite DMA ($C10A, in place of LDA #$02 /
; STA $4014): nearly a frame more of CPU time (overclock 255), then the game's DMA. Its other
; hook lets every task run each frame.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$02
    STA      $4014
    RTS

; Smooth scrolling (the component smooth_scroll): after the frame's tasks ($C135, in place of
; INC $32 / LDX #$0F): the camera the next frame is scrolled to (the tasks' camera, bank 6
; $9167-$91AC), in play only (the play's task on: the title, the status screen and the
; transitions report nothing; $0302 is 1 in a side view, 2 in a view from above). Across ($15 & $0F) screens and $17 pixels, the fraction the high
; nibble of $15; down ($14 & $0F) screens of 240 lines and $16, the fraction the high nibble of
; $14.
wide_smooth:
    INC      FRAME_COUNT
    LDA      $0301                  ; no state of the game's flow running (a door, a menu)
    BNE      @done
    LDA      TASK_PLAY              ; 1 a side view, 2 a view from above
    BEQ      @done
    CMP      #$03
    BCS      @done
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_SCREEN
    AND      #$0F
    STA      REPORT + 2
    LDA      CAMERA_X_SCREEN
    AND      #$F0
    STA      REPORT + 3
    LDA      CAMERA_Y_SCREEN        ; y = screens x 240 + pixels = screens x 256 - screens x 16
    AND      #$0F                   ; + pixels
    STA      REPORT + 5
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO
    LDA      REPORT + 5
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_HI
    LDA      #$00
    SEC
    SBC      WV_LO
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      WV_HI
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      CAMERA_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      CAMERA_Y_SCREEN
    AND      #$F0
    STA      REPORT + 6
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
@done:
    LDX      #$0F
    RTS

; Level select (the component level_select): the pad task's test of Select in play (bank 6
; $802D, in place of LDA $28 / AND $2A / AND #$20, its BEQ kept: Select pressed toggles the
; pause). Up held and Select pressed, not paused: the next of the 16 areas' first entrances;
; Down held: the previous one. The way a door goes there (bank 5 $9B38): the entrance in $1D,
; the state 6 that loads it ($0301), the tasks' budget of the frame spent ($13 = $E0). Select
; is then eaten (A = 0: no pause). Otherwise the game's three instructions.
AREA            = $1C
ENTRANCE        = $1D
STATE           = $0301
TASK_BUDGET     = $13
PAD_HELD        = $28
PAD_NEW         = $2A
PAD_SELECT      = $20
PAD_UP          = $08
PAD_DOWN        = $04
PAUSED          = $20           ; bit 5 of $20

.macro next_if limit, entrance
    CMP      #limit
    BCS      :+
    LDA      #entrance
    JMP      @warp
:
.endmacro

wide_level:
    LDA      PAD_HELD
    AND      PAD_NEW
    AND      #PAD_SELECT
    BEQ      @done                  ; no Select: Z set, as the game's
    LDA      $20
    AND      #PAUSED
    BNE      @select                ; paused: Select unpauses
    LDA      STATE                  ; a state of the game's flow running (a pit's death 8, a
    BNE      @select                ; door 6): the game's
    LDA      OBJ_FLAGS              ; Rygar hit to death (bank 5 $AEB6: bit 4 of his flags, the
    AND      #$10                   ; life $CB below 0, until $A343 ends it): the game's
    BNE      @select
    LDA      $CB
    BMI      @select
    LDA      PAD_HELD
    AND      #PAD_UP
    BEQ      :+
    JMP      @next
:   LDA      PAD_HELD
    AND      #PAD_DOWN
    BEQ      @select
    JMP      @previous
@select:
    LDA      #PAD_SELECT            ; the game's result: Z clear
@done:
    RTS
@next:
    LDA      AREA
    next_if  $03, $0C
    next_if  $05, $13
    next_if  $07, $17
    next_if  $09, $19
    next_if  $0B, $20
    next_if  $0D, $22
    next_if  $0E, $26
    next_if  $10, $28
    next_if  $12, $31
    next_if  $14, $33
    next_if  $16, $39
    next_if  $18, $3B
    next_if  $1A, $43
    next_if  $1B, $40
    next_if  $1D, $49
    LDA      #$00
    JMP      @warp
@previous:
    LDA      AREA
    next_if  $01, $49
    next_if  $04, $00
    next_if  $06, $0C
    next_if  $08, $13
    next_if  $0A, $17
    next_if  $0C, $19
    next_if  $0E, $20
    next_if  $0F, $22
    next_if  $11, $26
    next_if  $13, $28
    next_if  $15, $31
    next_if  $17, $33
    next_if  $19, $39
    next_if  $1B, $3B
    next_if  $1C, $43
    next_if  $1E, $40
    LDA      #$49
@warp:
    STA      ENTRANCE
    LDA      #$06
    STA      STATE
    LDA      #$E0
    STA      TASK_BUDGET
    LDA      #$00                   ; Select eaten: Z set
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Rygar (USA) widescreen hack pack.

Usage: python -I tools/build.py <Rygar (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks,
the last one fixed at $C000, no CHR-ROM). A hook's place is written here as a 16 KiB bank and a
CPU address, or a CPU address of the fixed bank ($C000-$FFFF, bank 7). Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome (8 KiB, no zone data), which Zaxnes shows to instruction
fetches from power-on, the extension unlocked, its registers and RAM at $5000-$57FF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/rygar.rs: the
game's own strip routine run in a sandbox), so no hook touches the strip routine ($C1D4).
"""

NAME = 'Rygar (USA) widescreen'
SOURCE_CRC = 0xB3783F2A         # Rygar (USA), data without the header
# The builds: (name, region, places moved from the USA's (None: the hook has no place there),
# the code's constants of that build). Found by role: each hooked or checked place and each
# address the code calls or reads, its USA bytes looked for in the same bank.
BUILDS = {
    0xB3783F2A: (NAME, 'ntsc', {}, ()),
    # Rygar (Europe), PAL: the fixed bank moved by six bytes from $C15B (the tasks' banks $C199,
    # their words $C1AE: task 4 at $C1B6, task 9 at $C1C0, the strip routine $C1DA); the tasks' loop
    # has no budget (every task runs each frame; the pause stops it through $22): no_slowdown
    # keeps the enemies' budget only; the count of the area's enemies at bank 6 $90FA.
    0x8F197B0A: ('Rygar (Europe) widescreen', 'pal',
                 {0xC1B0: 0xC1B6, 0xC1BA: 0xC1C0, (6, 0x9114): (6, 0x90FA), 0xC163: None},
                 ('TASK_BANKS=$C199',)),
    # Argos no Senshi (Japan): the generator's edge and spawn one byte earlier (bank 6 $AB7D,
    # $AB96), the count of the area's enemies at bank 6 $909A, the stops' tables at bank 5 $A5E6.
    0xE1B260DA: ('Argos no Senshi (Japan) widescreen', 'ntsc',
                 {(6, 0xAB7E): (6, 0xAB7D), (6, 0xAB97): (6, 0xAB96), (6, 0x9114): (6, 0x909A),
                  (5, 0xBE64): (5, 0xBB5D)},
                 ('STOPS=$A5E6',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 7                       # the last 16 KiB bank, at $C000

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset vector: the margin asked for once, then the game's reset.
    (0xFFFC, '00 c0', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# Everything else, a component of its own: applied only with margin_enemies on (with it off no
# code of the pack runs in a frame, so the game's timing, which its NMI-bound lag frames follow, is
# the original's). The other margin options' bits are read by its code.
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # The NMI's call of the tasks (JSR $C15B): the frame's settings first.
    (0xC132, '20 5b c1', lambda s: jsr(s['wide_frame'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the band across (bank 5), the sprite build's start, its test of an
    # object and a sprite's x (bank 3), the touches of the player and his weapon (bank 5).
    ((5, 0xB107), 'ad 01 00 f9 7d b1 d9 9e b1', lambda s: jsr(s['wide_keep'])),
    # An object's routine hiding it (bank 5): the burrowing crawler under the ground, noted so
    # that it is not drawn in a margin.
    ((5, 0xBE64), 'bd 92 04 85 00 29 bf 9d 92 04', lambda s: jsr(s['wide_hidden'])),
    ((3, 0x8000), 'a9 1c 85 08', lambda s: jsr(s['wide_spr_start'])),
    ((3, 0x80B4), 'bd 92 04 0a', lambda s: jsr(s['wide_obj_vis'])),
    ((3, 0x80F8), 'b1 00 18 65 03 9d 03 02 b1 00 c8 2a 65 06 4a', lambda s: jsr(s['wide_spr_x'])),
    ((5, 0xAD98), 'be a4 04', lambda s: jsr(s['wide_touch'])),
    ((5, 0xAD0A), 'be a4 04', lambda s: jsr(s['wide_weapon'])),
    # The Diskarmor's reach (rygar_attacks_4_3 off: past the screen's edges into the margins;
    # bank 5 $AC6A, the BCC to $AC92 after the call).
    ((5, 0xAC6A), '8d 13 05 e9 f0 c9 10 90 1f', lambda s: jsr(s['wide_disk']) + bytes([0x90, 0x23])),
    # The area's list read ahead: task 4's address in the tasks' table ($C1B0, the word $9600),
    # an entry's spawn (bank 6 $9779, JSR $CD46), the place across of a column left of the
    # screen (bank 6 $97CE).
    (0xC1B0, '00 96', lambda s: bytes([s['wide_spawn_task'] & 0xFF, s['wide_spawn_task'] >> 8])),
    ((6, 0x9779), '20 46 cd', lambda s: jsr(s['wide_spawn'])),
    ((6, 0x97CE), '49 0f 09 10', lambda s: jsr(s['wide_neg'])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the enemies'
    # loop's call of an object's routine (bank 5 $AF7A).
    ((5, 0xAF7A), '20 43 b2', lambda s: jsr(s['wide_ai'])),
    # Slotless sleepers (margin_freeze_slotless, its bit read by the code): the sprite build's
    # objects (bank 3 $803D, JSR $80AA): the records drawn in lent slots.
    ((3, 0x803D), '20 aa 80', lambda s: jsr(s['wide_spr_objs'])),
    # ... and the enemies' task's word in the tasks' table ($C1BA, $AF66): the records woken or
    # dropped first.
    (0xC1BA, '66 af', lambda s: bytes([s['wide_enemy_task'] & 0xFF, s['wide_enemy_task'] >> 8])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the timed generator's edge
    # (bank 6 $AB7E) and its spawn (bank 6 $AB97).
    ((6, 0xAB7E), 'a9 00 b0 02 a9 80 95 00', lambda s: jsr(s['wide_edge'])),
    ((6, 0xAB97), '20 46 cd', lambda s: jsr(s['wide_gen_spawn'])),
    # The decorations in the margins (with the host's margin): task 5's line drawing (bank 6), its
    # cells' range ($9DD0, the BCS to $9E00 after the call), its sprites' room ($9DF7), a cell's
    # sprites across ($9FA2, a JMP back to $9FA5 or $9FFD), the tiles' start ($9E41, the BEQ to
    # $9E95 after the call), the player's touch ($9F13) and the rest of the line ($9E78); the
    # pass itself after the objects' sprites (wide_spr_objs).
    ((6, 0x9DD0), 'a5 01 38 e5 09 85 05 85 06 f0 04 c9 11 b0 21',
     lambda s: jsr(s['wide_deco_cell']) + bytes([0xB0, 0x2B])),
    ((6, 0x9DF7), 'a6 2c e0 29', lambda s: jsr(s['wide_deco_budget'])),
    ((6, 0x9FA2), 'a5 05 0a', lambda s: jmp(s['wide_deco_x'])),
    ((6, 0x9E41), 'a6 2d e4 0b f0 4e', lambda s: jsr(s['wide_deco_fill']) + bytes([0xF0, 0x4F])),
    ((6, 0x9F13), '18 ad 12 05', lambda s: jsr(s['wide_deco_touch'])),
    ((6, 0x9E78), '18 a6 15', lambda s: jsr(s['wide_deco_stop'])),
    # The reserve (margin_reserve, its bit read by the code): the count of the area's enemies
    # (bank 6 $9114).
    ((6, 0x9114), '29 10 f0 02 e6 31', lambda s: jsr(s['wide_count'])),
])
# The game's code the hack relies on: (place, length): the reset's start, the NMI around the
# hooks, the tasks' loop the frame hook goes on to.
CHECKS = [(0xC000, 0x14), (0xC10A, 0x0A), (0xC12E, 0x0F), (0xC15B, 0x18),
          # the line drawing's sprite code that wide_deco_x goes back to or stands for
          ((6, 0x9FA5), 0x5B)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's sprite DMA (LDA #$02 / STA $4014): the overclock first; and the
    # tasks' budget of the frame ($C163 CMP #$68: the tasks past it wait for the next frame)
    # made the most a frame can take.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC10A, 'a9 02 8d 14 40', lambda s: jsr(s['wide_clock'])),
        (0xC163, 'c9 68', 'c9 ff'),
        # The enemies' loop's budget (bank 5 $AF7F CMP #$60): every enemy run each frame.
        ((5, 0xAF7F), 'c9 60', 'c9 ff'),
    ]),
    # Smooth scrolling: after the frame's tasks (INC $32 / LDX #$0F at $C135), the camera the
    # next frame shows.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC135, 'e6 32 a2 0f', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the only loss of life ($CB, bank 5 $AEAD: LDA $CB / SBC $AEDE,X /
    # STA $CB, the damage of an enemy's touch or shot) takes 0. The pits still kill.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        ((5, 0xAEAF), 'fd de ae', 'e9 00 ea'),
    ]),
    # Level select: the pad task's Select test in play (bank 6 $802D): Up or Down held and
    # Select pressed go to the next or previous area's first entrance, a door's way (src/wide.s
    # wide_level).
    ('level_select', 'Level select (hold Up or Down, press Select: next or previous area)',
     'Choix du niveau (Haut ou Bas maintenu, Select : zone suivante ou précédente)', [
        ((6, 0x802D), 'a5 28 25 2a 29 20', lambda s: jsr(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (UNROM: places in 16 KiB banks).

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


def bank16k(place):
    """A place as (16 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED, place)
    return place


def offset_of(place):
    bank, address = bank16k(place)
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
    name, region, moved, constants = BUILD
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + list(constants)
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        if place is None:
            return
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*bank16k(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*bank16k(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_BANKS * 0x4000]
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}: {crc:08X}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
