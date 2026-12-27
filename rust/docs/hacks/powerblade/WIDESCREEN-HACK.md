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
  widescreen's options: off, none is applied). The objects' margin OM is the host's margin, at
  most 56: the game keeps an object's x on 8 bits with a page bit and removes it 64 pixels past
  the edge, so the 256 values of the other page are 128 a side. The margins' objects take OM of
  them and the game's 64 of slack stay past them (REQUIREMENTS D26), within the collision map's
  ring; with 64 the two sides would meet (`$80`) and an object walking past one band's end would
  be read as on the other side (seen in the probes), so 56 leaves a
  gap of 16 values (`$78`-`$87`) where nothing is kept. With OM:
  - the frame's settings (`$F3A0`, `wide_nmi`, in place of the game's JSR to the pads' read): the
    zone's time held (`$5007` bit 6), the margin, OM, no overclock, the sprites' high bytes kept per
    page (`$5007` bit 5);
  - the list's read (`$E8F2`, `wide_col`) starts at the column of the camera less OM; its edges
    (`$E90C`, `wide_window`) are also those of the wide view: `[256 + OM - 4, 256 + OM)` going
    right, `[-OM, -OM + 4)` going left, every entry of the wide view at a start; the read ends past
    256 + OM. The game's own edges stay: an entry the margins did not make (the reserve, a slot
    short) is made there, as the original makes it, so no entry is lost. A margin's entry is made
    on the other page (`$E977`, `wide_spawned`: `$0413` = `$81`, its x the low byte);
  - the removal band (bank 11 `$BDF9`, `wide_band`) moves out by OM: kept below `$40 + OM` on the
    right, from `$C0 - OM` on the left;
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
    "asleep". The 8-bit x range test after `$B744` (`$10`-`$EF`) then reads the low byte of a
    margin's enemy.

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
- **Nova's blades** (`nova_attacks_4_3`, on). On: the game's own code, a blade removed as soon
  as it passes the screen's edge and hitting only an enemy on the screen. Off (with an objects'
  margin): a blade keeps a high byte of its x in hack RAM (`$DD20` made, `$DFA7` its move, `$DF16`
  its step), flies on to OM + 64 past the edge (within the collision map's ring), is drawn in the
  margin (its bit 7 of `$0413` set there, so that the game's build leaves it out), finds the walls
  on its page of the map (`$DD60`: `$08`), homes in on Nova from there (`$DF54`: far, on its side)
  and hits an enemy in the same margin (bank 0 `$8C4D`, `wide_bhit`: the enemy's page as the
  blade's high byte counts it, so that the game's 8-bit compare of their x's is right); an asleep
  enemy hit wakes.
- **The game's time** (every hook). The zone's code runs with the machine held (Zaxnes' timeless
  zone, `$5007` bit 6, set at the reset and each frame): it takes none of the game's time. Every
  hook is a JMP (its three reads are the first three cycles of any instruction) or a JSR in place
  of the game's JSR, and its code charges the rest of the game's path on that path (`GAME`, a
  `$501E` write: the machine runs those cycles at once, a DMC fetch stealing its cycles there as
  on the game's). An RTS's last read is the RTS's own: a game routine's RTS back into the zone is
  the game's six cycles, the zone's RTS out of it none. An interrupt whose entry starts in the
  zone (it came during a charge or at the end of the game's JMP there) runs its entry as the
  game's time (`CpuBus::interrupt_entry`). The game's code thus meets the PPU and the APU on the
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
  (`wide_window` to `wide_spawned`, and the 36 cycles around), the slots the records and the
  reserve clear (`clear_slot_timed`); each list entry the
  margins read past the original's read owes its 98 cycles (73 for one left of the original's
  first column). The overclock stays 0: the margins cost the game no time, and nothing is paid for
  work the hack does not do (the lag is the original's, section 5).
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
| `margin_enemies` | 0 | on | the list's enemies made, moving and drawn in the margins (up to 56 pixels), their distances to Nova on 16 bits, their shots and children on their page (with `margin_freeze` off), their game time owed back |
| `invincible` | 1 | off | an enemy's touch or shot harmless, the suit kept, no time out; pits and deadly tiles still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select on the sector map: the next sector, the gate too |
| `margin_freeze` | 5 | on | enemies made in a margin asleep until the screen's page |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `nova_attacks_4_3` | 7 | on | Nova's blades removed at the screen's edge, as the original's |
| `margin_reserve` | 9 | on | room kept for the screen's enemies: margin spawns leave two list slots free; the game's own spawns take a slot back |
| `margin_freeze_slotless` | 10 | on | asleep enemies are pictures and take no slot |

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
  - the PPU's line and dot at the NMI's entry (`$F35A`), at the pads' read (`$F4AD`) and at the
    main loop's first pass (`$F1FF`), every frame (`tcmp.ps1`, the frame stepped by hand):
    the original's at every point to frame 2860 (USA, on the timeless zone of feat/wide-new;
    on this pack's first version of the zone's time, its own registers, all 17 970 points of
    6000 frames were). At frame 2861 the main loop's first pass moves by one cycle: an IRQ or a
    DMC fetch that comes while the zone stands in for several of the game's instructions is
    taken at the end of the hook's charge, not at the original's boundary inside it (the
    interrupts wait for the game's boundaries, `CpuBus::defers_interrupt`, and the write
    cycles are charged apart, `$5023`, which removed the cases of frames 1806 and 2857; the
    rest needs a charge per instruction of the game's). Europe (at `$F363`, `$F4B6`, `$F1FF`):
    the original's to frame 1944 for the same reason;
  - the RAM every 500 frames: the original's at every point but the stack's bytes below its
    pointer (`$01E3`-`$01F7`: the hooks' return addresses and the stack's leftovers), the main
    loop's number `$22` included. `$22` is read as random by the enemies' steps (bank 10 `$94E2`,
    `$95FD`, `$99A8`, `$9E58`; bank 11 `$A0A9`, `$A330`, `$A379`, `$A53F`/`$A54A`, `$AA39`/`$AA54`,
    `$ABB3`): before the game's time was kept (judge round 1), the hooks' cycles moved the pads'
    read against its DMC fetch (frame 1893: `$4A` 01 for 81) and the main loop's passes, and the
    game left the original's course from frame 2000.
- **Lag** (`$1B`, counted only by the frames that are not lag; `margin_enemies` on, margin 128,
  `no_slowdown` off), frame by frame against the original (`lagscan.ps1`): `OPTS=0x6C1`
  (`margin_freeze` off, the margins' enemies awake and shooting) in sector 0, 6000 frames and 4000
  more, and `0x6E1` in sector 4, 6000 frames: the same lag frames as the original's (9, the boot and
  the cuts; none in play), none more, none fewer, the overclock 0. The original lags in none of
  these scenes in play: a boss room, where it may, was not reached by the probes' inputs.
- **The margins' children** (`kids.ps1`, slots 4-12, margin 128, 4000 frames): with
  `margin_freeze` off two children made in the right margin (kind `$31`, 28 and 68 pixels past
  the edge, on their parent's page); with it on, none (the game's rule).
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

Not checked: the deadly tiles' path with invincible; a boss room with margins (and the lag
where the original lags); the blades' hits on a margin's enemy seen in a run (the code path is
the game's compare with the page counted); a margin's enemy's shot reaching Nova; the x range
test after `$B744` with a margin's enemy (it reads its low byte).

Not done (judges' item 5): the objects' margin past 56 pixels. The game keeps an object's x on 8
bits with a page bit and its terrain in a ring of the screen and 128 pixels each side (`$0680`);
an objects' margin of 128 and more needs a third page tracked by the pack for every object (the
game flips the page bit itself as x wraps, bank 11 `$BDB6`-`$BDC9` and `$BDF2`-`$BE0E`, and in
the steps that move an object), a band past 128 (`wide_band`), the margins' terrain read from the
sector's screens in ROM past the ring (D31: the column builder `$EE6B` and its reader `$EEDC`, the
page in `$08`), and the distances, the gates and the drawing on that third page. It was not
attempted in this round: nothing in the game prevents it, it is the next lot of this pack.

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
- **Power Blazer (Japan)**: a different game on another board (mapper 33): not done yet.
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
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
WIDE_WCHARGE    = EXT + $023    ; W: as WIDE_CHARGE, write cycles (no DMA starts on them)
WIDE_CLOCK      = EXT + $021    ; R: the machine's cycle count, low (latches the high byte)
WIDE_CLOCK_HI   = EXT + $022    ; R: its high byte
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
; pages of the nametables' ring, the screen's 256 pixels and 128 past each edge) is. The margins'
; objects take up to 56 pixels of each margin, the game's 64 of slack kept past them: the band
; keeps x below $78 on the right and from $88 on the left, and the 16 values between remove an
; object before it could pass to the other side (x below $80 is right of the screen).
OM_MAX          = 56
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
WV_MADE         = EXT + $2E0    ; per slot (19): made by a margin, not yet on the screen's page
WV_EA           = EXT + $28D    ; the game's A at a hook's entry
WV_T0           = EXT + $28B    ; a clock mark (low, high)
WV_T1           = EXT + $28C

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
DTARGET_DONE    = $BA1E         ; bank 11: after the distance to the place beside the player
BSPAWN_DONE     = $DD23         ; a blade made: after its x
BPAGE_DONE      = $DD64         ; a blade's wall test: after its page
BDX_DONE        = $DF5B         ; a blade's homing: after Nova less the blade
BHIT_DONE       = $8C50         ; bank 0: the blades' hits, after the enemy's flags
LEVEL_DONE      = $917A         ; bank 0: the sector map, after its test of Start
BAND_KEEP       = $BDCC         ; bank 11: an object kept (its flags from its x)
REMOVE          = $C025         ; the object removed (JMP $D1A1)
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
; game's JSR, and each exit of its code queues the rest of the game's path, cycle for cycle
; (GAME: the game's read and write cycles, which the machine runs at once as the zone's charge,
; $501E; a DMC fetch steals its cycles there as on the game's), so that the game's code meets
; the PPU and the APU on the cycle it does without the pack: the pads' read and its DMC fetch,
; the IRQ's split, the NMI's entry from the main loop and the number $22 that loop stirs.
; An RTS's last read is the RTS's own (Zaxnes' read_return_address): a game routine's RTS back
; into the zone is the game's six cycles, the zone's RTS out of it none.
.macro GAME r1, w1, r2, w2, r3
    PHP
    PHA
.ifnblank r1
    LDA      #r1
    STA      WIDE_CHARGE
.endif
.ifnblank w1
    LDA      #w1
    STA      WIDE_WCHARGE
.endif
.ifnblank r2
    LDA      #r2
    STA      WIDE_CHARGE
.endif
.ifnblank w2
    LDA      #w2
    STA      WIDE_WCHARGE
.endif
.ifnblank r3
    LDA      #r3
    STA      WIDE_CHARGE
.endif
    PLA
    PLP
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
; Enemies in the margins (margin_enemies; its component holds every hook below, so that with
; the option off the game runs its own code alone).

; The frame's settings (the NMI's read of the pads, $F3A0, in place of JSR $F4AD, after the
; PPU's settings and the IRQ's latch: the split's timing is the game's): the margin asked for
; (again: a state made without the hack), the host's margin M and the objects' margin OM (at most
; OM_MAX, by 8), the CPU time, the sprites' high bytes kept per page; then the game's read.
wide_nmi:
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
    STA      WV_A
    LDA      WV_OM
    BEQ      @game
    LDA      CAMERA_X               ; (camera - OM) / 16, 0 below 0
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    SBC      #$00
    BCC      @take                  ; below 0: every column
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
@take:
    GAME     2                      ; CMP zp 3, BCC 2: 5 reads, the JMP's 3 and 2
    LDA      WV_A
    JMP      COL_TAKE
@game:
    LDA      WV_A
    CMP      CAMERA_COLUMN
    BCS      @take
@skip:
    GAME     3                      ; CMP zp 3, BCC taken 3: on to the list's next entry
    JMP      SPAWN_NEXT

; The edges ($E90C, in place of SEC / SBC $6A / STA $01 / LDA $00 / SBC $69 / BEQ / BMI, A and
; $00 the entry's x): the entry's x less the camera, $01 low and A high; then the entry made, left
; or the read ended.
wide_window:
    SEC
    SBC      CAMERA_X
    STA      $01
    LDA      $00
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    LDA      #$00
    STA      WV_MSP
    LDA      WV_OM
    BEQ      :+
    JMP      @wide
:   LDA      WV_HI                  ; no objects' margin: the game's tests
    BEQ      @screen
    BPL      :+
    JMP      @skip
:   JMP      @stop
@screen:
    LDA      SCROLL                 ; the game's: on the screen, at the edge the camera goes to
    BPL      @screen_left
    LDA      $01
    CMP      #$FC
    BCC      :+
    GAME     4, 1, 22               ; 30 to $E937
    JMP      @make
:   LDA      SPAWN_ALL
    BEQ      :+
    GAME     4, 1, 30               ; 38 to $E937 (a start)
    JMP      @make
:   GAME     4, 1, 32                     ; 40 to $E995
    JMP      SPAWN_SKIP
@screen_left:
    LDA      $01
    CMP      #$04
    BCS      :+
    GAME     4, 1, 23               ; 31 to $E937
    JMP      @make
:   LDA      SPAWN_ALL
    BEQ      :+
    GAME     4, 1, 28               ; 36 to $E937 (a start)
    JMP      @make
:   GAME     4, 1, 30                     ; 38 to $E995
    JMP      SPAWN_SKIP
@make:
    LDA      WV_OM
    BEQ      :+
    JSR      take_back              ; the reserve: a slot for the game's own entry
:   JMP      SPAWN_SLOT
@stop:
    GAME     4, 1, 10               ; the game's 18 cycles to $E919 (a write, its 9th)
    JMP      SPAWN_STOP
@skip:
    GAME     4, 1, 11               ; 19 to $E995 (BMI taken)
    JMP      SPAWN_SKIP
@wide:
    LDA      WV_HI
    BNE      :+
    JMP      @screen                ; on the screen: the game's own edges
:   BMI      @left
    CMP      #$01                   ; right: past 256 + OM the read ends
    BNE      @stop
    LDA      $01
    CMP      WV_OM
    BCS      @stop
    LDA      #98                    ; an entry the original ends its read before: its 98 cycles
    JSR      owe_a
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
    LDA      #73                    ; an entry the original takes as left of its column: 73 more
    JSR      owe_a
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
    JSR      is_record              ; a slotless sleeper's entry: its picture is there
    BEQ      @far_skip
    JSR      margin_room            ; the reserve: room for a margin's spawn?
    BCC      @far_skip
    LDA      #$01
    STA      WV_MSP
    GAME     4, 1, 11
    JSR      clock_mark             ; the making's time, given back at wide_spawned
    JMP      SPAWN_SLOT
@far_skip:
    GAME     4, 1, 11
    JMP      SPAWN_SKIP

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

; The entry made in slot X ($E977, in place of LDA $01 / STA $04E4,X / LDA $88 / BNE / LDA #$80 /
; STA $0413,X): its x on the screen; off the screen ($0413 bit 7) but at a start, as the game's;
; a margin's spawn on the other page (bit 0 too), asleep with margin_freeze.
wide_spawned:
    LDA      $01
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_INIT,X
    STA      WV_MADE,X
    LDA      WV_MSP
    BNE      @margin
    LDA      SPAWN_ALL
    BNE      :+
    LDA      #$80
    STA      OBJ_FLAGS,X
    GAME     4, 1, 11, 1            ; the game's 20 cycles (its two stores' writes)
    JMP      SPAWN_DONE
:   GAME     4, 1, 6                ; 14 (a start: BNE taken)
    JMP      SPAWN_DONE
@margin:
    GAME     4, 1, 11, 1
    LDA      #36                    ; the making since wide_window, its 16 cycles there, 20 after
    JSR      owe_since
    LDA      #$01
    STA      WV_MADE,X
    LDA      #$81
    STA      OBJ_FLAGS,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      $02                    ; the entry (the game puts it in $0498 next)
    STA      WV_SLEEP,X
    LDA      OBJ_TYPE,X
    STA      WV_STYPE,X
:   JMP      SPAWN_DONE

; ---------------------------------------------------------------------------------------------
; The removal band (bank 11 $BDF9, in place of LDA $04E4,X / CMP #$40 / BCC $BDCC / CMP #$C0 /
; BCS $BDCC / JMP $C025): an object on the other page is removed from 64 pixels past the
; screen's edges, x in [$40, $C0); with OM, from 64 + OM: kept below $40 + OM (right) and from
; $C0 - OM (left).
; The game's paths (its branches to $BDCC cross a page: 4 cycles), all reads: kept on the right
; 10 cycles, on the left 14, removed 15.
wide_band:
    LDA      OBJ_X,X
    BMI      @left
    LDA      WV_OM                  ; right: x < $40 + OM
    CLC
    ADC      #$40
    STA      WV_LO
    LDA      OBJ_X,X
    CMP      WV_LO
    BCS      @remove
    GAME     7
    JMP      BAND_KEEP
@left:
    LDA      #$C0                   ; left: x >= $C0 - OM
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      OBJ_X,X
    CMP      WV_LO
    BCC      @remove
    GAME     11
    JMP      BAND_KEEP
@remove:
    GAME     12
    JMP      REMOVE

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
    JSR      is_extra               ; the loop's call costs the original nothing for it
    BCC      :+
    LDA      #18                    ; the JSR and the loop's work for a slot in use
    STA      WV_C0
    LDA      #$00
    STA      WV_C1
    JSR      owe_time
:   LDA      WV_EA
    PLP
    RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JSR      is_extra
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
    RTS
@extra:
    LDA      WIDE_CLOCK             ; the step's time
    STA      WV_C0
    LDA      WIDE_CLOCK_HI
    STA      WV_C1
    LDA      WV_EA
    PLP
    JSR      OBJ_AI
    PHP
    STA      WV_SA
    STX      WV_SX
    STY      WV_SY2
    LDA      WIDE_CLOCK
    SEC
    SBC      WV_C0
    STA      WV_C0
    LDA      WIDE_CLOCK_HI
    SBC      WV_C1
    STA      WV_C1
    LDA      WV_C0                  ; the JSR 6 and the loop's work 12
    CLC
    ADC      #18
    STA      WV_C0
    BCC      :+
    INC      WV_C1
:   JSR      owe_time
    LDA      #$00
    STA      WV_CPAGE
    LDY      WV_SY2
    LDX      WV_SX
    LDA      WV_SA
    PLP
    RTS

; The object loop's move of slot X with the camera and its band (bank 10 $824B, in place of
; JSR $BD91): for an object the original does not have now, its time given back.
wide_shift:
    PHP
    STA      WV_EA
    JSR      is_extra
    BCS      @extra
    LDA      WV_EA
    PLP
    JMP      SHIFT
@extra:
    JSR      clock_mark
    LDA      WV_EA
    PLP
    JSR      SHIFT
    PHP
    STA      WV_SA
    STX      WV_SX
    STY      WV_SY2
    LDA      #$06                   ; the JSR
    JSR      owe_since
    LDY      WV_SY2
    LDX      WV_SX
    LDA      WV_SA
    PLP
    RTS

; C set when object X is one the original does not have now: made by a margin and not yet on the
; screen's page (where the game makes it), or kept past the game's own band (on the other page, x
; in [$40, $C0)). Keeps X and Y.
is_extra:
    LDA      WV_OM
    BEQ      @no
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      @screen
    LDA      WV_MADE,X
    BNE      @yes
    LDA      OBJ_X,X
    CMP      #$40
    BCC      @no
    CMP      #$C0
    BCS      @no
@yes:
    SEC
    RTS
@screen:
    LDA      #$00
    STA      WV_MADE,X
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

; A owed back to the game.
owe_a:
    STA      WIDE_DEBT
    RTS

; The time since WV_T0:WV_T1 plus A, owed back.
owe_since:
    CLC
    ADC      WIDE_CLOCK
    STA      WV_C0
    LDA      WIDE_CLOCK_HI
    ADC      #$00
    STA      WV_C1
    LDA      WV_C0
    SEC
    SBC      WV_T0
    STA      WV_C0
    LDA      WV_C1
    SBC      WV_T1
    STA      WV_C1
    JMP      owe_time

; The clock in WV_T0:WV_T1.
clock_mark:
    LDA      WIDE_CLOCK
    STA      WV_T0
    LDA      WIDE_CLOCK_HI
    STA      WV_T1
    RTS

; The game's clearing of slot X ($D1A1) for the margins (a record, the reserve), its time given
; back: the original does not clear that slot now.
clear_slot_timed:
    JSR      clock_mark
    JSR      CLEAR_SLOT
    LDA      #$00
    JMP      owe_since

; ---------------------------------------------------------------------------------------------
; The game's own sleep off the screen (D27). An enemy's step tests its flags ($0413) before it
; makes a shot or a child, runs a timer, or turns at the screen's edge: off the screen or on the
; other page it does none of these. With margin_freeze off, an awake enemy in the margins does them
; as on the screen (with it on, this is the game's "asleep"): each of those tests (wide_gate, in
; place of LDA $0413,X, its branch kept) reads 0 for it, and a child it then makes is put on its
; page (wide_slot: the free slot's flags its parent's, its x the parent's low byte): its true place.
gate:
    GAME     1                      ; LDA abs,X 4: the JMP 3 and 1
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

; The free slot for a child (fixed bank $C653, in place of LDX #$04 / LDA $0400,X, the search of
; slots 4-12): the game's search, its time charged as the game's (13 cycles a slot looked at, 15
; for the one found, its CLC and RTS 8, less the JMP's 3: 13 n + 14; none free: 123); the slot
; found takes the child's page (WV_CPAGE, then cleared).
wide_slot:
    LDA      #14
    STA      WV_LO
    LDX      #$04
:   LDA      OBJ_TYPE,X
    BEQ      @found
    LDA      WV_LO
    CLC
    ADC      #13
    STA      WV_LO
    INX
    CPX      #$0D
    BNE      :-
    LDA      #123
    STA      WIDE_CHARGE
    LDA      OBJ_TYPE + $0C         ; the game's last slot looked at, its compare's flags
    CPX      #$0D
    SEC
    RTS
@found:
    LDA      WV_LO
    STA      WIDE_CHARGE
    LDA      #$00
    STA      WV_MADE,X
    LDA      WV_CPAGE
    BEQ      :+
    STA      OBJ_FLAGS,X
    LDA      #$01                   ; a margin's child: the original has none
    STA      WV_MADE,X
    LDA      #$00
    STA      WV_CPAGE
:   CLC
    RTS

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
    LDA      WV_OM                  ; within OM + 64 of the edges
    CLC
    ADC      #$40
    STA      WV_LO
    LDA      WV_XHI
    BEQ      @draw
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      #$00
    SEC
    SBC      WV_LO
    CMP      WV_XLO
    BEQ      @draw
    BCC      @draw
    BCS      @drop
@right:
    LDA      WV_XLO
    CMP      WV_LO
    BCC      @draw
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
:   LDA      OBJ_FLAGS,X
    LSR      A
    BCC      :+
    LDA      OBJ_X,X
    CMP      #$40
    BCC      :+
    CMP      #$C0
    BCC      @free
:   INX
    CPX      #LIST_END
    BNE      :--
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

; ---------------------------------------------------------------------------------------------
; The objects' distances to the player. The game takes an object's x less the player's on 8 bits
; (the player is always on the screen's page); an object on the other page is 256 pixels off.
; With an objects' margin, these tests take the object's x on 16 bits (x16): on the other page,
; x + 256 below $80 (right), x - 256 from $80 (left). Without one, or for an object on the
; screen's page, the game's own code. The object's off-screen tests ($0413) are the game's: an
; object off the screen moves and turns as in the original, and makes no shot or child (those
; take its parent's 8-bit x without its page: bank 10 $8722, $8DAE, ...).

; C set when object X is on the other page with an objects' margin (its x16 in WV_XHI:WV_XLO).
; Keeps X and Y.
far_x16:
    LDA      WV_OM
    BEQ      @no
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      @no
    LDA      OBJ_X,X
    STA      WV_XLO
    LDA      #$01
    BIT      WV_XLO
    BPL      :+
    LDA      #$FF
:   STA      WV_XHI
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

; The aim (bank 10 $801E, in place of LDA $04E4,X / STA $04 / LDA $04BE,X / STA $05): the
; distances across ($00) and down ($01), the sides (Y bits 0 and 1, $02 and $03) and the longer
; axis (A, the other in $04), as the game's routine gives them; for an object on the other page
; the distance across is 255 (it is 256 or more), its side the object's.
wide_aim:
    GAME     3, 1, 6, 1             ; the game's 14 cycles (its two stores' writes)
    JSR      far_x16
    BCS      @far
    LDA      OBJ_X,X                ; the game's
    STA      $04
    LDA      OBJ_Y,X
    STA      $05
    JMP      AIM_GO
@far:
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
    GAME     5                      ; LDA abs,X 4, CMP abs 4
    JSR      far_x16
    BCS      :+
    LDA      OBJ_X,X
    CMP      OBJ_X
    JMP      SIDE_GO
:   LDA      WV_XHI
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
    GAME     7                      ; LDA abs,X 4, SEC 2, SBC abs 4
    JSR      far_x16
    BCS      :+
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    JMP      ABSDX_GO
:   LDA      WV_XHI
    ASL      A
    LDA      #$FF
    RTS

; A jump's speed toward the player (bank 11 $B77A, in place of LDY #$00 / LDA $04E4 / SEC /
; SBC $04E4,X / BCS / DEY / STY $00): the player less the object, A low and $00 high, which the
; game then multiplies by 4 into the speed.
wide_dvel:
    JSR      far_x16                ; the game's 18 cycles (19 with the DEY), its STY's write
    BCS      :++                    ; last
    LDY      #$00
    LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    BCS      :+
    DEY
    GAME     15, 1
    STY      $00
    JMP      DVEL_DONE
:   GAME     14, 1
    STY      $00
    JMP      DVEL_DONE
:   JSR      player_less_x16
    LDY      WV_HI
    STY      $00
    GAME     14, 1
    JMP      DVEL_DONE

; A speed toward the player (bank 11 $BC22, in place of LDA $04E4 / LDY $04E4,X / JSR $BC4C): the
; player less the object times 4, A low and $00 high, as $BC4C gives it.
wide_dvel4:
    JSR      far_x16                ; the game's LDA 4, LDY 4 and JSR 6 (its pushes' writes)
    BCS      :+
    GAME     8, 2, 1
    LDA      OBJ_X
    LDY      OBJ_X,X
    JSR      DVEL4
    JMP      DVEL4_DONE
:   GAME     8, 2, 7
    JSR      player_less_x16
    STY      WV_Y
    LDY      WV_HI
    STY      $00
    ASL      A
    ROL      $00
    ASL      A
    ROL      $00
    LDY      WV_Y
    JMP      DVEL4_DONE

; The distance to a place beside the player (bank 11 $BA0E, in place of LDA $04E4 / CLC /
; ADC $05C8,X / STA $12 / LDA $04E4,X / SEC / SBC $12 / STA $12): $12 the object less the place,
; C its sign (set: the object right of it), as the game's; for an object on the other page, 255
; on its side.
wide_dtarget:
    GAME     9, 1, 11, 1            ; the game's 25 cycles (its two stores' writes)
    JSR      far_x16
    BCS      :+
    LDA      OBJ_X
    CLC
    ADC      $05C8,X
    STA      $12
    LDA      OBJ_X,X
    SEC
    SBC      $12
    STA      $12
    JMP      DTARGET_DONE
:   LDA      WV_XHI
    BMI      :+
    LDA      #$FF                   ; right: +255
    STA      $12
    SEC
    JMP      DTARGET_DONE
:   LDA      #$01                   ; left: -255 (the game negates it)
    STA      $12
    CLC
    JMP      DTARGET_DONE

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
    GAME     1, 1                   ; STA abs,X: 4 reads, its write
    STA      OBJ_X,X
    PHP
    PHA
    LDA      #$00
    STA      WV_BHI,X
    PLA
    PLP
    JMP      BSPAWN_DONE

; A blade's move by its speed ($DFA7, in place of ADC $04E4,X / STA $04E4,X / TYA / ADC #$00 /
; BNE $DFB3 / RTS; A the speed, Y its sign, C the fraction's carry).
wide_bmove:
    STA      WV_A
    STY      WV_B
    PHP
    JSR      blades_wide
    BCS      :+
    PLP
    LDA      WV_A
    ADC      OBJ_X,X
    STA      OBJ_X,X
    TYA
    ADC      #$00
    BNE      @out
    GAME     5, 1, 12               ; the game's 21 cycles with its RTS (its store's write)
    RTS
@out:
    GAME     5, 1, 7                ; 16 to $DFB3
    JMP      BLADE_OUT
:   PLP
    LDA      WV_A
    ADC      OBJ_X,X
    STA      OBJ_X,X
    LDA      WV_B
    ADC      WV_BHI,X
    STA      WV_BHI,X
    JSR      blade_band
    BCS      @out
    RTS

; A blade's step toward Nova ($DF16, in place of CLC / ADC $04E4,X / STA $04E4,X / TYA /
; ADC #$00 / BNE $DF08 / RTS; A the step, Y its sign).
wide_bstep:
    STA      WV_A
    JSR      blades_wide
    BCS      :+
    LDA      WV_A
    CLC
    ADC      OBJ_X,X
    STA      OBJ_X,X
    TYA
    ADC      #$00
    BNE      @out
    GAME     7, 1, 12               ; the game's 23 cycles with its RTS (its store's write)
    RTS
@out:
    GAME     7, 1, 7                ; 18 to $DF08
    JMP      BLADE_OUT2
:   LDA      WV_A
    CLC
    ADC      OBJ_X,X
    STA      OBJ_X,X
    TYA
    ADC      WV_BHI,X
    STA      WV_BHI,X
    JSR      blade_band
    BCS      @out
    RTS

; Blade X past its move: kept within OM + 64 of the screen's edges (C clear; bit 7 of its $0413
; set in a margin, clear on the screen), or out (C set).
blade_band:
    LDA      WV_OM
    CLC
    ADC      #$40
    STA      WV_LO
    LDA      WV_BHI,X
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      #$00                   ; left: x >= 256 - (OM + 64)
    SEC
    SBC      WV_LO
    STA      WV_LO
    LDA      OBJ_X,X
    CMP      WV_LO
    BCC      @out
    BCS      @margin
@right:
    LDA      OBJ_X,X                ; right: x < OM + 64
    CMP      WV_LO
    BCS      @out
@margin:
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

; The page of a blade's wall test ($DD60, in place of LDA #$00 / STA $08): the other page in a
; margin.
wide_bpage:
    GAME     1, 1                   ; LDA # 2, STA zp 3 (its write)
    LDA      #$00
    STA      $08
    JSR      blades_wide
    BCC      :+
    LDA      WV_BHI,X
    BEQ      :+
    LDA      #$01
    STA      $08
:   LDA      $08
    JMP      BPAGE_DONE

; Nova less a blade, for its homing ($DF54, in place of LDA $04E4 / SEC / SBC $04E4,X, its BEQ
; and BCS kept): from a margin, far (A $80) on its side (C set: Nova to the right).
wide_bdx:
    GAME     7                      ; LDA abs 4, SEC 2, SBC abs,X 4
    JSR      blades_wide
    BCC      :+
    LDA      WV_BHI,X
    BEQ      :+
    ASL      A                      ; $FF (left): C set
    LDA      #$80
    JMP      BDX_DONE
:   LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    JMP      BDX_DONE

; May blade Y hit enemy X (bank 0 $8C4D, in place of LDA $0413,X, its BNE kept): Z set when it
; may. The original's: the enemy on the screen. Reaching the margins: the enemy on the blade's
; page (on the screen, or in the same margin), its other bits of $0413 clear; an asleep enemy hit
; wakes.
wide_bhit:
    GAME     1                      ; LDA abs,X 4
    JSR      blades_wide
    BCS      :+
    LDA      OBJ_FLAGS,X
    JMP      BHIT_DONE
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
:   LDA      WV_BHI,Y
    LDY      WV_Y
    CMP      WV_B
    BNE      @no
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      BHIT_DONE
@no:
    LDA      #$01
    JMP      BHIT_DONE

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
    JSR      SPRITE_BUILD
    PHP                             ; the registers the build leaves, the game's after it
    STA      WV_SA
    STX      WV_SX
    STY      WV_SY2
    JSR      spr_margins
    LDY      WV_SY2
    LDX      WV_SX
    LDA      WV_SA
    PLP
    RTS
spr_margins:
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
    BEQ      @out
    LDY      OBJ_SPRITE,X
    BEQ      @out
    JMP      @go
@out:
    RTS
@go:
    LDA      OBJ_X,X                ; its x on 16 bits: on the other page, past the right edge
    STA      WV_XLO                 ; below $80, past the left one from $80 on
    LDA      #$00
    STA      WV_XHI
    LDA      OBJ_FLAGS,X
    LSR      A
    BCC      :++
    LDA      OBJ_X,X
    BMI      :+
    INC      WV_XHI
    BNE      :++
:   DEC      WV_XHI
:   CPX      #$01                   ; a blade (slots 1-3): its high byte the hack's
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

; ---------------------------------------------------------------------------------------------
; The aids (components: their code runs only while their option is on).

; No slowdown: the NMI's bank switch of the CHR ($F39D, in place of JSR $F50E): nearly a frame
; more of CPU time (overclock 255), the margin asked for; then the game's call.
wide_clock:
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
    STA      REPORT
    PLA
    PLP
    JMP      FRAME_END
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
    GAME     2                      ; LDA zp 3, AND # 2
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
    LDA      PAD_PRESSED
    AND      #PAD_START
    JMP      LEVEL_DONE

wide_end:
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
    (0xE90C, '38 e5 6a 85 01 a5 00 e5 69 f0 07 30 7c', lambda s: jmp(s['wide_window'])),
    (0xE977, 'a5 01 9d e4 04 a5 88 d0 05 a9 80 9d 13 04', lambda s: jmp(s['wide_spawned'])),
    # The removal band of the objects on the other page (bank 11: LDA $04E4,X / CMP #$40 / BCC /
    # CMP #$C0 / BCS / JMP $C025).
    ((11, 0xBDF9), 'bd e4 04 c9 40 90 cc c9 c0 b0 c8 4c 25 c0', lambda s: jmp(s['wide_band'])),
    # Asleep enemies (margin_freeze, its bit read by the code): the object loop's step (bank 10,
    # JSR $827A).
    ((10, 0x8271), '20 7a 82', lambda s: jsr(s['wide_ai'])),
    ((10, 0x824B), '20 91 bd', lambda s: jsr(s['wide_shift'])),
    # The game's own sleep off the screen (D27): its tests of an enemy's flags before a shot, a
    # child, a timer or a turn; and the free slot a child takes, put on its parent's page.
    (0xC653, 'a2 04 bd 00 04', lambda s: jmp(s['wide_slot'])),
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
    ((11, 0xB77A), 'a0 00 ad e4 04 38 fd e4 04 b0 01 88 84 00', lambda s: jmp(s['wide_dvel'])),
    ((11, 0xBC22), 'ad e4 04 bc e4 04 20 4c bc', lambda s: jmp(s['wide_dvel4'])),
    ((11, 0xBA0E), 'ad e4 04 18 7d c8 05 85 12 bd e4 04 38 e5 12 85 12',
     lambda s: jmp(s['wide_dtarget'])),
    # Nova's blades (nova_attacks_4_3, its bit read by the code: on, the game's own): a blade made
    # (STA $04E4,X), its move by its speed and its step toward Nova (their x on 8 bits, removed
    # past the screen's edge), its wall test's page (LDA #$00 / STA $08), its homing (LDA $04E4 /
    # SEC / SBC $04E4,X) and the enemy's test of the blades' hit (bank 0, LDA $0413,X).
    (0xDD20, '9d e4 04', lambda s: jmp(s['wide_bspawn'])),
    (0xDFA7, '7d e4 04 9d e4 04 98 69 00 d0 01 60', lambda s: jmp(s['wide_bmove'])),
    (0xDF16, '18 7d e4 04 9d e4 04 98 69 00 d0 e6 60', lambda s: jmp(s['wide_bstep'])),
    (0xDD60, 'a9 00 85 08', lambda s: jmp(s['wide_bpage'])),
    (0xDF54, 'ad e4 04 38 fd e4 04', lambda s: jmp(s['wide_bdx'])),
    ((0, 0x8C4D), 'bd 13 04', lambda s: jmp(s['wide_bhit'])),
]
# The game's code the hack relies on: (place, length): the reset, the pads' read, the list's
# loop and its ends, the band's keep and removal, the slot's clear, the objects' step, the
# sprites' build and its metasprite tables.
CHECKS = [(0xF186, 0x08), (0xF4AD, 0x03), (0xE8E7, 0x05), (0xE919, 0x05), (0xE937, 0x04),
          (0xE995, 0x04), ((11, 0xBDCC), 0x05), (0xC025, 0x03), (0xD1A1, 0x05), ((10, 0x827A), 0x03),
          ((6, 0x8000), 0x03), ((6, 0x8076), 0x18)]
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
    code, sym = assemble(extra + list(BUILD[3]))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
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
        for place, original, new in HOOKS:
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
