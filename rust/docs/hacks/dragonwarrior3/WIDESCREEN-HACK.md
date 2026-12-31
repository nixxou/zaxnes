# Dragon Warrior III (USA): the widescreen hack

This document describes completely the modification of *Dragon Warrior III (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `dragonwarrior3wide/disasm/zaxnes-local` and from the ROM's
own bytes, read with a 6502 disassembler at the addresses this document gives: the map format is
not in the disassembly's notes, it was decoded from the fixed bank's map routines.

Every option of the list is here, in the USA build and in the two Japanese *Dragon Quest III*
(section 3.9: the same map, people and field code at other places, their own NMI hooks).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Dragon Warrior III (USA)*, MMC1 (SUROM), 512 KiB PRG, 8 KiB CHR-RAM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `A86A5318` |
| Pack | `dragonwarrior3-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Other builds | *Dragon Quest III - Soshite Densetsu e... (Japan)*, data CRC-32 `A49B48B8`, `dragonquest3-japan-widescreen.zxpk`; its Rev 1, `869501CA`, `dragonquest3-japan-rev1-widescreen.zxpk` (256 KiB SNROM, bank 15 fixed) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks (15 and 31, both below `$EC99`) and in banks 0 and 13; nothing in the game's free space |
| Margin decoder | `rust/crates/zax-nes/src/wide_decode/dragonwarrior3.rs` |

## 2. The game

### 2.1 Banks

SUROM: the bank at `$8000` is `$06D5` (`$FF91` keeps it, `$FF94` sets it), its bit 4 the half of
the 512 KiB. The fixed bank at `$C000` is bank 15, or bank 31 in the upper half; the two are the
same bytes below `$EC99`, and the map code (`$ECB9` up) is only in bank 15. A hook of the fixed
bank below `$EC99` is written in both. Far calls go through `BRK` and two bytes.

### 2.2 The maps

The game draws its maps in cells of 16 x 16 pixels (2 x 2 tiles) on a plane of two nametables
side by side (64 x 30 tiles), the player's cell at the screen's column 8 and row 7. `$2F` is the
map's kind: bit 0 a town, castle or dungeon, bit 1 Alefgard. A cell's metatile is what `$ECB9`
(towns `$EF3E`) gives:

- **The overworlds** (`$2F` = 0 the upper world, 2 Alefgard), the player's cell at `$2A`, `$2B`:
  a row of runs per map row, its address at bank 5 `$8018` + 2 y (`$8118` from y 128; Alefgard
  `$9A95`). Each byte is a kind (top 3 bits, 0-6) and a count less one (low 5 bits); `$E0`-`$E7`
  a run of kind 7; `$E8`-`$FF` one cell of the kind in the low 5 bits (`$EE19`). Then the
  story's changes (`$EFDF`, `$F07A`, `$F0A0`, `$F0D0`: the snow north and south, the Rainbow
  Drop's bridge, the risen shrine, the drained water, from the flags `$60B6` and `$60C5`).
  Outside the map: water on the upper world (cells 4 to `$FB`), the frame of Alefgard (`$F01E`,
  outside `[3, $8D) x [3, $83)`). A water cell takes its shore from its four neighbours (`$DBB5`:
  left, down, right, up; metatile `$1F` + the bits of the land ones, land being any kind but 0,
  `$17`, `$1B`, `$1F` below `$2F`).
- **A town, castle or dungeon** (`$2F` bit 0), the player's cell at `$30`, `$31`: one byte per
  cell in PRG-RAM from `$7400`, `$88` cells a row, `$89` rows (`$EFB2`); outside, the map's
  border metatile `$8A` or its checks (`$EF6D`). The top 3 bits of a cell are its area: a cell of
  another area than the player's (`$8C`) shows the roof `$20` (outside) or `$21` (inside), but in
  the areas from `$19` a cell whose kind is 7 (`$DB72`).

A metatile's four tiles are the bytes at PRG-RAM `$7200` + 4 x the metatile (top left, top right,
bottom left, bottom right), its palette the low two bits of `$7300` + the metatile, as the game
loads them for the map.

The camera: the player's cell is set at the start of a step and the scroll (`$06D0` with `$06D3`
bit 0, `$06D1` of 240 lines) follows it, `$87` pixels behind in the direction `$0644` (0 up, 1
right, 2 down, 3 left). The screen's top left cell is the player's less 8 across and 7 down, less
that lag. The game hides the screen's left 8 pixels (`PPUMASK` `$18`).

### 2.3 The people

The people of a town are records from `$0110`, 4 bytes, `$FF` ending them: the cell x and y; the
sprite set (low 4 bits) and the 16 frames of a step (high 4 bits); the facing (bits 0-1), the
group of OAM sprites (bits 2-5, 0: none), the step under way (bit 6), fixed (bit 7). All of them
are made when the map is loaded; none is made or removed while walking. The overworlds have no
people (the fights are random, on a screen of their own).

The game draws the people whose cell is on the screen and in the player's area (`$F619`), each
with the 4 sprites of its set, facing and the walk's frame (`$0645` bit 7) at PRG-RAM `$6E00` +
64 x set + 16 x facing + 8 x frame (tile, attributes), at the screen's x 16 (cell x - player's +
8) and OAM y 16 (cell y - player's + 7) - 5, both moved with the scroll's lag and a walking
person's 16 - its step's frame.

It steps a person only while its cell is on the screen (bank 13 `$96B7`: the test `$F7C2` at
`$96F0` for a step begun, at `$9B95` for each frame of it), and only one with sprites in its OAM
group (`$9736`): the game's own sleep of the people off the screen.

### 2.4 The frame

The NMI (`$C96C`) does the PPU work (`$CA5C`, sprite DMA), the sound (`$C981`: `LDA #$1E` /
`JSR $FF94`, `JSR $8000`), restores the bank twice (`$C993` and `$C999`, the same `$06D5`, nothing
between them), counts the frame (`INC $06D2` at `$C99F`), and then reads the byte at the
interrupted PC (`$C9C3`-`$C9D6`, its pointer at `$A1`-`$A2`) to resume a bank switch it broke.
The main loop waits for the frame at `$C341` (`LDA $06D2` / `CMP $06D2` / `BEQ` at
`$C344`-`$C348`, then `JMP $C90A`, the sprites' rotation). The field loop (`$CC5C`) calls the
wait at `$CD7A` and the step at `$CD7D` (`JSR $D5AB`). Buttons at `$CB53`: `$14` pressed this
frame, `$16` held, bits A 1, B 2, Select 4, Start 8, up `$10`, down `$20`, left `$40`, right `$80`.
`$32` is `$FD` in a fight.

The party's hit points are at `$071C` + 2 n (their maximum at `$0724`), its status at `$073C` +
2 n (`$80` alive) and `$073D` + 2 n (`$20` poisoned). The only routine that takes hit points is
bank 0 `$9302` (`SBC $CF` / `SBC $D0`), entry 5 of bank 0's table at `$8000`, reached through the
PRG-RAM call `$6B3E` (`JSR $C4A0`, index `$25`) or `BRK $25`. Every loss goes through it:

- the fights' blows and spells, and the instant deaths (bank 4 `$8F8F`: a damage of `$FFFF`,
  `JMP $6B3E`); the death itself (bank 4 `$926A`: the status 0, the body) follows a zero only;
- the field (bank 14 `$B288`: the damage `$64`, `JSR $6B3E`): the poison's step (`$B118`, one
  hit point per member whose `$073D` has `$20`) and the floors' and swamps' (`$B1EE`: the cell's
  kind `$93` of each member, 7 on the overworld, or by its properties `$6DE0` in a dungeon, two
  hit points or the barrier's).

The other stores to `$071C` raise or set them (bank 0 `$92C6` the heal, capped; `$A2A5` the
revival, to the maximum; bank 1 `$8A06` and `$8D80`, the story and the change of class, which
halves the maximum and sets the points to it, a rule of the game, not a loss).

The Return spell: bank 6 `$B59D` sets the place `$05` (0-14 the upper world, 15-19 Alefgard; its
table at `$B60C`: x, y, the ship's x and y), and its tail `$B561` loads the map, shows the party,
and ends with the field loop's `RTS`.

## 3. The hack

### 3.1 The margins (A1)

The decoder builds every cell of the margins from the game's map data as `$ECB9` and `$EF3E` do
(section 2.2), anchored on the player's cell, the lag and the scroll of each row; it fills any
margin the host offers (`MAX_MARGIN` 248). It checks itself against the PPU: a row of which too
few columns show the map (the title, the menus over the whole row, the fights) keeps empty
margins. The game's windows sit over the map in the centre; the margins show the map under them.
The masked left column of the screen is decoded too.

### 3.2 The NMI routine (`wide_nmi`, `$C999`)

The second bank restore of the NMI (`LDA $06D5` / `JSR $FF94`, the same as the first at `$C993`)
is replaced by `JSR wide_nmi` / `JMP $C99F`. The routine asks for the margin (`$3003`), and draws
the people in the margins when there are some to draw: a margin, `margin_enemies` on, a town, no
fight. With nothing to draw (margin 0, `margin_enemies` off, an overworld, a fight) it takes
exactly the 120 cycles of the game's restore (its tests branch-free, all its branches in one
page), writes the overclock 0 (or 255 with `no_slowdown`), and the main loop has the CPU time it
had to the cycle: a lag frame ends as late as in the original game.

The people are drawn in the NMI, after the sprite DMA, not in the main loop: the game's NMI reads
the byte at the interrupted PC (`$C9D0`), and code in the zone fantome interrupted there would
have it read a PPU register. Their drawing asks for 96 lines of overclock (`HACK_LINES`): at most
1760 instructions were measured (Reeve, margin 248), about 6700 cycles (59 lines).

### 3.3 The people in the margins (A2, `margin_enemies`)

For each record (section 2.3) whose cell is in the wide view and in the player's area
(`$F619`'s rule, the cell's top 3 bits equal to `$8C`), the routine draws the sprite columns
(8 pixels) that fall in a margin, on the second sprite page (`$3300`, its x's high bytes at
`$3400` + 4 n) with the game's tiles, attributes and the walk's frame; the game's own sprites,
all on the screen, are left as they are. A person half on the screen is drawn by the game on the
screen and by the routine in the margin: seamless at the edges. The page is ready for the next
frame: the scroll's lag and a walking person's step are taken one frame ahead (the NMI after
the DMA). At most 64 sprites on the page; the sprites of the frame before cleared.

With `margin_freeze` (off by default) the people of the margins stand still, as the game keeps
them off the screen (they still turn round, a person crossing onto the screen steps again);
`margin_freeze_tint` draws them grey (the page's asleep flag, `$3401` + 4 n bit 0).

With `margin_freeze` off, they walk in the margins as on the screen: the two screen tests of the
steps (`$96F0`, `$9B95`, `JSR $F7C2`) become `wide_walk_screen` (the game's test, then the wide
view's), and a person without OAM sprites steps without the update of its sprites (`$9736`,
`wide_walk_group`: to `$9741` instead of `$9722`); the second page draws it whole.

### 3.4 Invincible (A7, `invincible`)

Bank 0 `$930A` and `$9311` (Japan `$92EB`, `$92F2`): `SBC $CF` / `SBC $D0` (the hit points less
the damage) read as `SBC #$00`. Bytes only. As every loss of hit points goes through that routine
(section 2.4), the fights' blows, the spells, the instant deaths, the poison and the damage floors
take nothing; the party can still be put to sleep or paralysed (no hit points lost), and the game's
own rules that set hit points (the change of class) stay.

### 3.5 No slowdown (A8, `no_slowdown`)

At the NMI's sound call (`$C981`, in place of `LDA #$1E` / `JSR $FF94`): the overclock 255, then
the game's call. The main loop gets nearly a frame more of CPU time; the idle loop (`$C344`-
`$C348`) ends it as soon as the game waits.

### 3.6 Smooth scrolling (A9, `smooth_scroll`)

At the main loop's wait (`$C341`, in place of `LDA $06D2`): the map pixel at the screen's top left
across and down, 16 x the player's cell less 128 and 112, less the lag `$87` in its direction,
reported in whole pixels (status 5); then the game's `LDA $06D2`.

### 3.7 Level select (A10, `level_select`)

At the field loop's step call (`$CD7D`, in place of `JSR $D5AB`): Select pressed (in the field,
no step under way, `$87` = 0) takes the next of the Return spell's 20 places, Left + Select the
previous (`WV_TOWN`, from 0 the first time); the place goes in `$05`, bank 6 is set and the
spell's own code places the party (`$B59D`) and goes there (`$B561`, its `RTS` ending the field
loop's call). Otherwise the game's `JSR $D5AB`. The game's flags are not changed: a place reached
early is as the game has it then.

### 3.8 Not here, for this game

- **Attacks in the 4:3 screen (A4, `attacks_4_3`)**: the game has no attack in the field; the
  fights are on a screen of their own, with no margin to reach. Not listed.
- **Spawns at the widescreen edge (A5, `margin_edge_spawns`)**: the game has no generator nor
  spawn band: every person's record is made with the map (section 2.3). Not listed.
- **Reserve and slotless (A6)**: no person is ever left out for want of a slot: all the records
  are there from the map's load, and the people of the margins take no OAM group nor slot of the
  game (they are drawn from their records on the second page). Not listed.
- **Enemies on the overworld**: there are none to draw (random fights).

### 3.10 The step's test of the cell ahead (fixed after the owner's movie of Rev 1)

The decoder side was made in Zaxnes on 2026-12-31 (`dragonwarrior3.rs`): with `$87` 0, each row takes the
better of the anchors with no lag and with a lag of 16 toward `$0644` (a tie keeps no lag); frame 100
of the movie shows no black band.

A step in the field moves the player's cell first (`$30`/`$31` in a town, `$2A`/`$2B` on an
overworld, and the record at `$0100`), then calls the test of that cell (USA `$D7B6` for a town,
`$D7C0` for an overworld; Japan `$D74D`, `$D757`; Rev 1 `$D75C`, `$D766`), which takes the cell
back when the way is shut. When the way is open come the step's far call (`BRK $0C $07`) and only
then the lag `$87` = 16 that the scroll follows. While the test or the far call runs, the cell is
one ahead of the picture with no lag. The test runs events of its own: the guard of Aliahan's gate
(Rev 1 `$D7F4`: the map 0, `$60C6` bit 7, the cell row `$18`) shows a message of some 40 frames
(`BRK $87 $77` at `$D806`), then the cell is taken back (`DEC $31` at `$D643`). In the owner's
movie (Rev 1, frames 86-125) the cell was `$18`, `$87` 0, the picture still that of the cell
`$17`: everything placed from the cell and `$87` was a whole cell off.

- **The people of the margins and the smooth scrolling (fixed in the pack).** `people_pend` (the
  people's drawing in the NMI) and `smooth_lag` (the camera report at `$C341`) take a lag of 16 in
  the direction `$0644` while the test runs. They find it from the stack: the step routine is
  called from the field loop (the main's `JSR` at `$01FE`-`$01FF`, the field loop's at
  `$01FC`-`$01FD`), so the return address of its `JSR` to the test (or of the far call's `BRK`) is
  the word at `$01FA`-`$01FB` (`step_site`, the nine addresses of each build: Rev 1 `$D586`,
  `$D59A`, `$D5BD`, `$D5D1`, `$D607`, `$D61B`, `$D63E`, `$D652` and the `BRK` `$D5E3`; Japan
  `$D577`... `$D643`, `$D5D4`; USA `$D5E0`... `$D6AC`, `$D63D`), read only when that word is in
  use (the interrupted S at most `$F9`, from S in the routine: the NMI's path is 12 bytes deep, the
  wait's 4). The two hooks are the same size as the bytes they replace in `people_draw`
  (`LDA #$00` / `STA WV_LX`) and `wide_smooth` (`LDA $87` / `BEQ` / `CMP #$10`), and the new code
  is after all the old: no routine of the pack moved, so the timing of the old code is unchanged
  (its branches cross the same pages).
- **The margins' background (needs the Zaxnes core, not done here).** The black bands of the
  owner's notes are the decoder's (`rust/crates/zax-nes/src/wide_decode/dragonwarrior3.rs`,
  `Map::anchor`): anchored on `$31` = `$18` with `$87` 0, its rows were one cell (16 lines) off
  the nametable; the rows where fewer than 6 of 32 columns still matched kept empty margins (the
  black bands, more of them as the message window covered the centre), the others showed the map
  16 lines too high. Measured on the nametables of frame 86: anchored on the cell `$17` (a lag of
  16 down), all 30 rows of the picture match 32 of 32. The decoder cannot see the stack pointer, so
  the fix needed there: when `$87` is 0, count the centre's matching columns for the anchor with
  no lag and for the anchor with a lag of 16 in the direction `$0644` (the cell one back), and use
  the better (a tie keeps no lag), best once per frame for all the rows; it holds for the three
  builds and the overworlds (the same step code). The pack cannot do it: the decoder reads the
  game's RAM, and changing `$87` or `$31` during the test would change the game (`$87` has some
  40 readers in the fixed bank).

### 3.9 Other builds (A12)

| Build | Data CRC-32 | Pack |
|---|---|---|
| *Dragon Warrior III (USA)* | `A86A5318` | `dragonwarrior3-widescreen.zxpk` (the only USA dump of No-Intro) |
| *Dragon Quest III - Soshite Densetsu e... (Japan)* | `A49B48B8` | `dragonquest3-japan-widescreen.zxpk` (`-D JAPAN`) |
| *Dragon Quest III - Soshite Densetsu e... (Japan) (Rev 1)* | `869501CA` | `dragonquest3-japan-rev1-widescreen.zxpk` (`-D JAPAN -D REV1`) |

The Japanese builds are a 256 KiB SNROM (16 banks, bank 15 fixed), with most banks moved (13 of
16 less than a quarter the same bytes as the USA's). Their map code is the USA's to the
instruction at other places (`$ECB9`-`$F20B` is their `$E200`, Rev 1 `$E20F`; `$DB72` their
`$DAF0`, Rev 1 `$DAFF`), with the same RAM and PRG-RAM, the overworld in bank 5 too, its row
tables 4 bytes on (`$801C`, `$811C`, `$9A99`): the decoder takes them with that shift. The places
by role:

| Role | USA | Japan | Rev 1 |
|---|---|---|---|
| a person on the screen (`ON_SCREEN`) | `$F7C2` | `$ED09` | `$ED18` |
| the people's draw (`$F619`) | `$F619` | `$EB60` | `$EB6F` |
| the steps (bank 13): begun, its frames, the sprites' test | `$96F0`, `$9B95`, `$9736` | `$96EB`, `$9BA1`, `$9731` | the same |
| their step made, none (bank 13) | `$9741`, `$9722` | `$973C`, `$971D` | the same |
| the field loop's step call | `$CD7D` (`JSR $D5AB`) | `$CD26` (`JSR $D542`) | `$CD2D` (`JSR $D551`) |
| the wait for the frame | `$C341` | `$C341` | `$C341` |
| the Return spell (bank 6) | `$B59D`, `$B561`, table `$B60C` | `$B5A7`, `$B56B`, `$B616` | the same |
| the bank set and kept, set | `$FF91`, `$FF94` | `$FFBD`, `$FFC2` | the same |
| the damage (bank 0) | `$930A`, `$9311` | `$92EB`, `$92F2` | the same |

Their NMI (`$C955`) has one bank restore only (`$C972`), the sound in bank 1 (`$C96A`), and calls
`$C9B6` (the MMC1 reset `INC $FFDF`, the CHR banks `$06C7` and `$06C8` again, the mirroring 0)
through subroutines. The cycles the hack's routine takes are taken from those calls:

- `wide_pre` (`$C967`, in place of `JSR $C9B6` / `LDA #$01` / `JSR $FFC2`, then `JMP $C96F`) makes
  the same writes in the same order, without the calls and returns and the stores of A back to
  `$06C7` and `$06C8` (the same values), and zeroes the frame's settings: 161 cycles for the game's
  193;
- `wide_nmi` (`$C972`, in place of `LDA $06D5` / `JSR $FFC2`, then `JMP $C978`) asks for the
  margin, chooses (a margin, `margin_enemies`, a town; branch-free but one), restores the bank:
  80 cycles for the game's 48.

241 cycles both ways with nothing to draw. The fight's test is in the drawing (a fight in a
dungeon with the people on draws nothing but is not timed to the cycle). `no_slowdown`'s hook is
the NMI's sound call (`$C96F`, `JSR $8000`): `wide_pre` zeroes the overclock before it.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the people of the towns and castles drawn in the margins (section 3.3) |
| `margin_freeze` | 5 | off | the people of the margins still, as the game keeps them off the screen |
| `margin_freeze_tint` | 6 | off | the still people of the margins drawn grey |
| `invincible` | 1 | off | no hit points lost (bank 0 `$9302` takes nothing) |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported at the main loop's wait (`$C341`) |
| `level_select` | 4 | off | in the field, Select: the next of the Return spell's places, Left + Select: the previous |

With a margin of 0, or `margin_enemies` off (and the aids off), the game is the original, to the
cycle.

## 5. Checks

- The decoder's model against the nametables (the game's own drawing): a town (Aliahan) 960 of 960
  tiles, the overworld 896 of 960 (the 64 others under the status window), and frames in the
  middle of a step 960 of 960. Pictures at margin 128: the overworld left of Aliahan, Aliahan, Reeve
  continuous from the centre.
- The people (margin 128, Reeve and Aliahan): people drawn in the margins, a person crossing the
  right edge seamless; still and grey with the defaults; awake (`margin_freeze` off) a person walks
  in the left margin, the other people's random steps the same as the original's.
- CPU: at most 1759 instructions of the hack in a frame (Reeve, margin 248), 1134 in Aliahan.
- Invincible: a fight from the same state, the hit points `$071C` kept at 17 with the option, 17 to
  14 without (written at `$931F`).
- No slowdown: on by default; with it, a played run on the overworld takes its steps earlier than
  the original's (no lag frames), as it should.
- Smooth scrolling: the camera less the playfield constant on the moving frames of a walk on the
  overworld; none reported in a fight.
- Level select: Select on the overworld by Aliahan: Reeve (cell `$9F`, `$C1`), then Romaly (`$34`,
  `$59`); Reeve entered after it.
- Parity (A11) from power-on, 6000 frames (`probes/parity6k.ps1`): the game without the pack
  (`PATCH=0 OPTS=0`) against the pack with every option bit off at margin 0, the same inputs (the
  title, the name, the house, Aliahan, then the field walked), RAM, PRG-RAM and nametables compared
  every 500 frames, in the three builds: all the same but one byte under the stack pointer at some
  checkpoints (USA `$01DA` `9E`>`9B` at 5500 and 6000; Japan and Rev 1 `$01E0` `77`>`74` at 1500).
  It is the low byte of the hook's return address (`JSR` at `$C999`, the game's at `$C99C`; Japan
  `$C972`, the game's `$C975`), pulled by the routine's `RTS` in the same NMI: freed stack, written
  again by the next push before any pull. An instruction trace of the 61 frames around each
  checkpoint has no read of that byte by address, and no other byte ever differs.
- Parity (A11), against the game without the pack, RAM, PRG-RAM and nametables after 1200 frames,
  idle and played (walking in all four directions, A and B), in Reeve and on the overworld:
  - margin 0, every option off: the same but one byte of the stack under its pointer (`$01CC`, the
    hook's return address);
  - margin 128, every option off; margin 128 with each aid alone (`invincible`, `level_select`):
    the same, that byte apart;
  - margin 128, `margin_enemies` with `margin_freeze` (with or without the tint), idle: the same
    but the stack under its pointer (the drawing's return addresses); played in Reeve: the same
    but the stack and the order of the sprites in the game's OAM page (the rotation `$C90A`, a
    frame in which the overclock gave the main loop more time than the drawing took);
  - `smooth_scroll` alone, played on the overworld: its routine runs in the main loop before the
    wait, so in a lag frame the next step can start a frame later: the frame counter, the sound
    timers and the stack differ, the map, the party and the people the same;
  - `no_slowdown` and `margin_freeze` off change the game on purpose (no lag frames; people walking
    in the margins).
- Invincible, by pokes on the overworld by Aliahan (the USA and both Japanese builds): the poison
  (`$073D` = `$A0`): 17 to 15 in 400 frames without the option, 17 kept with it; a damage floor
  (the member's cell kind `$93` = 7 each frame): 17 to 5 without, 17 kept with it.
- The Japanese builds, each from power-on (new game, the house, Aliahan led by the mother, the
  overworld by the cell poked as for the USA): the margins against the game's own picture after
  the camera moved (a town: 4 cells across and 7 down; the overworld: 3 cells across): the left and
  right margins the same pixels as the centre then shows (1.000, with the offset the centre takes);
  the people drawn (grey with the tint), awake they walk in the margins in Reeve (a record's x 16 to
  8 where still it stays); invincible as above; the level select: Reeve, then Romaly, Reeve entered;
  smooth scrolling: the camera one pixel a frame with the playfield; parity (1200 frames, the
  town's led walk and a played overworld run) at margin 0, margin 128 options off, each aid alone:
  the same but one byte under the stack pointer in Rev 1 (the hook's return address); with the
  still people in a town, the stack and the OAM page's order (the rotation's phase, `$0079`).
- The step's test of the cell ahead (section 3.10), Rev 1, the owner's movie (margin 128,
  `margin_enemies`, `no_slowdown`, `smooth_scroll`) and frames after it: at frame 110 (the guard's
  message, `$31` = `$18`, `$87` 0) a person of the left margin is drawn at line 204 as at frame 85
  before the step, where the pack before the fix drew it at 188 (16 lines too high); frames 60, 80
  and 85 (no test under way) the same pictures as the pack before the fix, to the byte. The
  margins' background of those frames stays the decoder's (section 3.10, the core's fix).
- After that fix, the three builds, 6000 frames from power-on with the inputs of
  `probes/parity6k.ps1` (the harness `zax-harness render --trace-ram`, the CPU RAM after every
  frame): margin 0 with every option off, the new pack against the pack before the fix: the same
  RAM on every frame, the stack too (no routine moved); margin 128 with the defaults: USA the same
  on every frame; Japan and Rev 1 the same until frame 974, the first frame with people drawn in a
  town, from which the pack before the fix also differs from the game without the pack (the
  drawing's time in the NMI, the OAM rotation's phase, section 5 above): the frames differ from
  there in both, as they did before.
- Not checked in play: the story's changes of the overworld (`$60B6`, `$60C5`: snow, bridge,
  shrine, water) in the margins, the decoder following `$EFDF`-`$F0D0` but no save that far;
  Alefgard walked in the margins (decoded from its table, its frame at `$F01E`).

## Appendices

### A. `src/wide.s`

```asm
; Dragon Warrior III (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dragonwarrior3.rs) builds the cells around the screen from
; the game's own map data, as its $ECB9 / $EF3E do.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies (the people)
OPT_NO_SLOWDOWN = $04           ; no_slowdown
OPT_FREEZE      = $20           ; margin_freeze (the people of the margins still)
OPT_TINT        = $40           ; margin_freeze_tint
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the people's margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M

WV_SX           = EXT + $203    ; the smooth scrolling's scratch
WV_SY           = EXT + $204
WV_PAD          = EXT + $205    ; the buttons of the last frame (the level select)
WV_TOWN         = EXT + $206    ; the level select's place, 0-19
WV_LX           = EXT + $207    ; the people: the scroll's lag across and down (signed)
WV_LY           = EXT + $208
WV_N            = EXT + $209    ; the second page's next sprite (4 n)
WV_COUNT        = EXT + $20A    ; its sprites placed
WV_R            = EXT + $20B    ; the record (offset from $0100)
WV_T            = EXT + $20C    ; scratch
WV_U            = EXT + $20D
WV_V            = EXT + $20E
WV_XL           = EXT + $20F    ; the person's x on the screen, 16 bits
WV_XH           = EXT + $210
WV_YL           = EXT + $211    ; its OAM y, 16 bits
WV_YH           = EXT + $212
WV_PL           = EXT + $213    ; its cell's offset in the town's map
WV_PH           = EXT + $214
WV_C            = EXT + $215    ; the column (0 or 8)
WV_ROW          = EXT + $216    ; the row (0 or 8)
WV_SXL          = EXT + $217    ; the column's x, 16 bits
WV_SXH          = EXT + $218
WV_COLS         = EXT + $219    ; the columns in a margin
WV_MC           = EXT + $21A    ; the margin in cells + 1 (left)
WV_MR           = EXT + $21B    ; 16 + the margin in cells (right)
WV_LAST         = EXT + $21C    ; the sprites placed last frame
WV_INIT         = EXT + $21D    ; $A5 once the page was cleared
WV_AWAKE        = EXT + $21E    ; people awake in the margins (margin_freeze off)
WV_MW           = EXT + $21F    ; 16 + 2 x the margin's cells: the wide view's width in cells
WV_ALL          = EXT + $220    ; the person has no sprites: all its columns in the view drawn
WV_TINT         = EXT + $221    ; 1: the people of the margins drawn grey (asleep)
WV_SAVEX        = EXT + $222    ; the smooth scrolling: the game's X, kept
WIDE_LAYOUT     = EXT + $007    ; W: bit 2, the second sprite page
EXTRA_OAM       = EXT + $300    ; the second sprite page ($5007 bit 2), OAM format
EXTRA_SPRHI     = EXT + $400    ; high byte of the x of its sprite n at $5400 + 4n

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 96            ; the overclock the people's drawing in the NMI needs (no_slowdown
.endif                          ; off): 1760 instructions at most measured in Reeve at margin 248,
                                ; about 6700 cycles (59 lines), more people in a bigger town

; The game.
FRAME_COUNT     = $06D2         ; the NMI's frame counter
MAP_KIND        = $2F           ; bit 0: a town, castle or dungeon; bit 1: Alefgard
WORLD_X         = $2A           ; the player's cell on an overworld
WORLD_Y         = $2B
TOWN_X          = $30           ; the player's cell in a town
TOWN_Y          = $31
STEP_LEFT       = $87           ; the pixels left of a step (the scroll's lag)
FACING          = $0644         ; 0 up, 1 right, 2 down, 3 left
JOY_NEW         = $14           ; the buttons pressed this frame ($CB53: A 1, B 2, Select 4,
JOY_HELD        = $16           ; Start 8, up $10, down $20, left $40, right $80) and held since
IN_SELECT       = $04
IN_LEFT         = $40
.ifdef JAPAN
; Dragon Quest III (Japan), its two revisions: the same map, people and field code moved, a
; 256 KiB SNROM with its fixed bank 15 alone.
SET_BANK        = $FFBD         ; A: the bank at $8000
SET_BANK_KEEP   = $FFC2         ; the same without keeping it at $06D5
RETURN_PLACE    = $B5A7
RETURN_GO       = $B56B
.ifdef REV1
FIELD_TILE      = $D551
.else
FIELD_TILE      = $D542
.endif
BANK            = $06D5         ; the bank at $8000
CHR_LOW         = $06C7         ; the CHR banks the NMI writes again ($C9B6)
CHR_HIGH        = $06C8
SOUND_BANK      = $01           ; the NMI's sound bank ($C96A)
.else
SET_BANK        = $FF91         ; A: the bank at $8000 (and the half of the 512 KiB)
SET_BANK_KEEP   = $FF94         ; the same without keeping it at $06D5
RETURN_PLACE    = $B59D         ; the Return spell's place $05 (0-14 the upper world, 15-19 Alefgard)
RETURN_GO       = $B561         ; the spell's way there after its $B59D: the map loaded, the
                                ; party shown, its RTS ending the field loop's call
FIELD_TILE      = $D5AB         ; the field loop's call the level select's hook replaces
.endif
RETURN_BANK     = $06
RETURN_PLACES   = 20
WAIT_FRAME      = $C341         ; the main loop's wait for the next frame
NMI_STATE       = $32           ; $FD in a fight
BATTLE          = $FD
POINTER         = $A1           ; the NMI's own pointer ($C9C3), the people's in their routine
PEOPLE          = $0100         ; the people's records from $0110, 4 bytes, $FF ends them
TOWN_WIDTH      = $88           ; the town's map: its width
AREA            = $8C           ; the player's area (the cells' top 3 bits)
TOWN_MAP        = $7400         ; the town's map in PRG-RAM, a byte per cell
PEOPLE_SPRITES  = $6E00         ; the people's sprite sets in PRG-RAM, 64 bytes each
WALK_FRAME      = $0645         ; bit 7: the frame of the walk
.ifdef JAPAN
.ifdef REV1
ON_SCREEN       = $ED18
.else
ON_SCREEN       = $ED09
.endif
STEP_GO         = $973C
STEP_NONE       = $971D
.else
ON_SCREEN       = $F7C2         ; carry set: the town's cell X, Y on the screen
STEP_GO         = $9741         ; bank 13: a person's step made, after its sprites' update
STEP_NONE       = $9722         ; bank 13: no step
.endif

.segment "CODE"
.org $2000

.ifdef JAPAN
; Dragon Quest III (Japan): the NMI has one bank restore only ($C972), so the time of the routine
; is taken from the NMI's own bank writes, made here without their calls and returns, to the same
; registers in the same order with the same values:
;
; - wide_pre ($C967, in place of JSR $C9B6 / LDA #$01 / JSR $FFC2, then JMP $C96F to the sound
;   call): the MMC1 reset ($C9B6's INC $FFDF), the CHR banks $06C7 and $06C8 ($C637, $C64E,
;   whose stores of A back to $06C7 and $06C8 are left out: the same values), the mirroring 0
;   ($C665), the sound bank 1 ($FFC2): the game's 193 cycles, 161 here with the JSR and the JMP;
; - wide_nmi ($C972, in place of LDA $06D5 / JSR $FFC2, then JMP $C978 to the frame counter): the
;   choice and the bank restore: the game's 48 cycles, 80 here with nothing to draw.
;
; 241 cycles both ways: the main loop has the CPU time it had to the cycle. Their branches are
; all in this page ($2000-$20FF, no page crossed); wide_nmi's test is branch-free but one.
wide_pre:
    INC      $FFDF                  ; 6  the MMC1's shift register reset ($FFDF holds $80)
    LDA      CHR_LOW                ; 4
    STA      $9FFF                  ; 4  CHR bank 0, 5 writes
    LSR                             ; 2
    STA      $9FFF                  ; 4
    LSR                             ; 2
    STA      $9FFF                  ; 4
    LSR                             ; 2
    STA      $9FFF                  ; 4
    LSR                             ; 2
    STA      $9FFF                  ; 4
    LDA      CHR_HIGH               ; 4
    STA      $BFFF                  ; 4  CHR bank 1
    LSR                             ; 2
    STA      $BFFF                  ; 4
    LSR                             ; 2
    STA      $BFFF                  ; 4
    LSR                             ; 2
    STA      $BFFF                  ; 4
    LSR                             ; 2
    STA      $BFFF                  ; 4
    LDA      #$00                   ; 2
    STA      WIDE_OVERCLOCK         ; 4  the frame's settings: nothing drawn (wide_nmi and the
    STA      WIDE_LAYOUT            ; 4  no_slowdown component's sound call set them again)
    STA      WV_MO                  ; 4
    STA      WV_AWAKE               ; 4
    STA      $DFFF                  ; 4  the control (mirroring) 0
    LSR                             ; 2
    STA      $DFFF                  ; 4
    LSR                             ; 2
    STA      $DFFF                  ; 4
    LSR                             ; 2
    STA      $DFFF                  ; 4
    LSR                             ; 2
    STA      $DFFF                  ; 4
    LDA      #SOUND_BANK            ; 2
    STA      $FFFF                  ; 4  the sound's bank at $8000
    LSR                             ; 2
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    RTS                             ; 6  152 with the 6 of the RTS

wide_nmi:
    LDA      WIDE_HOST              ; 4
    AND      #$F8                   ; 2
    STA      WIDE_REQ               ; 4
    CMP      #$01                   ; 2  carry: a margin
    LDA      #$00                   ; 2
    ROL                             ; 2
    AND      WIDE_OPTIONS           ; 4  bit 0: margin_enemies
    AND      MAP_KIND               ; 3  bit 0: a town (castle, dungeon)
    BNE      @draw                  ; 2
    LDA      BANK                   ; 4  the game's bank restore
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    LSR                             ; 2
    STA      $FFFF                  ; 4
    NOP                             ; 2
    NOP                             ; 2
    NOP                             ; 2
    NOP                             ; 2  65 cycles to here
    RTS
@draw:
    LDA      BANK
    JSR      SET_BANK_KEEP
    LDA      WIDE_HOST
    AND      #$F8
    STA      WV_M
    STA      WV_MO
    EOR      #$FF                   ; 256 - M
    CLC
    ADC      #$01
    STA      WV_LOL
    JSR      wide_people            ; nothing with a fight
    ; The CPU time the drawing needs, unless no_slowdown asked for more.
    LDA      NMI_STATE
    CMP      #BATTLE
    BEQ      @clocked
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clocked
    LDA      #HACK_LINES
    STA      WIDE_OVERCLOCK
@clocked:
    RTS

; No slowdown (the component no_slowdown): the NMI's sound call ($C96F, in place of JSR $8000):
; nearly a frame more of CPU time.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      $8000
.else
; The NMI's second restore of the bank ($C999, in place of LDA $06D5 / JSR $FF94, followed by a
; JMP $C99F): the settings of the frame, after the sprites' DMA. That restore is the same as the
; one before it ($C993, the same $06D5, nothing between them), so it is left out.
;
; With nothing to draw (margin 0, the people off, an overworld, a fight) the routine takes 105
; cycles: with the JSR, its RTS and the JMP after it, the 120 of the game's LDA, JSR and $FF94
; (110 with its RTS). The game's main loop then has the CPU time it had to the cycle, and a frame
; it ends late (a lag frame while walking) ends as late: the frame counter, the steps and the
; sounds stay the original's. Its branches are all in this page ($2000-$20FF, no page crossed),
; and the tests that choose are branch-free but one.
wide_nmi:
    LDA      WIDE_HOST              ; 4
    CMP      #MAX_MARGIN            ; 2
    BCC      @under                 ; 3 / 2
    LDA      #MAX_MARGIN            ; 2
    BCS      @margin                ; 3 (carry set): 7 both ways
@under:
    NOP                             ; 2
    NOP                             ; 2
@margin:
    AND      #$F8                   ; 2
    STA      WIDE_REQ               ; 4
    STA      WV_M                   ; 4
    EOR      #$FF                   ; 2  256 - M (0 when M is 0: no margin)
    CLC                             ; 2
    ADC      #$01                   ; 2
    STA      WV_LOL                 ; 4
    ; People to draw: a margin, margin_enemies, a town (castle, dungeon), no fight.
    LDA      WV_M                   ; 4
    CMP      #$01                   ; 2  carry: a margin
    LDA      #$00                   ; 2
    ROL                             ; 2
    AND      WIDE_OPTIONS           ; 4  bit 0: margin_enemies
    AND      MAP_KIND               ; 3  bit 0: a town
    STA      WV_T                   ; 4
    LDA      NMI_STATE              ; 3
    EOR      #BATTLE                ; 2
    CMP      #$01                   ; 2  carry: no fight
    LDA      #$00                   ; 2
    ROL                             ; 2
    AND      WV_T                   ; 4
    BNE      @draw                  ; 2
    STA      WV_MO                  ; 4  nothing to draw: the game's screen alone
    STA      WIDE_LAYOUT            ; 4
    STA      WV_AWAKE               ; 4
    ; The overclock: none, or 255 with no_slowdown (its component asked for it at $C981).
    LDA      WIDE_OPTIONS           ; 4
    AND      #OPT_NO_SLOWDOWN       ; 2
    CMP      #$01                   ; 2  carry: no_slowdown
    LDA      #$00                   ; 2
    SBC      #$00                   ; 2  $FF without it, 0 with it
    EOR      #$FF                   ; 2
    STA      WIDE_OVERCLOCK         ; 4
    NOP                             ; 2
    NOP                             ; 2  105 cycles to here
    RTS
@draw:
    LDA      WV_M
    STA      WV_MO
    JSR      wide_people
    ; The CPU time the drawing needs, unless no_slowdown asked for more.
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clocked
    LDA      #HACK_LINES
    STA      WIDE_OVERCLOCK
@clocked:
    RTS

; No slowdown (the component no_slowdown): the NMI's sound bank switch ($C981, in place of
; LDA #$1E / JSR $FF94): nearly a frame more of CPU time.
wide_clock:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @off
    LDA      #$FF
    STA      WIDE_OVERCLOCK
@off:
    LDA      #$1E
    JMP      SET_BANK_KEEP
.endif

; Smooth scrolling (the component smooth_scroll): the main loop's wait for the next frame ($C341,
; in place of LDA $06D2), the frame's work done: the map pixel at the top left of the picture the
; next NMI shows. The player's cell (the overworld's $2A/$2B or a town's $30/$31) is set at a
; step's start, the scroll following $87 pixels behind in the direction $0644: the screen's top
; left cell is the player's less 8 across and 7 down. X and Y are the game's.
wide_smooth:
    LDA      MAP_KIND
    AND      #$01
    BEQ      @world
    LDA      TOWN_X
    STA      WV_SX
    LDA      TOWN_Y
    STA      WV_SY
    JMP      @cells
@world:
    LDA      WORLD_X
    STA      WV_SX
    LDA      WORLD_Y
    STA      WV_SY
@cells:
    ; x = 16 cell - 128, y = 16 cell - 112, 16 bits.
    LDA      WV_SX
    LSR
    LSR
    LSR
    LSR
    STA      REPORT + 2
    LDA      WV_SX
    ASL
    ASL
    ASL
    ASL
    SEC
    SBC      #$80
    STA      REPORT + 1
    LDA      REPORT + 2
    SBC      #$00
    STA      REPORT + 2
    LDA      WV_SY
    LSR
    LSR
    LSR
    LSR
    STA      REPORT + 5
    LDA      WV_SY
    ASL
    ASL
    ASL
    ASL
    SEC
    SBC      #$70
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      #$00
    STA      REPORT + 5
    ; The step's lag, back from the cell the player is stepping to (smooth_lag: $87, or a whole
    ; cell while the step's test of the cell ahead runs; the same bytes as LDA $87 / BEQ / CMP #$10
    ; there were, so that no routine of the pack moves).
    JSR      smooth_lag
    BEQ      @report
    NOP
    BCS      @report
    STA      WV_SX
    LDA      FACING
    AND      #$03
    BEQ      @up
    CMP      #$02
    BEQ      @down
    BCC      @right
    LDA      REPORT + 1             ; left: the camera is ahead, + lag
    CLC
    ADC      WV_SX
    STA      REPORT + 1
    BCC      @report
    INC      REPORT + 2
    BCS      @report
@right:
    LDA      REPORT + 1
    SEC
    SBC      WV_SX
    STA      REPORT + 1
    BCS      @report
    DEC      REPORT + 2
    BCC      @report
@up:
    LDA      REPORT + 4
    CLC
    ADC      WV_SX
    STA      REPORT + 4
    BCC      @report
    INC      REPORT + 5
    BCS      @report
@down:
    LDA      REPORT + 4
    SEC
    SBC      WV_SX
    STA      REPORT + 4
    BCS      @report
    DEC      REPORT + 5
@report:
    LDA      #$05                   ; x and y, whole pixels
    STA      REPORT
    LDA      FRAME_COUNT
    RTS

; Level select (the component level_select): the field loop's call after its wait ($CD7D, in
; place of JSR $D5AB). Select pressed between two steps takes the party to the next of the
; Return spell's 20 places (Left held: the previous), through the spell's own setting of the
; place (bank 6 $B59D: the overworld, the cell, the ship) and the spell's own way there ($B561:
; the map loaded, the party shown), whose RTS ends the field loop's call as $D5AB's would. (The
; way out of a town, $D18B, left the party unable to enter a town: its $06B9 kept $FF.)
wide_level:
    LDA      JOY_NEW
    ORA      JOY_HELD
    STA      WV_SX                  ; the buttons down now
    TAY
    EOR      WV_PAD
    STY      WV_PAD
    AND      WV_SX
    AND      #IN_SELECT
    BEQ      @game
    LDA      STEP_LEFT
    BNE      @game
    LDX      WV_TOWN
    LDA      WV_SX
    AND      #IN_LEFT
    BNE      @previous
    INX
    CPX      #RETURN_PLACES
    BCC      @place
    LDX      #$00
    BEQ      @place
@previous:
    DEX
    BPL      @place
    LDX      #RETURN_PLACES - 1
@place:
    STX      WV_TOWN
    STX      $05
    LDA      #RETURN_BANK
    JSR      SET_BANK
    JSR      RETURN_PLACE
    JMP      RETURN_GO
@game:
    JMP      FIELD_TILE

; The people in the margins (margin_enemies): in the NMI (wide_nmi, after the game's PPU work and
; its sprite DMA), which no NMI interrupts: the second sprite page that the next DMA latches with
; the console's, from the state the main loop leaves for that frame, the step's lag one less and
; a walking person's step one frame on. (Not in the main loop: the game's NMI reads the byte at
; the address it interrupted ($C9CE, the BRK calls' check), which in the zone fantome is a PPU
; register.) The people of the town whose cells are in the margins are drawn there from their
; records (the zero page $A1-$A2, which the NMI sets after this at $C9C3, is the routine's
; pointer); the page is hidden in the fights, the overworld and with no margin.
;
; A person's record (from $0110, 4 bytes, $FF ends them): its cell x and y, its sprite set (low
; 4 bits) and the 16 frames of a step (high 4 bits), its facing (bits 0-1), its step under way
; (bit 6). The game draws the people whose cell is on the screen and in the player's area
; ($F619: the cell's top 3 bits equal to $8C), each with the 4 sprites (top left, top right, bottom
; left, bottom right) of its set, facing and the frame of the walk ($0645 bit 7) at PRG-RAM
; $6E00 + 64 x set + 16 x facing + 8 x frame (tile, attributes), at the screen's x 16 (cell x -
; player's + 8) and its OAM y 16 (cell y - player's + 7) - 5, both moved with the scroll's lag
; ($87) and a walking person's 16 - its step's frame. Here a sprite column of a person in a
; margin goes on the second sprite page with its x's high byte; the game's own sprites, all on
; the screen, are left as they are.
wide_people:
    LDA      #$00
    STA      WV_AWAKE
    STA      WV_TINT
    LDA      MAP_KIND
    AND      #$01
    BEQ      @off
    LDA      NMI_STATE
    CMP      #BATTLE
    BEQ      @off
    ; Asleep (margin_freeze): the game's own rule, the people of the margins still, grey with
    ; margin_freeze_tint; else awake.
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @asleep
    LDA      #$01
    STA      WV_AWAKE
    BNE      @set
@asleep:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @set
    LDA      #$01
    STA      WV_TINT
@set:
    LDA      #$04                   ; the second sprite page on
    STA      WIDE_LAYOUT
    JMP      people_draw
@off:
    LDA      #$00
    STA      WIDE_LAYOUT
    RTS

people_draw:
    ; The scroll's lag across and down (signed) in the next frame, from the step under way: none,
    ; or a whole cell while the step's test of the cell ahead runs (people_pend: WV_LX, and A for
    ; WV_LY; the same bytes as LDA #$00 / STA WV_LX there were, so that no routine moves).
    JSR      people_pend
    NOP
    NOP
    STA      WV_LY
    LDA      STEP_LEFT
    BEQ      @lagged
    CMP      #$10
    BCS      @lagged
    SEC
    SBC      #$01
    BEQ      @lagged
    TAY
    LDA      FACING
    AND      #$03
    TAX
    TYA
    CPX      #$01
    BEQ      @lag_right
    CPX      #$02
    BEQ      @lag_down
    EOR      #$FF                   ; up or left: - lag
    CLC
    ADC      #$01
    CPX      #$03
    BEQ      @lag_right
@lag_down:
    STA      WV_LY
    JMP      @lagged
@lag_right:
    STA      WV_LX
@lagged:
    ; The page's first use: all of it hidden.
    LDA      WV_INIT
    CMP      #$A5
    BEQ      @ready
    LDA      #$A5
    STA      WV_INIT
    LDA      #64
    STA      WV_LAST
@ready:
    ; The margin in cells: MC = (M + 15) / 16 + 1 to the left, 16 + MC - 1 to the right.
    LDA      WV_M
    CLC
    ADC      #$0F
    LSR
    LSR
    LSR
    LSR
    STA      WV_MC
    ASL
    CLC
    ADC      #$11
    STA      WV_MW                  ; 17 + 2 x cells: the awake steps' test
    LDA      WV_MC
    CLC
    ADC      #$10
    STA      WV_MR
    INC      WV_MC
    LDA      #$00
    STA      WV_N
    STA      WV_COUNT
    LDA      #$10
    STA      WV_R
@record:
    LDX      WV_R
    CPX      #$70
    BCS      @fill
    LDA      PEOPLE,X
    CMP      #$FF
    BEQ      @fill
    JSR      person
    LDA      WV_R
    CLC
    ADC      #$04
    STA      WV_R
    LDA      WV_COUNT
    CMP      #64
    BCC      @record
@fill:
    ; The sprites of the last frame past this one's, hidden.
    LDA      WV_COUNT
    LDY      WV_LAST
    STA      WV_LAST
    CMP      #64
    BCS      @full                  ; the page is full
    STY      WV_T
    CMP      WV_T
    BCS      @full                  ; no more than last frame
    LDX      WV_N
    LDA      #$F8
@clear:
    STA      EXTRA_OAM,X
    INX
    INX
    INX
    INX
    INC      WV_COUNT
    LDY      WV_COUNT
    CPY      WV_T
    BCC      @clear
@full:
    RTS

; One person (X: its record's offset from $0100).
person:
    ; A person with sprites in the console's page is the game's on the screen: only its columns
    ; in a margin are drawn here. One without (off the screen, or walked in awake): all of them.
    LDA      PEOPLE + 3,X
    AND      #$3C
    BEQ      @no_sprites
    LDA      #$00
    BEQ      @sprites
@no_sprites:
    LDA      WV_AWAKE
@sprites:
    STA      WV_ALL
    ; Its cell from the screen's left (signed): 1-14 wholly on the screen (unless all is drawn),
    ; or past the margins, give nothing to draw; nor a cell above the screen's first row or below
    ; its last.
    LDA      PEOPLE,X
    SEC
    SBC      TOWN_X
    CLC
    ADC      #$08
    STA      WV_T
    LDA      WV_ALL
    BNE      @sides
    LDA      WV_T
    SEC
    SBC      #$01
    CMP      #$0E
    BCC      @far
@sides:
    LDA      WV_T
    BPL      @right_side
    CLC
    ADC      WV_MC                  ; left: from - (margin's cells + 1)
    BMI      @far
    BPL      @near
@right_side:
    CMP      WV_MR                  ; right: below 16 + margin's cells
    BCS      @far
@near:
    LDA      PEOPLE + 1,X
    SEC
    SBC      TOWN_Y
    CLC
    ADC      #$08                   ; rows -1 to 15 of the screen: 0-16
    CMP      #$11
    BCC      @placed
@far:
    RTS
@placed:
    ; x = 16 (cell - player's + 8) + lag, 16 bits.
    JSR      times16
    STA      WV_XL
    STY      WV_XH
    LDA      WV_LX
    JSR      add_signed_x
    ; y = 16 (cell - player's + 7) - 5 + lag, kept when within the screen.
    LDA      PEOPLE + 1,X
    SEC
    SBC      TOWN_Y
    CLC
    ADC      #$07
    STA      WV_T
    JSR      times16
    STA      WV_YL
    STY      WV_YH
    LDA      #$FB
    JSR      add_signed_y
    LDA      WV_LY
    JSR      add_signed_y
    ; A walking person: 16 - its step's frame back from the cell it steps to, the frame one on.
    LDA      PEOPLE + 3,X
    AND      #$40
    BEQ      @still
    LDA      PEOPLE + 2,X
    LSR
    LSR
    LSR
    LSR
    EOR      #$FF
    SEC
    ADC      #$0F                   ; 16 - (frame + 1)
    STA      WV_T
    LDA      PEOPLE + 3,X
    AND      #$03
    BEQ      @walk_up
    CMP      #$02
    BEQ      @walk_down
    BCC      @walk_right
    LDA      WV_T                   ; walking left: from the right
    JSR      add_signed_x
    JMP      @still
@walk_right:
    LDA      WV_T
    EOR      #$FF
    CLC
    ADC      #$01
    JSR      add_signed_x
    JMP      @still
@walk_up:
    LDA      WV_T
    JSR      add_signed_y
    JMP      @still
@walk_down:
    LDA      WV_T
    EOR      #$FF
    CLC
    ADC      #$01
    JSR      add_signed_y
@still:
    ; Its columns in a margin (bit 0 the left one, bit 1 the right one)?
    LDA      #$00
    STA      WV_COLS
    LDA      #$08
    STA      WV_C
    JSR      column_x
    ROL      WV_COLS
    LDA      #$00
    STA      WV_C
    JSR      column_x
    ROL      WV_COLS
    LDA      WV_COLS
    BEQ      @out
    JSR      area_matches
    BNE      @out
    JSR      sprite_set
    LDA      #$00
    STA      WV_C                   ; the column: 0 left, 8 right
@column:
    LSR      WV_COLS
    BCC      @next_column
    JSR      column_x               ; its x
    LDA      #$00
    STA      WV_ROW
    JSR      put_sprite
    LDA      #$08
    STA      WV_ROW
    JSR      put_sprite
@next_column:
    LDA      WV_C
    BNE      @out
    LDA      #$08
    STA      WV_C
    BNE      @column
@out:
    LDX      WV_R
    RTS

; People awake in the margins (margin_freeze off, margin_enemies on): the game steps a person
; only while its cell is on the screen (bank 13 $96F0: a step begun; $9B95: each of its frames,
; the cell it comes from), and only one with sprites in the console's page ($9736: none off the
; screen, the step not made). Awake, a person in the wide view steps as on the screen: its step
; begun and its frames counted where the game counts them; the game's own move of its sprites
; ($9C7E) leaves a person without sprites alone, and the second sprite page draws it.
;
; The screen test of a step (in place of JSR $F7C2, X and Y the cell): the game's, then the wide
; view's when awake. Carry set: on the screen.
wide_walk_screen:
    JSR      ON_SCREEN
    BCS      @done
    LDA      WV_AWAKE
    BEQ      @no
    TXA                             ; across: the cell from the screen's left within the margins
    SEC
    SBC      TOWN_X
    CLC
    ADC      #$08
    CLC
    ADC      WV_MC
    CMP      WV_MW
    BCS      @no
    TYA                             ; down: as the game, the player's row less 7 to plus 7
    SEC
    SBC      TOWN_Y
    CLC
    ADC      #$07
    CMP      #$0F
    BCS      @no
    SEC
    RTS
@no:
    CLC
@done:
    RTS

; The step's sprites (in place of AND #$3C / BEQ $9722 / TAY, A the person's flags): a person
; without sprites steps when awake, its sprites' update skipped ($9741); else none ($9722).
wide_walk_group:
    AND      #$3C
    BEQ      @none
    TAY
    RTS
@none:
    PLA
    PLA
    LDA      WV_AWAKE
    BEQ      @still
    JMP      STEP_GO
@still:
    JMP      STEP_NONE

; A = WV_T x 16, WV_T signed: A the low byte, Y the high one.
times16:
    LDA      WV_T
    LDY      #$00
    CMP      #$80
    BCC      @positive
    DEY
@positive:
    STY      WV_U
    ASL
    ROL      WV_U
    ASL
    ROL      WV_U
    ASL
    ROL      WV_U
    ASL
    ROL      WV_U
    LDY      WV_U
    RTS

; x += A (signed).
add_signed_x:
    LDY      #$00
    CMP      #$80
    BCC      @positive
    DEY
@positive:
    CLC
    ADC      WV_XL
    STA      WV_XL
    TYA
    ADC      WV_XH
    STA      WV_XH
    RTS

; y += A (signed).
add_signed_y:
    LDY      #$00
    CMP      #$80
    BCC      @positive
    DEY
@positive:
    CLC
    ADC      WV_YL
    STA      WV_YL
    TYA
    ADC      WV_YH
    STA      WV_YH
    RTS

; Z set when the person's cell (X: its record) is in the player's area: the map's byte at
; PRG-RAM $7400 + width x y + x, top 3 bits, against $8C ($F619 through $EF34).
area_matches:
    LDA      #$00
    STA      WV_PL
    STA      WV_PH
    STA      WV_U
    LDA      TOWN_WIDTH
    STA      WV_T
    LDA      PEOPLE + 1,X
    STA      WV_V
    LDY      #$08
@bit:
    LSR      WV_V
    BCC      @skip
    LDA      WV_PL
    CLC
    ADC      WV_T
    STA      WV_PL
    LDA      WV_PH
    ADC      WV_U
    STA      WV_PH
@skip:
    ASL      WV_T
    ROL      WV_U
    DEY
    BNE      @bit
    LDA      PEOPLE,X
    CLC
    ADC      WV_PL
    STA      POINTER
    LDA      WV_PH
    ADC      #>TOWN_MAP
    STA      POINTER + 1
    LDY      #$00
    LDA      (POINTER),Y
    AND      #$E0
    CMP      AREA
    RTS

; The person's 8 bytes of sprites at POINTER (X: its record): $6E00 + 64 set + 16 facing + 8 frame.
sprite_set:
    LDA      PEOPLE + 2,X
    AND      #$0F
    STA      WV_T
    LDA      #$00
    STA      WV_U
    LDY      #$06                   ; x 64
@shift:
    ASL      WV_T
    ROL      WV_U
    DEY
    BNE      @shift
    LDA      PEOPLE + 3,X
    AND      #$03
    ASL
    ASL
    ASL
    ASL
    ORA      WV_T
    STA      WV_T
    LDA      WALK_FRAME
    BPL      @frame
    LDA      WV_T
    ORA      #$08
    STA      WV_T
@frame:
    LDA      WV_T
    STA      POINTER
    LDA      WV_U
    CLC
    ADC      #>PEOPLE_SPRITES
    STA      POINTER + 1
    RTS

; Carry set when the column WV_C (0 or 8) of the person is in a margin: its x in WV_SXL/H.
column_x:
    LDA      WV_XL
    CLC
    ADC      WV_C
    STA      WV_SXL
    LDA      WV_XH
    ADC      #$00
    STA      WV_SXH
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @no
    LDA      WV_SXL                 ; left: from 256 - M
    CMP      WV_LOL
    BCC      @no
    LDA      WV_LOL
    BEQ      @no                    ; no margin
    SEC
    RTS
@right:
    LDA      WV_SXL                 ; right: below M
    CMP      WV_M
    BCS      @no
    SEC
    RTS
@screen:
    LDA      WV_ALL                 ; on the screen: the game's, unless the person has no sprites
    BEQ      @no
    SEC
    RTS
@no:
    CLC
    RTS

; One sprite (row WV_ROW 0 or 8, column WV_C) on the second page, if its y is on the screen.
put_sprite:
    LDA      WV_COUNT
    CMP      #64
    BCS      @skip
    LDA      WV_YL
    CLC
    ADC      WV_ROW
    STA      WV_V
    LDA      WV_YH
    ADC      #$00
    BNE      @skip                  ; above or below the screen
    LDA      WV_V
    CMP      #$EF
    BCS      @skip
    LDX      WV_N
    STA      EXTRA_OAM,X
    LDA      WV_ROW                 ; the pair: (row / 4 + column / 8) x 2
    LSR
    LSR
    STA      WV_U
    LDA      WV_C
    LSR
    LSR
    LSR
    ORA      WV_U
    ASL
    TAY
    LDA      (POINTER),Y
    STA      EXTRA_OAM + 1,X
    INY
    LDA      (POINTER),Y
    STA      EXTRA_OAM + 2,X
    LDA      WV_SXL
    STA      EXTRA_OAM + 3,X
    LDA      WV_SXH
    STA      EXTRA_SPRHI,X
    LDA      WV_TINT                ; bit 0: the asleep tint
    STA      EXTRA_SPRHI + 1,X
    TXA
    CLC
    ADC      #$04
    STA      WV_N
    INC      WV_COUNT
@skip:
    LDX      WV_R
    RTS

; The step's test of the cell ahead. A step in the field moves the player's cell first (the
; town's $30/$31 or the overworld's $2A/$2B, and the record at $0100), then calls the test of that
; cell (USA $D7B6 for a town, $D7C0 for an overworld; Japan $D74D, $D757; Rev 1 $D75C, $D766),
; which takes the cell back when the way is shut; when it is open, the step's far call (BRK $0C
; $07), and only then the lag $87 = 16 that the scroll follows. While the test or the far call
; runs, the cell is one ahead of the picture with no lag: the test's own events (the guard of
; Aliahan's gate, a message of some 40 frames, the cell then taken back: the owner's movie of Rev 1)
; show for frames with the picture a whole cell behind the cell. The step routine is called from
; the field loop (the main's JSR at $01FE-$01FF, the field loop's at $01FC-$01FD), so the return
; address of its JSR to the test (or of the far call's BRK) is the word at $01FA-$01FB, one of the
; nine below. step_site: C set when it is one of them; the caller has checked that the word is in
; use (the stack below it). A only.
.macro STEP_SITE place
    .local next
    LDA      $01FB
    CMP      #>place
    BNE      next
    LDA      $01FA
    CMP      #<place
    BEQ      step_yes
next:
.endmacro
step_site:
.ifdef JAPAN
.ifdef REV1
    STEP_SITE $D586                 ; left, town: JSR $D75C at $D584
    STEP_SITE $D59A                 ; left, overworld: JSR $D766 at $D598
    STEP_SITE $D5BD                 ; up
    STEP_SITE $D5D1
    STEP_SITE $D607                 ; right
    STEP_SITE $D61B
    STEP_SITE $D63E                 ; down
    STEP_SITE $D652
    STEP_SITE $D5E3                 ; the step's far call, BRK $0C $07 at $D5E1
.else
    STEP_SITE $D577                 ; left, town: JSR $D74D at $D575
    STEP_SITE $D58B                 ; left, overworld: JSR $D757 at $D589
    STEP_SITE $D5AE                 ; up
    STEP_SITE $D5C2
    STEP_SITE $D5F8                 ; right
    STEP_SITE $D60C
    STEP_SITE $D62F                 ; down
    STEP_SITE $D643
    STEP_SITE $D5D4                 ; the step's far call, BRK at $D5D2
.endif
.else
    STEP_SITE $D5E0                 ; left, town: JSR $D7B6 at $D5DE
    STEP_SITE $D5F4                 ; left, overworld: JSR $D7C0 at $D5F2
    STEP_SITE $D617                 ; up
    STEP_SITE $D62B
    STEP_SITE $D661                 ; right
    STEP_SITE $D675
    STEP_SITE $D698                 ; down
    STEP_SITE $D6AC
    STEP_SITE $D63D                 ; the step's far call, BRK at $D63B
.endif
    CLC
    RTS
step_yes:
    SEC
    RTS

; The people's lag when no step is under way (people_draw, in the NMI): 0, or 16 in the
; direction $0644 while the step's test runs. WV_LX set, A the value for WV_LY. Here S is the
; interrupted one less 12 (the NMI's 3 bytes, its 3 PHA, the JSR to wide_nmi, the one to
; wide_people, this one): $01FA is in use (the interrupted S at most $F9) when S is at most $ED.
people_pend:
    LDA      #$00
    STA      WV_LX
    LDA      STEP_LEFT
    BNE      @none
    TSX
    CPX      #$EE
    BCS      @none
    JSR      step_site
    BCC      @none
    LDA      FACING
    AND      #$03
    BEQ      @up
    CMP      #$02
    BEQ      @down
    BCC      @right
    LDA      #$F0                   ; left: - 16 across
    BNE      @across
@right:
    LDA      #$10
@across:
    STA      WV_LX
    BNE      @none
@up:
    LDA      #$F0
    RTS
@down:
    LDA      #$10
    RTS
@none:
    LDA      #$00
    RTS

; The smooth scrolling's lag (wide_smooth, in the main loop): A = $87 with Z set when 0 and C set
; when 16 or more, as LDA $87 / CMP #$10 give them; or, $87 being 0 while the step's test runs,
; A = 16 with Z and C clear. X is the game's, kept. Here S is the one at $C341 less 4: $01FA is
; in use (S at most $F9 at $C341) when S is at most $F5.
smooth_lag:
    LDA      STEP_LEFT
    BNE      @lag
    STX      WV_SAVEX
    TSX
    CPX      #$F6
    LDX      WV_SAVEX
    BCS      @zero
    JSR      step_site
    BCC      @zero
    LDA      #$10
    CLC
    RTS
@zero:
    LDA      #$00
    RTS
@lag:
    CMP      #$10
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Dragon Warrior III widescreen hack packs: the USA's and the two Japanese Dragon
Quest III's (the same map, people and field code, moved; a 256 KiB SNROM, bank 15 fixed).

Usage: python -I tools/build.py <the ROM> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (SUROM: 512 KiB of PRG in 32 banks
of 16 KiB, two halves of 256 KiB picked by CHR bank 0's bit 4; the last bank of the half in use
fixed at $C000: bank 15 or 31, the same bytes below $EC99). Each hook a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked by Zaxnes before it applies them, with checks
of the game's code the hack relies on; a hook of the fixed bank below $EC99 goes in both. src/wide.s
is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/dragonwarrior3.rs), from the game's map data.
"""

NAME = 'Dragon Warrior III (USA) widescreen'
NAME_JAPAN = 'Dragon Quest III (Japan) widescreen'
NAME_JAPAN_REV1 = 'Dragon Quest III (Japan) (Rev 1) widescreen'
SOURCE_CRC = 0xA86A5318         # Dragon Warrior III (USA), data without the header
JAPAN_CRC = 0xA49B48B8          # Dragon Quest III - Soshite Densetsu e... (Japan)
JAPAN_REV1_CRC = 0x869501CA     # the same, Rev 1
# The builds: (name, region, places moved from the USA's, wide.s defines, PRG banks, the fixed
# banks). The Japanese builds have their own hooks (japan_patches below): their NMI differs.
BUILDS = {
    SOURCE_CRC: (NAME, 'ntsc', {}, (), 32, (15, 31)),
    JAPAN_CRC: (NAME_JAPAN, 'ntsc', {}, ('JAPAN',), 16, (15,)),
    JAPAN_REV1_CRC: (NAME_JAPAN_REV1, 'ntsc', {}, ('JAPAN', 'REV1'), 16, (15,)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 32
FIXED = 15                      # the fixed bank of the first half (the maps' code)
FIXED_HIGH = 31                 # the fixed bank of the second half (None: none)
SHARED_END = 0xEC99             # the two fixed banks are the same bytes below this

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank (both when below $EC99), or (bank, address).
HOOKS = [
    # The NMI's second restore of the bank (LDA $06D5 / JSR $FF94, the same as the one before it
    # at $C993), every NMI after its PPU work and sprite DMA, then JMP $C99F to the frame counter:
    # the margin asked for, the people in the margins (margin_enemies, its bit read by the code)
    # on the second sprite page. With nothing to draw it takes the 120 cycles the game's took.
    (0xC999, 'ad d5 06 20 94 ff', lambda s: jsr(s['wide_nmi']) + jmp(0xC99F)),
    # The people awake in the margins (margin_freeze off; its bit and margin_enemies' read by
    # wide_nmi, WV_AWAKE): the people's steps (bank 13): the screen test of a step begun
    # (JSR $F7C2) and of each of its frames (JSR $F7C2), the test of the person's sprites
    # (AND #$3C / BEQ $9722 / TAY).
    ((13, 0x96F0), '20 c2 f7', lambda s: jsr(s['wide_walk_screen'])),
    ((13, 0x9B95), '20 c2 f7', lambda s: jsr(s['wide_walk_screen'])),
    ((13, 0x9736), '29 3c f0 e8 a8', lambda s: jsr(s['wide_walk_group'])),
]
# The game's code the hack relies on: (place, length): the NMI after the frame counter, the sound
# call after its bank switch, the wait for the next frame, the field loop around the level
# select's call, the routines the level select jumps into, the people's steps around their hooks.
CHECKS = [(0xC99F, 0x09), (0xC986, 0x13), (0xC344, 0x08), (0xCD80, 0x09),
          (0xD5AB, 0x08), (0xFF91, 0x47), ((6, 0xB561), 0x3C), ((6, 0xB59D), 0x6F),
          ((13, 0x96F3), 0x04), ((13, 0x973B), 0x08), ((13, 0x9722), 0x02), ((13, 0x9B98), 0x02)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible, bytes only: the party member's hit points less the damage (bank 0 $9302, the
    # one routine that takes hit points: the fights' blows and spells, the poison, the damage
    # floors) made to take nothing (SBC $CF / SBC $D0 made SBC #$00).
    ('invincible', 'Invincible (no hit points lost)', 'Invincible (aucun point de vie perdu)', [
        ((0, 0x930A), 'e5 cf', 'e9 00'),
        ((0, 0x9311), 'e5 d0', 'e9 00'),
    ]),
    # No slowdown: the NMI's sound bank switch (LDA #$1E / JSR $FF94): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC981, 'a9 1e 20 94 ff', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's wait for the next frame (LDA $06D2), the frame's work
    # done: the map pixel at the screen's top left, across and down.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC341, 'ad d2 06', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the field loop's call after its wait (JSR $D5AB): Select, the next of the
    # Return spell's places.
    ('level_select',
     'Level select (in the field, Select: the next town, Left + Select: the previous)',
     'Sélecteur de niveau (sur le terrain, Select : la ville suivante, Gauche + Select : la précédente)', [
         (0xCD7D, '20 ab d5', lambda s: jsr(s['wide_level'])),
     ]),
]



def japan_patches(rev1):
    """The Japanese builds' hooks, checks and aids, by role from the USA's (the same code moved;
    Rev 1's fixed bank moved again from $D000 up)."""
    on_screen = '20 18 ed' if rev1 else '20 09 ed'         # JSR $F7C2's place: $ED18 / $ED09
    field = 0xCD2D if rev1 else 0xCD26                       # the field loop's JSR $D5AB's
    field_call = '20 51 d5' if rev1 else '20 42 d5'
    tile = 0xD551 if rev1 else 0xD542
    hooks = [
        # The NMI's MMC1 reset and CHR and mirroring writes ($C9B6) and its sound bank switch
        # (LDA #$01 / JSR $FFC2): wide_pre makes the same writes without their calls, then
        # JMP $C96F to the sound call.
        (0xC967, '20 b6 c9 a9 01 20 c2 ff', lambda s: jsr(s['wide_pre']) + jmp(0xC96F)),
        # The NMI's bank restore (LDA $06D5 / JSR $FFC2), then JMP $C978 to the frame counter:
        # the margin, the people; with nothing to draw the two hooks take the game's 241 cycles.
        (0xC972, 'ad d5 06 20 c2 ff', lambda s: jsr(s['wide_nmi']) + jmp(0xC978)),
        ((13, 0x96EB), on_screen, lambda s: jsr(s['wide_walk_screen'])),
        ((13, 0x9BA1), on_screen, lambda s: jsr(s['wide_walk_screen'])),
        ((13, 0x9731), '29 3c f0 e8 a8', lambda s: jsr(s['wide_walk_group'])),
    ]
    checks = [(0xC955, 0x12), (0xC978, 0x0D), (0xC9B6, 0x14), (0xC637, 0x42),
              (0xFFBD, 0x1B), (0xC344, 0x08), (field + 3, 0x09), (tile, 0x08),
              ((6, 0xB56B), 0x3C), ((6, 0xB5A7), 0x6F), ((13, 0x96EE), 0x04), ((13, 0x9736), 0x08),
              ((13, 0x971D), 0x02), ((13, 0x9BA4), 0x02)]
    aids = [
        ('invincible', AIDS[0][1], AIDS[0][2], [
            ((0, 0x92EB), 'e5 cf', 'e9 00'),
            ((0, 0x92F2), 'e5 d0', 'e9 00'),
        ]),
        # No slowdown: the NMI's sound call (JSR $8000), the overclock first.
        ('no_slowdown', AIDS[1][1], AIDS[1][2], [
            (0xC96F, '20 00 80', lambda s: jsr(s['wide_clock'])),
        ]),
        ('smooth_scroll', AIDS[2][1], AIDS[2][2], [
            (0xC341, 'ad d2 06', lambda s: jsr(s['wide_smooth'])),
        ]),
        ('level_select', AIDS[3][1], AIDS[3][2], [
            (field, field_call, lambda s: jsr(s['wide_level'])),
        ]),
    ]
    return hooks, checks, aids

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, the last of each half fixed at $C000).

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


def pack_places(place):
    """A place's (bank, address) in the pack: a CPU address of the fixed bank (both fixed banks
    below $EC99, where their bytes are the same), or (bank, address) of a switchable one."""
    if isinstance(place, tuple):
        return [place]
    assert place >= 0xC000, hex(place)
    if place < SHARED_END and FIXED_HIGH is not None:
        return [(FIXED, place), (FIXED_HIGH, place)]
    return [(FIXED, place)]


def offset_of(bank, address):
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
    name, region, moved, defines, banks, fixed = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    assert used <= PACK_SIZE, hex(used)
    if 'JAPAN' in defines:
        hooks, checks, aids = japan_patches('REV1' in defines)
    else:
        hooks, checks, aids = HOOKS, CHECKS, AIDS
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        for bank, address in pack_places(place):
            at = offset_of(bank, address)
            assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
            group.hook(bank, address, original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in checks:
        for bank, address in pack_places(moved.get(place, place)):
            core.check(bank, address, length)
    for place, original, new in hooks:
        hook(core, place, original, new)
    for component, label, label_fr, places in aids:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, banks * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global BUILD, PRG_BANKS, FIXED_HIGH
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    PRG_BANKS = BUILD[4]
    FIXED_HIGH = BUILD[5][1] if len(BUILD[5]) > 1 else None
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
