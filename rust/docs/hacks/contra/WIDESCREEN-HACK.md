# Contra (USA): the widescreen hack

This document describes completely the hack pack Zaxnes ships for *Contra (USA)*, its widescreen.
The appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces: with them the pack can be rebuilt identically.

The background of the margins is decoded by Zaxnes from the level's screens in PRG-ROM
(`wide_decode/contra.rs`, below), up to 248 pixels each side. The game draws the level's columns
384 pixels ahead of its camera into its two nametables (a ring of 512 pixels); the decoder keeps
the columns they still hold for their place as the game drew them (a bridge blown up). The hack
does the rest: it asks for those margins where they are the level, and it brings the objects there
(the enemies with a 16-bit screen x, the level's list read ahead of the scroll, the soldiers coming
in from the wide view's edges, the players' shots with the option `contra_attacks_4_3` off).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Contra (USA)*, UxROM (mapper 2), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `F6035030` |
| Pack | `contra-usa-widescreen.zxpk` (`python -I tools/build.py <rom> --pack <out.zxpk>`, `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`), format 2, NTSC; UxROM, MMC3, MMC5 and GxROM boards (conversions) |
| Code | in the extension's execution zone at `$2000` (the zone fantôme, shown to instruction fetches only, from power-on), its registers and RAM at `$3000`-`$3FFF` (widescreen MMC5); the ROM keeps its size |
| Catalogue | `CONTRA_USA` in `rust/crates/zax-nes/src/builtin_patches.rs`, options `CONTRA_OPTIONS`, idle loop `$C057`-`$C05D` |
| Other builds | Contra (World) (Contra Anniversary Collection) and Contra (World) (Konami Collector's Series) by the USA pack's signatures (the same code; text in bank 2 and three data bytes differ); *Probotector (Europe)* (data CRC `B13F00D4`), PAL, its own pack `probotector-europe-widescreen.zxpk` (`-D EUROPE`, below) with an NTSC twin `probotector-europe-ntsc-widescreen.zxpk` (`--ntsc`, for the ROMs of that code whose header says NTSC); not *Contra (Japan)* (VRC2, mapper 23, other code); a PlayChoice-10 dump takes the Base group only (its fixed bank's code moved from `$E9ED`: the enemies keep the original screen) |

Disassembly: `disasm/` (the owner's byte-identical rebuild of the ROM, `disasm/HANDOFF.md` maps the
camera, the players, the enemies' spawn, AI and attacks, the collisions and the off-screen bounds;
`disasm/ram.inc` names the RAM). The labels of the listing are addresses (`L_E61E`), and some of its
code is listed as bytes: the routines below were read from the bytes where it is.

*Probotector (Europe)* is the same code with other addresses: its fixed bank's routines 3 bytes
further from about `$D000` (5 from `$ED00`, 1 nearer around `$CE70`), bank 2's `$25` bytes nearer
from `$B400`, bank 6's `$3F` from `$BB00`, bank 1's drawing where it is, the RAM the same. Every place
the hack hooks, checks or calls was found there by the bytes around it (the address operands left
out), and the code the hack repeats compared byte for byte: only address operands differ.
`tools/build.py` moves each place (`EUROPE_PLACES`) and reads the replaced bytes from that ROM;
`src/wide.s` takes the routines' European addresses with `-D EUROPE`.

The pack has two groups in its widescreen: "core" (Base: the settings and the sprites) and
"enemies" (Enemies in the margins, needing it), with checks of the game's code the hack's code calls
or repeats (`CHECKS` in `tools/build.py`). "Invincible" and "Smooth scrolling" are components of their
own, applied while their option is on, with or without the widescreen. Portable savestates: the pack
declares that a state made with it loads without it and the other way (`states(to_off, to_on)`); the
hack's tables are set up again when it finds them unset (a state made without it).

---

## 2. The game's engine, as far as the hack is concerned

* **Frame.** The whole game runs in its NMI (`$C060`): the PPU's updates, the scroll (`$C0F7`), the
  sound, the controllers, the state machine (`$C23B`, `$18` the state: 5 in a game, `$2C` the
  level's step: 4 in play) and the sprites (bank 1 `$AE9D`). The main loop (`$C057`-`$C05D`) only
  stirs a random number. An NMI that finds the previous one still running does the scroll and the
  sound only (a lag frame).
* **Camera.** `$64` the screen, `$65` the pixel in it; the PPU's scroll is `$FD` and `$FF` bit 0.
  The scroll routine (bank 3 `$DC4B`, through `$C1E9`) moves the camera `$68` pixels this frame
  (the players push it), draws a tile column every 8 pixels and its attributes every 16 at the
  ring's place 384 pixels ahead of the camera (`$DE1A`, `$DF48`), and loads each new screen's 8 x 7
  super-tiles (32 x 32 pixels) into `$0600`/`$0640` from the level's screens (`$E15B`). When `$64`
  reaches `$58` (and `$65` `$A0`), the scroll slides `$60` pixels more and stops (`$75`), `$58` set
  to `$FF`.
* **Levels.** A level's header (bank 2 `$B319 + 32 level`) is copied to `$40`-`$5F`: `$40` non-zero
  for the base levels (the corridors and their screens, one screen at a time), `$41` non-zero for
  the waterfall (vertical), `$42` its screens' table (bank 2), `$44`/`$46` its super-tiles and their
  attributes (bank 3), `$48` the boss's screen.
* **Objects.** 26 objects are drawn: 0-1 the players, 2-9 eight of the players' 16 shots (each
  frame the other eight), 10-25 the 16 enemy slots. An object has a sprite code (`$0300`), a y
  (`$031A`), an x (`$0334`) and attributes (`$034E`): the enemies' are their slot's `$030A`, `$0324`,
  `$033E`, `$0358`. An enemy's x and y are **screen** coordinates of 8 bits: its routine adds its
  speed (`$0508`/`$0518` across, `$04E8`/`$04F8` down) and takes the scroll away (`$E8A7`, `$E900`,
  the common movers `$E837`, `$E85B`), and removes it past x 8 (`$E84D`, `$E872`, `$E8C2`: `CMP #$08 /
  BCC` to `$E809`; past 255 the x wraps to 0-7, which the same test catches).
* **Enemy loop** (`$E61E`, bank 0 mapped): for each of the 16 slots with a routine (`$04B8`), its
  routine by type (`$0528`: `$E659`, the types below `$10` from the fixed bank's table, the others
  from the level's), then, with a sprite, its touch of the players (`$E1D9`) and of their shots
  (`$E345`), both 8-bit screen tests. A new enemy: a free slot (`$EDCE`, or a soldier's to take,
  `$EDD9`), its type, its set up (`$EE47`), its place.
* **The level's list** (bank 2 `$B419`, through `$C1D1`, every frame): screen `$64`'s list (the
  level's table at `$B513 + 2 level`), read from `$82` (0 at each new screen): an entry (x, type and
  count, then a y and attributes byte per enemy) is made when `$65` reaches its x, at
  `x = $F0 - ($65 - its x)`, one entry a frame.
* **The soldiers** (bank 2 `$B523`, through `$C1E1`): a generator that runs soldiers in from x 10 or
  250 (`$B647`; 252 for the first ones of the first level), the ground looked for there (`$B628`),
  the place kept in `$7B`/`$7C`, the side from `$7B` (`$B735`).
* **Background.** `$E0BB` (and `$E0BD`, `$13` set) looks a screen x up in the collision map of the
  two screens in the ring (`$0680`), `$10` bit 0 a flip of the ring's half.
* **The players' shots** (bank 6 `$B94A`, through `$C1B9` from `$D388`): 16 slots, `$0388` the type,
  `$03B8`/`$03C8` y and x (screen, 8-bit), removed outside `[5, 251)` (`$BBD2`); `$D38B` copies eight of
  them into the objects 2-9.

---

## 3. What changes

| Game routine | Original | Hack |
|---|---|---|
| the frame's logic (`$C09D`, `JSR $C23B`) | | `wide_frame`: the extension's settings, then the game's |
| enemy loop (`$E624`) | each enemy's routine, then its touches | `wide_enemies`: the same, each enemy's 16-bit x worked out before and after its routine; an enemy asleep in a margin moved by the scroll only; no touch outside the original screen (the shots' with them in the margins, moved, below) |
| new enemy (`$EE47`) | routine 1 | the same; its 16-bit x starts at its maker's (an enemy's routine making it: its bullet, its part) or on the screen; awake |
| common movers' removal (`$E84D`, `$E872`, `$E8C2`) | past x 8 (and 256, wrapped) | past the wide view's edges: `x < 8 - M` or `x >= 256 + M` |
| level's list (bank 2 `$B43B`) | read at the camera, from `$82` | `wide_spawn` (horizontal levels): read at the camera + `D` (the margin, no farther than the scroll's end), from its own place; the enemy made at its true place `240 - (camera - its x)`, 16-bit; one made in the right margin sleeps there with `margin_freeze`; it takes a slot only while two stay free for the game's own: with `margin_reserve` the rest go to the reserve (made in slot 15 lent, then moved there), off the entry waits until they fit (at the same true place). The waterfall's list as the game reads it |
| enemy loop's end (`wide_enemies`) | | each entry of the reserve runs as the loop runs a slot (`wide_enemy`): in a free slot, where it stays, the game's from then on, once on the original screen; or, none free, in slot 15 lent (its own object kept aside and put back). Emptied when a level starts (`wide_level`) |
| drawing loop's end (`wide_obj_next`) | | the reserve's entries drawn as object 25 (slot 15's sprite, y, x, attributes, high byte and sleep lent), after the game's objects |
| level start (`$CE75`) | | the list's own place reset |
| soldiers (`$CF00`, bank 2 `$B60D`, `$B632`, `$B735`, `$B725`, `$B784`) | from x 10 or 250 | from `10 - M` or `250 + M` (`margin_edge_spawns`), the ground looked for there, the side kept |
| background lookup (`$E0BD`) | the screen x in the ring | in an enemy's routine, for a soldier coming in, for a shot: the x nearest to its 16-bit x, the ring's half it falls on |
| background write (`$C7F5`, Europe `$C7F4`, in `$C536` for `$C193` and `$C1A6`) | the nametable of the scroll, flipped when x + scroll carries | in an enemy's routine, one more flip when its 16-bit x is in a margin: its tiles go to its own place in the ring |
| shots' frame (`$D388`), removal (bank 6 `$BBD2`), drawing (`$D3AA`) | | with `contra_attacks_4_3` off: their 16-bit x, removed past `5 - M` and `251 + M`, drawn there |
| the sprites (bank 1 `$AE9D`, `$AEC4`, `$AF5F`, `$AF65`, `$AF71`, `$AF84`, `$AFA2`, `$AFA7`, `$AFAF`, `$AFB2`, `$AECC`) | 8-bit x + signed offset, a piece dropped when it carries; the object loop stops when the 64 sprites are placed | 16-bit x, a piece shown within `[-M, 256 + M)` with its high byte (`$5100 + 4n`) and the asleep tint (`$5101 + 4n` bit 0); past the console's 64 the pieces go to the extension's second page (`$5300`, `$5400 + 4n`), every object drawn |
| a player's death by an enemy (`$E2C9`, component `invincible`) | `JSR $D54A` | nothing (the enemy's bullet still goes away; pits still kill) |
| after the logic (`$C0A0`, component `smooth_scroll`) | | the camera `$64:$65` reported at `$37F0`-`$37F2` (status 1) in a horizontal level in play |

**The 16-bit x.** The hack keeps each enemy's screen x in 16 bits (`PL`/`PH`, `$3500`/`$3510` +
slot): the nearest value to the last one whose low byte is the game's x. An enemy moves less than
128 pixels a frame, so this follows it across 0 and 255 whatever its routine does to its x; the
routine itself runs on the low byte, as the game's. With the enemies kept to the original screen
(`margin_enemies` off or a margin of 0) the high byte is always 0: every routine does what the code
it replaces does.

**Asleep.** With `margin_freeze` (off by default, the common default) an enemy the list makes in the
right margin runs its first frame (its set up), then sleeps: drawn (in grey with
`margin_freeze_tint`), not run, moved by the scroll only, removed past the wide view's edge, until it
reaches the original screen; then it is awake for good. An enemy awake in a margin (one that
walked off the screen, a soldier coming in, everything with `margin_freeze` off) runs its routine
with its low byte: its moves and the background it looks at are right (the background lookup takes
its 16-bit x), what it decides from its distance to the players is the game's 8-bit view of it
(section 7).

**Enemies that write the background.** The weapon boxes, the turrets, the bridges and the other
enemies drawn in the background write their super-tiles through `$C193` or `$C1A6` with their
screen x of 8 bits; the writer (`$C536`, `$C7EE`-`$C7FB`) takes the nametable of the scroll,
flipped when x + the scroll carries. An enemy in a margin is 256 pixels from its low byte, so its
tiles went 256 pixels across, onto the screen: the first level's weapon box in the right margin at
its start (x 336) opened and closed a box of its own at x 80, in the ground of the screen, and
the bridge blown up in the right margin dug a hole under the players (the owner's movie mv2,
2026-12-30). The writer now flips once more for an enemy whose 16-bit x is in a margin (`$C7F5`,
`wide_ntflip`): its tiles go to its own place in the ring of 512 pixels, where the decoder shows
them (a column the nametables hold for its place).

**The weapon boxes, the flying capsules, the turrets and the first level's bridge sleep in a
margin whatever the options**, and wake at x 240, where the game's list makes them; the place
their first step gives them is taken as it is (a capsule's first step puts it at the screen's left
edge, x 16, behind the players: from the margin's 16-bit x that read as a move and put it at
272, ahead of them, the owner's report; now it comes from behind as in the original, on the
original's path frame for frame). The rotating guns (type 4) and the red turrets (type 7) as the boxes (a rotating gun
made in the right margin opened there and took itself off at its low byte's 23, never on the
screen: the owner's movie mv9; asleep, it wakes at x 254 and opens at 239 as the game's). Their
first frame not run either (`DORM` 2; the other asleep enemies run theirs, their set up). Both
decide from their 8-bit x, which in the right margin is a screen's x. The bridge (type `$12` of
the first level, bank 0 `$8C5C`) blows up once a player is within 24 pixels of it (`$ECF5`,
`CMP #$18`), and that is its first step: made in the right margin (low byte 112, true x 368), it
blew up the next frame, before the players reached it. A weapon box (type 2) made there (x 336 at
the first level's start) opened and closed by its low byte and took itself off at x 24 as if
leaving the screen on the left, 279 pixels right of it: it never reached the players, who saw it
neither open nor give its item (the owner's movies mv2 and mv6 against mv4, without the
widescreen, 2026-12-30). Asleep they move with the scroll only and wake on the original screen's
edge (x 255), where they are the game's: replaying mv6, the box opens at x 208 and 128, closes at
192 and 112 and goes at 23, and the bridge blows up at x 151 with the player at 128, all as in
mv4.

**The players' shots in the margins** (`contra_attacks_4_3` off): their x in 16 bits as the
enemies' (`BL`/`BH`, `$3530`/`$3540`), removed past the wide view's edges; an enemy's touch by the
shots, for an enemy in a margin or with a shot there, is the game's test (`$E345`) run with the
enemy moved to x 128 and every shot by as much (a shot farther than 127 pixels put 128 pixels
away, which the game's test refuses), then put back; what the touch makes (an explosion, an item) is
moved back too.

**Margin.** `M = min($5002, 248)`; the background's extents are `M` but 0 off the horizontal levels
being played (the title, the screens between levels, the base levels, the waterfall), left of the
level's start (`min(M, camera)`), right of the scroll's end. The sprites show within `[-M, 256 + M)`
whatever the extents (`$5007` bit 1). The enemies live within `min(M, 128)` of the screen (the
margins' enemies, the soldiers at the wide edges): their background lookups read the nametables,
which hold the level that far.

**The decoder** (`wide_decode/contra.rs`, by the ROM's data CRC and by the patch's name). The
level's header in RAM points at its table of screens (`$42`, bank 2) and at its super-tiles and
their attribute bytes (`$44`, `$46`, bank 3); a screen is 8 x 7 super-tiles of 32 x 32 pixels, row
first, packed as the screen loader `$E15B` unpacks them (a byte under `$80` a super-tile, `$80 + n`
the next byte `n` times, `$F0 + r` the screen's row `r` again); a super-tile is 16 tiles, row first,
its rows the nametable's attribute rows 0-6. The camera is `$64`/`$65`, the last screen one past
`$58` (`$FF` once the scroll has stopped: the camera's screen). A row is decoded when a quarter of
the centre shows the level (a bridge blowing up redraws up to 16 columns of its rows); a margin
column the nametables hold for its place, as the game drew it, is taken from them; behind the
screen past them, a bridge of the first level (super-tiles `$03`, `$29`, `$37`) is drawn blown up,
as the game redraws it (nothing but the edges of the banks): the game does not scroll back.

**A column the nametables hold, after a state was loaded** (Zaxnes, `wide_decode/contra.rs`
`column_is_current`, the owner's movie mv2 of 2026-12-31). A column is the nametables' own (not
an older one of the ring) when its rows that differ from the level were all written after the
rows that match it. Zaxnes counts the writes in frames since power-on or the last state load (0:
not since). The movie starts from a state with the first level's weapon box (world x 320, tile
columns 40-43, rows 16-19, super-tile `$3B`) on the screen: its columns were drawn before the
load, so their matching rows read 0, and the decoder asked for a match written since. Shot to
pieces at frame 277 (its rows redrawn as rock, super-tile `$51`'s tiles), the box was right on
the screen, but once its columns reached the left margin (frames 892-1071, camera `$014A` to
`$0160`) the decoder took them from the level's data: the box closed again, whole, in the margin
(the owner's notes at 892 and 1014). Now a column whose differing rows are all newer than its
matching ones is the nametables' even when those read 0; a column of the ring's other half has
its differences written with its matches (or both 0) and stays the level's. The two rows under
the super-tiles (28-29, no level there) are left out of the comparison: counted as differences,
written with the column, they made a column drawn since the load look as old as itself. Nothing
of the pack changes for it: only the decoder, which reads, never writes.

Checked: the movie replayed with the 0.8.0 harness reproduces the notes (the closed box at the
left edge at frame 892, whole at screen x -33 at 1014, camera `$0160`); the RAM at frame 1 shows
the box (slot 12, type 2, x 134) already on the screen when the movie's state is loaded, the
columns drawn before it; the level's layout decoded from bank 2/3 gives super-tile `$3B` (the
box) at columns 40-43, rows 16-19, and super-tile `$51` (rock) around it. Margin 0 against the
game without the pack, a run from power-on (Start, then Right and B held 1600 frames, four jumps,
to the game over at the first bridge), CPU RAM traced each frame: 1800 frames equal (the decoder
takes no part in the emulation, at margin 0 none at all). The pack is unchanged (rebuilt: the
same bytes), so the requirement list is too. The decoder's rule has a unit test of its own
(drawn before the load and shot since; drawn and shot since; an older column of the ring, all
before the load or its differences older; the rows under the super-tiles ignored).

**A column the game redrew keeps the colours it wrote** (Zaxnes, `wide_decode/contra.rs`
`redrawn_colours`, the same movie, second round). With the rule above the box no longer came
back whole, but the left margin showed it as grey, white and red debris at frames 892-1071. On the
original screen (the movie at frame 700, camera `$0135`: the box's columns at screen x 11-42) the
game shows plain rock there: the box's enemy, shot, redraws its super-tile through the writer
`$C536`, which puts the new super-tile's attribute byte (`$C56C`, from the level's table
`$C6D3`) in the PPU buffer before its 16 tiles (`$C58F`-`$C5CA`), both written in the same frame.
The decoder took that column's tiles from the nametables (the rock) but its colours from the
level's layout, the box's super-tile `$3B` (sub-palette of the box): rock tiles in the box's
grey and red, the "debris". The layout's colours were kept on purpose for the columns as the
level has them: at the ring's oldest edge (camera - 128) the scroll writes the next place's
attribute byte (`$DF48`, every 16 pixels) before the old super-tile's last columns are
overwritten. Now a column the nametables hold for its place takes the nametables' colours when
it was redrawn in its super-tile row (one of the 4 tiles of that column differs from the level)
and the attribute byte was not written after that redraw (written with it, or both before a
state load); otherwise the level's. This holds for every enemy that writes the background in a horizontal level: the
weapon boxes, the turrets, the bridges (their blown-up edges now in the colours the game
wrote). The pack does not change (rebuilt: the same bytes for the three packs).

Checked with the harness built from Zaxnes `fix/contra3-core` (commit `2aaaaa4c` on top of
`311edfb0`): `cargo test --release -p zax-nes --lib` passes (268 tests, among them
`a_redrawn_column_keeps_the_colours_the_game_wrote`: written with the redraw, before a state load,
the next place's attribute written since, another super-tile row, nothing redrawn). The movie
replayed at margin 128: frames 892 (camera `$014A`), 1014 (`$0160`) and 1071 show plain rock in
the box's place, as the screen showed it at frame 700, no debris; continued past its end with
Right held to camera `$01C0` (frames 1130-1158), the box's columns at the left margin's edge
(the ring's oldest columns) stay rock in the rock's colours. The first level's bridge blown up,
from power-on (Start, then Right and B held with four jumps), at margin 128 frames 1650 and 1800:
the water and the island's edges in the left margin as on the screen. Margin 0 against the game
without the pack, the same power-on run, CPU RAM traced each frame: 1800 frames of 1800 equal.

Left: past what the nametables hold (a margin over 128 pixels, more than 128 pixels behind the
camera) a destroyed box shows whole again from the level's data: the game keeps no record of it
once its enemy is gone (the bridges are drawn blown up there by rule, the boxes cannot be: one
passed unopened stays a box).

**The group "enemies" applied or not.** A ROM whose code differs where the enemies' hooks or checks
are takes the Base group alone: `wide_settings` reads the enemy loop's place (`$E624`) and keeps the
enemies to the original screen unless the hack's `JMP` is there.

**CPU time.** 64 lines of overclock (`$5006`), 255 with "No slowdown" (on by default); the idle
loop `$C057`-`$C05D` ends it.

---

## 4. The extension

Set every frame by `wide_settings` (from `wide_frame`, before the game's logic): `$5003 = M`,
`$5004`/`$5005` the extents above, `$5007 = $06` (sprites free of the extents, second sprite page),
`$5006` the overclock. The hack's variables (extension RAM, `$3200`-`$3229` from the pack's code):
the margin `WV_M`, the enemies' `WV_MOBJ`, the soldiers' `WV_MEDGE`, the shots' `WV_MSHOT`, the
options' flags, the background lookups' place `WV_CTX` (1 an enemy's routine, 2 the soldiers, 3 the
shots), the drawn object's 16-bit x `WV_OL`/`WV_OH` and tint, the second page's next entry `WV_P2`,
the list's own place `WV_VS`/`WV_V82` and lead `WV_D`/`WV_VP`, the soldiers' x tried and found
(16-bit), the scroll's end `WV_LASTS`, the moved touch's state, `WV_MAGIC`. Tables: `PL`/`PH`/`DORM`
(`$3500`/`$3510`/`$3520` + enemy slot), `BL`/`BH` (`$3530`/`$3540` + shot), `OBJ2H` (`$3550` + n: the
high byte of the shot drawn as object 2 + n), `SHOT_SAVE` (`$3560`). The reserve: `WV_RSANY`
`$322A`, `WV_RN`, `WV_RSLOT`, `WV_RY`, `WV_RMODE` (`$322B`-`$322E`), `RS_USED` (`$3240` + entry),
`RS_F` (`$3800 + 16 k + n`: field k of entry n, the slot's 24 bytes `$030A`, `$0324`, `$033E`,
`$0358`, `$04B8`-`$05E8` by 16, then `PL`, `PH`, `DORM`), `KEEP` (`$39C0`: slot 15's while lent).

---

## 5. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Bank 7 is the
fixed bank.

| Group | Address | Replaces | With |
|---|---|---|---|
| core | `$C09D` | `JSR $C23B` | `JSR wide_frame` |
| core | bank 1 `$AE9D` | `LDA $35 / CLC / ADC #$4C` | `JSR wide_draw_start` (every enemy's x brought up to date, the second page hidden) |
| core | bank 1 `$AEC4` | `LDY $0334,X / STY $02` | `JSR wide_obj` |
| core | bank 1 `$AF5F`, `$AFA2` | `STA $0200,X` | `JSR wide_put0` |
| core | bank 1 `$AF65`, `$AFA7` | `STA $0201,X` | `JSR wide_put1` |
| core | bank 1 `$AF71`, `$AFAF` | `STA $0202,X` | `JSR wide_put2` |
| core | bank 1 `$AF84` | `BMI / ADC $02 / BCS / JSR $B025` | `JSR wide_piece` |
| core | bank 1 `$AFB2` | `LDA $02 / SEC / SBC #4 / BCC / JSR $B025 / STX $04` | `JSR wide_piece_one` |
| core | bank 1 `$AECC` | `LDY $07 / BMI / LDX $05` | `JMP wide_obj_next` |
| enemies | `$E624` | `LDX #$0F / LDA $04B8,X` | `JMP wide_enemies` |
| enemies | `$EE47` | `LDA #$01 / STA $04B8,X` | `JSR wide_new` |
| enemies | `$E84D`, `$E872`, `$E8C2` | `CMP #$08 / BCC` (to the removal) | `JSR wide_xcheck` |
| enemies | bank 2 `$B43B` | `LDY $82 / LDA ($0A),Y` | `JMP wide_spawn` |
| enemies | `$CE75` | `JSR $DB9D` | `JSR wide_level` |
| enemies | `$CF00` | `JSR $C1E1` | `JSR wide_gen_call` |
| enemies | bank 2 `$B60D` | `LDA $B647,Y` | `JMP wide_gen_pick` (the game's `$B60D`-`$B627` repeated) |
| enemies | bank 2 `$B632` | `LDA $09 / STA $7B` | `JSR wide_gen_found` |
| enemies | bank 2 `$B735` | `LDA $7B / CMP #$80 / RTS` | `JMP wide_gen_side` |
| enemies | bank 2 `$B725`, `$B784` | `STA $033E,X` | `JSR wide_gen_place` |
| enemies | `$E0BD` | `LDA #$00 / STA $10` | `JSR wide_bg` (Z set on return) |
| enemies | `$C7F5` (Europe `$C7F4`) | `LDA $FF / AND #$01` | `JSR wide_ntflip / NOP` (the carry kept) |
| enemies | `$D388` | `JSR $C1B9` | `JSR wide_shots` |
| enemies | bank 6 `$BBD2` | `LDA $03C8,X / CMP #5 / BCC / CMP #$FB / BCS` | `JSR wide_shot_x / BCS $BBE8` |
| enemies | `$D3AA` | `LDA $03C8,X / STA $0336,Y` | `JSR wide_shot_copy` |
| invincible | `$E2C9` | `JSR $D54A` | `NOP` x 3 |
| smooth_scroll | `$C0A0` | `LDY #$01 / JSR $C139` | `JSR wide_smooth` |

---

## 6. Options

Zaxnes writes their bits at `$500A` (bits 0-7) and `$501D` (bits 8-15) every frame.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off: `MOBJ = 0`, the enemies, the list and the soldiers are the game's (the background of the margins stays) |
| 1 | `invincible` | Invincible | off | a testing aid: an enemy's touch or bullet kills no more (pits still do) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own: the camera reported after the logic (`$C0A0`) |
| 4 | `level_select` | Level select (pause, then Select: next level) / Sélecteur de niveau (pause, puis Select : niveau suivant) | off | a component of its own: Select in the pause (`$D059`, Europe `$D05B`, in place of `LDA $F5` / `AND #$10`) ends it and sets `$3B` as the boss's fall does; the game's own end of the level follows, then the next level (`$CF4D`) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | an enemy the list makes in the right margin sleeps there until the original screen |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the sleeping enemies' sprites flagged grey |
| 7 | `contra_attacks_4_3` | The players' shots limited to 4:3 / Tirs des joueurs limités au 4:3 | off | off: the shots fly on into the margins and hit the enemies there |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the soldiers come in from the wide view's edges |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | an enemy of the list made in a margin past the two slots kept for the game's own goes to a reserve of 16 more enemies; off, it waits until it leaves two of the 16 slots free |

Not here: `margin_freeze_slotless` (an asleep enemy
is the game's object in its slot).

The smooth scrolling's timing, measured on 2026-12-26 (the probe's `SMOOTHLOG`, the reported
camera of each picture against the PPU's playfield scroll; the first level from power-on, Right
held, 1800 frames): 0 off on 635 of 635 moving frames, best lag k = +0 (635 of 635), at margin 128
and 0: the report after the logic (`$C0A0`) is the right picture's.

---

## 7. Limits

* Margins of 248 pixels at most. The enemies live 128 pixels past the screen at most: one further
  out is removed (its sprite with it) though the background goes on.
* A bridge left whole behind the screen (its enemy gone before it blew up all the way) shows blown
  up in the left margin past what the nametables hold.
* The base levels (corridors and their screens) and the waterfall keep the original's width of
  play: their margins are the backdrop (sprites can still show there).
* An enemy awake in a margin decides from the game's 8-bit view of where it is: a turret left
  behind in the left margin aims from its low byte (it may fire away from the players), a soldier's
  ledge test (bank 0 `$87AF`) or an enemy's bounce at the screen's edges (`$88E2`) works on the low
  byte. Its moves, its removal and its look at the background are right.
* An enemy outside the original screen never touches the players (they never leave it); with the
  shots kept to 4:3 nothing touches it there.
* The players' shots created and moved past 255 in the same frame are taken as on the screen (the
  game removes them there anyway with the shots kept to 4:3).
* The reserve (`margin_reserve`): the scripted run of the first level never takes more than 15
  slots, so it is not needed there; a test build counting 8 slots only (`-D FEW_SLOTS`) uses it on
  519 frames of 6000 (up to 3 entries), its entries asleep in grey in the right margin, moved by
  the scroll, handed to a slot on the original screen. Against the previous pack (the random
  number pinned), option off and margin 0 differ from the frame a pad read lands a frame apart (the
  check of the reserve, 7 cycles a frame): timing only.
* The overclock removes lag frames, so a replay of the original's inputs may drift; the game's
  random number (the main loop, `$34`) runs as many times as there is time left, so the hack's
  cycles change it anyway.
* The end of a level was checked on the first level with the camera put two screens before the
  boss's (the probes' scripted play does not get past every ledge): the scroll's last slide to
  `$0C00`, the right extent shrinking to 0 with it, the boss's screen with the level on its left.

### A. `src/wide.s`

```asm
; Contra (USA): the widescreen hack (Zaxnes, a hack pack).
;
; The code is assembled for $2000, the zone fantôme: Zaxnes shows it to instruction fetches only
; from power-on, the extension unlocked; the game's data reads there still reach the PPU, so the
; code reads no data of its own (its variables and tables are in the extension's RAM, at
; $3000-$3FFF for its own instructions: widescreen MMC5). The game reaches it through hooks in its
; own code (tools/build.py), each checked by Zaxnes against the bytes it replaces.
;
; The background of the margins is the core's decoder's (zax-nes wide_decode/contra.rs): it reads
; the level's screens and super-tiles from PRG-ROM, and keeps the columns the game's two nametables
; still hold for their place (128 pixels ahead of the screen's right edge, about as many left of
; it) as the game drew them. The hack asks for 248 at most and hides what is not the level (left of
; its start, right of the scroll's end, the vertical level, the base levels, the title and the
; screens between levels: the extents at 0). The enemies live 128 pixels past the screen at most:
; their background lookups read the nametables.
;
; The objects (contra/HANDOFF.md of the disassembly maps the game):
;
;  * the game keeps an enemy's x as a screen x of 8 bits ($033E + slot, 16 slots), moved by its
;    speed and by the scroll each frame; the hack follows each enemy's 16-bit screen x (PL/PH): the
;    nearest value to the last one with the game's low byte, worked out before and after each
;    enemy's frame and before the sprites are drawn (an enemy moves less than 128 pixels a frame);
;    a new enemy starts at its maker's place (an enemy's bullet, a boss's part) or on the screen;
;  * the game removes an enemy past x 8 on the left or 256 on the right (its common movers at
;    $E84D, $E872, $E8C2): the hack, past the wide view's edges;
;  * the level's list makes an enemy when the scroll reaches its column, at x 240 (bank 2 $B419):
;    the hack reads the list as far ahead as the margin (its own read place, the game's replaced),
;    the enemy made in the right margin; with the option margin_freeze it sleeps there (drawn, its
;    first frame run, not moved but by the scroll) until it reaches the original screen, in grey
;    with margin_freeze_tint;
;    an enemy made in a margin takes a slot only while two stay free for the game's own: past
;    that it waits, or, with margin_reserve, goes to a reserve of 16 enemies more in the
;    extension's RAM (below);
;  * the soldiers the game runs in from the screen's edges (bank 2 $B523) come from the wide view's
;    edges (option margin_edge_spawns), the ground found there;
;  * an enemy's look at the background (the ring of 512 pixels, $E0BB) reads the place of its
;    16-bit x;
;  * an enemy outside the original screen touches nothing: neither the players nor their shots
;    (the game's tests are 8-bit; the players never leave the original screen);
;  * the sprites of every object get the high byte of their 16-bit x, and those that no longer fit
;    in the console's 64 go to the extension's second page instead of being dropped.
;
; The players' shots stay within the original screen (option contra_attacks_4_3, on). Aids:
; invincible (a component of its own: the enemies' touch and bullets kill no more; pits do),
; no_slowdown (the overclock), smooth_scroll (a component of its own: the camera reported).
;
; With a margin of 0, or the option margin_enemies off, every routine does what the code it
; replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; how far left of x = 0 the background shows
WIDE_RIGHT      = EXT + $005    ; and right of x = 255
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 2 second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS2   = EXT + $01D    ; R: bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; enemies in the margins (off: the original's edges)
OPT_INVINCIBLE  = $02           ; (a component: its hook only)
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time
OPT_SMOOTH      = $08           ; (a component: its hook only)
OPT_FREEZE      = $20           ; enemies made in a margin sleep there
OPT_TINT        = $40           ; the sleeping enemies in grey
OPT_ATTACKS_4_3 = $80           ; the players' shots kept to the original screen (bit 7: the
                                ; settings test it with BPL)
OPT2_EDGE       = $01           ; (bit 8) the soldiers run in from the wide view's edges
OPT2_RESERVE    = $02           ; (bit 9) extra slots for the margins' enemies (the reserve)

MAX_MARGIN      = 248           ; the most the extension shows (the background past the 128
                                ; pixels the game's nametables hold is the core's decoder's)
MAX_ENEMIES     = 128           ; the most the enemies live in: the game's background lookups
                                ; hold the level that far from the screen (its nametables)
RESERVE_FREE    = 2             ; the slots an enemy made in a margin leaves free
LENT_SLOT       = $0F           ; the slot the reserve lends
OVERCLOCK_LINES = 64
NO_SLOWDOWN_LINES = 255

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites)
WV_MOBJ         = EXT + $201    ; the margin the enemies live in (0: the original's edges)
WV_MEDGE        = EXT + $202    ; how far past the edges the soldiers come from
WV_FREEZE_ON    = EXT + $203    ; non-zero: the list's enemies made in a margin sleep
WV_TINT_ON      = EXT + $204    ; 1: the sleeping enemies in grey
WV_CTX          = EXT + $205    ; the background lookups' place: 0 the game's, 1 an enemy's, 2 a
                                ; soldier coming in
WV_CTXE         = EXT + $206    ; 1 while the enemies live in the margins
WV_T0           = EXT + $207    ; scratch
WV_T1           = EXT + $208
WV_T2           = EXT + $209
WV_X            = EXT + $20A    ; X kept
WV_Y            = EXT + $20B    ; Y kept
WV_A            = EXT + $20C    ; A kept
WV_OL           = EXT + $20D    ; the 16-bit screen x of the object being drawn
WV_OH           = EXT + $20E
WV_TINT         = EXT + $20F    ; 1: its sprites in grey
WV_P2           = EXT + $210    ; the second page's next entry (4 n)
WV_D            = EXT + $211    ; the spawn read's lead on the scroll, in pixels
WV_VP           = EXT + $212    ; the spawn read's place: pixel and screen
WV_VS           = EXT + $213
WV_V82          = EXT + $214    ; its place in that screen's list (the game's $82)
WV_GENL         = EXT + $215    ; the soldier generator's x being tried, 16-bit
WV_GENH         = EXT + $216
WV_7BL          = EXT + $217    ; the soldier generator's x found ($7B), 16-bit
WV_7BH          = EXT + $218
WV_RESERVE_ON   = EXT + $219    ; non-zero: the reserve (margin_reserve)
WV_MSHOT        = EXT + $21A    ; the margin the players' shots live in (0: kept to 4:3)
WV_SHOTS_OUT    = EXT + $21B    ; non-zero: a shot is outside the original screen this frame
WV_TRANS        = EXT + $21C    ; non-zero: an enemy's touch by the shots, moved to x 128
WV_TL           = EXT + $21D    ; that move (128 - the enemy's x), 16-bit
WV_TH           = EXT + $21E
WV_NEWN         = EXT + $21F    ; the enemies made during that touch: their count
WV_NEW          = EXT + $220    ; + n: their slots (8 at most)
WV_LASTS        = EXT + $228    ; the screen the scroll stops at, 0 its pixel: the level's last
WV_MAGIC        = EXT + $229    ; MAGIC once the tables below are set up (a state made without
                                ; the hack has them at 0)
MAGIC           = $C5
WV_RSANY        = EXT + $22A    ; non-zero: the reserve holds an entry
WV_RN           = EXT + $22B    ; the reserve's entry at hand
WV_RSLOT        = EXT + $22C    ; the slot it runs in
WV_RY           = EXT + $22D    ; Y kept
WV_RMODE        = EXT + $22E    ; non-zero: the list's entries at hand may go to the reserve
WV_WOKE         = EXT + $22F    ; non-zero: the enemy run now just woke from a deep sleep
RS_USED         = EXT + $240    ; the reserve: 16 entries, non-zero in use
RS_F            = EXT + $800    ; + 16 k + n: field k of entry n (the slot's 24 bytes, then PL, PH, DORM)
KEEP            = EXT + $9C0    ; slot 15's fields while lent

PL              = EXT + $500    ; + slot: an enemy's 16-bit screen x
PH              = EXT + $510
DORM            = EXT + $520    ; + slot: non-zero while it sleeps in a margin
BL              = EXT + $530    ; + shot: a player's shot's 16-bit screen x
BH              = EXT + $540
OBJ2H           = EXT + $550    ; + n: the high byte of the x of object 2 + n (the shots drawn)
SHOT_SAVE       = EXT + $560    ; + shot: its x kept while an enemy's touch is moved

; The game.
OAM             = $0200
OBJ_X           = $0334         ; + object (0-1 the players, 2-9 their shots, 10-25 the enemies)
ENEMY_ROUTINE   = $04B8         ; + slot: 0 free, else the step of its routine
ENEMY_SPRITE    = $030A
ENEMY_Y         = $0324
ENEMY_X         = $033E
ENEMY_TYPE      = $0528
ENEMY_ATTR      = $05A8
ENEMY_FLAGS     = $0598
SHOT_TYPE       = $0388         ; + shot (16): 0 free
SHOT_X          = $03C8
SPRITE_LEFT     = $07           ; the console's sprites left to place, minus 1 ($FF: full)
OBJ_INDEX       = $05           ; the drawing loop's object
OAM_NEXT        = $04           ; its next OAM entry
SLOT            = $83           ; the enemy loop's slot
LEVEL           = $30           ; the level (0 the first)
SCROLL_STEP     = $68           ; the scroll of this frame
SCREEN          = $64           ; the camera: screen and pixel
SCREEN_X        = $65
STOP_SCREEN     = $58           ; the screen past which the scroll slides to the boss's and stops
                                ; ($FF once it did)
INDOOR          = $40           ; non-zero: a base level
VERTICAL        = $41           ; non-zero: the waterfall
GAME_STATE      = $18           ; 5 in a game
LEVEL_STATE     = $2C           ; 4 in play
BG_X            = $13           ; the background lookup's x and its nametable flip
BG_FLIP         = $10

; The game's routines (-D EUROPE: Probotector (Europe), the same code with its fixed bank's
; routines 3 or 5 bytes further and bank 2's $25 bytes nearer, tools/build.py).
STATE_MACHINE   = $C23B         ; the frame's logic
BANK            = $C139         ; maps bank Y
DRAW_NEXT       = $AEB3         ; bank 1: the drawing loop's next object
DRAW_FILL       = $AED5         ; bank 1: the console's sprites left hidden
DRAW_OBJECT     = $AEE3         ; bank 1: an object's sprites, A its sprite
.ifdef EUROPE
ENEMY_HOOK      = $E627
DISPATCH        = $E65C
TOUCH_PLAYERS   = $E1DC
TOUCH_SHOTS     = $E348
REMOVE_ENEMY    = $E80C
FREE_SLOT       = $EDD3
SOLDIER_SLOT    = $EDDE
INIT_ENEMY      = $EE4C
LEVEL_SCROLL_INIT = $DBA0
SPAWN_NEXT      = $B41A
SPAWN_TABLE     = $B622
SPAWN_GROUND    = $B603
.else
ENEMY_HOOK      = $E624         ; the enemy loop, where the group "enemies" puts its JMP
DISPATCH        = $E659         ; an enemy's routine, X its slot, $04 its step x 2
TOUCH_PLAYERS   = $E1D9         ; the enemy against the players
TOUCH_SHOTS     = $E345         ; the enemy against the players' shots
REMOVE_ENEMY    = $E809
FREE_SLOT       = $EDCE         ; X a free slot (Z set), else -1
SOLDIER_SLOT    = $EDD9         ; X a soldier's slot to take, else 0
INIT_ENEMY      = $EE47         ; the enemy of slot X made (its type set), Y kept
LEVEL_SCROLL_INIT = $DB9D
SPAWN_NEXT      = $B43F         ; bank 2: the list's entry read (CMP #$FF)
SPAWN_TABLE     = $B647         ; bank 2: the soldiers' x
SPAWN_GROUND    = $B628         ; bank 2: the ground looked for at $09
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The frame's logic ($C09D, in place of JSR $C23B): the extension's settings first.
wide_frame:
    JSR     wide_settings
    JMP     STATE_MACHINE

; The extension's settings: the margin, the extents, the layout, the overclock and the options;
; the tables set up the first time (power-on, or a state made without the hack): every enemy and
; shot on the original screen, awake, the list read from the game's place.
wide_settings:
    LDA     WV_MAGIC
    CMP     #MAGIC
    BEQ     @set
    LDX     #$0F
@clear:
    LDA     #$80
    STA     PL,x
    STA     BL,x
    LDA     #$00
    STA     PH,x
    STA     BH,x
    STA     DORM,x
    DEX
    BPL     @clear
    LDA     SCREEN
    STA     WV_VS
    LDA     $82
    STA     WV_V82
    LDA     #$FF
    STA     WV_LASTS
    LDA     #MAGIC
    STA     WV_MAGIC
@set:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN + 1
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    AND     #$F8
    STA     WV_M
    STA     WIDE_REQ
    LDA     #$00
    STA     WV_MOBJ
    STA     WV_MEDGE
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     GAME_STATE                  ; a horizontal level being played: the margins are the
    CMP     #$05                        ; level, else nothing (the backdrop)
    BNE     @options
    LDA     INDOOR
    ORA     VERTICAL
    BNE     @options
    LDA     STOP_SCREEN                 ; the scroll's end, kept once the game forgets it
    BMI     @end
    CLC
    ADC     #$01
    STA     WV_LASTS
@end:
    SEC                                 ; right of the level's end: nothing
    LDA     #$00
    SBC     SCREEN_X
    STA     WV_T0
    LDA     WV_LASTS
    SBC     SCREEN
    BMI     @left_start
    BNE     @right_full
    LDA     WV_T0
    CMP     WV_M
    BCC     @right_set
@right_full:
    LDA     WV_M
@right_set:
    STA     WIDE_RIGHT
@left_start:
    LDA     SCREEN                      ; left of the level's start: nothing
    BNE     @left
    LDA     SCREEN_X
    CMP     WV_M
    BCC     @left_set
@left:
    LDA     WV_M
@left_set:
    STA     WIDE_LEFT
    LDA     WIDE_OPTIONS                ; the enemies in the margins
    AND     #OPT_ENEMIES
    BEQ     @options
    LDA     ENEMY_HOOK                  ; and the group "enemies" applied (its loop's JMP
    CMP     #$4C                        ; there: a ROM whose code differs takes the sprites only)
    BNE     @options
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
    LDA     WV_MOBJ                     ; the players' shots in the margins, unless kept to 4:3
    LDY     WIDE_OPTIONS
    BPL     @shots
    LDA     #$00
@shots:
    STA     WV_MSHOT
    LDA     WV_MOBJ
    BEQ     @ctx
    LDA     #$01
@ctx:
    STA     WV_CTXE
    LDA     WIDE_OPTIONS
    AND     #OPT_FREEZE
    STA     WV_FREEZE_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_RESERVE
    STA     WV_RESERVE_ON
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    BEQ     @tint
    LDA     #$01
@tint:
    STA     WV_TINT_ON
    LDA     #$06                        ; sprites free of the extents, second sprite page
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS
    AND     #OPT_NO_SLOWDOWN
    BEQ     @normal
    LDA     #NO_SLOWDOWN_LINES
    BNE     @overclock
@normal:
    LDA     #OVERCLOCK_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    RTS

; ---------------------------------------------------------------------------- ;
; An enemy's 16-bit screen x (slot X): the nearest value to PH:PL whose low byte is the game's x;
; with the enemies kept to the original screen, the game's x itself. A is the low byte.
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
    JMP     @store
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
    LDA     #$00
    STA     PH,x
    LDA     ENEMY_X,x
    STA     PL,x
    RTS

wide_unwrap_any = wide_unwrap

; Whether enemy X is past the wide view's edges: C set when it is (x < 8 - M or x >= 256 + M).
wide_out:
    LDA     PH,x
    BEQ     @in
    BMI     @left
    CMP     #$01
    BNE     @out
    LDA     PL,x
    CMP     WV_MOBJ
    BCS     @out
@in:
    CLC
    RTS
@left:
    CMP     #$FF
    BNE     @out
    LDA     PL,x
    CLC
    ADC     WV_MOBJ
    BCC     @out
    CMP     #$08
    BCS     @in
@out:
    SEC
    RTS

; The common movers' test of an enemy's x ($E84D, $E872, $E8C2, in place of CMP #$08 / BCC
; remove): removed past the wide view's edges instead of past x 8 (and 256, which the game's x
; wraps to 0-7). A the game's x, kept; C set when it stays, as the game's test leaves it.
wide_xcheck:
    STA     WV_A
    LDA     WV_MOBJ
    BNE     @wide
    LDA     WV_A
    CMP     #$08
    BCC     @remove
    RTS
@wide:
    JSR     wide_unwrap
    JSR     wide_out
    BCS     @remove
    LDA     WV_A
    SEC
    RTS
@remove:
    PLA                                 ; the mover's caller: the enemy removed, as the game's
    PLA                                 ; JMP $E809
    JMP     REMOVE_ENEMY

; ---------------------------------------------------------------------------- ;
; The enemy loop ($E624, in place of LDX #$0F / LDA $04B8,X; the game's $E626-$E658 done here):
; each enemy's frame, or its sleep in a margin, then its touch, only on the original screen.
wide_enemies:
    LDX     #$0F
@loop:
    LDA     ENEMY_ROUTINE,x
    BEQ     @next
    STX     SLOT
    JSR     wide_enemy
@next:
    DEX
    BPL     @loop
    LDA     WV_RSANY                    ; the reserve's turns (nothing while it is empty)
    BEQ     @done
    JMP     reserve_turns
@done:
    RTS

; One enemy's frame, X its slot.
wide_enemy:
    JSR     wide_unwrap
    LDA     DORM,x
    BEQ     @awake
    CMP     #$02                        ; (2: not even its first frame)
    BEQ     :+
    LDA     ENEMY_ROUTINE,x             ; its first frame runs (it sets the enemy up)
    CMP     #$02
    BCC     @awake
:
    LDA     PH,x
    BNE     @asleep
    LDA     DORM,x                      ; 2: awake at x 240, where the game's list makes it
    CMP     #$02
    BNE     @wake0
    LDA     PL,x
    CMP     #$F1
    BCC     @wake0
@asleep:
    SEC                                 ; asleep: moved by the scroll only
    LDA     PL,x
    SBC     SCROLL_STEP
    STA     PL,x
    STA     ENEMY_X,x
    LDA     PH,x
    SBC     #$00
    STA     PH,x
    JSR     wide_out
    BCC     @done
    JMP     REMOVE_ENEMY
@wake0:
    LDA     #$00
    STA     DORM,x
    LDA     #$01                        ; (its first step's place taken as it is, below)
    STA     WV_WOKE
@awake:
    LDA     WV_CTXE
    STA     WV_CTX
    LDA     ENEMY_ROUTINE,x
    ASL     A
    STA     $04
    JSR     DISPATCH
    LDA     #$00
    STA     WV_CTX
    LDA     WV_WOKE                     ; just woken on the screen: its first step puts it
    BEQ     :+                          ; there, wherever (a capsule at x 16, behind the
    LDA     #$00                        ; players): its place taken as it is, not as a move
    STA     WV_WOKE
    STA     PH,x
    LDA     ENEMY_X,x
    STA     PL,x
:   JSR     wide_unwrap
    LDA     ENEMY_SPRITE,x
    BEQ     @done
    LDA     PH,x                        ; outside the original screen: no touch, but by the
    BEQ     @screen                     ; shots that fly there
    LDA     WV_MSHOT
    BEQ     @done
    LDA     ENEMY_FLAGS,x
    BMI     @done
    JMP     wide_touch_shots
@done:
    RTS
@screen:
    LDA     INDOOR
    LSR     A
    BCC     @outdoor
    LDA     ENEMY_Y,x
    CMP     #$9C
    BCC     @shots
@outdoor:
    LDA     ENEMY_FLAGS,x
    LSR     A
    BCS     @shots
    JSR     TOUCH_PLAYERS
@shots:
    LDA     ENEMY_FLAGS,x
    BMI     @done
    LDA     WV_SHOTS_OUT                ; a shot in a margin: the test moved to the enemy
    BNE     @moved
    JMP     TOUCH_SHOTS
@moved:
    JMP     wide_touch_shots

; A new enemy ($EE47, in place of LDA #$01 / STA $04B8,X): awake, at its maker's place (an enemy's
; frame making it) or on the original screen. A = 1 on return, Y kept.
wide_new:
    LDA     #$00
    STA     DORM,x
    LDA     WV_TRANS                    ; made during a moved touch: put right after it
    BEQ     @ctx
    STY     WV_Y
    LDY     WV_NEWN
    CPY     #$08
    BCS     @full
    TXA
    STA     WV_NEW,y
    INC     WV_NEWN
@full:
    LDY     WV_Y
@ctx:
    LDA     WV_CTX
    CMP     #$01
    BNE     @plain
    STY     WV_Y
    LDY     SLOT
    LDA     PL,y
    STA     PL,x
    LDA     PH,y
    STA     PH,x
    LDY     WV_Y
    JMP     @done
@plain:
    LDA     #$80
    STA     PL,x
    LDA     #$00
    STA     PH,x
@done:
    LDA     #$01
    STA     ENEMY_ROUTINE,x
    RTS

; ---------------------------------------------------------------------------- ;
; The level's list (bank 2 $B43B, in place of LDY $82 / LDA ($0A),Y; outdoor levels): the
; horizontal levels' list read from its own place, as far ahead of the scroll as the margin (the
; boss's screen the farthest), the game's way; the waterfall's as the game reads it. $08:$09 the
; level's screens table.
wide_spawn:
    LDA     VERTICAL
    BEQ     @horizontal
    LDY     $82
    LDA     ($0A),y
    JMP     SPAWN_NEXT
@horizontal:
    SEC                                 ; the lead: the margin, at most to the scroll's end
    LDA     #$00
    SBC     SCREEN_X
    STA     WV_T0
    LDA     WV_LASTS
    SBC     SCREEN
    BMI     @behind
    BNE     @full
    LDA     WV_T0
    CMP     WV_MOBJ
    BCC     @lead
@full:
    LDA     WV_MOBJ
    JMP     @lead
@behind:
    LDA     #$00
@lead:
    STA     WV_D
    CLC                                 ; the place read
    ADC     SCREEN_X
    STA     WV_VP
    LDA     SCREEN
    ADC     #$00
    CMP     WV_VS
    BEQ     @screen
    STA     WV_VS                       ; a new screen: its list from the start
    LDA     #$00
    STA     WV_V82
@screen:
    LDA     WV_VS
    ASL     A
    TAY
    LDA     ($08),y
    STA     $0A
    INY
    LDA     ($08),y
    STA     $0B
    LDY     WV_V82
    LDA     ($0A),y
    CMP     #$FF
    BEQ     @end
    STA     $0F
    AND     #$FE
    SEC
    SBC     WV_VP
    BEQ     @at
    BCC     @past
@end:
    RTS
@past:
    EOR     #$FF
    ADC     #$01
@at:
    STA     $0E                         ; how far the place read is past the entry's
    INY
    LDA     ($0A),y
    TAX
    AND     #$3F
    STA     $08
    TXA
    ROL     A
    ROL     A
    ROL     A
    AND     #$03
    STA     $09
    LDA     #$00                        ; made in a margin (lead - distance past >= 16): only
    STA     WV_RMODE                    ; with slots left free for the game's own, else it waits
    LDA     WV_D                        ; or, with margin_reserve, the rest goes to the reserve
    SEC
    SBC     $0E
    BCC     @one
    CMP     #$10
    BCC     @one
    LDA     #$00                        ; the free slots
    STA     WV_T2
    LDX     #$0F
@count:
    LDA     ENEMY_ROUTINE,x
    BNE     @taken
    INC     WV_T2
@taken:
    DEX
    BPL     @count
.ifdef FEW_SLOTS
    LDA     WV_T2                       ; (a test build: 8 slots for the reserve's choice)
    SEC
    SBC     #$08
    BCS     :+
    LDA     #$00
:   STA     WV_T2
.endif
    LDA     WV_RESERVE_ON
    BNE     @reserve_room
    LDA     $09                         ; those it takes, and those it leaves free
    CLC
    ADC     #1 + RESERVE_FREE
    CMP     WV_T2
    BEQ     @one
    BCC     @one
    RTS
@reserve_room:
    JSR     reserve_free                ; the slots past the two kept, and the reserve's room
    LDA     WV_T2
    SEC
    SBC     #RESERVE_FREE
    BCS     :+
    LDA     #$00
:   CLC
    ADC     WV_T1
    CMP     $09
    BEQ     @wait
    BCC     @wait
    INC     WV_RMODE
    JMP     @one
@wait:
    RTS
@one:
    INY
    LDA     ($0A),y
    STA     $0C
    LDA     WV_RMODE                    ; the reserve's turn: two slots left free
    BEQ     @slot
    LDA     WV_T2
    CMP     #RESERVE_FREE + 1
    BCC     @to_reserve
    DEC     WV_T2
@slot:
    JSR     FREE_SLOT
    BEQ     @found
    LDA     $0F
    LSR     A
    BCC     @skip
    JSR     SOLDIER_SLOT
@found:
    JSR     wide_make
@skip:
    DEC     $09
    BPL     @one
    INY
    STY     WV_V82
@rts:
    RTS
@to_reserve:
    JSR     keep_save
    LDX     #LENT_SLOT
    JSR     wide_make
    JSR     reserve_take
    JMP     @skip

; The list's entry made in slot X ($08 its type, $0C its y and attributes, $0E its distance past,
; WV_D the lead). Y kept.
wide_make:
    LDA     $08
    STA     ENEMY_TYPE,x
    JSR     INIT_ENEMY
    LDA     $0C
    AND     #$0F
    STA     ENEMY_ATTR,x
    LDA     $0C
    AND     #$F0
    STA     ENEMY_Y,x
    SEC                                 ; x = 240 - the distance past + the lead, 16-bit
    LDA     #$F0
    SBC     $0E
    STA     WV_T0
    LDA     #$00
    SBC     #$00
    STA     WV_T1
    CLC
    LDA     WV_T0
    ADC     WV_D
    STA     ENEMY_X,x
    STA     PL,x
    LDA     WV_T1
    ADC     #$00
    STA     PH,x
    BEQ     @rts                        ; in a margin: asleep, with the option
    LDA     WV_FREEZE_ON
    STA     DORM,x
    ; Whatever the options, and its first frame not run either (DORM 2): the weapon boxes (type
    ; 2) and the first level's bridge (type $12). Both decide from their 8-bit x, which in the
    ; right margin is a screen's x: the box opened and closed there and took itself off at x 24
    ; as if leaving the screen on the left, 279 pixels right of it, never reaching the players;
    ; the bridge's first step (bank 0 $8C5C) blows it up once a player is within 24 pixels
    ; ($8C5F), at once beside them (the owner's movies mv2, mv6, 2026-12-30).
    LDA     ENEMY_TYPE,x
    CMP     #$02
    BEQ     @deep
    CMP     #$03                        ; the flying capsules: their first step puts them at the
    BEQ     @deep                       ; screen's left edge (x 16, behind the players), which a
                                        ; 16-bit x from the margin made 272, ahead of them
    CMP     #$04                        ; the rotating guns and the red turrets, set in the
    BEQ     @deep                       ; background as the boxes are: the gun opened in the
    CMP     #$07                        ; margin and took itself off at its low byte's 23 there
    BEQ     @deep                       ; (the owner's movie mv9)
    CMP     #$12
    BNE     @rts
    LDA     LEVEL
    BNE     @rts
@deep:
    LDA     #$02
    STA     DORM,x
@rts:
    RTS

; An enemy's write to the background ($C7F5, Europe $C7F4, in place of LDA $FF / AND #$01, in the
; super-tile writer $C536 that $C193 and $C1A6 call with the screen x of 8 bits): the nametable
; is the scroll's, flipped when x + the scroll carries; an enemy in a margin (its 16-bit x's high
; byte 1 or $FF) is 256 pixels further, one more flip, so its tiles go to its own place in the
; ring of two nametables (the decoder shows them there) rather than 256 pixels across, on the
; screen (the first level's bridge blown up in the right margin dug a hole in the ground under
; the players, the owner's movie mv2). The carry of x + the scroll kept for the game's BCC.
wide_ntflip:
    PHP
    LDA     WV_CTX                      ; an enemy's routine, in a margin
    CMP     #$01
    BNE     @game
    LDY     SLOT
    LDA     PH,y
    LSR     A
    LDA     $FF
    AND     #$01
    BCC     @done
    EOR     #$01
@done:
    PLP
    RTS
@game:
    LDA     $FF
    AND     #$01
    PLP
    RTS

; A level starts ($CE75, in place of JSR $DB9D): the list's read from its first screen.
wide_level:
    JSR     reserve_clear
    LDA     #$00
    STA     WV_VS
    STA     WV_V82
    LDA     #$FF
    STA     WV_LASTS
    JMP     LEVEL_SCROLL_INIT

; ---------------------------------------------------------------------------- ;
; The soldiers that run in from the screen's edges (bank 2 $B523, called from $CF00 in place of
; JSR $C1E1): their ground looked for and their x at the wide view's edges.
wide_gen_call:
    LDA     WV_CTXE
    BEQ     @call
    LDA     #$02
@call:
    STA     WV_CTX
    JSR     $C1E1
    LDA     #$00
    STA     WV_CTX
    RTS

; The x tried (bank 2 $B60D, in place of LDA $B647,Y; the game's $B60D-$B627 done here, then
; $B628): 10 or 250 (252 the first soldiers of the first level), past the edges by the margin.
wide_gen_pick:
    LDA     SPAWN_TABLE,y
    LDY     $31
    BNE     @set
    LDY     $30
    BNE     @set
    PHA
    LDA     $0196
    CMP     #$1E
    BCS     @keep
    PLA
    LDA     #$FC
    BNE     @set
@keep:
    PLA
@set:
    STA     WV_GENL
    LDA     #$00
    STA     WV_GENH
    LDA     WV_MEDGE
    BEQ     @done
    LDA     WV_GENL
    BMI     @right
    SEC                                 ; left: x - M
    SBC     WV_MEDGE
    STA     WV_GENL
    LDA     #$FF
    STA     WV_GENH
    BNE     @done
@right:
    CLC                                 ; right: x + M
    ADC     WV_MEDGE
    STA     WV_GENL
    LDA     #$01
    STA     WV_GENH
@done:
    LDA     WV_GENL
    STA     $09
    JMP     SPAWN_GROUND

; The x found (bank 2 $B632, in place of LDA $09 / STA $7B).
wide_gen_found:
    LDA     WV_GENL
    STA     WV_7BL
    LDA     WV_GENH
    STA     WV_7BH
    LDA     $09
    STA     $7B
    RTS

; Which edge (bank 2 $B735, in place of LDA $7B / CMP #$80 / RTS): A = $7B, C set on the right.
wide_gen_side:
    LDA     WV_7BH
    BEQ     @screen
    BMI     @left
    LDA     $7B
    SEC
    RTS
@left:
    LDA     $7B
    CLC
    RTS
@screen:
    LDA     $7B
    CMP     #$80
    RTS

; The soldier's x (bank 2 $B725 and $B784, in place of STA $033E,X): its 16-bit x the one found.
; Flags kept.
wide_gen_place:
    PHP
    STA     ENEMY_X,x
    PHA
    LDA     WV_7BL
    STA     PL,x
    LDA     WV_7BH
    STA     PH,x
    PLA
    PLP
    RTS

; ---------------------------------------------------------------------------- ;
; A look at the background ($E0BD, in place of LDA #$00 / STA $10; both entries, $E0BB and
; $E0BD, set $13 before it): x the screen x in $13; in an enemy's frame, or for a soldier coming
; in, the x nearest to its own 16-bit x, the ring of two nametables read on the side it falls on.
; Z set on return (the game's BEQ next).
wide_bg:
    LDA     #$00
    STA     BG_FLIP
    LDA     WV_CTX
    BEQ     @done
    STX     WV_X
    CMP     #$01
    BNE     @other
    LDX     SLOT
    LDA     PL,x
    STA     WV_T0
    LDA     PH,x
    JMP     @centre
@other:
    CMP     #$03
    BNE     @soldier
    LDA     BL,x                        ; a shot: X its slot
    STA     WV_T0
    LDA     BH,x
    JMP     @centre
@soldier:
    LDA     $79                         ; looking for a place, or making the soldier there
    CMP     #$02
    BEQ     @found
    LDA     WV_GENL
    STA     WV_T0
    LDA     WV_GENH
    JMP     @centre
@found:
    LDA     WV_7BL
    STA     WV_T0
    LDA     WV_7BH
@centre:
    STA     WV_T1
    LDA     BG_X                        ; the nearest x: its high byte
    SEC
    SBC     WV_T0
    BMI     @below
    LDA     BG_X
    CMP     WV_T0
    LDA     WV_T1
    BCS     @flip
    CLC
    ADC     #$01
    JMP     @flip
@below:
    LDA     BG_X
    CMP     WV_T0
    LDA     WV_T1
    BCC     @flip
    SEC
    SBC     #$01
@flip:
    AND     #$01
    STA     BG_FLIP
    LDX     WV_X
@done:
    LDA     #$00
    RTS

; ---------------------------------------------------------------------------- ;
; The players' shots: their 16-bit screen x as the enemies' (BL/BH), with the option
; contra_attacks_4_3 off; else the game's x.
wide_shot_unwrap:
    LDA     WV_MSHOT
    BEQ     @plain
    LDA     SHOT_X,x
    SEC
    SBC     BL,x
    BEQ     @done
    BMI     @left
    LDA     SHOT_X,x
    CMP     BL,x
    BCS     @store
    INC     BH,x
    JMP     @store
@left:
    LDA     SHOT_X,x
    CMP     BL,x
    BCC     @store
    DEC     BH,x
@store:
    LDA     SHOT_X,x
    STA     BL,x
@done:
    RTS
@plain:
    LDA     #$00
    STA     BH,x
    LDA     SHOT_X,x
    STA     BL,x
    RTS

; The shots' frame ($D388, in place of JSR $C1B9): their background lookups from their 16-bit x,
; then each one's x brought up to date (a free one back on the screen) and whether one is in a
; margin.
wide_shots:
    LDA     WV_MSHOT
    BEQ     @call
    LDA     #$03
@call:
    STA     WV_CTX
    JSR     $C1B9
    LDA     #$00
    STA     WV_CTX
    STA     WV_SHOTS_OUT
    LDX     #$0F
@shot:
    LDA     SHOT_TYPE,x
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

; A shot's removal test (bank 6 $BBD2, in place of LDA $03C8,X / CMP #5 / BCC / CMP #$FB / BCS):
; C set when it goes, past the wide view's edges instead of 5 and 251.
wide_shot_x:
    LDA     WV_MSHOT
    BNE     @wide
    LDA     SHOT_X,x
    CMP     #$05
    BCC     @out
    CMP     #$FB
    RTS
@wide:
    JSR     wide_shot_unwrap
    LDA     BH,x
    BEQ     @in
    BMI     @left
    CMP     #$01                        ; right: x - 256 < M - 5
    BNE     @out
    LDA     BL,x
    CLC
    ADC     #$05
    BCS     @out
    CMP     WV_MSHOT
    BCC     @in
@out:
    SEC
    RTS
@left:
    CMP     #$FF                        ; left: x + M >= 5
    BNE     @out
    LDA     BL,x
    CLC
    ADC     WV_MSHOT
    BCC     @out
    CMP     #$05
    BCC     @out
@in:
    CLC
    RTS

; The shots drawn ($D3AA, in place of LDA $03C8,X / STA $0336,Y): the high byte of their x kept
; for the drawing (object 2 + Y).
wide_shot_copy:
    LDA     BH,x
    STA     OBJ2H,y
    LDA     SHOT_X,x
    STA     OBJ_X + 2,y
    RTS

; An enemy's touch by the shots (the game's $E345) for an enemy or shots in the margins: the
; enemy moved to x 128 and each shot by as much (one farther than 127 pixels put at a distance of
; 128, which the game's test refuses), the game's test run, their x put back; what the touch
; makes (an explosion, an item) moved back too.
wide_touch_shots:
    SEC                                 ; the move: 128 - the enemy's x
    LDA     #$80
    SBC     PL,x
    STA     WV_TL
    LDA     #$00
    SBC     PH,x
    STA     WV_TH
    LDA     #$80
    STA     ENEMY_X,x
    STX     WV_X
    LDY     #$0F
@shot:
    LDA     SHOT_X,y
    STA     SHOT_SAVE,y
    CLC                                 ; the shot's x moved: 16-bit, then within 0-255
    LDA     BL,y
    ADC     WV_TL
    STA     WV_T0
    LDA     BH,y
    ADC     WV_TH
    BEQ     @near
    LDA     #$00                        ; out of reach
    STA     WV_T0
@near:
    LDA     WV_T0
    STA     SHOT_X,y
    DEY
    BPL     @shot
    LDA     #$00
    STA     WV_NEWN
    LDA     #$01
    STA     WV_TRANS
    JSR     TOUCH_SHOTS
    LDA     #$00
    STA     WV_TRANS
    LDX     WV_X
    LDY     #$0F
@back:
    LDA     SHOT_SAVE,y
    STA     SHOT_X,y
    DEY
    BPL     @back
    LDA     PL,x
    STA     ENEMY_X,x
@made:
    LDY     WV_NEWN                     ; what the touch made: from x 128 back to the enemy's
    BEQ     @done
    DEY
    STY     WV_NEWN
    LDA     WV_NEW,y
    TAX
    LDA     #$80                        ; its x near 128, then moved back
    STA     PL,x
    LDA     #$00
    STA     PH,x
    JSR     wide_unwrap_any
    SEC
    LDA     PL,x
    SBC     WV_TL
    STA     PL,x
    STA     ENEMY_X,x
    LDA     PH,x
    SBC     WV_TH
    STA     PH,x
    LDX     WV_X
    JMP     @made
@done:
    LDX     WV_X
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, option bit 9): 16 enemies more, kept in the extension's RAM (RS_F)
; for the list's enemies made in a margin while fewer than three slots are free (two kept for the
; game's own). Such an enemy is made in slot 15 lent (the game's own object there kept aside and put
; back) and moved to the reserve. Each frame, after the enemy loop, an entry runs as the loop runs a
; slot (wide_enemy): in a free slot, where it stays, the game's from then on, once on the original
; screen; or, none free, in slot 15 lent. The drawing loop draws the reserve's entries after the
; game's objects (as object 25, slot 15's sprite fields lent). Emptied when a level starts. With
; margin_reserve off, a margin of 0 or margin_enemies off, nothing of it runs.

; Slot 15's fields kept aside (KEEP), and put back.
keep_save:
    LDA     $030A + LENT_SLOT
    STA     KEEP + 0
    LDA     ENEMY_Y + LENT_SLOT
    STA     KEEP + 1
    LDA     ENEMY_X + LENT_SLOT
    STA     KEEP + 2
    LDA     $0358 + LENT_SLOT
    STA     KEEP + 3
    LDA     ENEMY_ROUTINE + LENT_SLOT
    STA     KEEP + 4
    LDA     $04C8 + LENT_SLOT
    STA     KEEP + 5
    LDA     $04D8 + LENT_SLOT
    STA     KEEP + 6
    LDA     $04E8 + LENT_SLOT
    STA     KEEP + 7
    LDA     $04F8 + LENT_SLOT
    STA     KEEP + 8
    LDA     $0508 + LENT_SLOT
    STA     KEEP + 9
    LDA     $0518 + LENT_SLOT
    STA     KEEP + 10
    LDA     ENEMY_TYPE + LENT_SLOT
    STA     KEEP + 11
    LDA     $0538 + LENT_SLOT
    STA     KEEP + 12
    LDA     $0548 + LENT_SLOT
    STA     KEEP + 13
    LDA     $0558 + LENT_SLOT
    STA     KEEP + 14
    LDA     $0568 + LENT_SLOT
    STA     KEEP + 15
    LDA     $0578 + LENT_SLOT
    STA     KEEP + 16
    LDA     $0588 + LENT_SLOT
    STA     KEEP + 17
    LDA     ENEMY_FLAGS + LENT_SLOT
    STA     KEEP + 18
    LDA     ENEMY_ATTR + LENT_SLOT
    STA     KEEP + 19
    LDA     $05B8 + LENT_SLOT
    STA     KEEP + 20
    LDA     $05C8 + LENT_SLOT
    STA     KEEP + 21
    LDA     $05D8 + LENT_SLOT
    STA     KEEP + 22
    LDA     $05E8 + LENT_SLOT
    STA     KEEP + 23
    LDA     PL + LENT_SLOT
    STA     KEEP + 24
    LDA     PH + LENT_SLOT
    STA     KEEP + 25
    LDA     DORM + LENT_SLOT
    STA     KEEP + 26
    RTS

keep_restore:
    LDA     KEEP + 0
    STA     $030A + LENT_SLOT
    LDA     KEEP + 1
    STA     ENEMY_Y + LENT_SLOT
    LDA     KEEP + 2
    STA     ENEMY_X + LENT_SLOT
    LDA     KEEP + 3
    STA     $0358 + LENT_SLOT
    LDA     KEEP + 4
    STA     ENEMY_ROUTINE + LENT_SLOT
    LDA     KEEP + 5
    STA     $04C8 + LENT_SLOT
    LDA     KEEP + 6
    STA     $04D8 + LENT_SLOT
    LDA     KEEP + 7
    STA     $04E8 + LENT_SLOT
    LDA     KEEP + 8
    STA     $04F8 + LENT_SLOT
    LDA     KEEP + 9
    STA     $0508 + LENT_SLOT
    LDA     KEEP + 10
    STA     $0518 + LENT_SLOT
    LDA     KEEP + 11
    STA     ENEMY_TYPE + LENT_SLOT
    LDA     KEEP + 12
    STA     $0538 + LENT_SLOT
    LDA     KEEP + 13
    STA     $0548 + LENT_SLOT
    LDA     KEEP + 14
    STA     $0558 + LENT_SLOT
    LDA     KEEP + 15
    STA     $0568 + LENT_SLOT
    LDA     KEEP + 16
    STA     $0578 + LENT_SLOT
    LDA     KEEP + 17
    STA     $0588 + LENT_SLOT
    LDA     KEEP + 18
    STA     ENEMY_FLAGS + LENT_SLOT
    LDA     KEEP + 19
    STA     ENEMY_ATTR + LENT_SLOT
    LDA     KEEP + 20
    STA     $05B8 + LENT_SLOT
    LDA     KEEP + 21
    STA     $05C8 + LENT_SLOT
    LDA     KEEP + 22
    STA     $05D8 + LENT_SLOT
    LDA     KEEP + 23
    STA     $05E8 + LENT_SLOT
    LDA     KEEP + 24
    STA     PL + LENT_SLOT
    LDA     KEEP + 25
    STA     PH + LENT_SLOT
    LDA     KEEP + 26
    STA     DORM + LENT_SLOT
    RTS

; The enemy made in slot 15 lent into a free entry of the reserve (wide_spawn made sure of one);
; slot 15's own put back. Y kept.
reserve_take:
    STY     WV_RY
    LDY     #$00
@find:
    LDA     RS_USED,y
    BEQ     @found
    INY
    CPY     #$10
    BNE     @find
    JMP     @back
@found:
    LDA     #$01
    STA     RS_USED,y
    STA     WV_RSANY
    LDX     #LENT_SLOT
    LDA     $030A,x
    STA     RS_F + 0,y
    LDA     ENEMY_Y,x
    STA     RS_F + 16,y
    LDA     ENEMY_X,x
    STA     RS_F + 32,y
    LDA     $0358,x
    STA     RS_F + 48,y
    LDA     ENEMY_ROUTINE,x
    STA     RS_F + 64,y
    LDA     $04C8,x
    STA     RS_F + 80,y
    LDA     $04D8,x
    STA     RS_F + 96,y
    LDA     $04E8,x
    STA     RS_F + 112,y
    LDA     $04F8,x
    STA     RS_F + 128,y
    LDA     $0508,x
    STA     RS_F + 144,y
    LDA     $0518,x
    STA     RS_F + 160,y
    LDA     ENEMY_TYPE,x
    STA     RS_F + 176,y
    LDA     $0538,x
    STA     RS_F + 192,y
    LDA     $0548,x
    STA     RS_F + 208,y
    LDA     $0558,x
    STA     RS_F + 224,y
    LDA     $0568,x
    STA     RS_F + 240,y
    LDA     $0578,x
    STA     RS_F + 256,y
    LDA     $0588,x
    STA     RS_F + 272,y
    LDA     ENEMY_FLAGS,x
    STA     RS_F + 288,y
    LDA     ENEMY_ATTR,x
    STA     RS_F + 304,y
    LDA     $05B8,x
    STA     RS_F + 320,y
    LDA     $05C8,x
    STA     RS_F + 336,y
    LDA     $05D8,x
    STA     RS_F + 352,y
    LDA     $05E8,x
    STA     RS_F + 368,y
    LDA     PL,x
    STA     RS_F + 384,y
    LDA     PH,x
    STA     RS_F + 400,y
    LDA     DORM,x
    STA     RS_F + 416,y
@back:
    JSR     keep_restore
    LDY     WV_RY
    RTS

; The reserve's free entries into WV_T1.
reserve_free:
    LDA     #$00
    STA     WV_T1
    LDX     #$0F
@entry:
    LDA     RS_USED,x
    BNE     @used
    INC     WV_T1
@used:
    DEX
    BPL     @entry
    RTS

reserve_clear:
    LDA     #$00
    LDX     #$0F
@entry:
    STA     RS_USED,x
    DEX
    BPL     @entry
    STA     WV_RSANY
    RTS

; The reserve's turns, after the enemy loop.
reserve_turns:
    LDA     #$00
    STA     WV_RN
@turn:
    LDX     WV_RN
    LDA     RS_USED,x
    BEQ     @next
    JSR     reserve_turn
@next:
    INC     WV_RN
    LDA     WV_RN
    CMP     #$10
    BNE     @turn
    LDA     #$00                        ; any left
    LDX     #$0F
@any:
    ORA     RS_USED,x
    DEX
    BPL     @any
    STA     WV_RSANY
    RTS

; Entry WV_RN's turn: in a free slot (staying there once on the original screen), or in slot 15
; lent.
reserve_turn:
    LDX     #$0F
@find:
.ifdef FEW_SLOTS
    CPX     #$08
    BCS     @taken
.endif
    LDA     ENEMY_ROUTINE,x
    BEQ     @free
@taken:
    DEX
    BPL     @find
    JSR     keep_save
    LDX     #LENT_SLOT
    JSR     reserve_run
    JSR     reserve_store
    JMP     keep_restore
@free:
    JSR     reserve_run
    LDX     WV_RSLOT
    LDA     ENEMY_ROUTINE,x
    BEQ     @gone
    LDA     PH,x                        ; on the original screen: the game's
    BNE     @keep
@gone:
    LDX     WV_RN
    LDA     #$00
    STA     RS_USED,x
    RTS
@keep:
    JSR     reserve_store
    LDX     WV_RSLOT
    LDA     #$00
    STA     ENEMY_ROUTINE,x
    RTS

; Entry WV_RN into slot X, then its frame as the enemy loop has it.
reserve_run:
    STX     WV_RSLOT
    LDY     WV_RN
    LDA     RS_F + 0,y
    STA     $030A,x
    LDA     RS_F + 16,y
    STA     ENEMY_Y,x
    LDA     RS_F + 32,y
    STA     ENEMY_X,x
    LDA     RS_F + 48,y
    STA     $0358,x
    LDA     RS_F + 64,y
    STA     ENEMY_ROUTINE,x
    LDA     RS_F + 80,y
    STA     $04C8,x
    LDA     RS_F + 96,y
    STA     $04D8,x
    LDA     RS_F + 112,y
    STA     $04E8,x
    LDA     RS_F + 128,y
    STA     $04F8,x
    LDA     RS_F + 144,y
    STA     $0508,x
    LDA     RS_F + 160,y
    STA     $0518,x
    LDA     RS_F + 176,y
    STA     ENEMY_TYPE,x
    LDA     RS_F + 192,y
    STA     $0538,x
    LDA     RS_F + 208,y
    STA     $0548,x
    LDA     RS_F + 224,y
    STA     $0558,x
    LDA     RS_F + 240,y
    STA     $0568,x
    LDA     RS_F + 256,y
    STA     $0578,x
    LDA     RS_F + 272,y
    STA     $0588,x
    LDA     RS_F + 288,y
    STA     ENEMY_FLAGS,x
    LDA     RS_F + 304,y
    STA     ENEMY_ATTR,x
    LDA     RS_F + 320,y
    STA     $05B8,x
    LDA     RS_F + 336,y
    STA     $05C8,x
    LDA     RS_F + 352,y
    STA     $05D8,x
    LDA     RS_F + 368,y
    STA     $05E8,x
    LDA     RS_F + 384,y
    STA     PL,x
    LDA     RS_F + 400,y
    STA     PH,x
    LDA     RS_F + 416,y
    STA     DORM,x
    STX     SLOT
    JMP     wide_enemy

; Slot WV_RSLOT back into entry WV_RN, or the entry freed when the enemy is gone.
reserve_store:
    LDX     WV_RSLOT
    LDY     WV_RN
    LDA     ENEMY_ROUTINE,x
    BNE     @alive
    STA     RS_USED,y
    RTS
@alive:
    LDA     $030A,x
    STA     RS_F + 0,y
    LDA     ENEMY_Y,x
    STA     RS_F + 16,y
    LDA     ENEMY_X,x
    STA     RS_F + 32,y
    LDA     $0358,x
    STA     RS_F + 48,y
    LDA     ENEMY_ROUTINE,x
    STA     RS_F + 64,y
    LDA     $04C8,x
    STA     RS_F + 80,y
    LDA     $04D8,x
    STA     RS_F + 96,y
    LDA     $04E8,x
    STA     RS_F + 112,y
    LDA     $04F8,x
    STA     RS_F + 128,y
    LDA     $0508,x
    STA     RS_F + 144,y
    LDA     $0518,x
    STA     RS_F + 160,y
    LDA     ENEMY_TYPE,x
    STA     RS_F + 176,y
    LDA     $0538,x
    STA     RS_F + 192,y
    LDA     $0548,x
    STA     RS_F + 208,y
    LDA     $0558,x
    STA     RS_F + 224,y
    LDA     $0568,x
    STA     RS_F + 240,y
    LDA     $0578,x
    STA     RS_F + 256,y
    LDA     $0588,x
    STA     RS_F + 272,y
    LDA     ENEMY_FLAGS,x
    STA     RS_F + 288,y
    LDA     ENEMY_ATTR,x
    STA     RS_F + 304,y
    LDA     $05B8,x
    STA     RS_F + 320,y
    LDA     $05C8,x
    STA     RS_F + 336,y
    LDA     $05D8,x
    STA     RS_F + 352,y
    LDA     $05E8,x
    STA     RS_F + 368,y
    LDA     PL,x
    STA     RS_F + 384,y
    LDA     PH,x
    STA     RS_F + 400,y
    LDA     DORM,x
    STA     RS_F + 416,y
    RTS

; The drawing loop's end: the reserve's entries drawn as object 25 (slot 15's sprite fields, its
; high byte and sleep lent), after the game's objects.
reserve_draw:
    LDA     $030A + LENT_SLOT
    STA     KEEP + 0
    LDA     ENEMY_Y + LENT_SLOT
    STA     KEEP + 1
    LDA     ENEMY_X + LENT_SLOT
    STA     KEEP + 2
    LDA     $0358 + LENT_SLOT
    STA     KEEP + 3
    LDA     PH + LENT_SLOT
    STA     KEEP + 25
    LDA     DORM + LENT_SLOT
    STA     KEEP + 26
    LDA     #$00
    STA     WV_RN
@entry:
    LDY     WV_RN
    LDA     RS_USED,y
    BEQ     @next
    LDA     RS_F + 0,y
    STA     $030A + LENT_SLOT
    LDA     RS_F + 16,y
    STA     ENEMY_Y + LENT_SLOT
    LDA     RS_F + 32,y
    STA     ENEMY_X + LENT_SLOT
    LDA     RS_F + 48,y
    STA     $0358 + LENT_SLOT
    LDA     RS_F + 400,y
    STA     PH + LENT_SLOT
    LDA     RS_F + 416,y
    STA     DORM + LENT_SLOT
    LDX     #$19
    STX     OBJ_INDEX
    LDA     $0300,x
    BEQ     @next
    LDY     $034E,x
    STY     $00
    LDY     $031A,x
    STY     $01
    JSR     wide_obj
    JSR     DRAW_OBJECT
@next:
    INC     WV_RN
    LDA     WV_RN
    CMP     #$10
    BNE     @entry
    LDA     KEEP + 0
    STA     $030A + LENT_SLOT
    LDA     KEEP + 1
    STA     ENEMY_Y + LENT_SLOT
    LDA     KEEP + 2
    STA     ENEMY_X + LENT_SLOT
    LDA     KEEP + 3
    STA     $0358 + LENT_SLOT
    LDA     KEEP + 25
    STA     PH + LENT_SLOT
    LDA     KEEP + 26
    STA     DORM + LENT_SLOT
    RTS

; ---------------------------------------------------------------------------- ;
; The sprites (bank 1). The drawing's start ($AE9D, in place of LDA $35 / CLC / ADC #$4C): every
; enemy's 16-bit x brought up to date, the second page hidden.
wide_draw_start:
    LDX     #$0F
@unwrap:
    JSR     wide_unwrap
    DEX
    BPL     @unwrap
    LDA     #$F8
    LDX     #$00
@hide:
    STA     EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE     @hide
    STX     WV_P2
    LDA     $35
    CLC
    ADC     #$4C
    RTS

; An object's x ($AEC4, in place of LDY $0334,X / STY $02; X the object, A its sprite, kept): its
; 16-bit x and its tint.
wide_obj:
    STA     WV_A
    LDY     OBJ_X,x
    STY     $02
    STY     WV_OL
    LDA     #$00
    STA     WV_OH
    STA     WV_TINT
    CPX     #$0A
    BCS     @enemy
    CPX     #$02
    BCC     @done
    LDA     OBJ2H - 2,x                 ; a shot
    STA     WV_OH
    JMP     @done
@enemy:
    STX     WV_X
    TXA
    SEC
    SBC     #$0A
    TAX
    LDA     PH,x
    STA     WV_OH
    LDA     DORM,x
    BEQ     @awake
    LDA     WV_TINT_ON
    STA     WV_TINT
@awake:
    LDX     WV_X
@done:
    LDA     WV_A
    RTS

; A sprite's y, tile and attributes ($AF5F, $AF65, $AF71, $AFA2, $AFA7, $AFAF, in place of
; STA $0200,X, STA $0201,X, STA $0202,X): to the second page once the console's 64 are placed.
wide_put0:
    STA     WV_A
    LDA     SPRITE_LEFT
    BMI     @page2
    LDA     WV_A
    STA     OAM,x
    RTS
@page2:
    STX     WV_X
    LDX     WV_P2
    LDA     WV_A
    STA     EXTRA_OAM,x
    LDX     WV_X
    RTS

wide_put1:
    STA     WV_A
    LDA     SPRITE_LEFT
    BMI     @page2
    LDA     WV_A
    STA     OAM + 1,x
    RTS
@page2:
    STX     WV_X
    LDX     WV_P2
    LDA     WV_A
    STA     EXTRA_OAM + 1,x
    LDX     WV_X
    RTS

wide_put2:
    STA     WV_A
    LDA     SPRITE_LEFT
    BMI     @page2
    LDA     WV_A
    STA     OAM + 2,x
    RTS
@page2:
    STX     WV_X
    LDX     WV_P2
    LDA     WV_A
    STA     EXTRA_OAM + 2,x
    LDX     WV_X
    RTS

; A sprite's x ($AF84, in place of BMI / ADC $02 / BCS / JSR $B025; A its signed offset from the
; object's x): placed when it shows within the wide view (the original screen with no margin),
; its high byte and tint written; X the next OAM entry.
wide_piece:
    STA     WV_T0
    CLC
    ADC     WV_OL
    STA     WV_T1
    LDA     WV_T0
    BPL     @positive
    LDA     #$FF
    BNE     @high
@positive:
    LDA     #$00
@high:
    ADC     WV_OH
    STA     WV_T2
    BEQ     @show
    BMI     @negative
    CMP     #$01
    BNE     @skip
    LDA     WV_T1
    CMP     WV_M
    BCC     @show
    BCS     @skip
@negative:
    CMP     #$FF
    BNE     @skip
    LDA     WV_T1
    CLC
    ADC     WV_M
    BCC     @skip
@show:
    LDA     SPRITE_LEFT
    BMI     @page2
    LDA     WV_T1
    STA     OAM + 3,x
    LDA     WV_T2
    BEQ     @tint
    STA     WIDE_SPRHI,x
@tint:
    LDA     WV_TINT
    BEQ     @next
    STA     WIDE_SPRHI + 1,x
@next:
    DEC     SPRITE_LEFT
    TXA
    CLC
    ADC     #$C4
    TAX
    RTS
@page2:
    STX     WV_X
    LDX     WV_P2
    LDA     WV_T1
    STA     EXTRA_OAM + 3,x
    LDA     WV_T2
    STA     EXTRA_SPRHI,x
    LDA     WV_TINT
    STA     EXTRA_SPRHI + 1,x
    TXA
    CLC
    ADC     #$04
    STA     WV_P2
    LDX     WV_X
    RTS
@skip:
    LDA     SPRITE_LEFT                 ; a second page entry written, not placed: hidden
    BPL     @rts
    STX     WV_X
    LDX     WV_P2
    LDA     #$F8
    STA     EXTRA_OAM,x
    LDX     WV_X
@rts:
    RTS

; A one-tile object ($AFB2, in place of LDA $02 / SEC / SBC #4 / BCC / JSR $B025 / STX $04): its
; sprite 4 pixels left of its x.
wide_piece_one:
    LDA     #$FC
    JSR     wide_piece
    STX     OAM_NEXT
    RTS

; The drawing loop's next object ($AECC, in place of LDY $07 / BMI / LDX $05): every object drawn,
; the console's page full or not; the console's sprites left hidden at the end.
wide_obj_next:
    LDX     OBJ_INDEX
    DEX
    BMI     @end
    JMP     DRAW_NEXT
@end:
    LDA     WV_RSANY                    ; the reserve's entries
    BEQ     @fill
    JSR     reserve_draw
@fill:
    LDY     SPRITE_LEFT
    BMI     @rts
    JMP     DRAW_FILL
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The camera reported ($C0A0, in place of LDY #$01 / JSR $C139; a component of its own): the
; scroll the next frame shows, in a horizontal level being played.
wide_smooth:
    LDA     GAME_STATE
    CMP     #$05
    BNE     @done
    LDA     LEVEL_STATE
    CMP     #$04
    BNE     @done
    LDA     INDOOR
    ORA     VERTICAL
    BNE     @done
    LDA     SCREEN_X
    STA     REPORT + 1
    LDA     SCREEN
    STA     REPORT + 2
    LDA     #$01
    STA     REPORT
@done:
    LDY     #$01
    JMP     BANK

; ---------------------------------------------------------------------------- ;
; Level select (aid, the pause's wait for Start at $D059, in place of LDA $F5 / AND #$10): Select
; in the pause ends it and the level ($3B set, as when its boss falls): the game's own end of the
; level follows, then the next level.
wide_pause:
    LDA     $F5
    AND     #$20
    BEQ     @plain
    LDA     #$01
    STA     $3B
    LDA     #$10
    RTS
@plain:
    LDA     $F5
    AND     #$10
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the Contra (USA) widescreen hack pack.

Usage: python -I tools/build.py <Contra (USA).nes or Probotector (Europe).nes> --pack <out.zxpk> [--ntsc]

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
   fantôme Zaxnes shows to instruction fetches only from power-on (the code reads no data of its
   own), the extension's registers and RAM at $3000-$3FFF (widescreen MMC5).
2. Writes the pack with Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its folder in the
   environment variable ZAXNES_TOOLS): the hooks as a 16 KiB bank and a CPU address each, with
   the game's bytes they replace, checked by Zaxnes before it applies them; the ROM keeps its
   size. The widescreen is in two groups: "core" (Base: the settings and the sprites, their 16-bit
   x and the second page) and "enemies" (Enemies in the margins, needing it: their 16-bit x, the
   list read ahead, their sleep, the soldiers at the wide edges, their removal and touch), with
   checks of the game's code the hack's code calls or repeats (CHECKS). "invincible",
   "level_select" and "smooth_scroll" are components of their own.

From Probotector (Europe), its pack (-D EUROPE), PAL; with --ntsc the same pack for the ROMs of that
code whose header says NTSC. Its code is the USA's with other addresses (its fixed bank's routines
3 or 5 bytes further from $D000, bank 2's $25 nearer from $B400, bank 6's $3F from $BB00): every
place of the USA build is moved to the European one by EUROPE_PLACES (found by the bytes around
each, the operands that are addresses left out), the replaced bytes read from that ROM.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xF6035030         # Contra (USA), data without the iNES header
EUROPE_CRC = 0xB13F00D4         # Probotector (Europe): the same code, moved; a pack of its own
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
FIXED = 7
PACK_START = 0x2000             # the pack's code: the zone fantôme
PACK_SIZE = 0x1000              # its code half ($3000-$3FFF holds the extension)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def hooks(sym):
    """The patches: (group, bank, address, original bytes, new bytes); bank 7 is the fixed one."""
    out = []

    def put(group, bank, address, original, new):
        out.append((group, bank, address, bytes.fromhex(original), bytes(new)))

    # The frame's logic: the extension's settings first.
    put('core', FIXED, 0xC09D, '20 3b c2', jsr(sym['wide_frame']))
    # The sprites (bank 1): the drawing's start, an object's 16-bit x, its sprites' bytes (the
    # second page once the console's is full), their x, the loop over every object.
    put('core', 1, 0xAE9D, 'a5 35 18 69 4c', jsr(sym['wide_draw_start']))
    put('core', 1, 0xAEC4, 'bc 34 03 84 02', jsr(sym['wide_obj']))
    put('core', 1, 0xAF5F, '9d 00 02', jsr(sym['wide_put0']))
    put('core', 1, 0xAF65, '9d 01 02', jsr(sym['wide_put1']))
    put('core', 1, 0xAF71, '9d 02 02', jsr(sym['wide_put2']))
    put('core', 1, 0xAF84, '30 0f 65 02 b0 03 20 25 b0', jsr(sym['wide_piece']))
    put('core', 1, 0xAFA2, '9d 00 02', jsr(sym['wide_put0']))
    put('core', 1, 0xAFA7, '9d 01 02', jsr(sym['wide_put1']))
    put('core', 1, 0xAFAF, '9d 02 02', jsr(sym['wide_put2']))
    put('core', 1, 0xAFB2, 'a5 02 38 e9 04 90 05 20 25 b0 86 04', jsr(sym['wide_piece_one']))
    put('core', 1, 0xAECC, 'a4 07 30 12 a6 05', jmp(sym['wide_obj_next']))
    # The enemies: their loop, a new one, the common movers' removal, the level's list read
    # ahead (bank 2) and its start, the soldiers at the wide edges (bank 2), the background
    # looked at from an enemy's 16-bit x.
    put('enemies', FIXED, 0xE624, 'a2 0f bd b8 04', jmp(sym['wide_enemies']))
    put('enemies', FIXED, 0xEE47, 'a9 01 9d b8 04', jsr(sym['wide_new']))
    put('enemies', FIXED, 0xE84D, 'c9 08 90 07', jsr(sym['wide_xcheck']))
    put('enemies', FIXED, 0xE872, 'c9 08 90 0a', jsr(sym['wide_xcheck']))
    put('enemies', FIXED, 0xE8C2, 'c9 08 90 ba', jsr(sym['wide_xcheck']))
    put('enemies', 2, 0xB43B, 'a4 82 b1 0a', jmp(sym['wide_spawn']))
    put('enemies', FIXED, 0xCE75, '20 9d db', jsr(sym['wide_level']))
    put('enemies', FIXED, 0xCF00, '20 e1 c1', jsr(sym['wide_gen_call']))
    put('enemies', 2, 0xB60D, 'b9 47 b6', jmp(sym['wide_gen_pick']))
    put('enemies', 2, 0xB632, 'a5 09 85 7b', jsr(sym['wide_gen_found']))
    put('enemies', 2, 0xB735, 'a5 7b c9 80 60', jmp(sym['wide_gen_side']))
    put('enemies', 2, 0xB725, '9d 3e 03', jsr(sym['wide_gen_place']))
    put('enemies', 2, 0xB784, '9d 3e 03', jsr(sym['wide_gen_place']))
    put('enemies', FIXED, 0xE0BD, 'a9 00 85 10', jsr(sym['wide_bg']))
    # An enemy's background write ($C536, from $C193 and $C1A6): the nametable of its 16-bit x.
    put('enemies', FIXED, 0xC7F5, 'a5 ff 29 01', jsr(sym['wide_ntflip']) + bytes([0xEA]))
    # The players' shots in the margins (option contra_attacks_4_3 off): their 16-bit x, their
    # removal (bank 6), their sprites' high bytes.
    put('enemies', FIXED, 0xD388, '20 b9 c1', jsr(sym['wide_shots']))
    put('enemies', 6, 0xBBD2, 'bd c8 03 c9 05 90 0f c9 fb b0 0b',
        jsr(sym['wide_shot_x']) + bytes([0xB0, 0x11]))          # BCS $BBE8
    put('enemies', FIXED, 0xD3AA, 'bd c8 03 99 36 03', jsr(sym['wide_shot_copy']))
    # Invincibility (a component): the players' death from an enemy's touch or bullet.
    put('invincible', FIXED, 0xE2C9, '20 4a d5', bytes([0xEA, 0xEA, 0xEA]))
    # Level select (a component): Select in the pause ends the level (`$3B`, the boss's fall).
    put('level_select', FIXED, 0xD059, 'a5 f5 29 10', jsr(sym['wide_pause']) + bytes([0xEA]))
    # Smooth scrolling (a component): the camera reported after the frame's logic.
    put('smooth_scroll', FIXED, 0xC0A0, 'a0 01 20 39 c1', jsr(sym['wide_smooth']))
    return out


# Probotector (Europe): the USA places moved (bank, USA address) -> European address; bank 1 and the
# places left out are where they are.
EUROPE_PLACES = {
    (FIXED, 0xE624): 0xE627, (FIXED, 0xEE47): 0xEE4C, (FIXED, 0xE84D): 0xE850,
    (FIXED, 0xE872): 0xE875, (FIXED, 0xE8C2): 0xE8C5, (FIXED, 0xCE75): 0xCE74,
    (FIXED, 0xCF00): 0xCEFF, (FIXED, 0xE0BD): 0xE0C0, (FIXED, 0xD388): 0xD38B,
    (FIXED, 0xD3AA): 0xD3AD, (FIXED, 0xE2C9): 0xE2CC, (FIXED, 0xD059): 0xD05B,
    (2, 0xB43B): 0xB416, (2, 0xB60D): 0xB5E8, (2, 0xB632): 0xB60D, (2, 0xB735): 0xB710,
    (2, 0xB725): 0xB700, (2, 0xB784): 0xB75F, (6, 0xBBD2): 0xBB93,
    # The checks.
    (FIXED, 0xE659): 0xE65C, (FIXED, 0xE61E): 0xE621, (FIXED, 0xE629): 0xE62C,
    (FIXED, 0xE1D9): 0xE1DC, (FIXED, 0xE345): 0xE348, (FIXED, 0xE809): 0xE80C,
    (FIXED, 0xEDCE): 0xEDD3, (FIXED, 0xEE4C): 0xEE51, (2, 0xB419): 0xB3F4, (2, 0xB43F): 0xB41A,
    (2, 0xB606): 0xB5E1, (2, 0xB610): 0xB5EB, (2, 0xB636): 0xB611, (FIXED, 0xE0BB): 0xE0BE,
    (6, 0xBBDD): 0xBB9E, (FIXED, 0xD38B): 0xD38E, (FIXED, 0xE0C1): 0xE0C4,
    (FIXED, 0xDB9D): 0xDBA0, (FIXED, 0xC7F5): 0xC7F4,
}

# The game's code the hack's code calls or repeats, by group: (bank, address, length), checked by
# Zaxnes to be the reference ROM's bytes. Core: the drawing loop around the hooks (the object's
# next step, the console's sprites hidden at the end, $B025's step of $C4). Enemies: the enemy's
# routine dispatch, the touch tests the loop calls, the removal, the free slots, the new enemy's
# set up, the game's loop the hack's repeats, the level's list read (its table and the code
# before and after the hook), the soldiers' generator around its hooks, the background lookup.
CHECKS = {
    'core': [(1, 0xAEB3, 0x11), (1, 0xAED5, 0x0E), (1, 0xB025, 0x0B), (1, 0xAEE3, 0x08)],
    'enemies': [(FIXED, 0xE659, 0x22), (FIXED, 0xE61E, 0x06), (FIXED, 0xE629, 0x30),
                (FIXED, 0xE1D9, 0x08), (FIXED, 0xE345, 0x0E), (FIXED, 0xE809, 0x0B),
                (FIXED, 0xEDCE, 0x18), (FIXED, 0xEE4C, 0x41), (2, 0xB419, 0x22),
                (2, 0xB43F, 0x6F), (2, 0xB606, 0x07), (2, 0xB610, 0x22), (2, 0xB636, 0x11),
                (FIXED, 0xE0BB, 0x02), (6, 0xBBDD, 0x0B), (FIXED, 0xD38B, 0x1F), (FIXED, 0xC1B9, 0x08), (FIXED, 0xE0C1, 0x1A), (FIXED, 0xC1E1, 0x08), (FIXED, 0xDB9D, 0x08)],
}

COMPONENTS = {
    'invincible': ('Invincible', 'Invincible'),
    'level_select': ('Level select (pause, then Select: next level)',
                     'Sélecteur de niveau (pause, puis Select : niveau suivant)'),
    'smooth_scroll': ('Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)'),
}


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
    subprocess.run(tool('ca65') + ['-g'] + [flag for symbol in defines for flag in ('-D', symbol)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)],
                   check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out, europe=False, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    code, sym = assemble((['EUROPE'] if europe else [])
                         + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d])
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    if europe:
        name = 'Probotector (Europe)' + (' (NTSC)' if ntsc else '')
        place = lambda bank, address: EUROPE_PLACES.get((bank, address), address)
    else:
        name = 'Contra (USA)'
        place = lambda bank, address: address
    result = hackpack.Pack(f'{name} widescreen', code[:used],
                           region='pal' if europe and not ntsc else 'ntsc', mappers=(2, 4, 5, 66))
    widescreen = result.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(bank, place(bank, address), length)
    for name, (label, label_fr) in COMPONENTS.items():
        groups[name] = result.component(name).group(name, label=label, label_fr=label_fr)
    for group, bank, address, original, new in hooks(sym):
        address = place(bank, address)
        at = address - (0xC000 if bank == FIXED else 0x8000) + bank * BANK_SIZE
        if europe:
            # The European bytes: the USA's but for the address operands of the moved code.
            moved = data[at:at + len(original)]
            assert sum(1 for x, y in zip(moved, original) if x != y) <= 1, f'bank {bank} ${address:04X}'
            original = moved
        assert data[at:at + len(original)] == original, f'bank {bank} ${address:04X}'
        groups[group].hook(bank, address, original, new)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_SIZE)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, '
          f'{sum(len(g.hooks) for g in groups.values())} hooks), pack CRC {zlib.crc32(built):08X}')


def main():
    image = bytearray(open(sys.argv[1], 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = bytes(image[header:header + PRG_SIZE])
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE_CRC), f'not Contra (USA) or Probotector (Europe): {crc:08X}'
    assert len(sys.argv) > 3 and sys.argv[2] == '--pack', __doc__
    pack(data, sys.argv[3], crc == EUROPE_CRC, '--ntsc' in sys.argv[4:])


if __name__ == '__main__':
    main()
```
