# The Goonies II (USA): the widescreen hack

This document describes completely the modification of *The Goonies II (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

Studied from a byte-identical disassembly made locally (`goonies2wide/disasm/zaxnes-local`, its
`HANDOFF.md` and `ram.inc`; the code it leaves as data was read with a small disassembler of the
probes). Every fact below was confirmed at run time with the probe (`goonies2wide/probes`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Goonies II, The (USA)*, UNROM (mapper 2), 128 KiB PRG in eight 16 KiB banks (bank 7 fixed at `$C000`), CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `999577B6` |
| Pack | `goonies2-widescreen.zxpk` (format 2, NTSC, mapper 2) |
| Other builds | *Goonies II, The (Europe)* `8897A8F1`: `goonies2-europe-widescreen.zxpk` (PAL); *Goonies 2 - Fratelli Saigo no Chousen (Japan)* `92F04530`: `goonies2-japan-widescreen.zxpk` (section 6) |
| Margins | the decoder `wide_decode/goonies2.rs` (the game's ring of nametables, limited to the area) |
| Changes | new code in the zone fantôme (`$2000`, the extension's registers and RAM at `$3000`-`$3FFF`), hooks in banks 0, 2, 6 and the fixed bank; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **Frame.** The main loop (`$C072`: `LDA $02 / SEC / ADC $0F / STA $0F / JMP $C072`) only stirs a
  random number `$0F` until the next NMI. The NMI (`$C07C`) does the OAM DMA, the status bar and
  its sprite 0 split (`$C10E`), the sound, the pads (`$D18F`: `$04` newly pressed, `$06` held; A
  `$80`, B `$40`, Select `$20`, Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01`), the
  sprite build (bank 2 `$A3CC`) and the frame's logic (`$CCFC`), then `$C47D`; a frame whose NMI
  finds the last one busy (`$03`) only scrolls. `$02` counts the logic's frames.
- **Modes.** `$00` = 5 is the game (`$E013`); `$1C` is its view, 3 the side view (`$E257`), 5 the
  first-person rooms behind the doors, 0-2 an area's load. In the side view Start opens the
  inventory (`$E2A8`, `$049E` = 1) and Select pauses (`$E3B8`, `$15`).
- **Camera.** `$30:$2F:$2E` (pages, pixels, fraction), moved by bank 6 `$8651` and kept within the
  area's pages `[$6A, $6B - 1]` (`$8710`, `$872B`): `$F548` reads them from the table `$F564`
  for the world `$20` and the area `$3D`. The play loop copies it into the scroll (`$E05B`: `$12`,
  `$10` bit 0) that the next NMI writes under the status bar; `$4F:$4E` is the frame's motion
  (old less new).
- **Background.** On entering an area the game draws the whole ring of two nametables; while it
  scrolls it draws the next block of four columns 96 to 128 pixels past the right edge (scrolling
  right) or 128 to 160 past the left one (scrolling left), measured with the probe's nametable
  log. The ring so holds at least 96 pixels on each side, drawn as the game draws them (doors,
  locks and things included).
- **Objects.** 18 slots of parallel tables: Mikey is slot 0, his attacks 1-4 (bank 6 `$9339`: the
  kick and the yo-yo beside him, the slingshot's stone and the bomb, removed at the screen's edges
  `$91C0`), the things 5-7, the enemies 8-15. An object's x is its place on the screen `$035A,X`
  with a page bit `$0300,X` bit 0 (on the other page: past the right edge below 128, before the
  left one from 128); bit 7 hides an object of the screen near its edges (x below 8 or from
  `$F8`). The object loop (bank 0 `$8026`, slots 5-15) calls each type's handler (the table
  `$8046`), then `$80E9` moves it with the camera (the page carried) and removes it 64 pixels out
  (x in `[$40, $C0)` on the other page, `$812B`), `$F014` animates it, `$80D8` tests the
  collisions every fourth frame (`$B092`: Mikey's touch and his attacks, only for an object whose
  `$0300,X` bits 0 and 7 are clear). The sprite build draws the slots whose `$0300,X` is 0 (bank
  2 `$A3EA`), each sprite's x the object's plus the frame's signed offset (`$A499`).
- **The area's lists.** List A (bank 0 `$83BA`, every 32 frames, the table `$87EB`): an entry
  (four bytes: x / 8, y, type, slot in bits 6-7) whose column is on the screen, `(camera,
  camera + 32]`, is made in its slot (8 + its bits) when free and its timer `$049E,X` out; one made
  near Mikey is taken away again (`$841F`). List B (bank 0 `$852E`, the table `$8843`, slots 12 +
  its bits): the next entry is read once as it reaches the edge the camera scrolls toward
  (`$856C`, `$8580`), its slot taken or not. List C (bank 0 `$B711`, slots 5-7, three-byte entries
  of x / 16, y, type: the things `$38`-`$3A`): an entry is made once its x is within `[camera +
  16, camera + 240]`. Type 7 (`$9674`) waits 32 pixels past the right edge and swoops onto the
  screen from there, again and again; type 8 (`$9772`) starts at the mirror of its place.
- **Damage.** An enemy's touch and the hurting places take energy `$0503` at bank 0 `$B171`
  (`SBC $68`; `$B14E` and the environment's `$B49F`), a bomb's blast near Mikey at bank 6 `$9221`
  (`SBC $38`); at 0 the life is lost (`$B3AB`, `$CF2B`: `DEC $22`). A fall into a pit is a life
  lost at once (bank 6 `$8141`, y from `$E0`).
- **Areas.** A world `$20` (0-3) has up to twelve areas `$3D`; the game restarts an area after a
  lost life from the first restart point past Mikey's page (`$D22F`, the table `$D276`: page and
  y / 16, x / 16, into `$59` and `$58`), through the view 0 and the mode 4 (`$CF2B`, `$CF10`).

## 3. The hack

No code of the pack runs in a frame while every option is off: the core is the reset vector alone
(`wide_boot`: the margin asked for once, its 14 cycles more ending the reset's wait for the vblank
on the game's own cycle). Each option is a component of the pack, applied only while it is on;
the widescreen options' code (bits 0 and 5-10) is in the `margin_enemies` component and reads
their bits.

**The margins** (A1) are the decoder's: in the side view's playfield, the ring's columns up to 96
pixels on each side, as far as the area's pages go (none past its first or last page); nothing
beside the status bar (the rows above line 44), nor in any other view (title, maps, the
first-person rooms, the inventory), which have no world around them. The objects' margin OM is
the host's margin, at most 88 (the band on the other page below needs it), in the side view only.

| Place | The game's | The hack's |
|---|---|---|
| `$FFFC` | the reset vector (`$C008`) | `wide_boot`: the margin 88 asked for, then the game's reset |
| bank 2 `$A3CC` (`LDA #$00 / STA $6D`) | the sprite build's start | `wide_spr_start`: the high bytes kept per sprite page (`$5007` bit 5, `$500C` = 2), OM, the band, the CPU time, the slotless capture |
| bank 2 `$A3EA` (`LDA $0300,X`) | the draw's test | `wide_vis`: an object of the screen (its edge bit ignored) or of the other page within the margin drawn, its page kept; the tint of an asleep one |
| bank 2 `$A499` (`CLC / ADC $6A / STA $0203,X`) | a sprite's x | `wide_sx`: the x and its high byte; past the margin hidden |
| bank 2 `$A429` (`LDX $6C / LDY $6F`) | the build's end | `wide_sl_draw`: the slotless sleepers' pictures |
| bank 0 `$812E` (`CMP #$40 / CMP #$C0`) | the removal band | `wide_far`: `[OM + 32, 224 - OM)` |
| bank 0 `$803E` (`LDA $03C6,X`), `$80CF` (`JSR $F014`) | the handler's call, the animation | `wide_ai`, `wide_anim`: an asleep enemy not run nor animated |
| bank 0 `$83D4`-`$83E4`, `$83F4` | list A's window | `wide_lista`, `wide_lista_end`: `(camera - OM / 8, camera + 32 + OM / 8]`; `reserve_scan` |
| bank 0 `$8417` (`LDA $03C6,X / BNE / JSR $8467`) | list A's entry | `wide_entry_a`: the game's window, the game's spawn; a margin's entry made without the timer (asleep), unless a record or a slot the game's window waits for |
| bank 0 `$84A7` | the spawn's x | `wide_spawnx`: with OM the page from the entry's 16-bit x; the sleep's fields |
| bank 0 `$856F`, `$8583` (`JSR $8656`) | list B's reads | `wide_bcol_r`, `wide_bcol_l`: the camera's column ± OM / 8 |
| bank 0 `$859C` (`LDA $03C6,X`) | list B's slot | `wide_entry_b`: a margin's read asleep; refused for its slot, a record; the game's read takes the slot of an asleep margin's enemy (reserve) |
| bank 0 `$852E` (`LDA $4E / CLC / ADC $60`) | list B's motion | `wide_b_retry`: the records tried again, `slotless_wake` |
| bank 6 `$91C0` | a shot's camera move and edge test | `wide_shot` |
| bank 0 `$B0A6`, `$B282` | the collisions' test, the shots' distance | `wide_hitgate`, `wide_hitdx` |
| bank 0 `$969C` (`LDA #$20 / STA $035A,X`) | type 7's waiting place | `wide_edge7` |
| bank 0 `$B711`, `$B71A`, `$B6E4`, `$B7A1` | list C's window and the thing's page | `wide_cwin_lo` (with `listc_retry`), `wide_cwin_hi`, `wide_citem` |
| bank 0 `$B776` (`LDX #$05` ... `RTS`) | list C's slot search | `wide_c_slot`: refused with a margin, a record |
| bank 0 `$8276`, `$828A` | the thing `$39`'s turn back off the screen | `wide_turn_l`, `wide_turn_r` |
| bank 0 `$94AF`, `$97D8` (`JSR $9887`) | the distance to Mikey | `wide_mdx` |
| `$C0BC` (`JSR $C47D`) | the NMI's last call | `wide_clock` (no_slowdown): 255 lines |
| `$E01B` (`JSR $E05B`) | the camera's copy | `wide_smooth` (smooth_scroll) |
| `$E3C0` (`LDA $04 / LDY $15`) | the pause's test | `wide_level` (level_select) |
| bank 0 `$B175`, bank 6 `$9225` | the energy's loss | `SBC #$00` (invincible) |

- **Enemies in the margins** (A2, `margin_enemies`). The objects past the screen's edges are drawn
  in the margins and kept until OM + 32 pixels out; list A's window and list B's reads are moved
  out by OM / 8 columns, list C's window by OM. A margin's object has its page bit set, so the
  game's own collision gate keeps it away from Mikey (who never leaves the screen) as the
  original's off the screen. An entry made near Mikey is still taken away by the game's own test
  (`$841F`), which only the game's window reaches. With OM = 0 every hook gives the game's
  results.
- **Asleep** (A3, `margin_freeze`, tint `margin_freeze_tint`). An enemy the hack makes in a margin
  runs its first frame (its handler's start and its first picture), then neither its handler nor
  its animation runs until its list entry reaches the place the game makes it (list A: its column
  in `(camera, camera + 32]`; list B: its column at the game's own edge), or its type changes (a
  hit with the attacks reaching the margins, its removal). Its sprites are greyed with the tint
  (`$5101 + 4n` bit 0). This is the game's own rule: it makes nothing off the screen.
- **Mikey's attacks** (A4, `mikey_attacks_4_3`). On: as the original (his stones and bombs removed
  at the screen's edges, an enemy off the screen untouchable). Off, with a margin: a shot flies on
  into the margins, its page carried in `$0300,X` bit 0 (its own move over an edge seen from its
  last x), until it leaves the wide view; an enemy off the screen is tested against the shots only
  (`wide_hitgate` goes to the shots' part `$B230`), the distance on 16 bits (`wide_hitdx`). The
  kick and the yo-yo stay within 29 pixels of Mikey, on the screen.
- **Edge spawns** (A5, `margin_edge_spawns`). Type 7, the swooping enemy, waits 32 pixels past the
  right edge between its swoops; with the option it waits 16 pixels past the wide view's (32 at
  least), unseen, inside the band that keeps it.
- **Reserve** (A6, `margin_reserve`). Each entry has its own slot: a margin's entry of list A is not
  made while an entry of the game's window waits for the same slot; an asleep margin's enemy gives
  its slot back to an entry the game makes (list A's window, `reserve_scan`; list B's own read,
  `wide_entry_b`), its entry made again later; a list B entry refused for its slot at the wide
  edge is kept in a record and tried each frame until it reaches the game's edge, where the game
  tries it last (the game reads an entry once). List C (the things, slots 5-7): the game drops an entry it finds no slot for (bank 0
  `$B77D`-`$B782`, its pointer `$51` already past it; the left path from `$B7AF` the same). Its
  things `$39` and `$3A` walk (`$8325`), so with the window and the band widened the three slots
  can be held by things the original had not made yet or had already removed: an entry refused
  with a margin is kept in one of 4 records (`wide_c_slot`, in place of the slot search
  `$B776`), tried again each frame at list C's start (`listc_retry`) while it is in a margin, a
  last time once it reaches the game's own window (camera + 240, or + 16 on the left), then
  dropped as the game drops it; dropped too with another area or once the game's pointers
  `[$50, $51)` no longer hold it (the game reads it again then). The thing `$39` turns back 8
  pixels within the game's band off the screen (`$8271`-`$8293`: x in `[$C0, $C8)` or
  `[$38, $41)` on the other page); the hack moves that limit with its band (`wide_turn_l`,
  `wide_turn_r`: `[224 - OM, 232 - OM)`, `[OM + 24, OM + 33)`), so it no longer turns in mid-margin.
- **The game's own limits kept** (`margin_enemies`). A margin's entry of list A is made only once
  its slot's respawn timer `$049E,X` is out (the game counts it down in its own window only,
  `$847C`): a killed enemy is not made again at once in a margin. Types 8 and `$1F` mirror their
  x on their first frame (`$9784`: x = -x, a place that only means something on the screen): read
  in a margin they are kept in a record and made at the game's own edge (`deferred_b`), as in the
  original. An object the hack keeps between the original's band (64 pixels out) and its own gives
  its slot back when the game makes an entry there (list A's window, list B's own read and its
  records' last try, the reserve's scan: `past_band`). The distance to Mikey of types 5 and 8
  (`$94AF`, `$97D8`, `JSR $9887`) is taken on 16 bits for an object of a margin (`wide_mdx`).
- **The sprite page.** The objects of the margins are drawn after the screen's, by a second pass
  at the build's end (`wide_sl_draw`, from a slot turned each frame), only while the page has room
  for their sprites (`$6F`): the game's build never checks its count and would wrap over Mikey's
  sprites past 59.
- **Slotless sleepers** (A6, `margin_freeze_slotless`). An asleep enemy's picture (its x in the
  area, y, frame, attribute, flip) is kept in one of 8 records and its slot freed at the next sprite
  build; the build draws the records after the game's objects through the game's own object draw
  (`$A453`), only while spare sprites remain (no object of the screen is pushed out of the page).
  A list A record gives way when its column reaches the game's window (the game's scan makes it
  there, as in the original); a list B record is made by the game's spawn at the game's edge. A
  scan never makes an entry that is a record.
- **No slowdown** (A8): 255 lines at the NMI's last call. Off, the margins' code asks for its own
  lines each frame, measured in busy scenes from saved states (2000 frames, the same inputs,
  nothing pinned; the frames on which the side view's counter `$02` does not advance): USA and
  Japan 64 with an objects' margin and 16 without (the original 0 and 0 lag frames; 32 and 16
  gave 9 and 0), Europe (PAL) 47 and 14 (a scene where the original lags 10: 8 and 10; 16 and 4
  gave 77 and 16). The game's
  wait is the catalogue's `idle_loop` (`$C072`-`$C079`), where Zaxnes ends the overclock.
- **Smooth scrolling** (A9): the scroll the next NMI writes (`$12`, `$10` bit 0) and the
  fraction `$2E`, reported at the copy `$E05B` (its result is the next picture's scroll), in the
  side view only.
- **Level select** (A10): the game has no stages: its areas are joined by doors and ladders. In
  the side view, Right or Left held and Select pressed (an edge of the held pad `$06`, not the
  pause's newly pressed byte; the Select eaten so that the game does not pause) goes to the next or
  previous area of the world, entered at its first restart point the way the game restarts an area
  after a lost life, without the life and the energy. The game's flags (keys, Goonies freed,
  items) are not changed.
- **Invincible** (A7): the two losses of energy made 0 (`SBC #$00`); Mikey is still knocked back.
  A fall into a pit still loses a life (its label says so).

Not here, for this game:

- the margins of the first-person rooms, the maps, the title and the inventory stay empty: they
  are fixed pictures with no world beside them (the decoder hands nothing there);
- the background margin is the ring's 96 pixels (the game draws nothing farther), the objects'
  88 (the band on the other page, `[OM + 32, 224 - OM)`, is empty past 96).

## 4. Options

| Bit | Key | Label | Default |
|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on |
| 1 | `invincible` | Invincible (pits still kill) / Invincible (les trous tuent toujours) | off |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off |
| 4 | `level_select` | Level select (hold Right / Left, press Select: next / previous area) / Choix du niveau (Droite / Gauche tenu, Select : zone suivante / précédente) | off |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis endormis dans les marges | off |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis endormis en gris | off |
| 7 | `mikey_attacks_4_3` | Attacks limited to 4:3 / Attaques limitées au 4:3 | off |
| 8 | `margin_edge_spawns` | Swooping enemies wait past the widescreen edge / Ennemis plongeurs en attente au-delà du bord du widescreen | on |
| 9 | `margin_reserve` | Extra room for the margins' enemies / Place en plus pour les ennemis des marges | on |
| 10 | `margin_freeze_slotless` | Asleep enemies take no slot (pictures until they wake) / Ennemis endormis sans case (images jusqu'au réveil) | off |

## 5. Checks

- Margins: walking through area (0, 2) and the areas of the level select, the margins continuous
  with the screen, empty past the area's pages and beside the status bar (pictures in
  `probes/`).
- Objects (margin 128, every option on): list A's entries made at x 288 and 336 asleep (their
  slots' sleep 1 and `$22`), grey, captured as records (`$52A6`, `$52A7` holding their entries) and
  never made twice; list B's type `$27` read at x -71, a record, made by the game's spawn at x 2 at
  frame 1722 as in the original run (frame 1722, x 2).
- Parity: every option off at margin 0, 6000 frames from power-on (walking, jumping, kicking, a
  life lost), the RAM equal to the unpatched game's (`PATCH=0 OPTS=0`) at each of 60 frames, the
  stack included. With `margin_enemies` and the widescreen options on at margin 0, the RAM differs
  from frame 1505 on through the idle loop's random number only: the hooks' cycles change how often
  the main loop stirs `$0F`, and the first difference is an enemy's timer taken from `$0F`
  (bank 0 `$9183`); a first run found the removal band's carry wrong at margin 0 (`$812E`), fixed.
- Invincible: 6000 frames, the energy kept at 32 and the 3 lives (without it: down to 12 and a
  life lost).
- Level select: from area 2, Right + Select: `$3D` 3, then 4, Mikey on the ground at the area's
  first restart point.
- Smooth scrolling: `SMOOTHLOG` over 2400 frames, the reported camera equal to the playfield's
  scroll on all 627 moving frames, at margins 128 and 0.
- After the judge's first round (the respawn timer, types 8 and `$1F`, list C's records, the
  band's slot give-back, the second sprite pass, the 16-bit distance, the CPU lines): parity
  again exact in the three builds (every option off, margins 0 and 128, 6000 frames); every option
  on at margin 128, 6000 frames played in the three builds, an enemy of the left margin drawn by
  the second pass (USA frame 1300); from `a3.st` (world 0, area 3) walking left, list B's type 8
  read at the wide edge is made at the game's own edge, mirrored to x 255 at camera 446 as the
  game does.
- Mikey's attacks, in play (area 2, the slingshot given by RAM: `$0517` = 1, `$050E` its stones;
  the bombs: `$0518` = 1, `$0501` their count, Up + B): an enemy held at x -48 in the left margin
  (slot 11, `$0365` = `$D0` with its page bit). Option off: the stone flies on past the edge
  (`$035B` `$04`, then `$FE` with its page bit) and kills it at x -41 (its type `$01` to `$40`);
  a bomb set at x -40 in the margin kills it with its blast. Option on: the stone is removed at the
  edge (x 7), the bomb's blast does not reach it. The enemy held at the same 8-bit x on the screen
  (x 208, page bit clear): neither the stone flying through the left margin (removed at x -98, past
  the wide view) nor the bomb's blast at x -40 touches it.

## 6. Other builds

Each place of the pack was found in the other builds by its role: its instructions (16 bytes at
least) with the operands that may move masked (ROM addresses, branch offsets), searched in the
build, its own bank first (`probes/portscan.py`); the tables and routines the code reads or calls
by their users' instructions (`probes/portref.py`). Banks 0 and 2 are the USA's byte for byte and
the RAM is the same, so every hook of the objects is at the USA's place; the fixed bank is
shifted. Each build has its own pack (`tools/build.py` `BUILDS`, its places moved, `wide.s`
assembled with `-D EUROPE` or `-D JAPAN`), its catalogue entry and its decoder (the area table's
place).

| Place (USA) | Europe | Japan |
|---|---|---|
| `$C0BC` `JSR $C47D` (no_slowdown) | `$C0BC` `JSR $C484` | `$C0BC` `JSR $C47D` |
| `$E01B` `JSR $E05B` (smooth_scroll) | `$E022` `JSR $E062` | `$DF5D` `JSR $DF9D` |
| `$E3C0`, `$E3C4` (level_select) | `$E3C7`, `$E3CB` | `$E302`, `$E306` |
| bank 0 `$80CF` `JSR $F014` | `JSR $F01B` | `JSR $EF56` |
| bank 6 `$91C0`, `$9225` | the same | `$91B6`, `$921B` |
| the restart points `$D276`, the areas' pages `$F564` | `$D27D`, `$F56B` | `$D1BC`, `$F4A6` |
| the area restart `$CF10` (checked) | `$CF17` | `$CE56` |
| the main loop's wait `$C072` | the same | the same |

- *Goonies II, The (Europe)* (`8897A8F1`, PAL): `goonies2-europe-widescreen.zxpk`, a PAL pack;
  the fixed bank 7 bytes later from `$C0BD` on.
- *Goonies 2 - Fratelli Saigo no Chousen (Japan)* (`92F04530`): `goonies2-japan-widescreen.zxpk`;
  the fixed bank `$BA` to `$BE` bytes earlier from `$CE00` on, bank 6's shots `$0A` earlier.
- Checked for both: every part of the pack found (19 + 23 + 5 places, `PACKDBG`); 6000 frames
  from power-on with the same inputs as the USA's parity run (title, area 2, a life lost), every
  option off, at margins 0 and 128: the RAM (stack included), the PRG-RAM and the nametables
  equal to the build without the pack (`PATCH=0 OPTS=0`) at each of 60 frames. Every option on at
  margin 128: the margins drawn, an enemy walking into the left margin drawn there (frame 1330);
  invincible kept the energy at 32 over the 6000 frames (without it: Europe down to 4 and a life lost, Japan down to 12);
  the level select from area 2 gave area 3, then 2 again; the smooth report equal to the
  playfield's scroll on every moving frame (596 and 606 of 2400); the CPU lines (no_slowdown off) measured
  as in section 3 (A8); the slingshot's stone flew
  into the left margin and killed an enemy there with the option off, and was removed at the edge
  with it on.
- The Japanese sample and the fan hacks (MMC3, MMC5, SRAM editions) are other games for the pack.

### A. `src/wide.s`

```asm
; The Goonies II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's own tables). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/goonies2.rs): the ring of
; two nametables the game keeps drawn 96 pixels and more past each edge, as far as the area goes.
;
; The game's logic runs in its NMI ($C07C: the sprite build in bank 2 $A3CC, then the frame's
; logic $CCFC); the main loop ($C072) only stirs a random number ($0F) until the next NMI. The
; margin is asked for once, at the reset: no other code of the pack runs while its options are
; off. Each option's code is a component of the pack applied only while the option is on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 88            ; the objects' band on the other page (see below) allows 88
.endif

; The game. The other builds (-D EUROPE, -D JAPAN, tools/build.py BUILDS) have the same banks 0
; and 2 and the same RAM; their fixed bank (and Japan's bank 6) is shifted in places: the places
; of the fixed bank this code calls or reads are theirs below.
RESET_GO        = $C00A         ; the reset after its CLD and SEI: the waits for the vblank
.if .defined(EUROPE)
NMI_LAST        = $C484         ; (Europe: 7 bytes later from $C0BD on)
CAMERA_COPY     = $E062
.elseif .defined(JAPAN)
NMI_LAST        = $C47D         ; (Japan: $BA to $BE bytes earlier from $CE00 on)
CAMERA_COPY     = $DF9D
.else
NMI_LAST        = $C47D         ; the NMI's last call
CAMERA_COPY     = $E05B         ; the play loop's copy of the camera into the scroll
.endif
GAME_MODE       = $00           ; 5: the game
VIEW            = $1C           ; 3: the side view
SCROLL_X        = $12           ; the playfield's scroll the next NMI writes
PPU_CTRL        = $10           ; bit 0: its nametable
CAMERA_FRACTION = $2E           ; the camera's fraction ($30:$2F:$2E)

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $C008, the game's CLD and SEI): the game's
; CLD and SEI, the margin asked for, then the game's reset. Its waits for the vblank poll $2002
; every 7 cycles (LDA 4, BPL 3); this path takes 14 cycles more than the game's CLD and SEI
; (LDA # 2, STA 4, NOP 2, BIT 3, JMP 3): the wait ends on the same cycle, and the game runs as
; without the hack from there.
wide_boot:
    CLD
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_GO

; No slowdown (the component no_slowdown): the NMI's last call ($C0BC, in place of JSR $C47D), the
; frame's logic done: nearly a frame more of CPU time (overclock 255) for the next one.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      NMI_LAST

; Smooth scrolling (the component smooth_scroll): the play loop's copy of the camera ($E01B, in
; place of JSR $E05B): the scroll it sets is the one the next NMI writes under the status bar, the
; picture the next frame shows. In the side view only ($00 = 5, $1C = 3; the other views, the
; maps and the menus report nothing): x = the scroll $12, its page the nametable $10 bit 0, the
; fraction the camera's $2E.
wide_smooth:
    JSR      CAMERA_COPY
    LDA      GAME_MODE
    CMP      #$05
    BNE      @done
    LDA      VIEW
    CMP      #$03
    BNE      @done
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      PPU_CTRL
    AND      #$01
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
@done:
    RTS

; Level select (the component level_select): the play loop's test of the pause ($E3C0, in place of
; LDA $04 / LDY $15; the BNE to the paused frame kept). The game pauses with Select ($04 bit 5);
; in the side view, Select pressed (edge of the held pad $06, kept in WV_SELECT) with Right held
; goes to the next area of the world ($3D + 1; past the last, the first), with Left held to the
; previous one, the Select eaten. The area is entered the way the game restarts one after a life
; is lost ($CF2B, without the life and the energy): the area $3D, the entry point the first of
; the area's restart points (the table $D276: y / 16 in the low nibble, x / 16, into $59 and $58),
; the music reloaded ($21 = $FF), the view reset ($1C = 0) and the game mode 4 for $1A frames
; ($CF10, then $D16B). The game's flags (keys, Goonies freed, items) are not changed.
WV_SELECT       = EXT + $2F5
.if .defined(EUROPE)
RESTARTS        = $D27D
AREA_BOUNDS     = $F56B
.elseif .defined(JAPAN)
RESTARTS        = $D1BC
AREA_BOUNDS     = $F4A6
.else
RESTARTS        = $D276         ; the restart points' table, per world and area
AREA_BOUNDS     = $F564         ; the areas' pages, per world
.endif
wide_level:
    LDA      $06
    AND      #$20
    TAY
    EOR      WV_SELECT
    STY      WV_SELECT
    AND      WV_SELECT
    BNE      :+
    JMP      @game                  ; not newly held
:   LDA      $15
    BEQ      :+
    JMP      @game
:
    LDA      GAME_MODE
    CMP      #$05
    BNE      @game
    LDA      VIEW
    CMP      #$03
    BNE      @game
    LDA      $06
    AND      #$03
    BEQ      @game
    LSR      A                      ; carry: Right
    LDA      $3D
    BCC      @previous
    CLC
    ADC      #$01
    JSR      area_valid
    BCS      @go
    LDA      #$00
    BEQ      @go
@previous:
    SEC
    SBC      #$01
    BCS      @go
    LDA      #$00                   ; before the first: the last
:   CLC
    ADC      #$01
    JSR      area_valid
    BCS      :-
    SEC
    SBC      #$01
@go:
    STA      $3D
    LDA      $20                    ; its first restart point
    ASL      A
    TAY
    LDA      RESTARTS,Y
    STA      $68
    LDA      RESTARTS + 1,Y
    STA      $69
    LDA      $3D
    ASL      A
    TAY
    LDA      ($68),Y
    STA      $6A
    INY
    LDA      ($68),Y
    STA      $6B
    LDY      #$00
    LDA      ($6A),Y
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      $59
    INY
    LDA      ($6A),Y
    STA      $58
    LDA      #$FF                   ; the game's restart of an area
    STA      $21
    LDA      #$00
    STA      $051F
    STA      $42
    STA      VIEW
    STA      $0532
    STA      $0534
    STA      $16
    LDA      #$18
    STA      $1A
    LDA      #$04
    STA      GAME_MODE
    LDA      $04                    ; the Select eaten
    AND      #$DF
    STA      $04
@game:
    LDA      $04
    LDY      $15
    RTS

; Is area A of the world $20 one (its pages [first, end) a run of the world's eight)? Carry set
; when it is; A kept.
area_valid:
    STA      WV_T
    LDA      $20
    ASL      A
    TAY
    LDA      AREA_BOUNDS,Y
    STA      $68
    LDA      AREA_BOUNDS + 1,Y
    STA      $69
    LDA      WV_T
    ASL      A
    TAY
    LDA      ($68),Y
    STA      WV_T2
    INY
    LDA      ($68),Y
    CMP      #$09
    BCS      @no
    CMP      WV_T2
    BEQ      @no
    BCC      @no
    LDA      WV_T
    SEC
    RTS
@no:
    LDA      WV_T
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies; the other widescreen options' bits are
; read by its code).
;
; An object's x is its place on the screen ($035A,X) with a page bit ($0300,X bit 0): on the
; other page it is past the right edge below 128, before the left one from 128. The object loop
; (bank 0 $8026, slots 5-15) moves it with the camera ($80E9: the camera's motion $4F:$4E, the
; page carried over) and removes it once it is 64 pixels out (x in [$40, $C0) on the other page,
; $812B); bit 7 of $0300,X hides an object of the screen near its edges (x below 8 or from $F8).
; The sprite build (bank 2 $A3CC) draws the objects whose $0300,X is 0, and the collisions (bank 0
; $B092) take only those whose bits 0 and 7 are clear: an object off the screen never touches
; the player nor his attacks.
;
; The game makes its enemies from two lists of the area: list A (bank 0 $83BA, every 32 frames)
; makes an entry whose column is on the screen, in its slot (8 + bits 6-7 of its fourth byte)
; when free and its timer ($049E,X) is out; list B (bank 0 $852E) reads the next entry as it
; reaches the edge the camera scrolls toward, in its slot (12 + its bits), once.
;
; The hack: the objects' margin OM (the host's margin, at most MAX_MARGIN, in the side view only;
; 0 elsewhere); the removal band moved out to [OM + 32, 224 - OM); the objects of the margins
; drawn there, each sprite given its x's high byte; list A's window and list B's read-ahead moved
; out by OM. With OM = 0 every hook gives the game's results.

WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n + 1
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: mikey_attacks_4_3
;
; The scanlines of CPU time the hack's work takes (without no_slowdown), with an objects' margin
; (HACK_LINES) and without (HACK_LINES_0): measured in busy scenes, 2000 frames from saved states
; (area 2, area 3) with the same inputs and nothing pinned, the frames on which the side view's
; counter $02 does not advance compared with the original's. USA: the original 0 and 0; 32 and
; 16 lines gave 9 and 0, 64 and 16 give 0 and 0 (Japan: 0, 64 and 16 give 0). Europe (PAL),
; a scene where the original lags 10 frames: 47 and 14 give 8 and 10 (16 and 4 gave 77 and 16;
; one line less or more moves the count by up to 20, through the play the timing changes).
.ifndef HACK_LINES
.if .defined(EUROPE)
HACK_LINES      = 47
.else
HACK_LINES      = 64
.endif
.endif
.ifndef HACK_LINES_0
.if .defined(EUROPE)
HACK_LINES_0    = 14
.else
HACK_LINES_0    = 16
.endif
.endif

; The hack's RAM ($3200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame
WV_W            = EXT + $201    ; the same in columns of 8 pixels
WV_BASE         = EXT + $202    ; the drawn object's page: 0, 1 (right) or $FF (left)
WV_T            = EXT + $203    ; scratch
WV_FLO          = EXT + $204    ; the removal band on the other page: [FLO, FHI)
WV_FHI          = EXT + $205
WV_CAMCOL       = EXT + $206    ; list A: the camera's column, the end of the game's window
WV_OEND         = EXT + $207    ; (camera + 32, its carry), the end of the wide window
WV_OENDC        = EXT + $208
WV_LEND         = EXT + $209
WV_LENDC        = EXT + $20A
WV_TINT         = EXT + $20B    ; the drawn object is greyed
WV_NEXTSLEEP    = EXT + $20C    ; the next spawn sleeps
WV_T2           = EXT + $20D
WV_SLEEP        = EXT + $210    ; per slot (18): the type of an asleep enemy, 0 awake
WV_SKIND        = EXT + $230    ; per slot: its wake rule (SLEEP_A...)
WV_SCOL         = EXT + $250    ; per slot: its list entry's column
WV_WARM         = EXT + $270    ; per slot: the frames it runs before it sleeps
SL_SIZE         = 8             ; the slotless sleepers: the entry's offset (0: free), its wake
WV_SLOFF        = EXT + $2A0    ; rule and column, its slot, its x in the area, y, frame ($0312),
WV_SLKIND       = EXT + $2A8    ; attribute ($0324) and flip ($03D8), the area
WV_SLCOL        = EXT + $2B0
WV_SLSLOT       = EXT + $2B8
WV_SLXLO        = EXT + $2C0
WV_SLXHI        = EXT + $2C8
WV_SLY          = EXT + $2D0
WV_SLFRM        = EXT + $2D8
WV_SLATR        = EXT + $2E0
WV_SLFLP        = EXT + $2E8
WV_SLAREA       = EXT + $2F0
WV_SIX          = EXT + $2F1
WV_WANT         = EXT + $2F2    ; list A: the slots (bits 0-3: 8-11) an entry of the game's window
WV_X16          = EXT + $2F3    ; waits for; scratch for the 16-bit x's
WV_SHX          = EXT + $300    ; per slot (1-4): Mikey's shot's last x and frame
WV_SHF          = EXT + $310
WV_SENTRY       = EXT + $320    ; per slot: an asleep enemy's list entry (offset)
RB_SIZE         = 4             ; list B's records: the entry's offset (0: free), its slot, the
WV_RBOFF        = EXT + $290    ; read's direction ($61 bit 7: the right edge's), the area
WV_RBSLOT       = EXT + $294
WV_RBDIR        = EXT + $298
WV_RBAREA       = EXT + $29C
WV_RIX          = EXT + $29D
RC_SIZE         = 4             ; list C's records: the entry's index + 1 (0: free), the
WV_RCIX         = EXT + $340    ; direction ($40: 1 right, 2 left) it was read in, the area
WV_RCDIR        = EXT + $344
WV_RCAREA       = EXT + $348
WV_RCI          = EXT + $349
WV_MDRAW        = EXT + $350    ; per slot (18): the page of an object of a margin to draw (0: none)
WV_MIX          = EXT + $362    ; the second pass's slot, its first slot (turned each frame) and
WV_MROT         = EXT + $363    ; its count
WV_MCNT         = EXT + $364

PLAYER_X        = $035A
OBJ_PAGE        = $0300
OBJ_TYPE        = $03C6
OBJ_X           = $035A
OBJ_X_FRACTION  = $036C
CAMERA_X        = $2F           ; the camera $30:$2F:$2E
CAMERA_X_HIGH   = $30
LIST            = $70           ; the list's pointer and the entry's offset at a spawn
ENTRY           = $73
ENTRY_X         = $76           ; the entry's x (low byte) at a spawn
SPAWN_A         = $8467         ; list A's spawn of entry $73 into slot X (its timer first)
SPAWN           = $8481         ; the spawn's init (no timer)
LIST_B_X        = $85A4         ; list B's 16-bit x of the object just made
LIST_B          = $8641         ; list B's pointer for the area
CAMERA_COLUMN   = $8656         ; the camera's column ($30:$2F / 8), in A
LIST_A_SCAN     = $83E5         ; list A's search for the window's first entry (A: the start)
.if .defined(EUROPE)
ANIMATE         = $F01B
.elseif .defined(JAPAN)
ANIMATE         = $EF56
.else
ANIMATE         = $F014
.endif

; OM: the host's margin, at most MAX_MARGIN, in multiples of 8; 0 outside the side view.
objects_margin:
    LDA      GAME_MODE
    CMP      #$05
    BNE      @none
    LDA      VIEW
    CMP      #$03
    BNE      @none
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    RTS
@none:
    LDA      #$00
    RTS

; The sprite build's start (bank 2 $A3CC, in place of LDA #$00 / STA $6D): the high bytes kept
; per sprite page (a lag frame shows the page with those it was built with), this page's cleared,
; the objects' margin and the removal band of this frame, the CPU time.
wide_spr_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    JSR      objects_margin
    STA      WV_OM
    LSR      A
    LSR      A
    LSR      A
    STA      WV_W
    LDA      WV_OM
    BNE      @band
    LDA      #$40                   ; the game's band
    STA      WV_FLO
    LDA      #$C0
    STA      WV_FHI
    BNE      @clock
@band:
    CLC                             ; kept up to OM + 32 past the screen's edges
    ADC      #$20
    STA      WV_FLO
    LDA      #$E0
    SEC
    SBC      WV_OM
    STA      WV_FHI
@clock:
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work (Zaxnes ends them at the game's wait)
    BNE      @go
    LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
@go:
    LDA      #$00                   ; the second pass's objects, noted again by wide_vis
    LDX      #$11
:   STA      WV_MDRAW,X
    DEX
    BPL      :-
    JSR      slotless_capture
    LDA      #$00
    STA      $6D
    RTS

; The sprite build's test of the object ($A3EA, in place of LDA $0300,X; its BNE to the next
; object kept): Z set to draw. Off (OM = 0), the game's. On, an object of the screen's page (its
; edge bit 7 ignored) is drawn; one of the other page within the margin and a sprite's 16 pixels
; is skipped here and noted with its page (WV_MDRAW), drawn by the second pass at the build's end
; (wide_sl_draw) in the sprites left, so that the margins never push the screen's sprites out of
; the page; bits 1-6 of $0300,X (the game's own hiding) still skip it. Mikey's
; attacks (slots 1-4) keep the game's test while mikey_attacks_4_3 is on.
wide_vis:
    LDA      #$00
    STA      WV_BASE
    STA      WV_TINT
    LDA      WV_OM
    BEQ      @game
    CPX      #$01
    BCC      @wide
    CPX      #$05
    BCS      @wide
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @game
@wide:
    LDA      OBJ_PAGE,X
    BEQ      @draw
    AND      #$7E
    BNE      @skip
    LDA      OBJ_PAGE,X
    LSR      A
    BCC      @draw                  ; the screen's page, near an edge
    LDA      OBJ_X,X
    BMI      @left
    LDA      WV_OM                  ; right: x below OM + 16
    CLC
    ADC      #$10
    CMP      OBJ_X,X
    BCC      @skip
    BEQ      @skip
    LDA      #$01
    BNE      @page
@left:
    CLC                             ; left: x + OM + 16 past 255
    ADC      WV_OM
    BCS      @in
    ADC      #$10
    BCC      @skip
@in:
    LDA      #$FF
@page:
    STA      WV_MDRAW,X             ; drawn by the second pass, after the screen's objects
    BNE      @skip
@draw:
    JSR      is_asleep              ; greyed while asleep, with margin_freeze_tint
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   LDA      #$00                   ; Z set: drawn
    RTS
@skip:
    LDA      #$01
    RTS
@game:
    LDA      OBJ_PAGE,X
    RTS

; A sprite's x ($A499, in place of CLC / ADC $6A / STA $0203,X; A the sprite's signed offset, X
; its place in the page, $6A the object's x): the x and its high byte, the object's page plus the
; add's carry less the offset's sign; a sprite past the margin is hidden (y $F4, as the game
; hides the page's spare sprites).
wide_sx:
    STA      WV_T
    CLC
    ADC      $6A
    STA      $0203,X
    LDA      WV_OM
    BEQ      @done
    LDA      WV_BASE
    ADC      #$00
    BIT      WV_T
    BPL      :+
    SEC
    SBC      #$01
:   CMP      #$00
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      $0203,X                ; left: 256 - OM at least
    CLC
    ADC      WV_OM
    BCC      @hide
    LDA      #$FF
    BNE      @high
@right:
    LDA      $0203,X                ; right: below OM
    CMP      WV_OM
    BCS      @hide
    LDA      #$01
@high:
    STA      WIDE_SPRHI,X
@screen:
    LDA      WV_TINT
    BEQ      @done
    STA      WIDE_SPRHI + 1,X
@done:
    RTS
@hide:
    LDA      #$F4
    STA      $0200,X
    RTS

; The removal on the other page (bank 0 $812E, in place of the band [$40, $C0) of x; the BCC to the
; kept end follows): carry clear for kept. On: [OM + 32, 224 - OM).
wide_far:
    CMP      WV_FLO
    BCC      @kept
    CMP      WV_FHI
    BCS      @kept_set
    SEC                             ; removed
    RTS
@kept_set:
    CLC
@kept:
    RTS

; List A's window (bank 0 $83D4, in place of its camera column, $83D4-$83E4): the entries of
; columns (start, end], the game's (camera, camera + 32] widened by OM / 8 each side.
wide_lista:
    LDA      CAMERA_X_HIGH
    STA      $72
    LDA      CAMERA_X
    LSR      $72
    ROR      A
    LSR      $72
    ROR      A
    LSR      $72
    ROR      A
    STA      WV_CAMCOL
    CLC
    ADC      #$20
    STA      WV_OEND
    LDA      #$00
    ROL      A
    STA      WV_OENDC
    LDA      WV_OEND
    CLC
    ADC      WV_W
    STA      WV_LEND
    LDA      WV_OENDC
    ADC      #$00
    STA      WV_LENDC
    JSR      reserve_scan
    LDA      WV_CAMCOL
    SEC
    SBC      WV_W
    BCS      :+
    LDA      #$00
:   JMP      LIST_A_SCAN

; List A's end of the window (bank 0 $83F4, in place of LDA $72 / CLC / ADC #$20; its BCS to the
; take-all follows): A the end, the carry set past the world's last column.
wide_lista_end:
    LDA      WV_LENDC
    LSR      A
    LDA      WV_LEND
    RTS

; Is the column A in the game's own window (camera, camera + 32]? Carry set when it is.
in_window_a:
    STA      WV_T2
    CMP      WV_CAMCOL
    BEQ      @out
    BCC      @out
    LDA      WV_OENDC
    BNE      @in
    LDA      WV_OEND
    CMP      WV_T2
    BCC      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; List A's entry (bank 0 $8417, in place of LDA $03C6,X / BNE $8446 / JSR $8467; its BNE to the
; next entry kept): X the entry's slot, Y its offset. An entry of the game's window: the game's
; spawn (its timer), then Z set for its test of the player's distance. An entry of a margin:
; made in its slot when free and its timer out ($049E,X negative; the timer is counted down by
; the game's window only, so a killed enemy is not made again at once in a margin), asleep with
; margin_freeze; Z clear (the next entry).
wide_entry_a:
    LDA      (LIST),Y
    JSR      in_window_a
    BCC      @margin
    LDA      OBJ_TYPE,X
    BEQ      @spawn
    JSR      past_band              ; held by an object the original had removed (64 pixels
    BCC      @held                  ; out): given back
    JSR      free_slot
@spawn:
    JSR      SPAWN_A
    LDA      #$00
    RTS
@held:
    LDA      #$01
    RTS
@margin:
    LDA      OBJ_TYPE,X
    BNE      @done
    LDA      $049E,X                ; the slot's respawn timer still running (a killed enemy's,
    BPL      @skip                  ; counted down by the game's own window only): not yet
    JSR      is_record              ; a slotless sleeper's entry: it is there already
    BEQ      @skip
    JSR      slot_wanted            ; margin_reserve: an entry of the game's window first
    BNE      @skip
    LDA      #SLEEP_A
    JSR      margin_sleep
    JSR      SPAWN
@skip:
    LDA      #$01
@done:
    RTS

; The next spawn sleeps when margin_freeze is on, woken by the rule A (SLEEP_A: its column in the
; game's window of list A; SLEEP_B_RIGHT, SLEEP_B_LEFT: its column at list B's own edge).
SLEEP_A         = $01
SLEEP_B_RIGHT   = $02
SLEEP_B_LEFT    = $03
margin_sleep:
    STA      WV_T2
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      WV_T2
:   STA      WV_NEXTSLEEP
    RTS

; The spawn's x (bank 0 $84A7, in place of SEC / SBC $2E / STA $036C,X / LDA $76 / SBC $2F /
; STA $035A,X; A = 0, X the slot, Y the entry's offset, its column at ($70),Y): the game's x on
; the screen, and with OM its page from the entry's 16-bit x (the column x 8) less the camera.
; The slot's sleep: the entry's type when the spawn is a margin's asleep one, else 0.
wide_spawnx:
    SEC
    SBC      CAMERA_FRACTION
    STA      OBJ_X_FRACTION,X
    LDA      ENTRY_X
    SBC      CAMERA_X
    STA      OBJ_X,X
    PHP
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      WV_NEXTSLEEP
    BEQ      :+
    STA      WV_SKIND,X             ; its wake rule, its entry and column, a frame of its own
    TYA                             ; first (its handler's start and its first picture)
    STA      WV_SENTRY,X
    LDA      (LIST),Y
    STA      WV_SCOL,X
    LDA      #$01
    STA      WV_WARM,X
    INY                             ; the entry's type
    INY
    LDA      (LIST),Y
    STA      WV_SLEEP,X
    DEY
    DEY
    LDA      #$00
    STA      WV_NEXTSLEEP
:   LDA      WV_OM
    BEQ      @game
    LDA      (LIST),Y               ; the column's high bits: x / 256
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    PLP
    SBC      CAMERA_X_HIGH
    AND      #$01
    STA      OBJ_PAGE,X
    RTS
@game:
    PLP
    RTS

; List B's right read (bank 0 $856F, in place of JSR $8656; the game adds 32): the camera's column
; plus OM / 8, so that the entry is read at the wide view's right edge.
wide_bcol_r:
    JSR      CAMERA_COLUMN
    CLC
    ADC      WV_W
    BCC      :+
    LDA      #$FF
:   RTS

; List B's left read (bank 0 $8583, in place of JSR $8656): the camera's column less OM / 8.
wide_bcol_l:
    JSR      CAMERA_COLUMN
    SEC
    SBC      WV_W
    BCS      :+
    LDA      #$00
:   RTS

; List B's slot (bank 0 $859C, in place of LDA $03C6,X; its BNE to the end kept): X the entry's
; slot, $73 its offset. A read in a margin (past the game's own edge) sleeps with margin_freeze;
; one whose slot is taken waits in a record and is tried again until it reaches the game's edge,
; where the game reads it.
wide_entry_b:
    LDY      ENTRY
    LDA      (LIST),Y
    JSR      b_margin
    BCC      @game
    JSR      deferred_b             ; types 8 and $1F: kept for the game's own edge
    BCS      @busy
    LDA      OBJ_TYPE,X
    BNE      @busy
    LDA      #SLEEP_B_LEFT
    BIT      $61
    BPL      :+
    LDA      #SLEEP_B_RIGHT
:   JSR      margin_sleep
    LDA      #$00
    RTS
@busy:
    JSR      keep_record_b
    LDA      #$01
    RTS
@game:
    LDA      OBJ_TYPE,X             ; the game's own read: an asleep margin's enemy gives its
    BEQ      @free                  ; slot back with margin_reserve
    JSR      past_band              ; a holder the original had removed gives it back
    BCS      @give
    JSR      is_asleep
    BEQ      @taken
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @taken
@give:
    JSR      free_slot
@free:
    LDA      #$00
    RTS
@taken:
    LDA      #$01
    RTS

; Is list B's entry $73 of type 8 or $1F (bank 0 $9772: its first frame mirrors its x on the
; screen, x := -x, a place that only means something on the screen)? Carry set when it is: it is
; then made only where the game makes it, at its own edge. Y is left the entry's offset.
deferred_b:
    LDY      ENTRY
    INY
    INY
    LDA      (LIST),Y
    LDY      ENTRY
    CMP      #$08
    BEQ      :+
    CMP      #$1F
    BEQ      :+
    CLC
    RTS
:   SEC
    RTS

; Is slot X's object past the original's band (on the other page, x in [$40, $C0): the game
; removes it there, the hack only from OM + 32)? Carry set when it is.
past_band:
    LDA      OBJ_PAGE,X
    LSR      A
    BCC      @no
    LDA      OBJ_X,X
    CMP      #$40
    BCC      @no
    CMP      #$C0
    BCS      @no
    SEC
    RTS
@no:
    CLC
    RTS

; Is list B's read of column A a margin's (past the game's edge)? Carry set when it is. The read
; is the right edge's while $61 bit 7 is set (the camera's column + 32 reached), else the left's
; (the camera's column passed).
b_margin:
    STA      WV_T2
    JSR      CAMERA_COLUMN
    BIT      $61
    BPL      @left
    CLC                             ; right: column > camera + 32
    ADC      #$20
    BCS      @no
    CMP      WV_T2
    BCC      @yes
@no:
    CLC
    RTS
@left:
    CMP      WV_T2                  ; left: column <= camera (carry set)
    RTS
@yes:
    SEC
    RTS

; Keeps list B's entry $73 (slot X) in a record, once (RB_SIZE records, cleared with another
; area): the game reads an entry once, so one refused for its slot at the wide view's edge is
; tried again until it reaches the game's own edge, where the game tries it last.
keep_record_b:
    LDY      #RB_SIZE - 1
:   LDA      WV_RBOFF,Y
    CMP      ENTRY
    BEQ      @done
    DEY
    BPL      :-
    LDY      #RB_SIZE - 1
:   LDA      WV_RBOFF,Y
    BEQ      @store
    DEY
    BPL      :-
@done:
    RTS
@store:
    LDA      ENTRY
    STA      WV_RBOFF,Y
    TXA
    STA      WV_RBSLOT,Y
    LDA      $61
    STA      WV_RBDIR,Y
    RTS

; The camera's motion for list B (bank 0 $852E, in place of LDA $4E / CLC / ADC $60): first list
; B's records: another area clears them; one whose slot is free is made (asleep while still in a
; margin); one that reached the game's edge with its slot still taken is dropped there, as the
; game drops it; one the camera left behind is dropped.
wide_b_retry:
    LDA      $20
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ORA      $3D
    CMP      WV_RBAREA
    BEQ      :++
    STA      WV_RBAREA
    LDA      #$00
    LDY      #RB_SIZE - 1
:   STA      WV_RBOFF,Y
    DEY
    BPL      :-
:   LDA      WV_OM
    BNE      :+
    JMP      @done
:
    LDY      #RB_SIZE - 1
@record:
    LDA      WV_RBOFF,Y
    BNE      :+
    JMP      @next
:   STY      WV_RIX
    JSR      LIST_B
    LDY      WV_RIX
    LDA      WV_RBOFF,Y
    TAY
    LDA      (LIST),Y               ; the entry's column
    STA      WV_T2
    JSR      CAMERA_COLUMN
    STA      WV_T
    LDY      WV_RIX
    LDA      WV_RBDIR,Y
    BPL      @left
    LDA      WV_T                   ; right: the wide edge = camera + 32 + OM / 8
    CLC
    ADC      #$20
    BCS      @drop
    STA      WV_T
    CMP      WV_T2                  ; at the game's edge (column <= camera + 32)?
    BCS      @edge
    ADC      WV_W                   ; past the wide edge + 4 columns: left behind
    BCS      @try
    ADC      #$04
    BCS      @try
    CMP      WV_T2
    BCC      @drop
    BCS      @try
@left:
    LDA      WV_T                   ; left: at the game's edge (camera < column)?
    CMP      WV_T2
    BCC      @edge
    SEC                             ; left behind: column <= camera - OM / 8 - 4
    SBC      WV_W
    BCC      @try
    SBC      #$04
    BCC      @try
    CMP      WV_T2
    BCS      @drop
@try:
    LDA      WV_RBOFF,Y             ; types 8 and $1F wait for the game's edge
    STA      ENTRY
    JSR      deferred_b
    LDY      WV_RIX
    BCS      @next_y
    LDA      #SLEEP_B_LEFT          ; still in a margin: asleep with margin_freeze
    LDX      WV_RBDIR,Y
    BPL      :+
    LDA      #SLEEP_B_RIGHT
:   JSR      margin_sleep
    JSR      make_record_b
    JMP      @next_y
@edge:
    LDA      #$00
    STA      WV_NEXTSLEEP
    LDY      WV_RIX                 ; its slot held by an object the original had removed:
    LDX      WV_RBSLOT,Y            ; given back
    LDA      OBJ_TYPE,X
    BEQ      :+
    JSR      past_band
    BCC      :+
    JSR      free_slot
:   JSR      make_record_b
    LDY      WV_RIX                 ; made or not, the game's last try
@drop:
    LDA      #$00
    STA      WV_RBOFF,Y
@next_y:
    LDY      WV_RIX
@next:
    DEY
    BMI      :+
    JMP      @record
:
    JSR      slotless_wake
@done:
    LDA      $4E
    CLC
    ADC      $60
    RTS

; Makes record WV_RIX in its slot if free (the game's spawn and list B's 16-bit x), the record
; then freed; otherwise kept.
make_record_b:
    LDY      WV_RIX
    LDX      WV_RBSLOT,Y
    LDA      OBJ_TYPE,X
    BNE      @kept
    LDA      WV_RBOFF,Y
    STA      ENTRY
    LDA      #$00
    STA      WV_RBOFF,Y
    JSR      SPAWN
    JSR      LIST_B_X
@kept:
    LDA      #$00
    STA      WV_NEXTSLEEP
    RTS

; Is slot X asleep (and still the enemy that went to sleep, its first frame run)? Z clear when it
; is.
is_asleep:
    LDA      WV_SLEEP,X
    BEQ      :++
    CMP      OBJ_TYPE,X
    BNE      :+
    LDA      WV_WARM,X
    BNE      :+
    LDA      #$01
    RTS
:   LDA      #$00
:   RTS

; The object loop's call of the object's handler (bank 0 $803E, in place of LDA $03C6,X; its BMI
; to the dying objects kept): an asleep enemy's handler is not run (back to the loop's move with
; the camera, removal and collision test, $80CC) once its first frame is run; it wakes where the
; game makes it (its list entry's column in the game's window or at list B's own edge), or once
; its type changed (removed, hit).
wide_ai:
    LDA      WV_SLEEP,X
    BEQ      @run
    CMP      OBJ_TYPE,X
    BNE      @wake
    LDA      WV_WARM,X
    BNE      @run
    JSR      woken
    BCS      @wake
    PLA
    PLA
    RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    LDA      OBJ_TYPE,X
    RTS

; Has slot X's entry reached the place the game makes it? Carry set when it has.
woken:
    LDA      WV_SKIND,X
    CMP      #SLEEP_A
    BNE      @b
    JSR      CAMERA_COLUMN          ; (camera, camera + 32]
    STA      WV_CAMCOL
    CLC
    ADC      #$20
    STA      WV_OEND
    LDA      #$00
    ROL      A
    STA      WV_OENDC
    LDA      WV_SCOL,X
    JMP      in_window_a
@b:
    STA      WV_T2
    JSR      CAMERA_COLUMN
    LDY      WV_T2
    CPY      #SLEEP_B_RIGHT
    BNE      @left
    CLC                             ; right: column <= camera + 32
    ADC      #$20
    BCS      @yes
    CMP      WV_SCOL,X
    RTS
@left:
    CMP      WV_SCOL,X              ; left: camera < column
    BCC      @yes
    CLC
    RTS
@yes:
    SEC
    RTS

; The object loop's animation (bank 0 $80CF, in place of JSR $F014): still while asleep, but its
; first picture.
wide_anim:
    LDA      WV_SLEEP,X
    BEQ      @run
    CMP      OBJ_TYPE,X
    BNE      @run
    LDA      WV_WARM,X
    BEQ      @still
    DEC      WV_WARM,X
@run:
    JMP      ANIMATE
@still:
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve) and the slotless sleepers (margin_freeze_slotless).
;
; Each entry of a list has its own slot (8-11 for list A, 12-15 for list B): a margin's enemy in
; that slot would keep the game's own entry of the same slot from being made. With margin_reserve,
; a margin's entry of list A is not made while an entry of the game's window waits for its slot,
; and an asleep margin's enemy gives its slot back to an entry the game makes (list A's window,
; list B's own edge); its entry is made again later, when its slot is free. With
; margin_freeze_slotless, an asleep enemy is a picture in a record instead of a slot: its slot is
; freed at the next sprite build (after its first frame), the sprite build draws the record
; through the game's own object draw (bank 2 $A453) while spare sprites remain, and the record
; gives way where the game makes the entry (list A: its column in the game's window, the game's
; scan making it there; list B: its column at the game's edge, made then by the game's spawn).

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
DRAW_OBJECT     = $A453         ; bank 2: the draw of an object ($68 attribute, $69 y, $6A x,
                                ; $38 flip, $70/$71 its frame's sprites)
FRAMES          = $A4F9         ; bank 2: the frames' sprites, and those of the flipped frames
FRAMES_FLIPPED  = $A5F9

; Frees slot X (an asleep margin's enemy) the way the game clears a spare slot ($844C), its timer
; left as it is.
free_slot:
    LDA      #$00
    STA      OBJ_TYPE,X
    STA      $0312,X
    STA      $0456,X
    STA      $0468,X
    STA      OBJ_PAGE,X
    STA      WV_SLEEP,X
    LDA      #$F8
    STA      $0336,X
    RTS

; The area's key ($20, $3D) in A.
area_key:
    LDA      $20
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ORA      $3D
    RTS

; The camera's column ($30:$2F / 8) in A, for code outside bank 0.
camera_column:
    LDA      CAMERA_X_HIGH
    STA      WV_T
    LDA      CAMERA_X
    LSR      WV_T
    ROR      A
    LSR      WV_T
    ROR      A
    LSR      WV_T
    ROR      A
    RTS

; The 16-bit x of slot X's object on the screen (its page, below 128 on the right), in A (high)
; and WV_X16 (low).
x16_of:
    LDA      OBJ_X,X
    STA      WV_X16
    LDA      OBJ_PAGE,X
    LSR      A
    LDA      #$00
    BCC      :+
    LDA      #$01
    BIT      WV_X16
    BPL      :+
    LDA      #$FF
:   RTS

; At the sprite build's start (bank 2): the asleep enemies kept as records, their slots freed
; (margin_freeze_slotless, with a margin).
slotless_capture:
    JSR      area_key
    CMP      WV_SLAREA
    BEQ      :++
    STA      WV_SLAREA
    LDA      #$00
    LDY      #SL_SIZE - 1
:   STA      WV_SLOFF,Y
    DEY
    BPL      :-
:   LDA      WV_OM
    BEQ      @done
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @done
    LDX      #$08
@slot:
    JSR      is_asleep
    BEQ      @next
    LDY      #SL_SIZE - 1
:   LDA      WV_SLOFF,Y
    BEQ      @keep
    DEY
    BPL      :-
    BMI      @next                  ; none free: it stays asleep in its slot
@keep:
    LDA      WV_SENTRY,X
    STA      WV_SLOFF,Y
    LDA      WV_SKIND,X
    STA      WV_SLKIND,Y
    LDA      WV_SCOL,X
    STA      WV_SLCOL,Y
    TXA
    STA      WV_SLSLOT,Y
    JSR      x16_of
    STA      WV_T2
    LDA      WV_X16
    CLC
    ADC      CAMERA_X
    STA      WV_SLXLO,Y
    LDA      WV_T2
    ADC      CAMERA_X_HIGH
    STA      WV_SLXHI,Y
    LDA      $0336,X
    STA      WV_SLY,Y
    LDA      $0312,X
    STA      WV_SLFRM,Y
    LDA      $0324,X
    STA      WV_SLATR,Y
    LDA      $03D8,X
    STA      WV_SLFLP,Y
    JSR      free_slot
@next:
    INX
    CPX      #$10
    BNE      @slot
@done:
    RTS

; Is entry Y (offset) of slot X's list a record? Z set when it is.
is_record:
    STY      WV_T2
    LDY      #SL_SIZE - 1
@next:
    LDA      WV_SLOFF,Y
    CMP      WV_T2
    BNE      :+
    TXA
    EOR      WV_SLSLOT,Y            ; the same list: slots 8-11 or 12-15
    AND      #$0C
    BEQ      @yes
:   DEY
    BPL      @next
    LDY      WV_T2
    LDA      #$01
    RTS
@yes:
    LDY      WV_T2
    LDA      #$00
    RTS

; After the game's objects are drawn (bank 2 $A429, in place of LDX $6C / LDY $6F): the records
; within the margins, through the game's object draw while spare sprites remain (the game's
; objects first: none is pushed out of the page), greyed with margin_freeze_tint.
wide_sl_draw:
    LDA      WV_OM
    BNE      :+
    JMP      @done
:
    LDA      WV_MROT                ; the margins' objects, from a slot turned each frame (when
    CLC                             ; the page fills, a different one goes without)
    ADC      #$01
    CMP      #$12
    BCC      :+
    LDA      #$00
:   STA      WV_MROT
    STA      WV_MIX
    LDA      #$12
    STA      WV_MCNT
@obj:
    LDX      WV_MIX
    LDA      WV_MDRAW,X
    BEQ      @onext
    STA      WV_BASE
    LDA      #$00
    STA      WV_TINT
    JSR      is_asleep
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   LDX      WV_MIX                 ; as the game's build sets an object up ($A3EF)
    LDA      $0324,X
    STA      $68
    LDA      $0336,X
    STA      $69
    LDA      OBJ_X,X
    STA      $6A
    LDA      $03D8,X
    STA      $38
    LDA      $0312,X
    JSR      frame_of
    JSR      draw_if_room
@onext:
    LDX      WV_MIX
    INX
    CPX      #$12
    BCC      :+
    LDX      #$00
:   STX      WV_MIX
    DEC      WV_MCNT
    BNE      @obj
    LDX      #SL_SIZE - 1
@record:
    STX      WV_SIX
    LDA      WV_SLOFF,X
    BNE      :+
    JMP      @next
:
    LDA      WV_SLXLO,X             ; its screen x
    SEC
    SBC      CAMERA_X
    STA      $6A
    LDA      WV_SLXHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_BASE
    BEQ      @draw
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @next
    LDA      $6A                    ; left: x + OM + 16 past 255
    CLC
    ADC      WV_OM
    BCS      @draw
    ADC      #$10
    BCS      @draw
    BCC      @next
@right:
    LDA      WV_OM
    CLC
    ADC      #$10
    CMP      $6A
    BCC      @next
    BEQ      @next
@draw:
    LDA      WV_SLFRM,X
    JSR      frame_of
    LDX      WV_SIX
    LDA      WV_SLATR,X
    STA      $68
    LDA      WV_SLY,X
    STA      $69
    LDA      WV_SLFLP,X
    STA      $38
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WV_TINT
    JSR      draw_if_room
@next:
    LDX      WV_SIX
    DEX
    BMI      @done
    JMP      @record
@done:
    LDX      $6C
    LDY      $6F
    RTS

; The sprites of frame A ($0312,X: bit 7 the flipped table), into $70/$71, as the game's build
; ($A403).
frame_of:
    ASL      A
    TAY
    BCS      @flipped
    LDA      FRAMES,Y
    STA      $70
    LDA      FRAMES + 1,Y
    STA      $71
    RTS
@flipped:
    LDA      FRAMES_FLIPPED,Y
    STA      $70
    LDA      FRAMES_FLIPPED + 1,Y
    STA      $71
    RTS

; The game's object draw ($A453, the object set up in $68-$6A, $38, $70/$71), only while the
; page has room for its sprites (the count $6F, the game's own spare sprites kept).
draw_if_room:
    LDY      #$00
    LDA      ($70),Y
    BEQ      @no
    CLC
    ADC      #$03
    CMP      $6F
    BCS      @no
    BIT      $6F
    BMI      @no
    JMP      DRAW_OBJECT
@no:
    RTS

; List B's motion (bank 0, from wide_b_retry): the slotless records that reach the place the game
; makes their entry: list A's given way to the game's scan, list B's made by the game's spawn
; (awake, the record freed either way); those the camera left far behind dropped.
slotless_wake:
    LDY      #SL_SIZE - 1
@record:
    STY      WV_SIX
    LDA      WV_SLOFF,Y
    BEQ      @next
    LDA      WV_SLXLO,Y             ; far past the wide view: dropped
    SEC
    SBC      CAMERA_X
    LDA      WV_SLXHI,Y
    SBC      CAMERA_X_HIGH
    CMP      #$02                   ; [-256, 512): kept
    BCC      :+
    CMP      #$FF
    BNE      @drop
:   LDX      #$11                   ; the wake rule, with slot 17's sleep fields (unused)
    LDA      WV_SLKIND,Y
    STA      WV_SKIND,X
    LDA      WV_SLCOL,Y
    STA      WV_SCOL,X
    JSR      woken
    BCC      @next
    LDY      WV_SIX
    LDX      WV_SLSLOT,Y
    LDA      WV_SLKIND,Y
    CMP      #SLEEP_A
    BEQ      @drop                  ; list A: the game's scan makes it
    LDA      OBJ_TYPE,X             ; list B: made now if its slot is free
    BNE      @drop
    LDA      WV_SLOFF,Y
    STA      ENTRY
    LDA      #$00
    STA      WV_SLOFF,Y
    STA      WV_NEXTSLEEP
    JSR      LIST_B
    JSR      SPAWN
    JSR      LIST_B_X
    JMP      @next
@drop:
    LDY      WV_SIX
    LDA      #$00
    STA      WV_SLOFF,Y
@next:
    LDY      WV_SIX
    DEY
    BPL      @record
    RTS

; List A's slots an entry of the game's window waits for (margin_reserve): WV_WANT; an asleep
; margin's enemy in such a slot gives it back. From wide_lista (bank 0, $70/$71 the list).
reserve_scan:
    LDA      #$00
    STA      WV_WANT
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @done
    LDA      WV_OM
    BEQ      @done
    LDY      #$00
@entry:
    LDA      (LIST),Y
    CMP      #$FF
    BEQ      @done
    JSR      in_window_a
    BCC      @next
    INY                             ; its slot
    INY
    INY
    LDA      (LIST),Y
    DEY
    DEY
    DEY
    ROL      A
    ROL      A
    ROL      A
    AND      #$03
    STA      WV_T
    CLC
    ADC      #$08
    TAX
    LDA      OBJ_TYPE,X
    BEQ      @want
    JSR      past_band              ; past the original's band: given back
    BCS      :+
    JSR      is_asleep
    BEQ      @next
:   JSR      free_slot              ; an asleep margin's enemy gives the slot back
@want:
    LDX      WV_T
    LDA      #$01
:   DEX
    BMI      :+
    ASL      A
    BNE      :-
:   ORA      WV_WANT
    STA      WV_WANT
@next:
    INY
    INY
    INY
    INY
    BNE      @entry
@done:
    RTS

; Is list A's slot X waited for by an entry of the game's window? Z clear when it is.
slot_wanted:
    TXA
    AND      #$03
    TAY
    LDA      #$01
:   DEY
    BMI      :+
    ASL      A
    BNE      :-
:   LDY      ENTRY                  ; (before the AND: its Z is the answer)
    AND      WV_WANT
    RTS

; ---------------------------------------------------------------------------------------------
; Mikey's attacks (mikey_attacks_4_3, on: the original's). His shots (bank 6 $9339, slots 1-4:
; the slingshot's stone, the bomb) are removed at the screen's edges (x below 8 or from $F8,
; $91C0), and the collisions take only an enemy of the screen ($B0A6). Off, with a margin, a shot
; flies on into the margins (its page carried in $0300,X bit 0) until it leaves the wide view,
; and an enemy off the screen is tested against the shots only (not against Mikey), the distance
; on 16 bits ($B282).

; The shot's move with the camera (bank 6 $91C0, in place of the add of $4E and the edge test;
; its BCC to the kept end follows): carry clear for kept.
wide_shot:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @game
    LDA      WV_OM
    BEQ      @game
    LDA      $02                    ; the same shot as the last frame's?
    SEC
    SBC      WV_SHF,X
    CMP      #$01
    BNE      @moved
    LDA      OBJ_X,X                ; its own move over an edge: the page carried
    SEC
    SBC      WV_SHX,X
    BMI      @leftward
    LDA      OBJ_X,X
    CMP      WV_SHX,X
    BCS      @moved
    BCC      @carry
@leftward:
    LDA      OBJ_X,X
    CMP      WV_SHX,X
    BCC      @moved
    BEQ      @moved
@carry:
    LDA      OBJ_PAGE,X
    EOR      #$01
    STA      OBJ_PAGE,X
@moved:
    LDA      OBJ_X,X                ; the camera's motion, its page carried
    CLC
    ADC      $4E
    STA      OBJ_X,X
    LDA      OBJ_PAGE,X
    ADC      $4F
    AND      #$01
    STA      OBJ_PAGE,X
    LDA      $02
    STA      WV_SHF,X
    LDA      OBJ_X,X
    STA      WV_SHX,X
    LDA      OBJ_PAGE,X
    LSR      A
    BCC      @kept                  ; the screen's page
    LDA      OBJ_X,X
    BMI      @left
    CMP      WV_OM                  ; right: below OM + 8
    BCC      @kept
    SBC      WV_OM
    CMP      #$08
    RTS                             ; (carry set from 8 on: removed)
@left:
    CLC                             ; left: x + OM + 8 past 255
    ADC      WV_OM
    BCS      @kept
    ADC      #$08
    BCS      @kept
    SEC
    RTS
@kept:
    CLC
    RTS
@game:
    LDA      OBJ_X,X
    CLC
    ADC      $4E
    STA      OBJ_X,X
    CMP      #$08
    BCC      :+
    CMP      #$F8
    RTS
:   SEC
    RTS

; The collisions' test of the object (bank 0 $B0A6, in place of LDA $0300,X / AND #$81; its BNE
; to the end kept): an object of the screen, the game's tests. Off the screen, with Mikey's
; attacks reaching the margins, the shots' part alone ($B230).
wide_hitgate:
    LDA      OBJ_PAGE,X
    AND      #$81
    BEQ      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @skip
    LDA      WV_OM
    BEQ      @skip
    PLA
    PLA
    JMP      $B230
@skip:
    LDA      #$01
@done:
    RTS

; The distance between the object X and the shot Y (bank 0 $B282, in place of LDA $035A,X / SEC /
; SBC $035A,Y; its BCS to the compare follows): off, with a margin, on 16 bits: the distance in A
; (the carry set), $FF past 255.
wide_hitdx:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @game
    LDA      WV_OM
    BEQ      @game
    JSR      x16_of                 ; the object's
    STA      WV_T2
    LDA      WV_X16
    STA      WV_T
    STX      WV_SIX
    TYA
    TAX
    JSR      x16_of                 ; the shot's
    LDX      WV_SIX
    STA      WV_X16 + 1
    LDA      WV_T                   ; object - shot
    SEC
    SBC      WV_X16
    STA      WV_T
    LDA      WV_T2
    SBC      WV_X16 + 1
    BEQ      @near
    CMP      #$FF
    BNE      @far
    LDA      WV_T                   ; -255..-1: its magnitude
    EOR      #$FF
    CLC
    ADC      #$01
    BEQ      @far
    SEC
    RTS
@near:
    LDA      WV_T
    SEC
    RTS
@far:
    LDA      #$FF
    SEC
    RTS
@game:
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X,Y
    RTS

; The distance to Mikey (bank 0 $94AF type 5's turn, $97D8 type 8's, in place of JSR $9887:
; |Mikey's x - the object's|): with OM, an object of the other page is measured on 16 bits (its
; page bit), $FF past 255, so that one in a margin is not taken for one near Mikey (D22).
DISTANCE_X      = $9887
wide_mdx:
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_PAGE,X
    LSR      A
    BCC      @game
    JSR      x16_of
    STA      WV_T2
    LDA      PLAYER_X
    SEC
    SBC      WV_X16
    STA      WV_T
    LDA      #$00
    SBC      WV_T2
    BEQ      @near
    CMP      #$FF
    BNE      @far
    LDA      WV_T                   ; -255..-1: its magnitude
    EOR      #$FF
    CLC
    ADC      #$01
    BEQ      @far
    RTS
@near:
    LDA      WV_T
    RTS
@far:
    LDA      #$FF
    RTS
@game:
    JMP      DISTANCE_X

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns): the swooping enemy (type 7, bank 0 $9674) waits 32 pixels past
; the screen's right edge ($969C: page 1, x $20) and swoops onto the screen from there, again and
; again. With the option it waits 16 pixels past the wide view's right edge instead (32 at least),
; unseen, inside the band that keeps it.
wide_edge7:
    LDA      #$20
    STA      WV_T
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    LDA      WV_OM
    CLC
    ADC      #$10
    CMP      #$20
    BCC      :+
    STA      WV_T
:   LDA      WV_T
    STA      OBJ_X,X
    RTS

; ---------------------------------------------------------------------------------------------
; List C (bank 0 $B711, slots 5-7: the area's things, three-byte entries of x / 16, y, type): the
; game makes an entry once its x is within [camera + 16, camera + 240], on the screen; the hack
; widens that window by OM each side and gives the thing its page.

; The window's left end (in place of LDA #$10 / JSR $B69C): camera + 16 - OM, Y low, A high.
wide_cwin_lo:
    JSR      listc_retry            ; first the records (below)
    LDA      #$10
    SEC
    SBC      WV_OM
    STA      WV_T
    LDA      #$00
    BCS      :+
    LDA      #$FF
:   STA      WV_T2
    LDA      WV_T
    CLC
    ADC      CAMERA_X
    TAY
    LDA      CAMERA_X_HIGH
    ADC      WV_T2
    RTS

; The window's right end (in place of LDA #$F0 / JSR $B69C): camera + 240 + OM.
wide_cwin_hi:
    LDA      #$F0
    CLC
    ADC      WV_OM
    STA      WV_T
    LDA      #$00
    ROL      A
    STA      WV_T2
    LDA      WV_T
    CLC
    ADC      CAMERA_X
    TAY
    LDA      CAMERA_X_HIGH
    ADC      WV_T2
    RTS

; The thing's page (in place of LDA #$00 / STA $03EA,X / STA $0300,X; $6D:$6C its x in the area):
; with OM, from its 16-bit x less the camera.
wide_citem:
    LDA      #$00
    STA      $03EA,X
    LDA      WV_OM
    BEQ      :+
    LDA      $6C
    SEC
    SBC      CAMERA_X
    LDA      $6D
    SBC      CAMERA_X_HIGH
    AND      #$01
:   STA      OBJ_PAGE,X
    RTS

; List C's records. The game drops an entry it finds no slot for (bank 0 $B77D-$B782: its pointer
; $51, or $50 on the left path from $B7AF, already moved past it). Its things $39 and $3A walk
; ($8325), so with the window and the band widened the three slots can be taken by things the
; original had not made yet or had removed already: an entry refused with a margin is kept in a
; record (RC_SIZE), tried again each frame (list C's start, wide_cwin_lo) while it is in a
; margin, tried a last time once it reaches the game's own window (camera + 240 on the right,
; camera + 16 on the left) and dropped then, as the game drops it; dropped too with another area,
; once the game's pointers ($50, $51) no longer hold it (the game reads it again then) or once it
; is made.
LIST_C_MAKE     = $B783         ; bank 0: the thing made in slot X ($38 its index, $39 its offset)
LIST_C_THERE    = $B6FA         ; bank 0: is the entry Y made already (carry set)?
LIST_C_X        = $B689         ; bank 0: $6D:$6C = A x 16

; The slot search (bank 0 $B776, in place of LDX #$05 ... RTS; BCC to the thing's making
; follows): carry clear with a free slot X; none: the entry kept in a record (with a margin),
; carry set.
wide_c_slot:
    LDX      #$05
:   LDA      OBJ_TYPE,X
    BEQ      @free
    INX
    CPX      #$08
    BCC      :-
    LDA      WV_OM
    BEQ      @none
    LDA      $38
    CLC
    ADC      #$01
    STA      WV_T
    LDY      #RC_SIZE - 1
:   LDA      WV_RCIX,Y
    CMP      WV_T
    BEQ      @none
    DEY
    BPL      :-
    LDY      #RC_SIZE - 1
:   LDA      WV_RCIX,Y
    BEQ      @store
    DEY
    BPL      :-
    BMI      @none
@store:
    LDA      WV_T
    STA      WV_RCIX,Y
    LDA      $40
    STA      WV_RCDIR,Y
@none:
    SEC
    RTS
@free:
    CLC
    RTS

; The records tried again (from wide_cwin_lo, list C's start each frame; bank 0).
listc_retry:
    JSR      area_key
    CMP      WV_RCAREA
    BEQ      :++
    STA      WV_RCAREA
    LDA      #$00
    LDY      #RC_SIZE - 1
:   STA      WV_RCIX,Y
    DEY
    BPL      :-
:   LDY      #RC_SIZE - 1
@record:
    STY      WV_RCI
    LDA      WV_RCIX,Y
    BNE      :+
    JMP      @next
:   SEC
    SBC      #$01
    STA      $38
    CMP      $51                    ; still within the game's pointers [$50, $51)?
    BCS      @drop
    CMP      $50
    BCC      @drop
    TAY                             ; made already?
    JSR      LIST_C_THERE
    BCS      @drop
    LDA      $38                    ; its offset and x
    ASL      A
    CLC
    ADC      $38
    STA      $39
    TAY
    LDA      ($4C),Y
    JSR      LIST_C_X
    LDY      WV_RCI
    LDA      WV_RCDIR,Y
    CMP      #$02
    BEQ      @left
    LDA      CAMERA_X               ; right: x <= camera + 240 is the game's window
    CLC
    ADC      #$F0
    STA      WV_T
    LDA      CAMERA_X_HIGH
    ADC      #$00
    STA      WV_T2
    LDA      WV_T
    SEC
    SBC      $6C
    LDA      WV_T2
    SBC      $6D
    BPL      @last
    BMI      @try
@left:
    LDA      CAMERA_X               ; left: x >= camera + 16
    CLC
    ADC      #$10
    STA      WV_T
    LDA      CAMERA_X_HIGH
    ADC      #$00
    STA      WV_T2
    LDA      $6C
    SEC
    SBC      WV_T
    LDA      $6D
    SBC      WV_T2
    BPL      @last
@try:
    JSR      c_make
    BCC      @drop
    BCS      @next
@last:
    JSR      c_make
@drop:
    LDY      WV_RCI
    LDA      #$00
    STA      WV_RCIX,Y
@next:
    LDY      WV_RCI
    DEY
    BMI      :+
    JMP      @record
:   RTS

; Makes the record's thing ($38, $39, $6C/$6D) in a free slot 5-7, carry clear; carry set with
; none.
c_make:
    LDX      #$05
:   LDA      OBJ_TYPE,X
    BEQ      :+
    INX
    CPX      #$08
    BCC      :-
    SEC
    RTS
:   JSR      LIST_C_MAKE
    CLC
    RTS

; The thing $39's turn back off the screen (bank 0 $8276 walking left, $828A walking right, in
; place of LDA $035A,X and the tests of x in [$C0, $C8), [$38, $41) on the other page, the game's
; limit 8 pixels within its band; BCC to the turn follows): carry clear to turn. The same 8
; pixels within the hack's band: [224 - OM, 232 - OM), [OM + 24, OM + 33); with OM = 0 the
; game's.
wide_turn_l:
    LDA      OBJ_X,X
    SEC
    SBC      WV_FHI
    CMP      #$08
    RTS

wide_turn_r:
    LDA      WV_FLO
    SEC
    SBC      #$08
    STA      WV_T
    LDA      OBJ_X,X
    SEC
    SBC      WV_T
    CMP      #$09
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Goonies II (USA) widescreen hack pack.

Usage: python -I tools/build.py <Goonies II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/goonies2.rs: the ring of two nametables, as far as the
area goes).
"""

NAME = 'The Goonies II (USA) widescreen'
SOURCE_CRC = 0x999577B6         # The Goonies II (USA), data without the header
# The other builds, found by role (probes/portscan.py, probes/portref.py: each place's
# instructions with their ROM operands masked): banks 0 and 2 are the USA's byte for byte and the
# RAM is the same; the fixed bank is shifted (Europe: 7 bytes later from $C0BD on; Japan: $BA to
# $BE bytes earlier from $CE00 on) and so are Japan's bank 6 places past $9100 ($0A earlier). Each
# build's places: {USA place: (its place, its bytes when they differ, else None)}; a hook's new
# bytes are the USA's (the routines and branches they reach are the same).
EUROPE_PLACES = {
    0xC0BC: (0xC0BC, '20 84 c4'),       # JSR to the NMI's last call ($C484)
    0xC47D: (0xC484, None),
    0xE01B: (0xE022, '20 62 e0'),       # JSR to the camera's copy ($E062)
    0xE05B: (0xE062, None),
    (0, 0x80CF): ((0, 0x80CF), '20 1b f0'),     # JSR to the animation ($F01B)
    0xF014: (0xF01B, None),
    0xE3C0: (0xE3C7, None),
    0xE3C4: (0xE3CB, None),
    0xD276: (0xD27D, None),
    0xF564: (0xF56B, None),
    0xCF10: (0xCF17, None),
}
JAPAN_PLACES = {
    0xE01B: (0xDF5D, '20 9d df'),       # JSR to the camera's copy ($DF9D)
    0xE05B: (0xDF9D, None),
    (0, 0x80CF): ((0, 0x80CF), '20 56 ef'),     # JSR to the animation ($EF56)
    0xF014: (0xEF56, None),
    0xE3C0: (0xE302, None),
    0xE3C4: (0xE306, None),
    0xD276: (0xD1BC, None),
    0xF564: (0xF4A6, None),
    0xCF10: (0xCE56, None),
    (6, 0x91C0): ((6, 0x91B6), None),
    (6, 0x9225): ((6, 0x921B), None),
}
# The builds: (name, region, wide.s defines, places moved).
BUILDS = {
    0x999577B6: (NAME, 'ntsc', (), {}),
    0x8897A8F1: ('The Goonies II (Europe) widescreen', 'pal', ('EUROPE',), EUROPE_PLACES),
    0x92F04530: ('Goonies 2 (Japan) widescreen', 'ntsc', ('JAPAN',), JAPAN_PLACES),
}
REGION = 'ntsc'
DEFINES = ()
PLACES = {}
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (bank, address) of a switchable one. The reset vector: the reset goes through
# the hack's code first (the margin asked for once; the reset's wait for the vblank ends on the
# game's own cycle). No other code of the widescreen runs while its options are off: the random
# number the main loop stirs between NMIs ($0F, $C072) stays the original's.
HOOKS = [
    (0xFFFC, '08 c0', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset's start, the NMI's calls the
# aids hook and the calls they go on to.
CHECKS = [(0xC008, 0x06), (0xC0BC, 0x03), (0xC47D, 0x05), (0xE01B, 0x03), (0xE05B, 0x05),
          # The enemies' code goes on to: the object loop's return to the move ($80CC), the
          # animation ($F014), list A's search ($83E5) and its spawns ($8467, $8481), list B's
          # 16-bit x ($85A4), its pointer ($8641) and the camera's column ($8656), the sprite
          # build's next sprite ($A49F) and the object draw ($A453).
          ((0, 0x80CC), 0x03), ((0, 0x80D2), 0x06), (0xF014, 0x03), ((0, 0x83E5), 0x0A), ((0, 0x8467), 0x1A),
          ((0, 0x85A4), 0x2C), ((0, 0x8641), 0x2E), ((2, 0xA49F), 0x10), ((2, 0xA453), 0x10),
          # List C's making of a thing ($B783), its test of a made entry ($B6FA), its x ($B689);
          # the distance to Mikey ($9887); the frames' sprite tables (bank 2 $A4F9, $A5F9).
          ((0, 0xB783), 0x2C), ((0, 0xB6FA), 0x17), ((0, 0xB689), 0x13), ((0, 0x9887), 0x0B),
          ((2, 0xA403), 0x1F),
          # The level select's: the paused frame's test it goes on to, the restart points' and the
          # areas' tables, the area's restart (, ).
          (0xE3C4, 0x04), (0xD276, 0x08), (0xF564, 0x08), (0xCF10, 0x0C)]
# The enemies in the margins, a component of its own (applied only with the option margin_enemies
# on: with it off no code of the pack runs in a frame). The other widescreen options' bits are
# read by its code.
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # The sprite build (bank 2): its start (LDA #$00 / STA $6D), its test of the object
    # (LDA $0300,X; the BNE kept), a sprite's x (CLC / ADC $6A / STA $0203,X).
    ((2, 0xA3CC), 'a9 00 85 6d', lambda s: jsr(s['wide_spr_start'])),
    ((2, 0xA3EA), 'bd 00 03', lambda s: jsr(s['wide_vis'])),
    ((2, 0xA499), '18 65 6a 9d 03 02', lambda s: jsr(s['wide_sx'])),
    # The object loop (bank 0): the removal band on the other page (CMP #$40 / CMP #$C0), the
    # call of the object's handler (LDA $03C6,X; the BMI kept) and its animation (JSR $F014).
    ((0, 0x812E), 'c9 40 90 f3 c9 c0 b0 ef',
     lambda s: jsr(s['wide_far']) + branch(0x90, 0x8131, 0x8125)),
    ((0, 0x803E), 'bd c6 03', lambda s: jsr(s['wide_ai'])),
    ((0, 0x80CF), '20 14 f0', lambda s: jsr(s['wide_anim'])),
    # List A (bank 0): its window's start (the camera's column, $83D4-$83E4) and end (LDA $72 /
    # CLC / ADC #$20), its entry (LDA $03C6,X / BNE / JSR $8467), the spawn's x.
    ((0, 0x83D4), 'a9 03 85 73 a5 30 85 72 a5 2f 46 72 6a c6 73 d0 f9',
     lambda s: jmp(s['wide_lista'])),
    ((0, 0x83F4), 'a5 72 18 69 20', lambda s: jsr(s['wide_lista_end'])),
    ((0, 0x8417), 'bd c6 03 d0 2a 20 67 84', lambda s: jsr(s['wide_entry_a']) + bytes.fromhex('d0 2a')),
    ((0, 0x84A7), '38 e5 2e 9d 6c 03 a5 76 e5 2f 9d 5a 03', lambda s: jsr(s['wide_spawnx'])),
    # List B (bank 0): its right and left reads (JSR $8656) and its slot (LDA $03C6,X; the BNE
    # kept).
    ((0, 0x856F), '20 56 86', lambda s: jsr(s['wide_bcol_r'])),
    ((0, 0x8583), '20 56 86', lambda s: jsr(s['wide_bcol_l'])),
    ((0, 0x859C), 'bd c6 03 d0 8c', lambda s: jsr(s['wide_entry_b']) + bytes.fromhex('d0 8c')),
    # List B's motion (LDA $4E / CLC / ADC $60): first its waiting records and the slotless
    # sleepers' wakes (margin_reserve, margin_freeze_slotless).
    ((0, 0x852E), 'a5 4e 18 65 60', lambda s: jsr(s['wide_b_retry'])),
    # The sprite build's end (bank 2, LDX $6C / LDY $6F): the slotless sleepers' pictures.
    ((2, 0xA429), 'a6 6c a4 6f', lambda s: jsr(s['wide_sl_draw'])),
    # Mikey's attacks (mikey_attacks_4_3): his shots' move with the camera and edge test (bank 6,
    # the add of $4E and CMP #$08 / CMP #$F8; on to the removal), the collisions' test of the
    # object (bank 0, LDA $0300,X / AND #$81; the BNE kept) and the shots' distance (LDA $035A,X
    # / SEC / SBC $035A,Y).
    ((6, 0x91C0), 'bd 5a 03 18 65 4e 9d 5a 03 c9 08 90 04 c9 f8 90 0c',
     lambda s: jsr(s['wide_shot']) + branch(0x90, 0x91C3, 0x91DD)),
    ((0, 0xB0A6), 'bd 00 03 29 81 d0 e4', lambda s: jsr(s['wide_hitgate']) + branch(0xD0, 0xB0A9, 0xB091)),
    ((0, 0xB282), 'bd 5a 03 38 f9 5a 03', lambda s: jsr(s['wide_hitdx'])),
    # Edge spawns (margin_edge_spawns): the swooping enemy's place past the right edge (bank 0,
    # LDA #$20 / STA $035A,X).
    ((0, 0x969C), 'a9 20 9d 5a 03', lambda s: jsr(s['wide_edge7'])),
    # List C (bank 0): its window's ends (LDA #$10 / LDA #$F0, JSR $B69C) and the thing's page
    # (LDA #$00 / STA $03EA,X / STA $0300,X), twice.
    ((0, 0xB711), 'a9 10 20 9c b6', lambda s: jsr(s['wide_cwin_lo'])),
    ((0, 0xB71A), 'a9 f0 20 9c b6', lambda s: jsr(s['wide_cwin_hi'])),
    ((0, 0xB6E4), 'a9 00 9d ea 03 9d 00 03', lambda s: jsr(s['wide_citem'])),
    ((0, 0xB7A1), 'a9 00 9d ea 03 9d 00 03', lambda s: jsr(s['wide_citem'])),
    # List C's slot search (bank 0, LDX #$05 ... RTS): a thing refused for its slots kept in a
    # record and tried again (wide_c_slot, listc_retry).
    ((0, 0xB776), 'a2 05 bd c6 03 f0 06 e8 e0 08 90 f6 60',
     lambda s: jsr(s['wide_c_slot']) + branch(0x90, 0xB779, 0xB783) + b'\x60'),
    # The walking thing $39's turn back off the screen (bank 0, LDA $035A,X and its two tests,
    # walking left and right), moved with the band.
    ((0, 0x8276), 'bd 5a 03 c9 c0 90 04 c9 c8 90 23',
     lambda s: jsr(s['wide_turn_l']) + branch(0x90, 0x8279, 0x82A4) + jmp(0x8281)),
    ((0, 0x828A), 'bd 5a 03 c9 41 b0 04 c9 38 b0 0f',
     lambda s: jsr(s['wide_turn_r']) + branch(0x90, 0x828D, 0x82A4) + jmp(0x8295)),
    # The distance to Mikey of types 5 and 8 (bank 0, JSR $9887): 16-bit for an object of a
    # margin.
    ((0, 0x94AF), '20 87 98', lambda s: jsr(s['wide_mdx'])),
    ((0, 0x97D8), '20 87 98', lambda s: jsr(s['wide_mdx'])),
])
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's last call (JSR $C47D), the frame's logic done: 255 lines.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC0BC, '20 7d c4', lambda s: jsr(s['wide_clock'])),
    ]),
    # Invincible, bytes only: the energy's loss of an enemy's touch and of the hurting places
    # (bank 0 $B171, SBC $68, the path of $B14E and $B49F) and of a bomb's blast (bank 6 $9221,
    # SBC $38) made SBC #$00: the hurt still knocks Mikey back. A fall into a pit (bank 6 $8141)
    # still loses the life.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        ((0, 0xB175), 'e5 68', 'e9 00'),
        ((6, 0x9225), 'e5 38', 'e9 00'),
    ]),
    # Level select: the play loop's test of the pause (LDA $04 / LDY $15): Right or Left held and
    # Select pressed goes to the next or previous area (src/wide.s wide_level).
    ('level_select', 'Level select (hold Right / Left, press Select: next / previous area)',
     'Choix du niveau (Droite / Gauche tenu, Select : zone suivante / précédente)', [
        (0xE3C0, 'a5 04 a4 15', lambda s: jsr(s['wide_level'])),
    ]),
    # Smooth scrolling: the play loop's copy of the camera into the scroll (JSR $E05B).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE01B, '20 5b e0', lambda s: jsr(s['wide_smooth'])),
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
    code, sym = assemble(list(DEFINES) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def moved(address, original=None):
        """The build's place (and bytes) of the USA's place."""
        place, own = PLACES.get(address, (address, None))
        return place, own or original

    def hook(group, address, original, new):
        address, original = moved(address, original)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address) if isinstance(address, int) else address
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(moved(address)[0]), length)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (see src/wide.s: what the hack keeps of its own is worked out again from the game's).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global NAME, REGION, DEFINES, PLACES
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of The Goonies II'
    NAME, REGION, DEFINES, PLACES = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
