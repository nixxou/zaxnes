# Teenage Mutant Ninja Turtles (USA): the widescreen hack

## 1. Identity

| | |
|---|---|
| Source ROM | *Teenage Mutant Ninja Turtles (USA)*, MMC1, 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `EE921D8E` |
| Pack | `tmnt-widescreen.zxpk` (format 2, NTSC, MMC1); `tmnt-widescreen-europe.zxpk` (PAL) and `tmnt-widescreen-japan.zxpk` for the other builds (section 6) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in banks 3, 4, 5 and 6; nothing in the game's free space |
| Margins | the margin decoder `wide_decode/tmnt.rs`: the game's own column routines run in a sandbox |
| Disassembly | `tmntwide/disasm/zaxnes-local` (local, rebuilt byte for byte; its `HANDOFF.md` is wrong in places, see below) |

## 2. The game

Facts checked with the probe (addresses of the USA build).

- **The frame.** The whole game runs in its NMI (`$C3A3`); the main loop is an RNG loop
  (`$C395`-`$C3A2`, `$45`), the catalogue's `idle_loop`. The NMI's normal path (`$1F` 0): OAM DMA,
  the PPU queue (`$C26C`), the scroll (`$C460`), the sound (`$CED5`: bank 0 `$8644` is the sound
  engine, not the enemies' AI as the handoff says), the second queue (`$C532`), `$F481`, the sprite
  build (`$C001`), the mode's handler (`$C551`: `INC $1E`, `$1B` 4 the game, `$34` its state, 6 in
  play), the pads (`$C4C6`) and the scroll copy (`$C413`, the NMI's last call). An NMI that comes
  while the last one's logic still runs (`$1F` 1) only scrolls and plays the sound: that is the
  game's slowdown. The play state works on odd and even frames in turn (`$1E` bit 0).
- **The pads.** `$31` newly pressed this frame, `$30` this frame or the last, `$32` held. A `$80`,
  B `$40`, Select `$20`, Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01` (the handoff's
  bit order is wrong).
- **The views.** `$5C` 0 is the overworld (scrolls both ways, enemies from screen lists), 1 a side
  view (sewers, buildings, the Technodrome: scrolls across, some up and down). `$48` the area
  (0-5), `$5D` its part. Start opens the information screen (`$35`, bank 3 `$A91C`).
- **The camera.** `$50:$4F` across (fraction `$6C`), `$52:$51` down, both world pixels. `$DEE0`
  copies them into the scroll `$FD`/`$FC` (y modulo 240, `$03DF` the nametable down); `$C413` keeps
  that scroll a frame in hand (`$03DB`/`$03DC`) before `$C460` writes it.
- **The nametables.** Mirrored horizontally (MMC1 control `$1F`): one 256-pixel ring across, two
  screens down. When the camera crosses an 8-pixel column the game draws one column of the level
  into its queue `$0300` (end `$22`): `$D82A` in a side view (6 blocks of 32 pixels below the
  camera's y), `$DB1F` on the overworld (15 blocks of 16, the attribute bytes in the second queue
  `$0360`, end `$23`). The level: `$49` points at the area's map (`+0` its width in screens, the
  grid of screen ids from `+2`, `$54` screens down), `$60` + 48 (side) or 64 (overworld) x id
  the screen's blocks, `$4D`/`$4B` (bank 3 or 4) a block's colours and tiles. Each 16-pixel column
  also writes the collision ring `$0700` (`$DE46`: 16 columns of 16 pixels, two a byte, 30 rows of
  16 pixels on the two screens down), which `$C7C7` reads.
- **The right edge.** The column the game draws at the screen's right edge is hidden under 15
  sprites of tile `$0F` at x 248 (OAM 0-14, `$C190`).
- **Objects.** 16 slots of 16-byte arrays from `$0400` (`$0440` type, `$0450` flags, `$0460` y,
  `$0480` x, both 8-bit *screen* coordinates). Slot 0 the turtle, 1-4 his attacks and thrown weapons
  (the attack test `$95A3` runs them against the enemies), 5-15 the enemies and items (the game's
  slot searches `$EEC1`/`$EEC7`/`$EECD`/`$EED3`, body `$EED7`, all from 5 up). Bank 5's loop
  (`$8001`, slots 2-15) takes the camera's motion off each x (`$F161`), runs its handler (`$8032`),
  its animation (`$8049`), its speed (`$EF03`) and removes it past [4, 252) across ([4, 192) or
  [4, 252) down, `$8077`, table `$80F9`). The types `$75`-`$78`, `$4D` and `$4F` are never removed
  there. The terrain of an object is `$F072` (its x and y plus an offset, through `$C7C7`).
- **The lists.** Side view: bank 6 `$810E`, each frame, the list of the screen under the
  read-ahead column (the camera plus `$F8` going right, plus 7 going left, `$864A`/`$F089`), 3 bytes
  an entry (x, y, kind); an entry is made when the column passed it this frame (`$AC - x < $40`).
  Kinds below `$10` are items (slots 14-15); the others are enemies of the area's current group
  (`$0604`, a CHR bank), the group changing with the time and the turtle's progress
  (`$816A`-`$8222`). Overworld: `$8417`, the same lists, looked up at the column's top and bottom
  across, at the row's left and right down. A spawn's x is the column less the camera
  (`$8237`), its facing from its side of the screen (`$829A`).
- **Spawners.** Standing still makes nothing (1500-2500 frames in the sewer and on the overworlds
  of areas 2-5, no slot made). The Technodrome's type `$4D` is placed by its list and releases
  three `$4E` every 256 frames at its own place.
- **Collisions.** Boxes (`$9AD3`, after `$9B11`) between the turtle or his attacks and slots 5-15,
  in 8-bit screen x. Damage to the turtle: bank 6 `$98D5` (the enemy kind's damage from `$8B01`),
  bank 4 `$9A56` (16, hurting tiles and the river's weeds), bank 4 `$A5D4` (16, the overworld's
  hazards); the falls and time limits end a turtle at once (bank 6 `$A008`, bank 4 `$A428`).
  The health of the four turtles is `$77`-`$7A` (`$67` the one played, `$80` full).
- **The areas.** The game's continue (`$CD70`-`$CD94`) starts an area: `$48` and `$5D` the area
  (the Technodrome, 5, a side view `$5C` 1 with `$5D` 0), the state `$34` 2.

## 3. The hack

### The margins (A1)

The decoder runs the game's own column routine (`$D82A` or `$DB1F`, chosen by `$5C`) in a
sandbox (a copy of the console RAM and the PRG-ROM, MMC1 serial writes followed), for each
32-pixel group of margin columns, its four 8-pixel columns one after the other with `$08`/`$09`
the column's x, and reads the two queues it fills: the tiles and attribute bytes the game would
put in the nametables, with the RAM state the game reads. Groups are kept until the area or the
camera's 8-pixel row changes. A row keeps its margins only when the decoded columns at the
screen's two edges are the nametables', tile and palette both (title, map, information screen,
status bar and transitions keep empty ones): 10 of the 12 edge columns and all but one of those
whose tile is not the row's most common one (its blank: the sky, a wall's fill, a cleared
nametable's tile), or all 12 for a row of that tile alone. Nothing past the area's first or last screen. The column 0 the game
hides is redrawn; the 15 masking sprites at x 248 are dropped and their column redrawn. Screen
columns 1 to 3 (the rest of the 32-pixel attribute cell at the left edge) take the map's colours
where the map has the tile the nametable shows: scrolling left, the game draws the column coming
in with the attribute bytes of its cell, the blocks beside it shown in those colours for a few
frames (the overworld sends its attribute bytes only with a column at a 16-pixel boundary,
`$DB4A`). The original shows it at its left edge; in the wide picture it stood between the
margin and the centre (`redrawn_left_columns`, 4). The rows kept out keep their own columns.

### The structure: a reset hook and components

Only the reset vector (`$FFFC`, `wide_boot`) belongs to the widescreen's core: the margin asked
for once (the decoder fills any margin the host offers), the hack's code made timeless (below),
then the game's reset. Its path takes 14 cycles more than the game's, two turns of the reset's
`$2002` waits (7 cycles each): the waits end on the game's own cycle. Every hook that runs in a
frame belongs to an option's component and is applied only with it on: the enemies' hooks to
`margin_enemies`, each aid's to its own. With every option off no code of the pack runs after the
reset: the pack at margin 0 (and 128) from power-on is the original, byte for byte (5).

### The hack's time (timeless zone)

The game runs all of its logic in its NMI, and its side views wait in it for the sprite-0 hit
under the status bar (bank 0 `$8001`, called at `$D042` after the even frames' object updates):
work that ends after that line misses the split, the wait then runs across the vertical blank
and the next NMI comes nested, a lag frame. The hack's work in those updates once cost the
Technodrome 43 lag frames in 500 at margin 128 (the original 4), with every hook in its own
right cheap; the overclock (armed at line 240) could not help, the CPU waiting on the split.

So the hack's code takes none of the game's time: with `$5007` bit 6 every instruction fetched
from the execution zone runs with the machine held, as the overclock holds it
(`docs/WIDESCREEN-EXTENSION.md`, Timeless zone). Each hook gives back the game's cycles it stands
in for: `CHARGE n` (`$501E`, the machine runs n cycles at once: the replaced instructions less
the patch's own JSR, by their path, e.g. `$C151`'s six paths 19-26 cycles), `DEBT n` (`$5020`,
the machine held n cycles more once the zone is left: a JSR of 6 in place of a `CMP abs` of 4),
`SKIP n` (the JSR's return moved past the patch's NOP, on the game's own cycle). The game's
routines the hack runs for objects the original does not have (an object of a margin, asleep or
not, its whole turn from `$801D` to `$8029`; its sprites, `$C056`; the pictures; the wide passes;
the collisions across a page's seam) run held too (`HOLD_ON`, `$501F`). The game keeps its own
frame timing: its lag frames and its spawns' beat are the original's (5).

### The frame (C1)

`wide_nmi` at the NMI's last call (`$C3FF`, `JSR $C413`): the margin asked for (up to 248), the
objects' margin OM (the host's margin, at most 128), the overclock (255 with `no_slowdown`, else
0: the hack needs none), the records forgotten out of play. With OM going to 0, the objects of
the margins are removed and all woken.

### The objects (A2)

- **Their ninth bit.** The hack follows each slot's x (`wide_track`): a step of less than 48
  pixels carries into its high byte `XHI` (`$3210`); a new object or a jump takes the high byte
  of the nearest object within 48 pixels (a shot from its thrower; the turtle and his own objects,
  slots 0-1, on the screen, included), else 0; the turtle's own objects (slots 1-4) always start
  on the screen (`wide_guess`: an enemy of a margin near in 8 bits would otherwise lend its page
  to a shuriken just thrown). The page taken is the one that puts the new object within 48
  pixels of that object's 16-bit x; the new object's own x is only known in 8 bits, so the choice
  among the objects near it is by distance, the same in 8 and 16 bits under that placement. A
  jump of a tracked object (48 or more) is guessed the same way rather than carried from its old
  16-bit place: a slot the game frees without `$EF48` and fills again would otherwise give a
  new object the old one's page. A read of `XHI` after a motion of the game's own since the camera's
  step (bank 6 `$BD58` after the walker's `$BD4F`-`$BD55`, the boxes' overlap, `|dx|`, the
  handlers' compares) brings the slot's high byte up to date first (`wide_fresh`), so that an
  object that has just crossed an edge is read in its new place. The camera's motion (`$801D`) and the spawn's x
  (`$8237`: `$AC`, the column across or a row entry's own x, on its list's screen) are on 16 bits;
  the overworld's area start places each entry at its own x (`$8634`), followed from there; a
  slot cleared (`$EF48`) clears it. An object the wide pass made that goes out past the band
  before the game's column has reached its entry (the camera going back), or whose slot the
  game's own spawn takes without a picture to keep it, gives its entry's record back (`SLOT_REC`,
  `wide_clear`): the entry is made again when a pass comes to it. A killed one keeps it (met
  already); a record the game's pass drops at its column unlinks the slot or the kept picture
  that named it (`rec_unlink`), so that a record taken again for another entry is never given
  back by mistake.
- **The band** (`$80B1`) is [4 - OM, 252 + OM) across; the turtle's objects (slots 2-4) keep the
  game's with `turtle_attacks_4_3`.
- **The lists, the wide pass.** Before the game's own pass the hack runs the same pass with the
  read-ahead column out by OM (`wide_scan`, `wide_edge`) and records each entry it makes (list,
  index); the game's pass skips a recorded entry. On the overworld (`wide_ow`, `$80FD`) the wide
  pass is the game's `$8417` either way: scrolling across, the column out by OM; scrolling down or
  up (`$8509`, `$853E`), the row coming in looked up between its two corners out by OM (8 - OM and
  `$F8` + OM, `wide_edge`, one screen's list each, `$8570`), the row's entries of the margins'
  columns made, those on the screen left to the game's pass (`wide_spx`). Each corner is looked
  up on its own: one out of the area (the left one at an area's start) no longer stops the other.
  An entry the wide pass does not make (a column past the area's ends, an entry of a new group of
  enemies whose first spawn sets the group's kind and CHR bank, `wide_kind`/`wide_group`, a slot
  or record refused) is made by the game's own pass where the game makes it: nothing is lost. The
  boss fights (`$B0`) have no wide pass (D33).
- **Drawn there.** `wide_sx` (`$C151`) gives each sprite its x on 16 bits from its slot's (`$0C`)
  and puts it in a margin with its high byte (`$5007` bit 5, the page declared at `$C001`). The
  game's sprite loop (`$C056`, slots 15 to 1, 64 sprites at most) leaves the objects of the
  margins out; they are drawn after it (`wide_pics`, `WV_DEFER`), with the sprites left, then the
  pictures: a sprite of a margin never takes the place of one on the screen, and the loop draws
  the screen's objects as the original's would (it has no object in a margin). In play the game
  builds its sprite page on even frames only (`$C017`-`$C020`: on an odd frame it rewrites its 15
  masking sprites and leaves the rest), and the NMI sends the same page again: the page is
  declared (`$500C`, its high bytes cleared) only on the frames the game builds it, so that the
  high bytes go on with the sprites they were given for.
- **Their terrain.** The collision ring is the screen's 256 pixels. For an object whose x plus the
  offset is off the screen, `terrain_core` asks the extension's terrain port: the decoder draws
  that column the game's way in its sandbox and hands back the ring's nibbles, 26 rows of 16
  pixels from the camera's top row. Every terrain read of an object goes there: `$F072` (an
  offset from the caller), bank 5 `$BEA5` (an enemy's probe, offsets from `$BEBA`), bank 6
  `$BD58` (a walker after its motion, 8 above: the Technodrome's soldiers, which the screen's
  column at their 8-bit x removed as soon as they left it). The two that change the terrain under
  an object (bank 6 `$BB3E`, bank 4 `$B6F8`, `$06F8` at the ring's place) change nothing for an
  object of a margin, whose column the ring does not hold.
- **Their tests.** The boxes' overlap (`$9AD3`): the game's on one 256-pixel page; false 128
  pixels or more apart; across a page's seam nearer than that, the game's test itself (`$9AD8`)
  with both x and the caller's box for the other (`$08`/`$09`) moved by 128, the seam out of the
  way. `|x - the turtle's x|` (`$F046`) is 16-bit ($FF past 255); the handlers' compares and
  differences with the turtle's x (bank 5 `$89DF`, `$AB18`, `$ABAF`, `$AC2E`, `$AC8E`, `$B277`,
  `$BE20`, `$BE6B`, `$BF7D`, `$8379`, `$83A2`) put an object of the right margin past him, one of
  the left before him. A spawn faces the screen's middle.

### Asleep (A3), tint

An enemy the wide pass makes is asleep with `margin_freeze` (`XVAL` bit 0): bank 5's loop
(`$8020`) runs only its handler's first call (it sets its picture), its position kept, then nothing
until it is on the screen past the game's read-ahead column (x 7 to 248). It is then the game's.
Its sprites are grey with `margin_freeze_tint`.

### Attacks 4:3 (A4)

On: the turtle's thrown weapons (slots 2-4; slot 1, his weapon's hit box, stays with him) keep the
game's band and their own edge test (`$FD7B`, `x + 10 < 17`: out past 246 or before 7), and are
removed at the 4:3 edge. Off: that test is on 16 bits, out past the objects' margin (`wide_shot`),
the band too: they fly on into the margins, where the boxes' overlap hits the enemies there.

### The reserve (A6)

- `margin_reserve`: when every slot of a game's search (`$EED7`) is taken in its own pass (its
  list's entries, its spawners' objects), the slot of an object in a margin (one the original would
  not have) is taken: the object is kept as a picture in hack RAM, its slot's bytes of the
  object's arrays saved (the 27 its slot clear `$EF48` names: `$0400`-`$04F0`, `$0500`-`$0580`, `$0630`,
  `$0640`; the rest of `$0500`-`$06FF` is the palette, the attribute copy and the lists' bytes),
  drawn still and moved with the camera, put back in its slot once
  the slot is free again, or, once it reaches the screen ([0, 256)), in any free slot of the
  search that took it (removed when there is none): it is never drawn still on the screen. Off:
  that object is removed.
- `margin_freeze_slotless`: an asleep enemy of the wide pass gives its slot back once its picture is
  set: a picture (sprite, frame, flags, place) in hack RAM, drawn by the game's own sprite build
  (`$C0C3`) in a slot lent for the draw alone (`$C06D`, the slot's seven bytes put back after),
  moved with the camera, dropped past the band. The game's own pass, where the original makes the
  entry, makes it anew (its record dropped): the enemy is the original's from there.

### The aids

- **Invincible** (component): the three subtractions from the turtle's health made 0 (bank 6
  `$98DB` `SBC $00` to `SBC #$00`, bank 4 `$9A5C` `SBC #$10` to `SBC #$00`, bank 4 `$A5D4`
  `LDA #$10` to `LDA #$00`). The game has no invincibility flag of its own besides its short
  blinking after a hit; the falls and time limits that end a turtle at once are kept (they set the
  health to 0 directly), so the label says "falls still kill".
- **No slowdown** (component): overclock 255 at the NMI's call `$F481`, and the core's frame
  setting writes the same each frame. The overclock is armed at line 240: an NMI still running then
  finishes before the next. The lag left came from the side views' sprite-0 split: play's work of
  the frame (`$CC4A` to its calls of the split wait `$D042`, `$CC60`/`$CC6C`/`$CC8A`) ran past the
  status bar's line, and the wait then ran across the vertical blank. That work is held now
  (`wide_ns_on`, `$501F` the explicit hold), the hold ended just before the wait (`wide_ns_off`):
  the machine stands still while the game works, and the split is met on time. The core drops an
  explicit hold at each frame's start, and a savestate keeps a hold's state.
- **Smooth scrolling** (component, `$C44C` in the scroll copy): the camera of the next picture is
  the scroll of the frame before (`$03DE`), its 16-bit value kept from frame to frame, reported
  with its fraction `$6C` and the world y `$52:$51` (status 7), in play only.
- **Level select** (component, bank 3 `$AA64`): on the information screen (Start), Select newly
  pressed (`$31`; the screen has no use for it) starts the next area (1-6, then 1 again) the way the
  game's continue does; the turtles keep their health.

### Not here, for this game

- **Edge spawns (A5).** TMNT has no generator: every enemy comes from a placed screen list
  (`$810E` side views, `$8417` overworld), made when the read-ahead column passes its entry;
  standing still makes nothing (probe: no slot made in 1500-2500 frames in a sewer, the
  Technodrome's corridor aside, and on the overworlds of areas 2-5). The one spawner, the
  Technodrome's type `$4D`, is itself a placed entry that releases its `$4E` at its own place, not
  at the screen's edge: made by the wide pass it sleeps in the margin like the others. So
  `margin_edge_spawns` is not offered.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 128 pixels) |
| `invincible` | 1 | off | enemies, their shots, the hurting tiles, the weeds and the overworld's hazards harmless; falls and time limits still end a turtle |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no slowdown |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | on the information screen, Select starts the next area |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until the game's own place |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `turtle_attacks_4_3` | 7 | off | the thrown weapons removed at the 4:3 edge, as the original's |
| `margin_reserve` | 9 | on | the game's own spawns take a margin object's slot when they need one; that object waits as a picture |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

## 5. Checks

- **Margins**: the sewer of area 1 (scrolled), the overworlds of areas 1-5 and the Technodrome at
  margin 128: the decoded tiles equal the nametables on the screen's columns (the decoder's
  self-check), continuous on both sides; the title, map and information screens keep empty margins.
- **Objects**: enemies made asleep and grey in the right margin of the sewer, the ones left behind
  walking in the left margin, the Technodrome's soldiers standing on the floor in the left margin
  (terrain port); with `margin_freeze_slotless` the asleep ones are pictures (records `$3300`), made
  anew by the game's pass at its column.
- **Parity, from power-on**: the original (no pack) against the pack with every option off (OPTS
  0), the pads changing all along (Start, left, down, right, up+right, B every 37 frames, A every
  151), 6000 frames, RAM, nametables and stack compared at 1500, 3000, 4500, 6000: equal byte for
  byte at margin 0 and at margin 128, USA and Europe.
- **Parity, the enemies on at margin 0** (no object in a margin): the frame's timing is the
  original's to the cycle (`CYCPC` probe: the cycle each NMI stage is reached at) but where a DPCM
  sample fetch lands in a hook's own cycles: the idle loop's RNG `$45` may part from there (the
  judge's runs: frames 1154 and 1604; the seed 777 route then has 51 lag frames against the
  original's 50), and with it what the game picks from it (`$55`). The RAM is otherwise the
  original's. Why it is not made exact: a hook stands in for some of the game's instructions with
  a charge (`$501E`), so many cycles of the machine run while the hook's code is held. The DMC's
  halt may only land on a cycle the CPU reads on, and its steal lasts 3 or 4 cycles by its
  alignment; the game's own instructions have write cycles (a `JSR`'s two pushes, the last cycle
  of a `STA`, a read-modify-write's two writes) where the halt waits for the next read. A charge
  has no bus pattern: Zaxnes lets the halt land on any charged cycle (`charge_zone_cycles_as`),
  so when the fetch comes due on a cycle that was one of the original's writes, the steal starts
  1 or 2 cycles early, and the following cycles (and the 3- or 4-cycle choice) shift with it.
  Making it exact would need each charge to carry the read/write pattern of the very instructions
  it stands for, on each path the hook takes (the hooks charge different counts by branch), plus
  the hook's own `JSR` into the zone and `RTS` laid on the original's cycles: a charge format the
  core does not have (one count, `$501E`). Until then margin 0 with the enemies on is the
  original but for that DMC phase; with the enemies off (no code of the pack runs in a frame) it
  is exact.
- **CPU time against the original's lag**, from power-on: the Technodrome (level select, 500
  frames holding right from its start), lag frames (the frame counter `$1E` short of the frames):
  the original (the pack, enemies off) 4; enemies on at margin 0, 64 and 128: 4 each (before the
  timeless zone: 43 at 128, 39 at 8); `no_slowdown`: 1. Area 1's sewer, 2300 frames: 2, 2 and 2.
  The hooks' own holds (the enemies' component) end back to no_slowdown's (`WV_NS`, set by
  `wide_ns_on`, cleared by `wide_ns_off` and each NMI's `wide_nmi`) instead of 0: with the enemies
  on they ended its hold early and the defaults lagged at frame 2906 in the Technodrome (USA and
  Japan); now 0 lag frames from 2500 to 3500 on both.
  The judge's route (`lspress.txt`, frames 2450-2950 then 2950-6000): `no_slowdown` with the
  margin 0 (options `$14`) 0 and 0 lag frames (5 before its hold), the defaults at margin 128
  (`$6F5`) 0 and 0 (5 before), the defaults without it (`$6F1`) 1 and 1, the original (`$10`) 2
  and 1; no hold left at a frame's end, and the states saved along it reload without divergence.
- **Kept pictures**: `side2.st` walking right, left, then right (800 frames): frames with a kept
  picture standing inside the screen, the defaults (`$6E5`) 0 (146 before), `margin_freeze_slotless`
  off (`$2E5`) 0; on the judge's route (`lspress.txt`, 6000 frames, `$6F5` and `$2F5`) 0.
- **Savestates**: a state made with the pack is not offered without it (`to_off` false, as TMNT
  II and III): its objects of the margins sit in the game's slots, and the game alone would draw
  them at their 8-bit x on the screen and wake them there (`side1.st` + 400 frames: slot 5, `XHI`
  1, drawn at x 116). States without the pack go on with it.
- **Margin sprites last**: the Technodrome from power-on (level select, holding right, frames
  2500-3500, the RAM's sprite page every 4 frames at margin 0 and 128): with the game's 64
  sprites it uses 42 at most, nothing missing; with the game's budget cut to 36 (`$C007`, a busy
  scene), every sprite of the screen at margin 0 is in the margin 128 page in the 102 frames of
  the same camera; before this, 33 of them lost 63 sprites to the margins' objects.
- **An edge in play**: the Technodrome's walker (bank 6 `$BD29`), put at x 4 walking left: it
  crosses x 0 in its own motion at frame 446, reads its terrain from the port (no read of the
  screen's column at x 255, the wall) and walks on into the left margin (`XHI` `$FF`, x -2, -4 ...
  -16); before this, it read the wall's column and was removed (`$BD60`).
- **Records**: a sewer walk right, back left and right again (`margin_freeze_slotless` off): the
  records of the enemies that went out past the band, or whose slots the game took, are given
  back (2 to 0 at frame 510) and their entries made again on the way back (frames 720 and 780);
  before this, they stayed (2) and one of the two was never made again.
- **Decoder rows**: the row check compares the attribute bits too and rests on the tiles that are
  not the row's most common one (all but one of them must match; a row of that tile alone must
  match in all twelve edge columns): 54 pictures of nine states drawn the same as before.
- **Spawns (REVIEW 2)**: the Technodrome from power-on (level select), frames 2340-4000 holding
  right: enemies off at margin 0 and enemies on at margin 128 make the same 28 objects, `$4D` at
  2640, its 16 `$4E` at the same frames (2672, 2868, 2900, 2932, 3092 ... 3924), `$98` x3, `$99` x8.
  The `$4E` fewer of the last round came from the lag above: the spawner beats on the game's
  frames.
- **Invincible**: the Technodrome, 2000 frames into enemies: health `$80` kept, `$44` without.
- **Level select**: from the overworld of area 1, five times Start then Select: `$48` 1, 2, 3, 4, 5
  (the Technodrome: `$5C` 1), each area's start shown.
- **Smooth scrolling**: `SMOOTHLOG` in the sewer (219 moving frames: camera - playfield 0 or 256,
  the ring's width) and on the overworld of area 3.
- **Thrown weapons** (`turtle_attacks_4_3`): the Technodrome, a shuriken thrown left (weapons and
  the turtle's ammunition poked in: `$73`-`$76` 1, `$A8`-`$AB` 99), a soldier `$4E` put at x -47 on
  the shuriken's line: on, the shuriken is removed at x 8 (frame 2822), the soldier stays; off,
  it flies into the left margin (-2, -7 ... -32) and hits the soldier at -46 (`$4E` to `$15`,
  frame 2838). Thrown right it flies on to x 265, the area's end wall.
- **The overworld's vertical scrolling**: area 3, scrolling up (`$41` `$FE`, frame 1950): the wide
  pass runs `$8509` and both of its row lookups (`$8570`) held, then the game's; no entry of that
  row lay in a margin's column on that route. Area 1's start scrolling up, the entry of screen 1
  (`$AD16`: x `$60`, type `$9B`) moved by the probe to the row `$B0`: the wide pass's right corner
  makes it at frame 963 (screen x 336, `XHI` 1, asleep, record 15), a picture from frame 970 with
  `margin_freeze_slotless`; before this, the left corner (out of the area) stopped the right one. Area 1's start: the area's entries placed at their own
  x (`$8634`) no longer jump into the left margin's page when they first move (they did: `XHI`
  `$FF` on screen x 227).

- **The owner's movie mv5** (2026-12-31, margin 128, options `$20D`, 12 notes; its replay with
  this pack holds the game's RAM of the old pack up to frame 2121):
  - *ghosts* (notes at frames 0, 368, 1539, 1541, 1811, 1852, 3327, 3692, 3693): an enemy of a
    margin also shown at its 8-bit x on the screen every other frame, blinking, passing through
    the turtle (frame 368: slot 7 at x 352, `XHI` 1, its sprites at x 88 and 96). The page was
    declared at `$C001` each frame, its high bytes cleared, while the game rebuilds it on even
    frames only: on the odd frames the NMI sent the same page with no high bytes. Now declared
    only when built: no sprite at the 8-bit x of an object of a margin in the pictures of the
    notes' frames and their neighbours (3-5, 367-368, 1539-1541, 1811-1812, 1852-1853,
    3327-3328, 3692-3693), the objects in their margins (slot 7 at wide x 480 at frame 368). Frames 1-2 still show the
    movie's start state, saved with the old pack on an odd frame;
  - *palette* (notes at frames 2481 and 4422): at frame 2121 a kept object (`margin_reserve`, slot
    6 taken at 2041) was put back in slot 15 with the 48 bytes of slot 6's column: the palette's
    `$059F` and `$05AF` (the background colour pink once the palette was sent, frame 4422), the
    attribute copy's `$05CF`-`$05EF` (a cell of the sewer in the wrong colours by the left edge,
    frame 2481). Now 27 bytes: the palette stays the area's from 1329 to 5655, slot 15 gets slot
    6's arrays (x and the animation's counter aside), frames 2481 and 4422 drawn as the area is;
  - *edges* (note at frame 860): a column of grey wall in the water's blue at the left 4:3 edge
    of the overworld, frames 861-866 (the camera from x 36 to 30); the nametables (and PPU) equal
    at margin 0 and 128 at frame 863: the game's own. Redrawn now (columns 1-3, section 3):
    frames 861-866 drawn in the map's colours. Over the whole movie (every third frame, 1919
    pictures, the decoder before and after) 69 pictures change: 418 tiles in columns 1-3 to the
    map's colours (frames 396, 1917 and 2394 looked at: a wrong strip gone each time), and 12 tiles
    of two transitions' frames (1329, 5655) read with the new CHR bank.
- **Parity after these changes** (`lspress`-like route from power-on, 6000 frames): every option
  off at margin 0 and 128 equal; the enemies alone at margin 0 the original but for `$45` (the
  DMC phase above) and two scratch bytes once; this pack against the last one, every option off
  equal, the defaults and the enemies alone equal but for a stack byte (`$01EC`, a hook's return
  address). Europe and Japan built and run into the overworld of area 1 with margins.

## 6. Builds

| Build | Data CRC | State |
|---|---|---|
| USA | `EE921D8E` | this pack |
| Europe (*Teenage Mutant Hero Turtles*), Europe Virtual Console, Italy | `00AD1189`, `80107F84`, `6F27300B` | done: `tmnt-widescreen-europe.zxpk` (PAL), the USA's code with the fixed bank's code moved from `$C460` by 29 bytes and from `$E300` by 31 (`build.py`: `europe_place`, `EUROPE_BYTES`, `-D EUROPE`), the decoder's routines at `$D847`/`$DB3C`; the three take the same pack by its signatures (49 of 49 parts found each), each run into the sewer of area 1 with its margins and enemies; the Europe build's parity from a state without the pack, 4000 frames held: RAM equal but `$45` and the stack |
| Japan (*Gekikame Ninja Den*), its Virtual Console | `64A02715`, `AAE9E72F` | done: `tmnt-widescreen-japan.zxpk` (NTSC), the USA's code moved by pieces (`build.py` `JAPAN_SHIFTS`: fixed bank +1 from `$C6C0`, +31 from `$CA40`, +14 from `$F480`, +17 from `$FC80`; bank 5 -24 from `$B6E0`; bank 6 +4 from `$84C0`), `-D JAPAN` for the code's equates, the decoder's routines at `$D849`/`$DB3E`; every hook's bytes read from the build at its place, each byte that differs from the USA's checked to be an operand holding a moved address (110 places, checks and decoder routines included, the same for both builds); both take the pack by its signatures (every part found); parity from power-on with every option off at margin 128 byte for byte; the Technodrome by level select with margins and enemies in them (149 of 1716 samples), the judge's route without lag at margin 0 and 128 |
| USA prototype | `1FF251AE` | not done yet: bank 4 (10 200 bytes) and the fixed bank (13 900) differ, bank 4's places moved by 24 and the fixed bank's by 0, 10 and 31; 16 places have no counterpart by their context: the same piecewise map as the Japan builds', not made here |
| USA Virtual Console | `DC4DB09A` | no ROM here |

### A. `src/wide.s`

```asm
; Teenage Mutant Ninja Turtles (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tmnt.rs): the game's own
; column routines run in a sandbox.
;
; The game runs all of its logic in its NMI ($C3A3); its main loop is an RNG loop ($C395). The
; frame's settings are made at the NMI's last call. The objects' code below runs in the NMI, its
; hooks the component margin_enemies' (applied only with the option on); with no objects' margin
; it gives the game's own results. Each aid's code runs only while its option is on. Only the
; reset (wide_boot) is the core's: with every option off no code of the pack runs in a frame.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
TERRAIN_LO      = EXT + $00D    ; W: the terrain port's world column
TERRAIN_HI      = EXT + $00E    ; W: its high byte, asks
TERRAIN_OK      = EXT + $00F    ; R: 1 when known
TERRAIN_DATA    = EXT + $010    ; R: 13 bytes
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, flags at +4n+1
WIDE_CHARGE     = EXT + $01E    ; W: with the hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: turtle_attacks_4_3
OPT_RESERVE     = $02           ; bit 9 (at $501D): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 128           ; the objects' margin at most
; The hack's time. Its code runs from the execution zone with the machine held ($5007 bit 6):
; it takes none of the game's frame time, and each hook gives back the cycles of the game's code
; it stands in for (CHARGE: the machine runs them now; DEBT: the machine stays held as long
; once the zone is left, for a hook longer than the code it replaces); the game's routines it
; runs for objects of the margins (which the original game does not have) run held too (HOLD_ON
; .. HOLD_OFF). The game keeps its own frame timing: its lag frames (a sprite-0 split missed,
; bank 0 $8001) are the original's.
.macro CHARGE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
.macro DEBT n
    PHP
    PHA
    LDA      #n
    STA      WIDE_DEBT
    PLA
    PLP
.endmacro
; The JSR's return address moved past n bytes of the patch (its NOP), at a hook's entry: the
; game's code goes on at the hook's end with the cycles of the code it stands in for given back
; there (CHARGE), on the game's own cycle. A, X and the flags kept.
.macro SKIP n
    PHP
    STA      WV_SA
    STX      WV_SX
    TSX
    LDA      $0102,X
    CLC
    ADC      #n
    STA      $0102,X
    LDA      $0103,X
    ADC      #$00
    STA      $0103,X
    LDX      WV_SX
    LDA      WV_SA
    PLP
.endmacro
.macro HOLD_ON
    PHP
    PHA
    LDA      #$01
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro
.macro HOLD_OFF
    PHP
    PHA
    LDA      WV_NS                  ; no_slowdown's hold, if on, goes on
    STA      WIDE_HOLD
    PLA
    PLP
.endmacro

; Hack RAM.
WV_M            = EXT + $200    ; the margin of this frame (a multiple of 8)
WV_OM           = EXT + $201    ; the objects' margin (0: the original game)
WV_NM           = EXT + $202    ; 256 - M
WV_NOM          = EXT + $2B1    ; 256 - OM
WV_WIDE         = EXT + $203    ; the enemy list's pass: 0 the game's, 1 the wide one, 2 none
WV_Y            = EXT + $204    ; a hook's saved Y
WV_T1           = EXT + $205
WV_T2           = EXT + $206
WV_EDGE_LO      = EXT + $207    ; the list's read-ahead column this pass, on 16 bits
WV_EDGE_HI      = EXT + $208
WV_X            = EXT + $209
WV_SM_VALID     = EXT + $20A    ; smooth scrolling: the camera of the frame before kept
WV_SM_XL        = EXT + $20B
WV_SM_XH        = EXT + $20C
WV_SM_F         = EXT + $20D
WV_SM_YL        = EXT + $20E
WV_SM_YH        = EXT + $20F
XHI             = EXT + $210    ; per slot: the high byte of the object's x (0 on the screen)
LASTX           = EXT + $220    ; per slot: its x at the last look
XVAL            = EXT + $230    ; per slot: bit 7 tracked, bit 0 asleep, bit 1 made by the margin
SLOT_REC        = EXT + $290    ; per slot: the record of the entry the wide pass made it from
REC_LO          = EXT + $240    ; the wide pass's entries made: the list (16 records)
REC_HI          = EXT + $250
REC_IX          = EXT + $260    ; the entry's index in the list
REC_USED        = EXT + $270    ; 0 free
REC_COUNT       = 16
REC_PIC         = EXT + $280    ; the entry's picture (PIC index + 1), 0 none
; The pictures: objects of the margins kept out of the game's slots (16): kind 1 an asleep
; enemy of the wide pass (margin_freeze_slotless), kind 2 an object that gave its slot to the
; game's own spawn, its slot's bytes kept (margin_reserve).
PIC_KIND        = EXT + $300
PIC_REC         = EXT + $310    ; kind 1: its entry's record
PIC_SLOT        = EXT + $320    ; kind 2: its slot
PIC_XL          = EXT + $330
PIC_XH          = EXT + $340
PIC_Y           = EXT + $350
PIC_ID          = EXT + $360    ; $0400: its sprite
PIC_FR          = EXT + $370    ; $0430: its frame
PIC_FL          = EXT + $380    ; $0450: its flags
PIC_XV          = EXT + $390    ; its XVAL
PIC_SR          = EXT + $3A0    ; kind 2: its slot's SLOT_REC ($FF none)
PIC_FR0         = EXT + $3B0    ; kind 2: the game's search it gave its slot to, from
PIC_FR1         = EXT + $3C0    ; and to (excluded)
PIC_SAVE        = EXT + $400    ; kind 2: 48 bytes each, $0400-$05FF and $0600-$06FF by 16
PIC_COUNT       = 16
WV_P            = EXT + $2A0    ; the picture in hand
WV_K            = EXT + $2A1    ; the slot lent for a picture's draw
WV_S0           = EXT + $2A2    ; that slot's own bytes, kept: $0400, $0430, $0450, $0460,
                                ; $0480, XHI, XVAL ($2A2-$2A8)
WV_PTR          = EXT + $2B0    ; a saved slot's bytes: pointer
WV_C            = EXT + $2B2    ; a charge's working byte
WV_MS           = EXT + $2B3    ; the sprites of the margins' objects kept this build
WV_SA           = EXT + $2B4    ; SKIP's saved A and X
WV_SX           = EXT + $2B5
WV_GB           = EXT + $2B6    ; wide_guess: the nearest distance found
WV_GH           = EXT + $2B7    ; its high byte
WV_FX           = EXT + $2B9    ; wide_fresh_y's, rec_unlink's saved X (wide_clear's Y)
WV_RU           = EXT + $2BA    ; rec_unlink's record
WV_DEFER        = EXT + $2C0    ; per slot: its sprites drawn after the game's own (an object of a margin)
WV_NS           = EXT + $2BB    ; 1 while no_slowdown holds play's work (wide_ns_on to wide_ns_off):
                                ; the hooks' own holds end back to it, not to 0
WV_TC           = EXT + $2B8    ; a terrain lookup's game cycles given back on the screen
; The game.
SCROLL_COPY     = $C413         ; the NMI's last call
SPRITE_ONE      = $C0C3         ; the sprite build of one object ($0C)
SPRITE_REST     = $C1C6         ; the sprite build's last part
.ifdef JAPAN
; Gekikame Ninja Den (Japan, and its Virtual Console): the fixed bank's code from $C6C0 moved by
; 1 byte, from $CA40 by 31, from $F480 by 14; bank 5's from $B6E0 by -24, bank 6's from $84C0
; by 4 (tools/build.py, JAPAN_SHIFTS).
CHR_BANK_PRG    = $CEC6
TERRAIN_READ    = $C7C8
OBJ_MOVE        = $EF22
OBJ_CLEAR       = $EF67
OBJ_CAMERA      = $F180
NMI_CALL        = $F48F
SPLIT_WAIT      = $D061
B5_PROBES       = $BEA2
B6_HIT_BOXES    = $9ADC
B6_TERRAIN_END  = $BB73
B6_LIST_ROW     = $864E
.elseif .defined(EUROPE)
; The European builds (Europe, its Virtual Console, Italy): the fixed bank's code from $C460 moved
; by 29 bytes, from $E3xx by 31.
CHR_BANK_PRG    = $CEC4
TERRAIN_READ    = $C7E4
OBJ_MOVE        = $EF22
OBJ_CLEAR       = $EF67
OBJ_CAMERA      = $F180
NMI_CALL        = $F4A0
SPLIT_WAIT      = $D05F
B5_PROBES       = $BEBA
B6_HIT_BOXES    = $9AD8
B6_TERRAIN_END  = $BB6F
B6_LIST_ROW     = $864A
.else
CHR_BANK_PRG    = $CEA7         ; selects PRG bank A
TERRAIN_READ    = $C7C7         ; the terrain at $00/$01 (screen), Y kept in $1A
OBJ_MOVE        = $EF03         ; an object's speed applied
OBJ_CLEAR       = $EF48         ; a slot cleared
OBJ_CAMERA      = $F161         ; the camera's motion taken off an object
NMI_CALL        = $F481         ; the NMI's call the no_slowdown hook goes on to
SPLIT_WAIT      = $D042         ; the play's sprite-0 wait under the status bar (bank 0 $8001)
B5_PROBES       = $BEBA         ; bank 5: an enemy's terrain probes (x, y offsets)
B6_HIT_BOXES    = $9AD8         ; bank 6: the overlap test of two objects' boxes
B6_TERRAIN_END  = $BB6F         ; bank 6: the terrain change's routine, past its read
B6_LIST_ROW     = $864A         ; bank 6: the side view's list pass
.endif
CAMERA_X        = $4F
CAMERA_X_PAGE   = $50
CAMERA_DX       = $40           ; the camera's motion this frame (signed)
CAMERA_DY       = $41
PLAY_STATE      = $34           ; 6 in play
BOSS            = $B0           ; a boss fight
OBJ_TYPE        = $0440
OBJ_Y           = $0460
OBJ_X           = $0480
LIST_PTR        = $42           ; the enemy list of the read-ahead column's screen
SPAWN_COLUMN    = $AC
SPAWN_PAGE      = $00
LIST_OFFSET     = $04           ; the read-ahead's offset: $F8 (right edge) or 7 (left)
GROUP           = $0604
GROUP_PENDING   = $0605
GROUP_TIME      = $0614
STATUS_SPLIT    = $A2           ; bit 7: no camera motion taken off the objects

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFD8): the game's CLD, SEI and MMC1
; reset (INC $FFFF), the margin asked for, the most the decoder fills (the extension gives the
; host's when it is less), the hack's code made timeless ($5007 bit 6: from the store on, the
; zone's code runs with the machine held), then the game's reset $C310. Its waits for the PPU
; poll $2002 every 7 cycles (LDA 4, BPL 3); this path takes 14 cycles more than the game's (its
; JMP 3 against the stores 12, NOP 2 and LDA zp 3 before the hold, the JMP held): the waits end
; on the same cycle, and the game runs as without the hack from there.
wide_boot:
    CLD
    SEI
    INC      $FFFF
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    LDA      $00
    LDA      #$40
    STA      WIDE_LAYOUT
    JMP      $C310

; ---------------------------------------------------------------------------------------------
; The frame's settings (the NMI's last call, in place of JSR $C413): the margin asked for, the
; objects' margin OM for the next frame's logic, the sprites' layout, the CPU time; the records
; of the wide list pass forgotten out of play.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN + 1
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_NM
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WV_M
    CMP      #OM_MAX + 1
    BCC      :+
    LDA      #OM_MAX
:   CMP      WV_OM
    BEQ      :+
    JSR      wide_om_change
:   STA      WV_OM
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_NOM
    LDA      WIDE_OPTIONS               ; the overclock: no_slowdown's alone (the hack's code
    AND      #OPT_NO_SLOWDOWN           ; takes no frame time)
    BEQ      :+
    LDA      #$FF
:   STA      WIDE_OVERCLOCK
    LDA      #$00
    STA      WV_NS
    STA      WIDE_HOLD
    LDA      PLAY_STATE
    CMP      #$06
    BEQ      :+
    JSR      rec_clear
:   JMP      SCROLL_COPY

; The objects' margin changed (A the new one): with none, the objects in a margin are removed
; and every object woken; the records forgotten. A kept.
wide_om_change:
    PHA
    CMP      #$00
    BNE      @done
    LDX      #$0F
@next:
    LDA      XHI,X
    BEQ      :+
    HOLD_ON
    JSR      OBJ_CLEAR
    HOLD_OFF
:   LDA      #$00
    STA      XVAL,X
    DEX
    CPX      #$02
    BCS      @next
@done:
    JSR      rec_clear
    PLA
    RTS

rec_clear:
    LDX      #REC_COUNT - 1
    LDA      #$00
:   STA      REC_USED,X
    STA      REC_PIC,X
    STA      PIC_KIND,X
    DEX
    BPL      :-
    RTS

; ---------------------------------------------------------------------------------------------
; Sprites.

; The sprite build's start ($C001, in place of LDA #$02 / JSR $CEA7): the page declared (its
; high bytes start from 0), then the game's. In play ($34 6, the information screen shut) the
; game builds its page on even frames only ($C017-$C020: on an odd frame $1E bit 0 set, it
; rewrites the 15 masking sprites and leaves the rest of the page as it was), and the NMI sends
; that page again: the page is then not declared, so that the high bytes the last build gave its
; sprites go on with them. Declared each frame, an object of a margin was shown at its 8-bit x on
; the screen every other frame, a ghost the turtle went through (owner's movie mv5, frames 0,
; 368, 1539, 1811, 3327, 3692).
wide_spr_start:
    LDA      #$60                   ; bit 6: the hack's code takes no frame time
    STA      WIDE_LAYOUT
    LDA      WV_NS
    STA      WIDE_HOLD
    LDA      #$00
    STA      WV_MS
    LDA      $35                    ; the game's own test of a build ($C010-$C020)
    BNE      @built
    LDA      PLAY_STATE
    CMP      #$06
    BNE      @built
    LDA      $1E
    LSR      A
    BCS      @kept
@built:
    LDA      #$02
    STA      WIDE_PAGE
@kept:
    LDA      #$02
    SKIP     2                      ; the game's LDA #$02 (2) before its JSR (the hook's)
    CHARGE   2
    JMP      CHR_BANK_PRG

; A sprite's x ($C151): the object's x $03 (its high byte XHI of slot $0C) plus the sprite's
; offset $17 (signed), into OAM X. C set: left out (the game leaves out one past the screen's
; edges; the hack keeps one in a margin, its high byte in WIDE_SPRHI). Y kept (the layout's
; index).
wide_sx:
    LDA      WV_OM
    BNE      @wide
    LDA      $03                    ; no objects' margin: the game's test, its cycles given
    BMI      @xr                    ; back (the patch's own: 11 kept, 9 left out)
    LDA      $17
    BMI      @neg
    CLC
    ADC      $03
    STA      $0203,X
    CHARGE   9
    CLC
    RTS
@neg:
    CLC
    ADC      $03
    BCC      @out12
    STA      $0203,X
    CHARGE   13
    CLC
    RTS
@out12:
    CHARGE   12
    SEC
    RTS
@xr:
    LDA      $17
    BMI      @xneg
    CLC
    ADC      $03
    BCS      @out10
    STA      $0203,X
    CHARGE   15
    CLC
    RTS
@out10:
    CHARGE   10
    SEC
    RTS
@xneg:
    CLC
    ADC      $03
    STA      $0203,X
    CHARGE   11
    CLC
    RTS
@wide:
    STY      WV_Y
    LDY      $0C
    LDA      #$00
    BIT      $17
    BPL      :+
    LDA      #$FF
:   STA      WV_T2
    LDA      $03
    CLC
    ADC      $17
    STA      WV_T1
    LDA      XHI,Y
    ADC      WV_T2
    BEQ      @put
    STA      WV_T2
    LDA      WV_OM
    BEQ      @skip
    LDA      WV_T2
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @skip
    LDA      WV_T1
    CMP      WV_NM
    BCC      @skip
    BCS      @hi
@right:
    LDA      WV_T1
    CMP      WV_M
    BCS      @skip
@hi:
    LDA      WV_T2
    STA      WIDE_SPRHI,X
@put:
    LDA      WV_T1
    STA      $0203,X
    LDA      XVAL,Y                 ; an asleep object greyed with the tint
    AND      #$01
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WIDE_SPRHI + 1,X
    LDA      XHI,Y                  ; a sprite of a margin's object: the game would have
    BEQ      :+                     ; filled its place (C070)
    INC      WV_MS
:   LDA      #11
    JSR      sx_charge
    LDY      WV_Y
    CLC
    RTS
@skip:
    LDA      #9
    JSR      sx_charge
    LDY      WV_Y
    SEC
    RTS

; The game's cycles for the sprite's x (A the patch's own, Y the slot), given back for an object
; on the screen; the original's path from the signs of $03 and $17 and the carry of their sum.
sx_charge:
    STA      WV_C
    LDA      XHI,Y
    BNE      @none
    LDA      $03
    CLC
    ADC      $17
    LDA      $03
    BMI      @neg3
    LDA      #20
    BIT      $17
    BPL      @have
    LDA      #21
    BCC      @have
    LDA      #24
    BNE      @have
@neg3:
    LDA      #22
    BIT      $17
    BMI      @have
    LDA      #26
    BCC      @have
    LDA      #19
@have:
    SEC
    SBC      WV_C
    STA      WIDE_CHARGE
@none:
    RTS

; $C056 (in place of JSR $C0C3, one object's sprites): an object of a margin drawn after the
; game's loop (wide_pics), so that its sprites never take the place of an object's on the screen
; when the 64 run out (the original has no such object: its loop draws as it would).
wide_one:
    LDX      $0C
    LDA      XHI,X
    BEQ      :+
    LDA      #$01
    STA      WV_DEFER,X
    RTS
:   JMP      SPRITE_ONE

; ---------------------------------------------------------------------------------------------
; The objects' high byte of x. The game keeps an object's x as an 8-bit screen x ($0480), taken
; down by the camera's motion each frame ($F161) and up by its speed ($EF03), removed past
; [4, 252). The hack follows its x's motion per slot: a step of less than 48 pixels carries
; into XHI; anything else (a new object, a jump) is a new place, its high byte taken from a
; tracked object within 48 pixels (a shot from its thrower), else 0.

; X: the slot. A clobbered, X and Y kept.
wide_track:
    STY      WV_Y
    LDA      XVAL,X
    BPL      @new
    LDA      OBJ_X,X
    SEC
    SBC      LASTX,X
    STA      WV_T1
    CLC
    ADC      #48
    CMP      #96
    BCS      @new
    LDA      LASTX,X
    CLC
    ADC      WV_T1
    LDA      XHI,X
    ADC      #$00
    BIT      WV_T1
    BPL      :+
    CLC
    ADC      #$FF
:   STA      XHI,X
    JMP      @done
@new:
    JSR      wide_guess
    STA      XHI,X
    LDA      XVAL,X
    ORA      #$80
    STA      XVAL,X
@done:
    LDA      OBJ_X,X
    STA      LASTX,X
    LDY      WV_Y
    RTS

; A: the high byte for slot X's new place: that of the nearest object within 48 pixels (its
; thrower), the turtle and his own objects (slots 0, 1: on the screen) included, else 0.
wide_guess:
    LDA      WV_OM
    BEQ      @none
    CPX      #$05                   ; the turtle's own objects (slots 1-4): his, from him, on
    BCC      @none                  ; the screen (an enemy in a margin near in 8 bits is not it)
    LDA      #48
    STA      WV_GB
    LDA      #$00
    STA      WV_GH
    LDY      #$00
@next:
    STY      WV_T2
    CPX      WV_T2
    BEQ      @skip
    LDA      OBJ_TYPE,Y
    BEQ      @skip
    CPY      #$02
    BCC      :+
    LDA      XVAL,Y
    BPL      @skip
:   LDA      OBJ_X,X
    SEC
    SBC      OBJ_X,Y
    STA      WV_T1
    BPL      :+
    EOR      #$FF
    CLC
    ADC      #$01
:   CMP      WV_GB                  ; |dx| nearer than the best so far
    BCS      @skip
    STA      WV_GB
    LDA      #$00
    CPY      #$02
    BCC      :+
    LDA      XHI,Y
:   STA      WV_C
    LDA      OBJ_X,Y
    CLC
    ADC      WV_T1
    LDA      WV_C
    ADC      #$00
    BIT      WV_T1
    BPL      :+
    CLC
    ADC      #$FF
:   STA      WV_GH
@skip:
    INY
    CPY      #$10
    BCC      @next
    LDA      WV_GH
    RTS
@none:
    LDA      #$00
    RTS

; Slot X's high byte brought up to date (wide_track) with the objects' margin, for a read of
; XHI after a motion of the game's own made since the camera's step (a handler's 8-bit add to
; $0480): slots 0 and 1 (the turtle's, always on the screen) left alone. A, X, Y and the flags
; kept.
wide_fresh:
    PHP
    PHA
    LDA      WV_OM
    BEQ      :+
    CPX      #$02
    BCC      :+
    JSR      wide_track
:   PLA
    PLP
    RTS

; The same for slot Y.
wide_fresh_y:
    PHP
    PHA
    LDA      WV_OM
    BEQ      :+
    CPY      #$02
    BCC      :+
    STX      WV_FX
    TYA
    TAX
    JSR      wide_track
    LDX      WV_FX
:   PLA
    PLP
    RTS

; An object's slot cleared ($EF48, in place of LDA #$00 / STA $0400,X).
wide_clear:
    SKIP     2                      ; the game's LDA # / STA abs,X (7) for the JSR
    CHARGE   1
    STY      WV_FX
    LDA      XVAL,X                 ; one the wide pass made, out past the band before the
    AND      #$06                   ; game's column reached its entry (the camera going back):
    CMP      #$06                   ; its record given back, the wide pass or the game's pass
    BNE      :+                     ; makes the entry again when it comes to it (a killed one
    LDY      SLOT_REC,X             ; keeps it: met already)
    CPY      #REC_COUNT
    BCS      :+
    LDA      REC_PIC,Y              ; not the one whose picture now stands for it (slotless)
    BNE      :+
    STA      REC_USED,Y
:   LDY      WV_FX
    LDA      #$FF
    STA      SLOT_REC,X
    LDA      #$00
    STA      XHI,X
    STA      XVAL,X
    STA      $0400,X
    RTS

; Bank 5 $801D (in place of JSR $F161): the camera's motion taken off the object's x, on 16
; bits.
wide_cam:
    LDA      WV_OM
    BNE      :+
    JMP      OBJ_CAMERA
:   JSR      wide_track
    LDA      XHI,X                  ; an object of a margin: its whole turn held, to $8029
    BEQ      :+
    HOLD_ON
    BNE      @on
:   LDA      #12                    ; on the screen: $F161's cycles
    BIT      STATUS_SPLIT
    BMI      :+
    LDA      #42
:   STA      WIDE_CHARGE
@on:
    LDA      STATUS_SPLIT
    BMI      @done
    LDA      OBJ_X,X
    STA      $00
    SEC
    SBC      CAMERA_DX
    STA      OBJ_X,X
    STA      LASTX,X
    LDA      XHI,X
    SBC      #$00
    BIT      CAMERA_DX
    BPL      :+
    CLC
    ADC      #$01
:   STA      XHI,X
    LDA      OBJ_Y,X
    SEC
    SBC      CAMERA_DY
    STA      OBJ_Y,X
@done:
    RTS

; Bank 5 $8020 (in place of its three calls): the object's handler, animation and motion,
; unless it is asleep; it wakes once on the screen past the game's read-ahead column (x 7 to
; 248).
wide_act:
    SKIP     6                      ; the game's three JSR (18): the hook's, then 6 at each call
    LDA      XHI,X                  ; an object of a margin, or asleep (both the hack's): held
    BNE      :+
    LDA      XVAL,X
    LSR      A
    BCC      :++
:   HOLD_ON
:   LDA      XVAL,X
    LSR      A
    BCC      @act
    LDA      XHI,X
    BNE      @sleep
    LDA      OBJ_X,X
    CMP      #$07
    BCC      @sleep
    CMP      #$F9
    BCS      @sleep
    LDA      XVAL,X
    AND      #$FE
    STA      XVAL,X
@act:
    JSR      $8032
    CHARGE   6
    JSR      $8049
    CHARGE   6
    JMP      OBJ_MOVE
@sleep:
    LDA      $0400,X                ; not drawn yet: its handler's first run sets its picture,
    BNE      :+                     ; the object kept where it is
    LDA      OBJ_X,X
    PHA
    LDA      OBJ_Y,X
    PHA
    JSR      $8032
    JSR      $8049
    PLA
    STA      OBJ_Y,X
    PLA
    STA      OBJ_X,X
:   LDA      WIDE_OPTIONS_HI        ; slotless: a picture of it kept, its slot given back
    AND      #OPT_SLOTLESS
    BEQ      @kept
    LDA      $0400,X
    BEQ      @kept
    LDA      XVAL,X
    AND      #$02
    BEQ      @kept
    JSR      pic_free
    BCS      @kept
    LDA      #$01
    STA      PIC_KIND,Y
    JSR      pic_take
    STY      WV_P
    LDA      SLOT_REC,X
    STA      PIC_REC,Y
    TAY
    LDA      WV_P
    CLC
    ADC      #$01
    STA      REC_PIC,Y
    JSR      OBJ_CLEAR
@kept:
    RTS

; Bank 5 $8029 (in place of JSR $8077, the band): the band, then the hold of an object of a
; margin ended.
wide_tail:
    JSR      $8077
    LDA      WV_NS
    STA      WIDE_HOLD
    RTS

; Bank 5 $80B1 (in place of the x test of the band): C set when the object is out across. The
; game's band [lo, hi) is $80F9,Y; with the objects' margin it goes out by OM, except for the
; turtle's own objects (slots 1-4) with turtle_attacks_4_3.
wide_band:
    STY      WV_Y
    LDA      WV_OM
    BEQ      @orig
    JSR      wide_track
    CPX      #$05
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @orig
:   LDA      XHI,X
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      $80F9,Y
    SEC
    SBC      WV_OM
    BCS      @out                   ; the band's left end still on the screen: never
    STA      WV_T1
    LDA      OBJ_X,X
    CMP      WV_T1
    BCS      @in
    BCC      @out
@right:
    LDA      $80FA,Y
    CLC
    ADC      WV_OM
    BCC      @out
    STA      WV_T1
    LDA      OBJ_X,X
    CMP      WV_T1
    BCC      @in
@out:
    LDA      XVAL,X                 ; out past the band: its entry's record given back as it
    ORA      #$04                   ; goes (wide_clear)
    STA      XVAL,X
    LDY      WV_Y
    SEC
    JMP      band_charge
@in:
    LDY      WV_Y
    CLC
    JMP      band_charge
@orig:
    LDY      WV_Y
    LDA      OBJ_X,X
    CMP      $80F9,Y
    BCC      :+
    CMP      $80FA,Y
    JMP      band_charge
:   SEC
    JMP      band_charge

; The band test's cycles (C the answer, set out; Y the band): the game's path (16 in, 11 out
; past the left end, 17 past the right one) less the patch's own (11 in, 9 out). C kept.
band_charge:
    PHP
    LDA      #9
    BCS      :+
    LDA      #11
:   STA      WV_C
    LDA      OBJ_X,X
    CMP      $80F9,Y
    LDA      #11
    BCC      :+
    LDA      OBJ_X,X
    CMP      $80FA,Y
    LDA      #16
    BCC      :+
    LDA      #17
:   SEC
    SBC      WV_C
    STA      WIDE_CHARGE
    PLP
    RTS

; $F072 (in place of its start, an object's terrain at its x + A, y + Y): for an object of a
; margin (its x plus the offset off the screen on 16 bits) the game's collision ring $0700 holds
; another column (it is 256 pixels wide, the screen's); the terrain then comes from the
; extension's terrain port: the margin decoder draws that column the game's way in its sandbox
; and hands back the ring's nibbles of the column, 26 rows of 16 pixels from the camera's top
; row. The answer as $C7C7 gives it: A the nibble (flags of AND #$0F), Y the caller's.
wide_terrain:
    STY      $01
    STA      $00
    LDA      #30                    ; $F072-$F086's cycles less the JMP
; The terrain of object X at its x + $00, y + $01 (offsets), for one in a margin from the port; A
; the game's cycles the hook stands in for, given back on the screen.
terrain_core:
    STA      WV_TC
    LDA      WV_OM
    BNE      :+
    JMP      @game
:   LDA      #$00
    BIT      $00
    BPL      :+
    LDA      #$FF
:   STA      WV_T2
    LDA      OBJ_X,X
    CLC
    ADC      $00
    STA      WV_T1
    LDA      XHI,X
    ADC      WV_T2
    BNE      :+
    JMP      @game
:   STA      WV_T2                  ; the world's x: the camera plus x16
    STY      WV_Y
    LDA      WV_T1
    CLC
    ADC      CAMERA_X
    STA      WV_T1
    LDA      WV_T2
    ADC      CAMERA_X_PAGE
    STA      WV_T2
    LDA      WV_T1                  ; its 16-pixel column: x >> 4
    LSR      WV_T2
    ROR      A
    LSR      WV_T2
    ROR      A
    LSR      WV_T2
    ROR      A
    LSR      WV_T2
    ROR      A
    STA      TERRAIN_LO
    LDA      WV_T2
    STA      TERRAIN_HI
    LDA      TERRAIN_OK
    BEQ      @air
    LDA      OBJ_Y,X                ; its row from the camera's top row
    CLC
    ADC      $01
    STA      WV_T1
    LDA      $51
    AND      #$0F
    CLC
    ADC      WV_T1
    ROR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      #26
    BCS      @air
    LSR      A
    TAY
    LDA      TERRAIN_DATA,Y
    BCC      :+
    LSR      A
    LSR      A
    LSR      A
    LSR      A
:   LDY      WV_Y
    AND      #$0F
    RTS
@air:
    LDY      WV_Y
    LDA      #$00
    RTS
@game:
    LDA      WV_TC
    STA      WIDE_CHARGE
    LDA      OBJ_X,X
    CLC
    ADC      $00
    STA      $00
    LDA      OBJ_Y,X
    CLC
    ADC      $01
    STA      $01
    JMP      TERRAIN_READ
; The game's other terrain reads ($C7C7 at an object's x and y made by hand), the same way.
; Bank 5 $BEA5 (in place of its sums of $BEBA,Y / $BEBB,Y and JMP $C7C7): an enemy's probe.
wide_terr5:
    LDA      B5_PROBES,Y
    STA      $00
    LDA      B5_PROBES + 1,Y
    STA      $01
    LDA      #26                    ; the game's 29 less the JMP
    JMP      terrain_core

; Bank 6 $BD58 (in place of STA $00 / JSR $C7C7, after a walker's motion): its x, 8 above. Its
; motion ($BD4F-$BD55, 8 bits) has just moved it, maybe across the screen's edge: its high byte
; brought up to date first, or the terrain would be read in the column it left.
wide_terr6:
    SKIP     2
    JSR      wide_fresh
    LDA      #$00
    STA      $00
    LDA      #$F8
    STA      $01
    LDA      #3                     ; the game's STA zp (3) and JSR, less the JSR
    JMP      terrain_core

; Bank 6 $BB3E and bank 4 $B6F8 (in place of the loads of the object's x, y and JSR $C7C7, before
; a change of the terrain under it, $06F8 at the place $C7C7 found): for an object of a margin,
; whose column the game's ring does not hold, nothing changed (back to the routine's caller, as
; its own end does).
wide_terrbb:
    SKIP     10
    LDA      WV_OM
    BEQ      :+
    LDA      XHI,X
    BEQ      :+
    PLA
    PLA
    LDA      $0400,X                ; $BB4B: its picture's bit 0, the routine's own end
    LSR      A
    BCS      @end
    JMP      B6_TERRAIN_END
@end:
    RTS
:   LDA      OBJ_X,X
    STA      $00
    LDA      OBJ_Y,X
    STA      $01
    CHARGE   14                     ; the game's 20 less the JSR
    JMP      TERRAIN_READ

wide_terr4:
    SKIP     10
    LDA      WV_OM
    BEQ      :+
    LDA      XHI,Y
    BEQ      :+
    PLA
    PLA
    RTS
:   LDA      OBJ_X,Y
    STA      $00
    LDA      OBJ_Y,Y
    STA      $01
    CHARGE   14
    JMP      TERRAIN_READ

; Bank 5, the enemies' handlers: their compares of their x with the turtle's (in place of
; CMP $0480 after LDA $0480,X, to face or chase him) and their differences (in place of
; SBC $0480), on 16 bits: an object of the right margin is past him, one of the left margin
; before him, far (A kept by the compare; $FF or 1 for a difference, as 255 pixels).
wide_cmp:
    DEBT     2                      ; JSR for an abs operand
    JSR      wide_fresh
    STA      WV_T1
    LDA      XHI,X
    BEQ      @same
    BMI      @left
    LDA      #$01
    CMP      #$00
    JMP      @out
@left:
    LDA      #$00
    CMP      #$01
@out:
    PHP
    LDA      WV_T1
    PLP
    RTS
@same:
    LDA      WV_T1
    CMP      OBJ_X
    RTS

wide_sbc:
    DEBT     2                      ; JSR for an abs operand
    JSR      wide_fresh
    STA      WV_T1
    LDA      XHI,X
    BEQ      @same
    BMI      @left
    LDA      #$FF
    SEC
    RTS
@left:
    LDA      #$01
    CLC
    RTS
@same:
    LDA      WV_T1
    SBC      OBJ_X
    RTS
; |x - the player's x| (in place of $F046), on 16 bits: $FF when 256 or more apart.
wide_dx:
    JSR      wide_fresh
    LDA      XHI,X                  ; the game's $F046 less the JMP: 16, 19 behind the turtle
    BNE      :++
    LDA      OBJ_X,X
    CMP      OBJ_X
    LDA      #16
    BCS      :+
    LDA      #19
:   STA      WIDE_CHARGE
:   LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    STA      WV_T1
    LDA      XHI,X
    SBC      #$00
    BMI      @neg
    BNE      @far
    LDA      WV_T1
    SEC
    RTS
@neg:
    CMP      #$FF
    BNE      @far
    LDA      WV_T1
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    RTS
@far:
    LDA      #$FF
    SEC
    RTS

; The collision boxes ($9AD3, in place of LDA $0440,X): the game's type load when the two
; objects X and Y are on the same 256-pixel page; Z set (no overlap) when they are 128 pixels or
; more apart; across a page's seam nearer than that, the game's test itself ($9AD8, its boxes
; from 8-bit x) with both x moved by 128 for it (the seam then out of the way), held (the
; original game has no object in a margin), its answer C given to $9AD3's caller.
wide_hit:
    JSR      wide_fresh
    JSR      wide_fresh_y
    LDA      XHI,X
    CMP      XHI,Y
    BNE      :+
    DEBT     2
    LDA      OBJ_TYPE,X
    RTS
:   STY      WV_Y
    LDA      OBJ_X,X                ; the distance on 16 bits: x(X) - x(Y)
    SEC
    SBC      OBJ_X,Y
    STA      WV_T1
    LDA      XHI,X
    SBC      XHI,Y
    STA      WV_T2
    LDA      WV_T1
    BPL      :+
    INC      WV_T2                  ; high byte plus the low byte's sign: 0 when within +-128
:   LDA      WV_T2
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      OBJ_TYPE,X
    BNE      :+
    RTS
:   HOLD_ON
    JSR      hit_shift
    JSR      B6_HIT_BOXES
    PHP
    JSR      hit_shift
    PLP
    HOLD_OFF
    PLA                             ; back to $9AD3's caller with the answer
    PLA
    RTS

; Both objects' x (X and WV_Y) moved by 128, and the box the caller made for Y ($08/$09, its
; left and right from $9B11; $9AD8 makes X's at $10). X, Y kept.
hit_shift:
    LDA      $08
    EOR      #$80
    STA      $08
    LDA      $09
    EOR      #$80
    STA      $09
    LDA      OBJ_X,X
    EOR      #$80
    STA      OBJ_X,X
    LDY      WV_Y
    LDA      OBJ_X,Y
    EOR      #$80
    STA      OBJ_X,Y
    RTS

; $FD7B (in place of LDA $0480,X / CLC / ADC #$0A / CMP #$11, a thrown weapon's own test of the
; screen's edges, x in [7, 246), before BCC to its removal): C clear when out. With the objects'
; margin and turtle_attacks_4_3 off, or for one already in a margin, out past [-OM, 256 + OM) on
; 16 bits.
wide_shot:
    SKIP     5
    LDA      WV_OM
    BEQ      @orig
    LDA      XHI,X
    BNE      @wide
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @orig
@wide:
    LDA      XHI,X
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      OBJ_X,X
    CMP      WV_NOM
    BCS      @in
    BCC      @out
@right:
    LDA      OBJ_X,X
    CMP      WV_OM
    BCC      @in
@out:
    CLC
    RTS
@in:
    SEC
    RTS
@orig:
    CHARGE   4                      ; the game's 10 less the JSR
    LDA      OBJ_X,X
    CLC
    ADC      #$0A
    CMP      #$11
    RTS

; ---------------------------------------------------------------------------------------------
; The pictures (margin_freeze_slotless, margin_reserve): objects of a margin kept in hack RAM
; out of the game's slots, moved with the camera, drawn by the game's own sprite build in a slot
; lent for the draw alone.

; Y: a free picture (C clear), C set when none.
pic_free:
    LDY      #PIC_COUNT - 1
:   LDA      PIC_KIND,Y
    BEQ      :+
    DEY
    BPL      :-
    SEC
    RTS
:   CLC
    RTS

; The picture Y of slot X: its place, sprite, frame, flags, XVAL (asleep). X, Y kept.
pic_take:
    LDA      OBJ_X,X
    STA      PIC_XL,Y
    LDA      XHI,X
    STA      PIC_XH,Y
    LDA      OBJ_Y,X
    STA      PIC_Y,Y
    LDA      $0400,X
    STA      PIC_ID,Y
    LDA      $0430,X
    STA      PIC_FR,Y
    LDA      $0450,X
    STA      PIC_FL,Y
    LDA      XVAL,X
    ORA      #$01
    STA      PIC_XV,Y
    RTS

; Slot X kept as picture Y of kind 2: the game's arrays of an object, as its slot clear $EF48
; names them, $0400-$04F0, $0500-$0580, $0630 and $0640 (27 bytes). The rest of $0500-$06FF is
; not the slot's: the palette $059F-$05BE, the attribute bytes' copy $05C0-$05FF, the lists'
; and groups' bytes from $0600 (until 2026-12-31 the whole of $0400-$06FF was kept and put back:
; an object put back in another slot wrote its old column there, the background colour went pink
; and the attribute copy wrong, owner's movie mv5, frames 2121 to 4422). X, Y kept.
pic_save:
    STX      WV_T1
    STY      WV_T2
    LDA      #$10                   ; rows left: 16 of $04x0, the first 9 of $05x0
    STA      WV_C
:   LDA      $0400,X
    STA      PIC_SAVE,Y
    LDA      WV_C
    CMP      #$08
    BCC      :+
    LDA      $0500,X
    STA      PIC_SAVE + $100,Y
:   TXA
    CLC
    ADC      #$10
    TAX
    TYA
    CLC
    ADC      #$10
    TAY
    DEC      WV_C
    BNE      :--
    LDX      WV_T1
    LDY      WV_T2
    LDA      $0630,X
    STA      PIC_SAVE + $230,Y
    LDA      $0640,X
    STA      PIC_SAVE + $240,Y
    RTS

; Picture Y of kind 2 (a slot's object kept, margin_reserve) within the objects' band: back in its
; own slot once that is free; once it is on the screen ([0, 256)) in any free slot of the search
; it gave its slot to, or removed when there is none: a kept object is never drawn still on the
; screen. In a margin it waits. Y kept, X clobbered.
pic_back:
    LDX      PIC_SLOT,Y
    LDA      OBJ_TYPE,X
    BEQ      @put
    LDA      PIC_XH,Y
    BNE      @wait
    LDX      PIC_FR0,Y
@find:
    LDA      OBJ_TYPE,X
    BEQ      @put
    INX
    TXA
    CMP      PIC_FR1,Y
    BCC      @find
    JSR      pic_sr_free
    LDA      #$00
    STA      PIC_KIND,Y
@wait:
    RTS
@put:
    JMP      pic_restore

; The record of picture Y of kind 2 (a slot's object) given back, unless a picture of kind 1
; stands for its entry. X clobbered.
pic_sr_free:
    LDX      PIC_SR,Y
    CPX      #REC_COUNT
    BCS      :+
    LDA      REC_PIC,X
    BNE      :+
    STA      REC_USED,X
:   RTS

; Picture Y of kind 2 put back in slot X: the same 27 bytes (pic_save).
pic_restore:
    STX      WV_T1
    STY      WV_T2
    LDA      #$10
    STA      WV_C
:   LDA      PIC_SAVE,Y
    STA      $0400,X
    LDA      WV_C
    CMP      #$08
    BCC      :+
    LDA      PIC_SAVE + $100,Y
    STA      $0500,X
:   TXA
    CLC
    ADC      #$10
    TAX
    TYA
    CLC
    ADC      #$10
    TAY
    DEC      WV_C
    BNE      :--
    LDX      WV_T1
    LDY      WV_T2
    LDA      PIC_SAVE + $230,Y
    STA      $0630,X
    LDA      PIC_SAVE + $240,Y
    STA      $0640,X
    LDA      PIC_XL,Y
    STA      OBJ_X,X
    STA      LASTX,X
    LDA      PIC_XH,Y
    STA      XHI,X
    LDA      PIC_Y,Y
    STA      OBJ_Y,X
    LDA      PIC_XV,Y
    AND      #$FE
    ORA      #$80
    STA      XVAL,X
    LDA      PIC_SR,Y
    STA      SLOT_REC,X
    LDA      #$00
    STA      PIC_KIND,Y
    RTS

; Bank 5 $8001 (in place of LDA $27 / CMP #$02, the objects' loop's start): each picture moved
; with the camera as the objects are, dropped past the objects' band (a slotless one's entry
; forgotten, the wide pass may make it again); a kept object put back once its slot is free.
wide_loop:
    SKIP     1
    DEBT     1                      ; the JSR (6) for LDA zp / CMP # (5)
    LDA      WV_NS
    STA      WIDE_HOLD
    LDA      WV_OM
    BEQ      @done
    LDY      #PIC_COUNT - 1
@next:
    LDA      PIC_KIND,Y
    BEQ      @skip
    LDA      STATUS_SPLIT
    BMI      :++
    LDA      PIC_XL,Y
    SEC
    SBC      CAMERA_DX
    STA      PIC_XL,Y
    LDA      PIC_XH,Y
    SBC      #$00
    BIT      CAMERA_DX
    BPL      :+
    CLC
    ADC      #$01
:   STA      PIC_XH,Y
    LDA      PIC_Y,Y
    SEC
    SBC      CAMERA_DY
    STA      PIC_Y,Y
:   LDA      PIC_XH,Y               ; within [-OM, 256 + OM)?
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      PIC_XL,Y
    CMP      WV_NOM
    BCS      @in
    BCC      @drop
@right:
    LDA      PIC_XL,Y
    CMP      WV_OM
    BCC      @in
@drop:
    LDA      PIC_KIND,Y
    CMP      #$01
    BNE      :+
    LDX      PIC_REC,Y
    LDA      #$00
    STA      REC_USED,X
    STA      REC_PIC,X
    BEQ      :++
:   JSR      pic_sr_free            ; kind 2, a slot's object: its entry's record too
:   LDA      #$00
    STA      PIC_KIND,Y
    BEQ      @skip
@in:
    LDA      PIC_KIND,Y
    CMP      #$02
    BNE      @skip
    JSR      pic_back
@skip:
    DEY
    BPL      @next
@done:
    LDA      $27
    CMP      #$02
    RTS

; $C06D (in place of JSR $C1C6, the sprite build's objects done): each picture drawn by the
; game's own build ($C0C3) in a slot lent for it (15, or 14 when the game draws 15 its own way),
; its seven bytes put back after.
wide_pics:
    LDA      WV_OM
    BNE      :+
    JMP      SPRITE_REST
:   LDX      #$0F                   ; the objects of the margins, the game's order (15 to 1),
@defer:                             ; held, while sprites are left
    LDA      WV_DEFER,X
    BEQ      @dnext
    LDA      #$00
    STA      WV_DEFER,X
    LDA      $08
    BEQ      @dnext
    STX      $0C
    HOLD_ON
    JSR      SPRITE_ONE
    HOLD_OFF
    LDX      $0C
@dnext:
    DEX
    BNE      @defer
    STX      $0C                    ; 0, as the game's loop leaves it
:   LDA      WV_MS                  ; the places the margins' sprites took: the game would have
    BEQ      :+                     ; filled them at $C076 (28 cycles each)
    DEC      WV_MS
    LDA      #28
    STA      WIDE_CHARGE
    JMP      :-
:
    LDX      #$0F
    CPX      $03E7
    BNE      :+
    DEX
:   STX      WV_K
    LDY      #PIC_COUNT - 1
@next:
    LDA      $08
    BNE      :+
    JMP      SPRITE_REST
:   LDA      PIC_KIND,Y
    BNE      :+
    JMP      @skip
:   STY      WV_P
    LDX      WV_K
    LDA      $0400,X
    STA      WV_S0
    LDA      $0430,X
    STA      WV_S0 + 1
    LDA      $0450,X
    STA      WV_S0 + 2
    LDA      OBJ_Y,X
    STA      WV_S0 + 3
    LDA      OBJ_X,X
    STA      WV_S0 + 4
    LDA      XHI,X
    STA      WV_S0 + 5
    LDA      XVAL,X
    STA      WV_S0 + 6
    LDA      PIC_ID,Y
    STA      $0400,X
    LDA      PIC_FR,Y
    STA      $0430,X
    LDA      PIC_FL,Y
    STA      $0450,X
    LDA      PIC_Y,Y
    STA      OBJ_Y,X
    LDA      PIC_XL,Y
    STA      OBJ_X,X
    LDA      PIC_XH,Y
    STA      XHI,X
    LDA      PIC_XV,Y
    STA      XVAL,X
    STX      $0C
    HOLD_ON
    JSR      SPRITE_ONE
    HOLD_OFF
    LDX      WV_K
    LDA      WV_S0
    STA      $0400,X
    LDA      WV_S0 + 1
    STA      $0430,X
    LDA      WV_S0 + 2
    STA      $0450,X
    LDA      WV_S0 + 3
    STA      OBJ_Y,X
    LDA      WV_S0 + 4
    STA      OBJ_X,X
    LDA      WV_S0 + 5
    STA      XHI,X
    LDA      WV_S0 + 6
    STA      XVAL,X
    LDY      WV_P
@skip:
    DEY
    BMI      @done
    JMP      @next
@done:
    JMP      SPRITE_REST

; $EED7 (in place of STA $00 / INC $00, the game's search of a free slot from X to A): the
; game's own search, and when every slot is taken, in the game's own pass, the slot of an object
; in a margin (one the original would not have): it is kept as a picture with margin_reserve
; (put back when its slot is free), else removed. C clear: X the slot.
wide_find:
    STA      $00
    INC      $00
    STX      WV_T2
@loop:
    LDA      OBJ_TYPE,X
    BEQ      @found
    INX
    CPX      $00
    BNE      @loop
    TXA                             ; the game's search, full: 14 N + 15, less the JSR
    SEC
    SBC      WV_T2
    JSR      find_14
    CLC
    ADC      #9
    STA      WIDE_CHARGE
    LDA      WV_OM
    BEQ      @full
    LDA      WV_WIDE
    BNE      @full
    LDX      WV_T2
@margin:
    LDA      XHI,X
    BNE      @take
    INX
    CPX      $00
    BNE      @margin
@full:
    PLA
    PLA
    SEC
    RTS
@take:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @release
    JSR      pic_free
    BCS      @release
    JSR      pic_take
    JSR      pic_save
    TXA
    STA      PIC_SLOT,Y
    LDA      WV_T2                  ; the search's slots, for its way back
    STA      PIC_FR0,Y
    LDA      $00
    STA      PIC_FR1,Y
    LDA      SLOT_REC,X             ; its entry's record goes with it
    STA      PIC_SR,Y
    LDA      #$02
    STA      PIC_KIND,Y
    BNE      @drop
@release:
    LDA      XVAL,X                 ; removed, not met: its entry's record given back
    ORA      #$04                   ; (wide_clear)
    STA      XVAL,X
@drop:
    HOLD_ON
    JSR      OBJ_CLEAR
    HOLD_OFF
    JMP      @free
@found:
    TXA                             ; a free slot after M taken: 14 M + 23, less the JSR
    SEC
    SBC      WV_T2
    JSR      find_14
    CLC
    ADC      #17
    STA      WIDE_CHARGE
@free:
    PLA
    PLA
    CLC
    RTS

; A = 14 A (A < 16).
find_14:
    STA      WV_C
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    SEC
    SBC      WV_C
    SEC
    SBC      WV_C
    RTS
; ---------------------------------------------------------------------------------------------
; The side view's enemy list (bank 6, $80F6-$8158). Each frame the game looks at the list of the
; screen under its read-ahead column (the camera plus $F8 when going right, plus 7 when going
; left, $F089/$864A) and makes the entries the column passed this frame ($AC - x < $40). The
; hack first runs the same pass with the column out by OM (the wide pass) and records the
; entries it made; at the game's own pass a recorded entry is skipped (already made), any other
; is made as in the game (the entries already in a margin when an area starts, those refused
; for slots).

; Bank 6 $810B (in place of JSR $864A): the wide pass, then the game's.
wide_scan:
    LDA      WV_OM
    BEQ      @game
    LDA      BOSS
    BNE      @game
    LDA      #$01
    STA      WV_WIDE
    STA      WIDE_HOLD
    JSR      B6_LIST_ROW
    JSR      $810E
    LDA      #$00
    STA      WV_WIDE
    LDA      WV_NS
    STA      WIDE_HOLD
@game:
    JMP      B6_LIST_ROW

; Bank 6 $80FD (in place of JMP $8417): the overworld's lists. Scrolling across ($8423), the game
; looks at the screens of its read-ahead column's top and bottom; scrolling down or up ($8509,
; $853E), at the row coming in between its two corners 8 and $F8 across, one screen's list
; each ($8570). The same wide pass first, either way: across, the column out by OM; down or
; up, the corners out by OM (wide_edge), the row's entries of the margins made (those on the
; screen left to the game's pass, wide_spx).
wide_ow:
    LDA      WV_OM
    BEQ      @game
    LDA      #$01
    STA      WV_WIDE
    STA      WIDE_HOLD
    JSR      $8417
    LDA      #$00
    STA      WV_WIDE
    LDA      WV_NS
    STA      WIDE_HOLD
@game:
    JMP      $8417

; $F0B2 (in place of the column's sum): $00:$AC = the camera plus $04, out by OM in the wide
; pass; a column out of the area ends the wide pass (WV_WIDE 2: nothing made).
wide_edge:
    SKIP     10
    LDA      #13                    ; the game's sum (19) less the JSR; none held (wide pass)
    STA      WIDE_CHARGE
    LDA      CAMERA_X
    CLC
    ADC      LIST_OFFSET
    STA      WV_EDGE_LO
    LDA      CAMERA_X_PAGE
    ADC      #$00
    STA      WV_EDGE_HI
    LDA      WV_WIDE
    BEQ      @set
    LDA      #$01                   ; each corner of a row on its own: one out of the area
    STA      WV_WIDE                ; (the left one at the area's start) stops only itself
    LDA      LIST_OFFSET
    BMI      @right
    LDA      WV_EDGE_LO
    SEC
    SBC      WV_OM
    STA      WV_EDGE_LO
    LDA      WV_EDGE_HI
    SBC      #$00
    STA      WV_EDGE_HI
    BCS      @set
    BCC      @none
@right:
    LDA      WV_EDGE_LO
    CLC
    ADC      WV_OM
    STA      WV_EDGE_LO
    LDA      WV_EDGE_HI
    ADC      #$00
    STA      WV_EDGE_HI
    STY      WV_Y
    LDY      #$00
    CMP      ($49),Y                ; the area's width in screens
    LDY      WV_Y
    BCC      @set
@none:
    LDA      #$02
    STA      WV_WIDE
    LDA      CAMERA_X               ; the game's column, nothing made from it in this pass
    CLC
    ADC      LIST_OFFSET
    STA      WV_EDGE_LO
    LDA      CAMERA_X_PAGE
    ADC      #$00
    STA      WV_EDGE_HI
@set:
    LDA      WV_EDGE_LO
    STA      SPAWN_COLUMN
    LDA      WV_EDGE_HI
    STA      SPAWN_PAGE
    RTS

; Bank 6 $816A (in place of LDA $0604): in the wide pass, an entry made while a new group of
; enemies is pending ($0605, the group's kind and CHR bank set by its first spawn) is left to
; the game's pass.
wide_kind:
    DEBT     2
    LDA      WV_WIDE
    BEQ      @go
    LDA      GROUP
    CMP      #$07
    BEQ      @go
    LDA      GROUP_PENDING
    BEQ      @go
    PLA
    PLA
    RTS
@go:
    LDA      GROUP
    RTS

; Bank 6 $81C7 (in place of CMP $0614): the same for an entry that would start a new group.
wide_group:
    DEBT     2
    STA      WV_T1
    LDA      WV_WIDE
    BEQ      @game
    LDA      WV_T1
    CMP      GROUP_TIME
    BEQ      :+
    PLA
    PLA
    RTS
:   RTS
@game:
    LDA      WV_T1
    CMP      GROUP_TIME
    RTS

; Bank 6 $8237 (in place of LDA $AC / SEC / SBC $4F / STA $0480,X): a spawn's x, the read-ahead
; column less the camera, on 16 bits. The wide pass records the entry (list $42, index Y) and
; puts it to sleep with margin_freeze; the game's pass skips an entry recorded (the record
; dropped). Y kept.
wide_spx:
    SKIP     5
    STY      WV_Y
    LDA      WV_WIDE
    CMP      #$02
    BEQ      @abort
    CMP      #$01
    BEQ      @wide
    JSR      rec_find
    BCC      @make
    JSR      rec_unlink
    LDA      #$00
    STA      REC_USED,Y
    LDA      REC_PIC,Y              ; an asleep picture (slotless): the game makes it now
    BEQ      @abort
    STY      WV_T1
    TAY
    LDA      #$00
    STA      PIC_KIND - 1,Y
    LDY      WV_T1
    STA      REC_PIC,Y
    BEQ      @make
@abort:
    LDY      WV_Y
    PLA                             ; back to the list's loop: nothing made
    PLA
    RTS
@wide:
    LDA      SPAWN_COLUMN           ; an entry on the screen (a row's, scrolling down or up):
    CMP      CAMERA_X               ; the game's pass makes it
    LDA      WV_EDGE_HI
    SBC      CAMERA_X_PAGE
    BEQ      @abort
    JSR      rec_find
    BCS      @abort                 ; made already
    JSR      rec_add
    BCS      @abort                 ; no record left: the game's pass makes it
    TYA
    STA      SLOT_REC,X
@make:
    LDA      #7                     ; the game's 13 less the JSR
    STA      WIDE_CHARGE
    LDA      SPAWN_COLUMN           ; the entry's x ($AC: the column across, the entry's own x
    SEC                             ; in a row), on the list's screen
    SBC      CAMERA_X
    STA      OBJ_X,X
    STA      LASTX,X
    LDA      WV_EDGE_HI
    SBC      CAMERA_X_PAGE
    STA      XHI,X
    LDY      #$80
    LDA      WV_WIDE
    BEQ      :+
    LDY      #$82
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDY      #$83
:   TYA
    STA      XVAL,X
    LDY      WV_Y
    RTS

; Bank 6 $8634 (in place of LDY $1A / LDA ($42),Y / STA $0480,X): the overworld's area start
; places each entry of the screen it makes at the entry's own x (after the spawn's $8237, which
; put it at the scan's column): the place followed from there, on the screen.
wide_place:
    SKIP     4
    LDA      $42                    ; the game's 13 cycles, 14 across a page, less the JSR
    CLC
    ADC      $1A
    LDA      #7
    BCC      :+
    LDA      #8
:   STA      WIDE_CHARGE
    LDY      $1A
    LDA      ($42),Y
    STA      OBJ_X,X
    STA      LASTX,X
    PHA
    LDA      #$00
    STA      XHI,X
    PLA
    RTS

; Record Y dropped (the game's column at its entry): the slot made from it forgets it, so that
; its going does not give back a record made again for another entry. A, X, Y kept.
rec_unlink:
    PHA
    STX      WV_FX
    STY      WV_RU
    LDX      #$0F
:   LDA      SLOT_REC,X
    CMP      WV_RU
    BNE      :+
    LDA      #$FF
    STA      SLOT_REC,X
:   LDA      PIC_KIND,X             ; a kept slot's picture (kind 2) too
    CMP      #$02
    BNE      :+
    LDA      PIC_SR,X
    CMP      WV_RU
    BNE      :+
    LDA      #$FF
    STA      PIC_SR,X
:   DEX
    BPL      :---
    LDX      WV_FX
    PLA
    RTS

; C set (Y the record) when the entry (list $42/$43, index WV_Y) is recorded.
rec_find:
    LDY      #REC_COUNT - 1
@next:
    LDA      REC_USED,Y
    BEQ      @skip
    LDA      REC_IX,Y
    CMP      WV_Y
    BNE      @skip
    LDA      REC_LO,Y
    CMP      LIST_PTR
    BNE      @skip
    LDA      REC_HI,Y
    CMP      LIST_PTR + 1
    BNE      @skip
    SEC
    RTS
@skip:
    DEY
    BPL      @next
    CLC
    RTS

; Records the entry; C set when no record is free.
rec_add:
    LDY      #REC_COUNT - 1
:   LDA      REC_USED,Y
    BEQ      :+
    DEY
    BPL      :-
    SEC
    RTS
:   LDA      #$01
    STA      REC_USED,Y
    LDA      WV_Y
    STA      REC_IX,Y
    LDA      LIST_PTR
    STA      REC_LO,Y
    LDA      LIST_PTR + 1
    STA      REC_HI,Y
    CLC
    RTS

; Bank 6 $829A (in place of LDA $0480,X / BPL / LDY #$C3): a spawn faces the screen's middle
; (Y = $C3 facing left from the right, $C2 from the left).
wide_face:
    SKIP     4
    LDA      XHI,X
    BEQ      @screen
    BMI      @left
    LDY      #$C3
    RTS
@left:
    LDY      #$C2
    RTS
@screen:
    LDY      #$C2
    LDA      OBJ_X,X
    BPL      :+
    LDY      #$C3
    CHARGE   2                      ; the game's 8 (7 left) less the JSR
    RTS
:   CHARGE   1
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components: each works without the widescreen, its hook its own).

; No slowdown (the component no_slowdown): the NMI's call $F481 (in place of JSR $F481): nearly
; a frame more of CPU time each frame (overclock 255, armed at line 240: an NMI that runs past
; its frame finishes before the next one), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      NMI_CALL

; No slowdown, the play's work before the status bar's split: the play ($CC18) waits at $D042 for
; the sprite-0 hit under the status bar; work that ends after that line misses it, and the
; original then waits across the vertical blank (a lag frame, the overclock no help: the CPU is
; waiting, not late). $CC4A (in place of LDA $1E / AND #$01, before its BEQ): the work from there
; to the wait runs with the machine held; $CC60, $CC6C, $CC8A (the wait's calls) end the hold.
wide_ns_on:
    SKIP     1
    LDA      #$01
    STA      WV_NS
    LDA      $1E
    AND      #$01
    HOLD_ON
    RTS

wide_ns_off:
    PHP
    PHA
    LDA      #$00
    STA      WV_NS
    PLA
    PLP
    HOLD_OFF
    JMP      SPLIT_WAIT

; Smooth scrolling (the component smooth_scroll): $C44C, in the NMI's scroll copy (in place of
; LDA $FC / STA $03DB). The game keeps its scroll one frame in hand ($03DB/$03DC, $C434): the
; next picture is scrolled to $03DD/$03DE, the camera of the frame before. The camera on 16
; bits of $FD/$FC is kept here from frame to frame ($50:$4F less its lead on $FD across, the
; same down with $52:$51 and $FC) and the one of $03DE reported, in play only ($1B 4, $34 6,
; the information screen shut): the overworld and the side views, x and y.
wide_smooth:
    SKIP     2
    CHARGE   1                      ; the game's LDA zp / STA abs (7) for the JSR
    LDA      $1B
    CMP      #$04
    BNE      @none
    LDA      PLAY_STATE
    CMP      #$06
    BNE      @none
    LDA      $35
    BNE      @none
    LDA      WV_SM_VALID
    BEQ      @keep
    LDA      WV_SM_XL
    STA      REPORT + 1
    LDA      WV_SM_XH
    STA      REPORT + 2
    LDA      WV_SM_F
    STA      REPORT + 3
    LDA      WV_SM_YL
    STA      REPORT + 4
    LDA      WV_SM_YH
    STA      REPORT + 5
    LDA      #$07                   ; x, its fraction, y
    STA      REPORT
    BNE      @keep
@none:
    LDA      #$00
    STA      REPORT
    STA      WV_SM_VALID
    BEQ      @done
@keep:                              ; this frame's $FD/$FC on 16 bits, for the next report
    LDA      CAMERA_X
    SEC
    SBC      $FD                    ; the camera's lead on $FD (signed, small)
    STA      WV_T1
    LDA      CAMERA_X
    SEC
    SBC      WV_T1
    STA      WV_SM_XL
    LDA      CAMERA_X_PAGE
    SBC      #$00
    BIT      WV_T1
    BPL      :+
    CLC
    ADC      #$01
:   STA      WV_SM_XH
    LDA      $6C
    STA      WV_SM_F
    LDA      $51
    STA      WV_SM_YL
    LDA      $52
    STA      WV_SM_YH
    LDA      #$01
    STA      WV_SM_VALID
@done:
    LDA      $FC
    STA      $03DB
    RTS

; Level select (the component level_select): the information screen's last state (bank 3
; $AA64, in place of LDA $31 / AND #$0C, its test of Up and Down newly pressed). Select newly
; pressed ($31 bit 5; the screen has no use for it) starts the next area (1-6, then 1 again) the
; way the game's continue does ($CD70-$CD94): $48 and $5D the area, the Technodrome (5) a side
; view of its own ($5C 1, $5D 0), the information screen shut and the area's start ($34 2). The
; turtles keep their health.
wide_level:
    SKIP     1
    DEBT     1                      ; the JSR (6) for LDA zp / AND # (5)
    LDA      $31
    AND      #$20
    BEQ      @game
    LDA      $48
    CLC
    ADC      #$01
    CMP      #$06
    BCC      :+
    LDA      #$00
:   STA      $48
    STA      $5D
    LDX      #$00
    CMP      #$05
    BNE      :+
    INX
    LDA      #$00
    STA      $5D
:   STX      $5C
    LDA      #$00
    STA      $35
    STA      $D0
    LDA      #$02
    STA      PLAY_STATE
    PLA                             ; out of the screen's handler, back to the NMI
    PLA
    RTS
@game:
    LDA      $31
    AND      #$0C
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Teenage Mutant Ninja Turtles (USA) widescreen hack pack.

Usage: python -I tools/build.py <Teenage Mutant Ninja Turtles (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-ROM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/tmnt.rs), drawn by the game's own column routines.
"""

NAME = 'Teenage Mutant Ninja Turtles (USA) widescreen'
SOURCE_CRC = 0xEE921D8E         # Teenage Mutant Ninja Turtles (USA), data without the header
# The builds: (name, region, European code). The European builds (Europe, its Virtual Console,
# Italy) have the USA's code with the fixed bank's code moved from $C460 (29 bytes, 31 from
# $E300): their places come from EUROPE_PLACE, the hooks' bytes that hold a moved address from
# EUROPE_BYTES, and the pack is assembled with -D EUROPE.
BUILDS = {
    0xEE921D8E: (NAME, 'ntsc', False),
    0x00AD1189: ('Teenage Mutant Hero Turtles (Europe) widescreen', 'pal', True),
    0x80107F84: ('Teenage Mutant Hero Turtles (Europe) (Virtual Console) widescreen', 'pal', True),
    0x6F27300B: ('Teenage Mutant Ninja Turtles (Italy) widescreen', 'pal', True),
    0x64A02715: ('Gekikame Ninja Den (Japan) widescreen', 'ntsc', 'japan'),
    0xAAE9E72F: ('Gekikame Ninja Den (Japan) (Virtual Console) widescreen', 'ntsc', 'japan'),
}
EUROPE = False
JAPAN = False

# Gekikame Ninja Den (Japan, and its Virtual Console, 11 bytes apart, none of them a place of the
# pack): the USA's code moved by pieces, per bank (start, shift) from the first byte moved. Its
# places come from japan_place, the bytes a hook replaces read from the build itself at that place,
# every byte that differs from the USA's checked to be an operand's that holds a moved address;
# the pack is assembled with -D JAPAN.
JAPAN_SHIFTS = {
    7: [(0xC000, 0), (0xC6C0, 1), (0xCA40, 31), (0xF480, 14), (0xFC80, 17), (0xFEE0, 0)],
    6: [(0x8000, 0), (0x84C0, 4)],
    5: [(0x8000, 0), (0xB6E0, -24)],
    4: [(0x8000, 0)],
    3: [(0x8000, 0)],
}


def japan_address(bank, address):
    shift = 0
    for start, s in JAPAN_SHIFTS[bank]:
        if address >= start:
            shift = s
    return address + shift


def japan_place(place):
    """A USA place in Gekikame Ninja Den."""
    if isinstance(place, tuple):
        return place[0], japan_address(*place)
    return japan_address(7, place)


def japan_same(usa, moved, place):
    """Asserts that `moved` (Gekikame Ninja Den's bytes at `place`) is `usa` (the USA's), but for
    the absolute operands that hold a moved address."""
    hook_bank = place[0] if isinstance(place, tuple) else 7
    for i, (u, j) in enumerate(zip(usa, moved)):
        if u == j:
            continue

        def relocated(lo):
            if lo < 0 or lo + 1 >= len(usa):
                return False
            ua, ja = usa[lo] | usa[lo + 1] << 8, moved[lo] | moved[lo + 1] << 8
            return ua >= 0x8000 and japan_address(7 if ua >= 0xC000 else hook_bank, ua) == ja
        # the byte of an absolute operand (its low or its high byte) that holds a moved address
        assert relocated(i) or relocated(i - 1), f'{place}: byte {i}: {usa.hex()} / {moved.hex()}'


def europe_place(place):
    """A USA place in the European builds."""
    if isinstance(place, tuple) or place < 0xC460 or place >= 0xFFD8:
        return place
    return place + (29 if place < 0xE300 else 31)


EUROPE_BYTES = {
    0xC001: 'a9 02 20 c4 ce',
    0xC3F3: '20 a0 f4',
    (5, 0x801D): '20 80 f1',
    (5, 0x8020): '20 32 80 20 49 80 20 22 ef',
    0xCC60: '20 5f d0',
    0xCC6C: '4c 5f d0',
    0xCC8A: '20 5f d0',
    (5, 0xBEA5): '18 bd 80 04 79 ba be 85 00 18 bd 60 04 79 bb be 85 01 4c e4 c7',
    (6, 0xBD58): '85 00 20 e4 c7',
    (6, 0xBB3E): 'bd 80 04 85 00 bd 60 04 85 01 20 e4 c7',
    (4, 0xB6F8): 'b9 80 04 85 00 b9 60 04 85 01 20 e4 c7',
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (bank, address) of a switchable one.
HOOKS = [
    # The reset vector: the reset goes through the hack's code first (the margin asked for once;
    # no code of the widescreen runs each frame without its options, and the reset's two waits for
    # the PPU end on the game's own cycle).
    (0xFFFC, 'd8 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The enemies in the margins, a component of their own (applied only with the option
# margin_enemies on: with it off no code of the pack runs in a frame, and the random number the
# main loop stirs between NMIs, $45, stays the original's).
ENEMY_HOOKS = [
    # The NMI's last call (JSR $C413, the scroll copy): the frame's settings.
    (0xC3FF, '20 13 c4', lambda s: jsr(s['wide_nmi'])),
    # The sprite build's start (LDA #$02 / JSR $CEA7): the sprite page declared.
    (0xC001, 'a9 02 20 a7 ce', lambda s: jsr(s['wide_spr_start'])),
    # A sprite's x from its object's x and its offset, clipped at the screen's edges.
    (0xC151, 'a5 03 30 29 a5 17 30 1e 18 65 03 9d 03 02',
     lambda s: jsr(s['wide_sx']) + branch(0xB0, 0xC154, 0xC170) + jmp(0xC15F)),
    # One object's sprites (JSR $C0C3 in the build's loop): an object of a margin drawn held.
    (0xC056, '20 c3 c0', lambda s: jsr(s['wide_one'])),
    # The sprite build's objects done (JSR $C1C6): the pictures drawn.
    (0xC06D, '20 c6 c1', lambda s: jsr(s['wide_pics'])),
    # The game's search of a free slot (STA $00 / INC $00): a margin object's slot taken when
    # every one is.
    (0xEED7, '85 00 e6 00', lambda s: jsr(s['wide_find'])),
    # An object's slot cleared: its high byte of x with it.
    (0xEF48, 'a9 00 9d 00 04', lambda s: jsr(s['wide_clear'])),
    # An object's terrain at its x + A, y + Y: from the terrain port for one in a margin.
    (0xF072, '84 01 85 00 bd 80 04 18 65 00 85 00', lambda s: jmp(s['wide_terrain'])),
    # A thrown weapon's own test of the screen's edges (x + 10 < 17): out by the objects' margin.
    (0xFD7B, 'bd 80 04 18 69 0a c9 11', lambda s: jsr(s['wide_shot'])),
    # The game's other terrain reads at an object's x and y: from the port for one in a margin.
    ((5, 0xBEA5), '18 bd 80 04 79 ba be 85 00 18 bd 60 04 79 bb be 85 01 4c c7 c7',
     lambda s: jmp(s['wide_terr5'])),
    ((6, 0xBD58), '85 00 20 c7 c7', lambda s: jsr(s['wide_terr6'])),
    ((6, 0xBB3E), 'bd 80 04 85 00 bd 60 04 85 01 20 c7 c7', lambda s: jsr(s['wide_terrbb'])),
    ((4, 0xB6F8), 'b9 80 04 85 00 b9 60 04 85 01 20 c7 c7', lambda s: jsr(s['wide_terr4'])),
    # |x - the player's x|, on 16 bits.
    (0xF046, 'bd 80 04 38 ed 80 04', lambda s: jmp(s['wide_dx'])),
    # The enemy list's read-ahead column (the camera plus $F8 or 7), out by the objects' margin
    # in the wide pass.
    (0xF0B2, 'a5 4f 18 65 04 85 ac a5 50 69 00 85 00', lambda s: jsr(s['wide_edge'])),
    # Bank 5, the objects' loop's start (LDA $27 / CMP #$02): the pictures moved.
    ((5, 0x8001), 'a5 27 c9 02', lambda s: jsr(s['wide_loop'])),
    # Bank 5, the objects' loop: the camera's motion taken off an object's x, on 16 bits.
    ((5, 0x801D), '20 61 f1', lambda s: jsr(s['wide_cam'])),
    # Its handler, animation and motion, skipped while asleep.
    ((5, 0x8020), '20 32 80 20 49 80 20 03 ef', lambda s: jsr(s['wide_act'])),
    # Its band's call (JSR $8077): the hold of an object of a margin ended after it.
    ((5, 0x8029), '20 77 80', lambda s: jsr(s['wide_tail'])),
    # Its band: removed past [4, 252) across, out by the objects' margin.
    ((5, 0x80B1), 'bd 80 04 d9 f9 80 90 18 d9 fa 80 b0 13',
     lambda s: jsr(s['wide_band']) + branch(0xB0, 0x80B4, 0x80D1) + jmp(0x80BE)),
    # Bank 5, the enemies' handlers: their x against the turtle's, on 16 bits.
] + [((5, a), 'cd 80 04', lambda s: jsr(s['wide_cmp']))
     for a in (0x89DF, 0xAB18, 0xABAF, 0xAC2E, 0xAC8E, 0xB277, 0xBE20, 0xBE6B, 0xBF7D)] + [
    ((5, 0x8379), 'ed 80 04', lambda s: jsr(s['wide_sbc'])),
    ((5, 0x83A2), 'ed 80 04', lambda s: jsr(s['wide_sbc'])),
    # Bank 6, the side view's enemy list: a wide pass before the game's own.
    ((6, 0x810B), '20 4a 86', lambda s: jsr(s['wide_scan'])),
    # Bank 6, the overworld's lists: the same wide pass when scrolling across.
    ((6, 0x80FD), '4c 17 84', lambda s: jmp(s['wide_ow'])),
    # An entry that would change the group of enemies (and their CHR bank) is the game's.
    ((6, 0x816A), 'ad 04 06', lambda s: jsr(s['wide_kind'])),
    ((6, 0x81C7), 'cd 14 06', lambda s: jsr(s['wide_group'])),
    # A spawn's x: at the read-ahead column, on 16 bits; the wide pass records its entries.
    ((6, 0x8237), 'a5 ac 38 e5 4f 9d 80 04', lambda s: jsr(s['wide_spx'])),
    # The overworld's area start: an entry placed at its own x after the spawn.
    ((6, 0x8634), 'a4 1a b1 42 9d 80 04', lambda s: jsr(s['wide_place'])),
    # A spawn's facing, from its side of the screen.
    ((6, 0x829A), 'bd 80 04 10 02 a0 c3', lambda s: jsr(s['wide_face'])),
    # The collision boxes' overlap: objects of another 256-pixel page never touch.
    ((6, 0x9AD3), 'bd 40 04', lambda s: jsr(s['wide_hit'])),
]
# The game's code the hack relies on: (place, length).
CHECKS = [
    (0xFFD8, 0x08), (0xC310, 0x40), (0xC413, 0x03), (0xC7C7, 0x03), (0xC0C3, 0x03), (0xC1C6, 0x03), (0xEEDB, 0x0E), (0xCEA7, 0x03), (0xC15F, 0x03), (0xC170, 0x03), (0xF161, 0x18),
    (0xEF03, 0x1E), ((6, 0x9AD8), 0x36), ((5, 0x8032), 0x03), ((5, 0x8049), 0x03), ((5, 0x80BE), 0x03),
    ((5, 0x80D1), 0x03), ((5, 0x80F9), 0x08), ((6, 0x864A), 0x03), ((6, 0x810E), 0x04), ((6, 0x8417), 0x0C),
]
# The aids: (component, label, label_fr, hooks).
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', ENEMY_HOOKS)
AIDS = [
    ENEMIES,
    # Invincible: the three subtractions from the turtle's health made 0: an enemy's touch or
    # shot (bank 6 $98DB SBC $00, the damage of the enemy's kind from $8B01), the hurting tiles
    # and the river's weeds (bank 4 $9A5C SBC #$10), the overworld's hazards (bank 4 $A5D4,
    # LDA #$10). The falls and the time limits that end a turtle at once are kept.
    ('invincible', 'Invincible (falls still kill)', 'Invincible (les chutes tuent toujours)', [
        ((6, 0x98DB), 'e5 00', 'e9 00'),
        ((4, 0x9A5C), 'e9 10', 'e9 00'),
        ((4, 0xA5D4), 'a9 10', 'a9 00'),
    ]),
    # No slowdown: the NMI's call JSR $F481.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC3F3, '20 81 f4', lambda s: jsr(s['wide_clock'])),
        # The play's work before its sprite-0 wait held ($CC4A), the wait's calls ending the hold.
        (0xCC4A, 'a5 1e 29 01', lambda s: jsr(s['wide_ns_on'])),
        (0xCC60, '20 42 d0', lambda s: jsr(s['wide_ns_off'])),
        (0xCC6C, '4c 42 d0', lambda s: jmp(s['wide_ns_off'])),
        (0xCC8A, '20 42 d0', lambda s: jsr(s['wide_ns_off'])),
    ]),
    # Smooth scrolling: the NMI's scroll copy (LDA $FC / STA $03DB).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xC44C, 'a5 fc 8d db 03', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the information screen's test of Up and Down (bank 3 $AA64).
    ('level_select', 'Level select (Start, then Select: next area)',
     'Choix du niveau (Start, puis Select : zone suivante)', [
        ((3, 0xAA64), 'a5 31 29 0c', lambda s: jsr(s['wide_level'])),
    ]),
]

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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + (['EUROPE'] if EUROPE else []) + (['JAPAN'] if JAPAN else [])
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        if JAPAN:
            usa = bytes.fromhex(original)
            address = japan_place(address)
            at = offset_of(address)
            moved = data[at:at + len(usa)]
            japan_same(usa, moved, address)
            original = moved.hex()
        if EUROPE:
            original = EUROPE_BYTES.get(address, original)
            address = europe_place(address)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(japan_place(address) if JAPAN else europe_place(address) if EUROPE else address), length)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
    # Savestates: a state made without the hack goes on with it; one made with it is not offered
    # without it: its objects of the margins sit in the game's slots (asleep ones too, with
    # margin_freeze_slotless off), their high bytes in the extension's RAM, and the game alone
    # would draw them at their 8-bit x on the screen and wake them there.
    result.states(to_off=False, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global NAME, REGION, EUROPE, JAPAN
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of TMNT'
    NAME, REGION, EUROPE = BUILDS[crc]
    JAPAN = EUROPE == 'japan'
    EUROPE = EUROPE is True
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
