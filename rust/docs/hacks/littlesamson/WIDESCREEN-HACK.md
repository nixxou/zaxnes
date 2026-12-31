# Little Samson (USA): the widescreen hack

This document describes completely the modification of *Little Samson (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `littlesamsonwide/disasm/zaxnes-local` (`SOURCE.txt`: made
from the ROM by its own disassembler and rebuilt byte for byte; its `HANDOFF.md` and `ram.inc`
are first notes, partly wrong: this section 2 wins where they differ). The banks mapped at `$A000`
are disassembled at `$8000` (their labels are off by `$2000`); the code they leave as data was
read from the ROM's bytes with a 6502 disassembler, at the addresses this document gives.

Every option of the list is here, for the three builds: *Little Samson (USA)*, *Little Samson
(Europe)* and *Seirei Densetsu Lickle (Japan)* (A12, section 3, "The other builds").

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Little Samson (USA)*, MMC3, 256 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `B5E392E2` |
| Pack | `littlesamson-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Other builds | *Little Samson (Europe)*, CRC-32 `5B5AB1F8`: `littlesamson-europe-widescreen.zxpk` (PAL); *Seirei Densetsu Lickle (Japan)*, CRC-32 `0D3482D7`: `littlesamson-japan-widescreen.zxpk` (NTSC) |
| Changes | new code in the zone fantome (`$2000`-`$3FFF`; the extension's registers and RAM at `$5000`-`$5FFF`), hooks in the fixed banks and in banks 14 and 18 (and the heroes' banks for invincible); nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: the last two 8 KiB banks fixed at `$C000`/`$E000`. The reset is at `$E000`
  (`SEI` / `CLD`, then waits for the PPU at `$E010`).
- **The frame.** The logic runs in the main loop: the play loop `$E214`-`$E30D` (the boss stages'
  own loop `$E371`-`$E429`) maps bank 18 at `$8000` and 19 at `$A000` for the objects
  (`JSR $8000`, `$E2D1`), reads the stage's list ahead (`JSR $9003`, `$E2D9`), builds the sprites
  (`JSR $E654`) and waits for the NMI at `$E6FD` (`$E701`: `LDA $12 / BNE`, the idle loop). The NMI
  (`$E0BE`) does the sprites' DMA from `$0200` and the scroll only when the loop waits (`$12`
  set); otherwise its short path `$E170`.
- **The camera.** Across `$2F:$2E` (screen, pixels), fraction `$2D`; down `$33:$32` (screens of
  240), fraction `$31`; `$4D` the camera's move this frame in whole pixels, signed (`$ECBC`).
  `$0103` bit 0 set: a stage scrolling down (horizontal mirroring). The pad: held `$25`, new
  presses `$29` (A `$80`, B `$40`, Select `$20`, Start `$10`).
- **The world.** One map of 32 x 31 screens at `$FA50` (fixed bank), `$FA50 + 32 x row + column`;
  the stages are runs of screens in it closed by walls (`$FB`-`$FF`, `$ED19`: the camera stops
  there; `$FD` leads to the stage's next area, `$EABD`). A screen's layout: 64 bytes of 8 x 8
  blocks of 32 x 32 pixels in bank 0 or 1; its set `$F818 + screen`; a block's four metatiles in
  bank `2 + (set >> 3 & 3)`, its attribute in bank 5 (`$EF63`, `$F308`). The stage `$3F` (0-`$22`
  the stages, `$23` up the story's screens, the map between the prologues, the title), its area
  `$0100` (headers of bank `$0F`, `$F66B`).
- **The objects.** 16 slots, `$0500,X` the flags (bit 7 active; bit 0: the game itself pages the
  object's x in `$0560`), `$0520` the kind, `$0640` y, `$0660` x: **8 bits, on the screen**.
  Slots 0-3 are the heroes' attacks (Samson's bells, Kikira's fire, Gamm's punches, K.O.'s bombs:
  bank 14 `$83F5` tests only them against the enemies), 4-15 everything else (the spawns'
  search, `$9110`, `$8920`). Each frame bank 18's loop (`$8007`) moves each object with the scroll
  (`$85DE`: `x -= $4D`) and runs its script (`JSR $A001` at `$806F`, the kind's bank at `$A000`:
  16, 17, 13 or 11). The scroll and the moves (`$8805`, `$8829`) **remove an object as soon as its
  x crosses the screen's edge** (`$87B5`: free, its list entry free again).
- **The stage's list.** Entries of 4 bytes (page and flags, x, kind, y) at `($A8)` from `$AC`
  (`$9015`); each frame the camera moves, `$9028` makes the entry at the 8-pixel column passing the
  screen's edge, camera + `$F8` scrolling right (made at x `$F8`), + `$10` left (made at x 8), one a
  frame, unless made already (`$03C0`, 5 made). Entries with flags (bits 5-7) change the palette,
  the CHR bank or start a generator (`$915B`, `$917A`).
- **The generators.** `$AD` set by a list entry runs one of bank 18's timed spawners (`$8073`):
  walkers and fliers sent from the screen's edge (x `$F8` or `$08`: `$81B0`, `$82F9`, `$8319`,
  `$835E`, `$83DA`), capped by the game (`$81EB` counts its kind).
- **The sprites.** `$E654` builds them: bank 14 `$8000` draws each object (`$80B5`), each sprite at
  the object's x plus its offset, skipped when that crosses the screen's edge (`$81D1`-`$81DF`).
- **The collisions.** In the object draw: the player's touch (`$80BA`: `JSR $8201`, the box test
  `$84C9`, the damage `$8263`: `$0097,Y -= $0540,X`) and the attacks' hits (`$80C9`: `JSR $83F5`,
  the box test `$8496`); all on 8-bit screen x's. The terrain a script reads: `$FF21` -> `$C1D6`
  -> `$F7C2` (the world x of a screen x `$44`: `$2E + $44`, `$2F`), `$F7B2` with the status bar's
  split.
- **The heroes.** `$50` the hero (0 Samson, 1 Kikira, 2 Gamm, 3 K.O.), his code in bank 1A, 1B
  (Kikira and Gamm), 1C, or 0D on the fourth stage (`$E6BF`); his life `$0097,Y`, the lives `$91`.
  The hurting tiles cost life in each hero's bank (`$9AD4`, `$8E85`, `$9792`, `$974E`: `SBC $06`),
  Kikira's own `$9E5E` (`SBC #$10`); a fall below y `$E0` kills (bank 0E `$8594`). A death
  restarts the stage at `$E1D2` (`$E4C3`, the hero's tune `$50 + 2`).
- **The game's debug.** None found: no debug flags nor stage menu in the code; the password screen
  and the continue (`$E51A`, the story's progress per stage from the table `$E541`) are the game's
  only ways to a stage.

## 3. The hack

The core holds two vectors: the reset goes through `wide_boot` (the margin asked for and the zone
made timeless, 14 cycles more than the game's: two turns of its 7-cycle wait, which then ends on
the game's own cycle), the NMI through `wide_nmi` (the zone made timeless again after a state
from the original; the end of a loop, below, "The hack's own time"). Every option's code is a component applied only while its option is on; the
options 5-10 are parts of `margin_enemies`' component, their bits read by its code.

### The options

The pack's options, as the catalogue lists them (`builtin_patches.rs`, `LITTLESAMSON_USA_OPTIONS`,
the same for the three builds):

| Bit | Key | Label | Default |
|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins | on |
| 1 | `invincible` | Invincible (pits still kill) | off |
| 2 | `no_slowdown` | No slowdown | on |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) | off |
| 4 | `level_select` | Level select (Select in play: the next stage) | off |
| 5 | `margin_freeze` | Enemies asleep in the margins | off |
| 6 | `margin_freeze_tint` | Asleep enemies in grey | off |
| 7 | `samson_attacks_4_3` | Attacks limited to 4:3 (all four heroes) | off |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge | on |
| 9 | `margin_reserve` | Margin enemies leave room for the game's own | on |
| 10 | `margin_freeze_slotless` | Asleep enemies take no slot (pictures until they wake) | off |

Bits 5-10 act only with bit 0 on.

### The margins (A1)

The decoder `wide_decode/littlesamson.rs` reads the world map for the world column under each
margin column, the screens' layouts, blocks and attributes exactly as the column drawer `$EE2E`
does, up to the first wall on each side. A row is kept only when it shows the stage: 28 of its 32
visible columns with the attribute the decoder gives them, and the tiles of every column but those
of the row's most common metatile (a sky, a plain wall: they prove nothing) equal to the decoded
ones, two at most excepted, at least four of them compared (title, menus and text stay empty). The
story's screens and the map between the prologues (`$3F` from `$23`) sit in the map beside other
screens and keep empty margins. A stage scrolling down has nothing beside its column of screens in
the map (the cells there are the grid's filler): its margins stay empty, and its objects stay the
game's (below).

### Enemies in the margins (`margin_enemies`, bit 0)

The hack gives each slot a page (`WV_PG`: 1 right of the screen, `$FF` left), the high byte of a
16-bit x, so that an object lives on across the screen's edge within the objects' margin OM (the
host's, at most 192) plus 32, and is removed past it as the game removes it (`remove`, as `$87B5`):

- the scroll (`wide_scroll`, bank 18 `$85EB`) and the moves across (`wide_movex`, `$8833`) carry
  the page; the game's own paths for an object it pages itself and without a margin;
- the sprites (`wide_sprx`, bank 14 `$81D1`): a sprite on the screen is the game's; one in a
  margin is kept in hack RAM and written after all the screen's sprites (`wide_append`, the
  build's ends `$E68A`, `$E6BB`), so that the margins never push a screen sprite out of the page;
  the page's high bytes are kept per sprite page and cleared at each build (`wide_frame`, `$E654`);
- the scripts (`wide_ai`, `$806F`): an object in a margin runs its script put at x 128 of page 0,
  the player put at his place from it (clamped to 0-255), so that every distance and side the
  script works out on 8 bits is right (D22): within 127 pixels exactly, beyond as far away. The
  terrain it reads is shifted back to its place (`wide_terrain`, `$F7C2`, `$F7B2`), and its x and
  the x of anything it made are taken back to their 16-bit places afterwards;
- the collisions: the player's touch (`wide_touch`, `$80BA`; its distance across at `$84EB`,
  `wide_tdx`) and the attacks' hits (`wide_hits`, `$80C9`; their distance at `$84B7`, `wide_hitx`)
  of an object with a page take the 16-bit distance across (the player on page 0), so that an enemy
  half across the screen's edge, drawn on the screen, touches a player at x 0-8 (D22), and one a
  page away (256 pixels or more) never touches him: past 255 the touch's test leaves at once as the
  game's own far case (`$8507`, no touch); an asleep one never touches the player;
- the list (`wide_ahead`, `$902D`) is read twice: first at the wide edge (camera + `$F8` + OM, made
  at x `$F8` + OM; + `$10` - OM left), objects only (the palette, bank and generator entries wait
  for the game's own column, `wide_entry` `$9108`), then at the game's own column, which makes what
  the wide pass did not (a stage or area begun, a death's restart, the camera jumping, the slots
  short). At an entry the wide pass made (`WV_DONE`, `wide_match` `$90B8`) the game's own column
  does what the original does there, make it: an object still asleep from it is removed and a
  record holding it dropped, and the game makes the entry there with its own spawn (the object at
  the original's place, x `$F8` or 8, the making's cycles the original's); an enemy woken by a hit
  and still alive is left, and one killed in a margin is not made again, the original's making
  given back once (`make_cost`: the slot search, the spawn and the kind's descriptor, as the game's
  code takes them). The marks hold the list's generation, one more at each list begun
  (`wide_list_start` `$9015`), so that a list's start clears the marks one by one only once in 255;
  the hack's removal of an object (`remove`, past the band or given up) and a record dropped past
  the band clear its entry's mark with its `$03C0` state, so that the game's own column makes it
  again;
- any object made (`wide_newend`, `$9236`) takes the page of the object that made it (the new slot
  found from X, which the spawn's loop leaves 16 past it per byte of the kind's descriptor);
- the generators (`wide_gen`, `$8004`): each counts the objects of its kind before it sends another
  (`$81EB`, `$8099`, `$826B`, `$82A2`, `$83B9`); an object in a margin that the original does not
  have (`WV_GONE`: one gone from the screen into a margin, which the original removed, or one the
  wide pass made ahead; not one an edge spawn put there, nor what a margin object makes when its
  maker is the original's) is left out of the count (its kind hidden while they run, its slot still
  taken), so that a generator sends its objects when the original's does (the review's stage 6: a
  flier kept in the left margin held a generator's cap of two, the next fliers came at other times,
  one knocked the hero back where the original's does not, and he got 150 frames late);
- a boss's fight (`$40` bit 0, its arena closed at `$EAFB`; bit 5, the boss stages' loop): the
  pages and the margins kept, the wide pass and the edge spawns stopped, the game's own column
  alone making the list's entries (D33);
- a stage scrolling down keeps the game's objects: the map has nothing beside its screens (above);
- a script that leaves by popping its return (bank 13 `PLA` / `PLA` / `RTS` at `$AE45`, `$B427`,
  `$B467`, `$B48E`, the last bosses' deaths) returns to `$8072` past the shift's undoing: the
  shift is undone at the next object's script or at the frame's start (`virt_undo`, `WV_VIRT`).

### Enemies asleep (`margin_freeze`, bit 5) and their tint (`margin_freeze_tint`, bit 6)

An enemy the wide pass makes (past the game's place, x `$F8` or 8) sleeps (`WV_SLEEP`, its side):
its script is not run and it never touches the player, until the game's own column reaches its
entry, where the game makes the entry in its place as the original does (above); if the camera
stops short of that column, it wakes from x `$F0` down (`$10` up scrolling left). It moves with the
scroll and is removed past the band. An attack that hits it wakes it, the hit applied (its life,
its state or the attack changed by the game's test, `wide_hits`). With the tint its sprites are
greyed (`WIDE_SPRHI + 1`).

### The heroes' attacks (`samson_attacks_4_3`, bit 7)

On: slots 0-3 take no page, so the heroes' attacks are removed at the screen's edge and
unseen past it, as in the original, whichever hero throws them. Off (default): they fly on into the margins
(their own scripts run as above) and hit the enemies there, the hit test across taking the two
16-bit x's.

### Edge spawns (`margin_edge_spawns`, bit 8)

While the generators run (`wide_gen`, `$8004`), an object they put at the screen's edge (x `$F8`
or 8) is put at the wide view's edge instead (x `$F8` + OM, or 8 - OM), the same 8 pixels of
slack before the band as the game leaves it (D26); the generators' own caps hold, counting the
objects the original has (above). The review's stage 6 at margin 248: the first two fliers come
at the original's frames (127, 128), at x `$1B8` in place of `$F8`; from frame 301 the run
differs from the original's, the fliers coming from farther away and reaching the hero at other
times (section 4, the limits).

### Room for the game's spawns (`margin_reserve`, bit 9)

A margin's spawn leaves two enemy slots free for the game's own; when it cannot, it waits for the
game's own column, where it is made as in the original; when the game's own spawns leave fewer
than two free, a margin object (an asleep one first) is given up (`sweep`), its entry made again
at the game's own column. Off, neither. A test build with every margin spawn waiting
(`RES_KEEP=12`) makes the original's entries at the original's frames (section 4).

### Asleep enemies take no slot (`margin_freeze_slotless`, bit 10)

An asleep enemy gives its slot back at once: its picture (flags, animation, y, 16-bit x) is kept in
one of 8 records, its list entry left free (WV_DONE keeps the game's column from making it again;
the wide column does not while it is a record). Each frame the records move with the scroll, are
drawn by the game's own object draw in a free slot lent for the draw alone (`wide_objects`, the
draws `$E687`, `$E6B0`), dropped past the band, and dropped when the game's own column reaches
their entry, which the game then makes there as the original does (if the camera stops short of
that column, made by the game's spawn from x `$F0` down, `$10` up: `$910E`). An attack touching a
record while it is drawn (the attacks' test, `rec_touch`, without its hit) makes it into a slot the
next frame, where the game's own test then hits it. A record keeps its entry and a flag of use
(entry `$FF` kept).

### The aids

- **No slowdown** (`no_slowdown`, bit 2): overclock 255 at the NMI's test of the loop's wait
  (`$E0C6`).
- **The hack's own time** (always, whatever no_slowdown): the zone is timeless (`$5007` bit 6, set
  by `wide_boot` and each frame by `wide_frame`): while the CPU runs the zone's code the machine is
  held (the PPU and the APU still), so the hack's own work costs the game no time at all, and no
  overclock is asked. Each hook gives back the game's code it stands in for **instruction by
  instruction** (lot WAG-CORE2), so that an interrupt or a DMA meets the game's own instruction
  boundaries and cycles: the site's `JMP` (3) stands for the first cycles of the first instruction
  it replaces, whose rest is charged first (`$501E 0` when it ended there; a site's `JSR` stands
  for the game's own `JSR`); then each instruction of the original's path, a load, a compare, a
  branch or an `RTS` with `$501E n`, a store with `$5024` for its reads and `$5023` for its write,
  a read-modify-write with its two writes, a `JSR` with `$5024 3`, `$5024 $82`, `$501E 1` (the
  macro `CYCS`, its tokens `RD`, `WR`, `STO`, `RMW`, `JSRC`). Each path of a hook charges its own
  instructions (a branch taken or not, a page crossed: `wide_match`, `wide_sprx`, `wide_hitx`,
  `wide_tdx`, `wide_scroll`, `wide_movex`, `wide_atk`, the searches). Every site's first replaced
  instruction is at least as long as its `JMP` or `JSR`: the sites that took a `JSR` in place of a
  shorter instruction were made `JMP`s, back into the game past the replaced code (`$80B5` the
  object draw, `$81D2` the sprite's x, its `CLC` at `$81D1` left to the game, `$9015`, `$9120`,
  `$F7B2`, `$F7C2`, `$E0C6`, `$E214`, `$E371`), and no branch of the game lands inside a site's
  replaced bytes but on its first (`$90BD`'s `RTS` kept, every site scanned in the disassembly).
  The zone runs without its data (`$500B` bit 6 clear: 8 KiB of code at `$2000`-`$3FFF`; the
  extension's registers and RAM at `$5000`-`$5FFF`, where the board, MMC3, has nothing).
  Where an object of the screen goes into a margin, the original removed it: the scroll's crossing
  (`cross_scroll`: `BCS`/`BCC` not taken, the flags' test, `JSR $87B5`, `$87B5` and the two
  `RTS`) and the move's (its branch and `RTS`, then, when its caller is `$87F9` or `$87FF`, read
  from the stack, the caller's `BCS` taken, 3 at `$87FC`, 4 across a page at `$8802`, `$87B5` and
  its `RTS` to the caller's own caller, as the original returns) are charged, and after the
  scroll's the rest of that object's turn runs under the explicit hold (`$501F`): the original's
  `$8018 BPL` found it free and skipped it (`wide_obj` calls `$8015`, drops the hold after it and
  charges that skip, `LDA abs,X` / `BPL` taken / `RTS`). The original's making of an entry the
  game's own column does not make is charged once, its every instruction (`make_cost`, above:
  `$9107`-`$912B`, the slot search, `$912C` and the spawn `$91F8` with the descriptor's fields).
  The game's own code run for what the original does not have runs under the explicit hold, and
  the loop's own cycles over the empty slot the original has there are owed (a `$5020` debt: the
  machine held that many cycles once the zone is left): an object with a page, asleep, or gone
  into a margin (`WV_GONE`, kept when it comes back onto the screen, and given to what it makes:
  the original removed it), its turn in the object loop (`wide_obj` `$800E`) and its draw
  (`wide_draw` `$80B5`); the attacks' test of an attack with a page or gone into a margin (attacks
  4:3 off, `wide_atk` at `$83FB` in the loop `$83F5` over slots 3-0: the original's empty slot
  charged, `BPL` taken, `DEC zp`, `BPL` and the next `LDY zp`, or the last `BPL` and `RTS`); the
  wide pass of the list (`wide_ahead`); a record's draw and its bank switches. The game's scans of the slots read a held slot as the original's
  free one, at the original's cost: the spawn's two searches for a free slot (`$9112` lowest
  first, `$8923` highest first: `wide_srch_lo`, `wide_srch_hi`) find a held slot free, its object
  first moved into another free slot (all its 28 per-slot bytes and the hack's marks), or given up
  when there is none, so that the new object lands in the original's slot; the generators' counts
  (`wide_gen`) see an object the original does not have (gone into a margin, or asleep) without
  its flags' bit 7 (restored after them; one whose slot a generator takes is given up, its entry
  free again). A sound asked for by held work (fixed bank `$E7BD`, `wide_snd`) is dropped: the original never asks for it, and its sound would run the driver
  (bank 09) in the game's time. A free slot's page and gone mark are cleared each frame
  (`sweep`), as the attacks and some objects are freed and made again without the game's spawn.
  An NMI taken while the PC is in the zone counts its entry as game time (the core's own rule;
  the game has no IRQ). The game's
  wait for the NMI (`$E6FD`, `LDA #$01 / STA $12`) is left as it is, so that the NMI meets the loop
  on the original's cycle; the clearing of the sprite page's high bytes when a loop built no
  sprites (`wide_wait`: the story's screens, the menus, the transitions) is done at the NMI that
  found the loop waiting.
- **Smooth scrolling** (`smooth_scroll`, bit 3): the camera reported at the play loop's wait
  (`$E30A`) and in the boss stages' loop once its sprites are built (`$E40C`), the frame's scroll
  final: `$2F:$2E` and `$2D`; in a stage scrolling down, also `$33 x 240 + $32` and `$31`;
  nothing while the menus' scroll is shown (`$40` bits 5 and 7, the NMI's own test `$E11A`).
- **Invincible** (`invincible`, bit 1), bytes only: the touch of an enemy or its shot (bank 14
  `$8269`, `SBC $0540,X` made `SBC #$00`), the hurting tiles of each hero (banks 1A `$9AD4`, 1B
  `$8E85`, 1C `$9792`, 0D `$974E`: `SBC $06` made `SBC #$00`), Kikira's `$9E5E` (`SBC #$10` made
  `SBC #$00`): the life is never taken. The pits still kill (bank 0E `$8594`, below y `$E0`): the
  label says so.
- **Level select** (`level_select`, bit 4): Select (edge-detected from the held buttons `$25`) in
  play, where the game would open its heroes' menu (its gates `$E21A`-`$E242`), at the play
  loops' test of Start (`$E214`, `$E371`), starts the next stage (0-`$22` in turn, then 0) from its
  beginning the way the game restarts a stage after a death (the hero's tune, `$E1D2`). A press
waits up to a second for the gates (an attack still flying, the player in the air). Its
  story's progress `$A2` is the one the game's continue gives that stage (`$E541`); a prologue
  (stages 0-3) is played by its own hero (`$50`), a later stage with the four heroes in the party
  (`$A3`, as after the prologues). The lives and the life are kept.

### Not here, for this game

- **A true reserve of extra slots (A6).** An object's state spans 22 tables of 16 (`$0500`-`$06BF`,
  the spawn's own init writes `$0500`, `$0510`, ... per kind at `$91F8`): the fallback is the one
  REQUIREMENTS.md names, slots kept for the game's own (two), with the slotless records for the
  asleep ones.
- **Margins in the stages scrolling down.** The map has nothing beside a shaft or a tower (filler
  cells, never shown): no objects' margin there, the objects the game's. The boss stage `$16`
  scrolls down, so this rule alone keeps the margins out of it. (A crash met there once with pages,
  before the records' fixes of section 4, did not come back in the review's run with margins
  forced on through 3000 frames of its fight.)

### The other builds (A12)

The same source (`src/wide.s`, `tools/build.py`), built for each build's places, its role the
USA's (the same code at each place, the bytes there checked as for the USA):

- *Little Samson (Europe)* (PAL, `-D EUROPE`): banks 14 and 18 at the USA's places; the fixed
  bank's code moved, by 20 bytes from `$E1D2` on (`$E0C6`-`$E0CD` in place, the NMI's short path
  +7), the world map and the screens' sets at `$FA64` and `$F82C`; the hurting tiles of Samson at
  1A `$9AA4` and of K.O. at 1C `$9796`.
- *Seirei Densetsu Lickle (Japan)* (`-D JAPAN`): bank 18 the USA's but for the operands of the
  spawn's kind tables (`$91FB`, `$9200`: in bank 19, read the same way); the fixed bank's code
  moved by 9 bytes (`$E1xx`-`$E7xx`), 6 (`$F7xx`-`$FAxx`), 2 (`$E0C6`); the world map and sets
  at `$FA56` and `$F81E`; the hurting tiles of Kikira at 1B `$8E79` and `$9DF5`, of K.O. at 1C
  `$978C`.

The decoder is the USA's with each build's two table addresses (`wide_decode/littlesamson.rs`).

## 4. Checks

- **Parity.** Every option off at margin 0 against the game without the pack (`PATCH=0 OPTS=0`),
  6000 frames from power-on with the same inputs through the title, the intro and stage 0 (scrolls,
  hits, a death, an area change): RAM and nametables equal at 11 points, nothing pinned. The same
  at margin 128 with every option off (the decoder alone). With margin_enemies and its options on
  at margin 0 (`7E1`), 11 RAM dumps over 6000 frames: equal but bytes of the stack below the
  stack pointer (`$0100`-`$01FF`, 9 to 20 bytes: the zone's own pushes, never read by the game).
  The Europe and Japan builds the same: 0 bytes with every option off, the stack's bytes alone
  with `7E1`.
- **The frame's time, margin 0.** The CPU's arrival at the main loop's wait (`$E701`, the PPU's
  line and dot after the NMI) compared frame by frame with the original's, margin 0 and the
  options `7E1` (no_slowdown off): 6000 frames from power-on, the same dot on every frame, on the
  game and on the review's slowed game (`ls_slow14`, a 14 x 256 loop added to the play loop);
  from the review's stage states (stages 1, 4, 6, 9, 12, 16, 2000 frames each): the same dot on
  every frame after the first ones after the load (stage 1 46 frames, stage 9 10, the others 8:
  the review's states hold the round-2 pack's registers, not timeless, so the first NMI's own few
  instructions run in game time and the idle loop's phase takes a few frames to settle back); a
  state made by the original gives the same dot from its second frame (stage 9). At margin 128
  with `7E1` on the slowed game: the same dot on every frame up to 2071, then 70 frames of 6000
  a few cycles apart (the scans of the slots, above), the lag frames the same.
  The review's two `$AD` and `$19` checks (stages 4 and 6, 3000 frames): the same writes, at the
  same frames, with the same values (6 and 6, 6 and 5), the generators running at margin 0.
- **Lag.** The review's comparison (`lagrun`/`lagan`, 6000 frames from power-on, its inputs): the
  lag frames (`$11` unchanged) of the slowed games `ls_slow14` and `ls_slow16`: 572 and 1471 in
  the original; with the pack 572 and 1471 at margin 0 with every option off and with `7E1`, the
  same frames one for one (none only in one of them); 572 and 1471 at margins 128 and 248 with
  `7E1`, and at margin 248 with every option off, the camera equal to the original's on every
  frame.
- **The game's cycles (the review's `gd` counter: the CPU's dots outside the idle loop, frame by
  frame), round 4, the charges per instruction.** From power-on, 6000 frames, the review's inputs
  (`par.ps1`), against the original: margin 0 with `7E1`, and margin 128 with `7E1`, `21` and
  `221` (attacks 4:3 off): every frame equal, the camera and the life equal on every frame. The
  review's slowed games from power-on, margin 128 with `7E1`: `ls_slow14` 572 lag frames and 572,
  `ls_slow16` 1471 and 1471, none only in one; every frame equal but where a frame's last game
  instruction is a hook's site (the probe counts an instruction in the frame it starts in: the
  original's 4-cycle `LDA` against the site's 3-cycle `JMP`, its last cycle charged after the
  NMI): those come in pairs, 1 to 5 cycles one frame and as many back the next (`ls_slow16` 9
  pairs, margin 0 6). From the review's `ls_slow16` stage states (2000 frames, its inputs
  `cyc2.ps1`, margin 128): stage 12 every frame equal, lag 658 and 658; stage 9 equal but two
  such pairs, lag 867 and 867; stage 4 with `6E1` (edge spawns off) every frame equal, lag 970
  and 970; with `7E1` the run leaves the original's at frame 419 (an edge spawn, the limits),
  lag 785 against 970. A state made by the round-3 pack (the zone's data at `$3000`) runs: the
  NMI's vector turns the zone's data off (`wide_nmi`). Found on the way and fixed: a free slot
  kept the gone mark of the attack or object last in it (the attacks are made without the game's
  spawn), so a new attack of attacks 4:3 off ran held (frames 2300-2324 and 3000-3034, 819 cycles
  a frame fewer than the original); the slot search read a carry its charge had cleared and made
  no object (frame 1513 on); the move's crossing charged its caller's `BCS` at `$8802` 3 cycles
  where it takes 4 (across a page), and one test of it read the wrong flag; an object made by
  one the original does not have was not held; a sound started by held work ran the driver in
  game time (frames 3032-3042, up to 354 cycles a frame).
- **Edge spawns.** Stage 6 at margin 248, 1500 frames (the review's state `j3_ls_6`, `7E1`): the
  generator sends its first two fliers at the original's frames (117, 118), at x `$1B8` (page 1)
  in place of `$F8`; at frame 301 the original's hero stops (a flier reaches him, the camera held
  at `$139B` for two frames) where the pack's, its fliers coming from farther away, goes on: the
  runs differ from there (a group of eight made at 383 in the original, at 346 with the pack). With the option off,
  at `$F8`.
- **From round 2, not run again on this build** (the code they test unchanged since, but for the
  waking and the making at the game's own column, above): the checks from here to "Level select".
- **Objects made.** Stage 1, 900 frames: the list entries made are the same set with and without
  the margins (`$03C0`); with every margin spawn waiting (`RES_KEEP=12`)
  the original's entries at the original's frames (102, 124, 349, 410, 650, 704, 725).
- **Spawns.** Every call of the game's spawn (`$91F8`) over 6000 frames of stage 0 with every
  option on, in the three builds: the kind's descriptor read in bank 19 (`$A000`-`$BFFF`), the
  list entry one of the list's. (Two faults found this way and fixed: the records' loop counted from
  a stale index when a record was free, and the list's marks held 64 entries where the game's
  lists have up to 256; a record made at the frame's end now maps bank 19 at `$A000` as the
  read-ahead does, the list's entries having been able to map another.)
- **Given-up entries.** A test build giving up a margin object below 8 free slots
  (`SWEEP_KEEP=8`, `TEST_GIVELOG`), stage 1 at margin 248, reserve on, slotless off: 53 give-ups in
  3000 frames, every entry given up made again by the game's own column as the camera reached it
  (5 at 360, made at 660; `$C` at 1345, made at 1611; ...), those left at the end not yet reached;
  reserve off: no give-up.
- **The page's end.** A scene filled by the probe (12 objects copied in at frame 601, stage 1,
  margin 248, `TEST_APPENDLOG`): at frame 603 the game's objects reached its end of the page
  (`$1E` `$DC`) with 8 margins' sprites waiting, which the append held back; the append also stops
  at the page's wrap.
- **A popped script.** `WV_VIRT` poked to 1 and the kept player x to `$40` before a frame: the
  frame's start undid the shift (`$5B` `$80` -> `$40` by `virt_undo`, `WV_VIRT` 0) before any
  script ran.
- **Asleep enemies hit.** Attacks 4:3 off, slotless off: an asleep enemy put on an attack's path
  by the probe (its y, or its 16-bit place) is woken and hit in the same frame by Kikira's fire
  (stage 1, frame 945, life 4 -> 3), Samson's bell (stage 0, frame 233, life 1 -> 0) and K.O.'s
  bomb in the left margin (stage 3, frame 210, life 1 -> 0); slotless on: Kikira's fire touched
  3 records in 3000 frames, each made a slot the next frame. Gamm's punches are attacks of
  slots 0-3 like the others' (seen up to 74 pixels from him by the review), so the same paths
  hold them; none of them reached a margin in 3000 frames of his stage, so no asleep enemy was
  woken by one there.
- **The other builds.** Each pack applied with all its parts found; parity as above (6000 frames,
  0 bytes, nametables equal) for the Europe and Japan builds; the Japan build's objects (`$0500`
  -`$06FF`) equal to the USA's under the same inputs with the pack at margin 128, as their
  originals are; the Europe build's differ as its original's do (PAL); level select through
  stages 0-5 and the margins drawn in the three.
- **Margins.** Stages 0, 1, 4, 5 and 9 at margin 128 with the row check of attributes: the decoded
  columns continue the screen, the sky's rows (one metatile alone) kept when all 32 columns match;
  the walls' sides blank; the story's map screen blank.
- **Objects in the margins.** Stage 1: enemies made at the wide edge, asleep and greyed until x
  `$F8`, the left margin's enemies after the camera passed them; the heroes' attacks removed at
  the edge (on) or flying on into the margins (off).
- **Smooth scrolling.** `SMOOTHLOG`, stage 1: 433 moving frames, the camera reported equal to the
  picture's scroll on all of them (margin 128), 298 of 298 at margin 0; stage 0's shaft: the y
  reported `$33 x 240 + $32`.
- **Invincible.** Stage 1, 1200 frames into the enemies: Kikira's life 8 kept, 8 down to 2 without;
  a pit still kills.
- **Boss fights.** The map holds two arenas closed by its cell `$FB` (`$ED54`: the event 4,
  `$EAFB`), both in stages scrolling across: stage 3's (row 5, after screens `$22`-`$26`) and
  stage `$10`'s (row 14, after `$B9`-`$BB`); the other bosses are in the stages scrolling down.
  Each played through to the boss's death at margin 248 with every option on: stage 3 the arena
  closed at frame 1120, the boss dead by 1460, the story at 1800; stage `$10` closed at 2800, the
  boss dead by 3090; the objects' margin 192 through both fights, a slot kept on its page there,
  no crash.
- **Objects made (the review's test, `made.ps1`).** Stages 1, 4, 6, 9 and 12 at margins 128 and
  248 with `7E3` (every margin option, invincible on) against the game without the margins:
  every entry made, none extra, none late in stages 1, 9 and 12. Stage 6 (the review's state
  `j3_ls_6`): entry 2 comes 115 frames late (518 to 633) at margins 128 and 248, entry 5 52 frames
  late (970 to 1022) at 248; with margin_edge_spawns off (`6E3`) none: the fliers sent from the
  wide edge reach the hero at other times (above), the run then differs. Stage 4's entries 2 and 4 come
  14 and 15 frames late (and 7, 9, `$A` 6 or 7 at margin 128): a walker the generator now sends
  from the wide edge (margin_edge_spawns) reaches the hero at another place and knocks him back
  once (frame 200); with that option off (`6E3`) none is late. Before this round, stage 1's
  entries came 150 frames late: an enemy a page away touched the hero (the touch's distance was
  8-bit, `$84EB`); stage 6's 150, a generator's count holding a flier kept in a margin. The
  review's pokes (its state `T2`, Kikira's life 6): an enemy held at x 384 or at x -136 at the
  hero's height through 120 frames takes no life (6 kept); at x 128 (on him) 6 to 2.
- **The hero-select screen.** The review's state `H25` at margins 128 and 248 with every option:
  at frames 11, 50 and 300 the margins hold no sprite (the cursor in the right margin is gone).
- **Level select.** Select from stage 1: stages 2, 3, 4, 5 in turn, each from its beginning with
  its hero; from the boss of stage `$16` to `$17`; a tour of every stage 1-`$22` with every option
  on at margin 128 without a hang; a tour of stages 0-`$0A` at margin 248, Select pressed every 900
  frames among attacks (A every 137 frames), each press taken.

### Limits

- **Edge spawns change the run.** An object a generator puts at the wide edge (x `$F8` + OM) in
  place of the screen's edge comes later to the hero than the original's: from there the game
  runs another way, and the pack can be faster or slower than the original (the review's stage 4
  on `ls_slow16`, `7E1`, margin 128: the run leaves the original's at frame 419, 990 lag frames
  against 970; stage 6 above). With margin_edge_spawns off the original's run is kept.
- **Sounds of what the original lacks.** A sound asked for by an object or an attack held in a
  margin is not played (the original never plays it); the same object's sounds play once the
  game has it (back on the screen, made by the game's own column).

### What is not checked

The owner's movies (none for this game); the slowed games (the review's own way to make the
original lag) cover stage 0 only, the other stages' lag being compared through the frame's time
at margin 0 (every stage the original never lags in); the Europe and Japan builds beyond parity,
stages 1-5 and 9; every stage's every entry against the original (stages 1, 4, 6, 9 and 12); the
last bosses' death code (`virt_undo` checked by the probe, not by reaching them); the game's
cycles frame by frame in the Europe and Japan builds at margin 128 (parity at margin 0 only); a
script's own search of the slots for an object (only the spawn's two searches and the generators'
counts read a held slot as free).

### A. `src/wide.s`

```asm
; Little Samson (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM). The zone without
; its data ($500B bit 6 clear: 8 KiB of code, $2000-$3FFF); the extension's registers and RAM at
; $5000-$5FFF (the board, MMC3, has nothing there). Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/littlesamson.rs): the stage's
; screens beside the camera's, from the game's world map.
;
; The game's logic runs in its main loop (bank 18 at $8000 for the objects, $E2C7); the loop
; waits for the NMI at $E701 (LDA $12 / BNE). The core holds the reset vector only: the margin
; asked for once. Every option's code is a component applied only while its option is on, so
; that with every option off no code of the hack runs in a frame.

EXT             = $5000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_CHARGE     = EXT + $01E    ; W: from the held zone, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code until cleared
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
WIDE_WCHG       = EXT + $023    ; W: as $501E, write cycles of the game's code
WIDE_GOON       = EXT + $024    ; W: as $501E, the instruction going on (bit 7: writes)
TIMELESS        = $40           ; $5007 bit 6: the zone's code runs with the machine held
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: samson_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (the second byte): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

; The game.
RESET_GO        = $E002         ; the reset after its SEI and CLD
.if .defined(EUROPE)
OAM_CLEAR       = $E6E9         ; Little Samson (Europe): moved
NMI_GO          = $E0BE
NMI_SHORT       = $E177
WAIT_NMI        = $E711
RESTART         = $E1E6
SOUND           = $E7D1
PROGRESS        = $E555
BANK_A000       = $E73F
SPRITE_BUILD    = $E668
TERRAIN_DONE    = $F7E3
NMI_CONT        = $E0CD         ; the NMI past its test of the loop's wait
LEVEL_BACK      = $E22C         ; the play loop past its test of Start
LEVEL_BACK_BOSS = $E389         ; the boss stages' loop past its own
.elseif .defined(JAPAN)
OAM_CLEAR       = $E6DE         ; Seirei Densetsu Lickle (Japan): moved
NMI_GO          = $E0C0
NMI_SHORT       = $E179
WAIT_NMI        = $E706
RESTART         = $E1DB
SOUND           = $E7C6
PROGRESS        = $E54A
BANK_A000       = $E734
SPRITE_BUILD    = $E65D
TERRAIN_DONE    = $F7D5
NMI_CONT        = $E0CF         ; the NMI past its test of the loop's wait
LEVEL_BACK      = $E221         ; the play loop past its test of Start
LEVEL_BACK_BOSS = $E37E         ; the boss stages' loop past its own
.else
OAM_CLEAR       = $E6D5         ; the sprite build's first call: every sprite hidden
NMI_GO          = $E0BE         ; the game's NMI (the vector's own value)
NMI_SHORT       = $E170         ; the NMI's short path (the main loop not waiting)
WAIT_NMI        = $E6FD         ; the main loop's wait for the NMI
RESTART         = $E1D2         ; a stage started from its beginning ($3F), as after a death
SOUND           = $E7BD         ; plays sound or tune A
PROGRESS        = $E541         ; per stage, the story's progress the continue gives it
BANK_A000       = $E72B         ; bank A at $A000 (its shadow $41)
SPRITE_BUILD    = $E654         ; the frame's sprites built (both play loops)
TERRAIN_DONE    = $F7CF         ; the terrain's read past the world x
NMI_CONT        = $E0CD         ; the NMI past its test of the loop's wait
LEVEL_BACK      = $E218         ; the play loop past its test of Start
LEVEL_BACK_BOSS = $E375         ; the boss stages' loop past its own
.endif
PLAYER_DRAW     = $A006         ; bank $1D: the player's sprites
CAMERA_X        = $2E           ; the camera across: pixels, the screen ($2F), the fraction ($2D)
CAMERA_SCREEN   = $2F
SCROLL          = $4D           ; the camera's move this frame, signed pixels
SCROLL_MODE     = $0103         ; bit 0: the stage scrolls down (horizontal mirroring)
PLAYER_X        = $5B           ; the player's x on the screen
OAM_NEXT        = $1F           ; the sprite build's next sprite (4 n)
OBJ_FLAGS       = $0500         ; per object slot 0-15 (0-3 the player's attacks, 4-15 the rest):
                                ; bit 7 active, bit 0 its x paged by the game ($0560)
OBJ_KIND        = $0520         ; its kind
OBJ_LIST        = $05F0         ; its list entry ($80 up: none)
OBJ_X           = $0660         ; its x on the screen (8 bits)
LIST_STATE      = $03C0         ; per list entry: 5 made, 0 to make

; The hack's RAM ($5200 up outside the zone).
WV_LO           = EXT + $200    ; scratch: a 16-bit x
WV_HI           = EXT + $201
WV_OM           = EXT + $202    ; the objects' margin of this frame (0: the original game)
WV_BAND         = EXT + $203    ; the removal band: OM + 32 on the right
WV_BANDL        = EXT + $204    ; and 256 - (OM + 32) on the left
WV_T            = EXT + $205    ; scratch
WV_OAMX         = EXT + $206    ; the sprite build's place, kept
WV_TINTF        = EXT + $207    ; the sprite being drawn is greyed
WV_NS           = EXT + $208    ; the margins' sprites kept for the end of the build (4 n)
WV_VIRT         = EXT + $209    ; 1 while a margin object's script runs (see wide_ai)
WV_DLO          = EXT + $20A    ; its shift: its x - 128
WV_DHI          = EXT + $20B
WV_P5B          = EXT + $20C    ; the player's x, kept
WV_SLOT         = EXT + $20D    ; the object whose script runs
WV_PASS         = EXT + $20E    ; the read-ahead's pass: 1 the wide column, 2 the game's own,
                                ; 0 alone, 3 a record made
WV_SPG          = EXT + $20F    ; the page of the spawn being made
WV_HITF         = EXT + $210    ; 1 while the attacks' hit test runs (its other slot in $B8)
WV_GEN          = EXT + $211    ; 1 while the generators run
WV_Y            = EXT + $212    ; scratch: Y kept
WV_FREE         = EXT + $213    ; scratch: the free enemy slots
WV_H0           = EXT + $218    ; an asleep object's life and state before the attacks' test
WV_H1           = EXT + $219
WV_BUILT        = EXT + $21B    ; 1: a frame of play built its sprites since the last wait
WV_LENDING      = EXT + $21E    ; 1 while a record is drawn in its lent slot
WV_PG           = EXT + $220    ; per slot: the x's high byte (0 the screen, 1 right, $FF left)
WV_SLEEP        = EXT + $230    ; per slot: asleep, made ahead on the right (1) or the left ($FF)
WV_WAS          = EXT + $240    ; per slot: active before a margin object's script
WV_GK           = EXT + $250    ; per slot: a paged object's kind, hidden while the generators run
WV_GM           = EXT + $260    ; per slot: its kind hidden
WV_GONE         = EXT + $280    ; per slot: in a margin where the original has no such object
WV_GX           = EXT + $270    ; the generators' X
WV_CL           = EXT + $271    ; a making's cycles (low, high)
WV_CH           = EXT + $272
WV_T2           = EXT + $273    ; the entry the making's cost is for
WV_Y2           = EXT + $274    ; the list's Y kept
WV_RL           = EXT + $275    ; a move's caller's return, low byte
WV_GPAR         = EXT + $276    ; a margin script's object's WV_GONE
WV_XH           = EXT + $277    ; 1: the scroll took the turn's object off the screen (held)
WV_AH           = EXT + $278    ; 1: a margin attack's test held
WV_RX           = EXT + $279    ; repack: X, Y, the held slot, the free slot, the count
WV_RY           = EXT + $27A
WV_RH           = EXT + $27B
WV_RF           = EXT + $27C
WV_RN           = EXT + $27D
WV_GL           = EXT + $290    ; per slot: a hidden object's list entry
WV_MC           = EXT + $27E    ; wide_match: the entry's LDA / BEQ taken, less the site's
WV_PAID         = EXT + $800    ; per list entry: the generation its making was given back in
WV_DONE         = EXT + $600    ; per list entry (256, as $03C0,X): made by the wide column when
                                ; it holds the list's generation (WV_LGEN; 0 never one)
WV_LGEN         = EXT + $21D    ; the list's generation, one more at each list begun
SPR_Y           = EXT + $400    ; the margins' sprites (40 of 4 bytes each, + 4 n)
SPR_N           = 40
SPR_HI          = EXT + $500    ; their high bytes and flags (+ 4 n, + 4 n + 1)

.ifndef OM_MAX
OM_MAX          = 192           ; the objects live within [-224, 480): one page each side
.endif
SLACK           = 32            ; the band past the objects' margin
.ifndef RES_KEEP
RES_KEEP        = 2             ; enemy slots a margin's spawn leaves free (a test build sets 12)
.endif
.ifndef SWEEP_KEEP
SWEEP_KEEP      = RES_KEEP      ; free slots below which a margin object is given up (a test build
.endif                          ; sets more, to force it)
; The CPU time. The zone's code runs held ($5007 bit 6): the machine (the PPU, the APU) stands
; still while the CPU runs it, from its first instruction to the game's code again. A hook site's
; own instructions (its JSR or JMP, what follows it there) run in the game's time: each path gives
; back the cycles of the game's code it stands in for, less the site's, by a charge ($501E: the
; machine runs them now) or, when the site takes more, a debt ($5020: the machine held as long
; once the zone is left). The game's own work for what the original does not have (the objects
; with a page or asleep, the wide pass of the list, the records' pictures) runs under the
; explicit hold ($501F), with a debt for the game's loop's own cycles over an empty slot's. The
; hack's own work so costs the game no time, and no overclock is asked for (no_slowdown asks 255).
WV_HOLD         = EXT + $21F    ; 1 while the explicit hold is on (no charge nor debt then)
WV_SORIG        = EXT + $2C0    ; the original's cycles of the sprite's path
WV_B41          = EXT + $2C1    ; the bank at $A000 kept around a record's spawn

; The game's instructions a hook stands in for, given back one by one when no hold is on, so that
; an interrupt is taken at the game's own boundaries (lot WAG-CORE2, WIDESCREEN-EXTENSION.md): the
; site's JMP (3) or JSR (6) stands for the first cycles of the first instruction replaced, its rest
; charged first ($501E 0 when it ended there). Tokens of CYCS, one per instruction (or part):
;   n         an instruction's last n cycles, all reads ($501E n: it ends)
;   RD + n    n read cycles of an instruction that goes on ($5024 n)
;   WR + n    n write cycles that end it ($5023 n)
;   STO + n   a store: n reads then its write (STA abs: STO + 3, STA abs,X: STO + 4)
;   RMW + n   a read-modify-write: n reads then its two writes (INC abs: RMW + 4)
;   JSRC      a JSR: 3 reads, 2 writes, 1 read
; CYCS changes A and the flags (not the carry), CYCSP keeps them; X and Y kept.
RD              = $100
WR              = $200
WRON            = $300
STO             = $400
RMW             = $500
JSRC            = $600
.macro CYC1 t
.if (t) = JSRC
    LDA      #$03
    JSR      chgon_a
    LDA      #$82
    JSR      chgon_a
    LDA      #$01
    JSR      charge_a
.elseif (t) >= RMW
    LDA      #((t) & $FF)
    JSR      chgon_a
    LDA      #$02
    JSR      chgw_a
.elseif (t) >= STO
    LDA      #((t) & $FF)
    JSR      chgon_a
    LDA      #$01
    JSR      chgw_a
.elseif (t) >= WRON
    LDA      #($80 | ((t) & $FF))
    JSR      chgon_a
.elseif (t) >= WR
    LDA      #((t) & $FF)
    JSR      chgw_a
.elseif (t) >= RD
    LDA      #((t) & $FF)
    JSR      chgon_a
.else
    LDA      #(t)
    JSR      charge_a
.endif
.endmacro
.macro CYCS t0, t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13, t14, t15
.ifnblank t0
    CYC1 t0
.endif
.ifnblank t1
    CYC1 t1
.endif
.ifnblank t2
    CYC1 t2
.endif
.ifnblank t3
    CYC1 t3
.endif
.ifnblank t4
    CYC1 t4
.endif
.ifnblank t5
    CYC1 t5
.endif
.ifnblank t6
    CYC1 t6
.endif
.ifnblank t7
    CYC1 t7
.endif
.ifnblank t8
    CYC1 t8
.endif
.ifnblank t9
    CYC1 t9
.endif
.ifnblank t10
    CYC1 t10
.endif
.ifnblank t11
    CYC1 t11
.endif
.ifnblank t12
    CYC1 t12
.endif
.ifnblank t13
    CYC1 t13
.endif
.ifnblank t14
    CYC1 t14
.endif
.ifnblank t15
    CYC1 t15
.endif
.endmacro
.macro CYCSP t0, t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13, t14, t15
    PHP
    PHA
    CYCS t0, t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, t13, t14, t15
    PLA
    PLP
.endmacro

; The cycles of the game's code given back, when no hold is on. A, X, Y and the flags kept.
.macro CHARGE n
    PHP
    PHA
    LDA      #(n)
    JSR      charge_a
    PLA
    PLP
.endmacro
; The same where A and the flags are not needed after it.
.macro CHG n
    LDA      #(n)
    JSR      charge_a
.endmacro
.macro DBT n
    LDA      #(n)
    JSR      debt_a
.endmacro
.macro DEBT n
    PHP
    PHA
    LDA      #(n)
    JSR      debt_a
    PLA
    PLP
.endmacro
; The hold around the game's code for what the original does not have (A changed; kept nested).
.macro HOLD_ON
    LDA      WV_HOLD
    PHA
    LDA      #$01
    STA      WV_HOLD
    STA      WIDE_HOLD
.endmacro
.macro HOLD_OFF
    PLA
    STA      WV_HOLD
    STA      WIDE_HOLD
.endmacro

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $E000): the game's SEI and CLD, the margin
; asked for, the zone made timeless, then the game's reset. Its waits for the PPU poll $2002
; every 7 cycles (BIT 4, BPL 3); this path takes 14 cycles more than the game's (the two loads and
; stores 12, a NOP 2; the jump runs held): two polls, the wait ends on the same cycle, and the game
; runs as without the hack from there.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    LDA      #TIMELESS
    STA      WIDE_LAYOUT
    JMP      RESET_GO

; The NMI's vector leads here (the zone runs held, so this costs no game time; the core counts an
; interrupt's entry taken in the zone as game time): the zone made timeless, then, the enemies in
; the margins on and the main loop waiting ($12), the end of a loop (wide_wait).
wide_nmi:
    PHA
    LDA      $5001                  ; a state of a pack built with the zone's data at $3000 ($500B
    CMP      #$01                   ; bit 6): $5001 is not the extension's version from the zone
    BEQ      :+                     ; then; the zone without its data from now on ($300B)
    LDA      #$80
    STA      $300B
:   LDA      WIDE_LAYOUT            ; timeless (a state from the original has the layout 0)
    ORA      #TIMELESS
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      $12
    BEQ      :+
    JSR      wide_wait
:   PLA
    JMP      NMI_GO

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies).
;
; The game keeps an object's x on 8 bits, on the screen ($0660): the scroll moves it (bank 18
; $85DE) and its moves ($8805, $8829) carry it; either removes it as soon as it crosses the
; screen's edge ($87B5), the stage's list making its objects at the column passing the screen's
; edge (bank 18 $9028: x $F8 scrolling right, $08 left). The hack gives each slot a page in its
; RAM (WV_PG: 1 right, $FF left), so that an object lives on across the edge, within the objects'
; margin OM plus 32: the scroll and the moves carry the page, the sprites of a margin are drawn
; there, the list's read-ahead makes the objects at the wide edge.

; The objects' margin of this frame, the band and the zone's layout, the high bytes of the sprite
; page cleared, the band swept (the sprite build's first call $E654, in place of JSR $E6D5).
wide_frame:
    LDA      WV_VIRT
    BEQ      :+
    JSR      virt_undo
:   LDA      WV_LGEN                ; a list's generation is never 0 (a state without the hack)
    BNE      :+
    INC      WV_LGEN
:   LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$20 | TIMELESS
    STA      WIDE_LAYOUT
    LDA      #$02                   ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_NS
    LDA      SCROLL_MODE            ; a stage scrolling down: no margins of its own (the decoder's
    LSR      A                      ; are empty there), the objects the game's
    LDA      #$00
    BCS      @om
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
    ADC      #SLACK
    STA      WV_BAND
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_BANDL
    JSR      sweep
    JSR      records_frame
    CYCS     0                      ; the site's JSR stands for the game's
    JMP      OAM_CLEAR

; A loop ended (the NMI found the main loop waiting, $12 set, the enemies in the margins on): a
; frame that built no sprites (the story's screens, the menus, the transitions) has its sprite
; page's high bytes cleared, so that no sprite keeps a margin's x there. From the NMI's vector,
; held: the game's own wait ($E6FD, LDA #$01 / STA $12) keeps its cycles, so the NMI comes at the
; same place as in the original.
wide_wait:
    LDA      WV_BUILT
    BNE      :+
    LDA      #$02
    STA      WIDE_PAGE
:   LDA      #$00
    STA      WV_BUILT
    RTS

; The band swept: an object past it (the host's margin made smaller), or any paged object with
; no objects' margin, removed; a free slot's page and its gone mark cleared (an attack or an object
; the game freed or made without its spawn, `$91F8`, keeps none); then two enemy slots kept free
; for the game's own objects, a margin object (an asleep one first) given up when they are short.
sweep:
    LDX      #$0F
@slot:
    LDA      OBJ_FLAGS,X
    BMI      :+
    LDA      #$00
    STA      WV_GONE,X
    STA      WV_PG,X
    BEQ      @next
:   LDA      WV_PG,X
    BEQ      @next
    STA      WV_HI
    LDA      OBJ_X,X
    STA      WV_LO
    LDA      WV_OM
    BEQ      @remove
    JSR      in_band
    BCS      @remove
    JMP      @next
@remove:
    JSR      remove
@next:
    DEX
    BPL      @slot
    LDA      WV_OM
    BEQ      @done
    LDA      WIDE_OPTIONS_HI        ; margin_reserve: the slots kept for the game's own
    AND      #OPT_RESERVE
    BEQ      @done
    JSR      free_slots
    CMP      #SWEEP_KEEP
    BCS      @done
    LDX      #$0F                   ; an asleep one
:   LDA      OBJ_FLAGS,X
    BPL      :+
    LDA      WV_SLEEP,X
    BNE      @give
:   DEX
    CPX      #$04
    BCS      :--
    LDX      #$0F                   ; any in a margin
:   LDA      OBJ_FLAGS,X
    BPL      :+
    LDA      WV_PG,X
    BNE      @give
:   DEX
    CPX      #$04
    BCS      :--
@done:
    RTS
@give:
.ifdef TEST_GIVELOG
    INC      EXT + $2F1             ; (a test build: the given-up entry, for the probe)
    LDA      OBJ_LIST,X
    STA      EXT + $2F0
.endif
    JMP      remove

; The free enemy slots (4-15), in A.
free_slots:
    LDY      #$00
    LDX      #$0F
:   LDA      OBJ_FLAGS,X
    BMI      :+
    INY
:   DEX
    CPX      #$04
    BCS      :--
    TYA
    RTS

; Is WV_HI:WV_LO within the band? Carry clear when it is.
in_band:
    LDA      WV_HI
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO
    CMP      WV_BANDL
    BCC      @out
@in:
    CLC
    RTS
@right:
    LDA      WV_LO
    CMP      WV_BAND
    BCC      @in
@out:
    SEC
    RTS

; Removes object X as the game does ($87B5): free, its list entry made again at its column (the
; wide pass's mark cleared: the game's own column makes it).
remove:
    LDA      #$00
    STA      OBJ_FLAGS,X
    STA      WV_PG,X
    STA      WV_SLEEP,X
    STA      WV_GONE,X
    LDY      OBJ_LIST,X
    BMI      :+
    STA      LIST_STATE,Y
    STA      WV_DONE,Y
:   RTS

; Does object X take a page? Z clear when it does: an objects' margin, not paged by the game
; itself, and not one of the player's attacks (slots 0-3) while they keep to 4:3.
paged:
    LDA      WV_OM
    BEQ      @no
    LDA      OBJ_FLAGS,X
    AND      #$01
    BNE      @no0
    CPX      #$04
    BCS      @yes
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @no0
@yes:
    LDA      #$01
    RTS
@no0:
    LDA      #$00
@no:
    RTS

; Sets object X's x to WV_HI:WV_LO when it is within the band (carry clear), else removes it
; (carry set).
set_x:
    JSR      in_band
    BCS      @out
    LDA      WV_LO
    STA      OBJ_X,X
    LDA      WV_HI                  ; gone from the screen into a margin: the original removed it
    BEQ      @store                 ; (kept if it comes back: the original has no such object)
    LDA      WV_PG,X
    BNE      @store
    LDA      #$01
    STA      WV_GONE,X
@store:
    LDA      WV_HI
    STA      WV_PG,X
    CLC
    RTS
@out:
    JSR      remove
    SEC
    RTS

; The scroll's move of object X (bank 18 $85EB, in place of LDA $4D / BEQ / BMI): its 16-bit x
; less the camera's move; the game's own path (back into its code) for an object it pages ($0560)
; or without a page. Each game instruction charged in turn (the site's JMP stands for LDA zp 3):
; BEQ taken across a page 4 (no move), or BEQ 2 / BMI 2 (right), BMI taken across 4 (left). An
; object on the screen: the original's path, its crossing included ($85F1-$85FA right, $8610-$861C
; left; cross_scroll).
wide_scroll:
    LDA      SCROLL
    BNE      :+
    CYCS     0, 4
    JMP      $862D
:   JSR      paged
    BNE      @wide
    LDA      SCROLL
    BMI      :+
    CYCS     0, 2, 2
    JMP      $85F1
:   CYCS     0, 2, 4
    LDA      SCROLL
    JMP      $8610
@wide:
    LDA      OBJ_X,X
    SEC
    SBC      SCROLL
    STA      WV_LO
    LDA      SCROLL
    BMI      :+
    LDA      WV_PG,X
    SBC      #$00
    JMP      @set
:   LDA      WV_PG,X
    SBC      #$FF
@set:
    STA      WV_HI
    LDA      WV_PG,X                ; a page: held (wide_obj), nothing charged
    BEQ      :+
    JMP      @x
:
    LDA      SCROLL
    BMI      @left
    CYCS     0, 2, 2, 4, 2, 3, STO + 4    ; LDA abs,X / SEC / SBC zp / STA abs,X
    LDA      WV_HI
    BNE      @cross
    CYCS     4, 6                   ; BCS taken across a page, RTS
    JMP      @x
@left:
    CYCS     0, 2, 4, 2, 2, 2, 2, 4, STO + 4  ; EOR / CLC / ADC # / CLC / ADC abs,X / STA abs,X
    LDA      WV_HI
    BNE      @cross
    CYCS     3, 6                   ; BCC taken, RTS
    JMP      @x
@cross:
    JSR      cross_scroll
@x:
    JMP      set_x

; An object of the screen the scroll carried into a margin: the original's crossing removed it
; there: BCS (BCC) not taken 2, LDA abs,X 4, AND # 2, BEQ taken 3 to $860C, its JSR $87B5 and
; $87B5 (LDA # 2, STA abs,X, LDY abs,X 4, BMI 2 and STA abs,Y, or BMI taken 3 without a list
; entry; RTS 6), RTS 6; the rest of the object's turn held (the original's $8018 finds it free).
cross_scroll:
    CYCS     2, 4, 2, 3, JSRC, 2, STO + 4, 4
    LDY      OBJ_LIST,X
    BMI      :+
    CYCS     2, STO + 4, 6, 6
    JMP      @hold
:   CYCS     3, 6, 6
@hold:
    LDA      WV_HOLD                ; the original's turn ends here (its flags clear, $8018):
    BNE      :+                     ; the rest of it held until wide_obj gives back the skip
    LDA      #$01
    STA      WV_XH
    STA      WV_HOLD
    STA      WIDE_HOLD
:   RTS

; An object's move across (bank 18 $8833, in place of LDA $9F00,Y; the fraction's carry live): its
; 16-bit x plus the move, carry set when it left the band (removed); the game's own (back to its
; BMI at $8836) without a page. An object on the screen moved here: the original's path charged
; instruction by instruction (the site's JMP stands for LDA abs,Y 4), its crossing included: right
; BMI 2, ADC abs,X 4, STA abs,X, BCS (2, taken 3), RTS 6; left BMI taken 3, ADC, STA, BCC (2: CLC
; 2, RTS; taken 3: SEC 2, RTS). Across, the callers $87F9 and $87FF removed it (BCS taken 3, $87B5)
; and returned to their own caller: the same here, the object kept in its margin; the one that
; jumps there ($87F3) leaves the carry to the script.
wide_movex:
    PHP
    JSR      paged
    BNE      :+
    JMP      @game
:
    PLP
    LDA      $9F00,Y
    BMI      :+
    ADC      OBJ_X,X
    STA      WV_LO
    LDA      WV_PG,X
    ADC      #$00
    JMP      @set
:   ADC      OBJ_X,X
    STA      WV_LO
    LDA      WV_PG,X
    ADC      #$FF
@set:
    STA      WV_HI
    LDA      WV_PG,X                ; a page: held (wide_obj), nothing charged
    BEQ      :+
    JMP      @keep
:
    LDA      $9F00,Y
    BMI      @left
    LDA      WV_HI
    BNE      :+
    CYCS     1, 2, 4, STO + 4, 2, 6
    JMP      @keep
:   CYCS     1, 2, 4, STO + 4, 3, 6
    JMP      @cross
@left:
    LDA      WV_HI
    BNE      :+
    CYCS     1, 3, 4, STO + 4, 2, 2, 6
    JMP      @keep
:   CYCS     1, 3, 4, STO + 4, 3, 2, 6
@cross:
    STX      WV_T
    TSX
    LDA      $0101,X                ; the move's caller's return
    STA      WV_RL
    LDA      $0102,X
    LDX      WV_T
    CMP      #$87
    BNE      :+
    LDA      #$FB
    BNE      @cmp
:   CMP      #$88
    BNE      @keep
    LDA      #$01
@cmp:
    CMP      WV_RL
    BNE      @keep
    LDY      #$03                   ; $87FC BCS taken 3, $8802 BCS taken across a page 4
    CMP      #$FB
    BEQ      :+
    INY
:   TYA
    JSR      charge_a
    JSR      set_x                  ; its caller's removal: $87B5, and its RTS
    CYCS     2, STO + 4, 4
    LDY      OBJ_LIST,X
    BMI      :+
    CYCS     2, STO + 4, 6
    JMP      :++
:   CYCS     3, 6
:   PLA                             ; back to the caller's own caller, as $87B5's RTS
    PLA
    LDA      #$00
    SEC
    RTS
@keep:
    JMP      set_x
@game:
    PLP
    LDA      $9F00,Y
    CYCSP    1
    JMP      $8836

; ---------------------------------------------------------------------------------------------
; The sprites. The object draw (bank 14 $80B5, the slot in $B9) puts each sprite at the object's
; x plus its offset and skips it when that crosses the screen's edge ($81D1). The hack takes the
; 16-bit x: a sprite on the screen is the game's, one in a margin of OM is kept in hack RAM and
; written after every sprite of the screen (the end of the build), so that the screen's sprites
; keep their places in the page; past it, it is skipped as the game skips one.

; A sprite's x (bank 14 $81D2, in place of ADC $B3 / STA $0203,X and the tests; the game's CLC
; before it): A the offset, X the place in the page; on to the game's $81E1 to keep the sprite,
; $81F1 to skip it.
wide_sprx:
    STA      WV_T
    CLC                             ; the original's path ($81D2-$81DF), kept in WV_SORIG: 0 kept
    ADC      $B3                    ; (BMI 2, BCC taken 3), 1 skipped past the right edge (BMI 2,
    LDA      #$00                   ; BCC 2, BCS taken 3), 2 kept (BMI taken 3, BCC 2), 3 skipped
    BIT      WV_T                   ; past the left (BMI taken 3, BCC taken 3)
    BMI      :+
    BCC      @orig
    LDA      #$01
    BNE      @orig
:   LDA      #$02
    BCS      @orig
    LDA      #$03
@orig:
    STA      WV_SORIG
    LDA      WV_OM
    BNE      @wide
    LDA      WV_T                   ; the game's
    CLC
    ADC      $B3
    STA      $0203,X
    LDA      WV_T
    BMI      :+
    BCC      @keep0                 ; past the right edge: skipped
    JMP      spr_skip
:   BCS      @keep0
    JMP      spr_skip
@keep0:
    JMP      spr_keep
@wide:
    STX      WV_OAMX
    LDX      $B9
    LDA      #$00
    STA      WV_TINTF
    LDA      WV_SLEEP,X
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINTF
:   LDA      WV_T
    CLC
    ADC      $B3
    STA      WV_LO
    LDA      #$00
    BIT      WV_T
    BPL      :+
    LDA      #$FF
:   ADC      WV_PG,X
    STA      WV_HI
    CPX      #$04                   ; the player's attacks while they keep to 4:3: the screen's
    BCS      :+                     ; only, as the game's
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BEQ      :+
    LDA      WV_HI
    BNE      @cull
:   LDX      WV_OAMX
    LDA      WV_HI
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @cull
    LDA      WV_LO                  ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCS      @keep
@cull:
    LDX      WV_OAMX
    JMP      spr_skip
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @cull
@keep:
    STY      WV_Y                   ; kept for the end of the build (Y the sprite's data, kept)
    LDY      WV_NS
    CPY      #SPR_N * 4
    BCS      @full
    LDY      WV_NS
    LDA      $0200,X
    STA      SPR_Y,Y
    LDA      $0201,X
    STA      SPR_Y + 1,Y
    LDA      $0202,X
    STA      SPR_Y + 2,Y
    LDA      WV_LO
    STA      SPR_Y + 3,Y
    LDA      WV_HI
    STA      SPR_HI,Y
    LDA      WV_TINTF
    STA      SPR_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_NS
@full:
    LDY      WV_Y
    JMP      spr_skip
@screen:
    LDA      WV_LO
    STA      $0203,X
    LDA      WV_TINTF
    BEQ      spr_keep
    STA      WIDE_SPRHI + 1,X
; The sprite's ends: the original's path given back instruction by instruction (the site's JMP
; for ADC zp 3; STA abs,X, LDA zp 3, its branches), on to the game's keep or skip.
spr_keep:
    JSR      spr_orig
    JMP      $81E1
spr_skip:
    JSR      spr_orig
    JMP      $81F1
spr_orig:
    CYCS     0, STO + 4, 3
    LDA      WV_SORIG
    BNE      :+
    CYCS     2, 3
    RTS
:   CMP      #$01
    BNE      :+
    CYCS     2, 2, 3
    RTS
:   CMP      #$02
    BNE      :+
    CYCS     3, 2
    RTS
:   CYCS     3, 3
    RTS

; The sound request (fixed bank $E7BD, in place of LDY $06FF): a request made by held work (an
; object or an attack the original does not have) is dropped, as the original never makes it; its
; sound would run the driver in the game's time. Cycles: LDY abs 4, the site's JMP 3.
wide_snd:
    LDY      WV_HOLD
    BNE      :+
    LDY      #$01
    STY      WIDE_CHARGE
    LDY      $06FF
    JMP      SOUND + 3
:   RTS

; A's cycles given back when no hold is on (A and the flags changed, X and Y kept).
charge_a:
    PHA
    LDA      WV_HOLD
    BNE      :+
    PLA
    STA      WIDE_CHARGE
    RTS
:   PLA
    RTS

; The same, an instruction going on ($5024: no interrupt after them; bit 7 write cycles).
chgon_a:
    PHA
    LDA      WV_HOLD
    BNE      :+
    PLA
    STA      WIDE_GOON
    RTS
:   PLA
    RTS

; The same, write cycles ending an instruction ($5023).
chgw_a:
    PHA
    LDA      WV_HOLD
    BNE      :+
    PLA
    STA      WIDE_WCHG
    RTS
:   PLA
    RTS

; A's cycles owed when no hold is on (the same).
debt_a:
    PHA
    LDA      WV_HOLD
    BNE      :+
    PLA
    STA      WIDE_DEBT
    RTS
:   PLA
    RTS

; The end of the build (in place of JMP $E6BE at $E68A, and after the player's sprites drawn last
; at $E6BB): the margins' sprites written after the screen's, as long as the page has room. At
; $E68A the zone's RTS stands in for the game's: JMP 3 and RTS 6, the site's JMP 3.
wide_append_end:
    CYCSP    0, 6
    JMP      wide_append
wide_last:
    CYCS     0                      ; the site's JSR stands for the game's
    JSR      PLAYER_DRAW
wide_append:
.ifdef TEST_APPENDLOG
    LDA      WV_NS                  ; (a test build: full pages met with margins' sprites waiting)
    BEQ      :+
    LDA      $1E
    CMP      #$FF
    BNE      :+
    INC      EXT + $2F2
:
.endif
    LDA      $1E                    ; the page full ($81FB): nothing more
    CMP      #$FF
    BEQ      @full
    LDX      OAM_NEXT
    LDY      #$00
@next:
    CPY      WV_NS
    BCS      @done
    CPX      $1E                    ; the game's end of the page ($81E7; 0: its wrap)
.ifdef TEST_APPENDLOG
    BNE      :+
    INC      EXT + $2F3
    JMP      @done
:
.else
    BEQ      @done
.endif
    LDA      SPR_Y,Y
    STA      $0200,X
    LDA      SPR_Y + 1,Y
    STA      $0201,X
    LDA      SPR_Y + 2,Y
    STA      $0202,X
    LDA      SPR_Y + 3,Y
    STA      $0203,X
    LDA      SPR_HI,Y
    STA      WIDE_SPRHI,X
    LDA      SPR_HI + 1,Y
    STA      WIDE_SPRHI + 1,X
    INY
    INY
    INY
    INY
    INX
    INX
    INX
    INX
    BEQ      @done                  ; the page's end: never wrapped over sprite 0
    JMP      @next
@done:
    STX      OAM_NEXT
@full:
    LDA      #$01
    STA      WV_BUILT
    RTS

; ---------------------------------------------------------------------------------------------
; The collisions. The object draw tests the player's touch (bank 14 $80BA, JSR $8201) and the
; attacks' hits (bank 14 $80C9, JSR $83F5) on 8-bit screen x's. An object in a margin or asleep
; never touches the player (the player is on the screen); the attacks' hit test across takes the
; two 16-bit x's (wide_hitx), so that an attack in a margin hits only what is there.

; The player's touch of object X (bank 14 $80BA, in place of JSR $8201): none by an asleep one;
; one with a page tested across on 16 bits (wide_tdx, WV_HITF 2: the player on page 0), so that
; an enemy half across the screen's edge touches the player there, and one a page away never.
wide_touch:
    LDA      WV_SLEEP,X
    BNE      @none
    LDA      WV_PG,X
    BNE      :+
    CYCS     0                      ; the site's JSR stands for the game's
    JMP      $8201
:   LDA      #$02
    STA      WV_HITF
    JSR      $8201
    LDA      #$00
    STA      WV_HITF
@none:
    RTS

; The player's touch's distance across (bank 14 $84EB, in place of LDA $B5 / SEC / SBC $0660,X /
; BCS / EOR / ADC / STA $01): for an object with a page, |the player's x (page 0) - its 16-bit x|,
; past a page far ($8507: SEC, no touch); the game's otherwise, charged per instruction (the
; site's JMP for LDA zp 3; SEC 2, SBC abs,X 4, BCS 2 or taken 3, EOR 2, ADC 2, STA zp).
wide_tdx:
    LDA      WV_HITF
    CMP      #$02
    BEQ      @wide
    LDA      $B5
    SEC
    SBC      OBJ_X,X
    BCS      :+
    CYCSP    0, 2, 4, 2, 2, 2, STO + 2
    EOR      #$FF
    ADC      #$01
    JMP      @store
:   CYCSP    0, 2, 4, 3, STO + 2
@store:
    STA      $01
    JMP      $84F9
@wide:
    LDA      $B5
    SEC
    SBC      OBJ_X,X
    STA      WV_LO
    LDA      #$00
    SBC      WV_PG,X
    BEQ      @near
    CMP      #$FF
    BNE      @far
    LDA      WV_LO
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    JMP      @store
@near:
    LDA      WV_LO
    JMP      @store
@far:
    JMP      $8507

; Object X's draw (bank 14 $80B5, in place of LDA $0510,X): on the screen the game's (the site's
; JMP for the first 3 cycles of LDA abs,X 4). One with a page or asleep, which the original does
; not have, is drawn under the hold, its loop's own cycles over an empty slot's (LDA / BPL taken
; 7; LDA / BPL / JSR / the site's JMP 15) owed: an asleep one an attack touches (the attacks' test without its hit,
; rec_touch) wakes, and the game's own test then hits it, now or once its script has made it
; hittable. A record's lent slot is drawn as it is (wide_objects holds it).
wide_draw:
    LDA      WV_LENDING
    BNE      @game
    LDA      WV_PG,X
    ORA      WV_SLEEP,X
    ORA      WV_GONE,X
    BNE      @margin
    CYCS     1
@game:
    LDA      $0510,X
    JMP      $80B8
@margin:
    HOLD_ON
    LDA      WV_SLEEP,X
    BEQ      @draw
    JSR      rec_touch
    BCS      @draw
.ifdef TEST_WAKELOG
    INC      EXT + $2F4
.endif
    LDA      #$00
    STA      WV_SLEEP,X
@draw:
    LDA      $0510,X
    JSR      $80B8
    HOLD_OFF
    DBT      8                      ; (A already changed; the carry kept)
    RTS

; The attacks' test, each attack slot (bank 14 $83FB, in place of LDA $0500,Y / BPL $8407): an
; attack with a page or gone into a margin (samson_attacks_4_3 off), which the original removed at
; the screen's edge, is tested under the hold, the original's empty slot given back (the site's
; JMP for LDA abs,Y's first 3 cycles; BPL taken 3, DEC zp, BPL taken 3 and the next LDY zp 3;
; the last: BPL 2 and RTS 6).
wide_atk:
    JSR      atk_drop
    LDA      WV_PG,Y
    ORA      WV_GONE,Y
    BNE      @margin
    LDA      OBJ_FLAGS,Y
    BMI      :+
    CYCS     1, 3                   ; empty: BPL taken
    JMP      $8407
:   CYCS     1, 2
    JMP      $8400
@margin:
    CPY      #$00
    BEQ      :+
    CYCS     1, 3, RMW + 3, 3, 3
    JMP      @hold
:   CYCS     1, 3, RMW + 3, 2, 6
@hold:
    LDA      WV_HOLD
    BNE      :+
    LDA      #$01
    STA      WV_AH
    STA      WV_HOLD
    STA      WIDE_HOLD
:
@test:
    LDA      OBJ_FLAGS,Y
    BMI      :+
    JMP      $8407
:   JMP      $8400

; The hold of a margin attack's test dropped (at the next slot's test, or after the loop).
atk_drop:
    LDA      WV_AH
    BEQ      :+
    LDA      #$00
    STA      WV_AH
    STA      WV_HOLD
    STA      WIDE_HOLD
:   RTS

; The attacks' hits on object X (bank 14 $80C9, in place of JSR $83F5), tested across on 16 bits.
; An asleep one hit wakes: its life, its state ($0510), its being or an attack changed by the test.
wide_hits:
    LDA      #$01
    STA      WV_HITF
    LDA      WV_SLEEP,X
    BNE      @asleep
    CYCS     0                      ; the site's JSR stands for the game's
    JSR      $83F5
    JSR      atk_drop
    LDA      #$00
    STA      WV_HITF
    RTS
@asleep:
    LDA      $0550,X
    STA      WV_H0
    LDA      $0510,X
    STA      WV_H1
    LDY      #$03
:   LDA      OBJ_FLAGS,Y
    STA      WV_WAS,Y
    DEY
    BPL      :-
    JSR      $83F5
    LDA      #$00
    STA      WV_HITF
    LDA      OBJ_FLAGS,X
    BPL      @wake
    LDA      $0550,X
    CMP      WV_H0
    BNE      @wake
    LDA      $0510,X
    CMP      WV_H1
    BNE      @wake
    LDY      #$03
:   LDA      OBJ_FLAGS,Y
    CMP      WV_WAS,Y
    BNE      @wake
    DEY
    BPL      :-
    RTS
@wake:
.ifdef TEST_WAKELOG
    INC      EXT + $2F4             ; (a test build: asleep objects woken by a hit)
.endif
    LDA      #$00
    STA      WV_SLEEP,X
    RTS

; The hit test's distance across (bank 14 $84B7, in place of LDA $B5 / SEC / SBC $0660,X / ...
; / CMP $B7 / BNE / CLC / RTS): in the attacks' test, |the attack's 16-bit x - object X's|
; against the boxes' width $B7 (carry clear: a hit); the game's otherwise. The original's path
; given back first, instruction by instruction, from the 8-bit values (the site's JMP for LDA zp
; 3; SEC 2, SBC abs,X 4, BCS taken 3, or BCS 2 / EOR 2 / ADC 2; CMP zp 3, BNE taken 3 / RTS 6, or
; BNE 2 / CLC 2 / RTS 6).
wide_hitx:
    LDA      $B5
    SEC
    SBC      OBJ_X,X
    BCS      :+
    CYCSP    0, 2, 4, 2, 2, 2
    EOR      #$FF
    ADC      #$01
    JMP      @c
:   CYCSP    0, 2, 4, 3
@c:
    CMP      $B7
    BNE      :+
    CYCS     3, 2, 2, 6
    JMP      @t
:   CYCS     3, 3, 6
@t:
    LDA      WV_HITF
    BEQ      @game
    LDA      #$00                   ; the other's page: the player's 0, an attack's its own
    LDY      WV_HITF
    CPY      #$02
    BEQ      :+
    LDY      $B8
    LDA      WV_PG,Y
:   STA      WV_T
    LDA      $B5
    SEC
    SBC      OBJ_X,X
    STA      WV_LO
    LDA      WV_T
    SBC      WV_PG,X
    BEQ      @low
    CMP      #$FF
    BNE      @far
    LDA      WV_LO
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    JMP      @cmp
@low:
    LDA      WV_LO
@cmp:
    CMP      $B7
    BNE      :+
    CLC
:   RTS
@far:
    SEC
    RTS
@game:
    LDA      $B5
    SEC
    SBC      OBJ_X,X
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   CMP      $B7
    BNE      :+
    CLC
:   RTS

; ---------------------------------------------------------------------------------------------
; The scripts. The object loop runs each object's script (bank 18 $806F, JSR $A001) with its
; 8-bit x, beside the player's ($5B), the terrain read at the screen's x (FF21 -> $F7C2). For an
; object in a margin, the script is run with the object put at x 128 and the player at his place
; from it (clamped to the screen): every distance and side the script works out is right within
; 127 pixels, and far beyond; the terrain reads are shifted back (wide_terrain), and after the
; script the object's x, and the x of any object it made, are taken back to their 16-bit places.
; An asleep enemy's script is not run until the game's own column reaches its entry (wide_match),
; or, the camera stopping short of it, until it is 8 pixels past the place the game makes its
; enemies at.

; An object's turn in the object loop (bank 18 $800E, in place of JSR $8015): on the screen the
; game's (the same JSR); one with a page or asleep, which the original does not have, under the
; hold, its loop's own cycles over an empty slot's owed (LDA abs,X 4 / BPL taken 3; LDA / BPL 2 /
; JSR 6).
wide_obj:
    LDA      WV_PG,X
    ORA      WV_SLEEP,X
    ORA      WV_GONE,X
    BNE      @held
    CYCS     0                      ; the site's JSR stands for the game's
    JSR      $8015
    LDA      WV_XH                  ; the scroll carried it into a margin: the rest of its turn
    BEQ      :+                     ; ran held, the original's skip of it given back ($8018 LDA
    LDA      #$00                   ; abs,X 4 / BPL taken 3 / RTS 6)
    STA      WV_XH
    STA      WV_HOLD
    STA      WIDE_HOLD
    CYCS     4, 3, 6
:   RTS
@held:
    HOLD_ON
    JSR      $8015
    HOLD_OFF
    DBT      5
    RTS

wide_ai:
    LDA      WV_VIRT                ; a script left by popping its return (bank 13 PLA / PLA / RTS,
    BEQ      :+                     ; the last bosses' deaths): its shift undone now
    TXA
    PHA
    JSR      virt_undo
    PLA
    TAX
:   LDA      WV_SLEEP,X
    BEQ      @awake
    BMI      @left
    LDA      WV_PG,X                ; made ahead on the right: woken where the original makes it,
    BNE      @sleep                 ; by the game's own column (wide_match), else from x $F0
    LDA      OBJ_X,X                ; down (the camera stopped short of the column)
    CMP      #$F1
    BCS      @sleep
    BCC      @wake
@left:
    LDA      WV_PG,X                ; on the left: the same, else from x $10 up
    BNE      @sleep
    LDA      OBJ_X,X
    CMP      #$10
    BCC      @sleep
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@awake:
    LDA      WV_PG,X
    BNE      @margin
    CYCS     0                      ; the site's JSR stands for the game's
    JMP      $A001
@sleep:
    RTS
@margin:
    STX      WV_SLOT
    LDA      OBJ_X,X                ; the shift: x - 128
    SEC
    SBC      #$80
    STA      WV_DLO
    LDA      WV_PG,X
    SBC      #$00
    STA      WV_DHI
    LDA      PLAYER_X
    STA      WV_P5B
    SEC                             ; the player from it: his x - the shift, within 0-255
    SBC      WV_DLO
    STA      WV_LO
    LDA      #$00
    SBC      WV_DHI
    BEQ      @near
    BMI      :+
    LDA      #$FF
    BNE      @put
:   LDA      #$00
    BEQ      @put
@near:
    LDA      WV_LO
@put:
    STA      PLAYER_X
    LDA      #$80                   ; the object at x 128 of page 0 while its script runs
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_PG,X
    LDY      #$0F                   ; the slots in use before the script
:   LDA      OBJ_FLAGS,Y
    STA      WV_WAS,Y
    DEY
    BPL      :-
    LDA      #$01
    STA      WV_VIRT
    JSR      $A001
; After a margin object's script (or at the next object's or frame's start, when the script left
; by popping its return): the player's x back, the object and what it made at their places.
virt_undo:
    LDA      #$00
    STA      WV_VIRT
    LDA      WV_P5B
    STA      PLAYER_X
    LDX      WV_SLOT                ; what it made is in the original as it is
    LDA      WV_GONE,X
    STA      WV_GPAR
    LDX      #$0F                   ; the object and what it made taken back
@back:
    LDA      OBJ_FLAGS,X
    BPL      @skip
    CPX      WV_SLOT
    BEQ      @shift
    LDA      WV_WAS,X
    BMI      @skip
@shift:
    LDA      OBJ_X,X                ; its x from the script's frame (a page if it crossed its
    CLC                             ; edges) plus the shift
    ADC      WV_DLO
    STA      WV_LO
    LDA      WV_PG,X
    ADC      WV_DHI
    STA      WV_HI
    JSR      set_x
    LDA      WV_GPAR
    STA      WV_GONE,X
@skip:
    DEX
    BPL      @back
    LDX      WV_SLOT
    RTS

; The terrain's read at a screen x (fixed bank $F7C2, in place of LDA $2E / ... / STA $00): the
; world x; in a margin object's script, shifted back by its shift. The game's instructions
; charged (the site's JMP for LDA zp 3; CLC, ADC zp, STA zp, LDA zp, ADC #, STA zp), then on at
; $F7CF.
wide_terrain:
    CYCS     0, 2, 3, STO + 2, 3, 2, STO + 2
    LDA      CAMERA_X
    CLC
    ADC      $44
    STA      $44
    LDA      CAMERA_SCREEN
    ADC      #$00
    STA      $00
    JMP      terrain_shift

; The same with the status bar's split ($F7B2, in place of LDA $00 / ... / STA $00 and the game's
; JMP $F7CF after it, 3).
wide_terrain_split:
    CYCS     0, 2, 3, STO + 2, 3, 2, STO + 2, 3
    LDA      $00
    CLC
    ADC      $44
    STA      $44
    LDA      $01
    ADC      #$00
    STA      $00
terrain_shift:
    LDA      WV_VIRT
    BEQ      :+
    LDA      $44
    CLC
    ADC      WV_DLO
    STA      $44
    LDA      $00
    ADC      WV_DHI
    AND      #$1F
    STA      $00
:   JMP      TERRAIN_DONE

; ---------------------------------------------------------------------------------------------
; The stage's list (bank 18 $9028): each frame the camera moves, the entries at the column passing
; the screen's edge (camera + $F8 scrolling right, + $10 left) are made there, one a frame, unless
; made already (LIST_STATE). The hack runs it twice: first at the wide edge (camera + $F8 + OM,
; + $10 - OM: the objects only; the palette and generator entries wait for the game's own column),
; then at the game's own column, which makes what the wide pass did not (a stage begun, the
; camera jumping, slots short), but not an entry the wide pass made (WV_DONE: an enemy killed in
; a margin is not made again where the game would have made it).

; The read-ahead across (bank 18 $902D, in place of LDA $0103 / LSR A / BCS $905D).
wide_ahead:
    LDA      #$00
    STA      WV_PASS
    LDA      SCROLL_MODE            ; the site's JMP for LDA abs's first 3; LSR 2, BCS taken 3 or 2
    LSR      A
    BCC      :+
    CYCS     1, 2, 3
    JMP      $905D                  ; down: the game's
:   CYCS     1, 2, 2
    LDA      WV_OM
    BNE      :+
    JMP      $9033
:   LDA      $40                    ; a boss's fight (its arena closed, $EAFB: bit 0; the boss
    AND      #$21                   ; stages' own loop, $E1E5: bit 5): no margin spawns (D33), the
    BNE      @own                   ; game's own column alone
    LDA      #$01
    STA      WV_PASS
    LDA      SCROLL
    BMI      @left
    LDA      #$F8                   ; right: the column at camera + $F8 + OM, made at x $F8 + OM
    CLC
    ADC      WV_OM
    STA      $04
    LDA      #$00
    ADC      #$00
    STA      WV_SPG
    LDA      CAMERA_X
    CLC
    ADC      $04
    STA      $AA
    LDA      CAMERA_SCREEN
    ADC      WV_SPG
    STA      $AB
    JMP      @run
@left:
    LDA      #$08                   ; left: the column at camera + $10 - OM, made at x 8 - OM
    SEC
    SBC      WV_OM
    STA      $04
    LDA      #$00
    SBC      #$00
    STA      WV_SPG
    LDA      CAMERA_X
    CLC
    ADC      #$10
    STA      WV_LO
    LDA      CAMERA_SCREEN
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO
    SEC
    SBC      WV_OM
    STA      $AA
    LDA      WV_HI
    SBC      #$00
    STA      $AB
    BCC      @own                   ; before the stage's start
@run:
    HOLD_ON                         ; the wide pass: not the original's work
    JSR      $9091
    HOLD_OFF
@own:
    LDA      #$02
    STA      WV_PASS
    LDA      #$00
    STA      WV_SPG
    JMP      $9033

; An entry at the column (bank 18 $90B8, in place of LDA $03C0,X / BEQ $9107 / RTS): made unless
; it is there already, or (the game's own column) the wide pass made it. Charged per instruction:
; the site's JMP for LDA abs,X's first 3 (its rest 1, 2 from entry $40 across a page), BEQ taken
; across 4 (made), or BEQ 2 and RTS 6 (there already). At an entry the wide pass made, the game's
; own column does what the original does there: an object still asleep from it removed, or the
; record holding it dropped, the game makes the entry (its making the original's); an enemy woken
; by a hit is left there and one killed in a margin not made again, the original's making given
; back once (make_cost, WV_PAID), the entry there already after it.
wide_match:
    LDA      #$01                   ; LDA abs,X's rest: 1, 2 across a page
    CPX      #$40
    ADC      #$00
    STA      WV_MC
    LDA      LIST_STATE,X
    BEQ      @zero
    LDA      WV_PASS                ; the game's own column at an entry the wide pass made, which
    CMP      #$02                   ; the original makes here
    BNE      @there
    LDA      WV_DONE,X
    CMP      WV_LGEN
    BNE      @there
    JSR      asleep_made            ; still asleep: the game makes it here instead (its making
    BCS      @remade                ; the original's)
    LDA      WV_PAID,X              ; awake already (hit): its making given back, once
    CMP      WV_LGEN
    BEQ      @there
    STY      WV_Y
    JSR      own_now
@pay:
    LDA      WV_LGEN
    STA      WV_PAID,X
    LDA      WV_MC
    JSR      charge_a
    CYCS     4                      ; BEQ taken across a page
    JSR      make_cost
    LDY      WV_Y
    RTS
@there:
    LDA      WV_MC                  ; there already: BEQ 2 and RTS 6
    JSR      charge_a
    CYCS     2, 6
    RTS
@zero:
    LDA      WV_PASS
    CMP      #$02
    BEQ      @own
    STY      WV_Y                   ; the wide pass: not an entry a record holds
    JSR      rec_of
    LDY      WV_Y
    BCC      @make
    RTS
@own:
    LDA      WV_DONE,X
    CMP      WV_LGEN
    BNE      @make
    STY      WV_Y
    JSR      rec_of                 ; a record holds it: dropped, the game makes it here
    BCC      :+
    LDA      #$00
    STA      REC_U,Y
    STA      REC_H,Y
    LDY      WV_Y
    JMP      @remade
:   LDY      WV_Y                   ; none: killed in a margin, not made again; the original's
    LDA      WV_PAID,X              ; making given back, once
    CMP      WV_LGEN
    BNE      @pay
    JMP      @there
@remade:
    LDA      #$00                   ; the game's own entry from now on, as the original's
    STA      WV_DONE,X
    STA      LIST_STATE,X
@make:
    LDA      WV_MC
    JSR      charge_a
    CYCS     4
    JMP      $9107

; The record holding list entry X: carry set and its index in Y when one does.
rec_of:
    STX      WV_T
    LDY      #REC_N - 1
:   LDA      REC_U,Y
    BEQ      :+
    LDA      REC_E,Y
    CMP      WV_T
    BEQ      @yes
:   DEY
    BPL      :--
    CLC
    RTS
@yes:
    SEC
    RTS

; The object the wide pass made from list entry X, awake (hit): the original's from now on.
own_now:
    STX      WV_T
    LDY      #$0F
:   LDA      OBJ_FLAGS,Y
    BPL      @next
    LDA      OBJ_LIST,Y
    CMP      WV_T
    BNE      @next
    LDA      #$00
    STA      WV_GONE,Y
@next:
    DEY
    CPY      #$04
    BCS      :-
    LDY      WV_Y
    RTS

; The object the wide pass made from list entry X, if it is still asleep: removed (carry set), so
; that the game makes the entry where the original makes it, its making the original's; carry
; clear when none is asleep.
asleep_made:
    STX      WV_T
    STY      WV_Y2
    LDY      #$0F
@slot:
    LDA      OBJ_FLAGS,Y
    BPL      @next
    LDA      OBJ_LIST,Y
    CMP      WV_T
    BNE      @next
    LDA      WV_SLEEP,Y
    BEQ      @next
    LDA      #$00
    STA      OBJ_FLAGS,Y
    STA      WV_SLEEP,Y
    STA      WV_PG,Y
    LDY      WV_Y2
    SEC
    RTS
@next:
    DEY
    CPY      #$04
    BCS      @slot
    LDY      WV_Y2
    CLC
    RTS

; The original's making of list entry X at its column (Y the entry's x byte, also in WV_Y), from
; $9107 to the RTS at $912B, given back instruction by instruction, a slot an object the original
; does not have holds read free as the original's is (none free: the search's RTS, nothing made):
; INY, LDA zp, AND #, BNE, STX zp, LDX #; the search; JSR $912C, its reads of the entry, JSR
; $91F8 and the spawn (the kind's descriptor from the tables the game's operands at $91FC and
; $9201 name, each field's loop); $9120-$912B. A read across a page takes its extra cycle.
make_cost:
    STX      WV_T2
    CYCS     2, 3, 2, 2, STO + 2, 2
    LDX      #$04
@search:
    LDA      OBJ_FLAGS,X
    BPL      @free
    JSR      held_x
    BNE      @free
    CYCS     4, 2, 2, 2             ; LDA abs,X / BPL / INX / CPX #
    INX
    CPX      #$10
    BCS      :+
    CYCS     3                      ; BCC taken
    JMP      @search
:   CYCS     2, 6                   ; none free: BCC, RTS
    JMP      @done
@free:
    CYCS     4, 3, JSRC             ; LDA / BPL taken / JSR $912C
    LDY      WV_Y
    INY
    JSR      cost_zpy               ; LDA ($A8),Y (the kind)
    LDA      ($A8),Y
    STA      WV_T
    CYCS     STO + 2, 2, 4, 2, 2    ; PHA / INY / LDA abs / LSR / BCS
    INY
    JSR      cost_zpy               ; LDA ($A8),Y (the x)
    CYCS     STO + 4, 3, STO + 4, 4, 2, 2, JSRC, STO + 2, 2
    LDA      $91FC                  ; the kind's descriptor: LDA lo,Y / STA $0D / LDA hi,Y / STA $0E
    STA      $0D
    LDA      $91FD
    STA      $0E
    LDY      WV_T
    JSR      cost_absy
    LDA      ($0D),Y
    PHA
    CYCS     STO + 2
    LDA      $9201
    STA      $0D
    LDA      $9202
    STA      $0E
    LDY      WV_T
    JSR      cost_absy
    LDA      ($0D),Y
    STA      $0E
    CYCS     STO + 2
    PLA
    STA      $0D
    CYCS     2, STO + 4, STO + 4, STO + 4, STO + 4, STO + 4, STO + 4, STO + 4, STO + 4, STO + 4, 2, 5, STO + 2
    LDY      #$00                   ; (the descriptor's lengths byte, $0D + 0: no page crossed)
    LDA      ($0D),Y
    TAX
    BEQ      @end
@field:
    CYCS     2
    INY
    STY      WV_T
    LDA      $0D                    ; INY, LDA ($0D),Y, STA abs,X, TXA / CLC / ADC # / TAX, DEC zp
    CLC
    ADC      WV_T
    LDA      #$05
    ADC      #$00
    JSR      charge_a
    CYCS     STO + 4, 2, 2, 2, 2, RMW + 3
    DEX
    BEQ      :+
    CYCS     3                      ; BNE taken
    JMP      @field
:   CYCS     2
@end:
    CYCS     3, 6, 6, 3, 2, STO + 4, 2, STO + 4, 6
@done:
    LDX      WV_T2
    RTS
; LDA ($A8),Y 5 (6 across a page; Y set). X, Y kept.
cost_zpy:
    TYA
    CLC
    ADC      $A8
    LDA      #$05
    ADC      #$00
    JMP      charge_a
; LDA abs,Y from the table whose low byte is in $0D, Y the kind: 4, 5 across a page.
cost_absy:
    TYA
    CLC
    ADC      $0D
    LDA      #$04
    ADC      #$00
    JMP      charge_a

; The entry's kind (bank 18 $9108, in place of LDA $02 / AND #$E0 / BNE $915B): an object made in
; a slot; the palette, the bank and generator entries at the game's own column only. The wide
; pass leaves RES_KEEP enemy slots free (margin_reserve): a spawn that cannot waits for the game's
; own column.
; Cycles: the site's JMP for LDA zp 3; AND # 2, BNE 2 (an object) or taken 3 (flags).
wide_entry:
    LDA      $02
    AND      #$E0
    BEQ      @object
    LDA      WV_PASS
    CMP      #$01
    BEQ      @wait
    CYCS     0, 2, 3
    LDA      $02                    ; $915B dispatches on A: the flags (ASL: generator, again: the
    AND      #$E0                   ; second kind, else the palette)
    JMP      $915B
@object:
    LDA      WV_PASS
    CMP      #$01
    BNE      @make
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @make
    STX      WV_T
    STY      WV_Y
    JSR      free_slots
    LDX      WV_T
    LDY      WV_Y
    CMP      #RES_KEEP + 1
    BCC      @wait
@make:
    CYCS     0, 2, 2
    JMP      $910E
@wait:
    RTS

; The entry made in slot X (bank 18 $9120, in place of LDY $03 / LDA #$05, back at $9124): its
; page; made by the wide pass, its entry marked, and asleep past the game's place with
; margin_freeze. The site's JMP stands for LDY zp 3; LDA # 2.
wide_spawned:
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_PG,X
    STA      WV_GONE,X
    LDA      WV_PASS
    CMP      #$03
    BNE      :+
    LDA      WV_SPG                 ; a slotless sleeper made where it wakes: awake there
    STA      WV_PG,X
    JMP      @done
:   CMP      #$01
    BNE      @done
    LDA      WV_SPG
    STA      WV_PG,X
    LDA      #$01                   ; the original makes it later, at its column
    STA      WV_GONE,X
    LDY      $03
    LDA      WV_LGEN
    STA      WV_DONE,Y
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_PG,X                ; past the screen's edge: asleep on its side
    BEQ      @done
    STA      WV_SLEEP,X
    LDA      WIDE_OPTIONS_HI        ; slotless: its picture kept, its slot given back, its entry
    AND      #OPT_SLOTLESS          ; left free (the game's store at $9124 writes 0): a state
    BEQ      @done                  ; restored without the hack makes it at its column
    JSR      capture
    BEQ      @done
    CYCS     0, 2
    LDY      $03
    LDA      #$00
    JMP      $9124
@done:
    CYCS     0, 2
    LDY      $03
    LDA      #$05
    JMP      $9124

; The stage begun (bank 18 $9015, the list's pointers set; in place of LDX $0100 / LDA $A050,X,
; back at $901B): the wide pass's marks cleared (a new generation; every 255, the marks cleared
; one by one). The site's JMP for LDX abs's first 3; LDA abs,X 4 (5 across a page).
wide_list_start:
    INC      WV_LGEN
    BNE      :++
    LDA      #$00
    TAX
:   STA      WV_DONE,X
    STA      WV_PAID,X
    INX
    BNE      :-
    INC      WV_LGEN
:   JSR      records_clear
    LDX      $0100
    CYCS     1
    TXA
    CMP      #$B0
    LDA      #$04
    ADC      #$00
    JSR      charge_a
    LDA      $A050,X
    JMP      $901B

; Any object made (bank 18 $9236, the end of $91F8; in place of LDX $0F / RTS; $0F the caller's
; X; X past the new slot by 16 per byte of the kind's descriptor, its loop's step, ($0D) still
; the descriptor): awake; on the page of the object that made it ($0F), or (the generators) at
; the wide edge with margin_edge_spawns when the game puts it at the screen's edge.
wide_newend:
    CYCS     0, 6                   ; the site's JMP for LDX zp 3; RTS 6
    STY      WV_Y
    LDY      #$00                   ; the new slot: X less 16 per descriptor byte
    LDA      ($0D),Y
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T
    TXA
    SEC
    SBC      WV_T
    TAX
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_GONE,X
    LDA      WV_GEN
    BNE      @gen
    CPX      $0F
    BEQ      @done                  ; the object's own slot (its explosion): its place kept
    LDY      $0F
    CPY      #$10
    BCS      @zero
    LDA      WV_PG,Y                ; made by an object the original does not have: neither is it
    STA      WV_PG,X
    ORA      WV_SLEEP,Y
    ORA      WV_GONE,Y
    STA      WV_GONE,X
    JMP      @done
@gen:
    LDA      #$00
    STA      WV_PG,X
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @done
    LDA      WV_OM
    BEQ      @done
    LDA      $40                    ; none in a boss's fight (D33)
    AND      #$21
    BNE      @done
    LDA      OBJ_FLAGS,X
    AND      #$01
    BNE      @done
    LDA      OBJ_X,X
    CMP      #$F8
    BEQ      @right
    CMP      #$08
    BNE      @done
    SEC                             ; left: x 8 - OM
    SBC      WV_OM
    STA      OBJ_X,X
    LDA      #$00
    SBC      #$00
    STA      WV_PG,X
    JMP      @done
@right:
    CLC                             ; right: x $F8 + OM
    ADC      WV_OM
    STA      OBJ_X,X
    LDA      #$00
    ADC      #$00
    STA      WV_PG,X
    JMP      @done
@zero:
    LDA      #$00
    STA      WV_PG,X
@done:
    LDY      WV_Y
    LDX      $0F
    RTS

; The generators (bank 18 $8004, in place of JSR $8073; A their kind): marked while they run.
; Each counts its own kind among the slots before it sends one more ($81EB, $8099, $826B, $82A2,
; $83B9, ...): an object with a page, which the original has removed already, is not counted
; (its kind hidden while they run, its slot still taken), so that a generator sends its objects
; when the original's does.
wide_gen:
    PHA
    STX      WV_GX
    LDX      #$0F
:   LDA      #$00
    STA      WV_GM,X
    LDA      OBJ_FLAGS,X
    BPL      @next
    LDA      WV_GONE,X
    ORA      WV_SLEEP,X
    BEQ      @next
    LDA      OBJ_LIST,X             ; its slot read as the original's, free (flags bit 7)
    STA      WV_GL,X
    LDA      OBJ_FLAGS,X
    STA      WV_GK,X
    AND      #$7F
    STA      OBJ_FLAGS,X
    LDA      #$01
    STA      WV_GM,X
@next:
    DEX
    CPX      #$04
    BCS      :-
    LDA      #$01
    STA      WV_GEN
    LDX      WV_GX
    CYCS     0                      ; the site's JSR stands for the game's
    PLA
    JSR      $8073
    LDA      #$00
    STA      WV_GEN
    LDX      #$0F
@back:
    LDA      WV_GM,X
    BEQ      @nx
    LDA      WV_GK,X
    AND      #$7F
    CMP      OBJ_FLAGS,X
    BNE      @taken
    LDA      WV_GK,X
    STA      OBJ_FLAGS,X
    JMP      @nx
@taken:
    LDY      WV_GL,X                ; taken by the spawn, as the original's free slot: the held
    BMI      @nx                    ; object given up, its entry free again
    LDA      #$00
    STA      LIST_STATE,Y
    STA      WV_DONE,Y
@nx:
    DEX
    CPX      #$04
    BCS      @back
    RTS

; The game's searches for a free slot (bank 18 $9112, lowest first, in place of LDA $0500,X / BPL
; $911D; $8923, highest first, in place of LDA $0500,Y / BPL $8930): a slot an object the
; original does not have holds (a page, asleep, or gone into a margin: held) reads free, as the
; original's, its object moved into another free slot first, or given up when none is (the
; original's spawn takes that slot). Cycles: the site's JMP for LDA abs's first 3, BPL taken 3
; (free) or 2.
wide_srch_lo:
    TXA
    JSR      slot_free
    BCC      :+
    CYCS     1, 3                   ; free: BPL taken
    JMP      $911D
:   CYCS     1, 2
    JMP      $9117
wide_srch_hi:
    STX      WV_T                   ; (never the slot of the object that spawns)
    CPY      WV_T
    CLC
    BEQ      :+
    TYA
    JSR      slot_free
:   BCC      :+
    CYCS     1, 3
    JMP      $8930
:   CYCS     1, 2
    JMP      $8928

; Slot A free for the game's search (carry set), its held object moved out of it first. X, Y kept.
slot_free:
    STX      WV_RX
    STY      WV_RY
    TAX
    LDA      OBJ_FLAGS,X
    BPL      @free
    JSR      held_x
    BEQ      @taken
    LDY      #$04                   ; another free slot for it
:   LDA      OBJ_FLAGS,Y
    BPL      @move
    INY
    CPY      #$10
    BCC      :-
    JSR      remove                 ; none: given up
    JMP      @free
@move:
    JSR      copy_slot
@free:
    SEC
    .byte    $24                    ; (BIT zp: the CLC skipped)
@taken:
    CLC
    LDX      WV_RX
    LDY      WV_RY
    RTS

; Z clear when object X is held (a page, asleep, or gone into a margin).
held_x:
    LDA      WV_PG,X
    ORA      WV_SLEEP,X
    ORA      WV_GONE,X
    RTS

; Object X moved into free slot Y: its 28 per-slot bytes ($0500-$06BF) and its hack state; slot X
; freed.
copy_slot:
    STX      WV_RH
    STY      WV_RF
    LDA      #16
    STA      WV_RN
:   LDA      $0500,X                ; $0500-$05FF, then $0600-$06BF (12 of the 16 steps)
    STA      $0500,Y
    LDA      WV_RN
    CMP      #$05
    BCC      :+
    LDA      $0600,X
    STA      $0600,Y
:   TXA
    CLC
    ADC      #$10
    TAX
    TYA                            ; (a carry only after the last step)
    ADC      #$10
    TAY
    DEC      WV_RN
    BNE      :--
    LDX      WV_RH
    LDY      WV_RF
    LDA      WV_PG,X
    STA      WV_PG,Y
    LDA      WV_SLEEP,X
    STA      WV_SLEEP,Y
    LDA      WV_GONE,X
    STA      WV_GONE,Y
    LDA      #$00
    STA      OBJ_FLAGS,X
    STA      WV_PG,X
    STA      WV_SLEEP,X
    STA      WV_GONE,X
    RTS

; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). An enemy the wide pass makes asleep gives its slot
; back at once: its picture (the draw's bytes: flags $0500, animation $0530, $0620, $0630, y
; $0640, its 16-bit x) is kept in a record, its list entry still marked made. Each frame the
; records move with the scroll and are drawn by the game's own object draw (bank 14 $80B5) in a
; free slot lent for the draw alone; a record past the band is dropped (its entry free again, as
; the game frees one, $87B5); when the game's own column reaches its entry the record is dropped
; and the game makes the entry there, as the original does (wide_match); one 8 pixels past the
; place the game makes its enemies at (x $F0, or $10 scrolling left: the camera stopped short of
; the column) is made there by the game's own spawn from its list entry ($910E).

REC_N           = 8
REC_E           = EXT + $340    ; the records: the list entry,
REC_F           = EXT + $348    ; the flags,
REC_A           = EXT + $350    ; the animation and its two counters,
REC_C0          = EXT + $358
REC_C1          = EXT + $360
REC_Y           = EXT + $368    ; the y,
REC_XL          = EXT + $370    ; the 16-bit x,
REC_XH          = EXT + $378
REC_S           = EXT + $380    ; the side it sleeps on (1 right, $FF left),
REC_U           = EXT + $388    ; in use,
REC_H           = EXT + $390    ; touched by an attack while drawn (made into a slot next frame)
WV_RIX          = EXT + $215    ; the record being handled
WV_LEND         = EXT + $216    ; the slot lent

; Keeps object X (asleep, just made by the wide pass) as a record and frees its slot; Z set when
; no record was free (it stays an asleep object). The entry is left free (WV_DONE keeps the
; game's column from making it; the wide column does not while it is a record).
capture:
    LDY      #REC_N - 1
:   LDA      REC_U,Y
    BEQ      @found
    DEY
    BPL      :-
    LDA      #$00
    RTS
@found:
    LDA      #$01
    STA      REC_U,Y
    LDA      #$00
    STA      REC_H,Y
    LDA      $03
    STA      REC_E,Y
    LDA      OBJ_FLAGS,X
    STA      REC_F,Y
    LDA      $0530,X
    STA      REC_A,Y
    LDA      $0620,X
    STA      REC_C0,Y
    LDA      $0630,X
    STA      REC_C1,Y
    LDA      $0640,X
    STA      REC_Y,Y
    LDA      OBJ_X,X
    STA      REC_XL,Y
    LDA      WV_PG,X
    STA      REC_XH,Y
    LDA      WV_SLEEP,X
    STA      REC_S,Y
    LDA      #$00                   ; the slot freed
    STA      OBJ_FLAGS,X
    STA      WV_PG,X
    STA      WV_SLEEP,X
    LDA      #$01
    RTS

; The records cleared (a stage begun).
records_clear:
    LDA      #$00
    LDY      #REC_N - 1
:   STA      REC_U,Y
    DEY
    BPL      :-
    RTS

; Each frame (the sprite build's start, bank 18 still at $8000): the records moved with the
; scroll, dropped past the band, made where the game makes its enemies.
records_frame:
    LDX      #REC_N - 1
@record:
    STX      WV_RIX                 ; before the free record's skip: @next counts from it
    LDA      REC_U,X
    BEQ      @next
    LDA      WV_OM
    BEQ      @drop                  ; no objects' margin: dropped
    LDA      SCROLL_MODE
    LSR      A
    BCS      @placed
    LDA      REC_XL,X               ; the scroll's move
    SEC
    SBC      SCROLL
    STA      REC_XL,X
    STA      WV_LO
    LDA      SCROLL
    BMI      :+
    LDA      REC_XH,X
    SBC      #$00
    JMP      :++
:   LDA      REC_XH,X
    SBC      #$FF
:   STA      REC_XH,X
    STA      WV_HI
    JSR      in_band
    BCS      @drop
@placed:
    LDX      WV_RIX
    LDA      REC_H,X                ; touched by an attack: made now, where it is
    BNE      @wake
    LDA      REC_S,X                ; at the game's place: made
    BMI      @left
    LDA      REC_XH,X
    BNE      @next
    LDA      REC_XL,X               ; (the game's own column makes it first, wide_match; this when
    CMP      #$F1                   ; the camera stopped short of it)
    BCS      @next
    BCC      @wake
@left:
    LDA      REC_XH,X
    BNE      @next
    LDA      REC_XL,X
    CMP      #$10
    BCC      @next
@wake:
    JSR      record_spawn
    JMP      @next
@drop:
    LDX      WV_RIX
    LDY      REC_E,X                ; its entry made again at its column (the game's own)
    LDA      #$00
    STA      LIST_STATE,Y
    STA      WV_DONE,Y
    STA      REC_U,X
@next:
    LDX      WV_RIX
    DEX
    STX      WV_RIX
    BMI      :+
    JMP      @record
:   RTS

; Record WV_RIX made by the game's spawn from its list entry (its x the record's), if a slot is
; free; it stays a record otherwise.
record_spawn:
    LDA      REC_XL,X
    STA      $04
    LDA      REC_XH,X
    STA      WV_SPG
    LDA      REC_E,X
    TAX
    ASL      A
    ASL      A
    TAY
    INY
    INY                             ; the entry's kind, as at $912C
    LDA      #$03
    STA      WV_PASS
    LDA      $41                    ; the list's and the kinds' tables are in bank $19 at $A000,
    STA      WV_B41                 ; as at the read-ahead ($E2D4); a list entry may have mapped
    HOLD_ON                         ; another bank there since (the switches held: the hack's;
    LDA      #$19                   ; the spawn in the game's time, as the original's at the
    JSR      BANK_A000              ; column)
    HOLD_OFF
    JSR      $910E
    HOLD_ON
    LDA      WV_B41
    JSR      BANK_A000
    HOLD_OFF
    LDA      #$00
    STA      WV_PASS
    LDX      WV_RIX
    LDY      REC_E,X
    LDA      LIST_STATE,Y
    BNE      :+
    RTS                             ; no slot: still a record
:   LDA      #$00
    STA      REC_U,X
    STA      REC_H,X
    RTS

; The game's objects drawn (bank 14 $8000, in place of JSR $8000 at $E687 and $E6B0), then the
; records, each in a free slot lent for the draw alone.
wide_objects:
    CYCS     0                      ; the site's JSR stands for the game's
    JSR      $8000
    LDA      WV_OM
    BNE      :+
    RTS
:
    LDX      #REC_N - 1
@record:
    LDA      REC_U,X
    BNE      :+
    JMP      @next
:
    STX      WV_RIX
    LDY      #$0F                   ; a free slot
:   LDA      OBJ_FLAGS,Y
    BPL      @lend
    DEY
    CPY      #$04
    BCS      :-
    RTS                             ; no free slot: none drawn
@lend:
    STY      WV_LEND
    LDA      REC_F,X
    STA      OBJ_FLAGS,Y
    LDA      #$00
    STA      $0510,Y                ; no collisions
    STA      $0600,Y
    LDA      REC_A,X
    STA      $0530,Y
    LDA      REC_C0,X
    STA      $0620,Y
    LDA      REC_C1,X
    STA      $0630,Y
    LDA      REC_Y,X
    STA      $0640,Y
    LDA      REC_XL,X
    STA      OBJ_X,Y
    LDA      REC_XH,X
    STA      WV_PG,Y
    LDA      REC_S,X
    STA      WV_SLEEP,Y
    LDX      WV_LEND
    HOLD_ON                         ; the record's picture: not the original's work
    LDA      #$01
    STA      WV_LENDING
    JSR      rec_touch              ; an attack on it: made into a slot next frame (records_frame)
    BCS      :+
    LDX      WV_RIX
    LDA      #$01
    STA      REC_H,X
.ifdef TEST_WAKELOG
    INC      EXT + $2F5             ; (a test build: records touched by an attack)
.endif
    LDX      WV_LEND
:   STX      $B9
    JSR      $80B5
    HOLD_OFF
    LDA      #$00
    STA      WV_LENDING
    LDX      WV_RIX
    LDY      WV_LEND
    LDA      $0620,Y                ; its animation goes on
    STA      REC_C0,X
    LDA      $0630,Y
    STA      REC_C1,X
    LDA      #$00
    STA      OBJ_FLAGS,Y
    STA      WV_PG,Y
    STA      WV_SLEEP,Y
@next:
    DEX
    BMI      :+
    JMP      @record
:
@done:
    RTS

; Does an attack touch the record drawn in lent slot X? The attacks' test ($83F5-$8435: each
; active attack's box and the object's, $8496, across on 16 bits), without its hit: carry clear
; when one does.
rec_touch:
    LDY      #$03
    STY      $B8
@attack:
    LDY      $B8
    LDA      OBJ_FLAGS,Y
    BPL      @next
    LDA      $0510,Y
    AND      #$40
    BNE      @next
    LDA      $0640,Y
    STA      $B4
    LDA      OBJ_X,Y
    STA      $B5
    LDA      $0530,Y
    TAY
    LDA      $8509,Y
    STA      $B0
    LDA      $85B9,Y
    STA      $B1
    LDY      $0530,X
    LDA      $8509,Y
    STA      $B2
    LDA      $85B9,Y
    STA      $B3
    LDA      #$01
    STA      WV_HITF
    JSR      $8496
    LDA      #$00
    STA      WV_HITF
    BCC      @touch
@next:
    DEC      $B8
    BPL      @attack
    SEC
@touch:
    RTS

; ---------------------------------------------------------------------------------------------
; The aids.

; No slowdown (the component no_slowdown): the NMI's test of the main loop's wait ($E0C6, in
; place of LDA $12 / BNE $E0CD / JMP $E170): nearly a frame more of CPU time (overclock 255),
; then the game's test (the site's JMP for LDA zp 3; BNE taken 3, or BNE 2 and JMP 3).
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      $12
    BNE      :+
    CYCS     0, 2, 3                ; the loop not waiting: the NMI's short path, as the game's
    JMP      NMI_SHORT
:   CYCS     0, 3
    JMP      NMI_CONT

; Smooth scrolling (the component smooth_scroll): the play loop's wait for the NMI ($E30A, in
; place of JSR $E6FD), the frame's logic done and its scroll final: the camera the next picture
; is scrolled to. Across $2F:$2E and its fraction $2D; in a stage scrolling down, down too, the
; world's y $33 x 240 + $32 and its fraction $31. Nothing while the menus' scroll is shown ($40
; bit 5).
wide_smooth:
    JSR      smooth_report
    CYCS     0                      ; the site's JSR stands for the game's
    JMP      WAIT_NMI

; The same in the boss stages' loop ($E40C, in place of JSR $E654: its logic done once its
; sprites are built), which waits for the NMI after its return.
wide_smooth_boss:
    CYCS     0                      ; the site's JSR stands for the game's
    JSR      SPRITE_BUILD
smooth_report:
    LDA      $40                    ; the boss stages' own scroll shown ($E11A: bits 5 and 7, the
    AND      #$A0                   ; arena's $CE / $D1 in the PPU, its nametable from $21): that
    CMP      #$A0                   ; scroll, without fractions
    BNE      @camera
    LDA      $CE
    STA      REPORT + 1
    LDA      $21
    AND      #$01
    STA      REPORT + 2
    LDA      $D1
    STA      REPORT + 4
    LDA      $21
    AND      #$02
    BEQ      :+
    LDA      $D1                    ; the lower nametable: 240 more
    CLC
    ADC      #$F0
    STA      REPORT + 4
    LDA      #$00
    ADC      #$00
:   STA      REPORT + 5
    LDA      #$05                   ; x and y
    STA      REPORT
    RTS
@camera:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_SCREEN
    AND      #$1F
    STA      REPORT + 2
    LDA      $2D
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      WV_T
    LDA      SCROLL_MODE
    LSR      A
    BCC      @report
    LDA      $33                    ; y = $33 x 240 + $32 = $33 x 256 - $33 x 16 + $32
    AND      #$1F
    STA      REPORT + 5
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO                  ; $33 x 16, low byte ($33 below 32: its high byte $33 >> 4)
    LDA      $33
    AND      #$1F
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
    ADC      $32
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      $31
    STA      REPORT + 6
    LDA      #$0F                   ; x, y and their fractions
    STA      WV_T
@report:
    LDA      WV_T
    STA      REPORT
@done:
    RTS

; Level select (the component level_select): the play loop's test of Start ($E214, in place of
; LDA $29 / AND #$10). Select pressed (edge-detected from the held buttons $25) where the game
; would open its characters' menu (the same gates, $E21A-$E242: no menu nor clock stopped, the
; player standing in play, no stage transition) starts the next stage (0-$22 in turn, then 0)
; from its beginning the way the game restarts a stage after a death ($E4C3: the hero's tune,
; then $E1D2, the stage loaded from $3F). The story's progress $A2 is the one the game's continue
; gives that stage (its table $E541, $E537); a prologue (stages 0-3) is played by its own hero
; ($50 = the stage), a later stage with the four heroes in the party ($A3, as after the
; prologues). The lives and the life are kept.
WV_SELECT       = EXT + $214    ; Select held last frame
WV_LWAIT        = EXT + $217    ; frames a press still waits for the gates
WV_LSITE        = EXT + $2C2    ; the site: 0 the play loop ($E214), 1 the boss stages' ($E371)
LEVEL_WAIT      = 60
wide_level_boss:
    LDA      #$01
    BNE      :+
wide_level:
    LDA      #$00
:   STA      WV_LSITE
    LDA      $25
    AND      #$20
    TAX
    EOR      WV_SELECT
    STX      WV_SELECT
    AND      WV_SELECT              ; pressed now, not held before: it waits up to a second for
    BEQ      :+                     ; the gates (an attack ending, the player landing)
    LDA      #LEVEL_WAIT
    STA      WV_LWAIT
:   LDA      WV_LWAIT
    BEQ      @game
    DEC      WV_LWAIT
    LDA      $40                    ; the game's gates of its menu
    AND      #$01
    BNE      @game
    LDX      #$00
:   LDA      $0500,X
    BMI      @game
    INX
    CPX      #$04
    BNE      :-
    LDA      $67
    AND      #$02
    BNE      @game
    LDA      $52
    CMP      #$04
    BCC      @game
    LDA      $6F
    CMP      #$3C
    BCS      @game
    LDA      $54
    AND      #$08
    BNE      @game
    LDA      $011F                  ; no stage transition nor death under way
    AND      #$C0
    BNE      @game
    LDY      $3F                    ; the next stage
    INY
    CPY      #$23
    BCC      :+
    LDY      #$00
:   STY      $3F
    LDA      PROGRESS,Y             ; its progress, as the continue gives it
    STA      $A2
    CPY      #$04
    BCS      :+
    STY      $50                    ; a prologue: its own hero
    BCC      @go
:   LDA      $A3                    ; the four heroes in the party
    ORA      #$0F
    STA      $A3
@go:
    LDA      #$00
    STA      WV_LWAIT
    LDX      #$FF                   ; the restart's own stack, as at $E495
    TXS
    LDA      $50                    ; the hero's tune, then the stage from its start ($E4C3)
    CLC
    ADC      #$02
    JSR      SOUND
    JMP      RESTART
@game:
    CYCS     0, 2                   ; the site's JMP for LDA zp 3; AND # 2
    LDA      WV_LSITE
    BNE      :+
    LDA      $29
    AND      #$10
    JMP      LEVEL_BACK
:   LDA      $29
    AND      #$10
    JMP      LEVEL_BACK_BOSS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Little Samson (USA) widescreen hack pack.

Usage: python -I tools/build.py <Little Samson (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 30 fixed at $C000, 31 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/littlesamson.rs).
"""

NAME = 'Little Samson (USA) widescreen'
SOURCE_CRC = 0xB5E392E2         # Little Samson (USA), data without the header
EUROPE_CRC = 0x5B5AB1F8         # Little Samson (Europe), PAL: the fixed banks' code moved
JAPAN_CRC = 0x0D3482D7          # Seirei Densetsu Lickle (Japan): the fixed banks' code moved


def shifted(table):
    """The places of the USA's fixed banks in another build: each USA address range (first, last)
    with the shift of the build's code there (found by the bytes around each place, the operands
    that are addresses left out: probes/delta.py)."""
    def place(address):
        for first, last, shift in table:
            if first <= address <= last:
                return address + shift
        raise KeyError(hex(address))
    return place


# Little Samson (Europe): banks 14 and 18 the same; the fixed bank's code 20 bytes later from $E1xx
# on (the NMI's head, $E0xx, where it was or 7 later), the heroes' banks 1A and 1C rewritten.
EUROPE_FIXED = shifted([(0xE000, 0xE0CF, 0), (0xE170, 0xE170, 7), (0xE1D2, 0xFAFF, 20),
                        (0xFFFA, 0xFFFF, 0)])
EUROPE_BANKED = {(0x1A, 0x9AD4): (0x1A, 0x9AA4), (0x1C, 0x9792): (0x1C, 0x9796)}
# Seirei Densetsu Lickle (Japan): banks 14 and 18 the same (18's kinds' tables in bank 19 moved);
# the fixed bank's code 9 bytes later from $E1xx, 6 from $F7xx, 2 at the NMI's head; Kikira's and
# K.O.'s banks 1B and 1C moved.
JAPAN_FIXED = shifted([(0xE000, 0xE0BF, 0), (0xE0C6, 0xE0CF, 2), (0xE170, 0xE6FF, 9),
                       (0xE700, 0xE7FF, 9), (0xF700, 0xFAFF, 6), (0xFFFA, 0xFFFF, 0)])
JAPAN_BANKED = {(0x1B, 0x8E85): (0x1B, 0x8E79), (0x1B, 0x9E5E): (0x1B, 0x9DF5),
                (0x1C, 0x9792): (0x1C, 0x978C)}

# The builds: (name, region, the fixed banks' places, the switchable banks' places moved, the
# define of src/wide.s).
BUILDS = {
    SOURCE_CRC: (NAME, 'ntsc', lambda a: a, {}, None),
    EUROPE_CRC: ('Little Samson (Europe) widescreen', 'pal', EUROPE_FIXED, EUROPE_BANKED, 'EUROPE'),
    JAPAN_CRC: ('Seirei Densetsu Lickle (Japan) widescreen', 'ntsc', JAPAN_FIXED, JAPAN_BANKED, 'JAPAN'),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made


def mv(place):
    """A USA place in the build being made."""
    fixed, banked = BUILD[2], BUILD[3]
    if isinstance(place, tuple):
        return banked.get(place, place)
    return fixed(place)
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)
OBJECTS = 0x18                  # bank 18: the objects' engine, at $8000 while it runs
SPRITES = 0x14                  # bank 14: the objects' sprites, at $8000 while they are built

# The widescreen's core: the reset vector only (the margin asked for once, the reset's wait ending
# on the game's own cycle). Every option's code is a component of its own (AIDS), applied only
# while its option is on, so that with every option off no code of the hack runs in a frame.
HOOKS = [
    (0xFFFC, '00 e0', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    (0xFFFA, 'be e0', lambda s: bytes([s['wide_nmi'] & 0xFF, s['wide_nmi'] >> 8])),
]
# The game's code the hack relies on or jumps into: (place, length). The reset's start; bank 18's
# remove ($87B5) and the scroll's code around its hook; the list's read-ahead ($9033-$9107, its
# entry made at $910E and $915B); the object draw around its hooks (bank 14); the player's draw.
CHECKS = [((OBJECTS, 0x87B5), 0x0E), ((OBJECTS, 0x85DE), 0x0D), ((OBJECTS, 0x9028), 0x05),
          ((OBJECTS, 0x9033), 0x2A), ((OBJECTS, 0x905D), 0x34), ((OBJECTS, 0x9091), 0x27),
          ((OBJECTS, 0x910E), 0x12), ((OBJECTS, 0x915B), 0x03), ((OBJECTS, 0x91F8), 0x0E),
          ((SPRITES, 0x81E1), 0x10), ((SPRITES, 0x8201), 0x02), ((SPRITES, 0x83F5), 0x02),
          (0xE002, 0x08), (0xE6BE, 0x01), (0xE6D5, 0x0E), (0xF7CF, 0x02)]


def bcs(at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127
    return bytes([0xB0, offset & 0xFF])


# The aids and the widescreen's options: (component, label, label_fr, hooks).
AIDS = [
    # The enemies in the margins, with every part that has no option of its own and the parts the
    # options margin_freeze, margin_freeze_tint, samson_attacks_4_3, margin_edge_spawns and
    # margin_reserve gate (their bits read by the code): bank 18's scroll of an object, its move
    # across, its script, the generators, the list's read-ahead (its column, an entry at it, its
    # kind, its spawn, its start), any object made; bank 14's sprite x, the player's touch, the
    # attacks' hits and their distance; the fixed bank's sprite build (its start, its two ends)
    # and the terrain's reads.
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
        ((OBJECTS, 0x85EB), 'a5 4d f0 3e 30 1f', lambda s: jmp(s['wide_scroll'])),
        ((OBJECTS, 0x8833), 'b9 00 9f', lambda s: jmp(s['wide_movex'])),
        ((OBJECTS, 0x800E), '20 15 80', lambda s: jsr(s['wide_obj'])),
        ((OBJECTS, 0x806F), '20 01 a0', lambda s: jsr(s['wide_ai'])),
        ((OBJECTS, 0x8004), '20 73 80', lambda s: jsr(s['wide_gen'])),
        ((OBJECTS, 0x902D), 'ad 03 01 4a b0 2a', lambda s: jmp(s['wide_ahead'])),
        # Its RTS kept: the list's searches branch to it ($90C6, $90D5).
        ((OBJECTS, 0x90B8), 'bd c0 03 f0 4a 60', lambda s: jmp(s['wide_match']) + bytes.fromhex('ea ea 60')),
        ((OBJECTS, 0x9108), 'a5 02 29 e0 d0 4d', lambda s: jmp(s['wide_entry'])),
        ((OBJECTS, 0x9120), 'a4 03 a9 05', lambda s: jmp(s['wide_spawned'])),
        ((OBJECTS, 0x9015), 'ae 00 01 bd 50 a0', lambda s: jmp(s['wide_list_start'])),
        ((OBJECTS, 0x9236), 'a6 0f 60', lambda s: jmp(s['wide_newend'])),
        # The game's searches for a free slot (lowest first, and highest first).
        ((OBJECTS, 0x9112), 'bd 00 05 10 06', lambda s: jmp(s['wide_srch_lo'])),
        ((OBJECTS, 0x8923), 'b9 00 05 10 08', lambda s: jmp(s['wide_srch_hi'])),
        ((SPRITES, 0x81D2), '65 b3 9d 03 02 a5 b4 30 04 90 04 b0 12 90 10',
         lambda s: jmp(s['wide_sprx'])),
        ((SPRITES, 0x80B5), 'bd 10 05', lambda s: jmp(s['wide_draw'])),
        ((SPRITES, 0x80BA), '20 01 82', lambda s: jsr(s['wide_touch'])),
        ((SPRITES, 0x80C9), '20 f5 83', lambda s: jsr(s['wide_hits'])),
        ((SPRITES, 0x84B7), 'a5 b5 38 fd 60 06 b0 04 49 ff 69 01 c5 b7 d0 01 18 60',
         lambda s: jmp(s['wide_hitx'])),
        # The player's touch's distance across (its own test $84C9, the x part).
        ((SPRITES, 0x84EB), 'a5 b5 38 fd 60 06 b0 04 49 ff 69 01 85 01',
         lambda s: jmp(s['wide_tdx'])),
        # The attacks' test of each attack slot (a margin attack's held, samson_attacks_4_3 off).
        ((SPRITES, 0x83FB), 'b9 00 05 10 07', lambda s: jmp(s['wide_atk'])),
        # The sound requests of held work (the original never makes them) dropped.
        (0xE7BD, 'ac ff 06', lambda s: jmp(s['wide_snd'])),
        (0xE654, '20 d5 e6', lambda s: jsr(s['wide_frame'])),
        (0xE687, '20 00 80', lambda s: jsr(s['wide_objects'])),
        (0xE6B0, '20 00 80', lambda s: jsr(s['wide_objects'])),
        (0xE68A, '4c be e6', lambda s: jmp(s['wide_append_end'])),
        (0xE6BB, '20 06 a0', lambda s: jsr(s['wide_last'])),
        (0xF7C2, 'a5 2e 18 65 44 85 44 a5 2f 69 00 85 00',
         lambda s: jmp(s['wide_terrain'])),
        (0xF7B2, 'a5 00 18 65 44 85 44 a5 01 69 00 85 00',
         lambda s: jmp(s['wide_terrain_split'])),
    ]),
    # No slowdown: the NMI's test of the main loop's wait (LDA $12 / BNE / JMP $E170): the overclock
    # first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE0C6, 'a5 12 d0 03 4c 70 e1', lambda s: jmp(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's wait for the NMI (JSR $E6FD), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xE30A, '20 fd e6', lambda s: jsr(s['wide_smooth'])),
        # The boss stages' loop's sprite build (JSR $E654), its logic done.
        (0xE40C, '20 54 e6', lambda s: jsr(s['wide_smooth_boss'])),
    ]),
    # Invincible, bytes only: the touch of an enemy or its shot (bank 14, SBC $0540,X made
    # SBC #$00), the hurting tiles of each hero's code (banks 1A Samson, 1B Kikira and Gamm, 1C
    # K.O., 0D the fourth stage: SBC $06 made SBC #$00) and Kikira's own fall ($9E5E, SBC #$10).
    # The life is never taken; the pits still kill (bank 0E $8594: below y $E0).
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        ((SPRITES, 0x8269), 'fd 40 05', 'e9 00 ea'),
        ((0x1A, 0x9AD4), 'e5 06', 'e9 00'),
        ((0x1B, 0x8E85), 'e5 06', 'e9 00'),
        ((0x1B, 0x9E5E), 'e9 10', 'e9 00'),
        ((0x1C, 0x9792), 'e5 06', 'e9 00'),
        ((0x0D, 0x974E), 'e5 06', 'e9 00'),
    ]),
    # Level select: the play loops' test of Start (LDA $29 / AND #$10): Select starts the next
    # stage the way the game restarts one after a death (src/wide.s wide_level).
    ('level_select', 'Level select (Select in play: the next stage)',
     'Choix du niveau (Select en jeu : le stage suivant)', [
        (0xE214, 'a5 29 29 10', lambda s: jmp(s['wide_level'])),
        # The boss stages' loop's own test of Start ($E371).
        (0xE371, 'a5 29 29 10', lambda s: jmp(s['wide_level_boss'])),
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
PACK_SIZE = 0x2000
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
    name, region, _, _, define = BUILD
    code, sym = assemble(extra + ([define] if define else []))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = mv(place)
        at = offset_of(place)
        if define:
            # The build's bytes: the USA's but for the operands into the moved code.
            here = data[at:at + len(original)]
            assert sum(1 for x, y in zip(here, original) if x != y) <= 2, f'{place}: not the bytes'
            original = here
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(mv(place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. Going to the original, an object in a margin is left where its 8-bit x puts it (the
    # game removes it at the next scroll past the edge).
    result.states(to_off=True, to_on=True)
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
