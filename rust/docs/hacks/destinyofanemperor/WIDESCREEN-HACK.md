# Destiny of an Emperor (USA): the widescreen hack

This document describes completely the modification of *Destiny of an Emperor (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

Studied from the disassembly in `destinyofanemperorwide/disasm/zaxnes-local` (`SOURCE.txt`): a
local disassembly made from the ROM (ca65 sources of the 16 banks, rebuilt byte for byte, code
marked from a run-time log of executed instructions), with its `HANDOFF.md`. Every fact below was
read from the ROM's code and checked at run time with the probe (`probes/`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Destiny of an Emperor (USA)*, MMC1 (SNROM), 256 KiB PRG, CHR-RAM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `A558FB52` |
| Pack | `destinyofanemperor-widescreen.zxpk` (format 2, NTSC, MMC1); the Japanese builds' `tenchiokurau-japan-widescreen.zxpk` and `tenchiokurau-japan-rev1-widescreen.zxpk` (section 6) |
| Changes | new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank 15 and in banks 13 and 14; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **MMC1**, 16 KiB banks at `$8000`, bank 15 fixed at `$C000`. The game switches with `$C482` (A:
  the bank, kept in `$44` and `$ED`), `$C480` also sets the field's home bank `$43` (bank 14),
  `$C47E` restores it. `$C4E4` copies the code after its call to `$0601` and runs it there (the
  code that maps bank 7 or 12 at `$8000` to read its tables).
- **A scheduler of four tasks** (`$20,X`, X 0, 4, 8, 12: a state, 1 asleep for `$21,X` frames, 4
  up ready; the task's stack pointer): `$C000` runs the first ready task; with none ready it
  loops `$C003`-`$C018`, and its `JMP $C003` (`$C016`) is reached only then: the idle loop.
  `$C09F` puts the task asleep for one frame.
- **The NMI** (`$EE79`): unless `$EC`, `$2000`, the OAM DMA from `$0200`, the nametable buffer
  `$0400` (`$DA07`), the palette, the scroll `$FD` (x) and `$FC` (y), `$2001` (`$1E`: the left
  column shown); then the frame count `$33` (`$EEE0`), the tasks' timers, the sound (bank 8), a
  timed split when `$F0` is negative (`$EF38`, not used in the field).
- **The buttons** (`$C280`): `$F7` held, `$F5` newly pressed; A bit 7, B 6, Select 5, Start 4, Up 3,
  Down 2, Left 1, Right 0. In the field, A or Select held opens the command menu (`$F152`).
- **The world** is one grid of screens (bank 9 `$A700`, 32 across, 64 down; a screen 16 blocks
  across, 15 down, a block 2 x 2 tiles): the world map, its regions, the towns, the castles and
  their rooms are parts of it. A block (`$D8A4`): the grid's screen number and bank (bank `$0C` is
  read from `$0D` while PRG-RAM `$6570 + number` is set, a changed screen), the screen's 72 bytes
  at `$8000 + 72 * number` (64 metatiles, 8 bytes of their ninth bits), the metatile's four blocks
  at bank 9 `256 * $D9B6[$48] + 4 * metatile`. Block 1, a chest, is block 2 once opened (bank 12
  `$8800` / `$8880` + map: eight places of five bytes, the test reading four of each, `$D97C`-`$D9A2`;
  their bits in PRG-RAM `$6600 + map`, the first place's the top bit, `$D964`). A block's
  tiles at bank 9 `256 * $F6BA[$48] + block + 256 * corner`, its palette `256 * $D9DF[$48] +
  block`, its class `256 * $D80C[$48] + block` (below 6 the people walk on it, 7 hurts, `$0E` a
  door, `$0F` a link, from `$10` a wall). The tileset `$48` comes from the map's type (`$BF34`,
  bank 14 `$BF86`).
- **The camera**: the leader's block (`$60` row, `$61` screen row, `$62` column, `$63` screen
  column) less 8 across and 7 down (`$D87B`): `$FC` (0-239), `$FD` with `$FF` bit 0 (the screen
  column's parity, the nametable of a plane of two side by side, vertical mirroring). A step moves
  the leader's block at once and the scroll 2 pixels a frame for 8 frames. The game draws only
  the columns around the screen; the rest of the plane holds old columns.
- **The maps**: `$47` the map, the map stack `$6011` (depth), `$6012 + depth` (the world map at the
  bottom), `$6016 + 4 * depth` (the place left). A door (a step ending on a block of class `$0E`,
  `$F28B`) goes through bank 14 `$BC67`: the records of bank 7 (`$8000` / `$8100`: the door's place,
  two blocks wide, the place it leads to and its map) found by the leader's place, the map pushed,
  `$6700 + map` bit 1 set (visited); a link (class `$0F`, bank 14 `$BD65`, bank 7 `$8200`) changes
  the map at the same depth.
- **The people.** Objects in tables of 16 slots from `$0500` (`$0500` flags: bit 7 in use, 6
  flipped, 4 not drawn, 0 out of the window; `$0510` picture, `$0520` palette, `$0530` facing,
  `$0540`/`$0550` the sprite's y and x on the screen, 8 bits; `$0560`-`$0590` the block): slots 0-2
  the party, 3-15 the map's people, all made when the map is entered (`$E7FC`, bank 12 `$9000` +
  map). Each 16 frames every person may start a step wherever it is (`$F91B`: no window test), and
  `$F70E` moves each one and its sprite with the scroll each frame. `$F79F` sets bit 0 of a person
  out of the leader's rows -8..8 and columns -9..8, and the side flags `$05D0` of the others; the
  sprite build (`$C7C1`, `$C876`) draws four sprites a person (steps `$C974`, tiles
  `$C980[picture] + $C98C[facing]`, +4 the step's picture) and hides a sprite past the screen's
  edge by those side flags (`$C928`).
- **The battles** are random (`$F4BA`) or fixed (bank 12 `$8C00`), on their own screen (bank 14
  `$9B57`, `$9B5D`). A general's soldiers are his hit points: `$60D0 + 4 n` (3 bytes), n 0-6 the
  party, 7-11 the enemy; `$FA2F` / `$FA3A` subtract an amount from the inline operand's place,
  holding it at 0.

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/destinyemperor.rs`) gives every tile of the margins from the
  game's map, as `$D8A4` and the drawing do: the grid, the changed screens, the metatiles and their
  ninth bits, the chests opened, the tiles and palettes of the tileset in play. The camera is the
  leader's block less (8, 7), snapped to the picture's own scroll (the plane of 512 across, the
  ring of 240 down), and each row is checked against the centre: a row of which fewer than 6 of
  its 32 columns show the map's tile and palette (the title, the history books, the battles, the
  name screen) keeps empty margins. The game's windows sit over the centre only; the margins show
  the map under them.
- **The widescreen itself** (component `widescreen`) is the reset vector alone (`$FFFC`,
  `wide_boot`): the game's `SEI` and MMC1 reset (`INC $FFD9`), the margin asked for (248, the
  extension giving the host's when it is less), a `NOP` and a `BIT` of the zero page, the zone's
  hold, then the game's start (`$EFC9`), its `JMP` held. The 17 cycles before the hold, less the
  game's own `JMP $EFC9` (3), are 14: two polls of the game's wait for the PPU (`$2002` every 7
  cycles): the wait ends on the same cycle. That is at power-on. A soft reset leaves the
  extension as it was (the core does not clear it), the hold already on: the whole path then runs
  held, 11 cycles early (the game's `SEI` 2, `INC $FFD9` 6 and `JMP $EFC9` 3 take no time).
  Nothing of the widescreen runs after that, so with every option off the game runs as the
  original. A state made without the pack asks for the margin from the host
  (`builtin_patches::margin_at_reset`), as the reset would have.
- **The frame's settings** (component `margin_enemies`, `wide_nmi`, `$EEE0`, in place of the NMI's
  `INC $33 / LDX #$0C`, every NMI): the margin again, the people's margin, the second sprite page's
  mode (`$5007` bit 2, once the page is cleared) with the zone's hold (bit 6), and no overclock
  without `no_slowdown`.
- **The hack's code takes no frame time** (the zone's hold, `$5007` bit 6, asked for by the reset
  and by every NMI): the machine (the PPU, the APU) stands still while the CPU runs the zone's
  code, from its first instruction to the game's code again; no overclock is asked for with
  `no_slowdown` off (the NMI writes 0). A hook site's own `JSR` and its `NOP` run in the game's
  time, so each path gives back the cycles of the game's code it replaces less those: a debt
  (`$5020`: the machine held as long once the zone is left) where the site takes more, a charge
  (`$501E`) where it takes less (none here). The NMI's count (`INC zp` / `LDX #`, 7 cycles; the
  site 8): a debt of 1; the level select's test
  (`LDA zp` / `AND #`, 5; the site 8): 3; `no_slowdown`'s test (`LDA zp` / `BMI`, 5, or 6 taken to
  the split; the site 8, or 6 when the split is taken): 3, or none; the effect's start for an enemy
  (`LDY zp` / `LDA #`, 5; the site 8): 3. The hooks in place of a call of the game's (the sprite
  build, the menu's wait and its hide, the people made, the battle, the frame's wait, the damage's
  subtraction) call the same routine, which runs in the game's time from its first instruction to
  its `RTS`: even. The reset's own path is above.
  - Every hook takes the hold at its entry when it is not yet on (`HOLD_IN`: a state made without
    the pack, where the reset that sets it never ran, so the first hook to run, often the NMI's,
    would else run in the game's time): `$5007` read and, without bit 6, written, the 20 cycles
    run before the hold given back with the hook's own debt; held, all of it is free.
  - An interrupt: what makes the entry of an interrupt the game's time is the core's fix: the 7
    cycles of the entry of an NMI or IRQ taken while the CPU is in the zone run in the game's time
    (the entry ends any hold), and so does the handler from its first instruction (as in the
    original, where the game's code would have been running). That rule holds whether or not one is taken; in this
    pack the hooks ask for no charge, so the machine does not run while the CPU is in the zone, and
    the game takes no IRQ (MMC1 has none, the APU's frame IRQ is off from the reset, `$4017` `$40`
    at `$EFF2`, and the code has no `CLI`).
- **The people in the margins** (`margin_enemies`, labelled "People in the margins": the maps' only
  moving things are their people, the fights are on their own screen). The game's sprites, slots
  and logic stay the original's: the sprites of a person that are in a margin are drawn there on
  the extension's second sprite page (`$3300`, 64 sprites, their x's high bytes at `$3400 + 4 n`).
  - `wide_pass` (`$F6EF`, in place of the field frame's `JSR $C7C1`, the game's own call first)
    and `wide_hide` (`$C0E5`, in place of `JSR $C452` after the menu wait's sprite build `$C0E2`,
    while `wide_menu`, `$F186` in place of `JSR $C0D5`, the wait for the people's steps before a
    menu, has `WV_MW` set: so the margins' people are made before that wait's sleep, on the same
    frame as the game's sprites): the page made again for each person in use and drawn (slots 3-15): its row less the
    leader's within the game's window (-8 to 8), its column less the leader's from the blocks,
    its x on 16 bits (the block's estimate, `(dx + 8) x 16` less the scroll's phase, made to agree
    with the game's 8-bit x `$0550`, which the game keeps for every person), its picture as `$C876` reads it, its four sprites placed as
    the game places them (`$C974`); a sprite whose x's high byte is not 0 (the game draws those of
    high byte 0, and hides the others by the side flags) and that is in a margin of M (left from
    `256 - M - 7` to `-8`: one nearer, `-7` to `-1`, would show its right pixels over the centre,
    where the game hides it; right below `M`) is drawn, the game's rule of the rows applied (`$C90A`: a person
    below or level with the leader hides a sprite of y below `$20`, one above it a sprite of y
    `$C0` up). The sprites of the last pass not made again are hidden.
  - `wide_load` (`$F8CD`, in place of `JSR $E7FC`, a map's people made) and `wide_battle` (bank 14
    `$9B57` and `$E966`, in place of `JSR $9B5D`, a battle): the page hidden. Before a menu the game finishes the
    people's steps (`$F17D`-`$F189`: `$F70E` then the wait `$C0D5`, each frame until `$A0`'s low
    nibble is 0); `wide_menu` only sets `WV_MW` and goes on to the wait with a `JMP` (the task's
    stack, its pointer `$22` while it sleeps, as deep as the original's), and `wide_hide` draws the
    people on each such frame after the game's build; `wide_pass`, `wide_load` and `wide_battle`
    clear `WV_MW`. In the menu itself no person moves and the page stays.
  - **Still in the margins** (component `margin_freeze`, off by default, labelled "People of the
    margins shown still (as they left the screen)"): purely the drawing. The game's person goes on
    as in the original (no hook in its code: its steps, its timers and the random numbers they draw,
    `$F938`-`$F942`, which the encounters `$F4C9` and the battles share, are the original's), and
    takes no slot of the hack's either: a person out of the game's window (its bit 0, `$F79F`: rows
    -8 to 8, columns -9 to 8 around the leader, the original's screen) is drawn on the second page
    as it was when it left the window, or first came into the wide view: a copy made then in the
    hack's RAM (`capture`, by slot at `$3500`-`$358F`: its block, its x and y against the block's
    estimate, its picture and attribute), drawn each pass from that block against the leader's and
    the scroll's phase (`copy_draw`, `phase`: the picture's scroll less the leader's block less 8
    and 7, in pixels, as a person that stands is placed). A copy is drawn only while its block is
    out of the window's columns (`dx` -10 or less, or 9 or more): a copy one column nearer would
    put its sprites over the 4:3 picture. Back in the window it shows where it is,
    the copy dropped; a map's change drops them all. With the option off, or with no margin, each
    person is drawn where it is.
  - **Grey** (component `margin_freeze_tint`, off by default, "Still people in grey"): the copies'
    sprites drawn grey (the page's flag `$3401 + 4 n` bit 0).

  A person crossing the screen's edge is drawn by the game on its side and by the page on the
  other, from the same x. The 8-sprites-per-line limit now counts the margins' people too.
- **No slowdown** (component `no_slowdown`): `wide_clock` (`$EEFF`, in place of the NMI's `LDA $F0 /
  BMI $EF38`, the `BMI` done by the routine, the `BEQ` after it reading its flags), after the frame's
  settings: the overclock 255. Zaxnes ends it at the game's idle loop (`idle_loop` `$C016`-`$C018`).
  The NMI's loop over the tasks branches back to `$EEE6`: no hook may cover it (the first build's
  hook there sent the NMI into the middle of its `JSR` and broke the picture).
- **Smooth scrolling** (component `smooth_scroll`): `wide_smooth` at the field frame's wait (`$F70A`,
  in place of `JSR $C09F`), the frame's work done: the scroll the next NMI writes, in world pixels:
  x from the plane of 512 (`$FD`, `$FF` bit 0) made to agree with the leader's block less 8 (times
  16), y from the ring of 240 (`$FC`) made to agree with the leader's block less 7; status 5 (x and
  y: the game scrolls whole pixels, no fractions). Only the field reports; the battles, menus and
  transitions report nothing.
- **Invincible** (component `invincible`), every path by which a party general's soldiers
  (`$60D0 + 4 n`, n 0-6) go down:
  - the battles' damage (bank 14 `$9916`, `wide_hp` in place of `JSR $FA3A` with its operand
    `$60D0`): for a party general (`$4B` 0-6), the subtraction's state is left as one of nothing
    (`$00`/`$01` the operand, `$05`/`$06` the call's place as `$C25A` leaves them, `$F3`/`$F4` X
    and Y, the carry set: no general lost) and the game goes on after the operand (`$991B`). The
    damage's amount `$10`-`$12` is kept: the message still says it. The enemy's generals (7-11) go
    through the game's subtraction;
  - the effect that takes a general out with his soldiers (bank 14 `$BA8D`, `wide_kill` in place
    of `LDY $4B / LDA #$00`, effect `$1A`: alive flag and soldiers zeroed): for a party general, the
    effect ends with nothing done (`$BA4E`, its common end);
  - the event that halves every party general's soldiers (bank 13 `$AB2F`, `wide_halve` in place
    of `LDA #$02 / LDX #$00`, before the loop of `$AB33`): straight to its message (`$AB4C`);
  - the field's loss (`$E5B1`, its first byte `RTS`): each party general's hundredth (at least
    one) taken when the food (`$6079`) runs out (`$F213`) and on a block of class 7 (`$F342`), the
    screen's flash with it.
- **Level select** (component `level_select`): `wide_level` at the field's test of the menu's
  buttons (`$F152`, in place of `LDA $F7 / AND #$A0`, A and the flags as the game's two
  instructions leave them, X and Y kept: the Japanese Rev 1 keeps Y in `$F4` after it). B held and Select newly pressed (seen against the last field frame's
  buttons, `WV_PAD`, refreshed from `$F7` when the frame count `$33` went three or more past the
  last look: a Select held through a menu does nothing), standing (`$84` bit 0 clear): the party
  goes to the next place it has been in, as when it walks in through that place's door on the
  world map. The places are the door records of bank 7 whose door is on the world map, each map
  once (49 of them), listed by `tools/build.py` into `warp.inc`: which map a door is in is not in
  the records, so the builder fills, from each place a record leads to, the blocks the party can
  walk on (class below `$0E`, the doors and links stopping it), and keeps the doors whose
  neighbours no record's map reaches or the world map (0) does (the game never enters the world
  through a record: it returns to it through its map stack). At run time the next of them past the
  last one taken whose map was visited (`$6700` bit 1, set by the game's door, `$BD43`) and is not
  the map in play, or the first; then the leader is put on its door (its record read in bank 7),
  the map stack emptied with the world map at its bottom (`$6011` 0, `$6012` and `$47` 0), and the
  game's door does the rest (`$BC67`: the record found by the place, the world and the door kept on
  the stack, the map and the place set and drawn), then the field's frame goes on (`$F29E`, the
  stack as at the field loop's start). Leaving the place goes back to the world map at its door,
  as after walking in. The story's flags are not changed: a place is entered as when walked to.
- **Not here, for this game** (with the code that says so):
  - the player's attacks limited to 4:3 (A4): there are none on the map; the fights are on their
    own screen (`$9B57`), where nothing is widened.
  - edge spawns (A5): no generators; the people come from the map's list, the fights at random.
  - the reserve and slotless sleepers (A6): every person has its object slot from the map's start
    (`$E7FC`), and the margins' people take none of the game's sprites (they are drawn on the
    extension's second page), so the people of the 4:3 screen keep all of them.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the people of the maps drawn in the margins |
| `invincible` | 1 | off | no soldiers lost by a party general: the battles' damage, the effect that takes one out, the halving event, the food run out and the hurting ground |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames; off, the original's late frames (the hack's code runs in the zone's hold) |
| `smooth_scroll` | 3 | off | the next picture's scroll, x and y in world pixels, reported at the field frame's wait |
| `level_select` | 4 | off | in the field, B held and Select: the next place visited, through its door on the world map |
| `margin_freeze` | 5 | off | a person of the margins (out of the original's window) drawn still where it left it; the game's person moves on as in the original |
| `margin_freeze_tint` | 6 | off | the people kept still in the margins drawn grey |

With `margin_enemies` off, its hooks are not in the ROM at all (the NMI's count, the sprite build's
calls, the menu wait's hide, the map's people, the battle are the game's bytes; `margin_freeze`
and its tint are read at run time by that component's code), and with every option off the RAM and
PRG-RAM are the original's byte for byte (5, Parity).

## 5. Checks

- **The decoder's model** against the nametables (a Python copy of it, `probes/model.py`): in the
  starting castle, every tile of the 32 x 30 visible block matched (1320 of the plane's 1920, the
  others old columns the game has not drawn again). Pictures at margin 128: the region around the
  starting castle, the towns 7E and 7D (reached by the level select) go on from the centre in both
  margins (fields, forests, water, roofs, walls, the town's border); the castle's rooms in their
  empty screens; a battle's margins plain.
- **The people** (M = 128): the one person of the starting castle put by the probe (`POKE` of its
  block and x) 10 blocks right and 11 blocks left of the leader drawn at x 288 (high byte 1) and
  x -48 (high byte `$FF`) on the leader's row; in town 7E, people seen in both margins while walking.
  The centre with the people on and off (`no_slowdown` on both, so the same overclock) the same,
  pixel for pixel, on frames 100, 250 and 400 of a walk; RAM the same but the stack's bytes, PRG-RAM
  the same.
- **Still and grey** (`probes`, the judge's `cmp.ps1`: PC, A, X, Y and S at every frame's vblank
  and RAM, PRG-RAM every 100 frames, against the original from the same state and inputs): see
  Lag below for the runs with options 0x61. The pictures (town 7E standing, M = 248, 900 frames):
  a person of the left margin drawn grey at the same place on frames 300 and 900 while the game's
  person (the original's, drawn where it is without the option) walked on; the people of the
  centre the same with and without the option.
- **The margins' map changed (REVIEW point 3)**: a changed screen, on the world map at screen row 6,
  column 18 (screen `$00`, its bank 12 and 13 copies differing), `$6570` set by `POKE` at M = 248:
  the margin's columns at frame 85 and the game's own drawing of the same place at frame 300 (144
  pixels on, after walking) the same pixel for pixel, with `$6570` 0 and with it set, and the two
  margins 225 pixels apart: the margin shows the changed screen as the game draws it. A chest
  (map 5's first, row 11 of screen row 39, column 0 of screen column 8; `$6605` bit 7 set by `POKE`):
  the margin draws it closed with the bit clear and opened with it set (61 pixels, the chest's
  block); the game's own drawing of it was not reached (below, not checked).
- **Parity** (every option off, `OPTS=0`, against the ROM without the pack, `PATCH=0 OPTS=0`, 9000
  frames from power-on with the same inputs: the title, a history book, a name, the intro, the
  starting castle and the walk out): RAM (`$0000`-`$07FF`, the stack page included) and PRG-RAM
  the same byte for byte on frames 2000, 4000, 6000, 8000 and 9000, at margin 0 and at margin 128
  alike.
- **Lag** (`no_slowdown` off, nothing pinned; probe `probes/lagset.ps1`): from each state a warm
  state (120 frames standing with the pack, so that its own settings ran), then the original and
  the pack from it, 1200 frames walking left, up, right and down, the overclock ended at the idle
  loop as in the app; compared frame by frame (which frames run the field loop, `$F13B`, `$F14A`
  in the Japanese builds) and by RAM (the stack page left out) and PRG-RAM at frames 300, 600,
  900 and 1200. With the people on (options 0x01), at margins 0, 128 and 248: town 7E (8 people,
  then out to the world map and a battle), the world map (a battle from frame 250), town 6F (10
  people, the most of the towns reached), in the USA build; town 7E and the world map in each
  Japanese build: every frame the same and the RAM and PRG-RAM the same, the battles' frames
  included. Longer: from power-on with the parity's inputs (9000 frames, the title to the walk
  out of the castle's region) at margins 0, 128 and 248, and town 6F over 6000 frames at 248: every
  frame the same. With the people kept still (0x61), the judge's
  frame-by-frame runs (`cmp.ps1`: PC, A, X, Y and S at every vblank, RAM and PRG-RAM every 100
  frames, the stack page apart): town 7E walking (1200 frames, and 2400 with A and B pressed),
  town 6F standing and walking, the world map walking, at margins 128 and 248, the Japanese
  builds' town 7E and world map: no frame differs, the encounters and battles on the same frames,
  RAM and PRG-RAM the same (only bytes under the stack pointer, the hack's own `JSR`s, differ).
  A state made without the pack (town 7E, 600 frames, 0x01 at 0 and 128, 0x61 at 248; the
  Japanese town at 128): the same, the first hook taking the hold. NMIs taken with the CPU in the
  zone over 2400 frames of each scene (towns, world, battle, both Japanese builds, 0x61 at 248):
  none.
- **Smooth scrolling**: in town 7E walking left, the camera reported against the PPU's playfield on
  each of the 56 frames it moved, offset 0; walking down, the reported y moved 2 a frame with
  `$FC`.
- **Invincible**: a battle (1800 frames of All-out): without the option Liu Bei 314 to 243, Guan
  Yu 100 to 81; with it 314 and 100 kept, the enemy's soldiers taken the same. The field: the food
  set to 0 in the region by the castle (and its type to the world's, where food is eaten, `$49`
  0): 900 frames walking, Guan Yu and Zhang Fei 100 to 83 and Liu Bei 314 to 275 without the
  option, all kept with it. A block of class 7 (tileset 1, the hurting floor of map `$29` by its link
  `$30`, two blocks left of the link's place): the party put on that place (`POKE` of `$47` and
  `$60`-`$63` from the starting castle, the food full) and walked left over it: Guan Yu and Zhang
  Fei 100 to 96 without the option, kept with it; walking right instead (no such block) nothing
  lost either way. The halving event and the effect that takes a general out, run by the probe
  (the field loop's start `$F13B` sent to a stub in PRG-RAM that maps the bank and calls the game's
  code: bank 13 `$AB2F`, bank 14 `$BA8D` with `$4B` 0): halving, 100 to 25 and 314 to 78 without, all
  kept with; the effect, the first general's alive flag `$609C` `$80` to 0 and his
  soldiers 100 to 0 without, both kept with.
- **Level select**: from the region of the starting castle with town 7E marked visited (`POKE` of
  `$677E`), B and Select: town 7E at its entrance, `$6011` 1, `$6012` 0, `$6013` `$7E`, the door
  kept at `$601A` (row `$0B` screen `$07`, column `$07` screen `$12`); then with 7D and 7F marked too,
  7E to 7D, then 7D to 7F (the first again). At the game's start no place is marked: the select
  does nothing (the menu opens, as Select alone does).
- **States**: states made without the pack (the castle, the region, town 7E, a battle) loaded with
  it run on (every run above).
- **The chests' list**: the decoder's test (`chest_opened`, eight places of five bytes) against the
  game's (`$D97C`-`$D9A2`), for every map's listed chests with each one bit of `$6600 + map` set in
  turn (the judge's `chestcmp.py`, its decoder side made the new code's): 0 of 3680 cases differ in
  the USA and both Japanese builds (386 with the old ten places of four).
- **Not checked (untested)**: the halving event and the effect that takes a general out were
  reached by the probe's stub, not by their story's events; the opened chest against the game's
  own drawing of it: the chests are in maps far from the states made (the nearest 78 blocks from a
  door), and a party put next to one by `POKE` keeps the screen and scroll of where it was (the
  game draws only the columns it scrolls in), so the comparison was not made; the later chapters'
  maps, ships and their doors. There are no owner's movies of this game.

## 6. Other builds

*Tenchi o Kurau (Japan)* and its Rev 1 (data CRCs `1AC701B5`, `637A7ACB`, NTSC; the Famicom
original of which the USA build is the translation) have the same engine, moved in places. Each
place was found by its instructions, the ROM operands left out (`probes/jpfind.py`; the first look
by bytes alone, `probes/jpscan.py`, found 11 of the 31 places where the USA has them):

- the same places: the NMI's count and split test (`$EEE0`, `$EEFF`, `$EF38`), the sprite build and
  its tables (`$C7C1`, `$C974`, `$C980`, `$C98C`), the frame's wait (`$C09F`), the menu's wait
  (`$C0D5`), the bank switches (`$C480`-`$C482`, `$C47E`), the inline operand (`$C25A`), the reset
  (`$FFD8`, `$EFC9`: the same poll every 7 cycles), and every RAM and PRG-RAM address the hack and
  the decoder read;
- moved (`JAPAN_COMMON` in `tools/build.py`, `-D JAPAN` in `src/wide.s`): in the fixed bank the field's
  code `$0F` bytes on (`$F161` the menu's test, `$F195`, `$F2AD`, `$F6FE`, `$F719`, `$F8DC`, `$FA49`),
  the map's people and the field's loss `$57` back (`$E7A5`, `$E55A`, `$E90F`), the tilesets' tables
  (`$D950`, `$F6C9`, `$D979`, `$D7A6`); bank 13's halving `$0F` back (`$AB20`, `$AB3D`);
- bank 14, different between the revisions (`JAPAN_REV0`, `JAPAN_REV1`, `-D REV1`): the damage
  (`$992E` / `$9932`), the battle (`$9B6F`, `$9B75` / `$9B73`, `$9B79`), the effect (`$BA9E`, `$BA5F` /
  `$BAA2`, `$BA63`), the door (`$BC75` / `$BC79`), the map types (`$BF94` / `$BF98`);
- the grid of screens and the door records' pointers the same; the decoder `JAPAN` (the fixed
  bank's tables), registered by both CRCs; the level select's 49 places the same.

Their packs, `tenchiokurau-japan-widescreen.zxpk` and `tenchiokurau-japan-rev1-widescreen.zxpk`, every
part found. Checked on both: parity (every option off against the ROM without the pack, 9000
frames from power-on through the Japanese name entry into the starting castle: RAM and PRG-RAM
the same at frames 3000, 6000 and 9000); the margins and the people in the castle and, by the level
select from the castle (town 7E marked visited), in town 7E; invincible in a battle (Liu Bei 314
to 200 without, kept with); smooth scrolling (Rev 0, walking: offset 0 on the 15 frames it moved).

### A. `src/wide.s`

```asm
; Destiny of an Emperor (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the game's RAM, PRG-RAM and ROM, the extension's RAM). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/destinyemperor.rs) builds the blocks around the screen from
; the game's own map data (the world's grid of screens in bank 9).
;
; The people of the maps (the game's NPCs, slots 3-15 of its object tables at $0500 + 16 k: the
; fights are random or scripted and on their own screen) are all made when a map is entered
; ($E7FC) and move wherever they are ($F91B, each 16 frames); the field's sprite build ($C7C1)
; draws those inside the window of 17 rows and 18 columns of blocks around the leader ($F79F sets
; bit 0 of $0500 on the others) and hides the sprites of a person past the screen's edges (the
; side flags of $05D0, $C928). Here (margin_enemies) the sprites of a person that are in a margin
; are drawn there on the extension's second sprite page ($3300, 64 sprites, their high bytes at
; $3400 + 4 n), from the person's own place and picture, so that the game's sprites, slots and
; logic stay the original's.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 2: the second sprite page; bit 6: the zone timeless
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once the zone is left
TIMELESS        = $40
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies (the people)
OPT_SLOW        = $04           ; no_slowdown
OPT_FREEZE      = $20           ; margin_freeze (the people of the margins drawn still)
OPT_TINT        = $40           ; margin_freeze_tint (drawn grey)
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites, OAM format
PAGE2_HI        = EXT + $400    ; + 4 n: the high byte of the x of its sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up, clear of the second page and of the report).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the people's margin (0: the game's screen alone)
WV_LV           = EXT + $202    ; a sprite in the left margin shows from this x low byte up
WV_N            = EXT + $203    ; the second page's sprites made this pass
WV_OLD          = EXT + $204    ; and the last pass's
WV_INIT         = EXT + $206    ; $A5 once the second page is cleared
WV_PAD          = EXT + $207    ; the buttons of the last field frame (the level select)
WV_TOWN         = EXT + $208    ; the level select's last door record
WV_XL           = EXT + $209    ; the person's x on 16 bits (pixels)
WV_XH           = EXT + $20A
WV_Y            = EXT + $20B    ; its sprite's y
WV_T0           = EXT + $211
WV_T1           = EXT + $212
WV_HX           = EXT + $213    ; the sprite being placed: its x
WV_HH           = EXT + $214    ; and its high byte
WV_SEEN         = EXT + $217    ; the frame count at the level select's last look
WV_DY           = EXT + $218    ; the person's row less the leader's (signed)
WV_DX           = EXT + $219    ; its column less the leader's (signed)
WV_TILE         = EXT + $21A    ; its first tile
WV_ATTR         = EXT + $21B    ; its attribute
WV_K            = EXT + $21C    ; its sprite (0-3)
WV_YS           = EXT + $21D    ; the sprite's y
WV_SLOT         = EXT + $21E    ; the person's slot
WV_GREY         = EXT + $220    ; the person being drawn is a still copy and grey (the flags byte)
WV_BR           = EXT + $221    ; the block relpos reads: row, screen row, column, screen column
WV_BSR          = EXT + $222
WV_BC           = EXT + $223
WV_BSC          = EXT + $224
WV_EXL          = EXT + $225    ; estimate: x on 16 bits
WV_EXH          = EXT + $226
WV_EY           = EXT + $227    ; and y
WV_FX           = EXT + $228    ; the person's x against the estimate's (signed)
WV_CDX          = EXT + $229    ; the scroll's phase, x and y (signed)
WV_CDY          = EXT + $22A
WV_MW           = EXT + $22B    ; 1: in the game's wait before a menu ($F186)
; The still copies (margin_freeze), by slot (3-15): made, their block, their place against it,
; their picture.
G_ON            = EXT + $500
G_ROW           = EXT + $510
G_SROW          = EXT + $520
G_COL           = EXT + $530
G_SCOL          = EXT + $540
G_FX            = EXT + $550
G_FY            = EXT + $560
G_TILE          = EXT + $570
G_ATTR          = EXT + $580

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The CPU time. The zone's code runs held ($5007 bit 6, set by the reset and by every NMI): the
; machine (the PPU, the APU) stands still while the CPU runs it, from its first instruction to the
; game's code again, so the hack's own work takes none of the game's frame time and no overclock
; is asked for with no_slowdown off. A hook site's own JSR (and a NOP after it) runs in the game's
; time: each path gives back the cycles of the game's code it replaces less those, with a charge
; ($501E: the machine runs them now) or, when the site takes more, a debt ($5020: the machine held
; as long once the zone is left). A routine of the game a hook calls in place of the game's own
; call (the sprite build, the menu's wait, the people made, the battle, the frame's wait) runs in
; the game's time from its first instruction to its RTS, as the original's call: those hooks are
; even. A and the flags kept.
.macro CHARGE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
; A hook's entry: the zone's hold taken when it is not yet (a state made without the pack: the
; reset that sets it never ran), the cycles run before it (PHP 3, PHA 3, LDA abs 4, AND # 2,
; BNE 2, LDA # 2, STA abs 4: 20) given back with the hook's own debt n. Held, all of it is free.
; A, X, Y and the flags kept.
.macro HOLD_IN n
    PHP
    PHA
    LDA      WIDE_MODE
    AND      #TIMELESS
    BNE      :+
    LDA      #TIMELESS
    STA      WIDE_MODE
    LDA      #((n) + 20)
    BNE      :++
:   LDA      #(n)
:   STA      WIDE_DEBT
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

; The game.
NPC_FLAGS       = $0500         ; ,X: bit 7 in use, bit 6 flipped, bit 4 not drawn, bit 0 out of the window
NPC_PICTURE     = $0510         ; its picture set
NPC_PALETTE     = $0520         ; its attribute
NPC_FACING      = $0530         ; its facing (0-3)
NPC_Y           = $0540         ; its sprite's y on the screen
NPC_X           = $0550         ; and x (8 bits)
NPC_ROW         = $0560         ; its block: row in its screen
NPC_SCREEN_ROW  = $0570
NPC_COLUMN      = $0580         ; column in its screen
NPC_SCREEN_COL  = $0590
NPC_STEP        = $05A0         ; bit 7: the second step picture
PICTURE_TILES   = $C980         ; a picture set's first tile
FACING_TILES    = $C98C         ; a facing's tile offset
SPRITE_PLACES   = $C974         ; a sprite's y and x steps (y, x, x flipped)
LEAD_ROW        = $60           ; the leader's block: row, screen row, column, screen column
LEAD_SCREEN_ROW = $61
LEAD_COLUMN     = $62
LEAD_SCREEN_COL = $63
MOVING          = $84           ; bit 0: a step in progress
FRAMES          = $33           ; the NMI's count
JOYPAD          = $F7           ; held: A bit 7, B 6, Select 5, Start 4, Up 3, Down 2, Left 1, Right 0
IN_B            = $40
IN_SELECT       = $20
SCROLL_X        = $FD           ; the scroll the NMI writes ($FF bit 0 the nametable)
SCROLL_Y        = $FC
PPU_CTRL        = $FF
SPRITE_BUILD    = $C7C1         ; the sprite build
FRAME_WAIT      = $C09F         ; the task waits for the next frame

; The places of the game the hack calls or returns to. Tenchi o Kurau (Japan): the same engine,
; moved (-D JAPAN; -D REV1 for its Rev 1, whose bank 14 differs again).
.ifdef JAPAN
NPC_LOAD        = $E7A5         ; a map's people made
SUBTRACT        = $FA49         ; the subtraction from an inline operand's place, with Y
FIELD_GO_ON     = $F2AD         ; the field's frame after a step's end
HALVED_END      = $AB3D         ; bank 13: the halving event's message
.ifdef REV1
BATTLE          = $9B79         ; bank 14: a battle
AFTER_DAMAGE    = $9937         ; bank 14: after the damage's subtraction
EFFECT_END      = $BA63         ; bank 14: the battle effects' end
DOOR_IN         = $BC79         ; bank 14: the door's way in
.else
BATTLE          = $9B75
AFTER_DAMAGE    = $9933
EFFECT_END      = $BA5F
DOOR_IN         = $BC75
.endif
.else
NPC_LOAD        = $E7FC
SUBTRACT        = $FA3A
FIELD_GO_ON     = $F29E
HALVED_END      = $AB4C
BATTLE          = $9B5D
AFTER_DAMAGE    = $991B
EFFECT_END      = $BA4E
DOOR_IN         = $BC67
.endif

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFD8): the game's SEI and its MMC1 reset
; (INC $FFD9), the margin asked for, the most the decoder fills (the extension gives the host's
; when it is less), the zone's hold, then the game's start. The game waits for the PPU at once
; ($EFC9: $2002 polled every 7 cycles); this path takes 14 cycles more than the game's: the load
; and store 6, a NOP 2, a BIT of the zero page 3, the hold's load and store 6 (17), and the JMP,
; held, none of the game's JMP $EFC9's 3: two polls exactly, the wait ends on the same cycle and
; the game runs as without the hack from there. Nothing of the widescreen runs after this: the
; people's code and the NMI's settings are the component margin_enemies'.
RESET_GO        = $EFC9
MMC1_RESET      = $FFD9

wide_boot:
    SEI
    INC      MMC1_RESET
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    LDA      #TIMELESS
    STA      WIDE_MODE
    JMP      RESET_GO

; The NMI's count ($EEE0, in place of INC $33 / LDX #$0C, every NMI): the settings of the frame.
wide_nmi:
    HOLD_IN  1                      ; INC zp / LDX # 7; the site's JSR 6 and its NOP 2
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    ; The people's margin (margin_enemies).
    LDY      #$00
    LDA      WV_M
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDY      WV_M
:   STY      WV_MO
    TYA                             ; a sprite of the left margin: from x 256 - M - 7 (low byte)
    CLC
    ADC      #$07
    BCC      :+
    LDA      #$FF
:   EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LV
    ; The second page, on once it is cleared, with the zone's hold.
    LDA      #TIMELESS
    LDX      WV_INIT
    CPX      #$A5
    BNE      :+
    LDA      #TIMELESS | $04
:   STA      WIDE_MODE
    ; Without no_slowdown (its own 255, written after this): no overclock, the hack costing no
    ; frame time.
    LDA      WIDE_OPTIONS
    AND      #OPT_SLOW
    BNE      :+
    STA      WIDE_OVERCLOCK
:   INC      FRAMES                 ; the game's two instructions
    LDX      #$0C
    RTS

; No slowdown (the component no_slowdown): the NMI's test of its split ($EEFF, in place of
; LDA $F0 / BMI $EF38; the BEQ after it reads the flags), after the frame's settings: nearly a
; frame more of CPU time.
SPLIT           = $EF38
wide_clock:
    HOLD_IN  0
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      $F0
    BMI      :+
    DEBT     3                      ; LDA zp / BMI 5; the site's JSR 6 and its NOP 2
    RTS
:   PLA                             ; (LDA zp / BMI taken 6: the site's JSR 6)
    PLA
    JMP      SPLIT

; The second page's sprites of the last pass hidden (y 248, as the game hides its own).
page2_hide:
    LDA      WV_INIT
    CMP      #$A5
    BNE      @done
    LDA      WV_OLD
    CMP      WV_N
    BCS      :+
    LDA      WV_N
:   ASL
    ASL
    BEQ      @done
    TAX
    LDA      #$F8
@hide:
    DEX
    DEX
    DEX
    DEX
    STA      PAGE2,X
    BNE      @hide
@done:
    LDA      #$00
    STA      WV_OLD
    STA      WV_N
    RTS

; The second page cleared once (y 248 everywhere, x high bytes 0), then on.
page2_init:
    LDX      #$00
@clear:
    LDA      #$F8
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    INX
    BNE      @clear
    LDA      #$A5
    STA      WV_INIT
    RTS

; A map's people made ($F8CD, in place of JSR $E7FC): the last map's people hidden, their still
; copies dropped.
wide_load:
    HOLD_IN  0
    LDA      #$00
    STA      WV_MW
    JSR      page2_hide
    LDX      #$0F
    LDA      #$00
:   STA      G_ON,X
    DEX
    BPL      :-
    JMP      NPC_LOAD

; A battle ($9B57 bank 14 and $E966, in place of JSR $9B5D): the map's people hidden.
wide_battle:
    HOLD_IN  0
    LDA      #$00
    STA      WV_MW
    JSR      page2_hide
    JMP      BATTLE

; The field's frame ($F6EF, in place of JSR $C7C1) and the wait for the people's steps before a
; menu ($F186, in place of JSR $C0D5): the game's sprites, then the people in the margins.
wide_pass:
    HOLD_IN  0
    PHP
    PHA
    LDA      #$00
    STA      WV_MW                  ; out of the wait before a menu
    PLA
    PLP
    JSR      SPRITE_BUILD
    JMP      people

; The wait for the people's steps before a menu ($F186, in place of JSR $C0D5): the game's wait,
; which builds the game's sprites ($C0E2) and then sleeps a frame; the margins' people are drawn
; with them, before the sleep (wide_hide, WV_MW set, cleared by the next field frame's pass, a
; map's change or a battle), so that both show on the same frame. A JMP: the stack the task
; sleeps on is the original's (its saved pointer $22 the same). A and the flags kept.
MENU_WAIT       = $C0D5
wide_menu:
    HOLD_IN  0
    PHP
    PHA
    LDA      #$01
    STA      WV_MW
    PLA
    PLP
    JMP      MENU_WAIT

; The game's wait's sprites hidden past the last ($C0E5, in place of JSR $C452, after its sprite
; build): during the wait before a menu (WV_MW), the margins' people drawn first; then the game's.
HIDE_SPRITES    = $C452
wide_hide:
    HOLD_IN  0
    LDA      WV_MW
    BEQ      :+
    JSR      people
:   JMP      HIDE_SPRITES

people:
    LDA      WV_N                   ; the last pass's sprites, to hide those not made again
    STA      WV_OLD
    LDA      #$00
    STA      WV_N
    LDA      WV_MO
    BEQ      @end
    JSR      phase
    LDX      #$03
@person:
    STX      WV_SLOT
    JSR      person
    LDX      WV_SLOT
    INX
    CPX      #$10
    BNE      @person
@end:
    LDA      WV_OLD                 ; the sprites of the last pass not made again: hidden
    SEC
    SBC      WV_N
    BCC      @done
    BEQ      @done
    TAY
    LDA      WV_N
    ASL
    ASL
    TAX
    LDA      #$F8
:   STA      PAGE2,X
    INX
    INX
    INX
    INX
    DEY
    BNE      :-
@done:
    RTS

; Person X: its sprites in a margin drawn on the second page. With margin_freeze, a person out
; of the game's window (its bit 0, $F79F: rows -8 to 8, columns -9 to 8 around the leader, about
; the original's screen) is drawn as it was when it left the window (or first came into the wide
; view): a copy kept in the hack's RAM, its block, its picture and its place against that block,
; grey with margin_freeze_tint. The person itself goes on as in the original (the game's code and
; tables are never touched, its random numbers drawn as without the hack); back in the window it
; is drawn where it is, the copy dropped. Without the option, or in the window, the person where
; it is.
person:
    LDA      NPC_FLAGS,X
    BMI      :+                     ; not in use
@off:
    LDA      #$00
    STA      G_ON,X
@ret:
    RTS
:   AND      #$10
    BNE      @off                   ; not drawn ($C876)
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @real
    LDA      NPC_FLAGS,X
    LSR
    BCC      @window                ; in the game's window: where it is
    LDA      G_ON,X
    BNE      @copy
    JSR      capture                ; out of it: the copy made, once
    BCS      @ret
@copy:
    JMP      copy_draw
@window:
    LDA      #$00
    STA      G_ON,X
@real:
    LDA      #$00
    STA      WV_GREY
    LDA      NPC_ROW,X
    STA      WV_BR
    LDA      NPC_SCREEN_ROW,X
    STA      WV_BSR
    LDA      NPC_COLUMN,X
    STA      WV_BC
    LDA      NPC_SCREEN_COL,X
    STA      WV_BSC
    JSR      relpos
    BCS      @ret
    JSR      estimate
    LDA      NPC_X,X                ; its place against the block's: the game's 8-bit x and y
    SEC
    SBC      WV_EXL
    STA      WV_FX
    LDA      NPC_Y,X
    STA      WV_YS
    JSR      picture
    JMP      draw

; Person X's copy made (it just left the game's window): its block, its place against the
; block's, its picture. Carry set when it is out of the wide view (no copy: made when it comes in).
capture:
    LDA      NPC_ROW,X
    STA      WV_BR
    LDA      NPC_SCREEN_ROW,X
    STA      WV_BSR
    LDA      NPC_COLUMN,X
    STA      WV_BC
    LDA      NPC_SCREEN_COL,X
    STA      WV_BSC
    JSR      relpos
    BCC      :+
    RTS
:   JSR      estimate
    LDA      NPC_X,X
    SEC
    SBC      WV_EXL
    STA      G_FX,X
    LDA      NPC_Y,X
    SEC
    SBC      WV_EY
    STA      G_FY,X
    JSR      picture
    LDA      WV_TILE
    STA      G_TILE,X
    LDA      WV_ATTR
    STA      G_ATTR,X
    LDA      WV_BR
    STA      G_ROW,X
    LDA      WV_BSR
    STA      G_SROW,X
    LDA      WV_BC
    STA      G_COL,X
    LDA      WV_BSC
    STA      G_SCOL,X
    LDA      #$01
    STA      G_ON,X
    CLC
    RTS

; Person X's copy drawn: from its block against the leader's and the scroll, as the game places a
; person that stands.
copy_draw:
    LDA      G_ROW,X
    STA      WV_BR
    LDA      G_SROW,X
    STA      WV_BSR
    LDA      G_COL,X
    STA      WV_BC
    LDA      G_SCOL,X
    STA      WV_BSC
    JSR      relpos
    BCC      :+
    RTS
:   LDA      WV_DX                  ; only while its block is out of the window's columns (-9 to 8):
    CLC                             ; nearer, its sprites at the screen's edge would show over the
    ADC      #$09                   ; centre
    CMP      #18
    BCS      :+
    RTS
:   JSR      estimate
    LDA      G_FX,X
    STA      WV_FX
    LDA      WV_EY
    CLC
    ADC      G_FY,X
    STA      WV_YS
    LDA      G_TILE,X
    STA      WV_TILE
    LDA      G_ATTR,X
    STA      WV_ATTR
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WV_GREY
    JMP      draw

; Person X's picture ($C876): the set's first tile and the facing's, the step's picture; its
; attribute.
picture:
    LDY      NPC_PICTURE,X
    LDA      PICTURE_TILES,Y
    LDY      NPC_FACING,X
    CLC
    ADC      FACING_TILES,Y
    STA      WV_TILE
    LDA      NPC_STEP,X
    BPL      :+
    LDA      WV_TILE
    ORA      #$04
    STA      WV_TILE
:   LDA      NPC_FLAGS,X
    AND      #$40
    ORA      NPC_PALETTE,X
    STA      WV_ATTR
    RTS

; The place of a person that stands on the block of WV_DX, WV_DY (relpos): x on 16 bits
; WV_EXL/WV_EXH = (dx + 8) x 16 less the scroll's phase (WV_CDX), y WV_EY = (dy + 7) x 16 less
; WV_CDY (8 bits, as the game's sprite y).
estimate:
    LDA      WV_DX
    CLC
    ADC      #$08
    STA      WV_EXL
    LDA      #$00
    BIT      WV_EXL
    BPL      :+
    LDA      #$FF
:   STA      WV_EXH
    ASL      WV_EXL
    ROL      WV_EXH
    ASL      WV_EXL
    ROL      WV_EXH
    ASL      WV_EXL
    ROL      WV_EXH
    ASL      WV_EXL
    ROL      WV_EXH
    LDA      WV_CDX
    BMI      @neg
    LDA      WV_EXL
    SEC
    SBC      WV_CDX
    STA      WV_EXL
    BCS      @y
    DEC      WV_EXH
    BCC      @y
@neg:
    LDA      WV_EXL
    SEC
    SBC      WV_CDX
    STA      WV_EXL
    BCC      @y
    INC      WV_EXH
@y:
    LDA      WV_DY
    CLC
    ADC      #$07
    ASL
    ASL
    ASL
    ASL
    SEC
    SBC      WV_CDY
    STA      WV_EY
    RTS

; The four sprites of the person at WV_EXL/WV_EXH + WV_FX (signed), y WV_YS, its picture
; WV_TILE, WV_ATTR and flags WV_GREY.
draw:
    LDA      WV_FX
    TAY
    CLC
    ADC      WV_EXL
    STA      WV_HX
    TYA
    BPL      :+
    LDA      #$FF
    BNE      :++
:   LDA      #$00
:   ADC      WV_EXH
    STA      WV_HH
    LDA      #$00
    STA      WV_K
@sprite:
    ; Its places as the game's ($C8EB, the steps of $C974: y, x, x flipped).
    LDA      WV_K
    ASL
    CLC
    ADC      WV_K
    TAY
    LDA      SPRITE_PLACES,Y
    CLC
    ADC      WV_YS
    STA      WV_YS
    INY
    LDA      WV_ATTR
    AND      #$40
    BEQ      :+
    INY
:   LDA      SPRITE_PLACES,Y        ; x: a signed step
    TAY
    CLC
    ADC      WV_HX
    STA      WV_HX
    TYA
    BPL      :+
    LDA      #$FF
    BNE      :++
:   LDA      #$00
:   ADC      WV_HH
    STA      WV_HH
    JSR      sprite
    LDX      WV_SLOT
    INC      WV_K
    LDA      WV_K
    CMP      #$04
    BNE      @sprite
    RTS

; The block WV_BR, WV_BSR, WV_BC, WV_BSC against the leader's: WV_DY its rows less his (-8 to 8,
; the game's window, $F79F), WV_DX its columns less his (the screens -2 to 2 around). Carry set
; when out of those. X kept.
relpos:
    ; Its row less the leader's, within the game's window (-8 to 8, $F79F).
    LDA      WV_BSR
    SEC
    SBC      LEAD_SCREEN_ROW
    TAY
    LDA      WV_BR
    SEC
    SBC      LEAD_ROW
    CPY      #$00
    BEQ      @rw
    CPY      #$01
    BNE      :+
    CLC
    ADC      #15
    JMP      @rw
:   CPY      #$FF
    BNE      @far
    SEC
    SBC      #15
@rw:
    STA      WV_DY
    CLC
    ADC      #$08
    CMP      #$11
    BCS      @far
    ; Its column less the leader's (the screens -2 to 2 around).
    LDA      WV_BSC
    SEC
    SBC      LEAD_SCREEN_COL
    CLC
    ADC      #$02
    CMP      #$05
    BCS      @far
    ASL
    ASL
    ASL
    ASL
    SEC
    SBC      #$20
    CLC
    ADC      WV_BC
    SEC
    SBC      LEAD_COLUMN
    STA      WV_DX
    CLC
    RTS
@far:
    SEC
    RTS

; The scroll's phase, once a pass: how far the picture's scroll is from the leader's block less
; (8, 7), in pixels (a step moves the block at once and the scroll 2 pixels a frame): x from the
; plane's low byte ($FD), y from the ring of 240 ($FC), signed, -120 to 119.
phase:
    LDA      LEAD_COLUMN
    SEC
    SBC      #$08
    ASL
    ASL
    ASL
    ASL
    STA      WV_T0
    LDA      SCROLL_X
    SEC
    SBC      WV_T0
    STA      WV_CDX
    LDA      LEAD_ROW               ; the leader's block less 7, in the ring: 16 x ((row - 7) mod 15)
    SEC
    SBC      #$07
    BCS      :+
    ADC      #15
:   ASL
    ASL
    ASL
    ASL
    STA      WV_T0
    LDA      SCROLL_Y
    SEC
    SBC      WV_T0
    BCC      @below
    CMP      #120
    BCC      @set
    ADC      #$0F                   ; (carry set) less 240
    JMP      @set
@below:
    CMP      #136
    BCS      @set
    SEC
    SBC      #$10                   ; more 240
@set:
    STA      WV_CDY
    RTS

; Sprite WV_K of the person at WV_HX:WV_HH, y WV_YS: drawn on the second page when it is in a
; margin and the game's rule of the rows keeps it ($C90A: a person below or level with the leader
; hides a sprite of y below $20, one above it a sprite of y $C0 up).
sprite:
    LDA      WV_DY
    BMI      @above
    LDA      WV_YS
    AND      #$F0
    CMP      #$20
    BCC      @done
    BCS      @x
@above:
    LDA      WV_YS
    AND      #$F0
    CMP      #$C0
    BCS      @done
@x:
    LDA      WV_HH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @done
    LDA      WV_HX                  ; the left margin: from 256 - M - 7 to -8 (nearer, its
    CMP      #$F9                   ; right pixels would show over the centre, where the game
    BCS      @done                  ; hides such a sprite)
    CMP      WV_LV
    BCS      @drawn
@done:
    RTS
@right:
    LDA      WV_HX                  ; the right margin: below M
    CMP      WV_MO
    BCS      @done
@drawn:
    LDA      WV_INIT
    CMP      #$A5
    BEQ      :+
    JSR      page2_init
:   LDX      WV_N
    CPX      #64
    BCS      @done
    TXA
    ASL
    ASL
    TAX
    LDA      WV_YS
    STA      PAGE2,X
    LDA      WV_TILE
    CLC
    ADC      WV_K
    STA      PAGE2 + 1,X
    LDA      WV_ATTR
    STA      PAGE2 + 2,X
    LDA      WV_HX
    STA      PAGE2 + 3,X
    LDA      WV_HH
    STA      PAGE2_HI,X
    LDA      WV_GREY
    STA      PAGE2_HI + 1,X
    INC      WV_N
    RTS

; Smooth scrolling (the component smooth_scroll): the field frame's wait ($F70A, in place of
; JSR $C09F), the frame's work done: the scroll the next NMI writes, in world pixels (x from the
; plane of 512, y from the ring of 240, both made to agree with the leader's block less 8 across
; and 7 down). The game scrolls whole pixels: x and y, no fractions.
wide_smooth:
    HOLD_IN  0
    ; x. The estimate E: blocks B = screen column * 16 + column - 8, E = 16 B.
    LDA      LEAD_SCREEN_COL
    LSR
    LSR
    LSR
    LSR
    STA      WV_T1
    LDA      LEAD_SCREEN_COL
    ASL
    ASL
    ASL
    ASL
    ORA      LEAD_COLUMN
    SEC
    SBC      #$08
    STA      WV_T0
    BCS      :+
    DEC      WV_T1
:   LDX      #$04
:   ASL      WV_T0
    ROL      WV_T1
    DEX
    BNE      :-
    ; d = (the plane's x - E) modulo 512, from -256 to 255; the camera E + d.
    LDA      SCROLL_X
    SEC
    SBC      WV_T0
    STA      WV_HX
    LDA      PPU_CTRL
    SBC      WV_T1
    AND      #$01
    BEQ      :+
    LDA      #$FF
:   STA      WV_HH
    LDA      WV_T0
    CLC
    ADC      WV_HX
    STA      REPORT + 1
    LDA      WV_T1
    ADC      WV_HH
    STA      REPORT + 2
    ; y. The estimate: blocks B = screen row * 15 + row - 7, E = 16 B; E modulo 240 is
    ; 16 * ((row - 7) modulo 15).
    LDA      LEAD_SCREEN_ROW
    STA      WV_T0
    LDA      #$00
    STA      WV_T1
    LDX      #$04
:   ASL      WV_T0                  ; screen row * 16
    ROL      WV_T1
    DEX
    BNE      :-
    LDA      WV_T0                  ; - screen row: * 15
    SEC
    SBC      LEAD_SCREEN_ROW
    STA      WV_T0
    LDA      WV_T1
    SBC      #$00
    STA      WV_T1
    LDA      WV_T0                  ; + row - 7
    CLC
    ADC      LEAD_ROW
    STA      WV_T0
    LDA      WV_T1
    ADC      #$00
    STA      WV_T1
    LDA      WV_T0
    SEC
    SBC      #$07
    STA      WV_T0
    LDA      WV_T1
    SBC      #$00
    STA      WV_T1
    LDX      #$04
:   ASL      WV_T0                  ; * 16
    ROL      WV_T1
    DEX
    BNE      :-
    LDA      LEAD_ROW               ; E modulo 240
    SEC
    SBC      #$07
    BCS      :+
    ADC      #15
:   ASL
    ASL
    ASL
    ASL
    STA      WV_HX
    ; d = the ring's y less that, from -120 to 119.
    LDA      SCROLL_Y
    SEC
    SBC      WV_HX
    STA      WV_Y
    LDA      #$00
    SBC      #$00
    STA      WV_HH                  ; d on 16 bits, -239..239
    LDA      WV_HH
    BMI      @negative
    LDA      WV_Y
    CMP      #120
    BCC      @add
    SBC      #240
    STA      WV_Y
    LDA      #$FF
    STA      WV_HH
    BNE      @add
@negative:
    LDA      WV_Y
    CMP      #$88                   ; -120
    BCS      @add
    ADC      #240
    STA      WV_Y
    LDA      #$00
    STA      WV_HH
@add:
    LDA      WV_T0
    CLC
    ADC      WV_Y
    STA      REPORT + 4
    LDA      WV_T1
    ADC      WV_HH
    STA      REPORT + 5
    LDA      #$05                   ; x, y
    STA      REPORT
    JMP      FRAME_WAIT

; Invincible (the component invincible), the battles: the damage to a party general ($4B 0-6,
; bank 14 $9916, in place of JSR $FA3A with its operand $60D0): his soldiers ($60D0 + 4 n) are
; not taken; the game's subtraction's state is left as one of nothing ($FA3A: $00/$01 the
; operand, $05/$06 the call's place, $F3/$F4 X and Y, the carry set: no general lost).
TARGET          = $4B
wide_hp:
    HOLD_IN  0
    LDA      TARGET
    CMP      #$07
    BCS      @game
    STX      $F3
    STY      $F4
    LDA      #$D0
    STA      $00
    LDA      #$60
    STA      $01
    PLA                             ; the call's place, as $C25A reads it
    STA      $05
    PLA
    STA      $06
    SEC
    LDX      $F3
    LDY      $F4
    JMP      AFTER_DAMAGE
@game:
    JMP      SUBTRACT

; Invincible, the battle effect that takes a general out with his soldiers (bank 14 $BA8D, in place
; of LDY $4B / LDA #$00: effect $1A, $609C,Y and $60D0 + 4 Y zeroed): for a party general, the
; effect ends with nothing done ($BA4E, its end).
wide_kill:
    HOLD_IN  0
    LDA      TARGET
    CMP      #$07
    BCS      :+
    PLA
    PLA
    JMP      EFFECT_END
:   DEBT     3                      ; LDY zp / LDA # 5; the site's JSR 6 and its NOP 2
    LDY      TARGET
    LDA      #$00
    RTS

; Invincible, the event that halves every party general's soldiers (bank 13 $AB2F, in place of
; LDA #$02 / LDX #$00 / LDY #$02, the loop of $AB35): straight to its message ($AB4C).
wide_halve:
    HOLD_IN  0
    PLA
    PLA
    JMP      HALVED_END

; Level select (the component level_select): the field's test of the menu's buttons ($F152, in
; place of LDA $F7 / AND #$A0). B held and Select newly pressed (seen against the last field
; frame's buttons, refreshed after a gap of three frames, so that a Select held through a menu
; does nothing), standing: the party goes to the next place it has been in (the map's flag
; $6700 bit 1), as when it walks in through that place's door from where the door is (the door
; records of bank 7, $8000 / $8100; their parents, made by tools/build.py, set the map stack).
; Otherwise the game's own test.
wide_level:
    HOLD_IN  3                      ; LDA zp / AND # 5; the site's JSR 6 and its NOP 2
    LDA      FRAMES
    SEC
    SBC      WV_SEEN
    CMP      #$03
    LDA      FRAMES
    STA      WV_SEEN
    LDA      JOYPAD
    BCC      :+
    STA      WV_PAD                 ; a gap: no field frame for a while, Select only as held
:   LDA      WV_PAD
    EOR      #$FF
    AND      JOYPAD
    AND      #IN_SELECT
    STA      WV_T1                  ; (not Y: the game keeps its Y through $F152, saved at $F4 later)
    LDA      JOYPAD
    STA      WV_PAD
    LDA      WV_T1
    BEQ      @game
    LDA      JOYPAD
    AND      #IN_B
    BEQ      @game
    LDA      MOVING
    LSR
    BCS      @game
    JSR      warp_next
@game:
    LDA      JOYPAD
    AND      #$A0
    RTS

; A door record of the world map (Y) to map X: taken when its map was visited ($6700 bit 1, set
; when the party goes in, $BD43), not the map the party is in, and (first pass) past WV_TOWN.
; Carry set when taken; X and Y kept.
VISITED         = $6700
MAP             = $47
warp_try:
    LDA      WV_T0
    BNE      :+
    CPY      WV_TOWN
    BEQ      @no
    BCC      @no
:   CPX      MAP
    BEQ      @no
    LDA      VISITED,X
    AND      #$02
    BEQ      @no
    SEC
    RTS
@no:
    CLC
    RTS

; The warp to door record Y: the party set on the world map at its door (the map stack emptied,
; the world its bottom), then in through the door as the field does when a step ends on it
; ($F28B: $BC67, which finds the record by the place, keeps the world and the door on the map
; stack, sets the map and the place and draws them), then the field's frame goes on ($F29E, its
; stack as at the field loop's start $F13B).
BANK            = $C482         ; A: the bank at $8000 (the game's switch)
HOME_BANK       = $C480         ; A: the bank, also the field's home bank $43
DOORS_LOW       = $8000         ; bank 7: the door records' places
DOORS_HIGH      = $8100
STACK_DEPTH     = $6011         ; the map stack: its depth, its maps from $6012
STACK_MAPS      = $6012
WORLD_MAP       = $00
FIELD_STACK     = $30
RECORD          = $1A           ; the game's pointer of $BC67
warp_go:
    STY      WV_TOWN
    LDA      #$07
    JSR      BANK
    LDY      WV_TOWN
    LDA      DOORS_LOW,Y
    STA      RECORD
    LDA      DOORS_HIGH,Y
    STA      RECORD + 1
    LDY      #$00
    LDA      (RECORD),Y
    AND      #$3F
    STA      LEAD_ROW
    INY
    LDA      (RECORD),Y
    STA      LEAD_SCREEN_ROW
    INY
    LDA      (RECORD),Y
    STA      LEAD_COLUMN
    INY
    LDA      (RECORD),Y
    STA      LEAD_SCREEN_COL
    LDA      #$0E
    JSR      HOME_BANK
    LDA      #$00
    STA      STACK_DEPTH
    LDA      #WORLD_MAP
    STA      STACK_MAPS
    STA      MAP
    JSR      DOOR_IN
    LDX      #FIELD_STACK
    TXS
    JMP      FIELD_GO_ON

.include "warp.inc"

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Destiny of an Emperor (USA) widescreen hack pack.

Usage: python -I tools/build.py <Destiny of an Emperor (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (SNROM: 256 KiB of PRG in 16 banks
of 16 KiB, bank 15 fixed at $C000; CHR-RAM), each hook a 16 KiB bank and a CPU address with the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's code
the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH)
for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/destinyemperor.rs),
from the game's map data.

The level select's places (src/warp.inc, written here): the door records of bank 7 ($8000 /
$8100: a door's place, the place it leads to and its map) whose door is on the world map. Which
map a door is in is not in the records: it is found here by filling, from each place a record
leads to, the blocks the party can walk on (the block classes of bank 9, $B700 + 256 * tileset,
below $0E; the doors and links $0E/$0F stop it): the blocks no record's map reaches are the world
map's (the world is never entered through a record: the game returns to it through its map stack).
"""

NAME = 'Destiny of an Emperor (USA) widescreen'
SOURCE_CRC = 0xA558FB52         # Destiny of an Emperor (USA), data without the header
# The places of the Japanese builds (Tenchi o Kurau, both revisions) moved from the USA's, found
# by their instructions (probes/jpfind.py): the fixed bank's field code $0F bytes on, its map and
# people code $57 back, bank 13's halving $0F back; bank 14 differs between the revisions.
JAPAN_COMMON = {
    (15, 0xF6EF): 0xF6FE, (15, 0xF186): 0xF195, (15, 0xF8CD): 0xF8DC, (15, 0xE7FC): 0xE7A5,
    (15, 0xE966): 0xE90F, (15, 0xF70A): 0xF719, (15, 0xE5B1): 0xE55A, (15, 0xF152): 0xF161,
    (15, 0xF29E): 0xF2AD, (15, 0xFA3A): 0xFA49, (13, 0xAB2F): 0xAB20, (13, 0xAB4C): 0xAB3D,
    # the tables: the tilesets' metatiles, classes, and bank 14's map types
    (15, 0xD9B6): 0xD950, (15, 0xD80C): 0xD7A6,
}
JAPAN_REV0 = {**JAPAN_COMMON, **{
    (14, 0x9916): 0x992E, (14, 0x991B): 0x9933, (14, 0x9B57): 0x9B6F, (14, 0x9B5D): 0x9B75,
    (14, 0xBA8D): 0xBA9E, (14, 0xBA4E): 0xBA5F, (14, 0xBC67): 0xBC75, (14, 0xBF86): 0xBF94}}
JAPAN_REV1 = {**JAPAN_COMMON, **{
    (14, 0x9916): 0x9932, (14, 0x991B): 0x9937, (14, 0x9B57): 0x9B73, (14, 0x9B5D): 0x9B79,
    (14, 0xBA8D): 0xBAA2, (14, 0xBA4E): 0xBA63, (14, 0xBC67): 0xBC79, (14, 0xBF86): 0xBF98}}
# The builds: (name, region, places moved from the USA's, wide.s defines).
BUILDS = {
    0xA558FB52: (NAME, 'ntsc', {}, ()),
    0x1AC701B5: ('Tenchi o Kurau (Japan) widescreen', 'ntsc', JAPAN_REV0, ('JAPAN',)),
    0x637A7ACB: ('Tenchi o Kurau (Japan) (Rev 1) widescreen', 'ntsc', JAPAN_REV1, ('JAPAN', 'REV1')),
}
MOVED = {}                      # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 16
FIXED = 15


def at(bank, address):
    """A place of the USA build, moved for the build being made."""
    return (bank, MOVED.get((bank, address), address))


def fixed(address):
    return at(FIXED, address)


def call(bank, target):
    """The bytes of JSR target (a place of the USA build), as the build being made has them."""
    return jsr(at(bank, target)[1]).hex()


def layout():
    """The hooks, checks and aids of the build being made (MOVED set)."""
    return HOOKS(), CHECKS(), AIDS()


# The widescreen's patches: (place, the game's bytes, the new bytes); a place (bank, CPU address).
# The reset vector only: the margin asked for once (wide.s wide_boot); no code of the widescreen
# runs each frame, so with every option off the game runs as the original.
HOOKS = lambda: [
    (fixed(0xFFFC), 'd8 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset's start, the sprite build and its
# tables, the frame's wait, the map's people, the battle, the damage's subtraction and what follows
# it, the effect's end, the halving's message, the door entry and the field's loop it returns to.
CHECKS = lambda: [
    (fixed(0xFFD8), 0x07), (fixed(0xEFC9), 0x0C), (fixed(0xC7C1), 0x08), (fixed(0xC974), 0x1C),
    (fixed(0xC09F), 0x0E), (fixed(0xE7FC), 0x08), (fixed(0xC0D5), 0x06), (fixed(0xFA3A), 0x09),
    (fixed(0xC25A), 0x26), (at(14, 0x9B5D), 0x05), (at(14, 0x991B), 0x05), (at(14, 0xBA4E), 0x09),
    (at(13, 0xAB4C), 0x05), (at(14, 0xBC67), 0x0E), (fixed(0xF29E), 0x08), (fixed(0xC480), 0x09),
    (fixed(0xC47E), 0x02),
]
# The aids: (component, label, label_fr, hooks).
AIDS = lambda: [
    # The people in the margins: the NMI's count (the frame's settings), the field's sprite build
    # and the wait for the people's steps before a menu (the people of the margins drawn), a
    # map's people made and a battle (the page hidden); the menu wait's sprites hidden past the\n    # last (the people drawn before its sleep).
    ('margin_enemies', 'People in the margins', 'Habitants dans les marges', [
        (fixed(0xEEE0), 'e6 33 a2 0c', lambda s: jsr(s['wide_nmi'])),
        (fixed(0xF6EF), '20 c1 c7', lambda s: jsr(s['wide_pass'])),
        (fixed(0xF186), '20 d5 c0', lambda s: jsr(s['wide_menu'])),
        (fixed(0xC0E5), '20 52 c4', lambda s: jsr(s['wide_hide'])),
        (fixed(0xF8CD), call(FIXED, 0xE7FC), lambda s: jsr(s['wide_load'])),
        (at(14, 0x9B57), call(14, 0x9B5D), lambda s: jsr(s['wide_battle'])),
        (fixed(0xE966), call(14, 0x9B5D), lambda s: jsr(s['wide_battle'])),
    ]),
    # No slowdown: the NMI's test of its split (LDA $F0 / BMI): the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (fixed(0xEEFF), 'a5 f0 30 35', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the field frame's wait (JSR $C09F), the frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (fixed(0xF70A), '20 9f c0', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the battles' damage to a party general (bank 14 $9916, JSR $FA3A $60D0), the
    # effect that takes a party general out (bank 14 $BA8D), the event that halves the party's
    # soldiers (bank 13 $AB2F), the field's loss of soldiers ($E5B1: the food run out, the hurting
    # ground) returns at once.
    ('invincible', 'Invincible (no soldiers lost, in battle or in the field)',
     'Invincible (aucun soldat perdu, en combat ni sur le terrain)', [
        (at(14, 0x9916), call(FIXED, 0xFA3A), lambda s: jsr(s['wide_hp'])),
        (at(14, 0xBA8D), 'a4 4b a9 00', lambda s: jsr(s['wide_kill'])),
        (at(13, 0xAB2F), 'a9 02 a2 00', lambda s: jsr(s['wide_halve'])),
        (fixed(0xE5B1), 'a2 25', '60 ea'),
    ]),
    # Level select: the field's test of the menu's buttons (LDA $F7 / AND #$A0): B held and
    # Select pressed, the next place visited, through its door from the world map.
    ('level_select', 'Level select (in the field, hold B and press Select: the next place visited)',
     'Sélecteur de niveau (sur le terrain, B tenu et Select : le lieu visité suivant)', [
        (fixed(0xF152), 'a5 f7 29 a0', lambda s: jsr(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The level select's places: the door records whose door is on the world map.

DOORS_BANK = 7
MAP_BANK = 9
TYPES_BANK = 14
WORLD = 0x00                    # the world map, the bottom of the map stack ($6012)


def bank_byte(data, bank, address):
    return data[bank * 0x4000 + (address & 0x3FFF)]


def map_type(data, number):
    """bank 14 $BF86: a map's type (0 the world's, 1-3 towns and castles, 4 up the fields)."""
    value = bank_byte(data, TYPES_BANK, at(TYPES_BANK, 0xBF86)[1] + (number >> 1))
    return (value >> 4 if number & 1 == 0 else value) & 0x0F


def tileset_of(kind):
    """$BF34: the tileset of a map's type."""
    return 0 if kind == 0 else (1 if kind < 4 else 2)


def block_at(data, x, y, tileset):
    """$D8A4: the block at world block x, y (the chests and changed screens as at the start)."""
    screen_y, row = divmod(y, 15)
    screen_x, column = divmod(x, 16)
    if not (0 <= screen_y < 64 and 0 <= screen_x < 32):
        return None
    cell = 0xA700 + screen_y * 64 + screen_x * 2
    number, bank = bank_byte(data, MAP_BANK, cell), bank_byte(data, MAP_BANK, cell + 1)
    screen = 0x8000 + number * 72
    metatile = bank_byte(data, bank, screen + (row >> 1) * 8 + (column >> 1))
    if (bank_byte(data, bank, screen + 64 + (row >> 1)) << (column >> 1)) & 0x80:
        metatile += 256
    base = bank_byte(data, FIXED, fixed(0xD9B6)[1] + tileset) << 8
    return bank_byte(data, MAP_BANK, base + metatile * 4 + (row & 1) * 2 + (column & 1))


def block_class(data, block, tileset):
    """$D7C7: a block's class ($0E a door, $0F a link, from $10 a wall)."""
    return bank_byte(data, MAP_BANK, (bank_byte(data, FIXED, fixed(0xD80C)[1] + tileset) << 8) + block)


def door_records(data):
    """bank 7 $8000 / $8100: (door x, y, its width 2, the map it leads to, its place x, y)."""
    records = []
    for index in range(0xF0):
        at = bank_byte(data, DOORS_BANK, 0x8000 + index) | bank_byte(data, DOORS_BANK, 0x8100 + index) << 8
        r = [bank_byte(data, DOORS_BANK, at + k) for k in range(9)]
        records.append((r[3] * 16 + r[2], r[1] * 15 + (r[0] & 0x3F), r[8], r[7] * 16 + r[6], r[5] * 15 + r[4]))
    return records


def link_records(data):
    """bank 7 $8200 / $82B0: the links between maps of the same depth (their maps and places)."""
    links = []
    for index in range(0xB0):
        at = bank_byte(data, DOORS_BANK, 0x8200 + index) | bank_byte(data, DOORS_BANK, 0x82B0 + index) << 8
        r = [bank_byte(data, DOORS_BANK, at + k) for k in range(9)]
        links.append((r[8], r[7] * 16 + r[6], r[5] * 15 + (r[4] & 0x0F)))
    return links


def world_doors(data):
    """The door records whose door is on the world map: [(record, target map)]."""
    records = door_records(data)
    seeds = [(m, x, y) for (_, _, m, x, y) in records] + link_records(data)
    owner = {}
    for number, x0, y0 in seeds:
        tileset = tileset_of(map_type(data, number))
        work = [(x0, y0)]
        while work:
            x, y = work.pop()
            if (x, y) in owner:
                continue
            block = block_at(data, x, y, tileset)
            if block is None or block_class(data, block, tileset) >= 0x0E:
                continue
            owner[(x, y)] = number
            work += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    chosen, targets = [], set()
    for index, (x, y, target, _, _) in enumerate(records):
        near = {owner.get(p) for p in ((x, y - 1), (x, y + 1), (x - 1, y), (x + 2, y), (x + 1, y - 1),
                                       (x + 1, y + 1))} - {None}
        if near <= {WORLD} and target != WORLD and target not in targets:
            chosen.append((index, target))
            targets.add(target)
    return chosen


def warp_source(data):
    """src/warp.inc: the next world door whose place was visited, from WV_TOWN on."""
    chosen = world_doors(data)
    lines = ['; Written by tools/build.py: the door records on the world map (record, its map).',
             '; warp_next: the next of them past WV_TOWN whose map was visited ($6700 bit 1),',
             '; or the first; then the party goes in as through the door ($BC67).', '',
             'warp_next:', '    LDA      #$00', '    STA      WV_T0                  ; the pass: 0 past WV_TOWN, 1 any',
             '@pass:']
    for index, target in chosen:
        lines += [f'    LDX      #${target:02X}', f'    LDY      #${index:02X}', '    JSR      warp_try',
                  '    BCC      :+', '    JMP      warp_go', ':']
    lines += ['    LDA      WV_T0', '    BNE      :+', '    INC      WV_T0', '    JMP      @pass',
              ':   RTS', '']
    return '\n'.join(lines) + '\n', len(chosen)


# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, a hook's place (bank, CPU address)).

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


def offset_of(place):
    bank, address = place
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
    subprocess.run(tool('ca65') + ['-g', '-I', wsl_path(build)] + [a for d in defines for a in ('-D', d)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out, name, region, defines=()):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    source, places = warp_source(data)
    open(os.path.join(build, 'warp.inc'), 'w', newline='\n').write(source)
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    hooks, checks, aids = layout()
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*place, original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in checks:
        core.check(*place, length)
    for place, original, new in hooks:
        hook(core, place, original, new)
    for component, label, label_fr, places_ in aids:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places_:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks, {places} warp '
          f'places), pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]} ({crc:08X})'
    name, region, moved, defines = BUILDS[crc]
    MOVED.clear()
    MOVED.update(moved)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], name, region, defines)
        return
    if len(sys.argv) > 2 and sys.argv[2] == '--doors':
        for index, target in world_doors(data):
            x, y, _, tx, ty = door_records(data)[index]
            print(f'{index:02X} door ({y:3d},{x:3d}) -> map {target:02X} type {map_type(data, target)}'
                  f' at ({ty},{tx})')
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
