# Bionic Commando (USA): the widescreen hack

This document describes completely the modification of *Bionic Commando (USA)* that Zaxnes
ships as a built-in hack pack, of its European build, and of its Japanese original (*Hitler no
Fukkatsu: Top Secret*, section 6). The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `bioniccommandowide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte). Its `HANDOFF.md` and `ram.inc` are static notes and were found wrong in
several places (section 2 gives the facts as checked at run time); the code the disassembly
leaves as data (the jump tables after `JSR $D6A0`, bank 14's handlers) was read from the ROM's
bytes with a 6502 disassembler, at the addresses this document gives.

Every option of the list is here for the USA, European and Japanese builds but one, waived for
this game (section 3, "Not here").

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Bionic Commando (USA)*, MMC1, 256 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `D2574720` |
| Pack | `bc-widescreen.zxpk` (format 2, NTSC, MMC1); `bc-europe-widescreen.zxpk` (PAL, data CRC `FA7EE642`); `bc-japan-widescreen.zxpk` (NTSC, *Hitler no Fukkatsu - Top Secret (Japan)*, data CRC `16A0A3A3`, section 6) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`) and in banks 3, 10, 13 and 14; nothing in the game's free space |

## 2. The game

- MMC1: 16 banks of 16 KiB, the last fixed at `$C000`. Most of the fixed bank's routines are
  reached through a table of `JMP`s at `$D6A0`-`$D7DE`; `JSR $D6A0` with A dispatches through the
  word table that follows the call.
- The main loop waits for the NMI at `$C123` (`$39` against `$38`), reads the pad, runs the mode
  and calls bank 12's sound driver (`$8000`; not the objects, as `HANDOFF.md` says), then
  `JMP $C123` (`$C145`). The NMI (`$C058`) copies the sprites, sends the PPU buffers, scrolls from
  `$B7` and `$BA` (`$B6` bit 0 the nametable) and ends with `JSR $D6AF` (`$C0AA`).
- The pad: newly pressed `$F8`, held `$FA` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up 8,
  Down 4, Left 2, Right 1). The mode `$CC` (1 the map, 2 the equipment, 3 an area), in an area
  `$CD` (2 playing, 3 the Select menu, 4 the A+B+Start end); `$34` not 0 in the top-down fights
  of the map's trucks; `$6C` not 0 in the title's demonstration (its pad from a script).
- An area is a grid of screens `$45` wide; the camera is `$B6:$B7` across, `$B9:$BA` down (a
  screen 240 lines). The row and column drawers (`$CF63`, `$CFB8`) read: the screen at grid
  index `s` from `($F0)` in bank 2; its 64-byte layout from the word at `($F2)` + 2 x screen in
  bank 0 (bit 14 its bank, 0 or 1); a 32x32 block's 7 bytes at `($F4)` + 7 x block in bank `$F6`:
  the first tile of its four 16x16 quarters, column by column, then its attribute bits.
- **The objects.** 19 slots: 0 the player, 1-4 his shots (bank 13 `$BD33`), 5 his arm (bank 14
  `$9103`), 6-18 the rest (bank 14 `$8000`: the enemies, their shots, the items, run by type
  from the table at `$803A`, types from `$7F` at `$813E`). An object keeps a 16-bit x relative
  to the screen (`$055C` high, `$056F` low, `$0583` the fraction) and a y the same way (`$0596`,
  `$05A9`, `$05BD`; the low byte wraps at 240), the camera's motion taken off each frame
  (`$DC90`). Its state `$0647`/`$065A`/`$066D`, its flags `$06A6` (bit 1 "on the screen", bit 3 it
  has a picture), its life `$0779`.
- **Every object of an area is made when the area is loaded** (bank 3 `$AC10`, the list at
  `$AD6B` per area `$4C`: type, x, x's screen, y, y's screen, 5 bytes; slots 11-18 then 8-10).
  Nothing is made ahead of the camera from the list. Besides the list:
  - the area generators (bank 3 `$ACBE`, two per area, the list at `$B6D0`): while the camera's
    screens are within a range, every `$07D9` frames, a type `$07DD` into a free slot of 10 down
    (`$07DB` + 1 of them), at a place of the kind's table at `$B8A3`: kinds 1, 2, 3 and 5 at the
    screen's edges (x 16, 24, 232, 240), kinds 0, 4 and 6 from the top. A spawn finding no slot
    is lost;
  - the spawners of the list (type `$29`, bank 14 `$A70B`): a soldier when the player is near,
    in a free slot of 8-10 (`$DDFE`), tried again each frame while none is free;
  - the shots, in a pool's free slot (`$DE08`: 6-7, 8-10 or 11-18);
  - the flyer of type `$89` (bank 10 `$BF36`) puts itself at the screen's right edge (x 248)
    when the player comes near; no list nor generator of the USA build makes that type (searched).
- **The screen.** `$DF87` (each frame, before the handler) sets `$06A6` bit 1 when x is in
  [8, 248) and both high bytes are 0. Most handlers run only then (soldier `$99CF`, spawner
  `$A792`); two test the high bytes themselves (bank 14 `$82F9`, `$874B`: run while both are 0),
  one removes its object right of the screen (`$AFAC`), one runs only left of its right edge
  (`$B292`). Off the screen an object is thus frozen where it is, as asleep: the game's own sleep
  (D27). `$DC80` removes an object whose x or y high byte is not 0 (called by the shots and,
  through `$DC8B`, for the slots below 11 by the soldiers' handlers); bank 13's `$847F` (x below
  10 or from 248) is the shots' removal of the trucks' fights only.
- **Drawing.** The objects are drawn after the logic (`$CBEF`, forward and backward on alternate
  frames, the OAM index `$3A` stepping by `$3B` = +4 or -4 from 0): `$D978` draws one only when
  its bit 1 is set, at an 8-bit screen x (`$D9E2`, `$DA03`: the sprite's offset, negated by the
  facing, plus x and the facing's offset). Bank 14's few objects drawn by `$E9F5` are drawn
  whatever their flags, at x 0 when off the screen. The sprite build starts at `$CC35` (`$3A`
  = 0).
- **Collisions** take objects on the screen (bit 1) and compare 8-bit x's: enemy and player
  (`$F04A`, x at `$F0A6`), enemy and arm (`$F2E3`, `$F325`), enemy and the player's shots
  (`$ECB3`, `$ECFB`). The aim of a shot at the player (`$E030`, `$D72D`) takes the 8-bit
  difference of the x's (`$E044`). The terrain is read in world coordinates (`$DB4C`: x plus the
  camera, the area's screens in ROM): an object stands and walks anywhere in its area.
- **The player's damage.** Every hit goes through `$E7C5` (`$D796`): the hurt state `$0A`, the
  life `$0779` decreased (`$E7D7`), negative is death; the touch of an enemy or its shot reaches
  it at `$EF54`; bank 13 `$AE67` (a hurt costing two more) and the trucks' fights (bank 13
  `$9138`) decrease it too; a touch that kills at once sets it to `$FF` (`$F03C`). The fall off the
  area's bottom (bank 13 `$AD57`, y from 224) is a death of its own. The game has no
  invincibility flag of its own besides the blinking after a hit (`$0536` bit 7, `$07E0`), and no
  debug stage menu was found.
- **The map.** The helicopter (bank 13 `$A493`, its state `$0491`) is at a node `$04B5`/`$4D`
  (0 to 19), its place `$0452`/`$0464` from the node table at `$A814`; an arrival (`$A718`,
  `$A653`) sets the node and the state 0, which shows the node's message and goes on to the
  descent (`$A4DC`: the area `$4C` = node less 1, area 12 by its items). The game uses no Select
  there.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/bioniccommando.rs`): each margin tile is read from the
  area's screens, layouts and blocks as the drawers read them. A row is decoded only when 26 of
  its 32 visible tiles are the area's: the briefings, the map and the menus keep empty margins.
  While the area scrolls down or up two rows were empty in the margins: the nametable row the
  camera's line is in shows at the bottom of the picture (the screen's last partial row) but
  holds the screen the game drew last there, the one below after a scroll down, so its check
  against the screen the decoder took failed; and the screen's first row, when the fine Y scroll
  is past 1, is not kept by the PPU at all (Zaxnes captures a row at its line with fine Y 1,
  above the screen). The decoder now tries the neighbouring screens for a row (the first whose
  26 tiles match), and decodes that first row from the camera alone (`decode_extra_row`, in an
  area's play, `$CC` 3).
- **The frame's settings** (`wide_nmi`, `$C0AA` in place of `JSR $D6AF`): the margin asked for
  (the host's, whole tiles, up to 248), the objects' margin OM of the next frame (the margin
  with `margin_enemies`, else 0), the sprites' high bytes kept per sprite page (`$5007` bit 5;
  the page `$02` declared at `$500C` at each sprite build's start, `$CC4C`), and without
  `no_slowdown` the CPU time (below).
- **Enemies in the margins** (`margin_enemies`). The objects already exist in the whole area;
  the hack widens what the game calls the screen:
  - `$DF87`'s band becomes [8 - OM, 248 + OM) (`wide_vis` at `$DF8F`): the objects act there, and
    collide; the two handlers with their own test (`$82FC`, `$874E`, `wide_onscr`) run where
    `$DF87` says; `$AFAC` removes past 256 + OM (`wide_xr`); `$B292` runs in the right margin
    too (`wide_rgate`);
  - `$DC80` removes past [-OM, 256 + OM) (`wide_out`);
  - the draw takes the margins' objects (`$D978`, `wide_drawn`) and places each sprite on 16
    bits (`wide_base` at `$D9E2` keeps the base's high byte, `wide_sx` at `$DA0B`; bank 14's
    other draw at `$EA33`, `wide_sx2`): in a margin of OM drawn there, its high byte in
    `WIDE_SPRHI`; past it dropped;
  - the collisions' x distances become 16-bit (`$F0A6`, `$F325`, `$ECFB`: `wide_hit0`,
    `wide_hit5`, `wide_hity`): two objects 256 pixels apart no longer look alike, and the aim at
    the player (`$E044`, `wide_aim`) points the right way from a margin.
  The hooks `$82FC` and `$874E` replace the `ORA` only: the game reads the `LDA` before them as
  the last byte of a motion table (`$82F5`, read by `$DE97`); patched, the soldiers moved
  otherwise (found by the parity run of section 5). Without an objects' margin every hooked test
  is the game's.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An object of the area's list
  (only those: the generators', the spawners' and the shots are never asleep) in a margin stays
  as the game keeps one off the screen: bit 1 clear (its handler not run, out of the collisions),
  drawn in its place, greyed with the tint (`$5101 + 4n` bit 0). It wakes where the game wakes
  it: at the band [8, 248), or by its handler's own test. The game gives an object its first
  picture only when it first acts, so one that has none yet is let act in the margin for up to 8
  frames, until it has one, and kept as it was: its fields (all but its place and type) saved
  before (`snap_save`), its place and the game's random numbers (`$67`, `$68`) given back after
  each of those frames' handler (`wide_after`, `$E80E` in place of `LDA $078C,X`), its fields
  given back when it wakes (`snap_restore`), so that it starts from where the original starts it.
  Which slots the list made is known at its load (bank 3 `$AC10`, `$AC4A`, `wide_list_start`,
  `wide_listed`: the type kept), and forgotten at the game's removal (`$DAD7`, `wide_kill`).
- **The reserve** (`margin_reserve`). The game's searches of a free slot (`$DE08`, `wide_slot`,
  and the generators' bank 3 `$AD2C`, `wide_gen_slot`): an asker in a margin (its x's or y's high
  byte not 0) takes a slot only while two of its pool are free, so that the screen's own find
  one; an asker on the screen, or a generator, finding none is given a slot whose object the
  margins kept past the game's removal (`$DC80` marks them, `WV_KEPT`), removed the game's way
  (`$DAD7`): the original had removed it already. Only an object that has been inside [0, 256)
  since it was made is marked (`WV_SEEN`, set by `wide_vis` and `wide_out`, cleared when a slot
  is found, at the list's load and at the removal): an edge spawn pushed out to 240 + OM, or a
  list object never on the screen, is not one the original removed, and is never recycled (an
  earlier build marked them on their first frame and gave their slot away before they came in).
- **Edge spawns** (`margin_edge_spawns`). The area generators' spawns at the screen's edge (x
  below 32 or from 224) are made OM pixels farther out (bank 3 `$AD60`, `wide_gen_hi`): at the
  wide view's edge, with the pixels the game leaves them before the removal (16 or 24). The flyer
  of type `$89` (bank 10 `$BF4F`, `wide_flyer`) starts at 248 + OM.
- **The player's attacks** (`rad_attacks_4_3`, off by default). On: his shots and his arm (slots 1-5) keep
  the game's band and removal: unseen past the screen's edge and removed there, as the original's.
  Off: they fly into the margins, drawn there, removed at the wide band, and hit the enemies there
  with the 16-bit distances.
- **CPU time.** With `no_slowdown` off, in an area's play only (`$CC` 3, `$CD` 2), no extra line
  without an objects' margin and 16 with one (Zaxnes ends them at the main loop's wait,
  `$C123`-`$C128`); none on the title, the map, the briefings and the loads, which the hack does
  not slow (an extra line there shortens the original's loads, which run with the NMI off). A
  reload after a death in a truck fight once measured 18 frames against the original's 9: from a
  state saved with the pack, whose overclock the run without it kept (the test, not the hack);
  from power-on both take the same frames.
  Measured over the route of section 5 (5800 frames from power-on, 1714 game frames counted by
  `$35:$36`): the counter is the original's with 0 lines at margin 0, 128 and 248; 16 lines kept
  for the margins' objects acting with `margin_freeze` off; at margin 128 with every option on but
  `no_slowdown` the counter is the original's at 4400, 5800 and 6200.
- **No slowdown** (component `no_slowdown`, on): the main loop's frame start (`$C129`, in place of
  `STA $38` / `LDX $57`) asks for overclock 255.
- **Smooth scrolling** (component `smooth_scroll`): at the main loop's end (`$C145`, in place of
  `JMP $C123`) the camera is reported, across and down (y = screen x 240 + line), in an area's play
  only (`$CC` 3, `$CD` 2, not the trucks' fights nor the title's demonstration): the title, the
  briefings, the map and the menus report nothing (status 0).
- **Invincible** (component `invincible`), bytes only: each decrease of the life made a read of it
  (`DEC $0779` made `LDA $0779`: the same flags while the life is kept), at `$E7D7` (every hit),
  bank 13 `$AE72`-`$AE77` and `$9138`; the touch that kills at once keeps the life (`$F03C`: its
  store made `NOP`s), and so does the countdown's time-out (type `$6F`, bank 14 `$BEFA`, its state
  4 once the count reaches 0: `LDA #$FF` / `STA $0779` / `JSR $EF54`, the store at `$BF02` made
  `NOP`s). The player is still knocked back. The fall off the area's bottom still
  kills (the label says so). The game's own blinking was not used: it also keeps the player from
  the arm's and the items' handling.
- **Level select** (component `level_select`): on the map, the helicopter at a node (state 1 or
  3), Select takes it to the next node (1 to 19; Left held: the previous one), set where the game
  sets an arrival (`wide_map`, bank 13 `$A493` in place of `LDA $0491`): the node, its place, the
  state 0, from which the game shows the node's message and descends into the area as after a
  flight. The story's flags are not changed: an area reached early is as flown to (area 12's own
  item test stays the game's).

Not here, for this game:
- `margin_freeze_slotless`: every object of an area has its own slot from the area's load (bank
  3 `$AC10`); an asleep enemy keeps it, as in the original, and the objects made later
  (generators, spawners, shots) are never asleep. There is no slot a picture could give back.
  The same holds for the Japanese original (bank 11 `$A023`).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the area's objects act, collide and are drawn in the margins |
| `invincible` | 1 | off | no life lost to enemies, shots and touches; falls still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes, in play |
| `level_select` | 4 | off | on the map, Select: the next area, Left + Select: the previous one |
| `margin_freeze` | 5 | off | the area's enemies asleep in the margins until the game's own band |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `rad_attacks_4_3` | 7 | off | the shots and the arm unseen and removed past the screen's edge |
| `margin_edge_spawns` | 8 | on | the area generators' edge spawns made at the wide view's edge |
| `margin_reserve` | 9 | on | margin enemies leave a slot free; the screen's own take one the margins kept |

With the widescreen off, or at margin 0, or with every option off, the game is the original's
(RAM the same, section 5).

## 5. Checks

The runs start from power-on, real play (`$6C` 0, not the demonstration): Start through the title
and the briefing, Up and A on the map to area 1, then the title's demonstration's own pad
replayed from the frame the player lands (it takes him across area 1 and up to camera `$04ED`).

- The margins: area 1 at its start and walked right: the rocks, the towers and the building as
  the game draws them; the briefing and the map have empty margins.
- Enemies in the margins (M = 128): the soldier of slot 12 at x 352 on the top floor drawn asleep
  and grey in the right margin from the area's start (its picture after one frame awake),
  woken by its handler's own test as the original (x's high byte 0, x 255); with
  `margin_freeze` off it acts there (x 349 and walking at frame 4300).
- Parity of the asleep: with every option at its default but `no_slowdown`'s overclock the same
  (`no_slowdown` on in both), the RAM (but the sprite page and the stack) equal to the pack with `margin_enemies` off
  every 100 frames from 4400 to 5800, but at 5100 and 5600, where an enemy's fields differ during its
  frames awake for its picture (given back after). From 5850 the enemies' shots, which now fly
  into the margins and keep their slots longer, change a soldier's next shot.
- Parity at margin 0 (every option on but `no_slowdown`) and at margin 128 with every option off,
  against the ROM without the pack, 6400 frames: the RAM the same at 2000, 4000, 4500, 5000, 5500,
  6000 and 6400 but the stack (`$01E8`-`$01F8`, the hooks' return addresses). An earlier build
  that patched `$82F9` whole differed at `$074B`: the motion table read through it.
- Attacks: with `rad_attacks_4_3` off a shot fired at x 163 is drawn in the right margin (x 293 at
  frame 50) and removed at x 385; on, at 256. A soldier put at x 292 in the right margin, awake,
  is hit there (its life `$0785` to `$FF` at frame 48).
- Edge spawns: area 3's generator (kind 1, its screen range opened by a poke of `$07C9`/`$07CF`
  for the test) made its flyer at x 368 instead of 240 (M = 128), which flew in from the margin;
  the one of x 64 unchanged.
- Invincible: on the route the player is hit at frame 6109 (life `$FF`, death); with the option
  no write to the life over 7000 frames.
- Level select: Select, Select, Left + Select, Select at the node 1 gave the nodes 2, 3, 2, 3;
  the descent then went into area 3 (`$4C` = 2, play at frame 4800).
- Smooth scrolling (`SMOOTHLOG`, the route, M = 128): 622 moving frames, the reported camera the
  PPU's playfield scroll on all (offset 0); 4080 frames without a report (the title, the
  briefing, the map, the equipment).
- The European build (data CRC `FA7EE642`, PAL): the USA's code but for its fixed bank's
  `$E1E3`-`$E9DF`, moved `$30` bytes down: two of the places moved (`$E80E` to `$E7DE`, `$E7D7` to
  `$E7A7`), every other at the USA's (all 37 found, `PACKDBG`). Played into area 1 at M = 128:
  the margins drawn, the soldier asleep in the right margin.
- The reserve, in play (area 2, reached by the level select, M = 128, every option at its
  default and `invincible`, Right held): the soldier of type 0 the area's generator had made in
  slot 10, its pool's only slot, walked out to x 258 and was kept past the game's removal
  (`WV_KEPT`). At frame 1163 the generator (type `$0D`) found its pool full: the reserve removed
  that soldier the game's way (`$DAD7`) and the generator's spawn was made in slot 10 at x 128,
  y 16. With `margin_reserve` off the soldier stays and the spawn is lost (the original has no
  such soldier, removed at 256). The slot's bytes at the hand-over (frame 1163) against a fresh
  spawn of the same generator in the same slot (frame 317): every field the spawn writes (`$0536`,
  `$0549`, `$055C`, `$056F`, `$0596`, `$05A9`) and every field `$DAD7` clears (`$0647`, `$065A`,
  `$066D`, `$0779`, `$06A6`, `$078C`, `$079F`) the same; the others (`$05BD`, `$0680`, `$06F3`,
  `$073F`, `$0753`, the sprite pointer) hold the soldier's last values, as a slot the game frees
  holds its last object's, and the next frame the handler set the sprite pointer and `$060C` to
  the fresh spawn's (`$57`/`$92`, 4).
- The reserve and edge spawns together (the judge's case: area 1 from the state above, a kind 1
  generator poked in, `$07C7` 1, `$07D7` 0, `$07DB` 2): the spawn of slot 9 pushed to x 368 is
  no longer marked kept (`WV_KEPT` 0 throughout) and no reserve takes it; at frame 627 it falls
  off the area's bottom there (its y's high byte 1, the game's removal: no floor under x 368 in
  that area, at 240 it lands), the same with `margin_reserve` off. Areas `$4C` 2 and 5 (level
  select, Right held, 1500 frames) and the Japanese area 0: every slot's creation and removal the
  same with `margin_reserve` on and off. Area 6's generator (camera screens from 3) was not
  reached; areas `$16` and `$17` have no node on the map (no level select reaches them).
- Invincible, the countdown: a type `$6F` object poked in at state 3 with a count of 1 (area 3):
  at its time-out the life went to `$FF` then `$FE` without the option, untouched with it; the
  same in the Japanese build (type `$8A`, bank 14 `$BF92`).
- The margins while the area scrolls down and up (area 1's climb, frames 4900 and 5300 of the
  route): the top and bottom rows of both margins drawn, the rows the camera's line cuts
  continuous with the centre.
- The trucks' top-down fights (`$34` set at `$CAE8` for the areas `$13`-`$15`, whose lists are
  empty; entered from the route's map by setting the node to 20 when the helicopter reaches area
  1): the arena is one screen wide between its walls and the margins show the backdrop (the game
  has nothing there). From power-on with the original, with the pack at margin 0 (every option on
  but `no_slowdown`), at margin 128 with every option at its default, with `margin_enemies` off,
  and with `invincible`: the player shot through the fight, died at frame 4500 and was sent back
  to the map at 5100 in all but the last, where he played on to 5300 untouched. The original and
  the pack at margin 0 the same at every peek (the random numbers, the player, the counter); with
  `no_slowdown` on the counter ran 10 frames ahead (no lag frames) and the fight went the same
  way; `margin_enemies` on or off the same (the fight's objects never leave the screen). With
  `no_slowdown` off at margin 128 the counter is one frame ahead of the original's at 4400.
- Areas past 3, by the level select (every option at its default, `invincible`): areas 5, 7, 9 and
  11 played (Right held, frames 4800 to 5600), the margins drawn, nothing broken; areas 13 and
  17 are the neutral zones (`$CC` 4): their dialogue blanks whole rows, the margins with them.
- Not checked in play: the flyer of type `$89` (not met; no list nor generator of the game makes
  it).

## 6. The Japanese original

*Hitler no Fukkatsu: Top Secret* (data CRC `16A0A3A3`, MMC1 with 8 KiB of PRG-RAM) is the same
game but another program: banks 11 to 15 are rewritten, its objects are 38 slots kept in PRG-RAM,
much of its zero page moved by one, and all of the pack's places differ (32 of 37 found nowhere
in it). Its places were found by their role: each of the USA's routines the hack uses was put
side by side with the Japanese program's (both disassembled, aligned by their instructions, then
each pair read), and its RAM taken from them:

| Role | USA | Japan |
|---|---|---|
| object fields (active, type, x high/low/fraction, y high/low/fraction) | `$0536`, `$0549`, `$055C`, `$056F`, `$0583`, `$0596`, `$05A9`, `$05BD` (19 slots) | `$7700`, `$7726`, `$774C`, `$7772`, `$7799`, `$77BF`, `$77E5`, `$780C` (38 slots) |
| flags, life, the after-handler timer | `$06A6`, `$0779`, `$078C` | `$79B2`, `$7C86`, `$7CD2` |
| player's shots, arm | slots 1-4, 5 | slots 1-6 (six of them, `$EC5F`), 7 (`$F29F`) |
| NMI's last call, main loop's wait, frame start, end | `$C0AA` (`$D6AF`), `$C123`, `$C129` (`$38`, `$57`), `$C145` | `$C08D` (`$D65F`), `$C106`, `$C10C` (`$39`, `$5B`), `$C128` |
| sprite build start, the object being drawn | `$CC4C` (`$3A`), `$3D` | `$CC3E` (`$3B`), `$3E` |
| "on the screen" test, its end, the draw test, base x, sprite x, other draw | `$DF8F`, `$DFA8`, `$D978`, `$D9E2`, `$DA0B`, `$EA33` | `$DED7`, `$DEF0`, `$D91D`, `$D987`, `$D9B0`, `$E9AC` |
| removal off the screen, the game's removal | `$DC80`, `$DAD7` | `$DBE7`, `$DA79` |
| collisions (player, arm, shots), aim | `$F0A6`, `$F325`, `$ECFB`, `$E044` | `$F01C`, `$F29B`, `$EC6C`, `$DF8C` |
| after each handler | `$E80E` | `$E7B1` |
| bank 14's own tests | `$82FC`, `$874E`, `$AFAC`, `$B292` | `$8314`, `$8777`, `$B03A`, `$B355` |
| the area's list: load, each object | bank 3 `$AC10`, `$AC4A` (slots 11-18, 8-10) | bank 11 `$A023`, `$A05D` (slots 15 up) |
| pools' search | `$DE08` (6-7, 8-10, 11-18) | `$DD41` (8-11, 12-14, 15-37) |
| generators: search, spawn's x | bank 3 `$AD2C` (own search), `$AD60` (2 per area) | bank 11 `$A138` (through `$DD41`), `$A163` (5 per area, `$7CF8` up) |
| flyer of type `$89` | bank 10 `$BF4F` | bank 10 `$BEED` |
| life decreases, the touch that kills, the countdown's time-out | `$E7D7`, bank 13 `$AE72`, `$9138`, `$F03C`, bank 14 `$BF02` (type `$6F`) | `$E77A`, bank 13 `$AE70`, `$925A`, `$EFB2`, bank 14 `$BF92` (type `$8A`) |
| map: helicopter, its state, node, place, node table | bank 13 `$A493`, `$0491`, `$04B5`/`$4D`, `$0452`/`$0464`, `$A814` | bank 13 `$A46F`, `$7E63`, `$7E90`/`$51`, `$7E12`/`$7E24`, `$A7EE` |
| area | `$4C` | `$50` |

The camera (`$B6`-`$BA`), the pad (`$F8`, `$FA`), the modes (`$CC`, `$CD`, `$34`, `$6C`) and the
random numbers (`$67`, `$68`) are at the same places. `src/wide.s` is the same code, assembled
with `-D JAPAN` for those addresses (the hack's per-slot records 40 apart, the asleep enemy's 32
fields saved at `$3800` up); `tools/build.py` holds the Japanese places (`JAPAN_HOOKS`,
`JAPAN_CHECKS`, `JAPAN_AIDS`, 29 parts checked).

What differs from the USA's hack:
- The generators find their slot through the pools' search (`$DD41`): the reserve's hook there
  serves them (a generator's X is its index, below 8: an asker on the screen), and there is no
  search of their own to hook.
- The handler of type `$3D` (bank 14 `$AFD1`) removes its object from x 320, 64 past the screen's
  right edge, not at it (`$B03A`): `wide_xr_jp` keeps the game's 320, or 256 + OM when the
  objects' margin is wider than 64.
- The margins: its area's set-up (`$D2D9`) copies the screens to `$7600`, the layouts to `$6100`
  up and the blocks to `$7200` up, with tables of pointers at `$6000` and `$7100`; the drawers
  (`$CDAD`, `$CDD6`) read them there and the decoder does the same (the grid `$46` wide).
- CPU time: 24 lines without an objects' margin and 96 with one (its 38 slots cost the hooks more);
  measured as the USA's (below).

Checks (from power-on, real play: Start through the title, A through the briefing and the map
to area 1, then the Japanese title's demonstration's pad replayed from the frame the player
lands; the demonstration's pad is the value its script stores at `$C156`, the real pad read at
`$C1BD` before it):
- The margins: area 1 at its start and across, area 4 (by the level select): drawn as the
  game draws them; the left of an area's start is backdrop.
- Parity at margin 0 (every option on but `no_slowdown`) against the ROM without the pack: the
  random numbers, the player, the camera and the counter `$36:$37` the same every 100 frames to
  4300 (the route above) and to 6500 (a route walking area 1 with shots). With 0 lines the hack
  lost a frame at 2797, with 16 at 4300, with 32 it gained one at 3700: 24 kept.
- The objects' margin's lines (margin 128, every option on but `no_slowdown`): with 48 lines the
  counter lost 2 frames by 2800 and 71 by 4000; with 80, 5 by 4000; with 96 it is the original's
  to 3700 and one frame ahead at 4000: 96 kept.
- Enemies in the margins: the area's list recorded (its types + 1 in slots 15-31), the soldiers
  of slots 18 and 23 asleep in the left margin at frame 4400, drawn grey.
- Attacks: a shot fired at frame 14 is removed at the screen's edge with `rad_attacks_4_3` (frame
  45, x's high byte 1), kept flying into the margin without it.
- Invincible: the player's hit at frame 4243 (`$E77A`) is gone with the option.
- Level select: four Selects at node 0 gave nodes 1 to 4, the descent into area 3 (`$50`), played.
- Smooth scrolling: the camera reported in play (`SMOOTHLOG`).
- Not checked in play: the reserve's hand-over and the edge spawns (the route's areas 0 and 3
  have no generator; the code is the USA's, checked there, at the Japanese places), the flyer of
  type `$89`, the trucks' fights.

### A. `src/wide.s`

```asm
; Bionic Commando (USA, Europe) widescreen hack, and its Japanese original's (Hitler no Fukkatsu,
; assembled with -D JAPAN for its RAM): the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/bioniccommando.rs): every
; area read from the game's own screen layouts.
;
; The game's objects (19 slots: 0 the player, 1-4 his shots, 5 his arm, 6-18 the enemies, their
; shots and the items) keep a 16-bit x relative to the screen ($055C high, $056F low) and a
; 16-bit y ($0596, $05A9); every object of an area is made when the area is loaded (bank 3
; $AC10, into slots 8-18), the camera's motion is taken off every x each frame ($DC90). $DF87
; flags an object "on the screen" ($06A6 bit 1) when its x is in [8, 248) and both high bytes are
; 0; its handler runs only then, it collides only then ($ECB3, $F04A, $F2E3) and it is drawn
; only then ($D978). $DC80 removes an object whose x or y high byte is not 0. Terrain is read in
; world coordinates ($DB4C): an object can stand anywhere in its area.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes and flags cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; margin_enemies (bit 0)
OPT_NO_SLOWDOWN = $04           ; no_slowdown (bit 2)
OPT_FREEZE      = $20           ; margin_freeze (bit 5)
OPT_TINT        = $40           ; margin_freeze_tint (bit 6)
OPT_ATTACKS     = $80           ; rad_attacks_4_3 (bit 7)
OPT_EDGE        = $01           ; margin_edge_spawns (bit 8, in WIDE_OPTIONS_HI)
OPT_RESERVE     = $02           ; margin_reserve (bit 9, in WIDE_OPTIONS_HI)

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES_0
.ifdef JAPAN
HACK_LINES_0    = 24            ; without no_slowdown: the hack's CPU time, no objects' margin
.else
HACK_LINES_0    = 0             ; (measured, the hack doc's section 5)
.endif
.endif
.ifndef HACK_LINES
.ifdef JAPAN
HACK_LINES      = 96            ; and with one, its 38 slots (measured, the hack doc's section 5)
.else
HACK_LINES      = 16            ; and with one (measured, the hack doc's section 5)
.endif
.endif
INIT_FRAMES     = 8             ; an asleep enemy's frames awake to get its first picture

; The game's objects: the USA's 19 slots (0 the player, 1-4 his shots, 5 his arm, 6-18 the rest)
; or the Japanese original's 38 (Hitler no Fukkatsu, -D JAPAN: 0 the player, 1-6 his shots, 7 his
; arm, 8-37 the rest), every field an array of them.
.ifdef JAPAN
SLOTS           = 38
OWN_SLOTS       = 8             ; the player and his own: slots below this one
ARM_SLOT        = 7
SLOT_STRIDE     = $28           ; the hack's per-slot records, 40 apart
.else
SLOTS           = 19
OWN_SLOTS       = 6
ARM_SLOT        = 5
SLOT_STRIDE     = $20
.endif

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin asked for this frame
WV_OM           = EXT + $201    ; the objects' margin (0: margin_enemies off or no margin)
WV_BHI          = EXT + $202    ; the sprite build's object x plus its offset, high byte
WV_LO           = EXT + $203    ; scratch
WV_HI           = EXT + $204
WV_S            = EXT + $205
WV_T            = EXT + $206
WV_TINT         = EXT + $207
WV_X            = EXT + $208
WV_FREE         = EXT + $209
WV_FIRST        = EXT + $20A
WV_CNT          = EXT + $20B
WV_RNG          = EXT + $20C    ; the game's random numbers ($67, $68) before an asleep
WV_RNGP         = EXT + $20E    ; enemy's frame awake for its picture; 1: to give back
WV_PSLOT        = EXT + $20F    ; that enemy's slot
WV_POS          = EXT + $210    ; and its place then (x, its fraction, y, its fraction)
WV_LIST         = EXT + $220    ; per slot: the area list's type + 1 (0: not made by the list)
WV_ASLEEP       = WV_LIST + SLOT_STRIDE     ; per slot: asleep in a margin this frame
WV_INIT         = WV_ASLEEP + SLOT_STRIDE   ; per slot: frames given awake in a margin for a picture
WV_KEPT         = WV_INIT + SLOT_STRIDE     ; per slot: kept in a margin past the game's removal
WV_SEEN         = WV_KEPT + SLOT_STRIDE     ; per slot: inside [0, 256) since it was made (only
                                            ; such an object the original would have removed)
.ifdef JAPAN
WV_SNAP         = EXT + $800    ; per field (40 apart) and slot: an asleep enemy's fields
.else
WV_SNAP         = EXT + $300    ; per field (32 apart) and slot: an asleep enemy's fields
.endif

; The game. The camera, the pad, the modes and the random numbers are at the same places in both
; programs; the Japanese one keeps its objects in PRG-RAM ($7700 up) and moves much of zero page.
CAMERA_X_HIGH   = $B6           ; the camera: across (screens, pixels), down (screens, lines)
CAMERA_X        = $B7
CAMERA_Y_HIGH   = $B9
CAMERA_Y        = $BA
PAD_PRESSED     = $F8           ; P1 newly pressed (A $80, B $40, Select $20, Start $10, U D L R)
PAD_HELD        = $FA
MODE            = $CC           ; the game's mode: 1 the map, 2 the equipment, 3 an area
SUBMODE         = $CD           ; in an area: 2 playing (3 the Select menu, 4 the A+B+Start end)
TOPDOWN         = $34           ; not 0: the top-down fights of the map's trucks
DEMO            = $6C           ; not 0: the title's demonstration (its pad from a script)
RNG             = $67           ; the random numbers, two bytes
OAM_X           = $0203
.ifdef JAPAN
NMI_END         = $D65F         ; the NMI's last call
MAIN_LOOP       = $C106         ; the main loop's wait for the NMI
FRAME_DONE      = $39           ; the main loop's frame start: STA FRAME_DONE / LDX FRAME_TASK
FRAME_TASK      = $5B
SPR_COUNT       = $3B           ; the sprite build's first free sprite
SLOT            = $3E           ; the object being run or drawn
AREA            = $50           ; the area played
NODE            = $51           ; the map's node the helicopter is at (1-19)
HELI_STATE      = $7E63         ; the map's helicopter: 1 at a node, 3 choosing a road
HELI_NODE       = $7E90
HELI_X          = $7E12         ; the helicopter's place, and its fractions
HELI_Y          = $7E24
HELI_XF         = $7E1B
HELI_YF         = $7E2D
NODE_TABLE      = $A7EE         ; bank 13: each node's place
OBJ_ACTIVE      = $7700
OBJ_TYPE        = $7726
OBJ_XHI         = $774C
OBJ_X           = $7772
OBJ_XF          = $7799
OBJ_YHI         = $77BF
OBJ_Y           = $77E5
OBJ_YF          = $780C
OBJ_FLAGS       = $79B2         ; bit 1 on the screen, bit 3 has a picture
OBJ_TIMER       = $7CD2         ; the timer the loop counts down after each handler
DESPAWN         = $DA79         ; the game's removal of object X
VIS_DONE        = $DEF0         ; the "on the screen" test's end: Y put in the flags
.else
NMI_END         = $D6AF
MAIN_LOOP       = $C123
FRAME_DONE      = $38
FRAME_TASK      = $57
SPR_COUNT       = $3A
SLOT            = $3D
AREA            = $4C
NODE            = $4D
HELI_STATE      = $0491
HELI_NODE       = $04B5
HELI_X          = $0452
HELI_Y          = $0464
HELI_XF         = $045B
HELI_YF         = $046D
NODE_TABLE      = $A814
OBJ_ACTIVE      = $0536
OBJ_TYPE        = $0549
OBJ_XHI         = $055C
OBJ_X           = $056F
OBJ_XF          = $0583
OBJ_YHI         = $0596
OBJ_Y           = $05A9
OBJ_YF          = $05BD
OBJ_FLAGS       = $06A6
OBJ_TIMER       = $078C
DESPAWN         = $DAD7
VIS_DONE        = $DFA8         ; $DF87's end: Y (2 on the screen, 0 not) put in the flags
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The frame's settings.

; The NMI's last call ($C0AA, in place of JSR $D6AF): the margin asked for (the host's, whole
; tiles, up to 248), the objects' margin of the next frame (the same with margin_enemies, else 0),
; the sprites' high bytes kept per sprite page, and without no_slowdown (its own 255) the lines
; that pay for the hack's work (Zaxnes ends them at the main loop's wait, $C123).
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    TAY
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BNE      @om
    LDY      #$00
@om:
    STY      WV_OM
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @done
    LDA      #$00                   ; only in an area's play, where the hack works: none for
    LDY      MODE                   ; the title, the maps and the loads, whose time the hack
    CPY      #$03                   ; does not take
    BNE      @clock
    LDY      SUBMODE
    CPY      #$02
    BNE      @clock
    LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      @clock
    LDA      #HACK_LINES
@clock:
    STA      WIDE_OVERCLOCK
@done:
    JMP      NMI_END

; No slowdown (the component no_slowdown): the main loop's frame start ($C129, in place of
; STA $38 / LDX $57): nearly a frame more of CPU time (overclock 255), then the game's two
; instructions, the flags of LDX $57 kept for its BEQ.
wide_clock:
    STA      FRAME_DONE
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDX      FRAME_TASK
    RTS

; Smooth scrolling (the component smooth_scroll): the main loop's end ($C145, in place of
; JMP $C123), its frame's work done: the camera the NMI will scroll to, across and down (a
; screen is 240 lines down: y = screen x 240 + line), in an area's play only (mode 3, submode 2,
; not the trucks' top-down fights, not the title's demonstration, $6C): the title, the
; briefings, the map and the menus report nothing.
wide_smooth:
    LDA      DEMO                   ; the title's demonstration (its pad from a script)
    BNE      @none
    LDA      MODE
    CMP      #$03
    BNE      @none
    LDA      SUBMODE
    CMP      #$02
    BNE      @none
    LDA      TOPDOWN
    BNE      @none
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_Y_HIGH
    STA      REPORT + 5             ; screen x 240 = screen x 256 - screen x 16
    LDA      #$00
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    ASL
    ASL
    ASL
    ASL
    STA      REPORT + 6             ; scratch: screen x 16 (low byte)
    LDA      REPORT + 4
    SEC
    SBC      REPORT + 6
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      #$00
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      CAMERA_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 6
    LDA      #$05                   ; x and y
    STA      REPORT
    JMP      MAIN_LOOP
@none:
    LDA      #$00
    STA      REPORT
    JMP      MAIN_LOOP

; Level select (the component level_select): the map's helicopter routine (bank 13, $A493, in
; place of LDA $0491), at a node (state 1, its message, or 3, the choice of a road): Select
; takes the helicopter to the next area of the map (with Left held, the previous one), 1 to 19,
; set where the game sets an arrival ($A718/$A653: the node $04B5 and $4D, its place from the
; node table at $A814), and the helicopter's state 0, which shows the area's message and goes on
; to the descent as an arrival does. The game uses no Select on the map. The story's flags are not
; changed: an area reached early is entered as if flown to.
wide_map:
    LDA      HELI_STATE
    CMP      #$01
    BEQ      @node
    CMP      #$03
    BNE      @done
@node:
    LDA      PAD_PRESSED
    AND      #$20
    BEQ      @state
    LDY      NODE
    LDA      PAD_HELD
    AND      #$02
    BNE      @back
    INY
    CPY      #20
    BCC      @set
    LDY      #$01
    BNE      @set
@back:
    DEY
    BNE      @set
    LDY      #19
@set:
    STY      NODE
    STY      HELI_NODE
    TYA
    ASL      A
    TAY
    LDA      NODE_TABLE,Y           ; the node's place (bank 13)
    STA      HELI_X
    LDA      NODE_TABLE + 1,Y
    STA      HELI_Y
    LDA      #$00
    STA      HELI_XF
    STA      HELI_YF
    STA      HELI_STATE
    RTS
@state:
    LDA      HELI_STATE
@done:
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies; the objects' margin OM: 0 without, and every test is
; then the game's own).

; The sprite build's start ($CC4C, in place of LDA #$00 / STA $3A): the page built declared (its
; high bytes and flags cleared), then the game's start of the page.
wide_spr_start:
    LDA      #$02
    STA      WIDE_PAGE
    LDA      #$00
    STA      SPR_COUNT
    RTS

; Is object X made by the area's list (and still that object)? Z set when it is.
is_listed:
    LDA      WV_LIST,X
    BEQ      @no
    SEC
    SBC      #$01
    CMP      OBJ_TYPE,X
    RTS
@no:
    LDA      #$01                   ; Z clear
    RTS

; Is object X one of the player's own (his shots and his arm, slots 1-5) with rad_attacks_4_3
; on? Z clear when it is (the game's tests kept for it).
is_attack_4_3:
    CPX      #$01
    BCC      @no
    CPX      #OWN_SLOTS
    BCS      @no
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    RTS
@no:
    LDA      #$00
    RTS

; Object X inside [0, 256) (both high bytes 0): seen on the screen since it was made (for the
; reserve). Keeps X and Y.
mark_seen:
    LDA      OBJ_XHI,X
    ORA      OBJ_YHI,X
    BNE      :+
    LDA      #$01
    STA      WV_SEEN,X
:   RTS

; The "on the screen" test ($DF8F, in place of LDY #$00 / LDA $055C,X): the game's band [8, 248),
; widened to [8 - OM, 248 + OM). An enemy of the area's list in a margin with margin_freeze stays
; as the game keeps one off the screen (its handler not run, out of the collisions), asleep, and
; is drawn there (greyed with the tint); one that has no picture yet (the game gives it one when
; it first acts) is let act for up to INIT_FRAMES frames first. The player's shots and arm keep
; the game's band with rad_attacks_4_3. Then the game's end ($DFA8) with Y.
wide_vis:
    JSR      mark_seen
    LDY      #$00
    LDA      OBJ_YHI,X
    BEQ      :+
    JMP      vis_out
:   LDA      WV_OM
    BEQ      :+
    JSR      is_attack_4_3
    BEQ      :++
:   JMP      vis_game
:   LDA      OBJ_XHI,X              ; the original's band: on the screen, awake
    BNE      vis_wide
    LDA      OBJ_X,X
    SEC
    SBC      #$80
    CLC
    ADC      #$78
    CMP      #$F0
    BCS      vis_wide
    LDA      WV_INIT,X              ; woken: one let act in a margin for its picture starts
    BEQ      :+                     ; again from the fields it had then
    JSR      snap_restore
:   LDA      #$00
    STA      WV_ASLEEP,X
    STA      WV_INIT,X
    LDY      #$02
    JMP      VIS_DONE
vis_wide:
    LDA      OBJ_X,X                ; x - 8 + OM in [0, 240 + 2 OM): in the wide band
    SEC
    SBC      #$08
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      #$00
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    BPL      :+                     ; left of the band
    JMP      vis_out
:
    LDA      WV_OM                  ; 240 + 2 OM, on 16 bits: WV_T:WV_S
    ASL      A
    STA      WV_S
    LDA      #$00
    ROL      A
    STA      WV_T
    LDA      WV_S
    CLC
    ADC      #$F0
    STA      WV_S
    LDA      WV_T
    ADC      #$00
    STA      WV_T
    LDA      WV_LO                  ; WV_HI:WV_LO < WV_T:WV_S ?
    CMP      WV_S
    LDA      WV_HI
    SBC      WV_T
    BCC      :+
    JMP      vis_out
:
    LDA      WIDE_OPTIONS           ; in a margin
    AND      #OPT_FREEZE
    BEQ      vis_awake
    JSR      is_listed
    BNE      vis_awake
    LDA      OBJ_FLAGS,X            ; a list enemy: asleep once it has a picture
    AND      #$08
    BNE      vis_asleep
    LDA      WV_INIT,X
    BNE      :+
    JSR      snap_save              ; its fields kept, given back when it wakes
    LDA      #$00
:   CMP      #INIT_FRAMES
    BCS      vis_asleep
    INC      WV_INIT,X
    LDA      RNG                    ; the random numbers it takes are given back after its
    STA      WV_RNG                 ; handler (wide_after): the game's draws stay the
    LDA      RNG + 1                ; original's
    STA      WV_RNG + 1
    LDA      #$01
    STA      WV_RNGP
    STX      WV_PSLOT               ; and its place, given back after its handler too: it stays
    LDA      OBJ_XHI,X              ; where it is, as asleep
    STA      WV_POS
    LDA      OBJ_X,X
    STA      WV_POS + 1
    LDA      OBJ_XF,X
    STA      WV_POS + 2
    LDA      OBJ_YHI,X
    STA      WV_POS + 3
    LDA      OBJ_Y,X
    STA      WV_POS + 4
    LDA      OBJ_YF,X
    STA      WV_POS + 5
vis_awake:
    LDA      #$00
    STA      WV_ASLEEP,X
    LDY      #$02
    JMP      VIS_DONE
vis_asleep:
    LDA      #$01
    STA      WV_ASLEEP,X
    LDY      #$00
    JMP      VIS_DONE
vis_out:
    LDA      #$00
    STA      WV_ASLEEP,X
    LDY      #$00
    JMP      VIS_DONE
vis_game:
    LDA      #$00
    STA      WV_ASLEEP,X
    LDA      OBJ_XHI,X              ; the game's own test
    ORA      OBJ_YHI,X
    BNE      vis_gone
    LDA      OBJ_X,X
    SEC
    SBC      #$80
    CLC
    ADC      #$78
    CMP      #$F0
    BCS      vis_gone
    LDY      #$02
vis_gone:
    JMP      VIS_DONE

; An object its handler runs by the game's own test (wide_onscr, wide_rgate): one let act in a
; margin for its picture wakes there (its fields given back), not asleep, and its frame is the
; game's (nothing given back after its handler).
game_acts:
    LDA      WV_INIT,X
    BEQ      :+
    JSR      snap_restore
    LDA      #$00
    STA      WV_INIT,X
:   LDA      #$00
    STA      WV_ASLEEP,X
    STA      WV_RNGP
    RTS

; The handlers that test the screen themselves rather than $06A6 bit 1 (bank 14, $82FC and
; $874E, in place of ORA $0596,X after their LDA $055C,X, their BNE kept: Z set runs the
; handler; the LDA's first byte is kept, the game reads it as the end of a table at $82F5): the
; game's test (both high bytes 0), or with an objects' margin on the screen as $DF87 says.
wide_onscr:
    ORA      OBJ_YHI,X
    BNE      :+
    JSR      game_acts
    LDA      #$00                   ; Z set: run
    RTS
:   LDA      WV_OM
    BEQ      @off
    LDA      OBJ_FLAGS,X
    AND      #$02
    EOR      #$02
@rts:
    RTS
@off:
    LDA      #$01                   ; Z clear
    RTS

; A handler's removal once its object is right of the screen (bank 14 $AFAC, in place of
; LDY $055C,X / DEY, its BNE kept: Z set removes): the game's (x's high byte 1); with an objects'
; margin, right of the wide view (x from 256 + OM).
wide_xr:
    LDY      OBJ_XHI,X
    DEY
    LDA      WV_OM
    BEQ      @rts
    LDA      OBJ_XHI,X
    CMP      #$02
    BEQ      @rts                   ; Z set: removed
    CMP      #$01
    BNE      @keep
    LDA      OBJ_X,X
    CMP      WV_OM
    BCC      @keep
    LDA      #$00                   ; Z set
@rts:
    RTS
@keep:
    LDA      #$01                   ; Z clear
    RTS

; The Japanese original's handler of the same object (type $3D, bank 14 $B03A, in place of SEC /
; LDA $7772,X / SBC #$40 / LDA $774C,X / SBC #$01 / BMI, the BMI kept: N clear removes): the
; game's removes it from x 320 (64 past the screen's right edge); with an objects' margin wider
; than 64, from 256 + OM.
wide_xr_jp:
    LDA      #$40
    CMP      WV_OM
    BCS      :+                     ; the game's 64, or the margin when wider
    LDA      WV_OM
:   STA      WV_S
    SEC
    LDA      OBJ_X,X
    SBC      WV_S
    LDA      OBJ_XHI,X
    SBC      #$01
    RTS

; A handler run only while its object is not right of the screen (bank 14 $B292, in place of
; LDY $055C,X / DEY, its BPL kept: N clear skips): the game's (x's high byte 1 or more skips);
; with an objects' margin, also run in the right margin unless asleep there.
wide_rgate:
    LDY      OBJ_XHI,X
    DEY
    BPL      :+
    JSR      game_acts
    LDY      #$FF                   ; N set: run
    RTS
:
    LDA      WV_OM
    BEQ      @skip
    LDA      OBJ_XHI,X
    CMP      #$01
    BNE      @skip
    LDA      OBJ_FLAGS,X
    AND      #$02
    BEQ      @skip
    LDY      #$FF                   ; N set: run
    RTS
@skip:
    LDY      #$00                   ; N clear
@rts:
    RTS

; After an object's handler (bank 14's loop, $D79F: $E80E, in place of LDA $078C,X, its BEQ
; kept): the random numbers an asleep enemy took in a frame awake for its picture given back,
; and its place.
wide_after:
    LDA      WV_RNGP
    BEQ      :+
    LDA      WV_RNG
    STA      RNG
    LDA      WV_RNG + 1
    STA      RNG + 1
    LDA      #$00
    STA      WV_RNGP
    CPX      WV_PSLOT
    BNE      :+
    LDA      WV_POS
    STA      OBJ_XHI,X
    LDA      WV_POS + 1
    STA      OBJ_X,X
    LDA      WV_POS + 2
    STA      OBJ_XF,X
    LDA      WV_POS + 3
    STA      OBJ_YHI,X
    LDA      WV_POS + 4
    STA      OBJ_Y,X
    LDA      WV_POS + 5
    STA      OBJ_YF,X
:   LDA      OBJ_TIMER,X
    RTS

; An asleep enemy's fields (all but its place, its type and its active byte: the USA's 26, the
; Japanese original's 32) kept before the
; frames it is let act for its picture (snap_save), given back when it wakes (snap_restore).
snap_save:
.ifdef JAPAN
    LDA      $7832,X
    STA      WV_SNAP + $000,X
    LDA      $7859,X
    STA      WV_SNAP + $028,X
    LDA      $7880,X
    STA      WV_SNAP + $050,X
    LDA      $78A7,X
    STA      WV_SNAP + $078,X
    LDA      $78CE,X
    STA      WV_SNAP + $0A0,X
    LDA      $78F4,X
    STA      WV_SNAP + $0C8,X
    LDA      $791A,X
    STA      WV_SNAP + $0F0,X
    LDA      $7940,X
    STA      WV_SNAP + $118,X
    LDA      $7966,X
    STA      WV_SNAP + $140,X
    LDA      $798C,X
    STA      WV_SNAP + $168,X
    LDA      $79B2,X
    STA      WV_SNAP + $190,X
    LDA      $79D9,X
    STA      WV_SNAP + $1B8,X
    LDA      $79FF,X
    STA      WV_SNAP + $1E0,X
    LDA      $7A25,X
    STA      WV_SNAP + $208,X
    LDA      $7A4B,X
    STA      WV_SNAP + $230,X
    LDA      $7A71,X
    STA      WV_SNAP + $258,X
    LDA      $7A97,X
    STA      WV_SNAP + $280,X
    LDA      $7ABD,X
    STA      WV_SNAP + $2A8,X
    LDA      $7AE3,X
    STA      WV_SNAP + $2D0,X
    LDA      $7B09,X
    STA      WV_SNAP + $2F8,X
    LDA      $7B2F,X
    STA      WV_SNAP + $320,X
    LDA      $7B55,X
    STA      WV_SNAP + $348,X
    LDA      $7B7B,X
    STA      WV_SNAP + $370,X
    LDA      $7BA1,X
    STA      WV_SNAP + $398,X
    LDA      $7BC7,X
    STA      WV_SNAP + $3C0,X
    LDA      $7BEE,X
    STA      WV_SNAP + $3E8,X
    LDA      $7C14,X
    STA      WV_SNAP + $410,X
    LDA      $7C3A,X
    STA      WV_SNAP + $438,X
    LDA      $7C60,X
    STA      WV_SNAP + $460,X
    LDA      $7C86,X
    STA      WV_SNAP + $488,X
    LDA      $7CAC,X
    STA      WV_SNAP + $4B0,X
    LDA      $7CD2,X
    STA      WV_SNAP + $4D8,X
.else
    LDA      $05D0,X
    STA      WV_SNAP + $000,X
    LDA      $05E4,X
    STA      WV_SNAP + $020,X
    LDA      $05F8,X
    STA      WV_SNAP + $040,X
    LDA      $060C,X
    STA      WV_SNAP + $060,X
    LDA      $0620,X
    STA      WV_SNAP + $080,X
    LDA      $0633,X
    STA      WV_SNAP + $0A0,X
    LDA      $0647,X
    STA      WV_SNAP + $0C0,X
    LDA      $065A,X
    STA      WV_SNAP + $0E0,X
    LDA      $066D,X
    STA      WV_SNAP + $100,X
    LDA      $0680,X
    STA      WV_SNAP + $120,X
    LDA      $0693,X
    STA      WV_SNAP + $140,X
    LDA      $06A6,X
    STA      WV_SNAP + $160,X
    LDA      $06BA,X
    STA      WV_SNAP + $180,X
    LDA      $06CD,X
    STA      WV_SNAP + $1A0,X
    LDA      $06E0,X
    STA      WV_SNAP + $1C0,X
    LDA      $06F3,X
    STA      WV_SNAP + $1E0,X
    LDA      $0706,X
    STA      WV_SNAP + $200,X
    LDA      $0719,X
    STA      WV_SNAP + $220,X
    LDA      $072C,X
    STA      WV_SNAP + $240,X
    LDA      $073F,X
    STA      WV_SNAP + $260,X
    LDA      $0753,X
    STA      WV_SNAP + $280,X
    LDA      $0766,X
    STA      WV_SNAP + $2A0,X
    LDA      $0779,X
    STA      WV_SNAP + $2C0,X
    LDA      $078C,X
    STA      WV_SNAP + $2E0,X
    LDA      $079F,X
    STA      WV_SNAP + $300,X
    LDA      $07B2,X
    STA      WV_SNAP + $320,X
.endif
    RTS

snap_restore:
.ifdef JAPAN
    LDA      WV_SNAP + $000,X
    STA      $7832,X
    LDA      WV_SNAP + $028,X
    STA      $7859,X
    LDA      WV_SNAP + $050,X
    STA      $7880,X
    LDA      WV_SNAP + $078,X
    STA      $78A7,X
    LDA      WV_SNAP + $0A0,X
    STA      $78CE,X
    LDA      WV_SNAP + $0C8,X
    STA      $78F4,X
    LDA      WV_SNAP + $0F0,X
    STA      $791A,X
    LDA      WV_SNAP + $118,X
    STA      $7940,X
    LDA      WV_SNAP + $140,X
    STA      $7966,X
    LDA      WV_SNAP + $168,X
    STA      $798C,X
    LDA      WV_SNAP + $190,X
    STA      $79B2,X
    LDA      WV_SNAP + $1B8,X
    STA      $79D9,X
    LDA      WV_SNAP + $1E0,X
    STA      $79FF,X
    LDA      WV_SNAP + $208,X
    STA      $7A25,X
    LDA      WV_SNAP + $230,X
    STA      $7A4B,X
    LDA      WV_SNAP + $258,X
    STA      $7A71,X
    LDA      WV_SNAP + $280,X
    STA      $7A97,X
    LDA      WV_SNAP + $2A8,X
    STA      $7ABD,X
    LDA      WV_SNAP + $2D0,X
    STA      $7AE3,X
    LDA      WV_SNAP + $2F8,X
    STA      $7B09,X
    LDA      WV_SNAP + $320,X
    STA      $7B2F,X
    LDA      WV_SNAP + $348,X
    STA      $7B55,X
    LDA      WV_SNAP + $370,X
    STA      $7B7B,X
    LDA      WV_SNAP + $398,X
    STA      $7BA1,X
    LDA      WV_SNAP + $3C0,X
    STA      $7BC7,X
    LDA      WV_SNAP + $3E8,X
    STA      $7BEE,X
    LDA      WV_SNAP + $410,X
    STA      $7C14,X
    LDA      WV_SNAP + $438,X
    STA      $7C3A,X
    LDA      WV_SNAP + $460,X
    STA      $7C60,X
    LDA      WV_SNAP + $488,X
    STA      $7C86,X
    LDA      WV_SNAP + $4B0,X
    STA      $7CAC,X
    LDA      WV_SNAP + $4D8,X
    STA      $7CD2,X
.else
    LDA      WV_SNAP + $000,X
    STA      $05D0,X
    LDA      WV_SNAP + $020,X
    STA      $05E4,X
    LDA      WV_SNAP + $040,X
    STA      $05F8,X
    LDA      WV_SNAP + $060,X
    STA      $060C,X
    LDA      WV_SNAP + $080,X
    STA      $0620,X
    LDA      WV_SNAP + $0A0,X
    STA      $0633,X
    LDA      WV_SNAP + $0C0,X
    STA      $0647,X
    LDA      WV_SNAP + $0E0,X
    STA      $065A,X
    LDA      WV_SNAP + $100,X
    STA      $066D,X
    LDA      WV_SNAP + $120,X
    STA      $0680,X
    LDA      WV_SNAP + $140,X
    STA      $0693,X
    LDA      WV_SNAP + $160,X
    STA      $06A6,X
    LDA      WV_SNAP + $180,X
    STA      $06BA,X
    LDA      WV_SNAP + $1A0,X
    STA      $06CD,X
    LDA      WV_SNAP + $1C0,X
    STA      $06E0,X
    LDA      WV_SNAP + $1E0,X
    STA      $06F3,X
    LDA      WV_SNAP + $200,X
    STA      $0706,X
    LDA      WV_SNAP + $220,X
    STA      $0719,X
    LDA      WV_SNAP + $240,X
    STA      $072C,X
    LDA      WV_SNAP + $260,X
    STA      $073F,X
    LDA      WV_SNAP + $280,X
    STA      $0753,X
    LDA      WV_SNAP + $2A0,X
    STA      $0766,X
    LDA      WV_SNAP + $2C0,X
    STA      $0779,X
    LDA      WV_SNAP + $2E0,X
    STA      $078C,X
    LDA      WV_SNAP + $300,X
    STA      $079F,X
    LDA      WV_SNAP + $320,X
    STA      $07B2,X
.endif
    RTS

; The draw's test ($D978, in place of LDA $06A6,X / AND #$02, its BEQ kept): on the screen as the
; game's, or asleep in a margin (drawn).
wide_drawn:
    LDA      OBJ_FLAGS,X
    AND      #$02
    BNE      @yes
    LDA      WV_ASLEEP,X
@yes:
    RTS

; The draw's base x ($D9E2, in place of CLC / ADC $19 / STA $19): the game's 8-bit x plus the
; facing's offset ($F8 or 0), and its high byte kept: the object's x high byte plus the carry
; and the offset's sign.
wide_base:
    PHA
    CLC
    ADC      $19
    STA      $19
    LDA      OBJ_XHI,X
    ADC      #$00
    STA      WV_BHI
    PLA
    BPL      @done
    DEC      WV_BHI
@done:
    RTS

; Where a sprite at 16-bit x WV_HI:WV_LO goes (X its place in the page): on the screen as the
; game's; in a margin of OM drawn there, its high byte in WIDE_SPRHI; past it dropped (high byte
; 2: past the widest view). Its x's low byte in the page. Keeps X and Y.
place_sprite:
    LDA      WV_HI
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_LO                  ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @hide
    LDA      #$FF
    BNE      @margin
@right:
    LDA      WV_LO                  ; right: x < 256 + OM
    CMP      WV_OM
    BCS      @hide
    LDA      #$01
    BNE      @margin
@hide:
    LDA      #$02
@margin:
    STA      WIDE_SPRHI,X
@screen:
    LDA      WV_TINT
    BEQ      @x
    STA      WIDE_SPRHI + 1,X
@x:
    LDA      WV_LO
    STA      OAM_X,X
    RTS

; A sprite's x ($DA0B, in place of EOR $1C / CLC / ADC $1D / CLC / ADC $19 / STA $0203,X): the
; game's sum on 16 bits, the object's base (wide_base) plus the sprite's signed offset (negated
; by the facing), then placed (place_sprite). Without an objects' margin, the game's.
wide_sx:
    EOR      $1C
    CLC
    ADC      $1D
    STA      WV_S
    LDA      WV_OM
    BNE      @wide
    LDA      WV_S
    CLC
    ADC      $19
    STA      OAM_X,X
    RTS
@wide:
    TYA
    PHA
    LDA      WV_S
    CLC
    ADC      $19
    STA      WV_LO
    LDA      #$00
    BIT      WV_S
    BPL      :+
    LDA      #$FF
:   ADC      WV_BHI
    STA      WV_HI
    STX      WV_X                   ; the tint: an asleep enemy with margin_freeze_tint
    LDY      SLOT
    LDA      WV_ASLEEP,Y
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WV_TINT
    JSR      place_sprite
    PLA
    TAY
    RTS

; The other object draw's x ($EA33, bank 14's objects drawn whatever their flags: in place of
; LDA $1D / ADC $1A / BEQ / LDA #$00 / STA $1E / LDA $1E / STA $0203,X): the game's x is 0 when
; the sprite is off the screen; with an objects' margin it is placed on 16 bits ($1E the low
; byte, the carry of its sum, $1D the offset's sign, $1A the object's x high byte).
wide_sx2:
    LDA      $1D
    ADC      $1A
    STA      WV_HI
    LDA      WV_OM
    BNE      @wide
    LDA      WV_HI
    BEQ      :+
    LDA      #$00
    STA      $1E
:   LDA      $1E
    STA      OAM_X,X
    RTS
@wide:
    LDA      $1E
    STA      WV_LO
    LDA      #$00
    STA      WV_TINT
    JMP      place_sprite

; The removal off the screen ($DC80, in place of LDA $055C,X / ORA $0596,X, its BEQ kept: Z set
; keeps the object): the game's (x and y high bytes 0) widened to x in [-OM, 256 + OM); one kept
; past the game's own removal is marked, for the reserve. The player's shots and arm keep the
; game's with rad_attacks_4_3.
wide_out:
    JSR      mark_seen
    LDA      #$00
    STA      WV_KEPT,X
    LDA      WV_OM
    BEQ      @game
    JSR      is_attack_4_3
    BNE      @game
    LDA      OBJ_YHI,X
    BNE      @rts                   ; Z clear: removed
    LDA      OBJ_XHI,X
    BEQ      @rts                   ; on the screen: kept
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @rts
    LDA      OBJ_X,X                ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @remove
    BCS      @kept
@right:
    LDA      OBJ_X,X                ; right: x < 256 + OM
    CMP      WV_OM
    BCS      @remove
@kept:
    LDA      WV_SEEN,X              ; past the game's removal only when it was on the screen:
    STA      WV_KEPT,X              ; an edge spawn or a list object never there is no
    LDA      #$00                   ; Z set: kept (the original's removal not reached yet)
@rts:
    RTS
@remove:
    LDA      #$01                   ; Z clear: removed
    RTS
@game:
    LDA      OBJ_XHI,X
    ORA      OBJ_YHI,X
    RTS

; The x distance of two objects for a collision (X, and the other at Y): the game's 8-bit
; difference, right only while both are on the same page of 256 pixels. With an objects' margin,
; the 16-bit difference, given as $80 (too far for any of the game's widths) when it does not
; fit in a signed byte. The hooks: the touch of an enemy and the player ($F0A6), of an enemy and
; the arm ($F325), of an enemy and the player's shots ($ECFB), each in place of SEC / LDA $056F,X
; / SBC $056F(,Y); the game then adds the width and compares.
wide_hit0:
    STY      WV_FIRST
    LDY      #$00
    JSR      hit_dx
    LDY      WV_FIRST
    RTS
wide_hit5:
    STY      WV_FIRST
    LDY      #ARM_SLOT
    JSR      hit_dx
    LDY      WV_FIRST
    RTS
wide_hity:
hit_dx:
    LDA      WV_OM
    BNE      @wide
    SEC
    LDA      OBJ_X,X
    SBC      OBJ_X,Y
    RTS
@wide:
    SEC
    LDA      OBJ_X,X
    SBC      OBJ_X,Y
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      OBJ_XHI,Y
    BEQ      @pos
    CMP      #$FF
    BNE      @far
    LDA      WV_LO                  ; -128 to -1
    BMI      @fit
@far:
    LDA      #$80
    RTS
@pos:
    LDA      WV_LO                  ; 0 to 127
    BMI      @far
@fit:
    RTS

; The aim at the player ($E044, $D72D: the direction of a shot, in place of LDA $056F / SEC /
; SBC $056F,X, its BCS kept): the player's x less the object's, the carry set when it is not
; negative. With an objects' margin, on 16 bits, its size capped to 255.
wide_aim:
    LDA      WV_OM
    BNE      @wide
    LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    RTS
@wide:
    LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    STA      WV_LO
    LDA      OBJ_XHI
    SBC      OBJ_XHI,X
    BMI      @neg
    BEQ      @pos
    LDA      #$FF                   ; 256 or more: 255
    SEC
    RTS
@pos:
    LDA      WV_LO
    SEC
    RTS
@neg:
    CMP      #$FF
    BEQ      @negfit
    LDA      #$01                   ; -256 or less: -255
    CLC
    RTS
@negfit:
    LDA      WV_LO
    BNE      :+
    LDA      #$01                   ; -256: -255
:   CLC
    RTS

; The game's removal of an object ($DAD7, in place of LDA #$00 / STA $0536,X): the slot's
; records of the hack cleared too; A stays 0 for the game's next stores.
wide_kill:
    LDA      #$00
    STA      OBJ_ACTIVE,X
    STA      WV_LIST,X
    STA      WV_ASLEEP,X
    STA      WV_INIT,X
    STA      WV_KEPT,X
    STA      WV_SEEN,X
    RTS

; The area list's load (bank 3, $AC10, in place of LDA $4C / ASL A / TAY): the list records
; cleared, then the game's instructions.
wide_list_start:
    LDY      #SLOTS - 1
    LDA      #$00
:   STA      WV_LIST,Y
    STA      WV_ASLEEP,Y
    STA      WV_INIT,Y
    STA      WV_KEPT,Y
    STA      WV_SEEN,Y
    DEY
    BPL      :-
    LDA      AREA
    ASL      A
    TAY
    RTS

; An object of the area's list made (bank 3, $AC4A, in place of LDA #$01 / STA $0536,X): its
; type kept as the list's (+ 1), then the game's store.
wide_listed:
    LDA      OBJ_TYPE,X
    CLC
    ADC      #$01
    STA      WV_LIST,X
    LDA      #$00
    STA      WV_INIT,X
    STA      WV_SEEN,X
    LDA      #$01
    STA      OBJ_ACTIVE,X
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve): the game's slot searches.

; Gives a slot kept in a margin past the game's removal (WV_KEPT) in the pool of WV_CNT + 1
; slots from Y, stepping by WV_T (1 up, $FF down): removed the game's way, as the original had
; removed it already. Y the slot and Z set, or Z clear.
take_kept:
    LDA      WV_KEPT,Y
    BEQ      @next
    STX      WV_X
    TYA
    TAX
    JSR      DESPAWN
    LDX      WV_X
    LDA      #$00                   ; Z set
    RTS
@next:
    TYA
    CLC
    ADC      WV_T
    TAY
    DEC      WV_CNT
    BPL      take_kept
    LDA      #$01                   ; Z clear
    RTS

; The search of a free slot of a pool ($DE08, $D6EE: in place of STA $17 / LDA $0536,Y; Y the
; first slot, A the pool's size less one; the asker is X). The game's: the first free slot, Z set,
; or Z clear. With margin_reserve and an objects' margin: an asker in a margin (x's or y's high
; byte not 0: off the game's screen) takes one only while two are free, so that the screen's own objects find
; one; an asker on the screen, when none is free, is given a slot kept in a margin past the
; game's removal.
wide_slot:
    STA      $17
    STA      WV_CNT
    STY      WV_FIRST
    LDA      WV_OM
    BEQ      @game
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @game
    LDA      #$00                   ; count the free ones
    STA      WV_FREE
:   LDA      OBJ_ACTIVE,Y
    BNE      :+
    INC      WV_FREE
:   INY
    DEC      WV_CNT
    BPL      :--
    LDY      WV_FIRST
    LDA      $17
    STA      WV_CNT
    CPX      #OWN_SLOTS             ; the asker: the player's own are on the screen
    BCC      @screen
    LDA      OBJ_YHI,X
    BNE      @margin
    LDA      OBJ_XHI,X
    BEQ      @screen
@margin:
    LDA      WV_FREE
    CMP      #$02
    BCS      @game
    LDA      #$01                   ; Z clear: none
    RTS
@screen:
    LDA      WV_FREE
    BNE      @game
    LDA      #$01
    STA      WV_T
    JMP      take_kept
@game:
    LDY      WV_FIRST
:   LDA      OBJ_ACTIVE,Y
    BEQ      @found
    INY
    DEC      $17
    BPL      :-
    RTS                             ; Z clear: none
@found:
    STA      WV_SEEN,Y              ; A 0: a new object, not seen yet; Z set
    RTS

; The area generators' search (bank 3, $AD2C: Y from slot 10 down, $07DB,X + 1 slots; the
; game's spawn is lost when none is free). The game's; then with margin_reserve and an objects'
; margin, a slot kept in a margin past the game's removal, given back for the game's own spawn.
; Y the slot and Z set, or Z clear.
wide_gen_slot:
    LDY      #$0A
    LDA      $07DB,X
    STA      $17
:   LDA      OBJ_ACTIVE,Y
    BEQ      @found
    DEY
    DEC      $17
    BPL      :-
    LDA      WV_OM
    BEQ      @none
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @none
    LDY      #$0A
    LDA      $07DB,X
    STA      WV_CNT
    LDA      #$FF
    STA      WV_T
    JMP      take_kept
@none:
    LDA      #$01                   ; Z clear
    RTS
@found:
    STA      WV_SEEN,Y              ; A 0: a new object, not seen yet; Z set
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns).

; An area generator's spawn (bank 3, $AD60, in place of STA $055C,Y; A 0, Y the new object, its
; x's low byte stored from the generator's table): one made at the screen's edge (x below 32 or
; from 224: 16, 24, 232 or 240) is made OM pixels farther out, at the wide view's edge, keeping
; the pixels the game leaves it before its removal. A stays 0.
wide_gen_hi:
    STA      OBJ_XHI,Y
    LDA      WV_OM
    BEQ      @done
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @done
    LDA      OBJ_X,Y
    CMP      #$20
    BCC      @left
    CMP      #$E0
    BCC      @done
    CLC
    ADC      WV_OM
    STA      OBJ_X,Y
    LDA      #$00
    ADC      #$00
    STA      OBJ_XHI,Y
    JMP      @done
@left:
    SEC
    SBC      WV_OM
    STA      OBJ_X,Y
    LDA      #$00
    SBC      #$00
    STA      OBJ_XHI,Y
@done:
    LDA      #$00
    RTS

; The flyer of type $89 (bank 10, $BF4F, in place of LDA #$F8 / STA $056F,X), which comes from
; the screen's right edge (x 248, its high byte set to 0 just before): from the wide view's edge.
wide_flyer:
    LDA      #$F8
    STA      OBJ_X,X
    LDA      WV_OM
    BEQ      @done
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @done
    LDA      #$F8
    CLC
    ADC      WV_OM
    STA      OBJ_X,X
    LDA      #$00
    ADC      #$00
    STA      OBJ_XHI,X
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Bionic Commando (USA) widescreen hack pack.

Usage: python -I tools/build.py <Bionic Commando (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (256 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/bioniccommando.rs), from the areas' screen layouts.
"""

NAME = 'Bionic Commando (USA) widescreen'
SOURCE_CRC = 0xD2574720         # Bionic Commando (USA), data without the header
# The builds: (name, region, places moved from the USA's, program). The European one has the
# USA's code where the hack hooks and checks (a PAL pack of the same code), but for its fixed
# bank's $E1E3-$E9DF, moved $30 bytes down (its legal text is shorter): the objects' timer call
# and the hurt's life decrement there. The Japanese original (Hitler no Fukkatsu) is another
# program: its own places (JAPAN_HOOKS, JAPAN_CHECKS, JAPAN_AIDS below), src/wide.s assembled
# with -D JAPAN for its RAM.
BUILDS = {
    0xD2574720: (NAME, 'ntsc', {}, 'usa'),
    0xFA7EE642: ('Bionic Commando (Europe) widescreen', 'pal', {0xE80E: 0xE7DE, 0xE7D7: 0xE7A7}, 'usa'),
    0x16A0A3A3: ('Hitler no Fukkatsu - Top Secret (Japan) widescreen', 'ntsc', {}, 'japan'),
}
REGION = 'ntsc'
MOVED = {}
PROGRAM = 'usa'
MAPPERS = (1,)
PRG_BANKS = 16                  # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (bank, address) in a switchable one.
HOOKS = [
    # The NMI's last call (JSR $D6AF): the frame's settings.
    (0xC0AA, '20 af d6', lambda s: jsr(s['wide_nmi'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the sprite build's start (LDA #$00 / STA $3A), the "on the screen" test
    # (LDY #$00 / LDA $055C,X, on to the game's end at $DFA8), the draw's test (LDA $06A6,X /
    # AND #$02), the draw's base x (CLC / ADC $19 / STA $19) and each sprite's x (its sum and
    # STA $0203,X), the other draw's x (bank 14's objects), the removal off the screen (LDA
    # $055C,X / ORA $0596,X), the x distances of the collisions (enemy and player, enemy and arm,
    # enemy and shots: SEC / LDA $056F,X / SBC ...), the aim at the player (LDA $056F / SEC /
    # SBC $056F,X).
    (0xCC4C, 'a9 00 85 3a', lambda s: jsr(s['wide_spr_start'])),
    (0xDF8F, 'a0 00 bd 5c 05', lambda s: jmp(s['wide_vis'])),
    (0xD978, 'bd a6 06 29 02', lambda s: jsr(s['wide_drawn'])),
    (0xD9E2, '18 65 19 85 19', lambda s: jsr(s['wide_base'])),
    (0xDA0B, '45 1c 18 65 1d 18 65 19 9d 03 02', lambda s: jsr(s['wide_sx'])),
    (0xEA33, 'a5 1d 65 1a f0 04 a9 00 85 1e a5 1e 9d 03 02', lambda s: jsr(s['wide_sx2'])),
    (0xDC80, 'bd 5c 05 1d 96 05', lambda s: jsr(s['wide_out'])),
    (0xF0A6, '38 bd 6f 05 ed 6f 05', lambda s: jsr(s['wide_hit0'])),
    (0xF325, '38 bd 6f 05 ed 74 05', lambda s: jsr(s['wide_hit5'])),
    (0xECFB, '38 bd 6f 05 f9 6f 05', lambda s: jsr(s['wide_hity'])),
    (0xE044, 'ad 6f 05 38 fd 6f 05', lambda s: jsr(s['wide_aim'])),
    # The handlers that test the screen themselves (bank 14): two run only on it (LDA $055C,X /
    # ORA $0596,X: the ORA only, the game reads the LDA's first byte as a table's), one removes its object right of it and one runs only left of its right edge
    # (LDY $055C,X / DEY).
    ((14, 0x82FC), '1d 96 05', lambda s: jsr(s['wide_onscr'])),
    ((14, 0x874E), '1d 96 05', lambda s: jsr(s['wide_onscr'])),
    ((14, 0xAFAC), 'bc 5c 05 88', lambda s: jsr(s['wide_xr'])),
    ((14, 0xB292), 'bc 5c 05 88', lambda s: jsr(s['wide_rgate'])),
    # Asleep enemies (margin_freeze, its tint): the area list's objects known (bank 3: the list's
    # load, LDA $4C / ASL A / TAY, and each object made, LDA #$01 / STA $0536,X), their records
    # cleared at the game's removal (LDA #$00 / STA $0536,X).
    (0xDAD7, 'a9 00 9d 36 05', lambda s: jsr(s['wide_kill'])),
    # After each object's handler (LDA $078C,X): the random numbers an asleep enemy took in a
    # frame let awake for its picture given back.
    (0xE80E, 'bd 8c 07', lambda s: jsr(s['wide_after'])),
    ((3, 0xAC10), 'a5 4c 0a a8', lambda s: jsr(s['wide_list_start'])),
    ((3, 0xAC4A), 'a9 01 9d 36 05', lambda s: jsr(s['wide_listed'])),
    # The reserve (margin_reserve): the free slot searches, of the pools ($DE08: STA $17 /
    # LDA $0536,Y, the whole search replaced) and of the area generators (bank 3 $AD2C, the whole
    # search replaced: found, on to $AD3F; none, to $AD69).
    (0xDE08, '85 17 b9 36 05', lambda s: jmp(s['wide_slot'])),
    ((3, 0xAD2C), 'a0 0a bd db 07 85 17 b9 36 05 f0 07 88 c6 17 10 f6 d0 2a',
     lambda s: jsr(s['wide_gen_slot']) + bytes.fromhex('f0 0e 4c 69 ad')),
    # Edge spawns (margin_edge_spawns): the area generators' x's high byte (bank 3,
    # STA $055C,Y), the flyer of type $89 (bank 10, LDA #$F8 / STA $056F,X).
    ((3, 0xAD60), '99 5c 05', lambda s: jsr(s['wide_gen_hi'])),
    ((10, 0xBF4F), 'a9 f8 9d 6f 05', lambda s: jsr(s['wide_flyer'])),
]
# The game's code the hack relies on: (place, length): the NMI's last call's target and the
# NMI's end, the main loop's wait, the "on the screen" test's end, the removal the reserve calls,
# the map's node table (bank 13, the level select).
CHECKS = [(0xD6AF, 0x03), (0xC0AD, 0x06), (0xC123, 0x06), (0xDFA8, 0x08), (0xDADC, 0x16),
          ((13, 0xA814), 0x28)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the main loop's frame start (STA $38 / LDX $57): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC129, '85 38 a6 57', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's end (JMP $C123), its frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC145, '4c 23 c1', lambda s: jmp(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: each decrement of the life ($0779) made a read (its flags the
    # same while the life is kept): the hurt of an enemy's touch or shot ($E7D7, in the routine
    # every hit goes through), the hurt that costs two more (bank 13 $AE72), the hits of the map's
    # top-down fights (bank 13 $9138); the touch that kills at once (its LDA #$FF / STA $0779
    # made LDA #$FF and NOPs: hurt as by a touch), and the countdown's time-out (type $6F, bank 14
    # $BF02, its state 4 after the count reaches 0: the same). The fall off the area's bottom still
    # kills.
    ('invincible', 'Invincible (falls still kill)', 'Invincible (les chutes tuent toujours)', [
        (0xE7D7, 'ce 79 07', 'ad 79 07'),
        ((13, 0xAE72), 'ce 79 07 ce 79 07', 'ad 79 07 ad 79 07'),
        ((13, 0x9138), 'ce 79 07', 'ad 79 07'),
        (0xF03C, 'a9 ff 8d 79 07', 'a9 ff ea ea ea'),
        ((14, 0xBF02), 'a9 ff 8d 79 07', 'a9 ff ea ea ea'),
    ]),
    # Level select: Select on the map takes the helicopter to the next area (Left held: the
    # previous one), src/wide.s wide_map (bank 13, the helicopter's routine, LDA $0491).
    ('level_select', 'Level select (map: Select next area, Left+Select previous)',
     'Choix du niveau (carte : Select zone suivante, Gauche+Select précédente)', [
        ((13, 0xA493), 'ad 91 04', lambda s: jsr(s['wide_map'])),
    ]),
]

# The Japanese original's places, found by their role in its own code (its routines side by side
# with the USA's, each read): 38 object slots in PRG-RAM ($7700 up: the active byte $7700, the
# type $7726, x $774C:$7772, y $77BF:$77E5, the flags $79B2, the life $7C86), the player's shots
# in slots 1-6 and his arm in 7, the area's list made into slots 15 up by bank 11 $A023 (the
# USA's bank 3 $AC10), its five generators searching their slots through the pools' own search
# ($DD41, the USA's $DE08: no search of their own to hook), and the handler of type $3D removing
# its object 64 pixels past the screen's right edge rather than at it.
JAPAN_HOOKS = [
    (0xC08D, '20 5f d6', lambda s: jsr(s['wide_nmi'])),
    (0xCC3E, 'a9 00 85 3b', lambda s: jsr(s['wide_spr_start'])),
    (0xDED7, 'a0 00 bd 4c 77', lambda s: jmp(s['wide_vis'])),
    (0xD91D, 'bd b2 79 29 02', lambda s: jsr(s['wide_drawn'])),
    (0xD987, '18 65 19 85 19', lambda s: jsr(s['wide_base'])),
    (0xD9B0, '45 1c 18 65 1d 18 65 19 9d 03 02', lambda s: jsr(s['wide_sx'])),
    (0xE9AC, 'a5 1d 65 1a f0 04 a9 00 85 1e a5 1e 9d 03 02', lambda s: jsr(s['wide_sx2'])),
    (0xDBE7, 'bd 4c 77 1d bf 77', lambda s: jsr(s['wide_out'])),
    (0xF01C, '38 bd 72 77 ed 72 77', lambda s: jsr(s['wide_hit0'])),
    (0xF29B, '38 bd 72 77 ed 79 77', lambda s: jsr(s['wide_hit5'])),
    (0xEC6C, '38 bd 72 77 f9 72 77', lambda s: jsr(s['wide_hity'])),
    (0xDF8C, 'ad 72 77 38 fd 72 77', lambda s: jsr(s['wide_aim'])),
    ((14, 0x8314), '1d bf 77', lambda s: jsr(s['wide_onscr'])),
    ((14, 0x8777), '1d bf 77', lambda s: jsr(s['wide_onscr'])),
    # Type $3D's removal (SEC / LDA $7772,X / SBC #$40 / LDA $774C,X / SBC #$01 / BMI $B04A):
    # the test made, its BMI kept.
    ((14, 0xB03A), '38 bd 72 77 e9 40 bd 4c 77 e9 01 30 03',
     lambda s: jsr(s['wide_xr_jp']) + bytes.fromhex('30 0b')),
    ((14, 0xB355), 'bc 4c 77 88', lambda s: jsr(s['wide_rgate'])),
    (0xDA79, 'a9 00 9d 00 77', lambda s: jsr(s['wide_kill'])),
    (0xE7B1, 'bd d2 7c', lambda s: jsr(s['wide_after'])),
    ((11, 0xA023), 'a5 50 0a a8', lambda s: jsr(s['wide_list_start'])),
    ((11, 0xA05D), 'a9 01 9d 00 77', lambda s: jsr(s['wide_listed'])),
    (0xDD41, '85 17 b9 00 77', lambda s: jmp(s['wide_slot'])),
    ((11, 0xA163), '99 4c 77', lambda s: jsr(s['wide_gen_hi'])),
    ((10, 0xBEED), 'a9 f8 9d 72 77', lambda s: jsr(s['wide_flyer'])),
]
JAPAN_CHECKS = [(0xD65F, 0x03), (0xC090, 0x06), (0xC106, 0x06), (0xDEF0, 0x08), (0xDA7E, 0x19),
                ((13, 0xA7EE), 0x28)]
JAPAN_AIDS = [
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC10C, '85 39 a6 5b', lambda s: jsr(s['wide_clock'])),
    ]),
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC128, '4c 06 c1', lambda s: jmp(s['wide_smooth'])),
    ]),
    ('invincible', 'Invincible (falls still kill)', 'Invincible (les chutes tuent toujours)', [
        (0xE77A, 'ce 86 7c', 'ad 86 7c'),
        ((13, 0xAE70), 'ce 86 7c ce 86 7c', 'ad 86 7c ad 86 7c'),
        ((13, 0x925A), 'ce 86 7c', 'ad 86 7c'),
        (0xEFB2, 'a9 ff 8d 86 7c', 'a9 ff ea ea ea'),
        ((14, 0xBF92), 'a9 ff 8d 86 7c', 'a9 ff ea ea ea'),
    ]),
    ('level_select', 'Level select (map: Select next area, Left+Select previous)',
     'Choix du niveau (carte : Select zone suivante, Gauche+Select précédente)', [
        ((13, 0xA46F), 'ad 63 7e', lambda s: jsr(s['wide_map'])),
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
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    if PROGRAM == 'japan':
        extra.append('JAPAN')
    hooks, checks, aids = ((JAPAN_HOOKS, JAPAN_CHECKS, JAPAN_AIDS) if PROGRAM == 'japan'
                           else (HOOKS, CHECKS, AIDS))
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), address
        address = MOVED.get(address, address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in checks:
        core.check(*pack_place(MOVED.get(address, address)), length)
    for address, original, new in hooks:
        hook(core, address, original, new)
    for component, label, label_fr, places in aids:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (which objects the area's list made, an asleep enemy's kept
    # fields) are lost going to the original: back with the hack, the area's objects act in the
    # margins as generated ones until the next area's load.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global NAME, REGION, MOVED, PROGRAM
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Bionic Commando'
    NAME, REGION, MOVED, PROGRAM = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
