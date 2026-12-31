# Power Blade (USA): the widescreen hack

This document describes completely the modification of *Power Blade (USA)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `powerbladewide/disasm/zaxnes-local` (`SOURCE.txt`: no
public disassembly of the game exists; this one was produced from the ROM and rebuilds it byte
for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used). Many of its
routines are left as data (the enemies' banks 10 and 11 above all): the code used there was read
from the ROM's bytes with a 6502 disassembler, at the addresses this document gives.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Power Blade (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `5CF536F4` |
| Pack | `powerblade-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Other build | *Power Blade (Europe)*, CRC-32 `D0DF525E`: `powerblade-europe-widescreen.zxpk` (PAL), section 6 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 0, 10 and 11; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: the file's banks 14 and 15 fixed at `$C000`/`$E000`; the reset vector
  points to `$F186` (`SEI` / `CLD` / ...). A far call (`$F54D`) maps bank `Y & 15` at `$8000`
  and the next at `$A000`.
- **Everything runs in the NMI** (`$F35A`): the sprites' DMA, `$C73F` (the PPU's buffer),
  `$F3F1` (the IRQ's latch, the scroll `$86`/`$87` copied to `$66`/`$67` for the split), `$F44B`
  (the status bar's scroll), `$F50E` (the CHR banks), `$F4AD` (the pads, at `$F3A0`), the sound
  (bank 12), the frame's logic (bank 2 `$8018`), `$F5C8` (`INC $1B`), the sprites' build (bank 6
  `$8000`, at `$F3BB`), `$C7FF`. The NMI runs `CLI` at its start: the MMC3 IRQ under the status
  bar (`$F20A`, its line set by `$F3F1`) interrupts it whatever its length. An NMI that comes
  while the last one runs (`$1C`) only sets the PPU and returns: a lag frame (`$1B` not counted).
  The main loop (`$F1FF`) only stirs `$22` (`INC $22` / `LDA $22` / `ADC $1B` / `STA $22`), a
  number the enemies read as random (bank 11 `$B33F`).
- **The screen**: the playfield is nametable rows 0-23 (6 rows of 32 x 32 metatiles), the two
  nametables side by side; rows 24-29 hold the status bar, shown on top by the IRQ's split. The
  camera `$69:$6A` is in pixels; `$86` is its low byte again, `$87` bit 0 the nametable, kept
  opposite to the page's parity (`$CCD7`): a world column is at its plane column plus 32, modulo
  64. The camera moves one pixel at a time (`$EA9D` right, `$EAF4` left), by `$61` (negated: below
  0 to the right) each frame. The ring of the two nametables holds the 128 pixels past each edge:
  the column written is the camera's less 128 (`$EF6E`, `$ED0F`, `$ED1E`).
- **A sector** (`$2A`, 0-6; 6 is the gate) is a grid of screens: a row of screen numbers for each
  height `$2B` (`$ECCC`), a screen 8 x 6 metatiles (`$ED9A`), a metatile's 16 tiles at `$70`, its
  attribute byte at `$79` (`$EB85`, `$EE30`), all in the sector's banks (`$EB51`, the table
  `$EB5A`). Its collision map `$0680`-`$06FF` holds two pages of 16-pixel cells, the nametables'
  ring (`$EE6B`, read by `$EEDC` with the page in `$08`).
- **The objects**: 19 slots, each field a table of 19 bytes (`ram.inc`): 0 Nova, 1-3 his blades,
  4-18 the others. An object's x `$04E4` is its x on the screen, 8 bits, with a page bit: bit 0 of
  `$0413` (the other page; bit 7: off the screen, x below 8 or from `$F8`, or on the other page).
  The enemies' loop (bank 10 `$823A`, slots 4-18) first moves each object with the camera (bank 11
  `$BD91` / `$BDA1`: the page bit flipped when x wraps), then runs its step by its kind
  (`$827A`). An object on the other page is removed at 64 pixels past the edge (bank 11 `$BDF9`:
  x in `[$40, $C0)`; below `$80` it is right of the screen, from `$80` left of it).
- **The list** of the sector's row (`$E8D5`, bank 6/7, pointer `$6B`): 4 bytes an entry (its
  16-pixel column, kind, y, value), sorted by column. Each frame the camera moves, the entries from
  the camera's column on (`$E8F2`) are made, each once (`$0498` the entry's number), in a free
  slot of `$0D`-`$12` (`$E937`), when they are at the screen's edge the camera goes to (4 pixels:
  `[252, 256)` going right, `[0, 4)` going left), or anywhere on the screen at a start (`$88`: a
  sector, a row, a death); the read ends at the first entry past the screen (`$E919`). A kind
  `$38`/`$0F` once taken is not made again (`$E9B1`).
- **Children**: an enemy's shots and parts are made by its step at its own place, in a free slot
  of 4-12 (bank 10 `$81F5`-`$820D` and the steps' own: `$8722`, `$8DAE`, `$8EEA`, ...), and only
  while it is on the screen (`$0413` = 0): a child takes its parent's 8-bit x without its page.
- **The collisions**: Nova's touch (bank 0 `$885C`) and his blades' hits (bank 0 `$8C4D`) take
  only an enemy on the screen (`$0413` and `$81`, or `$0413` = 0), the platforms too (`$E34C`);
  the distances are 8-bit. The enemies' steps take their distance to Nova on 8 bits (bank 10
  `$801E` the aim, `$808A` the side, `$C613` the distance across, bank 11 `$B77A` and `$BC22`
  speeds toward him, `$BA0E` a place beside him).
- **Nova's blades** (slots 1-3, fixed bank `$DD32`): made before him (`$DD02`), moved by their
  speed (`$DF78`) or a step toward him (`$DF0D`), each removed as soon as its x passes the screen's
  edge (`$DFB3`, `$DF08`); a wall stops one (`$DD76`, page 0); it homes in on Nova (`$DF54`).
- **Nova**: his life `$04AB` (16), taken by an enemy's touch or shot by the kind's damage (bank 0
  `$8A3B`) unless he wears the power suit (`$9C`, worn down at `$8A1F`); the time `$95`:`$96`
  (BCD) kills at 0 (`$D3B1`, `$D6EB`), the pits (`$D51A`) and the deadly tiles (`$D724`: the
  tile class `$80`) kill at once. Select in play uses an energy tank or the item (`$F73C`).
  The pads: pressed `$48`, held `$4A` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up 8, Down 4,
  Left 2, Right 1).
- **The sector map** (bank 0 `$9166`): the cursor `$56` (0-5 the sectors, 6 the gate, which it
  only reaches once the six are cleared, `$59` = `$3F`), moved by Left and Right (`$9182`),
  Start begins the sector `$9372[$56]` (`$918B`); `$9379` places the cursor.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/powerblade.rs`): each margin column read from the
  sector's row of screens, its screen's metatiles and their attributes, as the column writer reads
  them. A row is kept only when 90 in a hundred of its visible tiles that are not blank are the
  sector's, with their attributes (the title, the map, the cut scenes, the transitions and the
  status bar keep empty margins); past a row's first or last screen there is nothing.
- **The margin** is asked for at the reset: the reset vector (`$FFFC`) points to `wide_boot`,
  which does the game's `SEI` and `CLD`, asks for 248 and goes on to `$F188`, 14 cycles later
  (two of the waits' polls of `$2002`). This is the core's only hook: with every option off the
  game runs its own code alone. The `margin_enemies` component asks for it again each frame (a
  state made without the pack).
- **The enemies in the margins** (`margin_enemies`; its component holds every hook of the
  widescreen's options: off, none is applied). The objects' margin OM is the host's margin, all
  of it (up to 248), the game's 64 pixels of slack kept past it (REQUIREMENTS D26). The game keeps
  an object's x on 8 bits with a page bit (two pages: 128 values a side); the pack keeps the page
  itself:
  - **the page** (`WV_PG`, per slot, -2 to 2: the high byte of the x on the screen) is flipped
    where the game flips its bit when x wraps (bank 11 `$BDB6`, `wide_flip`: the camera's move
    and the speeds'; `$A24C`, `wide_flip2`: a kind's own move; a projectile's move `$BD3F`,
    `wide_pmove`, which has no page of its own in the game): up when the wrapped x is below
    `$80`, down from `$80`. The game's bit 0 stays set on every page but the screen's: an object
    two pages off is off the screen for the game (it touches nothing, makes nothing unless
    awake). A list's entry made in a margin takes its side's page (`wide_spawned`), a child its
    parent's (`wide_slot`), a cleared slot the screen's (`$D1A1`, `wide_clr`); an object the pack
    has not seen take a page (a state made without the pack) takes the game's reading, below
    `$80` right. With no objects' margin the flips are the game's;
  - **the terrain past the ring** (REQUIREMENTS D31): the game's collision map `$0680` holds the
    nametables' ring, the screen and 128 pixels past each edge (two pages of 16 x 16 cells, 2 bits
    each, written by the column builder `$EE6B` from the tile at each cell's top left against the
    sector's limits `$82`-`$84`). An object's terrain query (bank 11 `$BEE8`, its end `$BF1A`,
    `wide_oterr`) or a blade's wall (`$DD79`, `wide_bterr`) past `[-112, 368)` of the screen asks
    Zaxnes' terrain port (`$500D`-`$501C`) for that world column: the decoder
    (`margin_terrain`) reads the sector's screens in ROM and classes the cells as the column
    builder does; the answer is given as the reader `$EEDC` gives it (A and `$0C` the value of
    `$EF4D`, Y the class, C its bit 0). Checked against the map: every cell of the ring the same
    (360 of 360 at three frames, `terrchk.py`), and the far queries of a run at margin 248
    against the ROM;
  - **the 4:3 limits made 16-bit**: a shooter's range after its gate (bank 11 `$B749`,
    `wide_range`: `[$10, $F0)` of the screen, for an awake enemy of the margins
    `[$10 - OM, $F0 + OM)` of the wide view) and a projectile's (bank 11 `$BD3F`, `wide_pmove`,
    removed past `[$10, $F0)`: on 8 bits a shot of the right margin was removed at its page's x
    `$10`, 16 pixels before the screen; now past the wide view's `[$10 - OM, $F0 + OM)`).

  With OM:
  - the frame's settings (`$F3A0`, `wide_nmi`, in place of the game's JSR to the pads' read): the
    zone's time held (`$5007` bit 6), the margin, OM, no overclock, the sprites' high bytes kept per
    page (`$5007` bit 5);
  - the list's read (`$E8F2`, `wide_col`) starts at the column of the camera less OM; its edges
    (`$E90C`, `wide_window`) are also those of the wide view: `[256 + OM - 4, 256 + OM)` going
    right, `[-OM, -OM + 4)` going left, every entry of the wide view at a start; the read ends past
    256 + OM. The game's own edges stay: an entry the margins did not make (the reserve, a slot
    short) is made there, as the original makes it, so no entry is lost. A margin's entry is made
    on the other page (`$E977`, `wide_spawned`: `$0413` = `$81`, its x the low byte);
  - the removal band (bank 11 `$BDF9`, `wide_band`) moves out by OM: an object is kept within
    OM + 64 pixels of the edges, its x on 16 bits from its page;
  - the sprites (`$F3BB`, `wide_spr`): after the game's build, the objects it leaves out because
    they are off the screen or on the other page (the other bits of `$0413` clear) are drawn with
    the game's metasprites (bank 6 `$8076`-`$8101`, replayed) in the sprites the game left hidden
    (`$F4`), so the screen's sprites keep every slot and the game's order; each sprite's x on 16
    bits, in the host's margin drawn there, its high byte in `WIDE_SPRHI`. The objects are taken
    from a first one that moves on each frame, so that a full page leaves out another each frame;
  - the distances to Nova on 16 bits: `wide_aim` (bank 10 `$801E`), `wide_side` (`$808A`),
    `wide_absdx` (`$C613`), `wide_dvel` (bank 11 `$B77A`), `wide_dvel4` (`$BC22`),
    `wide_dtarget` (`$BA0E`): an object on the other page is 256 pixels off, its x + 256 on the
    right, x - 256 on the left; the distance across 255 where the game takes 8 bits.

  - the game's own sleep off the screen (REQUIREMENTS D27): an enemy's step tests its flags
    (`$0413`) before it makes a shot or a child, runs a timer or turns at the edge (bank 10
    `$820D`, the common child, `$85D4`, `$8722`, `$895C`, `$8DAE`, `$8EEA`, `$8F49`, `$9180`,
    `$9227`, `$96D0`, `$99D4`, `$9D51`; bank 11 `$B744`, `$B76A`, `$B7D3`, `$BB40`, `$BB77`,
    `$BBD1`). With `margin_freeze` off, each test (`wide_gate_*`, in place of `LDA $0413,X`, the
    game's branch kept) reads 0 for an awake enemy in the margins, which then shoots, makes its
    children and runs its timers as on the screen; a child it makes takes the free slot the game's
    search finds (`$C653`, `wide_slot`, the game's search replayed) with its parent's flags: its x
    the parent's low byte, its page the parent's, its true place (judges' item 22). With
    `margin_freeze` on, the tests are the game's: its own sleep off the screen is the option's
    "asleep". The x range test after `$B744` is on 16 bits (`wide_range`, above).

  The other flags stay the game's: an object in a margin moves and is removed as the original's off
  the screen; it touches neither Nova nor a platform (bank 0 `$885C`, `$E34C`). Nova never leaves
  the screen.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry of the list made by a
  margin (on the other page, past where the game makes it) runs its first step, which sets its
  picture, then waits: the enemies' loop's call of its step (bank 10 `$8271`, `wide_ai`) is
  skipped until it is on the screen's page (bit 0 of `$0413` clear: the edge the game makes it
  at), or hit by a blade. It still moves with the camera (before its step, `$824B`) and is removed
  past the band. Its record is its entry and kind: a slot the game reuses is never taken for it.
  Greyed with the tint (its sprites' flags bit 0, `WIDE_SPRHI + 1`). The objects that walk into a
  margin from the screen stay awake: they move as the original's off the screen. The first step
  runs when the margin makes the entry, not when it wakes: most kinds set their picture there
  (`$0439`, the frame, and their speeds), and without it the asleep enemy has nothing to draw;
  the step it runs is the one the original runs when it makes the entry at its edge.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: at the
  sprites' build after its first step, its world x, y, frame, attributes and facing are kept in a
  record (6 at most) and the slot freed as the game frees one (`$D1A1`). Each build draws the
  records with the game's metasprites; a record past the band is dropped; the margins' edges do
  not make an entry that has a record, and the game's own edge makes it, awake, where the original
  does (the record then dropped: a slot holds its entry again). The records are dropped at a
  start (`$88`) and with another sector or row.
- **Room kept for the screen's enemies** (`margin_reserve`). A margin's entry leaves two of the
  list's six slots free for the game's own entries, and waits when it cannot: it is made at the
  game's own edge then. When the game's own edge finds the six slots full, a slot the margins hold
  is taken back for it (`take_back`): first an object past the game's own band (on the other page,
  64 pixels and more past the edge: the original has removed it already), else an asleep one the
  margins made ahead (its entry is met again at the game's edge). There are no extra slots: the
  objects' fields are tables of 19 bytes each, one after the other (`$0400`, `$0413`, ... `$05EE`,
  `ram.inc`), every slot used by the game (0 Nova, 1-3 his blades, 4-12 the children, 13-18 the
  list's), the loops count to 19 (`$8277`, `$E952`), the children's search to 13 (`$C65B`): a 20th slot would
  move every table of the game.
- **Nova's blades** (`nova_attacks_4_3`, off by default). On: the game's own code, a blade removed as soon
  as it passes the screen's edge and hitting only an enemy on the screen. Off (with an objects'
  margin): a blade keeps a high byte of its x in hack RAM (`$DD20` made, `$DFA7` its move, `$DF16`
  its step), flies on to OM + 64 past the edge (the walls from the collision map's ring, past it
  from the decoder's terrain port), is drawn in the
  margin (its bit 7 of `$0413` set there, so that the game's build leaves it out), finds the walls
  on its page of the map (`$DD60`: `$08`), homes in on Nova from there (`$DF54`: far, on its side)
  and hits an enemy in the same margin (bank 0 `$8C4D`, `wide_bhit`: the enemy's page as the
  blade's high byte counts it, so that the game's 8-bit compare of their x's is right); an asleep
  enemy hit wakes.
- **The game's time** (every hook). The zone's code runs with the machine held (Zaxnes' timeless
  zone, `$5007` bit 6, set at the reset and each frame): it takes none of the game's time. Every
  hook is a JMP (its three reads are the first three cycles of any instruction) or a JSR in place
  of the game's JSR, and its code charges the rest of the game's path, one instruction of the
  game's at a time, each after its work (`g_rN` its reads, `g_sN` a store's reads and its write at
  `$5023`, `g_jsr`: a `$501E` write runs those cycles, a DMC fetch stealing its cycles there as
  on the game's). An RTS's last read is the RTS's own: a game routine's RTS back into the zone is
  the game's six cycles, the zone's RTS out of it none. An interrupt whose entry starts in the
  zone runs its entry as the game's time. Each charge is one game instruction with its read and
  write pattern, as Zaxnes' extension asks (lot WAG-CORE2): `$501E n` an instruction all reads,
  `$5024 n` the reads of one that goes on then `$5023 1` its write, a JSR `$5024 3`,
  `$5024 $82`, `$501E 1`, and `$501E 0` after a patch's JMP or JSR that is itself the game's
  whole instruction. The core then takes an interrupt at the original's boundary, on the cycle
  its poll sees it, and a DMC fetch halts the original's cycle. Each hook's first replaced
  instruction is at least as long as its patch (the hooks at `$E90D`, `$D1A3`, `$B77C`,
  `$DF17` start one instruction after a 2-cycle one, the free-slot search is hooked at its
  `JMP $C653`, `$C0AC`, the projectile's test at the game's `JSR $BD5C`, `$BD3C`); two cannot
  be: the object loop's `INX` (`$8274`, after a step that is not the game's last or the
  game's own skips, `$825F`, `$826F`: the step's end and an empty slot charge it alone instead)
  and the blade's wall test (`LDA #0` at `$DD60`, a branch target): an interrupt the console
  takes after that 2-cycle instruction is taken after the next. The object loop's `BNE` is the
  game's own (a taken branch polls early on the console; a charge cannot). No queue, no
  foresight of the interrupts.
  A state made without the pack leaves the zone's timeless bit off: every hook's
  first instruction (`hold_in`) sets it and owes the 32 cycles that ran before it (41 from a
  gate). The game's code thus meets the PPU and the APU on the
  original's cycle: the pads' read (`$F4AD`, which reads twice and keeps the last byte on a DMC
  collision), the IRQ's split, the NMI's entry from the main loop and the number `$22` it stirs.
  The hooks also leave the game's registers as its own instructions do (the pads' read, the
  sprites' build, an object's step get the A and the flags the game gives them).
- **No time for the margins** (`margin_enemies`, `no_slowdown` off). The game code the pack runs
  for an object the original does not have now (made by a margin, or a margin's child, and not
  yet on the screen's page; or kept past the game's own band) is measured with the machine's
  cycle count (`$5021`) and owed back to the game (a `$5020` debt: the machine held as long once
  the zone is left): the object loop's camera move (`$824B`, `wide_shift`) and step (`$8271`,
  `wide_ai`, with the loop's 12 cycles and the call's 6), the making of a margin's entry
  (from `wide_window` to the next entry, `$E8EC`), the slots the records and the reserve clear
  (`clear_slot_timed`), the list's entries the original does not read (left of its column, past
  its stop), and each parked object's pass and touch tests (brief item 27, section 5). The overclock stays 0: the margins cost the game no time, and nothing is paid for
  work the hack does not do (the lag is the original's, section 5).
- **The core's zone registers.** The pack uses the zone's registers `$501E` (an instruction's
  reads), `$5024` (the reads of one that goes on to a write), `$5023` (that write's charge),
  `$5020` (a debt) and `$5021`-`$5022` (the machine's cycle count), and the core counts an interrupt's
  entry taken in the zone as the game's time: one build, no vectors of its own.
- **The zone's pages.** The code is 4 KiB shown at once (widescreen MMC5: the resident 2 KiB and
  a 2 KiB page, `$500B`); the slotless records and the reserve's take-back run from page 1
  (`$500B` = `$C1`), called through resident stubs that switch the page and back (`call_*`);
  they call only resident routines (checked by `build.py`).
- **No slowdown** (component `no_slowdown`, on): the NMI's call of the CHR banks (`$F39D`,
  `JSR $F50E`) becomes `JSR wide_clock`: overclock 255 first, the margin asked for.
- **Smooth scrolling** (component `smooth_scroll`): the NMI's last call (`$F3BE`, `JSR $C7FF`),
  the frame's logic done: in play (the IRQ's mode `$85` = 1; the title, the map and the cut scenes
  report nothing) the camera `$69:$6A`, which the next NMI copies to the split's scroll (`$F442`)
  for the next picture. The camera moves by whole pixels and only across (the rows of a sector are
  joined by cuts): x, no fraction.
- **Invincible** (component `invincible`), bytes only: an enemy's touch or shot costs no life
  (bank 0 `$8A4D`: `SBC $00` made `SBC #$00`), the power suit is not worn down (`$8A1F`:
  `DEC $9C` made `LDA $9C`, the hit taken as with a suit left), and the time's end no longer kills
  (`$D3B1`, `$D6EB`: `LDA $95` made `LDA #$01`). The pits (`$D51A`) and the deadly tiles
  (`$D724`) still kill: the label says so. The game has no invincibility flag of its own that the
  pack could keep on (the post-hit timer `$0569` only blinks Nova for 64 frames).
- **Level select** (component `level_select`): the game has its own choice of the six sectors
  (the map); the pack adds the gate: on the sector map (bank 0 `$9176`, `wide_level`, in front of
  the game's test of Start), Select moves the cursor to the next of the seven places, the gate's
  (6) too, through the game's own cursor move (`$9379`); Start then begins that sector the game's
  way (`$918B`: the gate's briefing, then its play). Select's press is told from the held buttons
  `$4A` and the last frame's (a held Select moves once). The map is a safe state: nothing is in
  play there. The story flags (`$59`, the cleared sectors) are not changed.

Not here, for this game:

- **Edge spawns** (`margin_edge_spawns`, A5): the game has no generator at the screen's edge.
  Every enemy is an entry of the row's list (`$E8D5`) or a child an enemy makes at its own place
  (bank 10 `$81F5`-`$820D`, and the steps that take their parent's x: `$8722`, `$8DAE`, `$8EEA`,
  `$8F49`, `$96D0`, `$99D4`, `$9D51`, bank 11 `$B608`, `$B695`). The objects made at an x of
  their own are not at the edge: the rain of kind `$32`'s handler (bank 10 `$9DF1`, its drops
  kind `$48` made at `$9E40` with x = `$22`, a random place across the 4:3 screen, y `$40`), the
  bosses placed in their rooms (bank 11 `$A31B`: x `$C8`; `$A84A`: x `$D0`; `$A547`: a place
  from the table at `$A576` by the random `$22`) and the x `$80` of bank 11 `$A4B0`, `$A5AA`,
  `$A654`. The rain falls over the 4:3 screen only, as in the original: its drops are children of
  an object on the screen, and spreading them over the wide view would change how many fall on
  Nova.
- **The second sprite page** is not used: the margins' sprites go in the sprites the game leaves
  hidden in its own page, so nothing stale can show (REQUIREMENTS, judges' item 20).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the list's enemies made, moving and drawn in the whole margin (their page kept by the pack, the terrain from ROM past the game's map), their distances to Nova on 16 bits, their shots and children on their page (with `margin_freeze` off), their game time owed back |
| `invincible` | 1 | off | an enemy's touch or shot harmless, the suit kept, no time out; pits and deadly tiles still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select on the sector map: the next sector, the gate too |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until the screen's page |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `nova_attacks_4_3` | 7 | off | Nova's blades removed at the screen's edge, as the original's |
| `margin_reserve` | 9 | on | room kept for the screen's enemies: margin spawns leave two list slots free; the game's own spawns take a slot back |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With every option off, or the widescreen off, the game is the original (only the reset's hook,
cycle-exact). With `margin_enemies` on at margin 0, the game's logic is the original's; the
main loop's number `$22` differs by the hooks' cycles (section 5).

## 5. Checks

All with Zaxnes' headless runner (the probes in `powerbladewide/probes`), from power-on, the
same inputs on both sides: the title and the map passed with Start, a sector chosen, then Nova
running right (or left) with his blades thrown every 30 frames and jumps every 45. The
original is `PATCH=0 OPTS=0`.

- **Parity, every option off.** The pack at margin 0 with no option (`OPTS=0`) against the
  original, 6000 frames into a sector: the whole RAM compared every 500 frames, 0 bytes differ at
  all 12 points (USA and Europe).
- **Margin 0, the widescreen's options on** (`OPTS=0x6E1`: `margin_enemies`, `margin_freeze`, its
  tint, `nova_attacks_4_3`, `margin_reserve`, `margin_freeze_slotless`), 6000 frames:
  - the RAM every 500 frames, USA and Europe (at the 2C07's timing, `REGION=pal`): the
    original's at every point, the main loop's number `$22` included, but the stack's bytes below
    its pointer (the hooks' return addresses and the stack's leftovers). `$22` is read as random
    by the enemies' steps (bank 10 `$94E2`, `$95FD`, `$99A8`, `$9E58`; bank 11 `$A0A9`, `$A330`,
    `$A379`, `$A53F`/`$A54A`, `$AA39`/`$AA54`, `$ABB3`), so this is the game's course kept. An
    earlier round lost one cycle of a DMC halt on a charge's last cycle (USA frame 2019, Europe
    1871) and the frames after it moved: the core's held zone fetch, fixed by core lot 2 (each
    game instruction charged with its own reads and write); the judge's runs of 2026-12-30 found
    the RAM equal at every point after it.
- **Europe at the PAL console's timing** (the probe's region set to the 2C07, 33247.5 cycles a
  frame): every option off, the RAM every 500 frames over 6000 frames, 0 bytes differ at all 12
  points; `0x6E1` at margin 0, the stack's bytes below its pointer only.
- **Lag** (`$1B`, counted only by the frames that are not lag; `margin_enemies` on, margin 128,
  `no_slowdown` off), frame by frame against the original (`lagscan.ps1`): `OPTS=0x6C1`
  (`margin_freeze` off, the margins' enemies awake and shooting) in sector 0, 6000 frames and 4000
  more, and `0x6E1` in sector 4, 6000 frames: the same lag frames as the original's (9, the boot and
  the cuts; none in play), none more, none fewer, the overclock 0. The original lags in none of
  these scenes in play. This round, at margins 128 and 248 (`0x6C1`, sector 0, 6000 frames) and 128 (`0x6E1`, sector 4): again 9 and 9, the same frames; the boss rooms below.
- **Lag where the original lags** (`mkslow_pb.py`, `lagslow.ps1`: a copy of the ROM in the
  scratch folder only, never committed, whose NMI calls a fixed delay of N x 1285 cycles after the
  frame's logic, `$F3B3`; the pack accepts it by its checks). From power-on, the same inputs, 6000
  frames, the lag frames (`$1B` unchanged) against the original's, frame by frame:

  | Build | N | Options | Margin | Original | Pack | Frames that differ |
  |---|---|---|---|---|---|---|
  | USA | 16 | `0x6E1` | 0 | 2171 | 2171 | none |
  | USA | 12 | `0x6E1` | 0 | 155 | 155 | 4 moved (5067-5982; measured before core lot 2's DMC fix, not run again) |
  | USA | 16 | `0x6E1` | 128 | 2171 | 2171 | none |
  | USA | 16 | `0x001` (awake, in slots) | 128 | 2171 | 2171 | none |
  | USA | 16 | `0x021` (asleep, in slots) | 128 | 2171 | 2171 | none |
  | Europe | 16 | `0x6E1` | 0 | 2174 | 2174 | none |
  | Europe | 16 | `0x6E1` | 248 | 2174 | 2174 | none |

  (After this round's parking and list measures.) The sector, row and Nova's life are the
  original's throughout but with `0x001` at 128 (life from frame 2174: the margins' awake enemies
  fight).
- **A state made without the pack** (`statecmp.ps1`, brief item 26): saved with `PATCH=0` at
  frame 1800, then 1200 frames with the pack: `OPTS` 0 and 8 (smooth scrolling) the original's
  at every frame; `0x6E1` the original's but at the first NMI (its entry seen 32 cycles late, the
  cycles run before `hold_in` set the bit, owed in that frame) and from frame 226 (an IRQ
  asserted on a charge's last cycle, taken at once: the core's, brief item 25).
- **Slot loops with the margins' objects in slots** (brief item 27; `leak.ps1`, `pccount2.py`,
  `byx.py`: from a state made without the pack at frame 1800 of the run, margin 128, frames
  75-125, while a list's enemy made by the margin (slot `$10`) and its shots live; every game
  instruction counted, those inside the measured brackets left out). Found first: the leaks were
  not the loops alone but objects the pack did not count as the margins': a margin enemy's shot
  that crossed onto the screen's page, and the game's shot the pack kept past `[$10, $F0)`; both
  are now the margins' for good (`WV_MADE` 2). Then **parking**: an object the original does not
  have leaves its slot between its own passes (its 29 fields and the pack's tables to hack RAM,
  the slot left as the game's clear leaves one, all 0), so that the sprites' build, the list's
  slot loop (`$E310`), the free slot's searches (`$C653`, the list's `$E937`, which then give the
  original's slot), the touch and blade loop (bank 0 `$8844`) meet the original's empty slot at
  its cycles. It comes back for its pass in the object loop (`$8246` .. `$8274`, measured and
  owed whole) and for its touch and blade tests (`$8844`, measured and owed); a slot the game took
  meanwhile moves it to a free slot, or drops it (none free, or the game made its list entry
  itself). The list's read is measured exactly too (brackets that nest; the next entry at
  `$E8EC` ends an entry's measure): an entry the original skips at its column test, the read past
  the original's stop (its stop's 13 cycles charged where the original stops), a margin's making
  (the original's skip charged). The constants owed before (98, 73, 13, 20) are gone.
  Game instructions the pack runs more outside the brackets, margin 128, 51 frames:

  | Options | Before | Now |
  |---|---|---|
  | `0x001` (awake, in slots) | `$EEDC` +1083, `$E315` +468, `$C4F5` +330, `$BD31` +329, `$C63E` +314, ... | `$8C34` +10, the rest 0 or 1 |
  | `0x021` (asleep, in slots) | | none above 1 |
  | `0x6E1` | | none above 2 |

  Left: the main loop's passes (`$F1FF`, the time a frame leaves) are the original's at every
  frame with `0x6E1` but a few frames with up to 7 passes more (an interrupt's handler run inside
  a measured bracket is owed back with it); with `0x021` up to one pass fewer; with `0x001` about
  4 passes (some 60 cycles) fewer a frame while the awake enemy and its shots live (not found).
- **The whole margin** (`track.ps1`, `objtrack.py`: every object's kind, x, flags and the pack's
  page each frame): at margin 248 (`OPTS=0x6C1`, sector 0, 4000 frames) objects on all five pages
  (-2: 38 object-frames, -1: 170, 0: 6071, 1: 473, 2: 79), x on the screen from -312 to 648; the
  list's entries made in the margins at 384 and 432 (a start), shots made by margin enemies at 287,
  327, 445, 485 and 525 (page 2). At margin 128, x from -192 to 495. With `0x6E1` at 248 the
  asleep ones become records (pages -1 and 1 only). The terrain past the ring: the game's map
  against the ROM's classes over the whole ring at three frames (360 of 360 cells,
  `terrchk.py`), and a far query of the run (world x 919, 575 pixels right of the camera) against
  the ROM: class 2, the same.
- **A margin's shot reaching Nova** (`shotchk.py`, margin 128, `0x6C1`, sector 1): Nova's life
  falls at frames 1924, 2321, 2636 and 3133 to a shot (kind `$31`) made in the right margin at x
  265, 272, 265 and 276, which crossed the screen's edge on its page; at 2551 and 2775 to an
  enemy (kind `$3F`) made by the list at 383. No life lost to an object on another page: 670
  object-frames had an 8-bit x within 16 pixels of Nova's on another page, and at each of the
  5 that fell on a life loss an object of the screen's page was on Nova (the game's touch test,
  bank 0 `$885C`, takes only `$0413` = 0).
- **Boss rooms** (`bosslag.ps1`): from a state made without the pack in sector 0 at its
  checkpoint 2 (`$28` = 2 before the sector's start), the game's state `$4C` set to 7 (the boss
  room's setup, `$CEF9`; the boss kind `$50` + sector in slot `$0F`) with each sector `$2A` 0 to
  6: 1500 frames, Nova running and throwing. The original has no lag frame in any of the seven
  rooms; the pack (`0x6C1`, `no_slowdown` off) none either, at margin 0 and at margin 128, frame
  by frame. At margin 0 the boss's course is the original's in sectors 0, 2, 3, 5, 6; in 1 and 4
  Nova's life differs from frame 521 and 1315 (the main loop's number `$22`, read by the bosses,
  moved by the hooks' interrupt timing, below).
- **The margins' children** (`kids.ps1`, slots 4-12, margin 128, 4000 frames): with
  `margin_freeze` off two children made in the right margin (kind `$31`, 28 and 68 pixels past
  the edge, on their parent's page); with it on, none (the game's rule).
- **The lists not sorted by column** (judge, 2026-12-30): sector 2 row 3's list (bank 7 `$AF75`)
  has entry 8 (kind `$1D`) at column 46 after entry 7 at 47, and entry 10 (kind `$36`) at 53
  after entry 9 at 56. The original's read stops at the first entry past the screen (`$E919`),
  so it never reaches them; the pack's read went on into the margin and, at the game's own edge,
  made them as the game's objects (frames 1993 and 2105, and at margin 248 entry 8 seven times).
  Now an entry read past the original's stop is never made at the game's edge (`wide_window`:
  `WV_RB`); in the margins the read already ends at the first entry past the wide view, so they
  are not made there either. After it: the list's births of sectors 0-6 at margin 128 (defaults
  `0x6F3`) and sector 2 at 248, against the original: the same entries, none more, none missing.
- **The band past page 1** (judge, 2026-12-30): `beyond_band` took page 1 with x `$C0` and more,
  and page -1 below `$40`, for the original's band (the game's test is symmetric on its own page
  only): at margins past 128 such objects kept a game slot at a frame's end. Now page 1 from `$40`
  and page -1 below `$C0` are past it. Sector 2 at margin 248 (`0x6D1`, 2400 frames): no object
  past the original's band in a game slot at a frame's end.
- **No entry lost** (REVIEW 2): the list's births (slot, entry `$0498`, kind, x, page) logged at
  margin 0 and margin 128 (invincible on both sides so the runs stay the same), three sectors:
  entries 1-11 all made at margin 128 in the first (and a twelfth further on), 1-4 in the second,
  1-2 in the third: none missing. The take-back checked with a test build keeping six slots: the
  same entries, a frame later.
- **Pictures** at margin 128 in three sectors and the European sector 5: the margins' tiles
  match the screen's at the joins, the status bar's margins empty, the margins' enemies drawn, a
  slotless record drawn where its enemy was. The grey tint is drawn (the judge's check: an asleep
  enemy's pixels `$10`/`$30` where awake they are `$18`/`$37`).
- **Blades** with `nova_attacks_4_3` off: a blade's 16-bit x went to 258-267 past the right of
  the screen's page and came back; with it on, removed at the edge as the original.
- **Invincible**: Nova's life `$04AB` kept at 16 where the original's fell to 14; the time at 0
  no longer kills; a pit still kills.
- **Level select**: Select six times on the map put the cursor on the gate (6); Start gave the
  gate's briefing and its play (`$2A` = 6, `$2B` = 8).
- **Smooth scrolling**: 248 moving frames reported, the offset to the picture constant.
- **Unit tests**: `cargo test -p zax-nes --lib` and `--test portable_state_tests` pass; the
  extension's tests of the zone's time (`wide.rs`).

- **Placed by pokes** (from the state made without the pack at frame 1800, margin 128; the
  scripts `shoot.ps1`, `blade3.ps1`, the probe's `POKE`), each against the original:
  - **the shooter of `$B749`** (kind `$42`, slot 9, its firing state 3, its timer 1 short of
    the shot): on the screen at x `$C0` the original fires (`$B754`, `JSR $B8B7`: four kind
    `$49` objects, two shots that fly left and right and two that end in 12 frames); in the
    right margin (page 1, x `$20`) the original does not (`$B757`: its 8-bit range), the pack
    with `0x001` fires there by the same `$B754`, its four objects made on its page (the
    margin's, `WV_MADE` 2, parked), the shots flying out at the original's speeds (one crossing
    onto the screen's page at frame 18, its page made 0 by `wide_pmove`, as a shot of the
    screen's), the two others ending at frame 15; with `0x021` (asleep in the margin) it does
    not fire, the original's course. This found a fault, fixed: only the first of a step's
    children took the margin's page (`wide_slot` cleared it), the three others were made on
    the screen's page at the margin's x;
  - **a blade on a margin's enemy**: Nova at x `$E8`, the shooter (life 3) in the right margin
    at page 1 x 8, a blade thrown right: with `nova_attacks_4_3` off the blade's x goes on 16
    bits into the margin (`WV_BHI` 1, `$0413` bit 7 set for the build) and hits it every 8
    frames as the original's blade hits it on the screen (life 3, 2, 1, 0, then kind 2, its
    explosion, at frame 52); with it on, the blade is removed at the screen's edge (the
    original's `$DFA7`) and the enemy keeps its life;
  - **a deadly tile with invincible on**: the collision map (`$0680`-`$06FF`, 2 bits a cell,
    3 = deadly) set to deadly at frame 5: the original, the pack with `0x001` and with `0x003`
    (invincible) all kill Nova at frame 6 by `$D724` (life `$04AB` 0, the game's state `$4C`
    `$0A`, then `$0B`), the same bytes at every frame read: invincible leaves that path the
    game's, as its label says.

Seen, not fixed: at margin 128 an asleep enemy's grey sprite may show one pixel at screen x 255,
inside the 4:3 view, where the original draws nothing yet (the judge's frame 2900).

Not checked: the boss rooms' graphics (the room was entered by setting `$4C`, its tiles not
loaded: its logic and lag only; BOSSPIC).

The interrupts and the hooks' charges. With every option off the game runs alone (parity exact).
With `margin_enemies` on, each of the game's instructions a hook stands in for is charged on its
own with its read and write cycles (core lot 2): an interrupt is taken at the original's boundary
and a DMC fetch on the original's cycle. Left: an interrupt the console takes after the object
loop's `INX` on the two paths that reach it by the game's own jumps, or after the blade wall
test's `LDA #0`, is taken one instruction later.

## 6. Other builds

- **Power Blade (Europe)** (`D0DF525E`, PAL): the same code but for the NMI, whose calls sit 9
  bytes further (`$F3A9`, `$F3C4`, `$F3A6`, `$F3C7`, the pads at `$F4B6`, the CHR banks at
  `$F517`); `build.py` moves those hooks after checking the bytes there, `wide.s` takes the two
  routines' addresses (`EUROPE`); every other place, the new ones included, has the USA's bytes
  (checked by the build). Pack `powerblade-europe-widescreen.zxpk`, every option; parity and lag
  checked as above.
- **Power Blade (PlayChoice-10)** (`2AC4817F` over the whole file: the USA's PRG-ROM and CHR-ROM,
  then the PlayChoice's 8 KiB INST-ROM and its PROM) and the GoodNES overdump (`0693EF87`, 128
  bytes past the CHR-ROM): Zaxnes takes a game's CRC over its PRG-ROM and CHR-ROM only
  (`data_crc`), `5CF536F4` for both: the USA's pack and decoder, no entry of their own.
- **Power Blazer (Japan)**: not done yet. It is the game Power Blade was remade from, on
  another board (mapper 33 against the USA's MMC3, its code laid out anew): of the USA
  pack's 77 hook and check places, 76 are not at the USA's offsets, and most of their bytes are
  found nowhere in it (the judge's scan with `probes/buildscan.py`): it needs a port of its own,
  with its own disassembly. The game is therefore not complete for A12.
- Translations and hacks of the GoodNES set: not done yet.

## 7. Appendices: the sources

### A. `src/wide.s`

```asm
; Power Blade (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM and the game's ROM). Its registers
; and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/powerblade.rs): the sector's
; screens, from the game's own screen data.
;
; MMC3, PRG mode 0: banks 14 and 15 fixed at $C000/$E000. The game runs in its NMI ($F35A): the
; sprites' DMA, the PPU's settings, the pads ($F4AD, at $F3A0), the sound, the frame's logic (bank
; 2 $8018) and the sprites' build (bank 6 $8000, at $F3BB); the main loop at $F1FF only stirs $22.
; The objects' logic is in banks 10 and 11 ($8000 and $A000 while it runs).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_CHARGE     = EXT + $01E    ; W: the machine runs that many cycles now (the game's time)
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the machine held through the game's code too
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
WIDE_WCHARGE    = EXT + $023    ; W: as WIDE_CHARGE, write cycles (no DMA starts on them)
WIDE_GOON       = EXT + $024    ; W: cycles of a game instruction that goes on (bit 7: writes)
WIDE_CLOCK      = EXT + $021    ; R: the machine's cycle count, low (latches the high byte)
WIDE_CLOCK_HI   = EXT + $022    ; R: its high byte
TERR_LO         = EXT + $00D    ; W: the terrain port's world column (16 pixels), low
TERR_HI         = EXT + $00E    ; W: its high byte: the request (answered at once)
TERR_KNOWN      = EXT + $00F    ; R: 1 when the column is known
TERR_ROWS       = EXT + $010    ; R: its classes, the map's rows 0-11 (the decoder's)
LAYOUT_TIMED    = $40           ; $5007 bit 6: the zone's code runs with the machine held
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, flags at +4n+1 (bit 0 grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_INVINCIBLE  = $02           ; bit 1: invincible
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: nova_attacks_4_3
OPT_HI_RESERVE  = $02           ; bit 9 (the options' high byte): margin_reserve
OPT_HI_SLOTLESS = $04           ; bit 10 (the options' high byte): margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
; The objects' margin. The game keeps an object's x on 8 bits with a page bit (bit 0 of $0413)
; and removes an object on the other page from 64 pixels past the screen's edge (bank 11 $BDF9):
; the 256 values of the other page are 128 per side, as the game's collision map ($0680, two
; pages of the nametables' ring, the screen's 256 pixels and 128 past each edge) is. The pack
; keeps the page of every object in hack RAM (WV_PG: -2 to 2, the high byte of its x on the
; screen), flipped where the game flips its bit (bank 11 $BDB6, $A24C), the game's bit 0 set
; for every page but the screen's: the objects take the whole margin the host offers, the game's
; 64 of slack kept past it, and past the map's ring they find the sector's terrain in ROM
; (terr_far, the decoder's terrain port).
OM_MAX          = 248
.ifndef RES_KEEP
RES_KEEP        = 2             ; the reserve: a margin's spawn leaves this many list slots free
.endif                          ; (a test build sets 6: every margin spawn waits)

; Hack RAM (EXT + $200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_M            = EXT + $201    ; the host's margin, rounded down to 8 (the sprites drawn)
WV_LO           = EXT + $202    ; scratch
WV_HI           = EXT + $203
WV_A            = EXT + $204
WV_B            = EXT + $205
WV_X            = EXT + $206    ; the object being drawn
WV_OAM          = EXT + $207    ; the next free OAM entry looked at (4 n)
WV_ROT          = EXT + $208    ; the first object drawn this frame (rotates)
WV_N            = EXT + $209    ; the objects left to look at
WV_CNT          = EXT + $20A    ; the metasprite's sprites left
WV_SY           = EXT + $20B    ; the object's y + 8
WV_DIR          = EXT + $20C    ; its attribute bits ($0472)
WV_FACE         = EXT + $20D    ; its facing ($0485)
WV_ATTR         = EXT + $20E    ; the attribute of the last sprite
WV_XLO          = EXT + $20F    ; the object's x on 16 bits
WV_XHI          = EXT + $210
WV_TINT         = EXT + $211    ; the object's sprites greyed
WV_MSP          = EXT + $212    ; the window: 0 the game's, 1 a margin's spawn (its page bit set)
WV_SPX          = EXT + $213    ; a sprite's x on 16 bits
WV_SPH          = EXT + $214
WV_Y            = EXT + $215    ; scratch
WV_FREE         = EXT + $216    ; free list slots
WV_SLEEP        = EXT + $220    ; per slot (19): an asleep enemy's list entry ($0498), 0 awake
WV_STYPE        = EXT + $240    ; per slot: its kind ($0400)
WV_INIT         = EXT + $260    ; per slot: its first step run (its picture set)
WV_BHI          = EXT + $280    ; per blade (slots 1-3): the high byte of its x in the margins
WV_SELECT       = EXT + $284    ; level select: Select held at the last frame
WV_CPAGE        = EXT + $285    ; a margin's enemy's flags for the child it makes now (0: none)
WV_C0           = EXT + $286    ; a time measured, in cycles (low, high)
WV_C1           = EXT + $287
WV_SA           = EXT + $288    ; the registers a step returned
WV_SX           = EXT + $289
WV_SY2          = EXT + $28A
WV_MADE         = EXT + $2E0    ; per slot (19): 1 made by a margin, not yet on the screen's page;
                                ; 2 a margin enemy's child
WV_EA           = EXT + $28D    ; the game's A at a hook's entry
WV_T0           = EXT + $28B    ; a clock mark (low, high)
WV_T1           = EXT + $28C
WV_CPG          = EXT + $2F4    ; the page of a margin's enemy for the child it makes now
WV_TXLO         = EXT + $2F5    ; a terrain query's x on the screen, 16 bits
WV_TXHI         = EXT + $2F6
WV_TY           = EXT + $2F7    ; its y
WV_LIM          = EXT + $2F8    ; OM + 64 on 16 bits: the band past each edge (low, high)
WV_LIMH         = EXT + $2F9
WV_FL           = EXT + $2FA    ; scratch of the page's flip
WV_PG           = EXT + $300    ; per slot (19): the page of its x, 0 the screen's, 1 / 2 right,
                                ; $FF / $FE left (its x on 16 bits: page x 256 + x)

; The game code the pack runs for objects the original does not have now runs with the machine
; held through it ($501F bit 0: no PPU, APU, DMC or interrupt time, the original's time untouched;
; a DMC fetch the original takes in its own code is not taken in the pack's extra code, and an
; interrupt comes at the original's instruction). XEND n: n more cycles of the game's, run
; outside the bracket, owed back ($5020). Both keep X and Y; XEND clobbers A.
.macro XBEGIN
    JSR      clock_mark
.endmacro
.macro XEND n
    LDA      #n
    JSR      owe_since
.endmacro

; The game.
RESET_GO        = $F188         ; the reset after its SEI and CLD
.ifdef EUROPE
PAD_READ        = $F4B6         ; (the European build's NMI, 9 bytes on from $F245)
.else
PAD_READ        = $F4AD         ; the NMI's read of the pads
.endif
SPRITE_BUILD    = $8000         ; bank 6: the sprites' build
SPAWN_NEXT      = $E8E7         ; the list's next entry
SPAWN_SKIP      = $E995         ; this entry left (to the next)
SPAWN_STOP      = $E919         ; the list's scan ends ($88 cleared)
SPAWN_SLOT      = $E937         ; this entry made in a slot (if one is free)
SPAWN_DONE      = $E985         ; after the entry's x and flags
COL_TAKE        = $E8F6         ; the list's entry taken (after its column's test)
DVEL_DONE       = $B788         ; bank 11: after the jump's distance (STY $00)
DVEL4_DONE      = $BC2B         ; bank 11: after the speed's JSR $BC4C
DTARGET_DONE    = $BA1F         ; bank 11: after the distance to the place beside the player
BSPAWN_DONE     = $DD23         ; a blade made: after its x
BPAGE_DONE      = $DD64         ; a blade's wall test: after its page
BDX_DONE        = $DF5B         ; a blade's homing: after Nova less the blade
BHIT_DONE       = $8C50         ; bank 0: the blades' hits, after the enemy's flags
LEVEL_DONE      = $917A         ; bank 0: the sector map, after its test of Start
BAND_KEEP       = $BDCC         ; bank 11: an object kept (its flags from its x)
REMOVE          = $C025         ; the object removed (JMP $D1A1)
CLEAR_GO        = $D1A6         ; the slot's clear, after its type's
FLIP2_GO        = $A254         ; bank 11: after a kind's own flip of its page
PMOVE_CALL      = $BD5C         ; bank 11: a projectile's move by its speed
PMOVE_OUT       = $BD8E         ; bank 11: a projectile removed (JMP $C025)
RANGE_SHOOT     = $B754         ; bank 11: the shots made (JSR $B8B7)
RANGE_NO        = $B757         ; bank 11: none
OTERR_GO        = $C07C         ; the jump to the terrain's reader (JMP $EEDC)
TERRAIN         = $EEDC         ; the terrain at A (x on the screen), Y (y), $08 the page
TERR_VALUES     = $EF4D         ; the terrain's value by its class (0, 1, 2, $80)
CLEAR_SLOT      = $D1A1
OBJ_AI          = $827A         ; bank 10: the object's step (by its kind)
SHIFT           = $BD91         ; bank 11: an object moved with the camera, its band
AIM_GO          = $8026         ; bank 10: the aim, after the object's x and y
SIDE_GO         = $8090         ; bank 10: the side, after its compare
ABSDX_GO        = $C61A         ; the distance across, after its subtraction
DVEL4           = $BC4C         ; bank 11: (A - Y) x 4, A low and $00 high
BLADE_OUT       = $DFB3         ; a blade removed (its move's caller dropped)
BLADE_OUT2      = $DF08         ; a blade removed (its step's caller dropped)
.ifdef EUROPE
NMI_GAME        = $F363         ; the game's NMI (the European build)
.else
NMI_GAME        = $F35A
.endif
IRQ_GAME        = $F20A         ; the game's IRQ (the status bar's split)
.ifdef EUROPE
CHR_BANKS       = $F517         ; the NMI's CHR banks (the European build)
.else
CHR_BANKS       = $F50E         ; the NMI's CHR banks
.endif
FRAME_END       = $C7FF         ; the NMI's last call
MODE            = $85           ; the IRQ's split: 1 in play
PAD_HELD        = $4A           ; A $80, B $40, Select $20, Start $10, Up 8, Down 4, Left 2, Right 1
PAD_PRESSED     = $48
PAD_SELECT      = $20
PAD_START       = $10
CURSOR          = $56           ; the sector map's cursor: 0-5 the sectors, 6 the gate
CURSOR_MOVE     = $9379         ; bank 0: the cursor's sound and place for $56
OBJ_TYPE        = $0400
OBJ_FLAGS       = $0413         ; bit 0 the other page, bit 7 off the screen
OBJ_SPRITE      = $0439
OBJ_DIR         = $0472
OBJ_FACING      = $0485
OBJ_ENTRY       = $0498         ; the list entry a list's object was made from
OBJ_Y           = $04BE
OBJ_X           = $04E4
CAMERA_X        = $6A           ; the camera, in pixels (high $69)
CAMERA_X_HIGH   = $69
CAMERA_COLUMN   = $6D           ; the camera's 16-pixel column
SCROLL          = $61           ; the camera's step of this frame, negated (below 0: to the right)
SPAWN_ALL       = $88           ; the list makes every entry on the screen (a start)
LIST            = $6B           ; the list (bank 6/7), entries of 4 bytes: column, kind, y, value
LIST_FIRST      = $0D           ; the list's slots: $0D-$12
LIST_END        = $13
FRAME_PTR_LO    = $8C7C         ; bank 6: an object's metasprite (objects 4-18), low and high
FRAME_PTR_HI    = $8D7C
PLAYER_PTR_LO   = $8131         ; bank 6: the player's and his blades' (0-3)
PLAYER_PTR_HI   = $8231
SPR_PTR         = $08           ; the game's scratch, free once its build is done
SPR_HIDDEN      = $F4           ; the game's y of a sprite not shown

; The game's time. The zone's code runs with the machine held ($5007 bit 6): the PPU, the
; APU and the IRQ's line stand still while it runs, so it takes none of the game's time. What is
; left is the hook's own game bytes against the game's instructions they replace. Every hook is
; a JMP (its three reads are the first three cycles of any instruction) or a JSR in place of the
; game's JSR, and its code charges the rest of the game's path, instruction by instruction
; (g_rN, g_sN, g_jsr below: the game's read and write cycles, which the machine runs as the
; zone's charge, $501E and $5023; a DMC fetch steals its cycles there as on the game's), so that
; the game's code meets the PPU and the APU on the cycle it does without the pack: the pads' read
; and its DMC fetch, the IRQ's split, the NMI's entry from the main loop and the number $22 that
; loop stirs.
; An RTS's last read is the RTS's own (Zaxnes' read_return_address): a game routine's RTS back
; into the zone is the game's six cycles, the zone's RTS out of it none.
.macro GO addr
    JMP      addr
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset (its vector, in place of $F186: SEI / CLD, then the game's reset): the margin asked
; for once and the zone's time held from then on, the only code of the widescreen with every
; option off. Its waits for the PPU ($F198, $F19D) poll $2002 every 7 cycles (LDA 4, BPL 3); the
; zone's time is the game's until the store of $5007 bit 6 is done: 18 cycles against the game's
; 4 (SEI, CLD), 14 more, two polls exactly, so the waits end on the game's own cycle and the game
; runs as without the hack. The rest (the JMP) takes no time.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #LAYOUT_TIMED
    NOP
    STA      WIDE_LAYOUT
    JMP      RESET_GO


; ---------------------------------------------------------------------------------------------
; One instruction of the game's at a time (a hook does each instruction's work, then calls its
; charge): JSR g_rN, N read cycles; JSR g_sN, a store of N cycles (N - 1 reads, then its write);
; JSR g_jsr, a JSR's six (3 reads, its 2 pushes, a read); JSR g_r0 after a hook's JSR that is the
; game's JSR. Each keeps A, X, Y and the flags; a zone JSR and RTS take no game time. The core
; takes an interrupt in the zone only at the end of a charge that ends a game instruction, polled
; on its second-to-last game cycle, and a DMC fetch halts the charge's cycles as the game's
; (WIDESCREEN-EXTENSION.md, lot WAG-CORE2): the original's boundaries and cycles.
WV_HD           = EXT + $349    ; hold_in's debt
WV_PARK         = EXT + $350    ; per slot (19): its object parked (in PK_*)
WV_INPARK       = EXT + $363    ; a parked object's pass in the loop
WV_WASPK        = EXT + $370    ; per slot: parked, back for the drawing
WV_XD           = EXT + $383    ; the brackets open (they nest)
WV_EB           = EXT + $384    ; the list's entry measured (until the next entry)
WV_RB           = EXT + $385    ; the list read on past the original's stop
WV_PKX          = EXT + $386    ; parking's scratch
WV_PKM          = EXT + $387
WV_PKN          = EXT + $388
WV_XN           = EXT + $389    ; the inner brackets' cycles owed when the outermost ends
WV_TOPKN        = EXT + $3A3    ; an object of the margins made since the last park_pend
WV_PKS          = EXT + $3A4    ; park_pend's X, Y
WV_RMV          = EXT + $3A6    ; wide_pmove: the original removes this projectile now
WV_CY           = EXT + $3A7    ; wide_pmove: the speed's carry
WV_KEEPX        = EXT + $3A8    ; a projectile parked for the game's removal (wide_clr keeps it)
WV_EA2          = EXT + $3A9    ; ai_tail's A
WV_NJ           = EXT + $3AA    ; wide_next entered by the patch's JMP
PK_BASE         = EXT + $400    ; the parked objects' fields: $0400 + 19 k + slot, at + $3000
PK_PG           = EXT + $640    ; and the pack's tables of them, per slot
PK_SLEEP        = EXT + $660
PK_STYPE        = EXT + $680
PK_INIT         = EXT + $6A0
PK_MADE         = EXT + $6C0

; A hook's entry: the zone's timeless bit ($5007 bit 6) set when it is not yet (a state made
; without the pack: the reset and wide_nmi that set it have not run), the cycles that ran unheld
; before it given back with a debt: JSR 6, PHP 3, PHA 3, LDA # 2, STA abs 4, LDA abs 4, AND # 2,
; BNE 2, LDA # 2, STA abs 4 (its write sets the bit): 32; 41 from a gate (the stub's JSR 6 and
; the BNE taken 3). Timeless, all of it is free. Keeps A, X, Y and the flags.
hold_in2:
    PHP
    PHA
    LDA      #41
    BNE      hold_go
hold_in:
    PHP
    PHA
    LDA      #32
hold_go:
    STA      WV_HD
    LDA      WIDE_LAYOUT
    AND      #LAYOUT_TIMED
    BNE      :+
    LDA      #$20 | LAYOUT_TIMED
    STA      WIDE_LAYOUT
    LDA      WV_HD
    STA      WIDE_DEBT
:   PLA
    PLP
    RTS


; The game's instructions a hook stands in for, charged one by one as the extension's rule asks
; (WIDESCREEN-EXTENSION.md, lot WAG-CORE2): an interrupt is then taken at the original's
; boundary, on the original's cycle, and a DMC fetch steals the original's cycle. g_rN: an
; instruction (or its rest) all of whose cycles are reads ($501E N); g_sN: one that ends in its
; write, N cycles in all ($5024 N-1, then $5023 1); g_jsr: a JSR (3 reads, 2 writes, 1 read).
; Keep A, X, Y and the flags.
g_r7:
    PHP
    PHA
    LDA      #7
    BNE      g_r
g_r6:
    PHP
    PHA
    LDA      #6
    BNE      g_r
g_r5:
    PHP
    PHA
    LDA      #5
    BNE      g_r
g_r4:
    PHP
    PHA
    LDA      #4
    BNE      g_r
g_r3:
    PHP
    PHA
    LDA      #3
    BNE      g_r
g_r2:
    PHP
    PHA
    LDA      #2
    BNE      g_r
g_r1:
    PHP
    PHA
    LDA      #1
g_r:
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
g_s5:
    PHP
    PHA
    LDA      #4
    BNE      g_s
g_s4:
    PHP
    PHA
    LDA      #3
    BNE      g_s
g_s3:
    PHP
    PHA
    LDA      #2
    BNE      g_s
g_s2:
    PHP
    PHA
    LDA      #1
g_s:
    STA      WIDE_GOON              ; its reads (the instruction goes on)
    LDA      #1
    STA      WIDE_WCHARGE           ; its write, the instruction's end
    PLA
    PLP
    RTS
g_jsr:
    PHP
    PHA
    LDA      #3
    STA      WIDE_GOON
    LDA      #$82
    STA      WIDE_GOON
    LDA      #1
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
; A hook entered by a JSR in place of the game's JSR (its six cycles the game's): the game's
; boundary after it, where the console takes an interrupt that came in it.
g_r0:
    PHP
    PHA
    LDA      #0
    BEQ      g_r

; ---------------------------------------------------------------------------------------------
; The zone's page 1 ($500B bits 0-5, the code at $2800-$2FFF): the slotless records and the
; reserve's take-back, called through the resident 2 KiB, which switch the page and back. They
; call only resident routines (build.py checks it).
ZONE_REG        = EXT + $00B
ZONE_P0         = $C0           ; on, its data at $3000, page 0
ZONE_P1         = $C1
call_capture:
    LDA      #ZONE_P1
    STA      ZONE_REG
    JSR      slotless_capture
    LDA      #ZONE_P0
    STA      ZONE_REG
    RTS
call_records:
    LDA      #ZONE_P1
    STA      ZONE_REG
    JSR      draw_records
    LDA      #ZONE_P0
    STA      ZONE_REG
    RTS
call_take_back:
    LDA      #ZONE_P1
    STA      ZONE_REG
    JSR      take_back
    LDA      #ZONE_P0
    STA      ZONE_REG
    RTS
call_margins:
    LDA      #ZONE_P1
    STA      ZONE_REG
    JSR      spr_margins
    LDA      #ZONE_P0
    STA      ZONE_REG
    RTS
call_eskip:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      e_skip
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_emake:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      e_make
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_frame:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      g_frame
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_terr:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      terr_far
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_level:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      level_body
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_flip:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      flip_page
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_bafter:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      blade_after
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_wwide:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      win_wide
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_pkget:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      pk_get
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_pkout:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      pk_out
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
call_pmfar:
    PHA
    LDA      #ZONE_P1
    STA      ZONE_REG
    PLA
    JSR      pm_far
    PHA
    LDA      #ZONE_P0
    STA      ZONE_REG
    PLA
    RTS
; The objects of the margins made since (a list's making, a margin enemy's children) parked
; (park_pend). Clobbers A; keeps X and Y.
call_pkpend:
    LDA      WV_TOPKN
    BEQ      :+
    LDA      #ZONE_P1
    STA      ZONE_REG
    JSR      park_pend
    LDA      #ZONE_P0
    STA      ZONE_REG
:   RTS

; C set when object X is one the original does not have now: a margin enemy's child (WV_MADE 2,
; wherever it goes: the original never makes it), a list's entry made by a margin (WV_MADE 1,
; on any page until the original makes that entry, brief item 33), or kept past the game's own
; band (on the other page, x in [$40, $C0)). Keeps X and Y.
is_extra:
    LDA      WV_OM
    BEQ      @no
    LDA      WV_MADE,X              ; a margin's child (2), or a list's entry a margin made (1):
    BNE      @yes                   ; the hack's on any page, the screen's too, until the
    LDA      OBJ_FLAGS,X            ; original makes that entry in its own slot (then dropped,
    LSR      A                      ; pk_get): its state the original's from its making
    BCC      @no
    JMP      beyond_band
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; The CPU cycles WV_C1:WV_C0 owed back to the game (the machine held as long once the zone is
; left, $5020).
owe_time:
    LDA      WV_C1
    BEQ      @low
    DEC      WV_C1
    LDA      #$FF                   ; 255 of 256
    STA      WIDE_DEBT
    INC      WV_C0
    BNE      owe_time
    INC      WV_C1
    BNE      owe_time
@low:
    LDA      WV_C0
    BEQ      :+
    STA      WIDE_DEBT
:   RTS

; The time since WV_T0:WV_T1 plus A, owed back.
owe_since:
    PHA
    LDA      WV_XD                  ; brackets nest: the outermost ends the hold, an inner
    BEQ      @none                  ; one adds its A to what is owed then
    DEC      WV_XD
    BEQ      @last
    PLA
    CLC
    ADC      WV_XN
    STA      WV_XN
    RTS
@none:
    PLA
    RTS
@last:
    LDA      #$00                   ; the game's own code runs on the machine again
    STA      WIDE_HOLD
    PLA
    CLC
    ADC      WV_XN
    STA      WV_C0
    LDA      #$00
    ADC      #$00
    STA      WV_C1
    JMP      owe_time

; A bracket opened: the machine held (the outermost).
clock_mark:
    LDA      WV_XD
    BNE      :+
    LDA      #$00
    STA      WV_XN
    LDA      #$01                   ; the machine held through the game's code ($501F bit 0):
    STA      WIDE_HOLD              ; no PPU, APU or DMC time, no interrupt, in the bracket
:   INC      WV_XD
    RTS

; A owed back to the game.
owe_a:
    STA      WIDE_DEBT
    RTS

; The game's clearing of slot X ($D1A1) for the margins (a record, the reserve), its time given
; back: the original does not clear that slot now.
clear_slot_timed:
    XBEGIN
    JSR      CLEAR_SLOT
    XEND     0
    RTS

; C set when object X is on the other page with an objects' margin (its x16 in WV_XHI:WV_XLO).
; Keeps X and Y.
far_x16:
    LDA      WV_OM
    BEQ      @no
    JSR      x16_of
    LDA      WV_XHI
    BEQ      @no
    SEC
    RTS
@no:
    CLC
    RTS

; The player less object X on 16 bits (A low, WV_HI high), the object on the other page.
player_less_x16:
    LDA      OBJ_X
    SEC
    SBC      WV_XLO
    PHA
    LDA      #$00
    SBC      WV_XHI
    STA      WV_HI
    PLA
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies; its component holds every hook below, so that with
; the option off the game runs its own code alone).

; The frame's settings (the NMI's read of the pads, $F3A0, in place of JSR $F4AD, after the
; PPU's settings and the IRQ's latch: the split's timing is the game's): the margin asked for
; (again: a state made without the hack), the host's margin M and the objects' margin OM (at most
; OM_MAX, by 8), the CPU time, the sprites' high bytes kept per page; then the game's read.
wide_nmi:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    JSR      call_frame             ; (page 1: the brackets closed)
    PHP                             ; the pads' read gets the game's A and flags
    PHA
    LDA      #$20 | LAYOUT_TIMED    ; (a state made without the pack: from here on)
    STA      WIDE_LAYOUT
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_HOST
    AND      #$F8
    STA      WV_M
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   STA      WV_OM
    CLC                             ; the band: OM + 64 past each edge
    ADC      #$40
    STA      WV_LIM
    LDA      #$00
    ADC      #$00
    STA      WV_LIMH
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clocked               ; no_slowdown: its component writes 255
    LDA      #$00                   ; none: the margins cost the game no time (owe_time)
    STA      WIDE_OVERCLOCK
@clocked:
    LDA      #$20 | LAYOUT_TIMED
    STA      WIDE_LAYOUT
    PLA
    PLP
    JMP      PAD_READ

; ---------------------------------------------------------------------------------------------
; The list's spawns. The game reads the list of the sector's row ($E8D5) each frame the camera
; moves: the entries from the camera's column on, each at its x less the camera (16 bits), are
; made in a free slot of $0D-$12 when they are at the screen's edge the camera goes to (4 pixels:
; [252, 256) going right, [0, 4) going left), or anywhere on the screen at a start ($88: a
; sector, a row, a death), each once ($0498 the entry); the read ends at the first entry past
; the screen. With an objects' margin OM, the read goes on to OM past the screen, and the edges
; the entries are made at are also those of the wide view ([256 + OM - 4, 256 + OM) going right,
; [-OM, -OM + 4) going left, every entry of the wide view at a start); the game's own edges stay:
; an entry the margins did not make (the reserve, a slot short) is made there, as the original
; makes it.

; The list's first entry ($E8F2, in place of CMP $6D / BCC $E8E7, with A the entry's column):
; the entries from the column of the camera less OM on.
wide_col:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    STA      WV_A
    LDA      WV_OM
    BEQ      @game
    LDA      CAMERA_X               ; (camera - OM) / 16, 0 below 0
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    SBC      #$00
    BCC      @wtake                 ; below 0: every column
    LSR      A
    ROR      WV_LO
    LSR      A
    ROR      WV_LO
    LSR      A
    ROR      WV_LO
    LSR      A
    ROR      WV_LO
    LDA      WV_A
    CMP      WV_LO
    BCC      @skip
@wtake:
    LDA      WV_A                   ; left of the original's column: the original skips it
    CMP      CAMERA_COLUMN
    BCS      @take
    JSR      call_eskip             ; (page 1: its 13 cycles, the entry's bracket opened)
    LDA      WV_A
    GO       COL_TAKE
@take:
    JSR      g_r2                      ; CMP zp 3, BCC 2: 5 reads, the JMP's 3 and 2
    LDA      WV_A
    GO       COL_TAKE
@game:
    LDA      WV_A
    CMP      CAMERA_COLUMN
    BCS      @take
@skip:
    JSR      g_r3                      ; CMP zp 3, BCC taken 3: on to the list's next entry
    GO       SPAWN_NEXT

; The edges ($E90C, in place of SEC / SBC $6A / STA $01 / LDA $00 / SBC $69 / BEQ / BMI, A and
; $00 the entry's x): the entry's x less the camera, $01 low and A high; then the entry made, left
; or the read ended.
; Each of the game's instructions charged after its work (the JMP is the SEC and the SBC's first
; read).
wide_window:
    JSR      hold_in
    SEC
    SBC      CAMERA_X
    JSR      g_r0                   ; SBC zp: the patch's JMP (the SEC the game's, at $E90C)
    STA      $01
    JSR      g_s3                   ; STA zp
    LDA      $00
    JSR      g_r3                   ; LDA zp
    SBC      CAMERA_X_HIGH
    JSR      g_r3                   ; SBC zp
    STA      WV_HI
    LDA      #$00
    STA      WV_MSP
    LDA      WV_HI
    BEQ      :+
    JSR      g_r2                   ; BEQ not taken
    LDA      WV_OM
    BEQ      @off
    JMP      @wide
@off:
    LDA      WV_HI                  ; no objects' margin: the game's BMI
    BPL      @stop
    JMP      @skip
:   JSR      g_r3                   ; BEQ taken
    LDA      WV_RB                  ; past the original's stop (an earlier entry past the 4:3
    BEQ      @screen                ; screen, the lists not sorted by column): the original never
    JMP      @far_skip              ; reaches this one, it is not made at the game's edge
@screen:
    LDA      SCROLL                 ; the game's: on the screen, at the edge the camera goes to
    JSR      g_r3                   ; LDA zp
    BPL      @screen_left
    JSR      g_r2                   ; BPL not taken
    LDA      $01
    JSR      g_r3
    CMP      #$FC
    JSR      g_r2
    BCC      :+
    JSR      g_r3                   ; BCS taken: to $E937
    JMP      @make
:   JSR      g_r2                   ; BCS not taken
    JSR      g_r3                   ; BCC taken
@start:
    LDA      SPAWN_ALL
    JSR      g_r3
    BEQ      :+
    JSR      g_r3                   ; BNE taken: to $E937 (a start)
    JMP      @make
:   JSR      g_r2                   ; BNE not taken
    JSR      g_r3                   ; JMP $E995
    GO       SPAWN_SKIP
@screen_left:
    JSR      g_r3                   ; BPL taken
    LDA      $01
    JSR      g_r3
    CMP      #$04
    JSR      g_r2
    BCS      :+
    JSR      g_r3                   ; BCC taken: to $E937
    JMP      @make
:   JSR      g_r2                   ; BCC not taken
    JMP      @start
@make:
    LDA      WV_OM
    BEQ      :+
    JSR      call_take_back         ; the reserve: a slot for the game's own entry
:   GO       SPAWN_SLOT
@stop:
    LDA      WV_RB                  ; past the original's stop: the read ends here
    BEQ      :+
    JMP      read_end
:   JSR      g_r2                   ; BMI not taken: to $E919
    GO       SPAWN_STOP
@skip:
    JSR      g_r3                   ; BMI taken: to $E995
    GO       SPAWN_SKIP
@wide:
    JSR      call_wwide             ; (page 1)
    CMP      #1
    BEQ      @skip
    BCC      @stop
    CMP      #3
    BNE      @far_skip
    LDA      #$01
    STA      WV_MSP
    JSR      call_emake             ; (page 1: the original's skip charged, the making measured)
    GO       SPAWN_SLOT
@far_skip:
    JSR      g_r3                   ; BMI taken
    GO       SPAWN_SKIP

; The list's next entry (fixed bank $E8EC, in place of LDA ($6B),Y / CMP #$FF, its BEQ kept): the
; last entry's bracket closed (an entry the original skipped, a margin's making); the list's end
; past the original's stop ends the read here.
wide_ent:
    JSR      hold_in
    JSR      call_pkpend            ; the entry the margins made
    LDA      WV_EB
    BEQ      :+
    LDA      #$00
    STA      WV_EB
    XEND     0
    LDA      WV_XD                  ; the bracket's end: the hook's JMP (the LDA (zp),Y's first
    BNE      :+                     ; three cycles) ran held in it, the original's
    JSR      g_r3
:   TYA                             ; LDA (zp),Y 5 (6 across a page), CMP # 2: the JMP 3
    CLC
    ADC      LIST
    BCC      :+
    JSR      g_r1
:   LDA      (LIST),Y
    JSR      g_r2
    CMP      #$FF
    JSR      g_r2
    BNE      :+
    LDA      WV_RB
    BNE      read_end
    LDA      #$FF
    CMP      #$FF                   ; (Z set: the game's BEQ to its end)
:   GO       $E8F0
; The read ended past the original's stop: its $E919 (LDA #0 / STA $88 / RTS) done here, the time
; since the original's stop owed (the original's own charged there).
read_end:
    LDA      WV_EB
    BEQ      :+
    LDA      #$00
    STA      WV_EB
    XEND     0
:   LDA      #$00
    STA      SPAWN_ALL
    STA      WV_RB
    XEND     0
    LDA      #$00
    RTS

; The entry made in slot X ($E977, in place of LDA $01 / STA $04E4,X / LDA $88 / BNE / LDA #$80 /
; STA $0413,X): its x on the screen; off the screen ($0413 bit 7) but at a start, as the game's;
; a margin's spawn on the other page (bit 0 too), asleep with margin_freeze.
wide_spawned:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    LDA      $01                    ; (the JMP is the LDA zp)
    STA      OBJ_X,X
    JSR      g_s5                   ; STA abs,X
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_INIT,X
    STA      WV_MADE,X
    STA      WV_PG,X
    LDA      WV_MSP
    BNE      @margin
    LDA      SPAWN_ALL
    JSR      g_r3                   ; LDA zp
    BNE      :+
    JSR      g_r2                   ; BNE not taken
    LDA      #$80
    JSR      g_r2                   ; LDA #
    STA      OBJ_FLAGS,X
    JSR      g_s5                   ; STA abs,X
    GO       SPAWN_DONE
:   JSR      g_r3                   ; BNE taken (a start)
    GO       SPAWN_DONE
@margin:
    LDA      #$00
    STA      WV_MSP
    LDA      WV_HI                  ; its page: 1 right, $FF left
    STA      WV_PG,X
    LDA      #$01
    STA      WV_MADE,X
    STA      WV_TOPKN
    LDA      #$81
    STA      OBJ_FLAGS,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      $02                    ; the entry (the game puts it in $0498 next)
    STA      WV_SLEEP,X
    LDA      OBJ_TYPE,X
    STA      WV_STYPE,X
:   GO       SPAWN_DONE

; The entry not made (the slot search's two JMP $E993, $E94E and $E95A, in place of the JMP: no
; slot free, or the entry in a slot already): a margin's making ends there, its time owed. The
; hook's JMP is the game's JMP; the game's LDX $02 at $E993 is charged.
wide_fail:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    LDA      WV_MSP
    BEQ      :+
    LDA      #$00
    STA      WV_MSP
:   LDX      $02                    ; the game's LDX zp at $E993 (the JMP is the game's JMP)
    JSR      g_r3
    GO       SPAWN_SKIP

; A slot cleared (the game's $D1A1, in place of LDA #$00 / STA $0400,X): its page the screen's.
wide_clr:
    JSR      hold_in
    LDA      #$00                   ; (at $D1A3, the LDA # the game's) STA abs,X: the JMP 3, 1, 1
    STA      WV_PG,X
    STA      WV_MADE,X
    CPX      WV_KEEPX               ; a projectile just parked (wide_pmove): kept parked
    BNE      :+
    LDA      #$FF
    STA      WV_KEEPX
    LDA      #$00
    BEQ      :++
:   STA      WV_PARK,X              ; (a stage's clear: no object of a margin kept)
:   STA      OBJ_TYPE,X
    JSR      g_s2                   ; (its STA's last read and its write)
    GO       CLEAR_GO

; ---------------------------------------------------------------------------------------------
; The objects' pages. The game keeps a page bit per object (bit 0 of $0413), flipped when its x
; wraps (bank 11 $BDB6 the camera's move and the speed's, $A24C a kind's own): two pages, the
; screen's and one 256 pixels off, which it reads as right of the screen below $80 and left of it
; from $80. The pack keeps the page itself (WV_PG, -2 to 2), so that the objects take the whole
; margin: the game's bit stays set on every page but the screen's (an object two pages off is
; still off the screen to the game: it touches nothing, makes nothing unless awake).

; A: object X's page (0, 1, 2, $FF, $FE), Z set on the screen's, N set left. An object the pack
; has not seen take its page (a state made without the pack, one the game made on the other page
; itself) takes the game's side: below $80 right. Keeps X and Y.
get_h:
    LDA      OBJ_TYPE,X
    BEQ      @screen
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      @screen
    LDA      WV_PG,X
    BNE      @done
    LDA      OBJ_X,X
    BMI      :+
    LDA      #$01
    STA      WV_PG,X
    RTS
:   LDA      #$FF
    STA      WV_PG,X
@done:
    RTS
@screen:
    LDA      #$00
    STA      WV_PG,X
    RTS

; The page flipped (bank 11 $BDB6, in place of the game's flip of bit 0, 22 bytes, then $BDCC):
; x has just wrapped: below $80 to the right (the page up), from $80 to the left. The game's bit 0
; is set for every page but the screen's. Its paths: from the screen's page 21 reads and the
; store's write, from the other 19 and the write.
wide_flip:
    JSR      hold_in
    JSR      g_r1                   ; LDA abs,X: its last read
    JSR      g_r2                   ; AND #
    LDA      OBJ_FLAGS,X
    LSR      A
    BCS      :+
    JSR      g_r2                   ; BNE not taken
    JSR      g_r4                   ; LDA abs,X
    JSR      g_r2                   ; ORA #
    JSR      g_r3                   ; BNE taken
    JMP      @go
:   JSR      g_r3                   ; BNE taken
    JSR      g_r4                   ; LDA abs,X
    JSR      g_r2                   ; AND #
@go:
    JSR      call_flip
    JSR      g_s5                   ; STA abs,X
    GO       BAND_KEEP

; A kind's own flip (bank 11 $A24C, in place of LDA $0413,X / EOR #$01 / STA $0413,X): 10 reads
; and the store's write.
wide_flip2:
    JSR      hold_in
    JSR      g_r1                   ; LDA abs,X: its last read
    JSR      g_r2                   ; EOR #
    JSR      call_flip
    JSR      g_s5                   ; STA abs,X
    GO       FLIP2_GO


; C set when object X is past the original's band (64 pixels past an edge): on page 1 with x at
; $40 or more (256 + 64 on), on page -1 with x below $C0 (-64 off), or two pages off. Keeps X and Y.
beyond_band:
    JSR      get_h
    BEQ      @no
    CMP      #$01
    BEQ      @one
    CMP      #$FF
    BNE      @yes
    LDA      OBJ_X,X                ; page -1: [-64, 0) within
    CMP      #$C0
    BCS      @no
    BCC      @yes
@one:
    LDA      OBJ_X,X                ; page 1: [256, 320) within
    CMP      #$40
    BCC      @no
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; C set when the 16-bit x WV_XHI:WV_XLO is within the band: [-(OM + 64), 256 + OM + 64).
in_band:
    LDA      WV_XHI
    BMI      @left
    LDA      WV_XHI                 ; right: x - 256 < OM + 64
    BEQ      @yes                   ; on the screen
    SEC
    SBC      #$01
    CMP      WV_LIMH
    BCC      @yes
    BNE      @no
    LDA      WV_XLO
    CMP      WV_LIM
    BCC      @yes
@no:
    CLC
    RTS
@left:
    LDA      #$00                   ; left: -x <= OM + 64
    SEC
    SBC      WV_XLO
    STA      WV_LO
    LDA      #$00
    SBC      WV_XHI
    CMP      WV_LIMH
    BCC      @yes
    BNE      @no
    LDA      WV_LIM
    CMP      WV_LO
    BCC      @no
@yes:
    SEC
    RTS

; Object X's x on 16 bits in WV_XHI:WV_XLO (its page and x). Keeps X and Y.
x16_of:
    JSR      get_h
    STA      WV_XHI
    LDA      OBJ_X,X
    STA      WV_XLO
    RTS

; ---------------------------------------------------------------------------------------------
; The terrain past the map's ring (REQUIREMENTS D31). The game keeps the terrain of two pages of
; the nametables' ring ($0680: the screen's 256 pixels and 128 past each edge, written as the
; camera goes, $EE6B); an object farther out reads the terrain of a column 512 pixels off. Past
; [-112, 368) on the screen (16 pixels kept for the columns being written) the pack asks the
; decoder's terrain port for the column (the sector's screens in ROM, classed as the column
; writer classes them) and answers as the game's reader ($EEDC) does.

; C set when the screen x WV_TXHI:WV_TXLO is past the ring.
is_far:
    LDA      WV_TXHI
    BEQ      @near
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @far
    LDA      WV_TXLO
    CMP      #$90
    BCS      @near
    BCC      @far
@right:
    LDA      WV_TXLO
    CMP      #$70
    BCC      @near
@far:
    SEC
    RTS
@near:
    CLC
    RTS

; An object's terrain (bank 11 $BF1A, the end of $BEE8, in place of JMP $C07C: A and $10 the x
; on the screen, the object's x plus the offset, $08 its page bit flipped when that wrapped, Y the
; y): the game's reader within the ring (the JMP for the JMP: no charge). The x on 16 bits: the
; object's page, one up when the offset wrapped x below the object's, one down above it.
wide_oterr:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    PHA
    LDA      WV_OM
    BEQ      @game
    JSR      get_h
    STA      WV_TXHI
    LDA      $08
    EOR      OBJ_FLAGS,X
    LSR      A
    BCC      :++
    LDA      $10
    CMP      OBJ_X,X
    BCS      :+
    INC      WV_TXHI
    BNE      :++
    BEQ      :++
:   DEC      WV_TXHI
:   LDA      WV_TXHI
    BEQ      @game
    LDA      $10
    STA      WV_TXLO
    JSR      is_far
    BCC      @game
    PLA
    JSR      call_terr
    RTS
@game:
    PLA
    JMP      OTERR_GO

; A blade's wall (fixed bank $DD79, in place of JSR $EEDC, A its x, Y its y): past the ring, the
; sector's terrain (nova_attacks_4_3 off).
wide_bterr:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    PHA
    JSR      blades_wide
    BCC      @game
    LDA      WV_BHI,X
    BEQ      @game
    STA      WV_TXHI
    PLA
    STA      WV_TXLO
    JSR      is_far
    BCS      :+
    LDA      WV_TXLO
    JMP      TERRAIN
:   JSR      call_terr
    RTS
@game:
    PLA
    JMP      TERRAIN

; ---------------------------------------------------------------------------------------------
; The removal band (bank 11 $BDF9, in place of LDA $04E4,X / CMP #$40 / BCC $BDCC / CMP #$C0 /
; BCS $BDCC / JMP $C025): an object on the other page is removed from 64 pixels past the
; screen's edges, x in [$40, $C0); with OM, from 64 + OM past them, its page the pack's.
; The game's paths (its branches to $BDCC cross a page: 4 cycles), all reads: kept on the right
; 10 cycles, on the left 14, removed 15 (charged as the original's x gives them). An object the
; original removes and the pack keeps is parked there and the game's removal runs on its empty
; slot: the original's step from then on, the object back for its pass from the next frame.
wide_band:
    JSR      hold_in
    LDA      #$00
    STA      WV_RMV
    LDA      OBJ_X,X                ; (a charge per instruction of the game's: an interrupt
    CMP      #$40                   ; that comes in one is taken at its end, as on the console)
    BCS      :+
    JSR      g_r1                      ; LDA abs,X: its last read
    JSR      g_r2                      ; CMP #
    JSR      g_r4                      ; BCC taken, the page crossed
    JMP      @test
:   CMP      #$C0
    BCC      :+
    JSR      g_r1
    JSR      g_r2
    JSR      g_r2                      ; BCC not taken
    JSR      g_r2                      ; CMP #
    JSR      g_r4                      ; BCS taken, the page crossed
    JMP      @test
:   JSR      g_r1
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2                      ; BCS not taken
    JSR      g_r3                      ; JMP $C025
    INC      WV_RMV                    ; (the original removes it)
@test:
    JSR      x16_of
    JSR      in_band
    BCC      @remove
    LDA      WV_RMV                 ; kept where the original removes it (the game's own until
    BEQ      :+                     ; now): parked, and the game's removal run on its empty slot
    LDA      WV_INPARK              ; at the original's cycles (wide_clr leaves it parked)
    BNE      :+
    JSR      call_pkout
    STX      WV_KEEPX
    GO       REMOVE
:   GO       BAND_KEEP
@remove:
    LDA      #$00
    STA      WV_PG,X
    GO       REMOVE

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An entry of the list a margin made
; (on the other page, past where the game makes it) runs its first step, which sets its picture,
; then waits, its step not run, until it is on the screen's page (bit 0 of $0413 clear: the
; screen's edge the game makes it at); it moves with the scroll (bank 10 $824B, before its step)
; and is removed past the band as any object.

; The object loop's step of slot X (bank 10 $8271, in place of JSR $827A). The step is called
; from here and returns here: its time is measured for
; an object the original does not have now (is_extra), and given back (owe_time), so that the
; margins cost the game no time; the margin's child page (WV_CPAGE) is cleared around it.
wide_ai:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    PHP                             ; the step gets the game's A and flags
    STA      WV_EA
    LDA      #$00
    STA      WV_CPAGE
    LDA      WV_SLEEP,X
    BEQ      @run
    CMP      OBJ_ENTRY,X            ; still the same entry?
    BNE      @wake
    LDA      OBJ_TYPE,X
    CMP      WV_STYPE,X
    BNE      @wake
    LDA      OBJ_FLAGS,X            ; on the screen's page: awake
    AND      #$01
    BEQ      @wake
    LDA      WV_INIT,X
    BNE      @sleep
    LDA      #$01
    STA      WV_INIT,X
    JMP      @run
@sleep:
    JSR      is_extra_np            ; the loop's call costs the original nothing for it
    BCC      :+
    LDA      #18                    ; the JSR and the loop's work for a slot in use
    STA      WIDE_DEBT
:   LDA      WV_EA
    PLP
    JMP      ai_tail
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JSR      is_extra_np
    BCS      @extra
    LDA      WV_EA
    PLP
    JSR      OBJ_AI                 ; (its RTS's last cycle is the zone's, the zone's RTS's the
    PHP                             ; game's: the original's six)
    PHA
    LDA      #$00
    STA      WV_CPAGE
    PLA
    PLP
    JMP      ai_tail
@extra:
    XBEGIN                          ; the step's time
    LDA      WV_EA
    PLP
    JSR      OBJ_AI
    PHP
    STA      WV_SA
    STX      WV_SX
    STY      WV_SY2
    XEND     18                     ; the JSR 6 and the loop's work 12
    LDA      #$00
    STA      WV_CPAGE
    LDY      WV_SY2
    LDX      WV_SX
    LDA      WV_SA
    PLP
; The step's end: the loop's INX at $8274 is the game's next instruction, done here so that it is
; charged alone (the patch's JMP at $8274 would hold the INX and the CPX's first read as one).
ai_tail:
    STA      WV_EA2
    PLA                             ; (the patch's JSR's return, $8274)
    PLA
    LDA      WV_EA2
    JMP      wn_nojmp

; The object loop's move of slot X with the camera and its band (bank 10 $824B, in place of
; JSR $BD91): for an object the original does not have now, its time given back.
wide_shift:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    PHP
    STA      WV_EA
    JSR      is_extra_np
    BCS      @extra
    LDA      WV_EA
    PLP
    JMP      SHIFT
@extra:
    XBEGIN
    LDA      WV_EA
    PLP
    JSR      SHIFT
    PHP
    STA      WV_SA
    STX      WV_SX
    STY      WV_SY2
    XEND     6                      ; the JSR
    LDY      WV_SY2
    LDX      WV_SX
    LDA      WV_SA
    PLP
    RTS


; ---------------------------------------------------------------------------------------------
; Parking (brief item 27). An object the original does not have now (is_extra) leaves its slot to
; the game between its own passes: at the end of its pass in the object loop (bank 10 $8274) its
; 29 fields ($0400 + 19 k) and the pack's tables of it go to hack RAM, its slot cleared as the
; game's clear leaves it ($D1A1: all 0), so that every loop of the game over the slots (the
; sprites' build, the list's slots, the free slot's search, the touch and blade tests) meets the
; original's empty slot at the original's cycles. At its slot's turn in the loop ($8246) it comes
; back for its pass, the original's empty slot charged, and its whole pass measured and owed
; (WV_INPARK: the step's and the move's own brackets left to it); its touch and blade tests at the
; touch loop (bank 0 $8844) run for it too, measured and owed. A slot the game took meanwhile (its
; own spawn, a child): the object moves to a free slot, or is dropped if none is free or the game
; made its list entry itself.
is_extra_np:
    LDA      WV_INPARK
    BEQ      :+
    CLC
    RTS
:   JMP      is_extra

; The loop's slot test (bank 10 $8246, in place of LDA $0400,X, its BEQ kept).
wide_loop:
    JSR      hold_in
    LDA      WV_PARK,X
    BEQ      @live
    JSR      call_pkget             ; C clear: the object back in its slot
    BCS      @live
    JSR      g_r1                   ; the original's empty slot: LDA abs,X, BEQ taken to $8274
    JSR      g_r3
    LDA      #$01
    STA      WV_INPARK
    XBEGIN
    LDA      OBJ_TYPE,X             ; (not 0)
    JMP      $8249
@live:
    LDA      OBJ_TYPE,X
    JSR      g_r1
    BNE      :+
    JSR      g_r3                   ; BEQ taken: the empty slot's INX next, here
    JMP      wn_nojmp
:   GO       $8249

; The loop's next slot (bank 10 $8274, in place of INX / CPX #$13 / BNE $8246): a parked
; object's pass owed; an object the original does not have parked.
wide_next:
    JSR      hold_in
    LDA      #$01                   ; entered by the patch's JMP (INX, the CPX's first read)
    BNE      wn_go
wn_nojmp:                           ; from the step's end or an empty slot: the INX not run yet
    LDA      #$00
wn_go:
    STA      WV_NJ
    LDA      WV_INPARK
    BEQ      :+
    LDA      #$00
    STA      WV_INPARK
    XEND     0
    LDA      WV_NJ
    BEQ      :+
    JSR      g_r3                   ; the hook's JMP (INX, the CPX's first read): run held
:   JSR      call_pkpend            ; its children of the margins
    LDA      OBJ_TYPE,X
    BEQ      :+
    JSR      is_extra
    BCC      :+
    JSR      call_pkout
:   INX                             ; INX 2, CPX # 2, BNE $8246, each charged alone
    CPX      #$13
    PHP
    LDA      WV_NJ
    BEQ      :+
    JSR      g_r1                   ; CPX #'s last read (the JMP: the INX and its first)
    JMP      :++
:   JSR      g_r2                   ; INX
    JSR      g_r2                   ; CPX #
:   PLP
    GO       $8277                  ; the game's own BNE (a taken branch's early poll the
                                    ; console's: a charge cannot give it)

; The touch loop's call for slot X (bank 0 $8844, in place of JSR $8851, the next JSR $8C1D the
; game's): the game's touch test of the slot as it is; a parked object's touch and blade tests
; then, measured and owed.
wide_tb:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    JSR      $8851
    PHP
    PHA
    LDA      WV_PARK,X
    BEQ      @done
    JSR      call_pkget
    BCS      @done
    XBEGIN
    JSR      $8851
    JSR      $8C1D
    XEND     0
    LDA      OBJ_TYPE,X
    BEQ      @done
    JSR      is_extra
    BCC      @done
    JSR      call_pkout
@done:
    PLA
    PLP
    RTS

; ---------------------------------------------------------------------------------------------
; The game's own sleep off the screen (D27). An enemy's step tests its flags ($0413) before it
; makes a shot or a child, runs a timer, or turns at the screen's edge: off the screen or on the
; other page it does none of these. With margin_freeze off, an awake enemy in the margins does them
; as on the screen (with it on, this is the game's "asleep"): each of those tests (wide_gate, in
; place of LDA $0413,X, its branch kept) reads 0 for it, and a child it then makes is put on its
; page (wide_slot: the free slot's flags its parent's, its x the parent's low byte): its true place.
gate:
    JSR      hold_in2               ; (a gate is entered by the stub's JSR)
    JSR      g_r1                      ; LDA abs,X 4: the JMP 3 and 1
    LDA      OBJ_FLAGS,X
    BEQ      @done
    AND      #$7E
    BNE      @flags
    LDA      WV_OM
    BEQ      @flags
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @flags
    LDA      OBJ_FLAGS,X            ; a margin's enemy: on the screen to its step
    STA      WV_CPAGE
    JSR      get_h
    STA      WV_CPG
    LDA      #$00
    RTS
@flags:
    LDA      OBJ_FLAGS,X
@done:
    RTS

.macro GATE back
    JSR      gate
    JMP      back
.endmacro
wide_gate_820d: GATE $8210
wide_gate_85d4: GATE $85D7
wide_gate_8722: GATE $8725
wide_gate_895c: GATE $895F
wide_gate_8dae: GATE $8DB1
wide_gate_8eea: GATE $8EED
wide_gate_8f49: GATE $8F4C
wide_gate_9180: GATE $9183
wide_gate_9227: GATE $922A
wide_gate_96d0: GATE $96D3
wide_gate_99d4: GATE $99D7
wide_gate_9d51: GATE $9D54
wide_gate_b744: GATE $B747
wide_gate_b76a: GATE $B76D
wide_gate_b7d3: GATE $B7D6
wide_gate_bb40: GATE $BB43
wide_gate_bb77: GATE $BB7A
wide_gate_bbd1: GATE $BBD4

; A shooter's range (bank 11 $B749, after the gate $B744, in place of LDA $04E4,X / CMP #$10 /
; BCC $B757 / CMP #$F0 / BCS $B757): it shoots within [$10, $F0) of the screen. An awake enemy of
; the margins (the gate open, margin_freeze off) shoots within the same distance of the wide
; view's edges, its x on 16 bits: [$10 - OM, $F0 + OM). On the screen's page, the game's.
wide_range:
    JSR      hold_in
    JSR      get_h
    BNE      @wide
    LDA      OBJ_X,X
    JSR      g_r1                   ; LDA abs,X: its last read
    CMP      #$10
    JSR      g_r2
    BCS      :+
    JSR      g_r3                   ; BCC taken
    GO       RANGE_NO
:   JSR      g_r2                   ; BCC not taken
    CMP      #$F0
    JSR      g_r2
    BCC      :+
    JSR      g_r3                   ; BCS taken
    GO       RANGE_NO
:   JSR      g_r2                   ; BCS not taken
    GO       RANGE_SHOOT
@wide:
    STA      WV_XHI
    JSR      g_r6
    LDA      OBJ_X,X                ; x + OM >= $10
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      WV_XHI
    ADC      #$00
    BMI      @no
    BNE      :+
    LDA      WV_LO
    CMP      #$10
    BCC      @no
:   LDA      OBJ_X,X                ; x - OM < $F0
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      WV_XHI
    SBC      #$00
    BMI      @yes
    BNE      @no
    LDA      WV_LO
    CMP      #$F0
    BCS      @no
@yes:
.ifdef CHK
    INC      EXT + $3F9             ; (test build: a margin's shooter fires)
.endif
    GO       RANGE_SHOOT
@no:
    GO       RANGE_NO

; A projectile's move (bank 11 $BD3F, after JSR $BD5C, the x moved by its speed with no page of
; its own, A the x, C its carry: in place of CMP #$F0 / BCS $BD8E / CMP #$10 / BCC $BD8E / RTS): the
; game removes it past [$10, $F0) of the screen, on 8 bits (a shot of the margins would go at its
; page's x $10). With an objects' margin, its x on 16 bits: its page moved when x wrapped (the speed
; $0530 up or down), the game's bits set from it as $BDCC sets them, and removed past
; [$10 - OM, $F0 + OM) of the wide view.
wide_pmove:
    JSR      hold_in
    PLA                             ; (the patch's JSR in place of the game's JSR $BD5C at $BD3C:
    PLA                             ; its return dropped, the game's move called from here)
    JSR      g_r0
    JSR      PMOVE_CALL
    PHP
    STA      WV_SA
    LDA      WV_OM
    BNE      @wide
    LDA      WV_SA
    PLP
    CMP      #$F0                   ; the game's
    JSR      g_r2
    BCS      @out5
    JSR      g_r2                   ; BCS not taken
    CMP      #$10
    JSR      g_r2
    BCC      @out9
    JSR      g_r2                   ; BCC not taken
    JSR      g_r6                   ; RTS
    RTS
@out5:
    JSR      g_r3                   ; BCS taken
    GO       PMOVE_OUT
@out9:
    JSR      g_r3                   ; BCC taken
    GO       PMOVE_OUT
@wide:
    LDA      #$00
    STA      WV_RMV
    LDA      WV_SA                  ; the game's tests of its 8-bit x, charged
    CMP      #$F0
    JSR      g_r2
    BCS      :+
    JSR      g_r2
    JSR      g_r2
    CMP      #$10
    BCC      :++
    JSR      g_r2
    JSR      g_r6
    JMP      :++++
:   JSR      g_r3
    JMP      :++
:   JSR      g_r3
:   LDA      #$02                   ; the original removes it here: kept, it is the margins'
    STA      WV_MADE,X
    STA      WV_RMV
:   PLP                             ; the speed's carry, for its page (pm_far, page 1)
    LDA      #$00
    ROL      A
    STA      WV_CY
    JSR      call_pmfar
    BCS      @keep
@gone:
    LDA      #$00
    STA      WV_PG,X
    GO       PMOVE_OUT
@keep:
    LDA      WV_RMV                 ; the original removes it now (the game's own until now):
    BEQ      :+                     ; parked, and the game's removal run on its empty slot at the
    LDA      WV_INPARK              ; original's cycles (wide_clr leaves it parked)
    BNE      :+
    JSR      call_pkout
    STX      WV_KEEPX
    GO       PMOVE_OUT
:   LDA      OBJ_X,X
    RTS

; The free slot for a child (fixed bank $C653, in place of LDX #$04 / LDA $0400,X, the search of
; slots 4-12): the game's search, its time charged as the game's (13 cycles a slot looked at, 15
; for the one found, its CLC and RTS 8, less the JMP's 3: 13 n + 14; none free: 123); the slot
; found takes the child's page (WV_CPAGE, kept for the step's other children).
wide_slot:
    JSR      hold_in
    JSR      g_r0                   ; (at $C0AC: the patch's JMP is the game's JMP $C653)
    JSR      g_r2                   ; LDX #
    LDA      #$04
    STA      WV_LO
    LDX      #$04
@loop:
    LDA      WV_LO                  ; LDA abs,X
    STA      WIDE_CHARGE
    LDA      #$04
    STA      WV_LO
    LDA      OBJ_TYPE,X
    BEQ      @found
    JSR      g_r2                   ; BEQ not taken
    INX
    JSR      g_r2
    CPX      #$0D
    JSR      g_r2
    BEQ      @none
    JSR      g_r3                   ; BNE taken
    JMP      @loop
@none:
    JSR      g_r2                   ; BNE not taken
    JSR      g_r2                   ; SEC
    JSR      g_r6                   ; RTS
    LDA      OBJ_TYPE + $0C         ; the game's last slot looked at, its compare's flags
    CPX      #$0D
    SEC
    RTS
@found:
    JSR      g_r3                   ; BEQ taken
    JSR      g_r2                   ; CLC
    JSR      g_r6                   ; RTS
    LDA      #$00
    STA      WV_MADE,X
    STA      WV_PG,X
    LDA      WV_CPAGE
    BEQ      :+
    STA      OBJ_FLAGS,X
    LDA      WV_CPG                 ; its parent's page
    STA      WV_PG,X
    LDA      #$02                   ; a margin's child: the original never has it
    STA      WV_TOPKN
    STA      WV_MADE,X              ; (WV_CPAGE kept: every child of the step is the margin's,
:   CLC                             ; a shooter's four; wide_ai clears it after the step)
    RTS

; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). An asleep enemy gives its slot back: at the sprites'
; build after its first step, its picture (its world x, y, frame, attributes, facing) is kept in a
; record and the slot freed as the game frees one ($D1A1). Each build draws the records with the
; game's metasprites; a record past the band (OM + 64 past an edge) is dropped, as the game
; drops the object; the margins' edges do not make an entry that has a record, and the game's own
; edge makes it, awake, where the original does (the record then dropped: a slot holds its entry).

SL_SIZE         = 6
WV_RID          = EXT + $290    ; the records: the list entry (0: free),
WV_RXLO         = EXT + $298    ; the world x,
WV_RXHI         = EXT + $2A0
WV_RY           = EXT + $2A8    ; the y, the frame, the attributes, the facing
WV_RSPR         = EXT + $2B0
WV_RDIR         = EXT + $2B8
WV_RFACE        = EXT + $2C0
WV_RSECT        = EXT + $2C8    ; the sector and row of the records
WV_RROW         = EXT + $2C9
WV_RI           = EXT + $2CA    ; the record looked at
SECTOR          = $2A
ROW             = $2B

; ---------------------------------------------------------------------------------------------
; The objects' distances to the player. The game takes an object's x less the player's on 8 bits
; (the player is always on the screen's page); an object on the other page is 256 pixels off.
; With an objects' margin, these tests take the object's x on 16 bits (x16): on the other page,
; x + 256 below $80 (right), x - 256 from $80 (left). Without one, or for an object on the
; screen's page, the game's own code. The object's off-screen tests ($0413) are the game's: an
; object off the screen moves and turns as in the original, and makes no shot or child (those
; take its parent's 8-bit x without its page: bank 10 $8722, $8DAE, ...).

; The aim (bank 10 $801E, in place of LDA $04E4,X / STA $04 / LDA $04BE,X / STA $05): the
; distances across ($00) and down ($01), the sides (Y bits 0 and 1, $02 and $03) and the longer
; axis (A, the other in $04), as the game's routine gives them; for an object on the other page
; the distance across is 255 (it is 256 or more), its side the object's.
wide_aim:
    JSR      hold_in
    JSR      far_x16
    BCS      @far
    LDA      OBJ_X,X                ; the game's (its STA $05 at $8026 the game's own)
    JSR      g_r1                   ; LDA abs,X: its last read
    STA      $04
    JSR      g_s3                   ; STA zp
    LDA      OBJ_Y,X
    JSR      g_r4                   ; LDA abs,X
    GO       AIM_GO
@far:
    JSR      g_r1                   ; the game's 11 cycles to $8026, and its STA $05
    JSR      g_s3
    JSR      g_r4
    JSR      g_s3
    LDA      #$FF
    STA      $00
    LDY      #$00
    LDA      WV_XHI
    BMI      :+
    INY                             ; right of the player: Y bit 0, the side 2
    LDA      #$02
    BNE      :++
:   LDA      #$03
:   STA      $02
    LDA      OBJ_Y,X                ; down: the game's ($8052)
    STA      $04
    LDA      OBJ_Y
    STA      $01
    LDA      $04
    CMP      $01
    BCS      :+
    STA      $01
    LDA      OBJ_Y
    ADC      #$08
    STA      $04
    LDA      #$01
    BNE      :++
:   TYA
    ORA      #$02
    TAY
    LDA      #$00
:   STA      $03
    LDA      $04
    SEC
    SBC      $01
    STA      $01
    LDA      $03                    ; across is the longer: 255
    STA      $04
    LDA      $02
    RTS

; The side (bank 10 $808A, in place of LDA $04E4,X / CMP $04E4): C set when object X is right of
; the player, as the game's.
wide_side:
    JSR      hold_in
    JSR      far_x16                ; LDA abs,X 4, CMP abs 4: the JMP 3, then 1 and 4
    BCS      :+
    LDA      OBJ_X,X
    JSR      g_r1
    CMP      OBJ_X
    JSR      g_r4
    GO       SIDE_GO
:   JSR      g_r1
    JSR      g_r4
    LDA      WV_XHI
    ASL      A                      ; C: $FF (left) sets it
    BCS      :+
    SEC
    RTS
:   CLC
    RTS

; The distance across (fixed bank $C613, in place of LDA $04E4,X / SEC / SBC $04E4): A the
; distance, C set when the object is left of the player, as the game's; 255 for one on the other
; page.
wide_absdx:
    JSR      hold_in
    JSR      far_x16                ; LDA abs,X 4, SEC 2, SBC abs 4: the JMP 3, then 1, 2, 4
    BCS      :+
    LDA      OBJ_X,X
    JSR      g_r1
    SEC
    JSR      g_r2
    SBC      OBJ_X
    JSR      g_r4
    GO       ABSDX_GO
:   JSR      g_r1
    JSR      g_r2
    JSR      g_r4
    LDA      WV_XHI
    ASL      A
    LDA      #$FF
    RTS

; A jump's speed toward the player (bank 11 $B77A, in place of LDY #$00 / LDA $04E4 / SEC /
; SBC $04E4,X / BCS / DEY / STY $00): the player less the object, A low and $00 high, which the
; game then multiplies by 4 into the speed.
wide_dvel:
    JSR      hold_in
    JSR      far_x16                ; the game's 18 cycles (19 with the DEY), its STY's write
    BCS      :++                    ; last
    LDY      #$00                   ; (the game's LDY #, at $B77A; the JMP: the LDA's three reads)
    LDA      OBJ_X
    JSR      g_r1                   ; LDA abs
    SEC
    JSR      g_r2
    SBC      OBJ_X,X
    JSR      g_r4                   ; SBC abs,X
    BCS      :+
    JSR      g_r2                   ; BCS not taken
    DEY
    JSR      g_r2
    STY      $00
    JSR      g_s3                   ; STY zp
    GO       DVEL_DONE
:   JSR      g_r3                   ; BCS taken
    STY      $00
    JSR      g_s3
    GO       DVEL_DONE
:   JSR      g_r1                   ; the game's path with BCS taken
    JSR      g_r2
    JSR      g_r4
    JSR      g_r3
    JSR      player_less_x16
    LDY      WV_HI
    STY      $00
    JSR      g_s3
    GO       DVEL_DONE

; A speed toward the player (bank 11 $BC22, in place of LDA $04E4 / LDY $04E4,X / JSR $BC4C): the
; player less the object times 4, A low and $00 high, as $BC4C gives it.
wide_dvel4:
    JSR      hold_in
    JSR      far_x16                ; the game's LDA 4, LDY 4 and JSR 6 (its pushes' writes)
    BCS      :+
    LDA      OBJ_X
    JSR      g_r1                   ; LDA abs: its last read
    LDY      OBJ_X,X
    JSR      g_r4                   ; LDY abs,X
    JSR      g_jsr                  ; JSR: 3 reads, its pushes' writes, its last read
    JSR      DVEL4
    GO       DVEL4_DONE
:   JSR      g_r1
    JSR      g_r4
    JSR      g_jsr
    JSR      g_r6
    JSR      player_less_x16
    STY      WV_Y
    LDY      WV_HI
    STY      $00
    ASL      A
    ROL      $00
    ASL      A
    ROL      $00
    LDY      WV_Y
    GO       DVEL4_DONE

; The distance to a place beside the player (bank 11 $BA0E, in place of LDA $04E4 / CLC /
; ADC $05C8,X / STA $12 / LDA $04E4,X / SEC / SBC $12 / STA $12): $12 the object less the place,
; C its sign (set: the object right of it), as the game's; for an object on the other page, 255
; on its side.
wide_dtarget:
    JSR      hold_in
    JSR      far_x16                ; the game's 25 cycles (its two stores' writes), the JMP 3
    BCS      :+
    LDA      OBJ_X
    JSR      g_r1                   ; LDA abs: its last read
    CLC
    JSR      g_r2
    ADC      $05C8,X
    JSR      g_r4
    STA      $12
    JSR      g_s3
    LDA      OBJ_X,X
    JSR      g_r4
    SEC
    JSR      g_r2
    SBC      $12
    JSR      g_r3
    STA      $12
    JSR      g_s3
    GO       DTARGET_DONE
:   JSR      g_r1
    JSR      g_r2
    JSR      g_r4
    JSR      g_s3
    JSR      g_r4
    JSR      g_r2
    JSR      g_r3
    JSR      g_s3
    LDA      WV_XHI
    BMI      :+
    LDA      #$FF                   ; right: +255
    STA      $12
    SEC
    GO       DTARGET_DONE
:   LDA      #$01                   ; left: -255 (the game negates it)
    STA      $12
    CLC
    GO       DTARGET_DONE

; ---------------------------------------------------------------------------------------------
; Nova's blades (nova_attacks_4_3; on: the original's). The blades (slots 1-3) move in the fixed
; bank ($DD32): their x on 8 bits, a blade removed as soon as its x passes the screen's edge
; ($DFA7, $DF16), hit only an enemy whose $0413 is 0 (bank 0 $8C4D: on the screen). Off, with an
; objects' margin, a blade keeps a high byte of its x in hack RAM (WV_BHI), flies on to the band
; of the objects (OM + 64 past the edge, within the game's collision map), is drawn in the margin
; (its bit 7 of $0413 set there, so that the game's build leaves it out), finds the walls on its
; page of the map ($08 at $DD60), homes in on Nova from there ($DF54) and hits an enemy in the
; same margin (their 8-bit x then on the same page: the game's own compare); an asleep enemy hit
; wakes.

; C set when the blades reach the margins: the option off and an objects' margin.
blades_wide:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      :+
    LDA      WV_OM
    BEQ      :+
    SEC
    RTS
:   CLC
    RTS

; A blade made ($DD20, in place of STA $04E4,X): its x before Nova, on the screen's page.
wide_bspawn:
    JSR      hold_in
    STA      OBJ_X,X
    JSR      g_s2                   ; STA abs,X: 4 reads (the JMP 3), its write
    PHP
    PHA
    LDA      #$00
    STA      WV_BHI,X
    PLA
    PLP
    GO       BSPAWN_DONE

; A blade's move by its speed ($DFA7, in place of ADC $04E4,X / STA $04E4,X / TYA / ADC #$00 /
; BNE $DFB3 / RTS; A the speed, Y its sign, C the fraction's carry).
wide_bmove:
    JSR      hold_in
    STA      WV_A
    STY      WV_B
    PHP
    JSR      blades_wide
    BCS      :+
    PLP
    LDA      WV_A
    ADC      OBJ_X,X
    JSR      g_r1                   ; ADC abs,X: its last read
    STA      OBJ_X,X
    JSR      g_s5                   ; STA abs,X
    TYA
    JSR      g_r2
    ADC      #$00
    JSR      g_r2
    BNE      @out
    JSR      g_r2                   ; BNE not taken
    JSR      g_r6                   ; RTS
    RTS
@out:
    JSR      g_r3                   ; BNE taken: to $DFB3
    GO       BLADE_OUT
:   PLP
    LDA      WV_A
    ADC      OBJ_X,X
    STA      OBJ_X,X
    PHP
    JSR      bg_move                ; a blade the original has: its instructions charged
    PLP
    LDA      WV_B
    ADC      WV_BHI,X
    STA      WV_BHI,X
    JSR      call_bafter
    BCS      @out2
    RTS
@out2:
    GO       BLADE_OUT

; A blade's step toward Nova ($DF16, in place of CLC / ADC $04E4,X / STA $04E4,X / TYA /
; ADC #$00 / BNE $DF08 / RTS; A the step, Y its sign).
wide_bstep:
    JSR      hold_in
    STA      WV_A
    JSR      blades_wide
    BCS      :+
    LDA      WV_A
    CLC                             ; (the game's CLC at $DF16; the JMP: the ADC's three reads)
    ADC      OBJ_X,X
    JSR      g_r1                   ; ADC abs,X
    STA      OBJ_X,X
    JSR      g_s5                   ; STA abs,X
    TYA
    JSR      g_r2
    ADC      #$00
    JSR      g_r2
    BNE      @out
    JSR      g_r2                   ; BNE not taken
    JSR      g_r6                   ; RTS
    RTS
@out:
    JSR      g_r3                   ; BNE taken: to $DF08
    GO       BLADE_OUT2
:   LDA      WV_A
    CLC
    ADC      OBJ_X,X
    STA      OBJ_X,X
    PHP
    JSR      bg_step                ; a blade the original has: its instructions charged
    PLP
    TYA
    ADC      WV_BHI,X
    STA      WV_BHI,X
    JSR      call_bafter
    BCS      @out2
    RTS
@out2:
    GO       BLADE_OUT2

; A blade's move in the margins' way: its page before the move in WV_HI; if 0 (on the screen: the
; original has it), the game's ADC, STA, TYA and ADC # charged (bg_move, bg_step: their first
; instruction's cycles), then (blade_after) its BNE as the original's 8 bits give it, and its RTS.
bg_move:
    LDA      WV_BHI,X
    BNE      bg_done
    JSR      g_r1
    JMP      bg_rest
bg_step:
    LDA      WV_BHI,X
    BNE      bg_done
    JSR      g_r1
bg_rest:
    JSR      g_s5
    JSR      g_r2
    JSR      g_r2
bg_done:
    LDA      WV_BHI,X
    STA      WV_HI
    RTS
; The page of a blade's wall test ($DD60, in place of LDA #$00 / STA $08): the other page in a
; margin.
wide_bpage:
    JSR      hold_in
    LDA      #$00
    STA      $08
    JSR      g_s2                   ; LDA # 2, STA zp 3 (its write): the JMP 3, then 1, 1
    JSR      blades_wide
    BCC      :+
    LDA      WV_BHI,X
    BEQ      :+
    LDA      #$01
    STA      $08
:   LDA      $08
    GO       BPAGE_DONE

; Nova less a blade, for its homing ($DF54, in place of LDA $04E4 / SEC / SBC $04E4,X, its BEQ
; and BCS kept): from a margin, far (A $80) on its side (C set: Nova to the right).
wide_bdx:
    JSR      hold_in
    JSR      blades_wide            ; LDA abs 4, SEC 2, SBC abs,X 4: the JMP 3, then 1, 2, 4
    BCC      :+
    LDA      WV_BHI,X
    BEQ      :+
    JSR      g_r1
    JSR      g_r2
    JSR      g_r4
    ASL      A                      ; $FF (left): C set
    LDA      #$80
    GO       BDX_DONE
:   LDA      OBJ_X
    JSR      g_r1
    SEC
    JSR      g_r2
    SBC      OBJ_X,X
    JSR      g_r4
    GO       BDX_DONE

; May blade Y hit enemy X (bank 0 $8C4D, in place of LDA $0413,X, its BNE kept): Z set when it
; may. The original's: the enemy on the screen. Reaching the margins: the enemy on the blade's
; page (on the screen, or in the same margin), its other bits of $0413 clear; an asleep enemy hit
; wakes.
wide_bhit:
    JSR      hold_in
    JSR      g_r1                      ; LDA abs,X 4
    JSR      blades_wide
    BCS      :+
    LDA      OBJ_FLAGS,X
    GO       BHIT_DONE
:   LDA      OBJ_FLAGS,X
    AND      #$7E
    BNE      @no
    STY      WV_Y
    LDA      #$00                   ; the enemy's page, as the blade's high byte counts it
    STA      WV_B
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      :++
    LDA      OBJ_X,X
    BMI      :+
    INC      WV_B
    BNE      :++
:   DEC      WV_B
:   JSR      get_h                  ; the enemy's page, the pack's
    STA      WV_B
    LDA      WV_BHI,Y
    LDY      WV_Y
    CMP      WV_B
    BNE      @no
    LDA      #$00
    STA      WV_SLEEP,X
.ifdef CHK
    LDA      WV_B                   ; (test build: a blade may hit an enemy of a margin)
    BEQ      :+
    INC      EXT + $3F8
:   LDA      #$00
.endif
    GO       BHIT_DONE
@no:
    LDA      #$01
    GO       BHIT_DONE

; ---------------------------------------------------------------------------------------------
; The sprites (the NMI's build, $F3BB, in place of JSR $8000 with bank 6 at $8000): the game's
; build, then its page's high bytes cleared (the page declared at $500C), then the objects it
; leaves out because they are off the screen ($0413 bit 7) or on the other page (bit 0), the
; other bits clear, drawn in the sprites the game left hidden ($F4): those of the screen keep
; every slot and the game's order. The game's metasprites (bank 6 $8076-$8101, replayed here)
; give each sprite's place; a sprite in the host's margin is drawn there, its high byte set.
; The objects are taken from a first one that moves on each frame, so that a full page leaves
; out another each frame.
wide_spr:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    JSR      SPRITE_BUILD
    PHP                             ; the registers the build leaves, the game's after it
    PHA
    TXA
    PHA
    TYA
    PHA
    JSR      call_margins
    PLA
    TAY
    PLA
    TAX
    PLA
    PLP
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components: their code runs only while their option is on).

; No slowdown: the NMI's bank switch of the CHR ($F39D, in place of JSR $F50E): nearly a frame
; more of CPU time (overclock 255), the margin asked for; then the game's call.
wide_clock:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    PHP
    PHA
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    PLA
    PLP
    JMP      CHR_BANKS

; Smooth scrolling: the NMI's last call ($F3BE, in place of JSR $C7FF), the frame's logic done:
; the camera $69:$6A, which the next NMI copies to the PPU's scroll ($F442) for the next picture,
; reported in play only (the IRQ's mode $85 = 1: not the title, the map, the cut scenes). The
; camera moves by whole pixels ($EA9D, $EAF4): across, no fraction.
wide_smooth:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    PHP
    PHA
    LDA      MODE
    CMP      #$01
    BNE      :+
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      #$01                   ; x
    .byte    $2C                    ; (BIT abs: the LDA #0 skipped)
:   LDA      #$00
    STA      REPORT
    PLA
    PLP
    JMP      FRAME_END

; Level select: the sector map's test of Start (bank 0 $9176, in place of LDA $48 / AND #$10, its
; BNE kept): Select pressed (its press told from the held buttons $4A and the last frame's) moves
; the map's cursor ($56) to the next of the seven places, the gate's (6) too, through the game's
; own cursor move ($9379); Start then begins that sector the game's way ($918B). Then the game's
; test of Start.
wide_level:
    JSR      hold_in
    JSR      g_r0                   ; (the patch's JMP or JSR: the game's whole instruction)
    JSR      g_r2                      ; LDA zp 3, AND # 2
    JSR      call_level             ; (page 1)
    LDA      PAD_PRESSED
    AND      #PAD_START
    GO       LEVEL_DONE

wide_end:

.segment "PAGE1"
.org $2800
page1_start:
; At the sprites' build: the records dropped with the option off, another sector or row, or a
; start; the asleep enemies past their first step kept as records, their slots freed; a record
; whose entry a slot holds again dropped.
slotless_capture:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      @clear
    LDA      SPAWN_ALL
    BNE      @clear
    LDA      SECTOR
    CMP      WV_RSECT
    BNE      @clear
    LDA      ROW
    CMP      WV_RROW
    BEQ      @keep
@clear:
    LDA      SECTOR
    STA      WV_RSECT
    LDA      ROW
    STA      WV_RROW
    LDA      #$00
    LDY      #SL_SIZE - 1
:   STA      WV_RID,Y
    DEY
    BPL      :-
    RTS
@keep:
    LDX      #LIST_FIRST
@slot:
    JSR      is_asleep
    BEQ      @next
    LDA      WV_INIT,X
    BEQ      @next
    JSR      far_x16
    BCC      @next
    LDY      #SL_SIZE - 1           ; a free record
:   LDA      WV_RID,Y
    BEQ      :+
    DEY
    BPL      :-
    BMI      @next                  ; none: it stays a sleeper in its slot
:   LDA      OBJ_ENTRY,X
    STA      WV_RID,Y
    LDA      WV_XLO
    CLC
    ADC      CAMERA_X
    STA      WV_RXLO,Y
    LDA      WV_XHI
    ADC      CAMERA_X_HIGH
    STA      WV_RXHI,Y
    LDA      OBJ_Y,X
    STA      WV_RY,Y
    LDA      OBJ_SPRITE,X
    STA      WV_RSPR,Y
    LDA      OBJ_DIR,X
    STA      WV_RDIR,Y
    LDA      OBJ_FACING,X
    STA      WV_RFACE,Y
    LDA      #$00
    STA      WV_SLEEP,X
    JSR      clear_slot_timed
@next:
    INX
    CPX      #LIST_END
    BNE      @slot
    LDY      #SL_SIZE - 1           ; the records whose entry is in a slot again
@record:
    LDA      WV_RID,Y
    BEQ      @rnext
    LDX      #LIST_FIRST
:   LDA      OBJ_TYPE,X
    BEQ      :+
    LDA      OBJ_ENTRY,X
    CMP      WV_RID,Y
    BNE      :+
    LDA      #$00
    STA      WV_RID,Y
    BEQ      @rnext
:   INX
    CPX      #LIST_END
    BNE      :--
@rnext:
    DEY
    BPL      @record
    RTS

; After the objects' sprites: the records', those past the band dropped.
draw_records:
    LDA      #SL_SIZE - 1
    STA      WV_RI
@record:
    LDY      WV_RI
    LDA      WV_RID,Y
    BNE      :+
    JMP      @next
:
    LDA      WV_RXLO,Y              ; its x on the screen
    SEC
    SBC      CAMERA_X
    STA      WV_XLO
    LDA      WV_RXHI,Y
    SBC      CAMERA_X_HIGH
    STA      WV_XHI
    JSR      in_band                ; within OM + 64 of the edges
    BCS      @draw
@drop:
    LDA      #$00
    STA      WV_RID,Y
    BEQ      @next
@draw:
    LDA      WV_RSPR,Y
    BEQ      @next
    TAX
    LDA      FRAME_PTR_LO,X
    STA      SPR_PTR
    LDA      FRAME_PTR_HI,X
    STA      SPR_PTR + 1
    LDA      WV_RDIR,Y
    STA      WV_DIR
    LDA      WV_RFACE,Y
    STA      WV_FACE
    LDA      WV_RY,Y
    CLC
    ADC      #$08
    STA      WV_SY
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    INC      WV_TINT
:   JSR      draw_frame
    LDA      WV_OAM
    BEQ      @done
@next:
    DEC      WV_RI
    BMI      @done
    JMP      @record
@done:
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve), the other part: when the game's own edge makes an entry and its
; slots are full, a slot the margins hold is taken back for it, so that no entry the original
; makes is lost to them: first an object past the game's own band (on the other page, 64 pixels
; and more past the edge: the original has removed it already), else an asleep one the margins
; made ahead (its entry is met again at the game's edge). Keeps X and Y.
take_back:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      @done
    STX      WV_A
    STY      WV_Y
    LDX      #LIST_FIRST            ; a free slot, or this entry in one: nothing to do
:   LDA      OBJ_TYPE,X
    BEQ      @back
    LDA      OBJ_ENTRY,X
    CMP      WV_A
    BEQ      @back
    INX
    CPX      #LIST_END
    BNE      :-
    LDX      #LIST_FIRST            ; past the game's band
:   JSR      beyond_band
    BCS      @free
    INX
    CPX      #LIST_END
    BNE      :-
    LDX      #LIST_FIRST            ; an asleep one
:   JSR      is_asleep
    BNE      @free
    INX
    CPX      #LIST_END
    BNE      :-
    BEQ      @back
@free:
    LDA      #$00
    STA      WV_SLEEP,X
    JSR      clear_slot_timed
@back:
    LDX      WV_A
    LDY      WV_Y
@done:
    RTS

; (Moved to page 1: the margins' sprites, called through call_margins.)
spr_margins:
    JSR      pk_all_in
    JSR      spr_margins0
    JMP      pk_all_out
spr_margins0:
    LDA      #$02
    STA      WIDE_PAGE
    JSR      slotless_capture
    LDA      WV_M
    BNE      :+
    RTS
:   LDA      #$08                   ; the game's sprites 0 and 1 are never shown: from 2 on
    STA      WV_OAM
    LDA      #19
    STA      WV_N
    LDX      WV_ROT
    INX
    CPX      #19
    BCC      :+
    LDX      #$00
:   STX      WV_ROT
@object:
    STX      WV_X
    JSR      draw_object
    LDA      WV_OAM                 ; the page full: done
    BEQ      @done
    LDX      WV_X
    INX
    CPX      #19
    BCC      :+
    LDX      #$00
:   DEC      WV_N
    BNE      @object
    JMP      draw_records
@done:
    RTS

; Draws object X when it is off the screen but in the host's margin.
draw_object:
    LDA      OBJ_FLAGS,X
    AND      #$7E
    BNE      @out
    LDA      OBJ_FLAGS,X
    AND      #$81
    BNE      :+
    LDA      WV_WASPK,X             ; a parked one on the screen: the game's build left it out
    BEQ      @out
:
    LDY      OBJ_SPRITE,X
    BEQ      @out
    JMP      @go
@out:
    RTS
@go:
    JSR      x16_of                 ; its x on 16 bits, its page the pack's
    CPX      #$01                   ; a blade (slots 1-3): its high byte the hack's
    BCC      :+
    CPX      #$04
    BCS      :+
    LDA      WV_BHI,X
    STA      WV_XHI
:   LDA      #$00                   ; the tint: an asleep enemy's sprites with margin_freeze_tint
    STA      WV_TINT
    JSR      is_asleep
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   LDX      WV_X
    LDY      OBJ_SPRITE,X
    CPX      #$04
    BCC      :+
    LDA      FRAME_PTR_LO,Y
    STA      SPR_PTR
    LDA      FRAME_PTR_HI,Y
    STA      SPR_PTR + 1
    JMP      :++
:   LDA      PLAYER_PTR_LO,Y
    STA      SPR_PTR
    LDA      PLAYER_PTR_HI,Y
    STA      SPR_PTR + 1
:   LDA      OBJ_DIR,X
    STA      WV_DIR
    LDA      OBJ_FACING,X
    STA      WV_FACE
    LDA      OBJ_Y,X
    CLC
    ADC      #$08
    STA      WV_SY
    JMP      draw_frame


; Z clear when slot X is asleep.
is_asleep:
    LDA      WV_SLEEP,X
    BEQ      :+
    CMP      OBJ_ENTRY,X
    BNE      :++
    LDA      OBJ_TYPE,X
    CMP      WV_STYPE,X
    BNE      :++
    LDA      #$01
:   RTS
:   LDA      #$00
    RTS

; Draws the metasprite at SPR_PTR (WV_DIR, WV_FACE, WV_SY, WV_XHI:WV_XLO, WV_TINT) in the free
; sprites, those in the host's margin.
draw_frame:
    LDY      #$00
    LDA      (SPR_PTR),Y
    STA      WV_CNT
    INY
@sprite:
    LDA      (SPR_PTR),Y            ; the y offset, by 2, its bit 0: the last attribute again
    CLC
    BPL      :+
    SEC
:   ROR      A
    PHP
    INY
    CLC
    ADC      WV_SY
    STA      WV_Y
    LDA      (SPR_PTR),Y            ; the tile
    STA      WV_B
    INY
    PLP
    BCC      :+
    LDA      WV_ATTR                ; the last attribute, flipped already
    JMP      @xoff
:   LDA      WV_DIR
    BEQ      :+
    SEC
:   LDA      (SPR_PTR),Y
    INY
    BCC      :+
    AND      #$DC
    ORA      WV_DIR
:   LDX      WV_FACE
    BEQ      :+
    EOR      #$40
:   STA      WV_ATTR
@xoff:
    LDA      (SPR_PTR),Y            ; the x offset, mirrored when the object faces the other way
    INY
    LDX      WV_FACE
    BEQ      :+
    CLC
    ADC      #$08
    EOR      #$FF
    CLC
    ADC      #$01
:   STA      WV_LO                  ; the sprite's x on 16 bits
    LDA      #$00
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_XLO
    STA      WV_SPX
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SPH
    BEQ      @place                 ; on the screen (its object at the edge)
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @next
    LDA      WV_SPX                 ; left: x from 256 - M
    CLC
    ADC      WV_M
    BCC      @next
    BCS      @place
@right:
    LDA      WV_SPX                 ; right: x below M
    CMP      WV_M
    BCS      @next
@place:
    STY      WV_A
    JSR      free_entry             ; X: a free OAM entry
    BCC      @full
    LDA      WV_Y
    STA      $0200,X
    LDA      WV_B
    STA      $0201,X
    LDA      WV_ATTR
    STA      $0202,X
    LDA      WV_SPX
    STA      $0203,X
    LDA      WV_SPH
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,X
    LDY      WV_A
@next:
    DEC      WV_CNT
    BEQ      @none
    JMP      @sprite
@full:
    LDA      #$00                   ; no entry left: the page is full
    STA      WV_OAM
@none:
    RTS

; X: the next OAM entry the game left hidden, carry set; carry clear when none is left.
free_entry:
    LDX      WV_OAM
    BEQ      @none
:   LDA      $0200,X
    CMP      #SPR_HIDDEN
    BEQ      @found
    INX
    INX
    INX
    INX
    BNE      :-
@none:
    CLC
    RTS
@found:
    TXA
    CLC
    ADC      #$04
    STA      WV_OAM                 ; (0 past the last: none after this one)
    SEC
    RTS

; Carry set when a margin's spawn may take a list slot: with margin_reserve, RES_KEEP of the
; list's slots stay free for the game's own. Keeps X and Y.
margin_room:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      @yes
    TXA
    PHA
    LDA      #$00
    STA      WV_FREE
    LDX      #LIST_FIRST
:   LDA      OBJ_TYPE,X
    BNE      :+
    INC      WV_FREE
:   INX
    CPX      #LIST_END
    BNE      :--
    PLA
    TAX
    LDA      WV_FREE
    CMP      #RES_KEEP + 1
    RTS
@yes:
    SEC
    RTS

; Z set when list entry X has a record. Keeps X and Y.
is_record:
    TXA
    STY      WV_Y
    LDY      #SL_SIZE - 1
:   CMP      WV_RID,Y
    BEQ      @yes
    DEY
    BPL      :-
    LDY      WV_Y
    LDA      #$01
    RTS
@yes:
    LDY      WV_Y
    LDA      #$00
    RTS

; The window's margins (page 1, from wide_window through call_wwide): an entry past the
; screen, within the objects' margin. A: 0 the read ends (the game's BMI not taken), 1 the entry
; left (BMI taken), 2 left in the margin, 3 made in the margin. Keeps X and Y.
win_wide:
    LDA      WV_HI
    BMI      @left
    CMP      #$01                   ; right: past 256 + OM the read ends
    BNE      @stop
    LDA      $01
    CMP      WV_OM
    BCS      @stop
    JSR      rb_open                ; the original ends its read at this entry: measured on
    LDA      SPAWN_ALL              ; a start: every entry of the margin
    BNE      @margin
    LDA      SCROLL
    BPL      @skip
    LDA      WV_OM                  ; going right: [256 + OM - 4, 256 + OM)
    SEC
    SBC      #$04
    CMP      $01
    BEQ      @margin
    BCC      @margin
    BCS      @skip
@left:
    CMP      #$FF
    BNE      @skip
    LDA      #$00                   ; left: from -OM on
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      $01
    CMP      WV_LO
    BCC      @skip
    LDA      SPAWN_ALL
    BNE      @margin
    LDA      SCROLL
    BMI      @skip
    LDA      WV_LO                  ; going left: [-OM, -OM + 4)
    CLC
    ADC      #$04
    STA      WV_LO
    LDA      $01
    CMP      WV_LO
    BCS      @skip
@margin:
    INY                             ; the kinds the game makes once ($E9B1: $38, $0F) are left
    LDA      (LIST),Y               ; to its own edge
    DEY
    CMP      #$38
    BEQ      @far_skip
    CMP      #$0F
    BEQ      @far_skip
    JSR      is_record              ; a slotless sleeper's entry: its picture is there
    BEQ      @far_skip
    JSR      margin_room            ; the reserve: room for a margin's spawn?
    BCC      @far_skip
    LDA      #3                     ; made in the margin
    RTS
@far_skip:
    LDA      #2
    RTS
@stop:
    LDA      #0
    RTS
@skip:
    LDA      #1
    RTS


; Parking's routines (page 1). The fields in three runs of 19-byte steps, by X: $0400 (13 of
; them), $04F7 (13), $05EE (3); parked at + $3000 (PK_BASE).
.macro SEG_OUT base, n
    LDX      WV_PKX
    LDY      #n
:   LDA      base,X
    STA      base + PK_BASE - $0400,X
    LDA      #$00
    STA      base,X
    TXA
    CLC
    ADC      #19
    TAX
    DEY
    BNE      :-
.endmacro
.macro SEG_IN base, n
    LDX      WV_PKX
    LDY      #n
:   LDA      base + PK_BASE - $0400,X
    STA      base,X
    TXA
    CLC
    ADC      #19
    TAX
    DEY
    BNE      :-
.endmacro
.macro SEG_MV base, n
    LDX      WV_PKX
    LDY      WV_PKM
    LDA      #n
    STA      WV_PKN
:   LDA      base + PK_BASE - $0400,X
    STA      base + PK_BASE - $0400,Y
    TXA
    CLC
    ADC      #19
    TAX
    TYA
    CLC
    ADC      #19
    TAY
    DEC      WV_PKN
    BNE      :-
.endmacro

; Object X parked (its slot cleared). Keeps X.
pk_out:
    STX      WV_PKX
    SEG_OUT  $0400, 13
    SEG_OUT  $04F7, 13
    SEG_OUT  $05EE, 3
    LDX      WV_PKX
    LDA      WV_PG,X
    STA      PK_PG,X
    LDA      WV_SLEEP,X
    STA      PK_SLEEP,X
    LDA      WV_STYPE,X
    STA      PK_STYPE,X
    LDA      WV_INIT,X
    STA      PK_INIT,X
    LDA      WV_MADE,X
    STA      PK_MADE,X
    LDA      #$01
    STA      WV_PARK,X
    RTS

; The objects made for the margins since the last call (a list's entry made in a margin, a margin
; enemy's children), their fields now the game's, parked: every object in a slot the original
; does not have, so that its loops (the touch and blade tests, the list's slots, the sprites'
; build) meet its empty slot until their pass. (The list's next entry, $E8EC, follows every
; making, its end too.) Keeps X and Y.
park_pend:
    STX      WV_PKS
    STY      WV_PKS + 1
    LDA      #$00
    STA      WV_TOPKN
    LDX      #$12
@loop:
    LDA      WV_PARK,X
    BNE      @next
    LDA      OBJ_TYPE,X
    BEQ      @next
    JSR      is_extra
    BCC      @next
    JSR      pk_out
@next:
    DEX
    BPL      @loop
    LDY      WV_PKS + 1
    LDX      WV_PKS
    RTS

; Parked object X back (C clear), or moved to a free slot or dropped, slot X the game's (C set).
; Keeps X.
pk_get:
    STX      WV_PKX
    LDA      PK_MADE,X              ; a list's object whose entry the game made itself: dropped
    CMP      #$01
    BNE      @nodup
    LDY      #LIST_FIRST
:   LDA      OBJ_TYPE,Y
    BEQ      :+
    LDA      OBJ_ENTRY,Y
    CMP      PK_BASE + $98,X
    BNE      :+
    JMP      @drop
:   INY
    CPY      #LIST_END
    BNE      :--
@nodup:
    LDA      OBJ_TYPE,X
    BNE      @taken
    SEG_IN   $0400, 13
    SEG_IN   $04F7, 13
    SEG_IN   $05EE, 3
    LDX      WV_PKX
    LDA      PK_PG,X
    STA      WV_PG,X
    LDA      PK_SLEEP,X
    STA      WV_SLEEP,X
    LDA      PK_STYPE,X
    STA      WV_STYPE,X
    LDA      PK_INIT,X
    STA      WV_INIT,X
    LDA      PK_MADE,X
    STA      WV_MADE,X
    LDA      #$00
    STA      WV_PARK,X
    CLC
    RTS
@taken:
    LDY      #LIST_FIRST            ; a free slot: a list's object among the list's slots
    LDA      PK_MADE,X
    CMP      #$01
    BEQ      :+
    LDY      #$04
:   LDA      OBJ_TYPE,Y
    ORA      WV_PARK,Y
    BEQ      @move
    INY
    CPY      #LIST_END
    BNE      :-
@drop:
    LDA      #$00
    STA      WV_PARK,X
    SEC
    RTS
@move:
    STY      WV_PKM
    SEG_MV   $0400, 13
    SEG_MV   $04F7, 13
    SEG_MV   $05EE, 3
    LDX      WV_PKX
    LDY      WV_PKM
    LDA      PK_PG,X
    STA      PK_PG,Y
    LDA      PK_SLEEP,X
    STA      PK_SLEEP,Y
    LDA      PK_STYPE,X
    STA      PK_STYPE,Y
    LDA      PK_INIT,X
    STA      PK_INIT,Y
    LDA      PK_MADE,X
    STA      PK_MADE,Y
    LDA      #$01
    STA      WV_PARK,Y
    LDA      #$00
    STA      WV_PARK,X
    SEC
    RTS

; Every parked object back for the drawing (WV_WASPK set), and after it the ones the original
; does not have parked again.
pk_all_in:
    LDX      #$04
@next:
    LDA      #$00
    STA      WV_WASPK,X
    LDA      WV_PARK,X
    BEQ      :+
    JSR      pk_get
    BCS      :+
    LDA      #$01
    STA      WV_WASPK,X
:   INX
    CPX      #LIST_END
    BNE      @next
    RTS
pk_all_out:
    LDX      #$04
@next:
    LDA      OBJ_TYPE,X
    BEQ      :+
    JSR      is_extra
    BCC      :+
    JSR      pk_out
:   INX
    CPX      #LIST_END
    BNE      @next
    RTS
; The terrain at the screen x WV_TXHI:WV_TXLO and the y in Y, as $EEDC gives it: A and $0C its
; value ($EF4D: 0, 1, 2, $80 by its class), Y its class, C the value's bit 0, $0D the y. Keeps X.
terr_far:
    STY      WV_TY
    LDA      CAMERA_X               ; its world x: the camera's plus x
    CLC
    ADC      WV_TXLO
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    ADC      WV_TXHI
    STA      WV_HI
    BMI      @none                  ; left of the world
    LSR      A                      ; its 16-pixel column
    LSR      A
    LSR      A
    LSR      A
    STA      WV_B
    LDA      WV_HI
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_A
    LDA      WV_LO
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_A
    STA      TERR_LO
    LDA      WV_B
    STA      TERR_HI                ; asked: answered at once
    LDA      WV_TY                  ; the map's row, as the game's ((y + $E0) / 16)
    CLC
    ADC      #$E0
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      #12
    BCS      @none
    TAY
    LDA      TERR_KNOWN
    BEQ      @none
    LDA      TERR_ROWS,Y
    AND      #$03
    JMP      @class
@none:
    LDA      #$00
@class:
.ifdef TDBG
    INC      EXT + $3F0             ; (test build: the far queries, the last column, row, class)
    PHA
    LDA      WV_LO
    STA      EXT + $3F1
    LDA      WV_HI
    STA      EXT + $3F5
    LDA      WV_TY
    STA      EXT + $3F2
    PLA
    STA      EXT + $3F3
    PHA
    LDA      TERR_KNOWN
    STA      EXT + $3F4
    PLA
.endif
    TAY
    LDA      TERR_VALUES,Y
    STA      $0C
    LDA      WV_TY
    STA      $0D
    LDA      $0C
    LSR      A
    LDA      $0C
    RTS

; The level select's Select (page 1, from wide_level).
level_body:
    LDA      PAD_HELD
    AND      #PAD_SELECT
    STA      WV_A
    BEQ      @keep                  ; not held
    CMP      WV_SELECT              ; held at the last frame too
    BEQ      @keep
    INC      CURSOR
    LDA      CURSOR
    CMP      #$07
    BCC      :+
    LDA      #$00
    STA      CURSOR
:   JSR      CURSOR_MOVE
@keep:
    LDA      WV_A
    STA      WV_SELECT
    RTS


; The list's brackets (page 1). e_skip: an entry the original skips at its column test (BCC taken
; 3, then $E8E7: INY x 4, INX), its time charged, the pack's work on it measured until the next
; entry ($E8EC). e_make: a margin's making of an entry the original skips here (BMI taken 3,
; $E995: INY x 4, INX, JMP 3) or does not read (already in a bracket). rb_open: the original's stop
; (BMI not taken 2, LDA # 2, STA zp 3, RTS 6) charged, the rest of the read measured until its end
; (read_end). g_frame: a frame's start, no bracket open (a state made mid-read, a reset).
e_skip:
    JSR      g_r3
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JMP      e_open
e_make:
    LDA      WV_EB
    ORA      WV_RB
    BNE      e_open
    JSR      g_r3
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JSR      g_r2
    JSR      g_r3
e_open:
    LDA      WV_EB
    BNE      :+
    LDA      #$01
    STA      WV_EB
    XBEGIN
:   RTS
rb_open:
    LDA      WV_RB
    BNE      :+
    JSR      g_r2
    JSR      g_r2
    JSR      g_s3
    JSR      g_r6
    LDA      #$01
    STA      WV_RB
    XBEGIN
:   RTS
; A projectile's page and range in the margins (wide_pmove's far part; the speed's carry in
; WV_CY): C set when kept.
pm_far:
    JSR      get_h
    STA      WV_FL
    LDA      WV_CY
    LSR      A
    LDA      $0530,X                ; the speed's sign: up with a carry, down without one
    BMI      pmf_down
    BCC      pmf_page
    INC      WV_FL
    BNE      pmf_page
    BEQ      pmf_page
pmf_down:
    BCS      pmf_page
    DEC      WV_FL
pmf_page:
    LDA      WV_FL
    STA      WV_PG,X
    BEQ      pmf_screen
    LDA      OBJ_FLAGS,X
    ORA      #$01
    STA      OBJ_FLAGS,X
    JMP      pmf_range
pmf_screen:
    LDA      OBJ_FLAGS,X
    AND      #$FE
    STA      OBJ_FLAGS,X
    LDA      OBJ_X,X                ; on the screen: bit 7 as $BDCC
    CMP      #$F8
    BCS      :+
    CMP      #$08
    BCC      :+
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
    JMP      pmf_range
:   LDA      OBJ_FLAGS,X
    ORA      #$80
    STA      OBJ_FLAGS,X
pmf_range:
    LDA      OBJ_X,X                ; x + OM >= $10
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      WV_FL
    ADC      #$00
    BMI      pmf_gone
    BNE      :+
    LDA      WV_LO
    CMP      #$10
    BCC      pmf_gone
:   LDA      OBJ_X,X                ; x - OM < $F0
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      WV_FL
    SBC      #$00
    BMI      pmf_keep
    BNE      pmf_gone
    LDA      WV_LO
    CMP      #$F0
    BCS      pmf_gone
pmf_keep:
    SEC
    RTS
pmf_gone:
    CLC
    RTS

g_frame:
    LDA      #$00
    STA      WIDE_HOLD
    STA      WV_XD
    STA      WV_EB
    STA      WV_RB
    RTS

; (Moved to page 1: the page's flip, a blade's end of move.)
; Object X's page moved by its x's wrap, its game bit set from it.
flip_page:
    LDA      WV_OM
    BNE      :+
    STA      WV_PG,X                ; no objects' margin: the game's flip
    LDA      OBJ_FLAGS,X
    EOR      #$01
    STA      OBJ_FLAGS,X
    RTS
:   JSR      get_h
    STA      WV_FL
    LDA      OBJ_X,X
    BMI      :+
    LDA      WV_FL
    CLC
    ADC      #$01
    JMP      :++
:   LDA      WV_FL
    SEC
    SBC      #$01
:   STA      WV_PG,X
    BEQ      :+
    LDA      OBJ_FLAGS,X
    ORA      #$01
    STA      OBJ_FLAGS,X
    RTS
:   LDA      OBJ_FLAGS,X
    AND      #$FE
    STA      OBJ_FLAGS,X
    RTS

blade_after:
    LDA      WV_HI
    BNE      @band
    LDA      WV_BHI,X               ; the original's high byte: not 0, it removes the blade
    BEQ      :+
    JSR      g_r3
    JMP      @band
:   JSR      g_r2
    JSR      g_r6
@band:
    JMP      blade_band

; Blade X past its move: kept within OM + 64 of the screen's edges (C clear; bit 7 of its $0413
; set in a margin, clear on the screen), or out (C set).
blade_band:
    LDA      WV_BHI,X
    BEQ      @screen
    STA      WV_XHI
    LDA      OBJ_X,X
    STA      WV_XLO
    JSR      in_band
    BCC      @out
    LDA      OBJ_FLAGS,X
    ORA      #$80
    STA      OBJ_FLAGS,X
    CLC
    RTS
@screen:
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
    CLC
    RTS
@out:
    SEC
    RTS

page1_end:
```

### B. `tools/build.py`

```python
"""Builds the Power Blade (USA) widescreen hack pack.

Usage: python -I tools/build.py <Power Blade (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/powerblade.rs).
"""

NAME = 'Power Blade (USA) widescreen'
SOURCE_CRC = 0x5CF536F4         # Power Blade (USA), data without the header
# The builds: (name, region, places moved from the USA's, ca65 defines).
# The European build (PAL) has the USA's code everywhere the hack hooks and checks but in the
# NMI, rewritten for PAL from $F245 on: its places 9 bytes on (the pads' read $F4B6, the CHR banks
# $F517); the rest of the fixed bank and the hooked banks are the USA's at the same places, the
# decoder's tables too.
EUROPE_PLACES = {0xF3A0: 0xF3A9, 0xF3BB: 0xF3C4, 0xF39D: 0xF3A6, 0xF3BE: 0xF3C7, 0xF4AD: 0xF4B6}
BUILDS = {
    0x5CF536F4: (NAME, 'ntsc', {}, ()),
    0xD0DF525E: ('Power Blade (Europe) widescreen', 'pal', EUROPE_PLACES, ('EUROPE',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's core: the reset vector (the game's $F186, SEI / CLD / ...): the margin asked
# for once, the path ending on the game's own cycle (src/wide.s wide_boot). With every option off
# the pack costs the game no other cycle.
CORE_HOOKS = [
    (0xFFFC, '86 f1', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The widescreen's patches of the margin_enemies component (the widescreen's other options, their
# bits read by this code, only act with it): (place, the game's bytes, the new bytes).
HOOKS = [
    # The frame's settings: the NMI's read of the pads (JSR $F4AD), after the PPU's settings.
    (0xF3A0, '20 ad f4', lambda s: jsr(s['wide_nmi'])),
    # The list's spawns ($E8D5): its first entry (CMP $6D / BCC $E8E7), the edges (SEC / SBC $6A
    # / STA $01 / LDA $00 / SBC $69 / BEQ / BMI), the entry made (LDA $01 / STA $04E4,X / LDA $88
    # / BNE / LDA #$80 / STA $0413,X).
    (0xE8F2, 'c5 6d 90 f1', lambda s: jmp(s['wide_col'])),
    # The list's next entry (LDA ($6B),Y / CMP #$FF): the last entry's measure ended, the list's
    # end past the original's stop.
    (0xE8EC, 'b1 6b c9', lambda s: jmp(s['wide_ent'])),
    (0xE90D, 'e5 6a 85 01 a5 00 e5 69 f0 07 30 7c', lambda s: jmp(s['wide_window'])),
    (0xE977, 'a5 01 9d e4 04 a5 88 d0 05 a9 80 9d 13 04', lambda s: jmp(s['wide_spawned'])),
    # The removal band of the objects on the other page (bank 11: LDA $04E4,X / CMP #$40 / BCC /
    # CMP #$C0 / BCS / JMP $C025).
    ((11, 0xBDF9), 'bd e4 04 c9 40 90 cc c9 c0 b0 c8 4c 25 c0', lambda s: jmp(s['wide_band'])),
    # The objects' pages, kept by the pack (-2 to 2): the flip of the page bit when x wraps (bank
    # 11 $BDB6, the camera's move and the speeds', 22 bytes; $A24C, a kind's own), a slot cleared
    # ($D1A1, LDA #$00 / STA $0400,X), the list's making not done (the slot search's two JMP
    # $E993: the entry in a slot already, no slot free).
    ((11, 0xBDB6), 'bd 13 04 29 01 d0 07 bd 13 04 09 01 d0 05 bd 13 04 29 fe 9d 13 04',
     lambda s: jmp(s['wide_flip'])),
    ((11, 0xA24C), 'bd 13 04 49 01 9d 13 04', lambda s: jmp(s['wide_flip2'])),
    (0xD1A3, '9d 00 04', lambda s: jmp(s['wide_clr'])),
    (0xE94E, '4c 93 e9', lambda s: jmp(s['wide_fail'])),
    (0xE95A, '4c 93 e9', lambda s: jmp(s['wide_fail'])),
    # The terrain past the map's ring (D31): an object's (bank 11 $BF1A, the end of $BEE8: JMP
    # $C07C, the jump to the reader $EEDC) and a blade's (JSR $EEDC at $DD79).
    ((11, 0xBF1A), '4c 7c c0', lambda s: jmp(s['wide_oterr'])),
    (0xDD79, '20 dc ee', lambda s: jsr(s['wide_bterr'])),
    # A shooter's range after its gate (bank 11 $B749: LDA $04E4,X / CMP #$10 / BCC / CMP #$F0 /
    # BCS), on 16 bits for an awake enemy of the margins.
    ((11, 0xB749), 'bd e4 04 c9 10 90 07 c9 f0 b0 03', lambda s: jmp(s['wide_range'])),
    # A projectile's move (bank 11 $BD3F, after its x moved by its speed: CMP #$F0 / BCS / CMP #$10
    # / BCC / RTS): its page on wraps, removed past the wide view's [$10, $F0).
    ((11, 0xBD3C), '20 5c bd c9 f0 b0 4b c9 10 90 47 60', lambda s: jsr(s['wide_pmove'])),
    # Asleep enemies (margin_freeze, its bit read by the code): the object loop's step (bank 10,
    # JSR $827A).
    ((10, 0x8271), '20 7a 82', lambda s: jsr(s['wide_ai'])),
    ((10, 0x824B), '20 91 bd', lambda s: jsr(s['wide_shift'])),
    # Parking (brief item 27): the object loop's slot test (LDA $0400,X) and its next slot (INX /
    # CPX #$13), the touch loop's call for a slot (bank 0, JSR $8851).
    ((10, 0x8246), 'bd 00 04', lambda s: jmp(s['wide_loop'])),
    ((10, 0x8274), 'e8 e0 13', lambda s: jmp(s['wide_next'])),
    ((0, 0x8844), '20 51 88', lambda s: jsr(s['wide_tb'])),
    # The game's own sleep off the screen (D27): its tests of an enemy's flags before a shot, a
    # child, a timer or a turn; and the free slot a child takes, put on its parent's page.
    (0xC0AC, '4c 53 c6', lambda s: jmp(s['wide_slot'])),
    ((10, 0x820D), 'bd 13 04', lambda s: jmp(s['wide_gate_820d'])),
    ((10, 0x85D4), 'bd 13 04', lambda s: jmp(s['wide_gate_85d4'])),
    ((10, 0x8722), 'bd 13 04', lambda s: jmp(s['wide_gate_8722'])),
    ((10, 0x895C), 'bd 13 04', lambda s: jmp(s['wide_gate_895c'])),
    ((10, 0x8DAE), 'bd 13 04', lambda s: jmp(s['wide_gate_8dae'])),
    ((10, 0x8EEA), 'bd 13 04', lambda s: jmp(s['wide_gate_8eea'])),
    ((10, 0x8F49), 'bd 13 04', lambda s: jmp(s['wide_gate_8f49'])),
    ((10, 0x9180), 'bd 13 04', lambda s: jmp(s['wide_gate_9180'])),
    ((10, 0x9227), 'bd 13 04', lambda s: jmp(s['wide_gate_9227'])),
    ((10, 0x96D0), 'bd 13 04', lambda s: jmp(s['wide_gate_96d0'])),
    ((10, 0x99D4), 'bd 13 04', lambda s: jmp(s['wide_gate_99d4'])),
    ((10, 0x9D51), 'bd 13 04', lambda s: jmp(s['wide_gate_9d51'])),
    ((11, 0xB744), 'bd 13 04', lambda s: jmp(s['wide_gate_b744'])),
    ((11, 0xB76A), 'bd 13 04', lambda s: jmp(s['wide_gate_b76a'])),
    ((11, 0xB7D3), 'bd 13 04', lambda s: jmp(s['wide_gate_b7d3'])),
    ((11, 0xBB40), 'bd 13 04', lambda s: jmp(s['wide_gate_bb40'])),
    ((11, 0xBB77), 'bd 13 04', lambda s: jmp(s['wide_gate_bb77'])),
    ((11, 0xBBD1), 'bd 13 04', lambda s: jmp(s['wide_gate_bbd1'])),
    # The sprites: the NMI's build (JSR $8000, bank 6), then the margins' objects.
    (0xF3BB, '20 00 80', lambda s: jsr(s['wide_spr'])),
    # The objects' distances to the player on 16 bits: the aim (bank 10 $801E), the side ($808A),
    # the distance across ($C613), the speeds toward the player (bank 11 $B77A, $BC22) and the
    # distance to a place beside him ($BA0E).
    ((10, 0x801E), 'bd e4 04 85 04 bd be 04', lambda s: jmp(s['wide_aim'])),
    ((10, 0x808A), 'bd e4 04 cd e4 04', lambda s: jmp(s['wide_side'])),
    (0xC613, 'bd e4 04 38 ed e4 04', lambda s: jmp(s['wide_absdx'])),
    ((11, 0xB77C), 'ad e4 04 38 fd e4 04 b0 01 88 84 00', lambda s: jmp(s['wide_dvel'])),
    ((11, 0xBC22), 'ad e4 04 bc e4 04 20 4c bc', lambda s: jmp(s['wide_dvel4'])),
    ((11, 0xBA0E), 'ad e4 04 18 7d c8 05 85 12 bd e4 04 38 e5 12 85 12',
     lambda s: jmp(s['wide_dtarget'])),
    # Nova's blades (nova_attacks_4_3, its bit read by the code: on, the game's own): a blade made
    # (STA $04E4,X), its move by its speed and its step toward Nova (their x on 8 bits, removed
    # past the screen's edge), its wall test's page (LDA #$00 / STA $08), its homing (LDA $04E4 /
    # SEC / SBC $04E4,X) and the enemy's test of the blades' hit (bank 0, LDA $0413,X).
    (0xDD20, '9d e4 04', lambda s: jmp(s['wide_bspawn'])),
    (0xDFA7, '7d e4 04 9d e4 04 98 69 00 d0 01 60', lambda s: jmp(s['wide_bmove'])),
    (0xDF17, '7d e4 04 9d e4 04 98 69 00 d0 e6 60', lambda s: jmp(s['wide_bstep'])),
    (0xDD60, 'a9 00 85 08', lambda s: jmp(s['wide_bpage'])),
    (0xDF54, 'ad e4 04 38 fd e4 04', lambda s: jmp(s['wide_bdx'])),
    ((0, 0x8C4D), 'bd 13 04', lambda s: jmp(s['wide_bhit'])),
]
# The game's code the hack relies on: (place, length): the reset, the pads' read, the list's
# loop and its ends, the band's keep and removal, the slot's clear, the objects' step, the
# sprites' build and its metasprite tables.
CHECKS = [(0xF186, 0x08), (0xF4AD, 0x03), (0xE8E7, 0x05), (0xE919, 0x05), (0xE937, 0x04),
          (0xE995, 0x04), ((11, 0xBDCC), 0x05), (0xC025, 0x03), (0xD1A6, 0x03), ((10, 0x827A), 0x03),
          ((6, 0x8000), 0x03), ((6, 0x8076), 0x18), ((11, 0xA254), 0x03), ((11, 0xB754), 0x06),
          (0xC07C, 0x03), (0xEEDC, 0x02), (0xEF4D, 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible, bytes only: an enemy's touch or shot (bank 0 $8A3B, the life less the kind's
    # damage: SBC $00 made SBC #$00) costs no life, the time's end no longer kills, and the power
    # suit (bank 0 $8A1F: DEC $9C made
    # LDA $9C, the hit taken as with a suit left) is not worn down. The pits ($D51A) and the
    # deadly tiles ($D724) still kill.
    ('invincible', 'Invincible (no time out; pits and spikes still kill)',
     'Invincible (pas de fin du temps ; les trous et les pics tuent toujours)', [
         ((0, 0x8A4D), 'e5 00', 'e9 00'),
         ((0, 0x8A1F), 'c6 9c', 'a5 9c'),
         # The time's end (the timer $95:$96 at 0, tested with the life at $D3B1 and $D6EB): LDA $95
         # made LDA #$01, so that it no longer kills.
         (0xD3B1, 'a5 95', 'a9 01'),
         (0xD6EB, 'a5 95', 'a9 01'),
     ]),
    # No slowdown: the NMI's CHR banks (JSR $F50E): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xF39D, '20 0e f5', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $C7FF), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xF3BE, '20 ff c7', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the sector map's test of Start (bank 0, LDA $48 / AND #$10, its BNE kept).
    ('level_select', 'Level select (Select on the sector map: next sector, the gate too)',
     'Choix du niveau (Select sur la carte des secteurs : secteur suivant, la porte aussi)', [
         ((0, 0x9176), 'a5 48 29 10', lambda s: jmp(s['wide_level'])),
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
    # The zone (widescreen MMC5): the resident 2 KiB and page 0 at $2000-$2FFF (code offsets 0 to
    # $FFF), page 1 at $2800-$2FFF from code offset $2000 ($800 + 1 x $1800).
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        '         GAP: start = $3000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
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


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra + list(BUILD[3]))
    print(f"page 0 ends at ${sym['wide_end']:04X}, page 1 at ${sym['page1_end']:04X}")
    if os.environ.get('WIDE_SYMS'):
        for name, at in sorted(sym.items(), key=lambda kv: kv[1]):
            if 0x2000 <= at < 0x3000 and not name.startswith('@'):
                print(f'  ${at:04X} {name}')
    assert sym['wide_end'] <= 0x3000, 'page 0 is full'
    assert sym['page1_end'] <= 0x3000, 'page 1 is full'
    # page 1's code calls only the resident 2 KiB ($2000-$27FF) or itself
    resident = {name for name, at in sym.items() if at < 0x2800}
    for name in ('far_x16', 'x16_of', 'get_h', 'in_band', 'clear_slot_timed',
                 'beyond_band', 'call_capture', 'wide_clr', 'owe_since',
                 'owe_time', 'clock_mark', 'call_margins', 'is_extra', 'owe_a'):
        assert name in resident or name not in sym, f'{name} is not resident'
    page1 = 0x2000 + ((sym['page1_end'] - 0x2800 + 0xFF) & ~0xFF)
    used = page1
    name, region, moved, _ = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        if place in moved:
            # A moved place: the build's bytes are the USA's but the targets of its JSRs and
            # JMPs, which moved with the code; those are taken as the build has them.
            place = moved[place]
            at = offset_of(place)
            found = data[at:at + len(original)]
            operands = {j for j in range(len(original))
                        if (j >= 1 and original[j - 1] in (0x20, 0x4C))
                        or (j >= 2 and original[j - 2] in (0x20, 0x4C))}
            assert len(found) == len(original) and all(
                found[j] == original[j] for j in range(len(original)) if j not in operands), \
                f'{place}: not the expected bytes'
            original = found
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in CORE_HOOKS:
        hook(core, place, original, new)
    if HOOKS:
        margin = result.component('margin_enemies').group(
            'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
        # (a test build may leave hooks out: WIDE_DROP, the places in hex, comma-separated)
        drop = {int(p, 16) for p in os.environ.get('WIDE_DROP', '').split(',') if p}
        for place, original, new in HOOKS:
            if bank8k(place)[1] not in drop:
                hook(margin, place, original, new)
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
