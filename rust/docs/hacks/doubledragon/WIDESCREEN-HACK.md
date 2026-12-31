# Double Dragon (USA): the widescreen hack

This document describes completely the modification of *Double Dragon (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `doubledragonwide/disasm/zaxnes-local` (`SOURCE.txt`): a local
project of the USA build that rebuilds it byte for byte. Its `HANDOFF.md` was checked at run time
and is wrong in three places (the objects' x and y are swapped, `$8AAA` is not the sprites' sort,
`$EDC9` is not the enemies' script); this document gives the corrected facts.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Double Dragon (USA)*, MMC1, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `0F1CC048` |
| Packs | `doubledragon-widescreen.zxpk` (format 2, NTSC, MMC1); `doubledragon-europe-widescreen.zxpk` (PAL) and `doubledragon-europe-vc-widescreen.zxpk` (NTSC) for the European build and its Virtual Console release |
| Other builds | *Double Dragon - Sou Setsu Ryuu (Japan)* (`6DCE4B23`): the USA pack by its signatures (4 bytes of the PRG differ, the title's; none where the hack hooks or checks). *Double Dragon (Europe)* (`A1A0C13F`, PAL) and its *Virtual Console* release (`6F7649BD`, the same code with an NTSC header): the USA's code moved, built with `-D EUROPE` and the places of `EUROPE_PLACES` (`tools/build.py`). *Sou Setsu Ryuu (Japan) (Beta)* (`41462D21`), a prototype, an earlier program (83648 bytes of 131072 differ): its routines found by role, built with `-D BETA` and the places of `BETA_PLACES`, its pack `doubledragon-japan-beta-widescreen.zxpk` (NTSC); see 6 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in banks 4 and 6; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **MMC1**, 16 KiB banks: the fixed bank 7 at `$C000`. Bank 6 (the objects' logic) is at `$8000`
  while the objects run, bank 4 for the collisions (`$FC17`/`$FC09`), bank 0 for the column
  builder.
- **The title** waits for Select, not Start: the logo's loop (`$E212`) only waits, and the NMI
  (`$E0C5`) reads the pad (`$FD3D`: `$F5` new presses, `$F7` held; A `$80`, B `$40`, Select `$20`,
  Start `$10`) and goes to the mode menu (`$E21A`) on Select. The menu (`$E2C6`) moves its cursor
  with Select and starts with Start (`$E311`).
- **The frame.** The main loop (`$E57C`-`$E665`) runs the objects every second frame (`$0502`
  even: collisions, the enemies' distance sort `$8AAA`, the objects `$D080`, the camera `$E92A`,
  the scroll's limits `$EAE6`) and builds the sprites on the other (`$E608`, `$FAB1`); it waits
  for the NMI at `$E656` (`LDA $0107 / BNE`). The play NMI (`$FF16` to `$E0FF` while `$0100` =
  `$C0`) copies the sprites (`$E104`), uploads the VRAM buffer (`$CB9E`) and writes the scroll
  (`$EC6D`, at `$E136`, or `$E147` on a frame the main loop has not finished).
- **The camera** is `$DB`-`$DE` (x, then y; y counts up from the stage's bottom); the PPU's scroll
  is the camera less `$39` (`$EC08`, on the frame the sprites are built). The camera is bounded by
  the section's box (`$0507`-`$050E`: x min, x max, y min, y max; the next section's at
  `$050F`), set from the sections' records (bank 6 `$9982`); a section's enemies must be beaten
  before the box opens.
- **The stage's screens.** A stage is mission `$3D`, area `$3E`; its index `$3D` x 8 + `$3E` x 2
  reads three tables of the fixed bank (`$C991`): `$C000` the stage's grid of screens (8 a row),
  `$C01E` the 16 KiB PRG bank of its screens, `$C03C` its CHR banks per screen (right after the
  grid: the grid's size is the distance). A screen's byte is an offset into the bank's table at
  `$8000`: its 30 rows' addresses (bottom row first), then its 64 attribute bytes, a nametable's
  layout (`$CA03`). The game scrolls a plane of two nametables one above the other (horizontal
  mirroring): the world's row y at the ring row y mod 60, ring row 0 at `$2BA0`, 29 at `$2800`,
  30 at `$23A0`, 59 at `$2000` (`$C127`/`$C163`), the columns and rows queued in `$0528` and
  uploaded by the NMI. The status bar is drawn under a raster split (`$EC79`, sprite 0).
- **The objects** are 8 slots, each field a table of 8 from `$4A`: the state `$4A` (bit 7 alive,
  bits 5-6 the class: 0 a player, `$20` an enemy, `$40` a weapon, `$60` an item), x on 16 bits in
  world pixels (`$5A` low, `$62` high), the depth `$72`/`$7A`, the action `$03A8`, the life
  `$03B4`. The collisions take 16-bit distances (bank 4 `$ABFC`, a distance past 255 counted 255).
- **The sprites** are built in the fixed bank (`$F89E`): each sprite at the object's x less the
  camera plus `$39` plus its offset, on 16 bits (`$05:$04`), left out (`$FA31`) when its x is below
  4, its y below `$2B` or a high byte is not 0 (`$FA1F`); the OAM is filled from `$02FC` down
  (`$0503`).
- **The band.** `$8BEE` (bank 6) tells whether an object is within 192 pixels of the screen's
  middle (`[camera - 64, camera + 320)`): the removal of the enemies and items past it (`$8BD2`,
  `$8BE5`), and some waiting enemies' triggers.
- **The enemies** come from the sections' lists (bank 6 `$91EC`, `$924C`): each entry, as an enemy
  slot frees (`$041E` the entries left), is made at its list's world x and waits (action 3,
  `$86A4`) until a trigger of its type wakes it: its screen x below the entry's threshold
  (`$8856`), the band test, or the player's distance. Many stand drawn (frame 2) while they wait,
  where they were made: past the screen in the original. No code makes enemies at the screen's
  edge: there are no generators.
- **The weapons** (class `$40`): one picked up (`$A8D9`: the holder's `$0396` bit 7 set, its
  `$039E` the weapon's type, the weapon's `$039E` the holder's slot, its action 0, `$D98C`
  following the holder) keeps its holder in `$039E` through the throw and the flight; action 1
  (`$D9B7`, when it lands) lets it go (`$FF`, `$D9E9`). Only the knives (types 1 and `$0A`) are
  removed at the screen's edges in flight (`$DDC2`, `$DE00`: x at or below the camera, or past
  camera + 256); the other weapons only 512 pixels past the camera or off the depth (`$DDCE`).
- **The damage**: a hit's (bank 4 `$AA6F`, `LDA $03B4,X ... SBC $03D0,X`) and the other path's
  (bank 6 `$B5B1`, `SBC $2D`), both on the life `$03B4`. No debug or invincibility flag was found
  in the title, menu and play code read; no stage select either (the menu has the story game for
  one or two players and the versus game).
- **A new game**: the menu clears the players' records (`$06AB` player 1, `$06B7` player 2: the
  mission, the area, the lives...; `$E2A4`), the versus game puts its arena there (`$E335`), and
  the record is loaded when a mission starts (`$F467`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/doubledragon.rs`): every tile of the margins from the
  stage's screens as the game builds its columns (`$C805`, `$CA03`: the grid, the screen's rows
  and attribute bytes). A row is placed by its nametable row against the camera, and checked
  against the centre: a row of which fewer than 6 of its 32 columns show the stage, the blank
  tile `$00` not counted (it is the status bar's, the cards' and the stages' alike), keeps empty
  margins (the status bar, the title, the "Mission" cards, the menu). Past the stage's grid the
  margins are empty. The game hides the leftmost 8 pixels and draws the next column there: the
  decoder draws that column too.
- **The animated places** (doors that open, the belts): the game keeps a record a place, `$0446`
  + 2e (bit 7 animating, bit 6 opening, bits 0-3 the frame; `$0447` its timer), and `$CD29` draws
  the frame into the nametable (bank 1 `$BD81`: a column at a time at the column's nametable
  address) then steps it. Its tables are in bank 1: `$B706` + `$3D` x 4 + `$3E` the stage's first
  entry of the list at `$B715` (ended by bit 7); per place e, `$B661` + 4e its width, height, timer
  and last frame, `$B69D` + 4e its frames' table (a word a column, the column's tiles from the
  top), `$B69F` + 4e its columns' nametable addresses, `$B6D9` + 2e its first column in the stage.
  The decoder reads them with the records: a margin tile under a place is the frame the game last
  drew there (the record's frame, or the one before while it animates), so a door the game opened
  shows open in the margin. Checked: mission 1 at margin 248 from power-on, the first door (place
  0) in the right margin closed with `$0446` = 0 and open with it set to 2 (its frame 2), the
  picture's doorway changed there and nowhere else; on the screen, `$0446` = `$C0` at camera `$100`
  drew frame 2 into the nametable, 24 of 24 tiles as the decoder reads them. When the camera
  streams a stage's columns, the game redraws one place per stage open (`$BDC6`, `$BD49`): its
  record says so, which the decoder follows.
- **The core: the reset only** (`wide_boot`, the reset's `JMP $FF3D` at `$FFEE`, after its MMC1
  reset): the margin asked for (248) once, then the game's reset. The reset's wait for the PPU
  (`$FF4F`) polls `$2002` every 7 cycles; the path takes 14 cycles more (two polls exactly), so the
  wait ends on the game's own cycle. Every other hook belongs to a component: with
  `margin_enemies` and the aids off the game runs the original's code, cycle for cycle (see 4).
- **The frame's settings** (component `margin_enemies`; `wide_nmi`, `$E107` in place of
  `LDA $2002`, the read after the sprites' DMA in every NMI of play, a nested one too, `$E110`):
  the margin asked for again (a state made without the hack), the objects' margin OM (the host's
  margin, at most 248, whole tiles), the CPU time, the second sprite page on (`$5007` bit 2); then
  the game's read. A only: the NMI's X and Y are the game's.
- **The objects in the margins** (component `margin_enemies`, every hook below in it). The game
  keeps its objects on 16-bit x's and off the screen. The hack:
  - `wide_spr_start` (`$E608`, in place of `JSR $FAB1`): the second page's sprites of the last
    build hidden (all 64 the first time), then the game's build;
  - `wide_hidden` (`$FA31`, the build's "left out", in place of `LDA #$F8 / STA $0200,X / BNE`):
    a sprite the game leaves out goes to the extension's second sprite page (`$5300`, its high
    byte and tint at `$5400`) when its x falls in a margin (high byte `$FF` from 256 - OM, or 1
    below OM; its y passing the game's tests), at the place and with the tile and attributes the
    game gives it (`$FA38`, its OAM slot's `$0201`/`$0202`); its OAM slot is left out as the
    game's. So a margin's sprites take none of the game's 64 slots: the build stops at 4 slots
    left (`$FA56`) and an object waits for 8 (`$F8A9`), in the objects' depth order (`$051F`), and
    an object of a margin could otherwise take the slots of one on the screen. Checked: mission 3
    at margin 248, the waiting enemy's 9 sprites on the second page, `$0503` after the build `$A8`
    as at margin 0 and without the pack. The page is shown (`$5007` bit 2, `wide_nmi`) only once
    `wide_spr_start` has cleared it and while the game builds its sprites: hidden from the 6th
    NMI without a build (the attract demo, the "Mission" cards, the transitions do not run
    `$E608`; a build comes every 2 NMIs, 3 or 4 on slow frames). Checked from power-on at margin
    128 (Select 300, Start 500): the page off through the demo (frame 800) and the card (1200),
    on in play (1600), no sprite of it inside the 4:3 picture;
  - `wide_band` (bank 6 `$8C1D`, in place of `BNE / LDA $25 / CMP #$C0 / BCS`): the removal band
    is 192 + OM pixels from the screen's middle; an object within 192 pixels is in it whatever OM,
    at the game's cost. The removal is told from the triggers by its call's return address on the
    stack (`$8BE7`, the `JSR $8BEE` at `$8BE5`). In the wide band, a distance of 256 or more leaves
    `$25` at `$FF`: a waiting enemy's type reads its bit 7 as "128 pixels or more" (`$877C`, D22);
  - `wide_fly` (`$DE00`, in place of `LDA $62,X / BMI`): a weapon in flight is removed OM past the
    screen's edges (as the game, x at or below the camera less OM, or past camera + 256 + OM; the
    game's scratch `$15`/`$16` left as it leaves them): one an enemy throws from a margin flies on,
    instead of vanishing at once.

  The game's logic is untouched: the collisions and the enemies' moves are of the 16-bit positions
  already, as in the original (a scan of banks 4-7 found no 8-bit compare of two objects' x).
  Checked with objects put in each margin (x -60 and 300, camera 0): both drawn at their places.
- **Asleep enemies** (`margin_freeze`, off by default; tint `margin_freeze_tint`, off by default). A section's waiting
  enemy stands where its list made it until its trigger: past the screen in the original, in a
  margin here. With `margin_freeze` on, the triggers stay the game's: the enemy is asleep in the
  margin until the original wakes it (the band test's 192, `wide_band`; the screen x threshold,
  `wide_trigger`, bank 6 `$8863`), and its sprites are greyed with the tint (`sprite_tint`: an
  enemy, action 3, its sprite in a margin; bit 0 of its flags at `$5401` + its offset on the
  second page; checked through Zaxnes' `extra_sprite_tinted`: mission 3 at margin 248, the
  waiting enemy at x `$12A`, its 9 sprites tinted with both options on, none with the tint off).
  With it off, both
  triggers move out by OM and the enemy wakes as soon as the wide view reaches it. Checked in
  mission 3 at margin 248: the forest's first waiting enemy (x 400, frame 2) stays asleep there with
  the option on until the camera brings it within the game's band; with it off it walks in at
  once. A hit wakes an enemy as in the game (its state changes).
- **Billy's attacks** (`billy_attacks_4_3`, off by default). Billy cannot leave the screen (the camera follows
  him within the section's box); his reach into the margins is the knives he throws (the other
  weapons fly past the edges in the original already). `wide_fly` reads the thrower kept in the
  knife's `$039E` (`weapon_margin`: its class, 0 a player). On: a knife a player threw is removed
  at the screen's edges, as in the original (no margin for it). Off: it flies on into the margins
  (OM past the edges) and hits the enemies there (the collisions are 16-bit). Checked (mission 2,
  margin 128, a knife given to Billy, `$0396` bit 7 and the holders set, thrown with A): to the
  right from x `$C8` at camera 0, on: removed at x `$103`, the enemy kept at x `$130` untouched;
  off: it flies to `$123` (the high byte carried, no 8-bit wrap) and hits that enemy (life `$0A`
  to 0). To the left in mission 1 at camera `$76`, from x `$9C`: on, removed at `$74`; off, on
  to `$59`, hitting the enemy kept at `$50`. A weapon an enemy throws uses OM either way.
- **The next enemies on time** (`margin_reserve`, bit 9, on). A section's list makes its next
  entry when a slot frees (`$91EC`: entries left at `$041E`, then the slot's `$0427` bit 7 clear).
  The game removes an active enemy of a list 192 pixels from the screen's middle (bank 6 `$8BD2`:
  not a waiting one, action 3, which keeps its slot as in the original). With the option on, while
  the list has entries left, `removal_margin` gives the removal the game's band (no OM): the enemy
  leaves where the original removes it and the next entry comes at the original's moment. With
  the list empty, or the option off, it lives on in the margins until beaten or past the wide band.
  Checked (mission 1 at camera `$76`, margin 248, an active enemy put at x `$1CA` with an entry
  left): on, it is removed and the list's next entry made in its slot on the same frame as without
  the pack; off, it walks on in the margin and the entry waits. An entry's weapon is made in slot
  X + 3 only when that slot is free (bank 6 `$92B4`): a knife lying in a margin (action 1, its
  removal at the edges `$DE00`) gets the game's edges too in that case (`weapon_margin`), so the
  next enemy comes with its weapon. Checked: a knife put lying at x `$1A0`, camera `$76`, an entry
  left: removed with the option on, kept in the margin with it off.
- **CPU time.** With `no_slowdown` off the hack asks for no overclock. Measured with the judge's
  fighting inputs (the menu, mission 1 fought, 6000 frames, `margin_enemies` on with its options):
  929 lag frames without the pack; with it 928 at margin 0, 128 and 248; at margin 128 and 248 the
  game is never a frame behind the original, at margin 0 one lag frame comes 88 frames early
  (frame 2132, the original's at 2220). With 1 or 2 lines the game runs ahead (925, 923 lag
  frames). Zaxnes ends the overclock at the main loop's wait (`$E656`).
- **No slowdown** (component `no_slowdown`, on): the play NMI's sprite copy (`$E104`,
  `JSR $FE14`) becomes `JSR wide_clock`: overclock 255 first; `wide_nmi` then leaves it.
- **Smooth scrolling** (component `smooth_scroll`): the main loop's scroll of the next picture
  (`$E5F3`, `JSR $EC08`, the frame the sprites are built) keeps the camera as the PPU will be
  scrolled to it (x less `$39`; y as 0 less `$DD:$DE`, the world's y counting up); the main loop's
  wait for the NMI (`$E651`, `LDA #$01 / STA $0107`) reports it each frame of play (x and y,
  status 5). The camera moves by whole pixels: no fraction.
- **Invincible** (component `invincible`): `wide_hit` (bank 4 `$AA6F`) and `wide_hit_y` (bank 6
  `$B5B1`) give a player (class 0) his life unchanged and an enemy the game's damage. The falls
  (missions 2 to 4) stay deadly: the label says so.
- **Level select** (component `level_select`): on the mode menu, Right moves the starting mission
  on (1, 2, 3, 4, then 1) and Left back (`wide_menu`, `$E2C9`, in place of `LDA $F7 / AND $F5 /
  AND #$20`, the game's Select test kept); Start then starts the story game there: `wide_start`
  (`$E32F`, in place of `DEC $33 / LDA $32 / BEQ`) writes the mission into both players' records,
  the area 0, as the menu's start of a game (the versus game keeps its arena). Billy's moves are
  those of a new game.

**Not here, for this game:**

- *Edge spawns* (`margin_edge_spawns`): the game has no generators. Every enemy comes from a
  section's list (bank 6 `$91EC`), at the list's world x, and waits for its trigger (`$86A4`); no
  code makes an enemy at the screen's edge. The triggers are the lists' read-ahead of this game:
  `margin_enemies` and `margin_freeze` cover them.
- *Slotless sleepers* (`margin_freeze_slotless`): a section's entries are made one by one as an
  enemy slot frees, not when the view reaches them (`$91EC`), and a waiting enemy (action 3) is
  never removed by the game's band (`$8BD2`), so an asleep enemy in a margin holds the slot the
  original gives it, made at the same moment and kept as long: there is no slot to give back.
  The active enemies that would hold a slot longer are `margin_reserve`'s.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects off the screen drawn in the margins, removed past the margin, the weapons in flight too |
| `invincible` | 1 | off | no damage to the players from hits (falls still kill) |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | Right / Left on the mode menu: the starting mission |
| `margin_freeze` | 5 | off | the waiting enemies keep the game's triggers: asleep in the margins until the original wakes them |
| `margin_freeze_tint` | 6 | off | those asleep enemies in grey |
| `billy_attacks_4_3` | 7 | off | the knives Billy throws removed at the 4:3 edge (not in the Beta: see 6) |
| `margin_reserve` | 9 | on | while the list has enemies to come, an enemy leaves at the game's band: the next comes on time |

With `margin_enemies` and the aids off, the game is the original: only the reset hook is applied.
From power-on with the judge's fighting inputs (`press1.txt`: the menu, mission 1 fought, 6000
frames), RAM identical to the ROM without the pack on every frame, the stack included, at margin 0
and at margin 248, in the USA, Japanese, European, European VC and Japanese prototype builds.

## 5. Checks

- The model against the nametables (the game's own drawing), mission 1 at camera x `$76`: 31 of
  32 tiles of each of the 24 playfield rows the same (the column the game was drawing), the
  attributes of 30 to 32 of 32; the status bar's rows 0 of 32 (kept empty by the self-check).
- Played (M = 128): mission 1 walked right, the margins show the street before and after;
  missions 2, 3 and 4 started through the level select, their right margins drawn; the "Mission"
  card and the title plain.
- Objects (M = 128): two enemies put at x -60 and 300 (camera 0) drawn there; the forest's waiting
  enemy asleep (see 3).
- Invincible: mission 1 from power-on, standing among the first enemies 16000 frames: the life `$40`
  and the 2 lives kept (without the option: `$40` to `$0F` by frame 3000, a life lost by 4000).
- Level select: one, two and three Rights on the menu, then Start: `$3D` = 1, 2, 3 in play
  (missions 2, 3 and 4).
- Smooth scrolling (the probe's `SMOOTHLOG`, mission 1 from its start, Right held, 2700 frames):
  127 moving frames, the reported camera equal to the PPU's playfield scroll on 126 (the other a
  whole nametable apart: a constant offset), at margin 128 and at margin 0.
- Parity: see 4.
- The other builds: the Japanese build started from power-on into mission 1 with the USA pack (every
  part found), the margins drawn. The European build (PAL pack): every part found; mission 1's
  margins drawn, two enemies put at x -60 and 300 drawn there, the level select (two Rights:
  mission 3), invincible (the life `$40` kept over 4000 frames, `$3A` and a life lost without),
  smooth scrolling (126 of 127 moving frames +0), parity (margin 0 and margin 128 with the options
  off: RAM identical to the ROM without the pack over 6000 frames). Its Virtual Console release:
  every part found, into mission 1 with the margins.
- A PlayChoice-10 dump of the USA build (a GoodSet file, not in the game database) has every hook
  and check; it has no catalogue entry.
- The owner's movie of 2026-12-30 (`Double Dragon (USA).mv1`, margin 128, mission 1 walked right,
  its note at frame 251: a column that goes wrong while scrolling). Replayed: a band 8 pixels wide
  at the left edge of the 4:3 picture, screen pixels 2 to 9, shows the street's tiles in the
  colours of the column coming in at the right (frames 228, 235-236, 244, 247-251: wrong colours,
  and twice wrong tiles). It comes on the frames the PPU's fine X scroll is 6 (the camera moves 2
  pixels every second frame, `$FD` = `$0E`, `$16`, `$1E`, `$26`). The cause is not the pack's: with
  the horizontal mirroring the game writes the incoming column (x + 256) into the nametable column
  at the left edge, and its attribute byte (16 pixels a field) also colours the next column; the
  game hides the leftmost 8 pixels (`$FE` = `$18`). The decoder draws the hidden screen column 0
  (`decodes_masked_column`), but with a fine X of 6 that column covers pixels -6 to 1 only: pixels
  2 to 7, hidden in the original, are screen column 1, which the wide picture still takes from the
  PPU (and its pixels 8 and 9 show the same wrong colours in the original, a TV's overscan hiding
  them). Measured: world x `$28`-`$2F` at frame 251 (screen pixels 2-9) against the same column at
  frame 229 (scroll `$10`, in the clear): 713 of 1536 pixels differ, every pixel column of the 8;
  the next column (`$30`-`$37`) 0 differ. The pack rebuilt from these sources is byte for byte the
  one in `packs/` (pack CRC `C74C51CD`). **The fix is in Zaxnes**, the decoder
  `rust/crates/zax-nes/src/wide_decode/doubledragon.rs`: `redrawn_left_columns()` returning 2,
  as Crystalis' decoder does for the same fault, so that columns 0 and 1 of the decoded rows are
  drawn from the stage's data (the right edge, scrolling right, showed no fault in the movie).

Every enemy the original makes is still made: the lists' entries are made by free slots, not by
the view. With `margin_reserve` on, an active enemy the original removes 64 pixels past the edge
leaves there while the list has entries to come, so the next comes at the original's moment; with
it off it lives on in a margin and the next entry comes later (never lost).

Not checked in the probe: the vertical sections (mission 2's and mission 4's upper screens: the
decoder places rows by the camera's y, the report gives y). Their sections open once their enemies
are beaten, which the probe's scripted fights did not reach (mission 4 at camera x `$200`, its box
`y` up to `$F0`, stayed shut; a box widened by hand led to a fall). The grey itself is not drawn
by the probe's picture; the flags are checked (see 3).

## 6. The Japanese prototype (Beta)

*Sou Setsu Ryuu (Japan) (Beta)* (`41462D21`) is an earlier program: 83648 bytes of its 131072 of
PRG differ from the USA's, the routines at other places. Each of the hack's places was found by its
role (its USA bytes searched for nearby in the same bank) and every hook and check is written only
where the prototype has the USA's bytes but for its JSR/JMP targets (`tools/build.py`,
`BETA_PLACES`; `-D BETA` for the code it goes on to: `$EBFD` the scroll write, `$FA92` the sprites'
build, `$EB98` the main loop's scroll, `$FA19`/`$FA3B` the sprite placed / next, `$8CBC` the band
test called at `$8CB3`, `$E604` the main loop's wait). The stage tables at `$C000`/`$C01E`/`$C03C`
have the same layout (other addresses in them); its animated places' tables are the USA's, `$2B6`
further in bank 1 (`$B9BC`, read at `$CECD`): the decoder `DOUBLE_DRAGON_BETA`.

One option is not in its pack: `billy_attacks_4_3`. The prototype's knives have no removal at the
screen's edges (`$DDD2`: types 1 and `$0A` branch to an RTS at `$DE15`), so a thrown knife already
flies past the picture in the original and there is nothing to keep at the 4:3 edge; `wide_fly` is
not hooked there.

Checked: every part found; mission 1 from power-on and mission 3 (level select, two Rights) walked,
the margins drawn and joined (camera `$80`); an enemy held at x `$1AB` drawn in the right margin;
the first door of mission 1 in the right margin open with its record set; invincible (the life
`$40` kept over 6000 frames among the enemies); parity (power-on, the menu and mission 1 fought,
6000 frames): RAM identical to the ROM without the pack at margin 0 and at margin 128 with the
options off.

Made in Zaxnes 2026-12-31 (commit da105c24): `redrawn_left_columns` 2 in `doubledragon.rs`; frame 251 of the
movie shows no band at the left edge.

### A. `src/wide.s`

```asm
; Double Dragon (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/doubledragon.rs): the
; stage's screens, from the game's own screen data.
;
; MMC1, 16 KiB banks: the fixed bank 7 at $C000; bank 6 (the objects' logic) at $8000 while the
; objects run, bank 4 for the collisions. The play NMI ($E0FF) ends with JSR $EC6D (the scroll's
; write), at $E136 or, on a frame the main loop has not finished, $E147: the frame's settings
; are made there. The main loop runs the objects every second frame ($0502 even) and builds the
; sprites on the other ($E608); it waits for the NMI at $E656.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
EXTRA_OAM       = EXT + $300    ; with WIDE_LAYOUT bit 2: the second sprite page, OAM format
EXTRA_HI        = EXT + $400    ; its sprite n's high byte of x at +4n, flags at +4n+1 (bit 0 grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_ATTACKS_4_3 = $80           ; bit 7: billy_attacks_4_3
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_HI_RESERVE  = $02           ; bit 9: margin_reserve (the options' high byte)

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 248           ; the objects' margin: the sprites' high bytes $FF and 1 cover it,
                                ; the bands are worked out on 16 bits
.ifndef HACK_LINES
HACK_LINES      = 0             ; with the objects' margin: none needed (see the doc's measure)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without the objects' margin: none (the measure: the frame counter
                                ; $0501 the original's over 2400 frames, 1 line gains one frame)
.endif

; Hack RAM (EXT + $200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_A            = EXT + $203
WV_B            = EXT + $204
WV_START        = EXT + $205    ; level select: the starting mission (0-3)
WV_CAM          = EXT + $206    ; smooth scrolling: the camera of the next picture, x then y
WV_CAMOK        = EXT + $20A    ; 1 once kept
WV_OMLEFT       = EXT + $20B    ; 256 - OM: the left margin's first sprite x
WV_X            = EXT + $20D    ; the band test's object, kept
WV_EXN          = EXT + $20E    ; the second sprite page: the next sprite's offset (4 n)
WV_EXFULL       = EXT + $20F    ; 1 once its 64 sprites are taken
WV_Y            = EXT + $210    ; the build's Y, kept
WV_EXINIT       = EXT + $211    ; $A5 once the second page is cleared
WV_STALE        = EXT + $212    ; NMIs since the last sprites' build (the page hidden from STALE_NMIS)
STALE_NMIS      = 6             ; a build every 2 NMIs, 3 or 4 on slow frames

; The game.
; The game's code the hack goes on to: the USA's (and the Japanese build's), or with -D EUROPE the
; European build's (the same code, moved).
.ifdef EUROPE
SCROLL_TASK     = $EC8A
SPRITE_BUILD    = $FACE
SCROLL_SET      = $EC25
SPRITE_PLACE    = $FA55
SPRITE_NEXT     = $FA77
WEAPON_REMOVE   = $DDF6
SPRITE_DMA      = $FE2E
BAND_TEST       = $8C04
REMOVAL_RETURN  = $8BFD         ; the removal's JSR of the band test at $8BFB pushes $8BFD
RESET_START     = $FF57
.elseif .defined(BETA)
; The Japanese prototype (Sou Setsu Ryuu, Beta): the same routines at other places.
SCROLL_TASK     = $EBFD
SPRITE_BUILD    = $FA92
SCROLL_SET      = $EB98
SPRITE_PLACE    = $FA19
SPRITE_NEXT     = $FA3B
WEAPON_REMOVE   = $DE10         ; (not hooked: its knives have no removal at the edges)
SPRITE_DMA      = $FE14
BAND_TEST       = $8CBC
REMOVAL_RETURN  = $8CB5         ; the removal's JSR of the band test at $8CB3 pushes $8CB5
RESET_START     = $FF3D
.else
SCROLL_TASK     = $EC6D         ; the NMI's scroll write
SPRITE_BUILD    = $FAB1         ; the sprites' build of the frame (the objects' list by depth)
SCROLL_SET      = $EC08         ; the main loop's scroll of the next picture from the camera
SPRITE_PLACE    = $FA38         ; the sprites' build: a sprite placed at its x
SPRITE_NEXT     = $FA5A         ; the sprites' build: the next sprite
WEAPON_REMOVE   = $DDFB         ; a weapon's removal
SPRITE_DMA      = $FE14         ; the sprites' DMA
BAND_TEST       = $8BEE         ; bank 6: the band test
REMOVAL_RETURN  = $8BE7         ; the removal's JSR of the band test at $8BE5 pushes $8BE7
RESET_START     = $FF3D         ; the game's reset after its MMC1 reset ($FFE8)
.endif
SPRITE_PAGE     = $02
CAMERA_X        = $DB           ; the camera: x low, high; y low, high (y counts up)
CAMERA_X_HIGH   = $DC
CAMERA_Y        = $DD
CAMERA_Y_HIGH   = $DE
SCROLL_SHIFT    = $39           ; the PPU's scroll is the camera less this
OBJ_STATE       = $4A           ; per object (8): b7 alive, b5-b6 the class (0: a player)
OBJ_X           = $5A           ; x low, then high at $62 (world pixels)
OBJ_XHI         = $62
OBJ_LAST_X      = $037E         ; the x of the last frame, high at $0386
OBJ_LAST_XHI    = $0386
OBJ_ACTION      = $03A8         ; the object's action (bits 0-6; 3: an enemy waiting for its trigger)
OBJ_LIFE        = $03B4
OBJ_DAMAGE      = $03D0
WEAPON_OWNER    = $039E         ; a weapon's holder (the object that threw it)
PAD_HELD        = $F7           ; A $80, B $40, Select $20, Start $10, Up 8, Down 4, Left 2, Right 1
PAD_PRESSED     = $F5
MISSION         = $3D
AREA            = $3E
VERSUS          = $32           ; the two players' game (B)
LIST_LEFT       = $041E         ; the section's list: entries left (bit 7: it loops)

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset (its vector, in place of $FFE8, the game's MMC1 reset then JMP $FF3D): the margin
; asked for once, the only code of the widescreen with every option off; then the game's reset.
; Its wait for the PPU ($FF4F) polls $2002 every 7 cycles (LDA 4, BPL 3); this path takes 14
; cycles more than the game's (the store 6 with its load, the JMPs 3, NOP 2, BIT 3): two polls
; exactly, so the wait ends on the game's own cycle and the game runs as without the hack.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_START

; The frame's settings (margin_enemies; $E107, in place of LDA $2002, in every NMI of play, a
; nested one too): the margin asked for (again: a state made without the hack), the objects'
; margin OM (the host's, at most OM_MAX), the CPU time, the second sprite page on; then the
; game's read of $2002.
wide_nmi:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS           ; (A only: the NMI's X and Y are the game's)
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
    STA      WV_OM
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_OMLEFT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clocked               ; no_slowdown: its component writes 255
    LDA      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
    BNE      :++
:   LDA      #HACK_LINES_0
:   STA      WIDE_OVERCLOCK
@clocked:
    LDA      WV_STALE               ; the second page shown only once cleared and while the game
    CMP      #STALE_NMIS            ; builds its sprites (not on the cards, the transitions)
    BCS      @hide
    INC      WV_STALE
    LDA      WV_EXINIT
    CMP      #$A5
    BNE      @hide
    LDA      #$04
    BNE      :+
@hide:
    LDA      #$00
:   STA      WIDE_LAYOUT
    LDA      $2002
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; The game keeps an object's x on 16 bits, in world pixels ($5A low, $62 high), and keeps its
; objects off the screen: an enemy is removed only past 192 pixels from the screen's middle
; (bank 6 $8BEE: [camera - 64, camera + 320)), the collisions take 16-bit distances (bank 4
; $ABFC, a distance past 255 counted 255). The sprites' build (fixed bank $F89E) places each
; sprite at the object's x less the camera plus its offset, on 16 bits ($05:$04), and leaves
; out those whose high byte is not 0 or whose x is below 4 ($FA1F). The hack draws the sprites
; that fall in a margin, moves the removal band out by OM, and gives the weapons in flight the
; margins too (their removal at the screen's edges, $DE00).

; The sprites' build starts ($E608, in place of JSR $FAB1): the second page's sprites of the
; last build hidden, then the game's build.
wide_spr_start:
    LDA      WV_EXINIT              ; the page's first use (its RAM 0: 64 sprites at 0, 0): all of it
    CMP      #$A5
    BEQ      :+
    LDA      #$A5
    STA      WV_EXINIT
    STA      WV_EXFULL
    LDA      #$00
    STA      WV_EXN
:   LDY      WV_EXN
    LDA      WV_EXFULL
    BNE      :+
    CPY      #$00
    BEQ      @done
:   LDY      #$00
    LDA      #$F8
@clear:
    STA      EXTRA_OAM,Y
    INY
    INY
    INY
    INY
    CPY      WV_EXN
    BNE      @clear
@done:
    LDA      #$00
    STA      WV_EXN
    STA      WV_EXFULL
    STA      WV_STALE
    JMP      SPRITE_BUILD

; A sprite the game leaves out ($FA31, in place of LDA #$F8 / STA $0200,X / BNE $FA5A; reached
; from the tests of $FA1F: x below 4, y below $2B, a high byte not 0): when it falls in a margin
; (or at x 252-255, its high byte 0), it goes to the extension's second sprite page ($5300,
; $5400 its high byte and tint) at the place the game would give it ($FA38: x less 4, y), its
; tile and attributes as the game wrote them in its OAM slot; that slot is left out as the
; game's, so the sprites of the screen keep every slot and the order of the original (the build
; stops at 4 slots left, $FA56, and an object waits for 8, $F8A9). With OM 0, the game's left out.
wide_hidden:
    LDA      WV_OM
    BEQ      @out
    LDA      $06                    ; the game's y tests
    CMP      #$2B
    BCC      @out
    LDA      $07
    BNE      @out
    LDA      $04                    ; the sprite's x: ($05:$04) - 4, the low byte the game writes
    SEC
    SBC      #$04
    STA      WV_LO
    LDA      $05
    SBC      #$00
    BEQ      @margin                ; on the screen (x 252-255): high byte 0
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO                  ; the left margin: x from 256 - OM
    CMP      WV_OMLEFT
    BCC      @out
    LDA      #$FF
    BNE      @margin
@right:
    LDA      WV_LO                  ; the right margin: x below OM
    CMP      WV_OM
    BCS      @out
    LDA      #$01
@margin:
    STA      WV_HI
    LDA      WV_EXFULL              ; the second page full: left out
    BNE      @out
    STY      WV_Y
    JSR      sprite_tint            ; A: the flags
    LDY      WV_EXN
    STA      EXTRA_HI + 1,Y
    LDA      WV_HI
    STA      EXTRA_HI,Y
    LDA      WV_LO
    STA      EXTRA_OAM + 3,Y
    LDA      $0201,X
    STA      EXTRA_OAM + 1,Y
    LDA      $0202,X
    STA      EXTRA_OAM + 2,Y
    LDA      $06                    ; the game's y ($FA40)
    CLC
    ADC      #$03
    EOR      #$FF
    SEC
    SBC      #$10
    STA      EXTRA_OAM,Y
    INY
    INY
    INY
    INY
    STY      WV_EXN
    BNE      :+
    INC      WV_EXFULL
:   LDY      WV_Y
@out:
    LDA      #$F8
    STA      $0200,X
    JMP      SPRITE_NEXT

; The band test (bank 6 $8C1D, in place of BNE / LDA $25 / CMP #$C0 / BCS, its flags those of
; the high byte): the object's distance to the screen's middle is A:$25 (high, low); out of the
; band (carry set) from 192 + B. B is OM for the removal (bank 6 $8BE5, its JSR's return $8BE7
; on the stack under this hook's) and for the waiting enemies' triggers with margin_freeze off;
; 0 for the triggers with it on (they wake where the game wakes them). An object within 192
; pixels is in the band whatever B: the game's cost.
wide_band:
    BNE      @far
    LDA      $25
    CMP      #$C0
    BCS      :+
    RTS
:   LDA      #$00                   ; the high byte 0, the low one past 192
@far:
    STA      WV_HI
    LDA      WV_OM
    BNE      @wide
    SEC                             ; OM 0: out, as the game's
    RTS
@wide:
    STX      WV_X
    TSX
    LDA      $0104,X                ; the band test's caller
    CMP      #>REMOVAL_RETURN
    BNE      @trigger
    LDA      $0103,X
    CMP      #<REMOVAL_RETURN
    BNE      @trigger
    LDX      WV_X                   ; the removal
    JSR      removal_margin
    JMP      :+
@trigger:
    JSR      trigger_margin
:   LDX      WV_X
    CLC
    ADC      #$C0
    STA      WV_A
    LDA      #$00
    ADC      #$00
    STA      WV_B
    LDA      $25
    CMP      WV_A
    LDA      WV_HI
    SBC      WV_B
    BCS      :+
    LDA      WV_HI                  ; in the band 256 or more away: $25 saturated (the
    BEQ      :+                     ; game reads its bit 7 as 128 or more, bank 6 $877C)
    LDA      #$FF
    STA      $25
    CLC
:   RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze and its tint, their bits read by the code).
;
; A section's enemies are made from its list (bank 6 $91EC) as slots free, each at its list's
; world x, and most wait there (their state 3, bank 6 $86A4, by the list's entry type) until a
; trigger of the screen wakes them: their screen x below the entry's threshold ($8856), or the
; band test of $8BEE. Waiting, many stand drawn (frame 2) where they were made: past the screen
; in the original, in the margins here. With margin_freeze on, they keep the game's triggers:
; asleep in the margins until the original wakes them (greyed with the tint); off, the triggers
; move out by OM and they wake as soon as the wide view reaches them.

; B of the removal of object X: OM; 0 (the game's band) for an enemy while its section's list has
; entries left ($041E not 0) and margin_reserve is on. The list makes its next entry when a slot
; frees ($91EC: $041E, then the slot's $0427 bit 7): an enemy the original removes 64 pixels past
; the screen leaves its slot then, so the next one comes at the original's moment.
removal_margin:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      @om
    LDA      LIST_LEFT
    BEQ      @om
    LDA      OBJ_STATE,X
    AND      #$60
    CMP      #$20
    BNE      @om
    LDA      #$00
    RTS
@om:
    LDA      WV_OM
    RTS

; B of the triggers: 0 with margin_freeze on, OM off.
trigger_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      :+
    LDA      WV_OM
    RTS
:   LDA      #$00
    RTS

; The trigger by the screen x (bank 6 $8863, in place of BNE / LDA $15 / CMP $03CC,X / BCS): the
; enemy's x less the camera is A:$15, 0 or more; not yet (carry set) from its threshold + B.
wide_trigger:
    STA      WV_HI
    JSR      trigger_margin
    CLC
    ADC      $03CC,X
    STA      WV_A
    LDA      #$00
    ADC      #$00
    STA      WV_B
    LDA      $15
    CMP      WV_A
    LDA      WV_HI
    SBC      WV_B
    RTS

; The tint of the sprite being placed in a margin: grey (1) when its
; object ($49) is an enemy still waiting (state 3) and margin_freeze and its tint are on.
sprite_tint:
    LDA      WIDE_OPTIONS
    AND      #(OPT_FREEZE | OPT_TINT)
    CMP      #(OPT_FREEZE | OPT_TINT)
    BNE      @none
    LDY      $49
    LDA      OBJ_STATE,Y
    AND      #$60
    CMP      #$20
    BNE      @none
    LDA      OBJ_ACTION,Y
    AND      #$7F
    CMP      #$03
    BNE      @none
    LDA      #$01
    RTS
@none:
    LDA      #$00
    RTS

; A weapon in flight's removal at the screen's edges ($DE00, in place of LDA $62,X / BMI): the
; game removes it at x <= camera or x > camera + 256 ($DDFB); the hack from OMW past them, OMW
; being OM, or 0 for a weapon Billy threw while billy_attacks_4_3 is on (as the original).
wide_fly:
    LDA      OBJ_XHI,X
    BMI      @remove
    JSR      weapon_margin
    STA      WV_LO
    LDA      CAMERA_X               ; the game's scratch, as it leaves it: the camera + 256
    STA      $15
    LDA      CAMERA_X_HIGH
    CLC
    ADC      #$01
    STA      $16
    LDA      $15                    ; past the right: camera + 256 + OMW - x < 0
    CLC
    ADC      WV_LO
    STA      WV_A
    LDA      $16
    ADC      #$00
    STA      WV_B
    LDA      WV_A
    SEC
    SBC      OBJ_X,X
    LDA      WV_B
    SBC      OBJ_XHI,X
    BCC      @remove
    LDA      CAMERA_X               ; past the left: camera - OMW - x >= 0 (none below 0)
    SEC
    SBC      WV_LO
    STA      WV_A
    LDA      CAMERA_X_HIGH
    SBC      #$00
    BCC      @keep
    STA      WV_B
    LDA      WV_A
    SEC
    SBC      OBJ_X,X
    LDA      WV_B
    SBC      OBJ_XHI,X
    BCS      @remove
@keep:
    RTS
@remove:
    JMP      WEAPON_REMOVE

; OMW of weapon X: OM, or 0 when a player threw it and billy_attacks_4_3 is on. A weapon in flight
; keeps its thrower in $039E,X until it lands ($D9B7 then writes $FF at $D9E9, action 1), so the
; thrower's class (0: a player) is read there. Keeps X and Y.
weapon_margin:
    LDA      WIDE_OPTIONS_HI        ; a knife lying (action 1) while the list has entries left and
    AND      #OPT_HI_RESERVE        ; margin_reserve is on: the game's edges, so that it frees its
    BEQ      :+                     ; slot as in the original (an entry's weapon is made in the
    LDA      LIST_LEFT              ; slot X + 3 only when it is free, bank 6 $92B4)
    BEQ      :+
    LDA      OBJ_ACTION,X
    AND      #$7F
    CMP      #$01
    BNE      :+
    LDA      #$00
    RTS
:   LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      @om
    TYA
    PHA
    LDY      WEAPON_OWNER,X
    CPY      #$FF
    BEQ      @pull
    LDA      OBJ_STATE,Y
    AND      #$60
    BNE      @pull
    PLA                             ; a player's throw: the original edges
    TAY
    LDA      #$00
    RTS
@pull:
    PLA
    TAY
@om:
    LDA      WV_OM
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components: their code runs only while their option is on).

; No slowdown: the play NMI's first call ($E104, in place of JSR $FE14, the sprites' DMA):
; nearly a frame more of CPU time (overclock 255).
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      SPRITE_DMA

; Invincible: a hit's damage (bank 4 $AA6F, LDA $03B4,X / BEQ / SEC / SBC $03D0,X / BCS /
; LDA #0, then the game's STA $03B4,X) is none for a player (class 0): the life stays.
wide_hit:
    LDA      OBJ_STATE,X
    AND      #$60
    BNE      @damage
    LDA      OBJ_LIFE,X
    RTS
@damage:
    LDA      OBJ_LIFE,X
    BEQ      :+
    SEC
    SBC      OBJ_DAMAGE,X
    BCS      :+
    LDA      #$00
:   RTS

; The other damage (bank 6 $B5B1, LDA $03B4,Y / BEQ / SEC / SBC $2D / BCS / LDA #0, then the
; game's STA $03B4,Y): none for a player either.
wide_hit_y:
    LDA      OBJ_STATE,Y
    AND      #$60
    BNE      @damage
    LDA      OBJ_LIFE,Y
    RTS
@damage:
    LDA      OBJ_LIFE,Y
    BEQ      :+
    SEC
    SBC      $2D
    BCS      :+
    LDA      #$00
:   RTS

; Smooth scrolling: the main loop's scroll of the next picture ($E5F3, in place of
; JSR $EC08, the frame the sprites are built): the camera kept as the PPU will be scrolled to
; it (x less $39).
wide_cam_keep:
    JSR      SCROLL_SET
    LDA      CAMERA_X
    SEC
    SBC      SCROLL_SHIFT
    STA      WV_CAM
    LDA      CAMERA_X_HIGH
    SBC      #$00
    STA      WV_CAM + 1
    LDA      #$00                   ; y counts up: reported as 0 - y
    SEC
    SBC      CAMERA_Y
    STA      WV_CAM + 2
    LDA      #$00
    SBC      CAMERA_Y_HIGH
    STA      WV_CAM + 3
    LDA      #$01
    STA      WV_CAMOK
    RTS

; The main loop's wait for the NMI ($E651, in place of LDA #$01 / STA $0107): each frame of
; play, the camera of the picture the NMI is about to show (x and y), then the game's store.
wide_smooth:
    LDA      WV_CAMOK
    BEQ      :+
    LDA      WV_CAM
    STA      REPORT + 1
    LDA      WV_CAM + 1
    STA      REPORT + 2
    LDA      WV_CAM + 2
    STA      REPORT + 4
    LDA      WV_CAM + 3
    STA      REPORT + 5
    LDA      #$05                   ; x and y
    STA      REPORT
:   LDA      #$01
    STA      $0107
    RTS

; Level select: the mode menu's wait for its buttons ($E2C9, in place of LDA $F7 / AND $F5 /
; AND #$20, its BEQ kept): Right pressed moves the starting mission on (1, 2, 3, 4, then 1),
; Left back; then the game's test of Select.
wide_menu:
    LDA      PAD_PRESSED
    AND      #$01
    BEQ      :+
    INC      WV_START
:   LDA      PAD_PRESSED
    AND      #$02
    BEQ      :+
    DEC      WV_START
:   LDA      WV_START
    AND      #$03
    STA      WV_START
    LDA      PAD_HELD
    AND      PAD_PRESSED
    AND      #$20
    RTS

; A new game (the menu's start, $E32F, in place of DEC $33 / LDA $32 / BEQ, the flags kept): in the story
; game ($32 = 0) both players' records ($06AB, $06B7: their mission, then their area and the
; rest, cleared by the menu, $E2A4) start at the chosen mission; the record is loaded when the
; mission starts ($F467). The game of two players against each other keeps its arena ($E335).
wide_start:
    DEC      $33
    LDA      VERSUS
    BNE      :+
    LDA      WV_START
    AND      #$03
    STA      $06AB
    STA      $06B7
:   LDA      VERSUS
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Double Dragon (USA) widescreen hack pack.

Usage: python -I tools/build.py <Double Dragon (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed
at $C000). A hook's place is a CPU address of the fixed bank, or (16 KiB bank, CPU address). Each
hook carries the game's bytes it replaces, checked by Zaxnes before it applies them, with checks
of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when
not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the
game's free space and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/doubledragon.rs), from the game's screen data.
"""

NAME = 'Double Dragon (USA) widescreen'
SOURCE_CRC = 0x0F1CC048         # Double Dragon (USA), data without the header
# The builds: (name, region, places moved from the USA's, ca65 defines). The Japanese build has
# the USA's code where the hack hooks and checks (the same pack, by its signatures). The European
# build (PAL) has the same code moved: its fixed bank by -$0C (before $E3xx), +$19 (the main
# loop's end), +$1D (from $EC00), bank 6 by +$16 (around $8C00) and +$02 (around $B500), the
# main loop rewritten around the sprites' build; its Virtual Console release is the same code with
# an NTSC header (an NTSC pack of it).
EUROPE_PLACES = {
    0xFFEE: 0xFFEE, 0xE107: 0xE0FB, 0xE608: 0xE611, 0xFA31: 0xFA4E, (6, 0x8C1D): (6, 0x8C33),
    0xDE00: 0xDDFB,(6, 0x8863): (6, 0x8879), (6, 0xB5B1): (6, 0xB5B3),
    0xE104: 0xE0F8, 0xE5F3: 0xE5FC, 0xE651: 0xE66A, 0xE2C9: 0xE2BD, 0xE32F: 0xE323,
    0xEC6D: 0xEC8A, 0xFAB1: 0xFACE, 0xFA1F: 0xFA3C, 0xFA38: 0xFA55, 0xFA5A: 0xFA77,
    (6, 0x8C25): (6, 0x8C3B), (6, 0x8C41): (6, 0x8C57), 0xDDFB: 0xDDF6, (6, 0x886C): (6, 0x8882),
    (6, 0x8BE5): (6, 0x8BFB), 0xE656: 0xE66F, (6, 0xB5BD): (6, 0xB5BF),
}
# The Japanese prototype (Sou Setsu Ryuu, Beta) is an earlier program: the same routines at other
# places, found by their roles (each checked against the USA's bytes but for the JSR/JMP targets),
# and none for the hook of the weapons' removal at the screen's edges: its knives (types 1 and
# $0A) have none (their branch at $DDD4 / $DDD8 goes to an RTS), so they already fly off the
# picture and billy_attacks_4_3 has nothing to keep there.
BETA_PLACES = {
    0xE107: 0xE117, 0xE608: 0xE5EE, 0xFA31: 0xFA12, (6, 0x8C1D): (6, 0x8CEB),
    0xDE00: None, (6, 0x8863): (6, 0x8918), (4, 0xAA6F): (4, 0xAA71), (6, 0xB5B1): (6, 0xB51A),
    0xE104: 0xE114, 0xE5F3: 0xE5D0, 0xE651: 0xE5FC, 0xE2C9: 0xE2DF, 0xE32F: 0xE345,
    0xEC6D: 0xEBFD, 0xFAB1: 0xFA92, 0xFA1F: 0xFA00, 0xFA38: 0xFA19, 0xFA5A: 0xFA3B,
    (6, 0x8C25): (6, 0x8CF3), (6, 0x8C41): (6, 0x8D0F), 0xDDFB: 0xDE10, (6, 0x886C): (6, 0x8921),
    (6, 0x8BE5): (6, 0x8CB3), 0xE656: 0xE604, (6, 0xB5BD): (6, 0xB526), (4, 0xAA7C): (4, 0xAA7E),
}
BUILDS = {
    0x0F1CC048: (NAME, 'ntsc', {}, ()),
    0x6DCE4B23: (NAME, 'ntsc', {}, ()),
    0xA1A0C13F: ('Double Dragon (Europe) widescreen', 'pal', EUROPE_PLACES, ('EUROPE',)),
    0x6F7649BD: ('Double Dragon (Europe) (Virtual Console) widescreen', 'ntsc', EUROPE_PLACES,
                 ('EUROPE',)),
    0x41462D21: ('Double Dragon - Sou Setsu Ryuu (Japan) (Beta) widescreen', 'ntsc', BETA_PLACES,
                 ('BETA',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's core: the reset's jump after its MMC1 reset ($FFEE, JMP $FF3D): the margin
# asked for once, the path ending on the game's own cycle (src/wide.s wide_boot). With every
# option off the pack costs the game no other cycle.
CORE_HOOKS = [
    (0xFFEE, '4c 3d ff', lambda s: jmp(s['wide_boot'])),
]
# The widescreen's patches of the margin_enemies component: (place, the game's bytes, the new
# bytes). Every NMI's read of $2002 after the sprites' DMA ($E107, a nested NMI's too): the
# frame's settings.
HOOKS = [
    (0xE107, 'ad 02 20', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (their bit read by the code; a margin of 0: the game's
    # results): the sprites' build's start (the second page cleared) and a sprite it leaves out,
    # the enemies' removal band (bank 6), the weapons in flight's removal at the edges.
    (0xE608, '20 b1 fa', lambda s: jsr(s['wide_spr_start'])),
    (0xFA31, 'a9 f8 9d 00 02 d0 22', lambda s: jmp(s['wide_hidden'])),
    ((6, 0x8C1D), 'd0 22 a5 25 c9 c0 b0 1c', lambda s: jsr(s['wide_band']) + bytes([0xB0, 0x1F])),
    # Billy's attacks (billy_attacks_4_3, its bit read there): a weapon in flight keeps its thrower
    # in $039E,X until it lands, read there to know a player's.
    (0xDE00, 'b5 62 30 f7', lambda s: jmp(s['wide_fly'])),
    # Asleep enemies (margin_freeze, its bit read by the code): the waiting enemies' trigger by
    # their screen x (bank 6 $8863, BNE / LDA $15 / CMP $03CC,X / BCS): with margin_freeze off,
    # moved out by OM as the band's triggers.
    ((6, 0x8863), 'd0 09 a5 15 dd cc 03 b0 02', lambda s: jsr(s['wide_trigger']) + bytes([0xB0, 0x06])),
]
# The game's code the hack relies on: (place, length): the NMI's scroll write, the sprites'
# build and its "left out" and "placed" ends, the band's removal and its next test, the
# weapons' removal, the triggers' answers, the main loop's wait.
CHECKS = [(0xEC6D, 0x0C), (0xFAB1, 0x03), (0xFA1F, 0x12), (0xFA38, 0x05), (0xFA5A, 0x05), ((6, 0x8C25), 0x02),
          ((6, 0x8C41), 0x02), (0xDDFB, 0x05), ((6, 0x886C), 0x04), ((6, 0x8BE5), 0x08), (0xE656, 0x05)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: a hit's damage (bank 4, LDA $03B4,X ... LDA #0, then STA $03B4,X) and the
    # other damage path (bank 6, LDA $03B4,Y ... LDA #0) are none for a player; the falls stay
    # deadly.
    ('invincible', 'Invincible (falls still kill)', 'Invincible (les chutes tuent toujours)', [
        ((4, 0xAA6F), 'bd b4 03 f0 0b 38 fd d0 03 b0 02 a9 00',
         lambda s: jsr(s['wide_hit']) + jmp(address((4, 0xAA7C)))),
        ((6, 0xB5B1), 'b9 b4 03 f0 0a 38 e5 2d b0 02 a9 00',
         lambda s: jsr(s['wide_hit_y']) + jmp(address((6, 0xB5BD)))),
    ]),
    # No slowdown: the play NMI's sprites' DMA (JSR $FE14): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE104, '20 14 fe', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's scroll of the next picture (JSR $EC08), kept; reported
    # at the main loop's wait for the NMI (LDA #$01 / STA $0107), each frame of play.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE5F3, '20 08 ec', lambda s: jsr(s['wide_cam_keep'])),
        (0xE651, 'a9 01 8d 07 01', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the mode menu's test of Select (LDA $F7 / AND $F5 / AND #$20) and its start
    # of a story game (DEC $33 / LDA $32 / BEQ): the players' records given the chosen mission.
    ('level_select', 'Level select (Right on the mode menu: next starting mission)',
     'Choix du niveau (Droite sur le menu des modes : mission de départ suivante)', [
         (0xE2C9, 'a5 f7 25 f5 29 20', lambda s: jsr(s['wide_menu'])),
         (0xE32F, 'c6 33 a5 32 f0 0b', lambda s: jsr(s['wide_start']) + bytes([0xF0, 0x0C])),
     ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, the last one fixed at $C000).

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


def address(place):
    """The CPU address of a USA place in the build being made."""
    place = BUILD[2].get(place, place)
    return place[1] if isinstance(place, tuple) else place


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
    code, sym = assemble(extra + list(BUILD[3]))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name, region, moved, _ = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        if place in moved and moved[place] is None:
            return                      # a place this build has no counterpart of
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
    margin = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    for place, original, new in HOOKS:
        hook(margin, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps in its RAM only the frame's settings, the level select's choice and
    # the smooth scrolling's camera).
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
