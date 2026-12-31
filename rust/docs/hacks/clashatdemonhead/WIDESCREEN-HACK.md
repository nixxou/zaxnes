# Clash at Demonhead (USA): the widescreen hack

This document describes completely the modification of *Clash at Demonhead (USA)* that Zaxnes
ships as a built-in hack pack, and its build for the Japanese release *Dengeki - Big Bang!*. The
appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces.

Studied from the disassembly in `clashatdemonheadwide/disasm/zaxnes-local` (`SOURCE.txt`): a local
project of the USA build. Its `HANDOFF.md` gives the pad's bits wrong; the game's own bits are
A `$01`, B `$02`, Select `$04`, Start `$08`, Up `$10`, Down `$20`, Left `$40`, Right `$80` (`$26`
held, `$28` new presses), checked at run time. Every fact below was checked in the disassembly and
with the probes in `clashatdemonheadwide/probes` (`zz_new.rs`, with the accessors of
`tools/zaxnes-probe-accessors.patch`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Clash at Demonhead (USA)*, MMC1, 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM, horizontal mirroring, NTSC |
| Source data (iNES header excluded) | CRC-32 `82AFA828` |
| Packs | `clashatdemonhead-widescreen.zxpk` (format 2, NTSC, MMC1); `clashatdemonhead-japan-widescreen.zxpk` for *Dengeki - Big Bang! (Japan)* (`23BF0507`, NTSC) |
| Other builds | *Dengeki - Big Bang! (Japan)*: banks 4 and 5 identical, the fixed bank's code the hack uses at the same places, bank 6's play loop 330 bytes on, the route map (bank 2) and the new game (bank 3) moved; built with `-D JAPAN` and `JAPAN_PLACES` (`tools/build.py`), the decoder the USA's (same map, same tables, same RAM). *Dengeki - Big Bang! (Japan) (Beta)* (`0C462638`), a prototype whose eight banks all differ (3758 to 15726 bytes each), the same code shifted with its RAM the same: built with `-D BETA` (the other game addresses of `src/wide.s`) and `BETA_PLACES` (every hook's place found by its code), the decoder its own bank 1 tables (`CLASH_AT_DEMONHEAD_BETA`: the records at `$95BB`, the event tiles' tables `$24` bytes lower). Not done: the fan hacks and translation of the Hackset (map edit, SRAM saving, Spanish), other CRCs that no pack accepts |
| Changes | new code in the zone fantome (`$2000`-`$3FFF`, 8 KiB shown, run with the machine held: the resident 2 KiB and page 0 for everything but Bang's attacks, which are in page 1, `$500B` = `$81`, its 6 KiB at `$2800`-`$3FFF` from code offset `$2000`; the extension's registers and RAM at `$5000`-`$5FFF`), hooks in the fixed bank and in banks 1 to 6; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **The frame.** The NMI (`$FF00`) only copies the sprites (`$FF06`-`$FF0E`) and counts the frame
  (`$20`, the clock `$21`-`$23`); it is enabled only inside the wait `$FF1F` (its loop `$FF28`-
  `$FF2B`, `CMP $20 / BEQ`). The play loop (bank 6 `$B69F`-`$B9D1`) does the frame's video work
  right after that wait (it ends near line 257), then the logic, the objects (bank 5, through
  `$CB1F`), then waits for sprite 0 under the status bar (`$B9B5`, `JSR $9323`, the split near
  line 206; the game reaches the wait at line 81 on average, 186 at most over 1500 frames of
  play), does about 26 lines more after it (`$9350`, the terrain probes' addresses, the player's
  sprites) and waits again (frame end at line 232 to 234). A frame that ran into the vblank
  corrupts the terrain probes' VRAM reads (`$BA0F`): the player reads a door tile, `$0343` = 1,
  and the route map comes up. The hack never lets the frame end later than the original's.
- **The camera.** `$29` the scroll's x, `$2A` its y, `$033D` the screen, `$033E` the area's last
  screen; `$39` bit 7 an area up and down (one screen wide). The objects' frame is
  `$033D` x 256 + `$29`; the map's data, `($033D - 1)` x 256 + `$29`.
- **The map.** `($3A)` + screen gives the screen's id (bank 1); bank 1 `$95DF` + 4 id its upper
  and lower strips (bytes 0-1 columns 0-7, 2-3 columns 8-15); `($40)` + 8 strip + (column & 7) a
  block (bank 1); `($4A)` + 8 block (bank 0) its 8 metatiles; the upper strip's rows 1-7 are the
  tile rows 0-13, the lower's 0-7 the rows 14-29; `($42)` + 4 (m & `$3F`) the metatile's four
  tiles (bank 1), m >> 6 its palette. Bank 1 `$8FB2`-`$8FEC` patches nine rooms after events
  (`$057A` bits, `$0591`). The left 8 pixels are hidden by PPUMASK; 13 masking sprites (0-12, x
  248, tile `$FE`, `$C2FC`) hide the right column.
- **The objects** are 10 dense slots of `$12` bytes at `$0350` (+0 status: b7 shown, b0-6 the
  kind; +1 screen y; +2 screen x; +3 world y; +4 world x low; +5 the screen; +6 flags: b7 facing,
  b6 out of the band, b0-3 the frame; +`$10`/`$11` the picture's cache), `$034D` their count,
  removal `$EE96` (the last moved into the removed one). The bands (`$E8EC`): `$044E` the camera's
  16-pixel column, `$044D` 4 columns to the left, `$044F` 16 to the right, `$0450` 20 to the right
  (at most the area's end). `$F6F9` puts each object against them: a hidden object (b7 clear) is
  not moved by its handler, not hit, not drawn; past the far bands it is removed (`$F79A`).
  The objects' AI runs 3 per frame (`$E8`, `$E9`). The sprites are built in bank 0 (`$B000`, 63
  down to 24; the kinds' pictures `$B14E`, `$B20E`).
- **The spawns** come from the area's list (`$E0`, entries of 3 bytes: 16-pixel column, y, kind;
  cursor `$E3`), read by bank 4 (`$8262`: the right edge's column `$82B1`, cam16 + 16; the left
  edge's `$82E2`, cam16), made by `$81C1` (per-kind limits: fewer than 3 objects of kinds 1-3,
  `$8449`; fewer than 4, `$843F`; the entries last made `$045B`/`$045C`). No code makes an enemy
  at the screen's edge from nothing: no generators. Emitters (kind `$47`) make their shots (kind
  `$30`) at their own place.
- **Bang's attacks**: the weapon `$053D` picks one of five handlers (bank 6 `$88E5`, table
  `$88F7`): 0 the gun (`$8901`: two shots, x + speed `$053F,X`, removed at x >= `$F8`, `$897E`),
  1 the wave (`$8A4A`: its x Bang's plus an offset, removed `$70` to his right or `$60` to his
  left, `$8B8E`), 2 the arc (`$8BBB`, removed at x >= `$F8`, `$8CA9`), 3 the beam (`$8CF1`: four
  sprites in a column sharing one x, set by `$8E02`, removed at x >= `$F8`, `$8DCE`), 4 the bar
  (`$9008`, a weapon of rooms `$61` and `$73` only, `$BB3D`: four records x, x + 8, x + 16,
  x + 24, removed when the last reaches `$F8` going right, `$907D`, or the first is below 8 going
  left, `$9085`). Their sprites are four records in OAM format at `$04F6` (y, tile, flags, x;
  y `$F8` free), laid out by bank 6 `$9166` at OAM byte `$0214 + $0529`. A gun's or arc's shot
  stopped by a wall (its terrain probes `$0496 + $0A` + shot, the arc's lower `$0C` + shot; a
  tile below `$37` is solid, `$30` a breakable block whose tile `$47` the next vblank writes,
  `$BA0F`) leaves a spark in the record 2 further (`$8A04`). `$E855` (called by `$E7D3` at the
  objects' loop's start) works out the hit points `$0445 + 2k` (y + 4, x + 4 of record k; the
  beam's y range `$0445`-`$0447` at x `$0446`), which the objects' handlers compare with their
  boxes in screen pixels (`$EF9B`, the beam's `$F055`), for shown objects only (`$F5D7`, `$FCB0`,
  `BMI`); a hit removes the shot (`$EFEA`) and makes a spark object (kind `$5D`, `$E64B`) at its
  place. No other routine removes a shot at the screen's edge.
- **The damage**: the energy `$9F`; `$C4F9` takes it (unless `$B4`), called from bank 2 `$A585`
  and bank 6 `$846D`, `$956A`, `$960F`, `$ACAF`, `$AD2D`, `$AD62`, `$AD89`; bank 5 `$907F` empties
  it at once (pits).
- **Routes.** 42 routes (`$0342` 0-`$29`, table bank 1 `$9160`). The route map (bank 2, `$8010`
  with mode `$05B3`): mode 0 at a new game (`$9927`, waits for Start, shows "current route"),
  mode 1 at a route's end (`$9936`: B cycles the connected roads `($DC)`, A confirms; the number
  `$05B8` in BCD, drawn by `$99C0` as two sprites; `$99AE` sets `$0342`). A new game enters route
  `$10` = 0 (bank 3 `$AE52`, then `JSR $CA04`). The far calls: `$E5B5` bank 0, `$E5C9` bank 4,
  `$E1BA` bank 1 (pushed `$E600`, popped `$E614`, which clobbers X; MMC1 writes `$E544`).

## The contract (REQUIREMENTS.md A1-A13, REVIEW.md)

Gone through on 2026-12-31 (branch `fix/cad-contract`): what the pack had, and what this round
added.

| # | Requirement | Here |
|---|---|---|
| A1 | margins from the game's data | had: the decoder from the map (`wide_decode/clashatdemonhead.rs`), self-checked |
| A2 | enemies alive in the margins | had: `margin_enemies` (0), awake in the margins with `margin_freeze` off |
| A3 | asleep enemies, grey | had: `margin_freeze` (5), `margin_freeze_tint` (6); woken at the game's own column |
| A4 | Bang's attacks into the margins | **missing, added**: `bang_attacks_4_3` (7, off: they reach the margins and hit there; on: the game's 4:3 limits) |
| A5 | generators pushed to the wide edge | not here: the game has no generators (below, "Not here, for this game") |
| A6 | reserve, slotless | had: `margin_reserve` (9), `margin_freeze_slotless` (10) |
| A7 | invincible | had: `invincible` (1) |
| A8 | no slowdown | had: `no_slowdown` (2) |
| A9 | smooth scrolling | had: `smooth_scroll` (3) |
| A10 | level select | had: `level_select` (4), on the route map |
| A11 | margin 0, options off: the original | had, checked again with the new hooks (5) |
| A12 | every build | had: Japan and its Beta; the new hooks built for both (the Japanese build's places the USA's, the Beta's 12 bytes lower) |
| A13 | disassembly, doc, probes | had (`disasm/zaxnes-local`, this doc, `probes/`) |

REVIEW.md: point 1 (each option's label against its code: the new bit gates only the weapons'
tests and what follows them), point 2 (the spawns are unchanged by this round), point 3 (the
decoder is unchanged; the shots' probes in a margin are answered by `probes_pass`, the margins'
objects' own reader of the map), point 4 (section 5).

## 3. The hack

- **The widescreen** (component `widescreen`, group `core`): the reset vector (`$FFFC`) goes to
  `wide_boot`, which asks for the margin (`WIDE_REQ` 248) and goes on to the game's reset at
  `$C100` in 14 cycles, the reset's PPU waits polling on the same cycles (checked by parity). The
  margins' background is the decoder's (`wide_decode/clashatdemonhead.rs`): the map above, for
  the areas across (`$39` b7 clear), rows 0-29 of nametable 0, the event patches applied, a
  self-check of 28 of 31 columns (tile and palette) against the nametable before any margin is
  shown; the masked column is decoded (`decodes_masked_column`) and the 13 masking sprites are
  given to the host (`masking_sprites`, while sprite 0 is tile `$FE` at x `$F8`). The areas up
  and down are one screen wide: their margins stay empty.
- **Enemies in the margins** (component `margin_enemies`, bit 0): the NMI (`$FF06`, `wide_nmi`)
  reads the host's margin, works out the objects' margin OM (the margin in whole 16-pixel
  columns, at most 240) and shows the second sprite page only on the NMI right after a frame whose
  margins' pass built it (`WV_SHOW`), cleared on its first use (`WV_EXINIT`): hidden from the
  first NMI after the game stops building its sprites (the route map, the talks, the menus). Margin 0 or the
  option off: the original. What the margins show:
  - the game's own hidden objects (b7 clear) whose world place is in a margin, drawn on the
    second page from their kind's picture (bank 0's tables, the facing and frame of their flags),
    only their sprites wholly in a margin;
  - the list's entries whose column is in a margin, ahead of the game (`margin_spawns`, a
    sliding window over the list: `WV_KLO`, `WV_NENT`; the entries already made are skipped
    through `WV_ALIVE`, and those met once at `WV_DONE`, cleared out of the band);
  - the pictures of objects the game removed past its far band (`wide_gone`, `$F79A`, records
    of 6 bytes), while they stay in the margin.
  All the work comes after the sprite-0 wait (`wide_after_split`, bank 6 `$B9B8`, after the
  game's `$9350`, X and Y kept): the list's scan, the awake handlers, the drawing, held (see CPU
  time): the split is the original's. The bands
  (`wide_bands`, `$E91B`) are the game's unless `margin_freeze` or `margin_freeze_slotless` is
  off. With `margin_freeze` off the far bands move out by OM (the objects then live on in the
  margins). With `margin_freeze` on and `margin_freeze_slotless` off (kept mode, `WV_KEEPM`) the
  game's far bands stay its own: it removes its objects where the original does, on its own time
  (`$F79A`, the loop's `$80DC`, `$EE96`), and the hack puts each one back at the loop's end, asleep
  in a new last slot (`keep_back`, not kinds `$29`-`$2C`, the made-once list's, and never in an area up and down, where no object is a margin one); the wide far
  bands are swapped in only while an object the original does not have runs (`wide_iter`,
  `turn_back`).
- **Asleep in the margins** (`margin_freeze`, bit 5, off by default): an entry in a margin is a picture (or,
  with `margin_freeze_slotless` off, an object made ahead whose handler is skipped:
  `wide_handler`, bank 5 `$8083`). It never wakes by itself: on the screen's columns it stays
  hidden (the game's own hidden path, `$F7A3`) until the game makes the entry at its own column
  and time: `wide_game_spawn` (bank 4 `$82D3`, `$8301`, `JSR $81C1`) lets the game make it there,
  the game's new object stays and the hack's leaves (`made_asleep`), as in the original. Off: the
  entries of the margins are made at once (object slots permitting) and, as every object of the
  margins, act as on the screen (below).
- **Grey** (`margin_freeze_tint`, bit 6, off by default): the asleep pictures and objects drawn grey (the
  second page's flag bit 0).
- **No slot taken** (`margin_freeze_slotless`, bit 10, off by default): the entries of the margins are
  pictures only, the objects the game's own. With it on (and `margin_freeze` on), the game's RAM
  stays the original's: checked over 900 frames of play at margin 128 (only the stack's
  `$01F0`-`$01FB` differ, the hack's calls), and the births (kind, column, y, frame) identical
  over 1500 frames.
- **The next enemies on time** (`margin_reserve`, bit 9, on): before the game makes an entry at
  its column, the objects only the margins keep leave (`evict`: those made ahead and asleep, and
  hidden objects past the original's far band, through `$EE96`), so the game's per-kind limits
  (`$8449`, `$843F`) see the original's objects and its free slots. Without it the game's
  `$81C1` still sees the original's slots alone: the objects only the margins keep are taken out
  of `$034D` while it runs and put back after the original's (`spawn_hidden`; with a full table
  the last of them leaves, its entry free again).
- **Bang's attacks into the margins** (`bang_attacks_4_3`, bit 7, off: they reach the margins;
  its bit read by the code, in the `margin_enemies` component; on, margin 0 or an area up and
  down: every test is the game's own, on its own cycles). The code is in the zone's page 1
  (`$500B` = `$81`), entered through stubs in the resident 2 KiB (`P1HOOK`: the hold, page 1,
  the body; `p1_exit`: page 0 again, the game's A, X, Y and flags, on to the game's way after the
  test) and from page 0 through `p1_call`.
  - Each record's x is followed on 16 bits (`true_x`: its last x `WS_LX` and the signed 8-bit
    move since give the high byte `WS_HI`; a record not followed, or moved by more than 32 pixels,
    the game reusing the records for its death scenes, starts on the screen; `track_all` at the
    weapons' dispatch, the objects' loop's start and after the split; a spark born at the place
    of a shot stopped in a margin takes its high byte). Persistent at `$5F0`-`$5FB`, past the gone
    pictures (the slots' records take `$600`-`$6B3`, `$700`-`$7B3`, `$F00`-`$FB3`).
  - The weapons' tests of the screen's edge (bank 6) see the wide view's: removed below -OM or
    at 256 + OM - 8 and past (`out_of_view`, OM the objects' margin): the gun `$897B`
    (`STA $04F9,Y / CMP #$F8 / BCS`, `b_t0`), the arc `$8CA6` (the same, `b_t2`), the beam
    `$8DCB` (`JSR $8E02 / CMP #$F8 / BCC`: `$8E02`'s three stores done there on their cycles, its
    return address `$8DCD` left on the stack as the JSR leaves it; the four records take the
    first's high byte, `b_t3`), the bar `$907A` (going right: the first record's x and the
    fixed offset of the last, which is no sprite, `b_t4r`) and `$9082` (going left, `b_t4l`),
    the wave `$8B8E` (its distance from Bang on 16 bits, and the wide view's edges, `b_t1`).
  - The records of a margin are drawn on the console's page with their high byte
    (`WIDE_SPRHI` + `$0529` + `$14` + 4k, written after the split, before `$90C8` lays the
    player's sprites out; not when it skips them, `$B9` b7).
  - Their terrain: the gun's and the arc's probes in a margin (`$0A`, `$0B`, `$0C`, `$0D`) are
    marked for `probes_pass` with their true x (`mark_probe`) and answered from the map as the
    margins' objects' are; the answers go over the vblank's reads at the weapons' dispatch
    (`$88E5`, `b_disp`), before the weapon reads them; a breakable block (`$30`) there is a wall,
    its tile being written only into the screen's nametable. Past the area: blank, solid.
  - Their hits: at the objects' loop's start (`shots_loop_start`, after `$E7D3`) the hit points
    of the records in a margin are set aside (`WS_PT`, `WS_PH`) and their y made `$FC`, which no
    screen object's box reaches (the beam's first point alone; `$F055` skips a `$0445` of `$F0`
    or more); for each awake object of the margins, `run_moved` gives them back as its moved
    camera sees them (`shots_moved_in`, 16 bits, held to 0-255), with every record's x
    (the spark of a hit made at its true place, `$EFCB`; the kinds that watch the shots, `$82E6`),
    and puts them back after its handler (`shots_moved_out`).
  - Asleep enemies (`margin_freeze` on) are pictures or objects whose handler does not run: the
    shots fly over them, as Castlevania II's asleep enemies cannot be hit (REQUIREMENTS C4); they
    wake at the game's own column.
- **Not here, for this game**: `margin_edge_spawns` (A5). The game has no generators: every
  object it makes was read in ROM. The makers (every `INC $034D`): the area's list (bank 4
  `$81DC`, its entries' columns, at the screen's edge columns `$82B1`/`$82E2`, which
  `margin_enemies` already moves to the wide view's edge: the margins' entries are made, or drawn
  asleep, as soon as their column is in the wide view); fixed world places of events (bank 4
  `$8161` kind `$22` at x `$2A0`, `$819E` kind `$53` at `$2C0`; bank 5 `$802C` kind `$3B` at
  `$2C8`); and children of an object at its own place (`$E64B`, `$E6A1`, `$E6CE`, `$F456`, bank 5
  `$8F95`, `$933D`, `$940C`, `$9567`, `$A23E`, `$A6F2`, `$A7FE`, `$B620`). No code reads the
  camera to place an object (`$E64B`'s `ADC $29` turns its parent's screen place into the world).
  Listing it would gate the list's read-ahead, `margin_enemies`' (REVIEW 1).
- **Awake enemies in the margins** (`margin_freeze` off): every object of the margins acts as on
  the screen. The game's handlers move and test only the objects it shows (a hidden one mostly
  stands still), from their 8-bit screen x `$0352`. So:
  - At a frame's end (`next_frame`) each hidden object whose true x is in a margin is marked
    (`WV_DEF`). The next frame's objects' loop runs it at its own place (`wide_handler`, bank 5
    `$8083`, `run_inloop`). When the original keeps it (its column within 4 of the screen's), its
    handler first runs as the original runs it, on the game's time: its hidden path, every cycle
    the original's; what that path writes is put back after (its slot, `$00`-`$06`, `$32`-`$35`,
    the throttle `$E8`, `$E9`: the writes of every hidden handler over 6000 frames of the
    original, `HIDW`). Then, held, it runs as on the screen, with the loop's throttle as it is: it
    takes a think turn (`$EA6F`, `$8F38`) only where its handler asks for one, on the same frames
    as on the screen (no turn is taken for it in advance).
  - Its handler runs under the game's own camera moved so that the object stands at x `$D0` on
    the right, `$18` on the left, or nearer the edge when its true place is near the wide view's
    edge (x - OM on the right, x + OM on the left: the wide view's edge is then the screen's,
    `run_moved`). Every screen x test of the game reads it as at its true place in the wide view:
    inside it (the walkers' turn `$F688`, its `$F69F` above `$D0`-`$F8` by width class and `$F6A8`
    below `$10`, which turn them back at the wide view's edge; the edge tests `$893A`, `$9C7E`,
    `$A3B1`, `$ACBD`, `$BBF1`, `$BC3B`, `$BC5E`, the emitters' `$B74E`) and out of the screen's
    middle (`$B14C`, `$B1DE`, room `$25`'s `$9715`). The bands `$044D`-`$0450` are worked out for
    that camera as `$E8EC` does, so the game itself shows it (`$F6F9`), makes its shots and
    children at their true place (`$E64B`) and its touches; the player's screen x as seen from it
    (`$0303`, his boxes `$0442`-`$044C`) is his true one less the move, held to 0-255 (past it he
    is more than a screen away: the distances `$F42C`, `$BCAB`, `$BD25` and the touches `$EED4`,
    `$EF9B`, `$F0C5` come out as from the true place); the player's x is put back with the
    handler's push (kind `$28`, `$9015`).
  - Its terrain probes (queued at the moved camera's screen x, read by the game in the nametable
    at the next vblank, `$9350`, `$BA0F`) are answered from the map at the true place
    (`mark_probes`, `probes_pass`, as the decoder) and written over the vblank's reads before
    the next frame's first margin handler (`apply_probes`). Past the area: a blank tile.
  - Its handler done, the camera is put back and the object hidden again (the margins' pass draws
    it), or shown by `$F6F9` when it walked in; the loop's own end follows (`$8086`-`$80E7`: past
    the far band it leaves); what it made runs later in the same loop.
  - The objects the original has no such object for (`margin_only`: made by the hack, by the runs
    above, or past the original's far bands) are held through all of their iterations of the
    objects' loop (`wide_iter`, `$807C` to `$80FE`) and of the sprites' build (`wide_spr`, bank 0
    `$B021`, `$B03C`, `$B055`): they cost the original nothing.
## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects and the list's entries of the margins drawn there |
| `invincible` | 1 | off | no energy lost, the pits too |
| `no_slowdown` | 2 | on | overclock 255 each frame: no lag frame |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | the route chosen on the route map |
| `margin_freeze` | 5 | off | the margins' entries asleep until the game makes them at its column; off, every object of the margins acts as on the screen |
| `margin_freeze_tint` | 6 | off | the asleep ones in grey |
| `bang_attacks_4_3` | 7 | off | on: Bang's shots removed at the screen's edge, as in the game; off: they fly on into the margins, hit their enemies and stop at their walls |
| `margin_reserve` | 9 | on | the margins' objects leave when the game makes its own |
| `margin_freeze_slotless` | 10 | off | the asleep ones are pictures: no object slot |

- **CPU time.** The hack's code runs in the zone with the machine held (`$5007` bit 6): it takes
  none of the game's frame time. The game's routines it calls for the margins (the list's scan,
  the sprites, the awake runs) run held too (`$501F`). Each hook gives back the cycles of the
  game's code it stands in for instruction by instruction, with their reads and writes (lot
  WAG-CORE2: `CR` `$501E` for an instruction's last read cycles, `CK` `$5024` for the reads of
  one that goes on, `CW` `$5023` for its writes; the patch's `JMP` standing for the first
  instruction's first 3 cycles, a `JSR` for the game's own `JSR`): the bands 45 to 48 cycles by
  path in 15 instructions, a gone object 14 in 4, the objects' loop's and the build's next
  object 7 in 3, so an interrupt or a DMC fetch falls on the original's instruction and cycle.
  The hooks once a `JSR` over a shorter instruction are `JMP`s (`$FF06`, `$EE98`, bank 4
  `$802F`, bank 0 `$B03C`, the route map's `$9927`, `$993E`); two stay `JSR`s over two
  instructions of exactly 6 cycles: `$FF09` (`LDA #0` / `STA $2003`, inside the NMI, where no
  interrupt can come: the game has no IRQ source) and bank 3 `$AE52` (`LDA #0` / `STA $10`, the
  route map's new game, `$5020` 3). No hook's bytes but its first are a branch's or a jump's
  target (`probes`' scan of the disassembly). The weapons' hooks (all `JMP`s) stand for the
  first 3 cycles of an instruction of 4 or more (`STA $04F9,Y`, `LDA abs`, `LDA abs,Y`,
  `JSR $8E02`) and charge the rest per instruction on the path the game takes: the store's dummy
  read and write (`CK 1`, `CW 1`), the compare, the branch taken or not; the wave's distances on
  the path its 8-bit values take; the beam's `JSR` pushes (`$5024` `$82`), its last read, the three
  `STA abs,Y` of `$8E02` (`CK 4`, `CW 1`) and its `RTS` (`CR 6`). With the option on or margin 0
  the decisions are the game's, so are the cycles.
  Every hook starts with `HOLD_IN`: a state made without the pack leaves `$5007` bit 6 off, so
  the hook sets it and gives back the 20 cycles that ran before it as a debt. The NMI's hook,
  the first to run after such a load, sets it in 12 cycles (`BIT`, `BVS`, `LDA`, `STA`) and gives
  back 10 at once, the last 2 at the next hook (`WV_OWE`): a debt still running into the NMI's
  OAM DMA, 12 cycles after, would leave the CPU a cycle off. Checked from states made with
  `PATCH=0` at frames 1040 and 1700 of the judge's `p7`, 1200 frames with the pack (options `1`
  and `661` at margin 0, `261` and `661` at 128): every frame to the dot, the RAM the original's
  at margin 0 and with `661`.
  The objects' loop and the sprites' build work out the original's own count `WV_N` (the objects
  not only the margins'): the loop's gate (`$805C`, `wide_loop_gate`) and the build's
  (`$B000`, `wide_spr_gate`) take the original's skip when it has none (the loop and the build
  then run all held, what they write put back, `WV_GSAVE`, `wide_after_loop` at `$8101`); the
  loop's first object `($E9 + 1) mod WV_N` (`$806F`), its next and its end (`$80E7`), the
  build's first object and turn (`$B011`, `$B058`, `$034E mod WV_N`) and its wrap (`$B042`) are
  the original's, the objects only the margins keep put after the original's (`partition`,
  stable). A removal of an object of the original's (`$EE98`, `as_original`) runs on the
  original's slots alone: the original's last slot (`WV_N - 1`) moved into the hole, the test of
  the loop's object `$0451` as the original makes it; the objects only the margins keep close
  the gap after, held (`$EECE`, `wide_removed_end`). The frame's held work leaves the game's
  scratch `$00`-`$0F` and `$32`-`$35` as it found it. Through each iteration of an object of
  the original's the objects only the margins keep are parked at the slots' end and `$034D` is
  the original's count (`park`, `unpark` at `$80E7`): its handler's loops over the slots, its
  children (`$E64B` and the 18 other makers at `$034D`) and its removal see the original's
  slots, the freed ones cleared as the original's are; a parked object a new one of the original's
  overwrote (a full table) leaves with all its slot's records, its entry free again; the loop ends only once the original's own run and every object only the margins keep have had their turn, so an object dropped after its turn never cuts the original's run short. The game's reset of its objects (bank 4
  `$802F`, a new area or room) clears the slots' records (`wide_reset`).
  The original's own work stays on the game's time: the hidden path of an awake object the
  original keeps (above), and the game's spawn of an entry the hack made ahead (`spawn_sandbox`:
  `$81C1` runs as the original runs it, every cycle and its answers Y and C, its records of the
  entries last made kept, the rest of the RAM but the stack put back; the hack's object then the
  game's own). An entry the game made goes to `$81C1` as in the original; its object kept only
  by the margins leaves first (`drop_kept`). An NMI taken in the zone is the game's time in the
  core itself (feat/wide-new 5cdbdf8d): the hack gives nothing back for it.
  Measured frame by frame against the original, the position of the sprite 0 wait's end (bank 6
  `$B9B8`), of the frame's end (the wait `$FF28`) and of bank 6 `$9323` in PPU dots, and the
  frames without an NMI (the game's `$22`), 6000 frames from power-on with play (`lines.sh`,
  `ana2.py`): at margin 0 (options `1`, `61`, `261`, `661`) and at margin 128 with every
  `margin_freeze` combination (`21`, `61`, `221`, `261`, `661`) every frame to the dot, the same
  15 lag frames; the objects' sprites (OAM, every frame of route 1's 3000 at `261`) the
  original's in order and set. The judge's route 17 to area `$25` (7700 frames, `273` at 128 and
  248, `73` at 248): to the dot, the made-once list `$0420` the original's. The judge's `p7`
  (3000 frames): to the dot at `21`, `61`, `221`, `261`, `661`. In a busy scene (10 objects
  poked at frame 1300, 1800 frames): to the dot at `661` and `261` (128) and `1` (0); with
  `61` the poke writes the game's objects over slots the hack's held (not a path of the game:
  their records stay the hack's). Awake (`601`, `201`, `1`) the play differs (the margins'
  objects act). The Japanese build and prototype the same: to the dot at 128 with `61`, `261`,
  `661`, and at 0.- **No slowdown** (component `no_slowdown`): the NMI's OAM address write (`$FF09`, `LDA #$00 /
  STA $2003`) becomes `JSR wide_clock`: overclock 255 first. The game itself rarely lags.
- **Smooth scrolling** (component `smooth_scroll`): the play loop's end (bank 6 `$B9D1`, `JMP
  $B69F`) reports the next picture's camera: across, x = (`$033D` - 1) x 256 + `$29`, y `$2A`,
  the playfield's bottom line 208; up and down, y = `$033D` x 240 + `$2A`. Checked over 900 frames
  of play: the camera reported equals the PPU's scroll modulo 256 on all 595 moving frames
  (the nametable bit differs by one screen on 256 of them: horizontal mirroring, the same
  picture).
- **Invincible** (component `invincible`, bytes only): `$C4F9`'s `LDA $B4 / BNE` becomes `LDA #1 /
  BNE`, the game's own no-damage path, for every hit and hurting place (its 8 callers); the pit's
  `STA $9F` (bank 5 `$907F`) becomes two NOPs. Checked: 6000 frames from power-on with fighting
  inputs, the energy stays `$10` (it reaches 0 and the game ends without the option); in the
  Japanese build, 3000 frames, `$10` against 0.
- **Level select** (component `level_select`): on the route map, at a new game (mode 0, `$9927`)
  and at each route's end (mode 1, `$993E`), both `LDA $28 / AND #mask` become `JSR wide_pick0` /
  `wide_pick1` + NOP: a press of Select or Up shows the next route, Down the one before, Right and
  Left ten on and back, over the 42 routes (1-42 shown, wrapping), the map's own number `$05B8`
  redrawn by its own `$99C0`. Mode 1 enters the number shown through the game's own `$99AE`; a new
  game's `LDA #0 / STA $10` (bank 3 `$AE52`) becomes `JSR wide_start_route`; the first press at a new game counts (the map's `$05B8` is still 0 then, taken as route 1): the number - 1 once
  the player changed it (`WV_PICKED`), else 0. The route is entered by the game's own code, so the
  states and the game go on as in any route. Presses only (`$28`): holding a button steps once.
  Checked: at the new game, Select x 2, Up, Left: 36 shown, route `$23` entered and played; at its
  end, Select, Right: 5 shown, A, route 4 entered; the same in the Japanese build (35 shown, route
  `$22`). The map's road marker stays where the game puts it (a picture of the network).

With every option off and margin 0, the game is the original: only the reset hook is applied.
From power-on, 6000 frames with the menus, play with right, jumps and shots, a death and a game
over, every frame's RAM (stack included), nametables and picture identical to the ROM without the
pack (`PATCH=0 OPTS=0`, hashed each frame, `probes/parity1.ps1`), nothing pinned: 0 of 6000
differ, in the USA and Japanese builds. Savestates are
portable: a state made without the pack goes on with it (and the reverse) to the same game RAM.

## 5. Checks

- The decoder's model against the nametables: 960 of 960 tiles of the screen (the game's own
  drawing) in the first route; visual sheets at margin 128 across routes, the talks' screens with
  empty margins, the areas up and down empty.
- Played at margin 128 (USA and Japanese builds): the first routes walked right, the
  margins' enemies grey until the game makes them at their column, then theirs.
- Awake (`margin_freeze` off, options `601`, `611`), each object's place every frame
  (`CLASHLOG`): in the first route, two kind 6 fliers made ahead at x 320 and 352 move in the right
  margin from frame 110 and come in (the original makes the first at x 242 on frame 150); a kind
  $21 walker at x 365 walks in (338, 310, 282, then on the screen); in route 5, a kind $3E at x 358
  walks left in (329 by frame 1239) on its floor (y $B0 kept), and a kind $12 at x -51 in the left
  margin shoots: its kind $2E is made at x -43, its true place (8 pixels from it), and flies on in
  the margin. The probes' answers against the map's model (`probes/prbcheck.py`, 1500 frames of
  the first route): 29 of 29 the model's tile. With `margin_freeze` on, the game's RAM still the
  original's but the stack (900 frames, margin 128).
- The parity, lag, smooth scrolling, invincibility and level select measures above (`probes`:
  `parity1.ps1`, `parity.ps1`, `lag.ps1`, `births.ps1`, `ramdiv.ps1`, `smoothan.py`).
- Bang's attacks (2026-12-31, `zax-harness render` with `--hack-options`, `--trace-ram`,
  `--png-nes`, `--poke`; scripts in `probes/attacks/`): from a state on the first route (Bang at
  x `$90`, an emitter pair on the screen, a kind `$21` walker coming in from the right margin,
  held at y `$50` by a poke so that the gun's shots cross it), options `205` (hex, the defaults)
  at margin 128: the shots fly on past the screen's edge (x `$F8`, `$00`, `$10`, … with their high
  byte 1), drawn in the right margin, and are removed at 376 (256 + 128 - 8); two of them hit the
  walker in the margin at x 336 and 280 (shot removed, its spark kind `$5D` made there, the
  walker pushed back). With `285` (`bang_attacks_4_3` on) every shot is removed at the screen's
  edge, as the original's (the same records frame by frame as the ROM without the pack from that
  state), and the walker in the margin is never hit. Left side: shots fly to -128, removed at
  -130; a walker poked into the left margin hit at -58 and -54. The beam (weapon 3, a walker at
  y `$38`): it hits the walker in the margin (its `$0359` `$2E`, hurt), stops at 376; the arc to
  373, the bar (weapon 4, room `$61` poked) to 376 going right (its last record) and -130 going
  left; the wave stays within its reach of Bang. A margin's walls stop the shots: in the first
  route's right margin the cliff at x 272 stops shots at y `$69`, `$8B`, `$70`, `$81` (answers 02,
  06, 06, 02, the map's tiles), the spark there with the shot's high byte. The records unwrapped
  over 6000 frames of play (`unwrap.py`) stay within [-128, 374] at `205` (USA, Japan, Beta) and
  [0, 256] at `285`.
- Margin 0 against the ROM without the pack (a state at frame 1 with every option off, then
  6000 frames of play loaded with and without `--no-builtin-patches`, CPU RAM each frame): options
  0 equal on every frame, stack included; `1`, `201`, `81`, `281`, `661`, `6E1` equal but the
  stack's bytes of the hooks' calls (`$01EB`-`$01FB`), as before this round; the same with each
  weapon held by pokes (1-3, and 4 with room `$61`), options `1` and `281`. Japan and Beta: `0`
  equal, `1`, `281`, `6E1` and the four weapons at `281` the stack only.
- No regression: the pack before this round against this one at margin 128, options `285` and
  `6E1` (attacks on: the game's limits), `9B` and `29B` (invincible, smooth scrolling, level
  select, at 0 and 128): the same RAM frame by frame but the stack. Level select on the route
  map (Select presses): route 10 shown, route `$09` entered, as before. Invincible: the energy
  stays `$10` over 6000 frames (`$00` without).

Not checked: every route of the game to its end; the areas up and down at length; every kind
awake in a margin. The bosses: bank 4's lists give three candidates, area `$1A` (kind `$18`
alone, one screen wide), `$2E` (kind `$1D` alone) and `$24` (three `$52` and a `$1A`). None is a
route's start (bank 1 `$8D65`'s table); they are reached from the room before them through bank
1's `$8D19` (function 11 of bank 1's table at `$801F`): room `$19` leads to `$1A`, `$23` to `$24`,
`$2C` to `$2E` (`$8DBB`, `$8DE6`). Room `$23` is reached (route 16, the level select; it is
entered from room `$22` going left), but its way on to `$24` was not found in play, so no boss
arena was checked in play. In an area one screen wide the margins stay empty (the decoder shows
nothing past the area's screens) and nothing is made ahead (the list's entries are all within the
screen's 17 columns, the game's own); its objects hidden off the screen are drawn in the margins
as everywhere.

## 6. Appendices

### A. `src/wide.s`

```asm
; Clash at Demonhead (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $5000-$5FFF (widescreen fantome: 8 KiB of code shown, $2000-$3FFF). Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/clashatdemonhead.rs): the
; area's screens, from the game's own map.
;
; MMC1, 16 KiB banks: the fixed bank 7 at $C000. The NMI ($FF00) only copies the sprites and
; counts the frame; it is on only while the main loop waits for it ($FF1F, the wait $FF28). The
; play loop (bank 6 $B69F) does the frame's video work after that wait, then the logic, the
; objects (bank 5, through $CB1F), the wait for sprite 0 under the status bar ($9323), the
; player's sprites, and waits again.

EXT             = $5000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_CHARGE     = EXT + $01E    ; W: the machine runs n CPU cycles now, in a zone hold
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code (dropped each frame)
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once out of the zone
WIDE_WCHARGE    = EXT + $023    ; W: as WIDE_CHARGE, write cycles (the end of an instruction)
WIDE_GOON       = EXT + $024    ; W: read cycles (bit 7: write) of an instruction that goes on
LAYOUT_TIMELESS = $40           ; $5007 bit 6: the zone's code runs with the machine held
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page; bit 5: high bytes kept per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, flags at +4n+1 (bit 0 grey)
EXTRA_OAM       = EXT + $300    ; with WIDE_LAYOUT bit 2: the second sprite page, OAM format
EXTRA_HI        = EXT + $400    ; its sprite n's high byte of x at +4n, flags at +4n+1 (bit 0 grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_HI_RESERVE  = $02           ; bit 9: margin_reserve (the options' high byte)
OPT_HI_SLOTLESS = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 240           ; the objects' margin, in whole 16-pixel columns
.ifndef HACK_LINES
HACK_LINES      = 0             ; with the objects' margin (see the doc's measure)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without the objects' margin
.endif

; Hack RAM (EXT + $200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame, a multiple of 16 (0: the original)
WV_OMLEFT       = EXT + $201    ; 256 - OM
WV_LO           = EXT + $202    ; scratch
WV_HI           = EXT + $203
WV_A            = EXT + $204
WV_B            = EXT + $205
WV_OMC          = EXT + $206    ; OM / 16: the objects' margin in the game's 16-pixel columns
WV_EXN          = EXT + $207    ; the second sprite page: the next sprite's offset (4 n)
WV_EXFULL       = EXT + $208    ; 1 once its 64 sprites are taken
WV_EXINIT       = EXT + $209    ; $A5 once the second page is cleared
WV_SXL          = EXT + $20B    ; an object's screen x on 16 bits, low and high
WV_SXH          = EXT + $20C
WV_SY           = EXT + $20D    ; its screen y
WV_PTR          = EXT + $20E    ; its picture's address (2)
WV_COLS         = EXT + $210    ; the picture's columns, rows, the column left in the row
WV_ROWS         = EXT + $211
WV_COL          = EXT + $212
WV_SPX          = EXT + $213    ; the sprite's x, low and high
WV_SPXH         = EXT + $214
WV_SLOT         = EXT + $215    ; the object drawn (its slot's offset), the slots left
WV_LEFT         = EXT + $216
WV_FIRST        = EXT + $217    ; the slot the margins' pass starts at (turns each build)
WV_TINT         = EXT + $218    ; the sprites' flags (bit 0 grey)
WV_Y            = EXT + $219    ; scratch
WV_IDX          = EXT + $21A    ; the object the margins' pass is at (its number)
WV_LIST         = EXT + $21B    ; the area's spawn list (its address, 2): a new one clears the records
WV_CAM16        = EXT + $21D    ; the camera's 16-pixel column (the objects' frame)
WV_LBAND        = EXT + $21E    ; the wide band's first and last columns
WV_RBAND        = EXT + $21F
WV_K            = EXT + $220    ; the list's entry (its number) and its offset (3 k)
WV_E            = EXT + $221
WV_COUNT        = EXT + $222    ; the objects before a spawn
WV_SAVE         = EXT + $223    ; $045B, $045C kept (2)
WV_SIDE         = EXT + $225    ; the spawn's side: $81 right, $01 left (the game's $03)
WV_NPIC         = EXT + $228    ; the asleep pictures of the last scan (at most PICTURES)
WV_PICN         = EXT + $229    ; the picture drawn
WV_SAVEZP       = EXT + $22A    ; $00-$06 kept by the eviction (7)
WV_PIC          = EXT + $540    ; the pictures: column, y, kind, flags (4 bytes each)
PICTURES        = 16
WV_WY           = EXT + $231    ; the picture's world y, its flags
WV_FL           = EXT + $232
WV_X            = EXT + $233    ; X and Y kept
WV_YS           = EXT + $234
WV_T            = EXT + $235    ; SLOT_OFFSET's scratch
WV_LINES        = EXT + $238    ; the lines the margins' sprites took (the next frame's overclock)
WV_KLO          = EXT + $236    ; the first list entry in the wide band
WV_NENT         = EXT + $237    ; the list's entries
WV_TINTOK       = EXT + $227    ; 1 with margin_freeze and its tint
WV_ASLEEP       = EXT + $226    ; $80 while the hack makes an entry ahead with margin_freeze (0 else)
WV_DONE         = EXT + $500    ; per list entry (64): 1 once made while its column is in the wide band
WV_FARC         = EXT + $23B    ; the far bands' move this frame, in columns (OM / 16 or 0)
WV_GONE         = EXT + $5C0    ; the pictures of objects gone past the far band: 8 of 6 bytes
GONE_RECORDS    = 8
WV_GONEN        = EXT + $23C    ; the next record to write
WV_ALIVE        = EXT + $580    ; per list entry (64): 1 while an object made from it lives
WV_ENT          = EXT + $600    ; per slot (its offset): the list entry it was made from + 1, 0 none
DONE_ENTRIES    = 64
KEEP_SLOTS      = 3             ; the margins' spawns leave this many of the 10 slots free
WV_PICKED       = EXT + $23D    ; 1 once the player changed the route on the map (level select)
WV_STEP         = EXT + $23E    ; level select's step, its ones
; Awake enemies in the margins (margin_freeze off): their handlers run after the split.
WV_CUR          = EXT + $23F    ; the slot's offset + 1 of the handler running in a margin (0 none)
WV_FAKEX        = EXT + $6C0    ; the screen x it is shown at to its handler (FAKE_RIGHT or LEFT)
WV_TXL          = EXT + $6C1    ; its true screen x, 16 bits
WV_TXH          = EXT + $6C2
WV_P0           = EXT + $6C3    ; the probes' count before its handler
WV_APPLY        = EXT + $6C4    ; 1: the margins' probes answered, to write before the handlers
WV_IDXD         = EXT + $6C5    ; the object the pass is at (its number)
WV_SAVE451      = EXT + $6C6    ; the game's $0451 kept
WV_DTMP         = EXT + $6C7    ; scratch (4)
WV_ZP           = EXT + $6CB    ; $00, $01 kept by the probes' passes (2)
WV_DEF          = EXT + $700    ; per slot (its offset): the objects' loop's number + 1 when its handler waits
WV_PXL          = EXT + $240    ; per probe ($0460 + k, k 0-$1A): its object's true x (then its tile row)
WV_PXH          = EXT + $260
WV_PF           = EXT + $280    ; its object's x as shown
WV_PRES         = EXT + $2A0    ; its answer (block, metatile, then tile)
WV_PM           = EXT + $2C0    ; b7 a margin probe, b0-2 the metatile row, b3-4 the corner, b6 none
WV_PC           = EXT + $2E0    ; its data screen (b4-7) and 16-pixel column (b0-3)
PROBES          = $1B
; The screen x a margin's object is shown at to its handler (the camera moved by the rest): one
; that keeps every screen x test of the handlers as at its true place in the wide view, inside it
; and away from its edges. The removals past an edge ($F69F: x above $F6B3's $D0-$F8 by kind,
; $F6A8 x < $10) and the edge tests (bank 5 $893A x < $10 or >= $F0, $9C7E < 8 or >= $F8, $BBF1,
; $BC3B, $BC5E >= $F0 or $F8, $A3B1 < $10 or >= $E0 by facing, $ACBD < 8 or >= $E0, the
; emitters' $B74E [$10, $E0)) all see an inner place; the tests of the screen's middle ($B14C
; [$40, $B0), $B1DE [$20, $D0), room $25's $9715 [$60, $A0)) see it outside them, as its true
; place is: $D0 on the right, $18 on the left.
FAKE_RIGHT      = $D0
FAKE_LEFT       = $18
WV_SANDBOX      = EXT + $6F5    ; 1 while a game routine runs to be undone (its hooks keep no record)
WV_ITER         = EXT + $6F6    ; 1 while the objects' loop runs an object only the margins keep (held)
WV_MO           = EXT + $6F7    ; margin_only's scratch
WV_ALIVEV       = EXT + $6F8    ; record_made's value of WV_ALIVE: 1 the game made it, 2 the hack
WV_SY2          = EXT + $6F9    ; the sandboxed spawn's Y and flags (2)
WV_KEEP         = EXT + $7B4    ; make_entry: $0420-$0427, $0459, $045A kept (10)
WV_TURN         = EXT + $7BE    ; $E6, $E8, $E9 before an object only the margins keep (3)
WV_DIR          = EXT + $7C1    ; b7: the camera last moved left ($37 negative)
WV_N            = EXT + $7C2    ; the original's count of objects (those not only the margins')
WV_PE9          = EXT + $7C3    ; the partition's new place of $E9
WV_PK           = EXT + $7C4    ; the partition's next slot
WV_PI           = EXT + $7C5    ; and its object
WV_PP           = EXT + $7C6    ; and its pass
WV_MOI          = EXT + $7C7    ; the loop's iterations of objects only the margins keep, this frame
WV_E7S          = EXT + $7C8    ; $E7 at an iteration's start
WV_NB           = EXT + $7C9    ; the sprites' build's count of objects
WV_YI           = EXT + $7DE    ; the game's Y through the loop's hooks
WV_ZPS          = EXT + $7CA    ; $00-$0F and $32-$35 before an object only the margins keep (20)
WV_RAM          = EXT + $800    ; the game's RAM but the stack ($0000-$00FF, $0200-$07FF) kept
WV_MADE         = EXT + $F00    ; per slot (its offset): 1 when the original has no such object
WV_GATE         = EXT + $FC0    ; 1 while the loop runs for objects only the margins keep (the
                                ; original, with none of its own, skips it: $805C), held all through
WV_GSAVE        = EXT + $FC1    ; what that skipped run writes, kept: $00-$0F, $0440-$0450, $034E,
                                ; $034F, $0451, $0452, $E4-$E9 (43)
WV_GY           = EXT + $FEC    ; the game's Y at the gate (the skip keeps it)
WV_FIX          = EXT + $FED    ; 1: as_original's removal, wide_removed_end closes the gap
WV_RX           = EXT + $FEE    ; the removed slot, the original's last (number), $0451 kept
WV_RY           = EXT + $FEF
WV_R451         = EXT + $FF0
WV_RYS          = EXT + $FF1    ; the game's Y through wide_removed_end
WV_ROY          = EXT + $FF2    ; remove_obj's caller's Y (evict keeps its own in WV_Y)
WV_KEEPM        = EXT + $FF3    ; 1: margin_freeze on, slotless off: the game's far bands the original's,
                                ; the objects it removes there kept asleep (wide_removed_end)
WV_WFL          = EXT + $FF4    ; the wide far bands (the original's moved out by WV_FARC)
WV_WFR          = EXT + $FF5
WV_BS           = EXT + $FF6    ; the game's far bands during an object only the margins keep (2)
WV_KX           = EXT + $FF8    ; the slot + 1 the game marked past its far band (to keep)
WV_SPZ          = EXT + $7DF    ; wide_after_split: the game's $00-$0F kept (16)
WV_SPZ2         = EXT + $FB4    ; and its $32-$35 (4)
WV_HA           = EXT + $FB8    ; and its A, X, flags
WV_HX           = EXT + $FB9
WV_HP           = EXT + $FBA
WV_PARK         = EXT + $FBB    ; park: the objects only the margins keep at the slots' end
WV_PARKS        = EXT + $FBE    ; 1: the parked objects out of the slots (margin_freeze)
WV_T2           = EXT + $FBC    ; move_slot's scratch (2)
WV_HM           = EXT + $FFB    ; spawn_hidden: the objects out, the first one's offset, Y kept
WV_HO           = EXT + $FFC
WV_HY           = EXT + $FFD
WV_OWE          = EXT + $FFA    ; a debt left by wide_nmi's first hold, for the next hook
WV_KF           = EXT + $FF9    ; 1: WV_KOBJ holds an object to put back asleep
WV_KOBJ         = WV_GSAVE      ; its slot (18) and its entry record (WV_ENT), to the loop's end
                                ; (the gate's bytes are free then: a loop with objects of the
                                ; original's, the only ones the game removes there)
WV_HMODE        = EXT + $6CD    ; not 0: some slot is asleep or waits (WV_DEF), or probes to answer
WV_START        = EXT + $6CE    ; the objects' loop's first object this frame ($E9 + 1)
WV_E8           = EXT + $6D0    ; the loop's throttle as it ended ($E8, $E9)
WV_E9           = EXT + $6D1
WV_X2           = EXT + $6D2    ; the object run
WV_C0           = EXT + $6D3    ; the objects before its handler (what it made comes after)
WV_IDXC         = EXT + $6D4    ; scratch: a slot's number
WV_DL           = EXT + $6D5    ; the camera's move for the object run (16 bits)
WV_DH           = EXT + $6D6
WV_CAM          = EXT + $6D7    ; the game's camera and bands kept (6)
WV_PX           = EXT + $6DD    ; the player's screen x kept and as seen (2)
WV_PXS          = EXT + $6E8    ; $0442-$044C kept (11, every other byte)
WV_SHOW         = EXT + $6E5    ; $04: the margins' pass built the second page this frame
WV_PMANY        = EXT + $6F4    ; not 0: probes queued from a margin this frame
WV_DIRTY        = EXT + $6E7    ; 1 once next_frame marked slots (next_frame_narrow clears them)
; Bang's attacks into the margins (bang_attacks_4_3 off; page 1 of the zone).
OPT_ATTACKS     = $80           ; bit 7: bang_attacks_4_3 (on: the game's own 4:3 limits)
; (The slots' records take $600-$6B3, $700-$7B3, $F00-$FB3, and a new list clears $600-$6FF:
; what lasts from frame to frame is at $5F0-$5FB, past the gone pictures.)
WS_HI           = EXT + $5F0    ; per record k ($04F6 + 4k, 0-3): the high byte of its x (0 the screen)
WS_LX           = EXT + $5F4    ; its x when last followed
WS_LIVE         = EXT + $5F8    ; 1 while followed (alive since then)
WS_T1           = EXT + $5FC    ; scratch
WS_T2           = EXT + $5FD
WS_CX           = EXT + $5FE    ; p1_call: X and Y kept
WS_CY           = EXT + $5FF
WS_VEC          = EXT + $6B4    ; p1_call's routine (2)
WS_RET          = EXT + $6B6    ; p1_exit's way back into the game (2)
WS_A            = EXT + $6B8    ; a hook's A, then the game's A at its way back
WS_X            = EXT + $6B9    ; a hook's X and Y kept
WS_Y            = EXT + $6BA
WS_TL           = EXT + $6BB    ; a record's x on 16 bits (true_x)
WS_TH           = EXT + $6BC
WS_OM           = EXT + $6BD    ; the margin the attacks reach, OM - 8, 256 - OM (ws_active)
WS_OMN8         = EXT + $6BE
WS_OML          = EXT + $6BF
WS_ON           = EXT + $7EF    ; 1: the attacks reach the margins this frame
WS_PT           = EXT + $7F8    ; per hit point k: its y and x set aside through the objects' loop (8)
WS_PH           = EXT + $25B    ; per hit point k ($0445 + 2k): its x's high byte while so (0 none) (4)
WS_RX           = EXT + $27B    ; per record: its x kept while a margin's handler sees it moved (4)
WS_TR           = EXT + $29B    ; per record: 1 while so (4)
PAD_SELECT      = $04           ; the game's pad bits ($26 held): A 1, B 2, Select 4, Start 8, Up $10, Down $20, Left $40, Right $80
; The places of the Japanese build (Dengeki - Big Bang!, -D JAPAN) that moved: the play loop
; (bank 6) and the route map's number (bank 2); the rest of the code the hack uses is in place.
; Its prototype (-D BETA, the same code shifted in every bank, its RAM the same): the play
; loop, the route map's number, the terrain probes' conversion (bank 6), the screens' records and
; the event tiles' tables (bank 1), the objects' band test (the fixed bank) and the pictures'
; tables (bank 0).
.ifdef BETA
PLAY_LOOP       = $B7B3
MAP_NUMBER      = $9726
PROBE_CONVERT   = $934A
RECORDS         = $95BB
PATCH_ROOMS     = $8F8E
PATCH_SCREENS   = $8F97
PATCH_FIRST     = $8FA0
PATCH_END       = $8FA8
PATCH_TILE      = $8FB0
PATCH_COUNT     = $8FB8
PATCH_ROW       = $8FC0
PUT_IN_BAND     = $F77D
BAND_HIDE       = $F827         ; its path for a hidden object (shown flag off, screen place 0)
PICTURES_RIGHT  = $B171
PICTURES_LEFT   = $B231
LOOP_SLOTS      = $BF89
SPRITE_SLOTS    = $BFDF
SPRITES_END     = $B14F
BANDS_SET       = $E895         ; fixed: the objects' bands of the frame ($044D-$0450)
PICK0_RET       = $9691         ; bank 2: the route map's code after the hooks (LDA $28 / AND)
PICK1_RET       = $96A8
.else
.ifdef JAPAN
PLAY_LOOP       = $B7E9         ; bank 6: the play loop's top (its wait for the NMI)
MAP_NUMBER      = $9726         ; bank 2: the route map draws its number $05B8
.else
PLAY_LOOP       = $B69F
MAP_NUMBER      = $99C0
.endif
PROBE_CONVERT   = $9350         ; bank 6: the terrain probes' place to a nametable row ($0460 + k)
RECORDS         = $95DF         ; bank 1: the screens' records, 4 bytes an id
PATCH_ROOMS     = $8FB2         ; bank 1 ($8F1D): the event tiles' rooms, data screens, first and
PATCH_SCREENS   = $8FBB         ; end columns, tile, count and first row
PATCH_FIRST     = $8FC4
PATCH_END       = $8FCC
PATCH_TILE      = $8FD4
PATCH_COUNT     = $8FDC
PATCH_ROW       = $8FE4
PUT_IN_BAND     = $F6F9         ; the objects' band test: an object shown, hidden or removed
BAND_HIDE       = $F7A3         ; its path for a hidden object (shown flag off, screen place 0)
PICTURES_RIGHT  = $B14E         ; bank 0: per kind the address of its pictures, facing one way
PICTURES_LEFT   = $B20E         ; or the other (b7 of the flags)
LOOP_SLOTS      = $BFAE         ; bank 5: the objects' loop's slot offsets, 18 x its number
SPRITE_SLOTS    = $BFBC         ; bank 0: the sprites' build's
SPRITES_END     = $B12C         ; bank 0: the sprites' build after its objects
BANDS_SET       = $E8EC         ; fixed: the objects' bands of the frame ($044D-$0450)
.ifdef JAPAN
PICK0_RET       = $9691         ; bank 2: the route map's code after the hooks (LDA $28 / AND)
PICK1_RET       = $96A8
.else
PICK0_RET       = $992B
PICK1_RET       = $9942
.endif
.endif
; The game.
SCROLL_X        = $29           ; the camera: pixel $29 of screen $033D (the objects' frame)
SCROLL_Y        = $2A
AXIS            = $39           ; bit 7: an area up and down
SCREEN          = $033D
OBJ_STATUS      = $0350         ; per object (10, $12 bytes each, dense): b7 on the screen, b0-6 its kind
OBJ_SY          = $0351         ; its screen y and x (the game's, from the world's at $F6F9)
OBJ_SX          = $0352
OBJ_WY          = $0353         ; world y low, x low, the screen (low nibble)
OBJ_WX          = $0354
OBJ_WSCREEN     = $0355
OBJ_FLAGS       = $0356         ; b7 facing, b6 out of the band, b0-3 its picture
OBJ_COUNT       = $034D
BAND_FAR_LEFT   = $044D         ; the objects' bands, in 16-pixel columns (from $E8EC)
BAND_FAR_RIGHT  = $0450
OBJECTS_BUILD   = $B000         ; bank 0: the objects' sprites (sprites 63 down to 24)
LIST            = $E0           ; the area's spawn list: 3 bytes an entry (column, y, kind), 0 ends it
SPAWN           = $81C1         ; bank 4: an entry made (Y its offset; $03 the side, $05 the record)
SPAWN_RECORD    = $045B         ; the entries last made right and left ($81C1 writes them)
BANK4_RETURN    = $E645         ; the fixed bank's end of the bank 4 call of $E635
BANK4           = $E5C9         ; the fixed bank's switch to bank 4
; The weapons (bank 6, $053D): the ways on after the hooks' tests of the screen's edge (the
; Japanese build's at the same places; its prototype's 12 bytes lower, WEAPONS_SHIFT).
WEAPON          = $053D
.ifdef BETA
WEAPONS_SHIFT   = $0C
.else
WEAPONS_SHIFT   = 0
.endif
T0_KEEP         = $8982 - WEAPONS_SHIFT ; the gun: the shot goes on (its probe), or is removed
T0_GONE         = $898F - WEAPONS_SHIFT
T1_KEEPR        = $8BA9 - WEAPONS_SHIFT ; the wave: in reach (an RTS, right or left of Bang), or
T1_KEEPL        = $8BA1 - WEAPONS_SHIFT ; removed
T1_GONE         = $8B7D - WEAPONS_SHIFT
T2_KEEP         = $8CAD - WEAPONS_SHIFT ; the arc
T2_GONE         = $8C92 - WEAPONS_SHIFT
T3_KEEP         = $8DDD - WEAPONS_SHIFT ; the beam (its records' x set by $8E02, called from $8DCB)
T3_GONE         = $8DD2 - WEAPONS_SHIFT
T3_RETURN       = $8DCD - WEAPONS_SHIFT ; the return address its JSR $8E02 pushes
T4_KEEPR        = $9081 - WEAPONS_SHIFT ; the bar: on (an RTS), or removed
T4_KEEPL        = $9089 - WEAPONS_SHIFT
T4_GONE         = $908A - WEAPONS_SHIFT
DISPATCH_RET    = $88E8 - WEAPONS_SHIFT ; the weapons' dispatch after its LDA $053D
.segment "CODE"
.org $2000

; A = a slot's number (0-9) -> A = its offset, 18 x the number (WV_T scratch).
.macro SLOT_OFFSET
    STA      WV_T
    ASL
    ASL
    ASL
    CLC
    ADC      WV_T
    ASL
.endmacro
; The zone's code runs with the machine held (LAYOUT_TIMELESS): a hook gives back the cycles of
; the game's code it stands in for (CHARGE, less the hook's own JSR or JMP), or owes those it
; takes more (DEBT). A and the flags kept.
.macro CHARGE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
; Per instruction (WIDESCREEN-EXTENSION.md, lot WAG-CORE2): CR n, a game instruction's last n
; cycles, all reads ($501E: an interrupt may follow); CK n, read cycles of one that goes on
; ($5024); CW n, its last n cycles, writes ($5023). A and the flags kept.
.macro CR n
    JSR      .ident(.sprintf("cr_%d", n))
.endmacro
.macro CK n
    JSR      .ident(.sprintf("ck_%d", n))
.endmacro
.macro CW n
    JSR      .ident(.sprintf("cw_%d", n))
.endmacro
; The hold back to the loop's own: none, unless the whole loop runs held (WV_GATE).
.macro HOLD_OFF
    LDA      WV_GATE
    STA      WIDE_HOLD
.endmacro

; At a hook's entry: the zone's hold on if it is not (a state made without the pack leaves $5007
; bit 6 off: nothing else would set it before the next NMI), and the 26 cycles this ran before it
; (JSR 6, PHP 3, PHA 3, LDA 4, AND 2, BNE 2, LDA 2, STA 4) given back as a debt; free once held.
; A, X, Y and the flags kept.
.macro HOLD_IN
    JSR      hold_in
.endmacro
.macro DEBT n
    PHP
    PHA
    LDA      #n
    STA      WIDE_DEBT
    PLA
    PLP
.endmacro

; The zone's page 1 ($500B = $81: its 6 KiB at $2800-$3FFF, code offset $2000): Bang's attacks
; into the margins. Its code calls only the resident 2 KiB ($2000-$27FF: these switches, the
; hooks' entries, the charges, hold_in) and never the game's routines. From page 0: P1 routine
; (A and the flags lost, X and Y kept). A hook's entry is its stub here (P1HOOK: the hold on, A
; kept in WS_A), its end p1_exit: page 0 again, A from WS_A, the flags as the routine left them,
; on to the game at WS_RET.
WIDE_ZONE       = EXT + $00B
ZONE_P0         = $80
ZONE_P1         = $81
.macro P1 r
    LDA      #<r
    STA      WS_VEC
    LDA      #>r
    STA      WS_VEC + 1
    JSR      p1_call
.endmacro
.macro P1HOOK r
    JSR      hold_in
    STA      WS_A
    LDA      #ZONE_P1
    STA      WIDE_ZONE
    JMP      r
.endmacro
p1_call:
    STX      WS_CX
    STY      WS_CY
    LDA      #ZONE_P1
    STA      WIDE_ZONE
    JSR      @go
    LDA      #ZONE_P0
    STA      WIDE_ZONE
    LDX      WS_CX
    LDY      WS_CY
    RTS
@go:
    JMP      (WS_VEC)
p1_exit:
    PHP
    LDA      #ZONE_P0
    STA      WIDE_ZONE
    LDA      WS_A
    PLP
    JMP      (WS_RET)
att_t0:
    P1HOOK   b_t0
att_t1:
    P1HOOK   b_t1
att_t2:
    P1HOOK   b_t2
att_t3:
    P1HOOK   b_t3
att_t4r:
    P1HOOK   b_t4r
att_t4l:
    P1HOOK   b_t4l
att_disp:
    P1HOOK   b_disp

; The per-instruction charges (CR, CK, CW). A and the flags kept.
cr_0:
    PHP
    PHA
    LDA      #0
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cr_1:
    PHP
    PHA
    LDA      #1
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cr_2:
    PHP
    PHA
    LDA      #2
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cr_3:
    PHP
    PHA
    LDA      #3
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cr_4:
    PHP
    PHA
    LDA      #4
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cr_5:
    PHP
    PHA
    LDA      #5
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cr_6:
    PHP
    PHA
    LDA      #6
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
ck_1:
    PHP
    PHA
    LDA      #1
    STA      WIDE_GOON
    PLA
    PLP
    RTS
ck_2:
    PHP
    PHA
    LDA      #2
    STA      WIDE_GOON
    PLA
    PLP
    RTS
ck_3:
    PHP
    PHA
    LDA      #3
    STA      WIDE_GOON
    PLA
    PLP
    RTS
ck_4:
    PHP
    PHA
    LDA      #4
    STA      WIDE_GOON
    PLA
    PLP
    RTS
cw_1:
    PHP
    PHA
    LDA      #1
    STA      WIDE_WCHARGE
    PLA
    PLP
    RTS
cw_2:
    PHP
    PHA
    LDA      #2
    STA      WIDE_WCHARGE
    PLA
    PLP
    RTS

hold_in:
    PHP
    PHA
    LDA      WIDE_LAYOUT
    AND      #LAYOUT_TIMELESS
    BNE      @held
    LDA      #LAYOUT_TIMELESS
    STA      WIDE_LAYOUT
    LDA      #26
    STA      WIDE_DEBT
@held:
    LDA      WV_OWE                 ; what the NMI's first hold could not give back
    BEQ      @done
    STA      WIDE_DEBT
    LDA      #$00
    STA      WV_OWE
@done:
    PLA
    PLP
    RTS
; ---------------------------------------------------------------------------------------------
; The reset (its vector, in place of $C100): the margin asked for once, the only code of the
; widescreen with every option off; then the game's reset. Its waits for the PPU ($C112,
; $C117) poll $2002 every 7 cycles (LDA 4, BPL 3); this path takes 14 cycles (LDA 2, STA 4,
; NOP 2, LDA 2, STA 4; from there the zone's code runs with the machine held: the JMP is free),
; two polls exactly, so the waits end on the game's own cycle. The hooks then give back what the
; game's code they stand in for takes (CHARGE) or owe what they take more (DEBT).
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    LDA      #LAYOUT_TIMELESS
    STA      WIDE_LAYOUT
    JMP      $C100

; The NMI ($FF06, in place of LDA $2002, margin_enemies): the second sprite page shown only on the
; NMI right after a frame whose margins' pass built it (WV_SHOW, set by margins_pass), so it is
; hidden from the first NMI after the game stops building its sprites (the route map, the talks,
; the menus); the overclock cleared (no_slowdown asks again just after); then the game's read of
; $2002. Held but the JSR, 2 cycles more than the LDA it stands in for (DEBT); A only. (An
; interrupt entry in the zone is the game's time in the core itself.)
wide_nmi:
    BIT      WIDE_LAYOUT            ; the hold on first (a state made without the pack): its 12
    BVS      :+                     ; cycles (BIT 4, BVS 2, LDA 2, STA 4) given back
    LDA      #LAYOUT_TIMELESS
    STA      WIDE_LAYOUT
    LDA      #10                    ; 10 now, so that the debt (2 more below) runs out before the
    STA      WIDE_DEBT              ; game's OAM DMA (12 cycles after); the last 2 at the next hook
    LDA      #2
    STA      WV_OWE
:   LDA      WV_SHOW
    ORA      #LAYOUT_TIMELESS
    STA      WIDE_LAYOUT
    LDA      #$00
    STA      WV_SHOW
    STA      WIDE_OVERCLOCK
    CR       1                      ; LDA $2002: the JMP its first 3 cycles
    LDA      $2002
    JMP      $FF09

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; The game keeps an object's place in the world: x low $0354,X, the screen in the low nibble of
; $0355,X, y low $0353,X. Each frame $F6F9 puts it against the bands $E8EC worked out from the
; camera, in 16-pixel columns: on the screen ($044E-$044F, the camera's column and 16 more) it is
; shown (b7 of $0350,X set, its screen x and y at $0352,X and $0351,X); in the 4 columns past
; either edge it lives on hidden (b7 clear, its screen place 0: most kinds then stand still, their
; handlers moving them only while shown); farther ($044D, $0450) it is removed. The hack moves the
; two far bands out by the objects' margin: the objects of the margins live on there as the game's
; hidden ones, asleep as the original keeps them off the screen, and the hack draws them on the
; extension's second sprite page from their world place. With margin_freeze the game never sees
; them on the screen: its collisions, its terrain probes and its handlers' tests of the screen x
; are the original's. Without it, every object of the margins acts as on the screen (run_inloop).

; The bands (in place of $E91B-$E93B, the across areas' end of $E8EC; A the camera's column,
; $01 the area's end): the game's own code while the far bands stay (WV_FARC 0: margin_freeze and
; its slotless on, or OM 0), 9 cycles more; else the far ones moved out by WV_FARC columns
; (wide_after_split works it out for the next frame).
wide_bands:
    HOLD_IN
    STA      $044E
    JSR      bands_charge
    LDX      WV_FARC
    BNE      @wide
@orig:
    PHA                             ; the game's, byte for byte
    SEC
    SBC      #$04
    BCS      :+
    LDA      #$00
:   STA      BAND_FAR_LEFT
    PLA
    CLC
    ADC      #$10
    STA      $044F
    ADC      #$04
    CMP      $01
    BCC      :+
    LDA      $01
:   STA      BAND_FAR_RIGHT
    RTS
@wide:
    PHA
    SEC
    SBC      #$04
    BCC      @zero
    SEC
    SBC      WV_FARC
    BCS      :+
@zero:
    LDA      #$00
:   STA      WV_WFL
    PLA
    CLC
    ADC      #$10
    STA      $044F
    ADC      #$04
    BCS      @end                   ; past 255: the area's end
    CLC
    ADC      WV_FARC
    BCS      @end
    CMP      $01
    BCC      :+
@end:
    LDA      $01
:   STA      WV_WFR
    LDA      WV_KEEPM
    BNE      @keep
    LDA      WV_WFL
    STA      BAND_FAR_LEFT
    LDA      WV_WFR
    STA      BAND_FAR_RIGHT
    RTS
@keep:
    LDA      $044E                  ; kept mode: the game's own far bands
    JMP      @orig

; The cycles of the game's $E91B-$E93B on this frame's path, less the JMP that stands in for it
; (3), charged: 45, one more when the left band is clamped to 0 (BCS not taken, LDA #0), two more
; when the right one is the area's end (BCC not taken, LDA $01). A ($044E's) and X kept.
bands_charge:
    PHA
    CW       1                      ; STA $044E (the JMP its first 3 cycles)
    CK       2                      ; PHA
    CW       1
    CR       2                      ; SEC
    CR       2                      ; SBC #4
    SEC
    SBC      #$04
    BCS      :+
    CR       2                      ; BCS not taken, LDA #0
    CR       2
    JMP      :++
:   CR       3                      ; BCS taken
:   CK       3                      ; STA $044D
    CW       1
    CR       4                      ; PLA
    CR       2                      ; CLC
    CR       2                      ; ADC #$10
    CK       3                      ; STA $044F
    CW       1
    CR       2                      ; ADC #4
    CR       3                      ; CMP $01
    PLA
    PHA
    CLC
    ADC      #$10
    ADC      #$04
    CMP      $01
    BCC      :+
    CR       2                      ; BCC not taken, LDA $01
    CR       3
    JMP      :++
:   CR       3                      ; BCC taken
:   CK       3                      ; STA $0450
    CW       1
    CR       6                      ; RTS
    PLA
    RTS
; After the wait for sprite 0 under the status bar (bank 6 $B9B8, in place of JSR $9350, the
; terrain probes' addresses): the game's call, then all the hack's work of the frame, after the
; split (the game reaches its wait from line 81 on average, 186 at most; nothing of the hack runs
; before it but its hooks, a few cycles each): the frame's settings (frame_setup), the list's
; scan (bank 4), the awake handlers (bank 5), the margins' sprites (bank 0), the next frame's
; marks. All of it runs with the machine held: the zone's code by LAYOUT_TIMELESS, the game's
; routines it calls (the handlers, the bank switches) by WIDE_HOLD, so the split, the frame's end
; and its lag are the original's: the hack costs no lag frame and saves none. With nothing to do
; in the margins the game's call only. Keeps the game's X and Y.
wide_after_split:
    HOLD_IN
    CR       0                      ; the patch's JSR (JMP) is the game's own
    JSR      PROBE_CONVERT
    LDA      WV_HMODE               ; nothing to do in the margins (OM 0, or an area up and down,
    ORA      WV_DIRTY               ; nothing asleep or waiting): the hooks' cost only (40 cycles)
    BNE      @slow
    LDA      AXIS
    BMI      @fast
    LDA      WIDE_HOST
    CMP      #$10
    BCS      @slow
    LDA      WV_OM
    BNE      @slow
@fast:
    RTS
@slow:
    STX      WV_X
    STY      WV_YS
    LDX      #$0F                   ; the game's scratch ($00-$0F, $32-$35) as the original
:   LDA      $00,X                  ; leaves it (the spawns' and handlers' runs held here write it)
    STA      WV_SPZ,X
    DEX
    BPL      :-
    LDX      #$03
:   LDA      $32,X
    STA      WV_SPZ2,X
    DEX
    BPL      :-
    LDA      #$01                   ; the game's routines run for the margins held too
    STA      WIDE_HOLD
    JSR      frame_setup
    LDA      WV_OM
    BEQ      @narrow
    LDA      AXIS
    BMI      @narrow
    JSR      spawns_far
    P1       shots_after_split      ; Bang's attacks: their probes and sprites in a margin
    JSR      probes_pass
    JSR      draw_far
    JSR      next_frame
    JMP      @end
@narrow:
    JSR      next_frame_narrow
@end:
    LDX      #$0F
:   LDA      WV_SPZ,X
    STA      $00,X
    DEX
    BPL      :-
    LDX      #$03
:   LDA      WV_SPZ2,X
    STA      $32,X
    DEX
    BPL      :-
    LDA      #$00
    STA      WIDE_HOLD
    LDX      WV_X
    LDY      WV_YS
    RTS
draw_far:
    JSR      $E5B5
    JSR      margins_pass
    JMP      $E614
spawns_far:
    JSR      BANK4
    JSR      margin_spawns
    JMP      $E614

; The frame's settings: the margin asked for (again: a state made without the hack), the objects'
; margin OM (the host's, at most OM_MAX, in whole 16-pixel columns as the game's bands), the far
; bands' move for the next frame (WV_FARC).
frame_setup:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      $37                    ; the camera's last move: b7 left
    BEQ      :+
    AND      #$80
    STA      WV_DIR
:
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F0
    STA      WV_OM
    LSR
    LSR
    LSR
    LSR
    STA      WV_OMC
    STA      WV_FARC
    LDA      WV_OM
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_OMLEFT
    LDA      #$00
    STA      WV_KEEPM
    LDA      WIDE_OPTIONS           ; the far bands moved out only while the hack makes the margins'
    AND      #OPT_FREEZE            ; entries as objects (margin_freeze off, or its slotless off):
    BEQ      :+                     ; with both on they are pictures, and the game's objects are its
    LDA      WIDE_OPTIONS_HI        ; own, removed where the original removes them
    AND      #OPT_HI_SLOTLESS
    BEQ      @keep
    LDA      #$00
    STA      WV_FARC
:   RTS
@keep:
    LDA      WV_FARC                ; margin_freeze without slotless: kept mode
    BEQ      :-
    LDA      #$01
    STA      WV_KEEPM
    RTS

; The margins' pass (bank 0 mapped): the second page cleared, then the hidden objects of the
; margins and the asleep pictures.
margins_pass:
    LDA      WV_EXINIT              ; the page's first use (its RAM 0: 64 sprites at 0, 0): all of it
    CMP      #$A5
    BEQ      :+
    LDA      #$A5
    STA      WV_EXINIT
    STA      WV_EXFULL
    LDA      #$00
    STA      WV_EXN
:   LDY      WV_EXN                 ; the last build's sprites hidden
    LDA      WV_EXFULL
    BNE      :+
    CPY      #$00
    BEQ      @cleared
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
@cleared:
    LDA      #$00
    STA      WV_EXN
    STA      WV_EXFULL
    LDA      WV_OM
    BEQ      @lines
    LDA      AXIS
    BMI      @lines
    LDA      WIDE_OPTIONS
    AND      #(OPT_FREEZE | OPT_TINT)
    CMP      #(OPT_FREEZE | OPT_TINT)
    BEQ      :+
    LDA      #$00
    BEQ      :++
:   LDA      #$01
:   STA      WV_TINTOK
    LDA      $0C                    ; the game's scratch the pass uses, kept
    PHA
    LDA      $0D
    PHA
    JSR      pictures_pass
    JSR      gone_pass
    LDA      OBJ_COUNT
    BEQ      @restore
    STA      WV_LEFT
    INC      WV_FIRST               ; the object the pass starts at turns, so that a full page
    LDA      WV_FIRST               ; drops another object each build
    CMP      OBJ_COUNT
    BCC      :+
    LDA      #$00
    STA      WV_FIRST
:   STA      WV_IDX
@object:
    LDA      WV_IDX                 ; the slot's offset: 18 x its number (the slots are dense)
    SLOT_OFFSET
    TAX
    JSR      margin_object
    INC      WV_IDX
    LDA      WV_IDX
    CMP      OBJ_COUNT
    BCC      :+
    LDA      #$00
    STA      WV_IDX
:   DEC      WV_LEFT
    BNE      @object
@restore:
    PLA
    STA      $0D
    PLA
    STA      $0C
@lines:
    LDA      #$04                   ; built: shown at the next NMI
    STA      WV_SHOW
    RTS

; The asleep pictures of the last scan (margin_freeze_slotless), grey with the tint.
pictures_pass:
    LDA      #$00
    STA      WV_PICN
@picture:
    LDA      WV_PICN
    CMP      WV_NPIC
    BCS      @done
    ASL
    ASL
    TAX
    LDA      WV_PIC,X               ; x: the column's screen and pixel less the camera
    ASL
    ASL
    ASL
    ASL
    SEC
    SBC      SCROLL_X
    STA      WV_SXL
    LDA      WV_PIC,X
    LSR
    LSR
    LSR
    LSR
    SBC      SCREEN
    STA      WV_SXH
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @skip
:   LDA      WV_PIC + 1,X
    STA      WV_WY
    LDA      WV_PIC + 2,X
    STA      WV_Y
    LDA      WV_PIC + 3,X
    STA      WV_FL
    LDA      WV_TINTOK
    STA      WV_TINT
    JSR      draw_picture
@skip:
    INC      WV_PICN
    BNE      @picture
@done:
    RTS

; An object past the far band ($F79A, in place of LDA $0356,X / ORA #$40 / STA $0356,X: the game
; then removes it): with margin_freeze_slotless, its picture is kept where it went (kind, frame,
; facing, place), asleep, and drawn while it stays in a margin and the list does not make its
; entry again; then the game's mark.
wide_gone:
    HOLD_IN
    LDA      WV_SANDBOX             ; a run to be undone: nothing recorded
    BEQ      :+
    JMP      @mark
:   LDA      WV_KEEPM               ; kept mode: an object of the game's (not kinds $29-$2C, the
    BEQ      @slotless              ; made-once list's) kept asleep after the game's removal
    LDA      AXIS                   ; never in an area up and down (margin_only keeps no object
    BMI      @slotless              ; there: the game's slots stay the original's)
    LDA      WV_MADE,X
    BNE      @mark
    LDA      OBJ_FLAGS,X
    AND      #$40
    BNE      @mark
    LDA      OBJ_STATUS,X
    AND      #$7F
    BEQ      @mark
    CMP      #$29
    BCC      :+
    CMP      #$2D
    BCC      @mark
:   TXA
    CLC
    ADC      #$01
    STA      WV_KX
    JMP      @mark
@slotless:
    LDA      WV_OM
    BEQ      @mark
    LDA      AXIS
    BMI      @mark
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      @mark
    LDA      OBJ_FLAGS,X
    AND      #$40
    BNE      @mark                  ; marked already
    LDA      OBJ_STATUS,X
    AND      #$7F
    BEQ      @mark
    STY      WV_Y
    LDY      WV_GONEN               ; the next record, in turn
    STA      WV_GONE + 3,Y
    LDA      OBJ_WSCREEN,X
    AND      #$0F
    STA      WV_GONE,Y
    LDA      OBJ_WX,X
    STA      WV_GONE + 1,Y
    LDA      OBJ_WY,X
    STA      WV_GONE + 2,Y
    LDA      OBJ_FLAGS,X
    STA      WV_GONE + 4,Y
    LDA      WV_ENT,X
    AND      #$7F
    STA      WV_GONE + 5,Y
    TYA
    CLC
    ADC      #$06
    CMP      #(GONE_RECORDS * 6)
    BCC      :+
    LDA      #$00
:   STA      WV_GONEN
    LDY      WV_Y
@mark:
    CR       1                    ; per instruction (CR 1, CR 2, CK 4, CW 1, CR 6)
    CR       2
    CK       4
    CW       1
    CR       6
    LDA      OBJ_FLAGS,X
    ORA      #$40
    STA      OBJ_FLAGS,X
    RTS

; The gone objects' pictures: each drawn while in a margin; dropped once on the screen, past the
; wide view, or made again from its list entry.
gone_pass:
    LDX      #$00
@record:
    LDA      WV_GONE + 3,X
    BEQ      @next
    LDY      WV_GONE + 5,X          ; made again: dropped
    BEQ      :+
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      WV_ALIVE,Y
    BNE      @drop
:   SEC
    LDA      WV_GONE + 1,X
    SBC      SCROLL_X
    STA      WV_SXL
    LDA      WV_GONE,X
    SBC      SCREEN
    STA      WV_SXH
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @drop
:   LDA      WV_GONE + 2,X
    STA      WV_WY
    LDA      WV_GONE + 3,X
    STA      WV_Y
    LDA      WV_GONE + 4,X
    AND      #$BF
    STA      WV_FL
    LDA      WV_TINTOK
    STA      WV_TINT
    STX      WV_PICN
    JSR      draw_picture
    LDX      WV_PICN
    JMP      @next
@drop:
    LDA      #$00
    STA      WV_GONE + 3,X
@next:
    TXA
    CLC
    ADC      #$06
    TAX
    CPX      #(GONE_RECORDS * 6)
    BCC      @record
    RTS

; The margins' pass when the game builds no objects' sprites (none left, bank 5 ): from the
; objects' loop's end, bank 0 switched to.
pictures_frame:
    JSR      $E5B5
    JSR      margins_pass
    JMP      $E614

; Object X's sprites on the second page when it is hidden for the game (b7 clear) and in a
; margin: each sprite of its picture placed from its world place, kept when it is wholly in a
; margin (the screen's own picture is the game's).
margin_object:
    LDA      OBJ_STATUS,X
    BMI      @out                   ; shown by the game
    AND      #$7F
    BEQ      @out
    STA      WV_Y                   ; its kind
    SEC                             ; x: world - camera, on 16 bits
    LDA      OBJ_WX,X
    SBC      SCROLL_X
    STA      WV_SXL
    LDA      OBJ_WSCREEN,X
    AND      #$0F
    SBC      SCREEN
    STA      WV_SXH
    CMP      #$01                   ; a screen left or right (the sprites tested one by one)
    BEQ      @in
    CMP      #$FF
    BEQ      @in
@out:
    RTS
@in:
    LDA      WV_ENT,X               ; grey: asleep, with the tint
    ROL
    LDA      #$00
    ROL
    AND      WV_TINTOK
    STA      WV_TINT
    LDA      OBJ_WY,X
    STA      WV_WY
    LDA      OBJ_FLAGS,X
    STA      WV_FL
; The picture of kind WV_Y, flags WV_FL (b7 facing, b0-3 the frame), at WV_SXH:WV_SXL across and
; world y WV_WY, its sprites wholly in a margin on the second page (tint WV_TINT). Keeps X.
draw_picture:
    SEC                             ; y: world - the camera's y, the game's way
    LDA      WV_WY
    SBC      SCROLL_Y
    CMP      #$D0
    BCC      :+
    RTS
:   STA      WV_SY
    LDA      WV_Y                   ; its picture: the kind's table by its facing, its frame
    ASL
    TAY
    LDA      WV_FL
    BMI      :+
    LDA      PICTURES_RIGHT,Y
    STA      $0C
    LDA      PICTURES_RIGHT + 1,Y
    STA      $0D
    JMP      :++
:   LDA      PICTURES_LEFT,Y
    STA      $0C
    LDA      PICTURES_LEFT + 1,Y
    STA      $0D
:   LDA      WV_FL
    AND      #$0F
    ASL
    TAY
    LDA      ($0C),Y
    STA      WV_PTR
    INY
    LDA      ($0C),Y
    STA      $0D
    LDA      WV_PTR
    STA      $0C
    LDY      #$00                   ; its size: columns, rows
    LDA      ($0C),Y
    LSR
    LSR
    LSR
    LSR
    STA      WV_COLS
    LDA      ($0C),Y
    AND      #$0F
    STA      WV_ROWS
    BEQ      @out
    INY
@row:
    LDA      WV_SXL
    STA      WV_SPX
    LDA      WV_SXH
    STA      WV_SPXH
    LDA      WV_COLS
    STA      WV_COL
    BEQ      @out
@sprite:
    LDA      ($0C),Y                ; its tile (0: none), then its attributes
    BEQ      @next
    STA      WV_A
    INY
    LDA      ($0C),Y
    STA      WV_B
    DEY
    JSR      margin_sprite
@next:
    INY
    INY
    LDA      WV_SPX
    CLC
    ADC      #$08
    STA      WV_SPX
    BCC      :+
    INC      WV_SPXH
:   DEC      WV_COL
    BNE      @sprite
    LDA      WV_SY                  ; the next row, 16 lines down, to the game's limit $D0
    CLC
    ADC      #$10
    CMP      #$D0
    BCS      @end
    STA      WV_SY
    DEC      WV_ROWS
    BNE      @row
@out:
@end:
    RTS

; ---------------------------------------------------------------------------------------------
; The spawns. An area across has a list of entries ($E0, 3 bytes each: the 16-pixel column, the
; world y, the kind; sorted by column, 0 ends it). The game makes an entry when the screen's edge
; reaches its column, once per column built (bank 4 $8262 with $E2 set from $37): scrolling right
; the entries at the right edge's column ($82B1, its cursor $E3 walking up), left at the left
; edge's ($82E2, walking down), through $81C1, which gives up when the 10 slots are taken (the
; entry is then lost, as the cursor goes on). The hack makes, each frame, the entries whose column
; is in a margin (OM / 16 columns past either edge), asleep there as the game's hidden objects, as
; long as 3 slots stay free for the game's own; an entry made is not made again until its column
; has left the wide band (WV_DONE), nor while the object it made lives (WV_ENT, per slot). When the
; game's cursor reaches an entry the hack already made, the game's spawn is skipped as if made; one
; the hack could not make, the game makes at its own column, as the original.


margin_spawns:
    LDA      WV_OM
    BNE      :+
    RTS
:   LDA      AXIS
    BPL      :+
    RTS
:   LDA      LIST                   ; a new list (an area entered): no entry made yet, no slot made
    CMP      WV_LIST                ; from one
    BNE      @new
    LDA      LIST + 1
    CMP      WV_LIST + 1
    BEQ      @kept
@new:
    LDA      LIST
    STA      WV_LIST
    LDA      LIST + 1
    STA      WV_LIST + 1
    LDA      #$00
    LDY      #DONE_ENTRIES - 1
:   STA      WV_DONE,Y
    STA      WV_ALIVE,Y
    DEY
    BPL      :-
    LDY      #$00
:   STA      WV_ENT,Y
    INY
    BNE      :-
    LDY      #(GONE_RECORDS * 6 - 1)
:   STA      WV_GONE,Y
    DEY
    BPL      :-
    STA      WV_KLO
    STA      WV_NENT                ; the list's entries (at most DONE_ENTRIES)
    TAY
:   LDA      (LIST),Y
    BEQ      @kept
    INY
    INY
    INY
    INC      WV_NENT
    LDA      WV_NENT
    CMP      #DONE_ENTRIES
    BCC      :-
@kept:
    LDA      SCREEN                 ; the camera's column, as $E8EC works it out
    BNE      :+
    LDA      #$10
    BNE      :++
:   ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      SCROLL_X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_A
:   STA      WV_CAM16
    SEC                             ; the wide band: OM / 16 columns past the screen's 17
    SBC      WV_OMC
    BCS      :+
    LDA      #$00
:   STA      WV_LBAND
    LDA      WV_CAM16
    CLC
    ADC      #$10
    BCS      @full
    ADC      WV_OMC
    BCC      :+
@full:
    LDA      #$FF
:   STA      WV_RBAND
    LDA      #$00
    STA      WV_NPIC
@forward:                           ; the band's first entry WV_KLO: those left of the band are
    LDX      WV_KLO                 ; not made (WV_DONE clear), as they leave it
    CPX      WV_NENT
    BCS      @back
    JSR      entry_column
    CMP      WV_LBAND
    BCS      @back
    LDA      #$00
    STA      WV_DONE,X
    INC      WV_KLO
    BNE      @forward
@back:
    LDX      WV_KLO                 ; (the camera gone left: entries back in the band)
    BEQ      @scan
    DEX
    JSR      entry_column
    CMP      WV_LBAND
    BCC      @scan
    DEC      WV_KLO
    BCS      @back
@scan:
    LDA      WV_KLO
    STA      WV_K
@entry:
    LDX      WV_K
    CPX      WV_NENT
    BCS      @end
    JSR      entry_column
    STY      WV_E
    CMP      WV_RBAND
    BEQ      :+
    BCS      @tail                  ; right of the band: the rest too (the list is sorted)
:   LDY      WV_DONE,X
    BNE      @next                  ; made while in the band
    CMP      WV_CAM16
    BCC      @left
    SBC      WV_CAM16
    CMP      #$11
    BCC      @next                  ; on the screen's 17 columns: the game's own
    LDA      #$81                   ; the right margin
    BNE      @make
@left:
    LDA      #$01
@make:
    STA      WV_SIDE
    LDA      WIDE_OPTIONS           ; awake (margin_freeze off): only on the side the camera moves to,
    AND      #OPT_FREEZE            ; where the original makes its entries ($827B by $37's sign);
    BNE      :+                     ; behind it the original makes none until the camera comes back
    LDA      WV_SIDE
    EOR      WV_DIR
    BPL      @next
:   JSR      entry_alive
    BEQ      @next
    LDA      WIDE_OPTIONS           ; asleep with margin_freeze_slotless: a picture, no slot
    AND      #OPT_FREEZE
    BEQ      @object
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      @object
    JSR      add_picture
    JMP      @next
@object:
    LDA      OBJ_COUNT
    CMP      #(10 - KEEP_SLOTS)
    BCS      @next
    JSR      make_entry
@next:
    INC      WV_K
    BNE      @entry
@tail:
    LDA      #$00                   ; out of the band right: not made, they may be made again
:   STA      WV_DONE,X
    INX
    CPX      WV_NENT
    BCC      :-
@end:
    RTS

; The column of list entry X (A), Y its offset (3 X). Keeps X.
entry_column:
    TXA
    STA      WV_T
    ASL
    ADC      WV_T
    TAY
    LDA      (LIST),Y
    RTS
; Z clear when no living object was made from entry WV_K (WV_ALIVE, set when an object is made
; from it, cleared when that object is removed).
entry_alive:
    LDX      WV_K
    LDA      WV_ALIVE,X
    CMP      #$01
    BCC      :+
    LDA      #$00                   ; alive: Z set
    RTS
:   LDA      #$01
    RTS
; Entry WV_K (offset WV_E) made through the game's $81C1 on side WV_SIDE, its records of the entries
; last made ($045B, $045C) kept as they were: the game's cursors' own.
make_entry:
    LDA      SPAWN_RECORD
    STA      WV_SAVE
    LDA      SPAWN_RECORD + 1
    STA      WV_SAVE + 1
    LDA      WV_SIDE
    STA      $03
    LDA      #<SPAWN_RECORD
    STA      $05
    LDA      #>SPAWN_RECORD
    STA      $06
    LDX      #$07                   ; the game's bookkeeping kept out of the hack's own spawn: the
:   LDA      $0420,X                ; made-once list, the singletons (spawn_sandbox makes them the
    STA      WV_KEEP,X              ; game's when the game reaches the entry)
    DEX
    BPL      :-
    LDA      $0459
    STA      WV_KEEP + 8
    LDA      $045A
    STA      WV_KEEP + 9
    LDA      OBJ_COUNT
    STA      WV_COUNT
    LDY      WV_E
    JSR      SPAWN
    LDX      #$07
:   LDA      WV_KEEP,X
    STA      $0420,X
    DEX
    BPL      :-
    LDA      WV_KEEP + 8
    STA      $0459
    LDA      WV_KEEP + 9
    STA      $045A
    LDA      WIDE_OPTIONS           ; made ahead: asleep with margin_freeze
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$80
:   STA      WV_ASLEEP
    LDA      #$02
    STA      WV_ALIVEV
    JSR      record_made
    LDA      #$00
    STA      WV_ASLEEP
    LDA      WV_SAVE
    STA      SPAWN_RECORD
    LDA      WV_SAVE + 1
    STA      SPAWN_RECORD + 1
    RTS

; After a spawn of entry WV_K: when an object was made (one more than WV_COUNT), its slot
; records the entry, and the entry is made. Keeps Y.
record_made:
    LDA      OBJ_COUNT
    CMP      WV_COUNT
    BEQ      @none
    BCC      @none
    LDX      WV_K
    CPX      #DONE_ENTRIES
    BCS      @none
    LDA      #$01
    STA      WV_DONE,X
    LDA      WV_ALIVEV
    STA      WV_ALIVE,X
    INX
    STX      WV_A
    LDX      OBJ_COUNT              ; the new object's slot: the last, OBJ_COUNT - 1
    DEX
    LDA      #$00
:   DEX
    BMI      :+
    CLC
    ADC      #$12
    BNE      :-
:   TAX
    LDA      WV_A
    ORA      WV_ASLEEP
    STA      WV_ENT,X
    LDA      WV_ALIVEV              ; the hack's (2): the original has no such object yet
    LSR
    STA      WV_MADE,X
@none:
    LDA      #$01
    STA      WV_ALIVEV
    RTS

; Entry WV_K (offset WV_E) kept as an asleep picture (margin_freeze_slotless): its column, y, kind
; and the facing the game gives an entry of that side ($81C1: b7 of $03), frame 0, drawn by the
; next build of the sprites. No slot: the game makes it at its own column.
add_picture:
    LDA      WV_NPIC
    CMP      #PICTURES
    BCS      @full
    ASL
    ASL
    TAX
    LDY      WV_E
    LDA      (LIST),Y
    STA      WV_PIC,X
    INY
    LDA      (LIST),Y
    STA      WV_PIC + 1,X
    INY
    LDA      (LIST),Y
    STA      WV_PIC + 2,X
    LDA      WV_SIDE
    AND      #$80
    STA      WV_PIC + 3,X
    INC      WV_NPIC
@full:
    RTS

; margin_reserve: before the game makes an entry, the objects that only the margins keep leave
; (the game's $EE96): those the hack made ahead asleep (their entry made again by the next scan, or
; pictured), and the hidden ones past the original's far bands (4 columns past either edge, where
; the original removes them). The game's spawn then sees the original's objects, its limits per
; kind ($81C1's $A464: some kinds only while fewer than 3 or 4 objects are) the original's. Keeps
; Y and the scratch $00-$06 of the spawn.
evict:
    STY      WV_Y
    LDX      #$06
:   LDA      $00,X
    STA      WV_SAVEZP,X
    DEX
    BPL      :-
    LDA      OBJ_COUNT              ; from the last slot down (the removal moves the last into it)
    STA      WV_IDX
@slot:
    DEC      WV_IDX
    BMI      @done
    LDY      WV_IDX
    LDA      #$00
:   DEY
    BMI      :+
    CLC
    ADC      #$12
    BNE      :-
:   TAX
    LDA      WV_ENT,X
    BPL      @awake
    AND      #$7F                   ; asleep: its entry free to be made again
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      @remove
    LDA      #$00
    STA      WV_DONE,Y
    BEQ      @remove
@awake:
    LDA      OBJ_STATUS,X
    BMI      @slot                  ; shown
    BEQ      @slot
    LDA      OBJ_WSCREEN,X          ; its column against the original's far bands
    ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      OBJ_WX,X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_A
    STA      WV_A
    LDA      $044E
    SEC
    SBC      #$04
    BCC      :+
    CMP      WV_A
    BEQ      :+
    BCS      @remove                ; left of the original's far band
:   LDA      $044F
    CLC
    ADC      #$04
    BCS      @slot
    CMP      WV_A
    BCS      @slot
@remove:
    JSR      remove_obj
    JMP      @slot
@done:
    LDX      #$06
:   LDA      WV_SAVEZP,X
    STA      $00,X
    DEX
    BPL      :-
    LDY      WV_Y
    RTS

; The game's spawn of an entry at its own column (bank 4 $82D3 right and $8301 left, in place of
; JSR $81C1, Y the entry's offset). An entry the hack made (WV_ALIVE 2) and whose object lives: the
; game's $81C1 runs on the game's time all the same, every cycle and every answer of the
; original's (Y, C, its records of the entries last made $045B-$045C), and the game's RAM (but the
; stack, the records) is put back after (spawn_sandbox): the hack's object goes on, now the game's
; own (WV_ALIVE 1, WV_MADE 0). An entry the game made: its $81C1, as the original; an object of it
; that only the margins kept (past the original's far bands, where the original removed it)
; leaves first, held. With OM 0: the game's.
wide_game_spawn:
    HOLD_IN
    CR       0                      ; the patch's JSR (JMP) is the game's own
    LDA      WV_OM
    BEQ      @game
    LDA      AXIS
    BMI      @game
    STY      WV_E                   ; the entry's number: its offset / 3
    TYA
    LDX      #$00
:   CMP      #$03
    BCC      :+
    SBC      #$03
    INX
    BNE      :-
:   STX      WV_K
    CPX      #DONE_ENTRIES
    BCS      @game
    LDA      WV_ALIVE,X
    CMP      #$02
    BNE      :+
    JMP      spawn_sandbox
:   CMP      #$01
    BNE      @make
    JSR      drop_kept
@make:
    LDA      WV_FARC                ; margin_reserve: the objects only the margins keep leave first
    BEQ      :+                     ; (none while the far bands stay: margin_freeze and slotless on)
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      :+
    JSR      evict
:   LDA      OBJ_COUNT
    STA      WV_COUNT
    LDY      WV_E
    JSR      spawn_hidden
    PHP
    JSR      record_made
    PLP
    RTS
@game:
    JMP      SPAWN

; The object of entry WV_K that only the margins kept (margin_only) leaves, held ($EE96). Keeps Y.
drop_kept:
    LDA      WV_K
    CLC
    ADC      #$01
    STA      WV_MO + 0
    LDX      #$00
    LDY      OBJ_COUNT
@slot:
    DEY
    BMI      @done
    LDA      WV_ENT,X
    AND      #$7F
    CMP      WV_MO + 0
    BNE      @next
    JSR      margin_only
    BCC      @next
    JSR      remove_obj
    JMP      @done
@next:
    TXA
    CLC
    ADC      #$12
    TAX
    BNE      @slot
@done:
    LDY      WV_E
    RTS

; The game's RAM but the stack ($0000-$00FF, $0200-$07FF) kept in WV_RAM and put back (held).
; X lost.
ram_save:
    LDX      #$00
:   LDA      $0000,X
    STA      WV_RAM,X
    LDA      $0200,X
    STA      WV_RAM + $100,X
    LDA      $0300,X
    STA      WV_RAM + $200,X
    LDA      $0400,X
    STA      WV_RAM + $300,X
    LDA      $0500,X
    STA      WV_RAM + $400,X
    LDA      $0600,X
    STA      WV_RAM + $500,X
    LDA      $0700,X
    STA      WV_RAM + $600,X
    INX
    BNE      :-
    RTS
ram_restore:
    LDX      #$00
:   LDA      WV_RAM,X
    STA      $0000,X
    LDA      WV_RAM + $100,X
    STA      $0200,X
    LDA      WV_RAM + $200,X
    STA      $0300,X
    LDA      WV_RAM + $300,X
    STA      $0400,X
    LDA      WV_RAM + $400,X
    STA      $0500,X
    LDA      WV_RAM + $500,X
    STA      $0600,X
    LDA      WV_RAM + $600,X
    STA      $0700,X
    INX
    BNE      :-
    RTS

; The game's $81C1 for an entry whose object the hack made (wide_game_spawn), on the game's time:
; every cycle and its answers (Y, the flags) the original's, and its bookkeeping kept (the records
; of the entries last made $045B-$045C, the made-once list $0420, the singletons $0459-$045A,
; which make_entry kept out of the hack's own spawn). Its verdict followed: when it makes the
; object, the new slot is taken back (the slots and $034D as they were) and the hack's object is
; the game's own from now (WV_ALIVE 1, WV_MADE 0); when it refuses, the hack's object leaves
; (remove_obj), as the original has none.
spawn_sandbox:
    LDA      WV_FARC                ; margin_reserve first, as for the game's own entries
    BEQ      :+
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      :+
    JSR      evict
:   LDX      #$00                   ; the slots and their count kept
:   LDA      OBJ_STATUS,X
    STA      WV_RAM,X
    INX
    CPX      #180
    BCC      :-
    LDA      OBJ_COUNT
    STA      WV_COUNT
    LDY      WV_E
    JSR      spawn_hidden           ; the original's, on the game's time
    PHP
    STY      WV_SY2
    PLA
    STA      WV_SY2 + 1
    LDA      WV_K
    CLC
    ADC      #$01
    STA      WV_MO
    LDA      OBJ_COUNT
    CMP      WV_COUNT
    BEQ      @refused
    BCC      @refused
    JSR      made_asleep            ; the hack's object never ran (asleep): the game's new one stays
    BCC      :+
    JMP      @out
:   LDX      #$00                   ; made: the new slot taken back
:   LDA      WV_RAM,X
    STA      OBJ_STATUS,X
    INX
    CPX      #180
    BCC      :-
    LDA      WV_COUNT
    STA      OBJ_COUNT
    LDX      WV_K                   ; adopted
    LDA      #$01
    STA      WV_ALIVE,X
    LDX      #$00
    LDY      #$0A
:   LDA      WV_ENT,X
    AND      #$7F
    CMP      WV_MO
    BNE      :+
    LDA      #$00
    STA      WV_MADE,X
:   TXA
    CLC
    ADC      #$12
    TAX
    DEY
    BNE      :--
    JMP      @out
@refused:
    LDX      WV_K
    LDA      #$00
    STA      WV_ALIVE,X
    LDX      #$00
    LDY      OBJ_COUNT
@slot:
    DEY
    BMI      @out
    LDA      WV_ENT,X
    AND      #$7F
    CMP      WV_MO
    BNE      :+
    JSR      remove_obj
    JMP      @out
:   TXA
    CLC
    ADC      #$12
    TAX
    BNE      @slot
@out:
    LDY      WV_SY2
    LDA      WV_SY2 + 1
    PHA
    PLP
    RTS

; The game's $81C1 on the game's time with the slots as the original has them: the objects only
; the margins keep (after the original's, partition) out of its count while it runs, so that its
; loops over the slots (its limits per kind, its free slot) see the original's objects alone; then
; back after the original's, the new object (if any) last, as it was before. Held but the spawn;
; its Y, A and flags kept. Uses WV_RAM + $400 (the slots out) and + $4C0 (the new one).
spawn_hidden:
    PHP                             ; the spawn's A, X, Y and flags kept
    STA      WV_HA
    STX      WV_HX
    STY      WV_HY
    PLA
    STA      WV_HP
    JSR      partition
    LDA      OBJ_COUNT
    SEC
    SBC      WV_N
    STA      WV_HM
    BNE      :+
    JSR      spawn_regs
    JMP      SPAWN                  ; none to hide
:   LDA      WV_N
    SLOT_OFFSET
    STA      WV_HO                  ; the first hidden slot's offset
    TAX
    LDY      #$00
:   LDA      OBJ_STATUS,X           ; out of the slots, which the spawn may take, and cleared
    STA      WV_RAM + $400,Y       ; as the original's free ones are
    LDA      #$00
    STA      OBJ_STATUS,X
    INX
    INY
    CPX      #180
    BCC      :-
    LDA      WV_N
    STA      OBJ_COUNT
    JSR      spawn_regs
    JSR      SPAWN
    PHP
    PHA
    STY      WV_HY
    LDA      OBJ_COUNT
    CMP      WV_N
    BEQ      @back                  ; none made
    LDX      WV_HO                  ; the new one aside
    LDY      #$00
:   LDA      OBJ_STATUS,X
    STA      WV_RAM + $4C0,Y
    INX
    INY
    CPY      #$12
    BCC      :-
@back:
    LDX      WV_HO                  ; the hidden ones back at their places
    LDY      #$00
:   LDA      WV_RAM + $400,Y
    STA      OBJ_STATUS,X
    INX
    INY
    CPX      #180
    BCC      :-
    LDA      OBJ_COUNT
    CMP      WV_N
    BEQ      @none
    LDA      WV_N                   ; a full table: the last hidden one leaves (its entry free again)
    CLC
    ADC      WV_HM
    CMP      #$0A
    BCC      @room
    DEC      WV_HM
    LDA      WV_N
    CLC
    ADC      WV_HM
    SLOT_OFFSET
    TAX
    LDA      WV_ENT,X
    AND      #$7F
    BEQ      :+
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      #$00
    STA      WV_ALIVE,Y
    STA      WV_DONE,Y
:
@room:
    LDA      WV_N                   ; the new one last
    CLC
    ADC      WV_HM
    STA      OBJ_COUNT
    SLOT_OFFSET
    TAX
    LDY      #$00
:   LDA      WV_RAM + $4C0,Y
    STA      OBJ_STATUS,X
    INX
    INY
    CPY      #$12
    BCC      :-
    INC      OBJ_COUNT
    LDA      OBJ_COUNT              ; its records cleared (record_made writes them)
    SEC
    SBC      #$01
    SLOT_OFFSET
    TAX
    LDA      #$00
    STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    JMP      @out
@none:
    LDA      WV_N
    CLC
    ADC      WV_HM
    STA      OBJ_COUNT
@out:
    LDY      WV_HY
    PLA
    PLP
    RTS

spawn_regs:
    LDA      WV_HP
    PHA
    LDA      WV_HA
    LDX      WV_HX
    LDY      WV_HY
    PLP
    RTS

; spawn_sandbox's spawn made the object of entry WV_K (WV_MO its number + 1) whose hack's object is
; asleep (margin_freeze, never run: as made then): the game's new object (the last slot) is kept,
; as the original's, recording the entry, and the hack's leaves (remove_obj). C set when so.
made_asleep:
    LDX      #$00
    LDY      WV_COUNT
@slot:
    DEY
    BMI      @no
    LDA      WV_ENT,X
    BPL      @next
    AND      #$7F
    CMP      WV_MO
    BEQ      @asleep
@next:
    TXA
    CLC
    ADC      #$12
    TAX
    BNE      @slot
@no:
    LDX      #$00                   ; no hack's object of the entry left (margin_reserve evicted
    LDY      WV_COUNT               ; it): the game's new one stays, as the original's
@any:
    DEY
    BMI      @keep
    LDA      WV_ENT,X
    AND      #$7F
    CMP      WV_MO
    BEQ      @awake
    TXA
    CLC
    ADC      #$12
    TAX
    BNE      @any
@awake:
    CLC                             ; an awake one: taken as the game's (the new slot back)
    RTS
@keep:
    LDA      OBJ_COUNT
    SEC
    SBC      #$01
    SLOT_OFFSET
    TAY
    LDA      WV_MO
    STA      WV_ENT,Y
    LDA      #$00
    STA      WV_MADE,Y
    STA      WV_DEF,Y
    LDX      WV_K
    LDA      #$01
    STA      WV_ALIVE,X
    SEC
    RTS
@asleep:
    STX      WV_PI
    LDA      OBJ_COUNT              ; the new one: the last slot, the entry's own
    SEC
    SBC      #$01
    SLOT_OFFSET
    TAY
    LDA      WV_MO
    STA      WV_ENT,Y
    LDA      #$00
    STA      WV_MADE,Y
    STA      WV_DEF,Y
    LDX      WV_K
    LDA      #$01
    STA      WV_ALIVE,X
    LDX      WV_PI
    JSR      remove_obj             ; (its record: the entry's alive mark kept by the new one)
    LDX      WV_K
    LDA      #$01
    STA      WV_ALIVE,X
    SEC
    RTS

; Object X leaves outside the objects' loop, held, through the game's bookkeeping: kinds $29-$2C
; the game made take their entry out of the made-once list first (bank 5 $8120, as the loop's
; $809E does); $EE96's test of the loop's object ($0451) kept off it ($FF). Keeps Y. Bank 4 or
; 6 mapped (its own back after).
remove_obj:
    STY      WV_ROY
    LDA      #$01
    STA      WIDE_HOLD
    LDA      $0451
    PHA
    LDA      #$FF
    STA      $0451
    LDA      WV_MADE,X
    BNE      @remove
    LDA      OBJ_STATUS,X
    AND      #$7F
    CMP      #$29
    BCC      @remove
    CMP      #$2D
    BCS      @remove
    STX      WV_X2
    LDA      #$05
    JSR      $E600
    LDX      WV_X2
    JSR      $8120
    JSR      $E614
    LDX      WV_X2
@remove:
    JSR      $EE96
    PLA
    STA      $0451
    LDA      WV_ITER                ; held as the loop is
    ORA      WV_GATE
    STA      WIDE_HOLD
    LDY      WV_ROY
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze; the tint margin_freeze_tint).
;
; An entry the hack makes ahead in a margin (its slot's record WV_ENT bit 7) does not run: the
; objects' loop (bank 5 $8083) only puts it against the bands ($F6F9: hidden in the margin, removed
; past the far band), until the game's list scan makes that entry itself, at the original's column
; and time: the game's new object stays, the hack's leaves (made_asleep). Asleep, it cannot
; be touched nor hit (hidden). Without margin_freeze the hack's entries run from the start as the
; game runs its hidden objects (most stand still while hidden; the emitters emit).

; The objects' loop's call of the object's handler (bank 5 $8083, in place of JSR $8174, X its
; slot): the game's handler, 9 cycles more, while nothing is asleep or waiting (WV_HMODE 0, worked
; out at the end of the last frame); else per slot (WV_DEF): an asleep object's band test only, or
; its waking; one hidden in a margin awake at its place (run_inloop).
wide_handler:
    HOLD_IN
    CR       0                      ; the patch's JSR (JMP) is the game's own
    LDA      WV_HMODE
    BNE      @special
    JMP      $8174
@special:
    JSR      apply_probes           ; the margins' probes of the last frame answered first
    LDA      WV_DEF,X
    AND      #$20
    BNE      @asleep_test
    JSR      defer_test             ; hidden in a margin now (marked or not: it may have walked there)
    BCS      :+
    JMP      $8174
:   JMP      run_inloop
@asleep_test:
    LDA      OBJ_WSCREEN,X          ; its column
    ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      OBJ_WX,X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_A
    CMP      $044E
    BCC      @asleep
    CMP      $044F
    BEQ      :+
    BCS      @asleep
:   JMP      BAND_HIDE              ; on the screen still asleep, hidden, until the game makes its
                                    ; entry (made_asleep): the original's object, at its own time
@asleep:
    JMP      PUT_IN_BAND

; The objects' loop's object X hidden in a margin, awake (bank 5 mapped, at its place in the
; loop, from wide_handler). When the original keeps it (not WV_ITER), its handler first runs as
; the original runs it there, on the game's time: its hidden path, every cycle the original's;
; then all it did is undone, the RAM but the stack put back (ram_save, ram_restore) and the hack's
; records kept out of it (WV_SANDBOX: no removal nor picture recorded), so that only its game time
; stays. Then, held, its handler runs as on the screen under the moved camera (run_moved), with the
; throttle as the loop has it: it takes a turn only where its handler asks for one, and makes each
; of its effects once. The loop's own end of it ($8086-$80E7) follows.
run_inloop:
    LDA      WV_ITER
    BNE      @awake
    STX      WV_X2
    JSR      ram_save
    LDA      #$01
    STA      WV_SANDBOX
    LDX      WV_X2
    JSR      $8174                  ; the original's hidden path, on the game's time
    JSR      ram_restore
    LDA      #$00
    STA      WV_SANDBOX
    LDX      WV_X2
@awake:
    LDA      #$01
    STA      WIDE_HOLD
    JSR      defer_test             ; its true x again (WV_TXH:WV_TXL)
    JSR      run_moved
    LDA      WV_ITER                ; the loop's time again, unless the object is only the margins'
    ORA      WV_GATE
    STA      WIDE_HOLD
    LDX      WV_X2
    RTS

; C set when the object X is one the original has no such object for: alive (b0-6 of its status),
; made by the hack or by what the hack ran (WV_MADE), or hidden with its column out of the
; original's far bands while the hack's are wider (more than 4 columns past $044E-$044F, where
; the original removes it); OM not 0, an area across. Keeps X and Y.
margin_only:
    LDA      WV_OM
    BEQ      @no
    LDA      AXIS
    BMI      @no
    LDA      OBJ_STATUS,X
    AND      #$7F
    BEQ      @no
    LDA      WV_MADE,X
    BNE      @yes
    LDA      WV_KEEPM               ; kept mode: the game removes its own as the original
    BNE      @no
    LDA      WV_FARC                ; the far bands the original's: past them the game removes it
    BEQ      @no                    ; this same iteration, as the original does
    LDA      OBJ_STATUS,X
    BMI      @no
    JSR      object_column
    STA      WV_MO
    LDA      $044E
    SEC
    SBC      #$04
    BCC      @right
    CMP      WV_MO
    BEQ      @right
    BCS      @yes
@right:
    LDA      $044F
    CLC
    ADC      #$04
    BCS      @no
    CMP      WV_MO
    BCC      @yes
@no:
    CLC
    RTS
@yes:
    SEC
    RTS

; The objects' loop's next object (bank 5 $807C, in place of LDX $0451 / LDA $BFAE,X / TAX): one
; only the margins keep runs held through all of its iteration (WIDE_HOLD to the next one: its
; handler, its band test, its removal), costing the original nothing; any other on the game's
; time, its 10 cycles given back less the JMP's 3.
wide_iter:
    HOLD_IN
    STY      WV_YI
    JSR      turn_back
    LDA      $E7
    STA      WV_E7S
    LDX      $0451
    LDA      LOOP_SLOTS,X
    TAX
    JSR      margin_only
    BCC      @timed
    LDY      #$0F                   ; the scratch the next object of the original's would find
:   LDA      $00,Y
    STA      WV_ZPS,Y
    DEY
    BPL      :-
    LDY      #$03
:   LDA      $32,Y
    STA      WV_ZPS + 16,Y
    DEY
    BPL      :-
    LDA      $E6                    ; its throttle turns and item draw ($E6) will not count
    STA      WV_TURN
    LDA      $E8
    STA      WV_TURN + 1
    LDA      $E9
    STA      WV_TURN + 2
    LDA      WV_KEEPM               ; kept mode: the wide far bands for it
    BEQ      :+
    LDA      BAND_FAR_LEFT
    STA      WV_BS
    LDA      BAND_FAR_RIGHT
    STA      WV_BS + 1
    LDA      WV_WFL
    STA      BAND_FAR_LEFT
    LDA      WV_WFR
    STA      BAND_FAR_RIGHT
:   LDA      #$01
    STA      WV_ITER
    STA      WIDE_HOLD
    LDY      WV_YI
    TXA
    JMP      $8083
@timed:
    LDA      #$00
    STA      WV_ITER
    STX      WV_X2
    JSR      park                   ; its handler and the loop's end see the original's slots
    LDX      WV_X2
    HOLD_OFF
    CR       1                    ; per instruction (CR 1, CR 4, CR 2)
    CR       4
    CR       2
    LDY      WV_YI
    TXA
    JMP      $8083
; After an object only the margins keep: the throttle ($E8, $E9) and the item draw ($E6) as the
; original's objects left them.
turn_back:
    LDA      WV_ITER
    BEQ      @out
    LDY      #$0F
:   LDA      WV_ZPS,Y
    STA      $00,Y
    DEY
    BPL      :-
    LDY      #$03
:   LDA      WV_ZPS + 16,Y
    STA      $32,Y
    DEY
    BPL      :-
    LDA      WV_TURN
    STA      $E6
    LDA      WV_TURN + 1
    STA      $E8
    LDA      WV_TURN + 2
    STA      $E9
    LDA      WV_KEEPM
    BEQ      @out
    LDA      WV_BS
    STA      BAND_FAR_LEFT
    LDA      WV_BS + 1
    STA      BAND_FAR_RIGHT
@out:
    RTS

; The objects' loop's end (bank 5 $80FE, in place of JSR $E624): the game's time again, then its
; sprites' build.
wide_iter_end:
    HOLD_IN
    CR       0                      ; the patch's JSR (JMP) is the game's own
    JSR      turn_back
    JSR      keep_back              ; an object kept past the far band back, asleep
    JSR      partition              ; the objects made in the loop in the original's places
    LDA      #$00
    STA      WV_ITER
    HOLD_OFF
    JMP      $E624

; The objects' loop's gate (bank 5 $805C, in place of LDA $034D / BNE $8064 / JMP $8101): with
; none, the original skips its loop and sprites' build (9 cycles, to $8101); with some of the
; original's (WV_N, against the bands the game's $E8EC sets this frame, worked out held and its
; bytes put back), on to its loop (7 cycles, less the JMP's 3). With only objects the margins
; keep, the original's path is the skip: the loop and the build run all held (WV_GATE), what they
; write that the original's skip would not is kept (WV_GSAVE) for wide_after_loop to put back.
wide_loop_gate:
    HOLD_IN
    LDA      OBJ_COUNT
    BNE      :+
    CR       1                    ; per instruction (CR 1, CR 2, CR 3)
    CR       2
    CR       3
    JMP      $8101
:   LDA      #$01
    STA      WIDE_HOLD
    JSR      gate_save
    JSR      BANDS_SET
    JSR      original_count
    JSR      gate_restore
    LDA      WV_N
    BEQ      @held
    LDA      #$00
    STA      WIDE_HOLD
    LDX      #$00
    CR       1                    ; per instruction (CR 1, CR 3)
    CR       3
    JMP      $8064
@held:
    STY      WV_GY
    LDA      #$01
    STA      WV_GATE
    LDX      #$00
    JMP      $8064

; After the loop (bank 5 $8101, in place of LDA $EA / EOR #1 / STA $EA): after a held loop
; (WV_GATE) what it wrote back as the original's skip left it, and the skip's 9 cycles on the
; game's time; then the game's 8, less the JMP's 3.
wide_after_loop:
    HOLD_IN
    LDA      WV_GATE
    BEQ      @plain
    JSR      gate_restore
    LDA      #$00
    STA      WV_GATE
    STA      WIDE_HOLD
    LDA      $EA
    EOR      #$01
    STA      $EA
    LDX      #$00                   ; the skip's X and Y
    LDY      WV_GY
    CR       1                    ; per instruction (CR 1, CR 2, CR 3, CR 3, CR 2, CK 2, CW 1)
    CR       2
    CR       3
    CR       3
    CR       2
    CK       2
    CW       1
    JMP      $8107
@plain:
    LDA      $EA
    EOR      #$01
    STA      $EA
    CR       0                    ; per instruction (CR 0, CR 2, CK 2, CW 1)
    CR       2
    CK       2
    CW       1
    JMP      $8107

; The bytes a held loop writes that the original's skip leaves (WV_GSAVE), kept and put back.
gate_save:
    LDX      #$0F
:   LDA      $00,X
    STA      WV_GSAVE,X
    DEX
    BPL      :-
    LDX      #$10
:   LDA      $0440,X
    STA      WV_GSAVE + 16,X
    DEX
    BPL      :-
    LDX      #$05
:   LDA      $E4,X
    STA      WV_GSAVE + 33,X
    DEX
    BPL      :-
    LDA      $034E
    STA      WV_GSAVE + 39
    LDA      $034F
    STA      WV_GSAVE + 40
    LDA      $0451
    STA      WV_GSAVE + 41
    LDA      $0452
    STA      WV_GSAVE + 42
    RTS
gate_restore:
    LDX      #$0F
:   LDA      WV_GSAVE,X
    STA      $00,X
    DEX
    BPL      :-
    LDX      #$10
:   LDA      WV_GSAVE + 16,X
    STA      $0440,X
    DEX
    BPL      :-
    LDX      #$05
:   LDA      WV_GSAVE + 33,X
    STA      $E4,X
    DEX
    BPL      :-
    LDA      WV_GSAVE + 39
    STA      $034E
    LDA      WV_GSAVE + 40
    STA      $034F
    LDA      WV_GSAVE + 41
    STA      $0451
    LDA      WV_GSAVE + 42
    STA      $0452
    RTS

; The objects' loop's start (bank 5 $806F, in place of LDX $E9 / INX / CPX $034D / BCC / LDX #0
; / STX $0451): the objects only the margins keep put after the original's (partition, held,
; the original's order kept), and the loop's first object worked out from the original's count
; (WV_N), as the original does: ($E9 + 1) mod it. 16 cycles, 17 when it wraps, less the JMP's 3.
wide_loop_start:
    HOLD_IN
    P1       shots_loop_start       ; Bang's hit points in a margin set aside (their y $FC)
    JSR      unpark                ; (a loop left without its end: never seen, kept safe)
    JSR      partition
    LDA      #$00
    STA      WV_MOI
    LDX      $E9
    INX
    CPX      WV_N
    BCC      :+
    CR       0                    ; per instruction (CR 0, CR 2, CR 4, CR 2, CR 2, CK 3, CW 1)
    CR       2
    CR       4
    CR       2
    CR       2
    CK       3
    CW       1
    LDX      #$00
    STX      $0451
    JMP      $807C
:   CR       0                    ; per instruction (CR 0, CR 2, CR 4, CR 3, CK 3, CW 1)
    CR       2
    CR       4
    CR       3
    CK       3
    CW       1
    STX      $0451
    JMP      $807C

; The loop's next object (bank 5 $80E7, in place of LDA $E7 / CMP $034D / BCS $80FE / LDA $0451
; / CMP $034D / BCC $807C / LDA #0 / STA $0451 / JMP $807C): the hack's loop goes on over every
; object; after an object of the original's, the cycles of the original's own path (its count
; WV_N, its iterations: $E7 less those of the objects only the margins keep) given back: 10 when
; it ends, 20 to the next object, 28 when it wraps, less the JMP's 3. The next object held when it
; is only the margins'.
wide_loop_next:
    HOLD_IN
    STY      WV_YI
    JSR      unpark                 ; the objects only the margins keep back after the original's
    LDA      WV_ITER
    BEQ      @orig
    LDA      $E7
    CMP      WV_E7S
    BNE      :+
    JMP      @go
:   INC      WV_MOI
    JMP      @go
@orig:
    HOLD_OFF
    JSR      original_count         ; the original's count now (what the loop made or removed)
    LDA      $E7
    SEC
    SBC      WV_MOI
    CMP      WV_N
    BCC      @more
    CR       0                    ; per instruction (CR 0, CR 4, CR 3)
    CR       4
    CR       3
    JMP      @go
@more:
    LDA      $0451
    CMP      WV_N
    BCS      @wrap
    CR       0                    ; per instruction (CR 0, CR 4, CR 2, CR 4, CR 4, CR 3)
    CR       4
    CR       2
    CR       4
    CR       4
    CR       3
    JMP      @go
@wrap:
    CR       0                    ; per instruction (CR 0, CR 4, CR 2, CR 4, CR 4, CR 2, CR 2, CK 3, CW 1, CR 3)
    CR       4
    CR       2
    CR       4
    CR       4
    CR       2
    CR       2
    CK       3
    CW       1
    CR       3
@go:
    JSR      turn_back
    LDA      #$00
    STA      WV_ITER
    JSR      original_count         ; the loop ends once the original's own run and every object
    LDA      $E7                    ; only the margins keep have gone (an object unpark dropped
    SEC                             ; after its turn must not cut the original's run short)
    SBC      WV_MOI
    CMP      WV_N
    BCC      @on
    LDA      OBJ_COUNT
    SEC
    SBC      WV_N
    CMP      WV_MOI
    BEQ      @end
    BCC      @end
    LDA      $E7
    CMP      OBJ_COUNT
    BCS      @end
@on:
    LDA      $0451
    CMP      OBJ_COUNT
    BCC      :+
    LDA      #$00
    STA      $0451
:   TAX
    LDA      LOOP_SLOTS,X
    TAX
    JSR      margin_only
    LDA      #$00
    ROL
    ORA      WV_GATE
    STA      WIDE_HOLD              ; the JMP to $807C held for an object only the margins keep
    LDY      WV_YI
    JMP      $807C
@end:
    HOLD_OFF
    LDY      WV_YI
    JMP      $80FE

; The slots in the original's order: the objects not only the margins' first, in their order,
; then the others (their records WV_ENT, WV_DEF, WV_MADE with them); $E9 follows its object.
; WV_N their count. Held (the zone's code only). Uses WV_RAM.
partition:
    LDA      $E9
    STA      WV_PE9
    LDA      #$00
    STA      WV_PK
    STA      WV_N
    STA      WV_PP
@pass:
    LDA      #$00
    STA      WV_PI
@obj:
    LDA      WV_PI
    CMP      OBJ_COUNT
    BCS      @passdone
    SLOT_OFFSET
    TAX
    JSR      margin_only
    LDA      #$00
    ROL                             ; 1: only the margins'
    CMP      WV_PP
    BNE      @skip
    LDA      WV_PP
    BNE      :+
    INC      WV_N
    LDA      WV_PI                  ; $E9's object: its new place
    CMP      $E9
    BNE      :+
    LDA      WV_PK
    STA      WV_PE9
:   LDA      WV_PK
    SLOT_OFFSET
    TAY
    LDA      #$12
    STA      WV_MO
:   LDA      OBJ_STATUS,X
    STA      WV_RAM,Y
    LDA      WV_ENT,X
    STA      WV_RAM + $100,Y
    LDA      WV_DEF,X
    STA      WV_RAM + $200,Y
    LDA      WV_MADE,X
    STA      WV_RAM + $300,Y
    INX
    INY
    DEC      WV_MO
    BNE      :-
    INC      WV_PK
@skip:
    INC      WV_PI
    BNE      @obj
@passdone:
    INC      WV_PP
    LDA      WV_PP
    CMP      #$02
    BCC      @pass
    LDA      OBJ_COUNT              ; back, in the new order
    SLOT_OFFSET
    STA      WV_MO
    LDY      #$00
@back:
    CPY      WV_MO
    BCS      @placed
    LDA      WV_RAM,Y
    STA      OBJ_STATUS,Y
    LDA      WV_RAM + $100,Y
    STA      WV_ENT,Y
    LDA      WV_RAM + $200,Y
    STA      WV_DEF,Y
    LDA      WV_RAM + $300,Y
    STA      WV_MADE,Y
    INY
    BNE      @back
@placed:
    LDA      WV_PE9
    STA      $E9
    RTS

; Before an iteration of an object of the original's (held): the objects only the margins keep
; (after the original's, partition) parked at the slots' end (records with them, the slots
; between cleared) and $034D the original's count, so that its handler and the loop's end (its
; children made at $034D, `$E64B`; its removal, `$EE96`; any loop over the slots) see the
; original's slots alone. Keeps Y. WV_PARK their number.
park:
    STY      WV_RYS
    JSR      partition
    LDA      OBJ_COUNT
    SEC
    SBC      WV_N
    STA      WV_PARK
    BNE      :+
    JMP      @out
:   LDA      OBJ_COUNT              ; from the last one: slot i to slot i + (10 - count)
    STA      WV_PI
@move:
    DEC      WV_PI
    LDA      WV_PI
    CMP      WV_N
    BCC      @clear
    SLOT_OFFSET
    TAX
    LDA      #$0A
    SEC
    SBC      OBJ_COUNT
    CLC
    ADC      WV_PI
    SLOT_OFFSET
    TAY
    JSR      move_slot
    JMP      @move
@clear:
    LDA      #$0A                   ; the slots from the original's count to the parked ones: 0
    SEC
    SBC      WV_PARK
    SLOT_OFFSET
    STA      WV_MO
    LDA      WV_N
    SLOT_OFFSET
    TAX
    LDA      #$00
:   CPX      WV_MO
    BCS      :+
    STA      OBJ_STATUS,X
    STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    INX
    BNE      :-
:   LDA      WV_N
    STA      OBJ_COUNT
    LDA      WIDE_OPTIONS           ; margin_freeze on: the parked ones out of the slots too (kept in
    AND      #OPT_FREEZE            ; WV_RAM + $400, their records' first bytes at + $4E0), the
    BEQ      @out                   ; slots past the original's all 0 as the original's (its new
    LDA      #$01                  ; objects find no other object's bytes there)
    STA      WV_PARKS
    LDA      #$0A
    SEC
    SBC      WV_PARK
    STA      WV_PI
    SLOT_OFFSET
    TAX
    LDY      #$00
:   LDA      OBJ_STATUS,X
    STA      WV_RAM + $400,Y
    LDA      #$00
    STA      OBJ_STATUS,X
    INX
    INY
    CPX      #180
    BCC      :-
    LDY      #$00
:   LDA      WV_PI
    CMP      #$0A
    BCS      @out
    SLOT_OFFSET
    TAX
    LDA      WV_ENT,X
    STA      WV_RAM + $4E0,Y
    LDA      WV_DEF,X
    STA      WV_RAM + $4EA,Y
    LDA      WV_MADE,X
    STA      WV_RAM + $4F4,Y
    LDA      #$00
    STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    INY
    INC      WV_PI
    BNE      :-
@out:
    LDY      WV_RYS
    RTS

; After it (wide_loop_next, held): the parked objects back right after the original's (its count
; now c), records with them; those the original's new objects overwrote (a full table) leave,
; their entries free again. Keeps Y.
unpark:
    LDA      WV_PARK
    BNE      :+
    RTS
:   STY      WV_RYS
    LDA      WV_PARKS               ; out of the slots (margin_freeze): back where no new object of
    BNE      :+
    JMP      @inslots
:               ; the original's took the slot; a taken one's entry free again
    LDA      #$00
    STA      WV_PARKS
    STA      WV_PK                  ; (its number among the parked)
    LDA      #$0A
    SEC
    SBC      WV_PARK
    STA      WV_PI
@restore:
    LDA      WV_PI
    CMP      #$0A
    BCS      @inslots
    CMP      OBJ_COUNT
    BCS      @put1
    LDY      WV_PK                  ; taken: its entry free
    LDA      WV_RAM + $4E0,Y
    AND      #$7F
    BEQ      @next1
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      @next1
    LDA      #$00
    STA      WV_ALIVE,Y
    STA      WV_DONE,Y
    JMP      @next1
@put1:
    SLOT_OFFSET
    TAX
    LDA      WV_PK
    SLOT_OFFSET
    TAY
    LDA      #$12
    STA      WV_MO
:   LDA      WV_RAM + $400,Y
    STA      OBJ_STATUS,X
    INX
    INY
    DEC      WV_MO
    BNE      :-
    LDA      WV_PI
    SLOT_OFFSET
    TAX
    LDY      WV_PK
    LDA      WV_RAM + $4E0,Y
    STA      WV_ENT,X
    LDA      WV_RAM + $4EA,Y
    STA      WV_DEF,X
    LDA      WV_RAM + $4F4,Y
    STA      WV_MADE,X
@next1:
    INC      WV_PK
    INC      WV_PI
    BNE      @restore
@inslots:
    LDA      #$0A
    SEC
    SBC      WV_PARK
    STA      WV_PI                  ; the first parked slot
@lost:
    LDA      WV_PI
    CMP      OBJ_COUNT
    BCS      @back
    SLOT_OFFSET                     ; overwritten by a new object of the original's: its entry free,
    TAX                             ; the slot's records the new object's (none)
    LDA      WV_ENT,X
    AND      #$7F
    BEQ      :+
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      #$00
    STA      WV_ALIVE,Y
    STA      WV_DONE,Y
:   LDY      #$12
    LDA      #$00
:   STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    INX
    DEY
    BNE      :-
    INC      WV_PI
    BNE      @lost
@back:
    LDA      OBJ_COUNT
    STA      WV_PK                  ; the next free slot
@put:
    LDA      WV_PI
    CMP      #$0A
    BCS      @done
    SLOT_OFFSET
    TAX
    LDA      WV_PK
    SLOT_OFFSET
    TAY
    JSR      move_slot
    INC      WV_PK
    INC      WV_PI
    BNE      @put
@done:
    LDA      WV_PK                  ; the slots past them cleared
    STA      OBJ_COUNT
    SLOT_OFFSET
    TAX
    LDA      #$00
:   CPX      #180
    BCS      :+
    STA      OBJ_STATUS,X
    STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    INX
    BNE      :-
:   LDA      #$00
    STA      WV_PARK
    LDY      WV_RYS
    RTS

; Slot X's object and records to slot Y (offsets; nothing when the same), X's records cleared.
move_slot:
    STY      WV_T2 + 1
    CPX      WV_T2 + 1
    BEQ      @out
    LDA      #$12
    STA      WV_MO
:   LDA      OBJ_STATUS,X
    STA      OBJ_STATUS,Y
    LDA      WV_ENT,X
    STA      WV_ENT,Y
    LDA      WV_DEF,X
    STA      WV_DEF,Y
    LDA      WV_MADE,X
    STA      WV_MADE,Y
    LDA      #$00
    STA      OBJ_STATUS,X
    STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    INX
    INY
    DEC      WV_MO
    BNE      :-
@out:
    RTS

; The game's reset of its objects (bank 4 $802F, in place of STA $034D, A 0: a new area or
; room): the slots' records cleared with them (the game's new objects there are its own), and
; the hack's pending marks. JSR 6 for the game's STA 4 (DEBT 2). A, X, Y and the flags kept.
wide_reset:
    HOLD_IN
    STA      $034D
    PHP
    PHA
    TXA
    PHA
    LDX      #179
    LDA      #$00
:   STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    DEX
    CPX      #$FF
    BNE      :-
    STA      WV_PARK
    STA      WV_PARKS
    STA      WV_KF
    STA      WV_KX
    STA      WV_FIX
    PLA
    TAX
    PLA
    PLP
    CW       1                    ; per instruction (CW 1)
    JMP      $8032
; The original's count of objects (WV_N): those not only the margins'. Keeps Y.
original_count:
    LDA      #$00
    STA      WV_N
    STA      WV_PI
@obj:
    LDA      WV_PI
    CMP      OBJ_COUNT
    BCS      @done
    SLOT_OFFSET
    TAX
    JSR      margin_only
    BCS      :+
    INC      WV_N
:   INC      WV_PI
    BNE      @obj
@done:
    RTS

; The sprites' build's gate (bank 0 $B000, in place of LDA $034D / BNE $B008 / LDX #$FC / JMP
; $B12E): with none of the original's objects (the loop removed its last one this frame) the
; original hides the objects' sprites (11 cycles, to $B12E with X $FC), so does the hack (the
; objects only the margins keep go without sprites this one frame); in a loop run held
; (WV_GATE), the build held too; else its build ($B00A, 7 cycles, less the JMP's 3).
wide_spr_gate:
    HOLD_IN
    LDA      OBJ_COUNT
    BEQ      @hide
    LDA      WV_GATE
    BNE      @build
    JSR      original_count
    LDA      WV_N
    BEQ      @hide
    CR       1                    ; per instruction (CR 1, CR 3)
    CR       3
@build:
    LDA      OBJ_COUNT
    JMP      $B00A
@hide:
    CR       1                    ; per instruction (CR 1, CR 2, CR 2, CR 3)
    CR       2
    CR       2
    CR       3
    LDX      #$FC
    JMP      SPRITES_END + 2
; The sprites' build's first object (bank 0 $B011, in place of LDA $034E / CMP $034D / BCC / LDA
; #0 / STA $034E): $034E mod the original's count. 11 cycles, 16 when it wraps, less the JMP's 3.
wide_spr_start:
    HOLD_IN
    JSR      original_count
    LDA      OBJ_COUNT              ; the build goes over the original's objects (after them, the
    STA      WV_NB                  ; others only the margins keep are hidden: no sprite) unless one
    LDX      #$00                   ; of those shows
    LDY      OBJ_COUNT
@shown:
    DEY
    BMI      @none
    JSR      margin_only
    BCC      :+
    LDA      OBJ_STATUS,X
    BMI      @count
:   TXA
    CLC
    ADC      #$12
    TAX
    BNE      @shown
@none:
    LDA      WV_N
    STA      WV_NB
    STA      $0451                  ; the build's count of objects to go over
@count:
    LDA      $034E
    CMP      WV_N
    BCC      :+
    CR       1                    ; per instruction (CR 1, CR 4, CR 2, CR 2, CK 3, CW 1)
    CR       4
    CR       2
    CR       2
    CK       3
    CW       1
    LDA      #$00
    STA      $034E
    JMP      $B01E
:   CR       1                    ; per instruction (CR 1, CR 4, CR 3)
    CR       4
    CR       3
    JMP      $B01E

; The sprites' build's end (bank 0 $B058, in place of INC $034E / LDA $034E / CMP $034D / BCC /
; LDA #0 / STA $034E): the next frame's first one, mod the original's count. 17 cycles, 22 when it
; wraps, less the JMP's 3.
wide_spr_turn:
    HOLD_IN
    INC      $034E
    LDA      $034E
    CMP      WV_N
    BCC      :+
    CK       1                    ; per instruction (CK 1, CW 2, CR 4, CR 4, CR 2, CR 2, CK 3, CW 1)
    CW       2
    CR       4
    CR       4
    CR       2
    CR       2
    CK       3
    CW       1
    LDA      #$00
    STA      $034E
    JMP      $B068
:   CK       1                    ; per instruction (CK 1, CW 2, CR 4, CR 4, CR 3)
    CW       2
    CR       4
    CR       4
    CR       3
    JMP      $B068

; The sprites' build's next object, after one (bank 0 $B042, in place of INC $0452 / LDA $0452 /
; CMP $034D / BCC $B021 / LDA #0 / STA $0452 / JMP $B021): wrapping at the build's count (WV_NB).
; 17 cycles, 25 when it wraps, less the JMP's 3.
wide_spr_wrap:
    HOLD_IN
    INC      $0452
    LDA      $0452
    CMP      WV_NB
    BCC      :+
    CK       1                    ; per instruction (CK 1, CW 2, CR 4, CR 4, CR 2, CR 2, CK 3, CW 1, CR 3)
    CW       2
    CR       4
    CR       4
    CR       2
    CR       2
    CK       3
    CW       1
    CR       3
    LDA      #$00
    STA      $0452
    JMP      $B021
:   CK       1                    ; per instruction (CK 1, CW 2, CR 4, CR 4, CR 3)
    CW       2
    CR       4
    CR       4
    CR       3
    JMP      $B021

; The sprites' build's next object (bank 0 $B021, in place of LDX $0452 / LDA $BFBC,X / TAX): one
; only the margins keep held through its iteration, as in the objects' loop; any other on the
; game's time (10 cycles, less the JMP's 3).
wide_spr:
    HOLD_IN
    LDX      $0452
    LDA      SPRITE_SLOTS,X
    TAX
    JSR      margin_only
    BCC      @timed
    LDA      #$01
    STA      WIDE_HOLD
    TXA
    JMP      $B028
@timed:
    HOLD_OFF
    CR       1                    ; per instruction (CR 1, CR 4, CR 2)
    CR       4
    CR       2
    TXA
    JMP      $B028

; The build's test of sprites left (bank 0 $B03C, in place of LDA $06 / CMP #$60): leaving the
; build (C clear), the game's time again; 3 cycles owed (JSR 6, NOP 2, for the game's 5).
wide_spr_next:
    HOLD_IN
    LDA      $06
    CMP      #$60
    BCS      :+
    PHP
    PHA
    HOLD_OFF
    PLA
    PLP
:   CR       0                    ; per instruction (CR 0, CR 2)
    CR       2
    JMP      $B040

; The build's end after its objects (bank 0 $B055, in place of JSR $B12C): the game's time again.
wide_spr_end:
    HOLD_IN
    CR       0                      ; the patch's JSR (JMP) is the game's own
    PHA
    HOLD_OFF
    PLA
    JMP      SPRITES_END

; An object removed ($EE98, in place of LDY $034D / DEY: X its slot): the game moves the last
; slot's object into it, so does the hack its record; then the game's LDY / DEY.
wide_removed:
    HOLD_IN
    CR       1                    ; per instruction (CR 1, CR 2)
    CR       2
    LDA      WV_SANDBOX             ; a run to be undone: nothing recorded
    BEQ      :+
    LDY      OBJ_COUNT
    DEY
    JMP      $EE9C
:   TXA                             ; kept mode: the object the game removes past its far band
    CLC                             ; kept (put back asleep by wide_removed_end)
    ADC      #$01
    CMP      WV_KX
    BNE      :++
    LDA      #$00
    STA      WV_KX
    LDA      WV_KF                  ; one a loop
    BNE      :++
    STX      WV_RX
    LDY      #$00
:   LDA      OBJ_STATUS,X
    STA      WV_KOBJ,Y
    INX
    INY
    CPY      #$12
    BCC      :-
    LDX      WV_RX
    LDA      WV_ENT,X
    STA      WV_KOBJ + $12
    LDA      #$01
    STA      WV_KF
:   LDA      WV_ENT,X               ; the removed object's entry: no longer alive
    AND      #$7F
    BEQ      :+
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      #$00
    STA      WV_ALIVE,Y
:   JSR      as_original            ; an object of the original's, theirs in front: its own removal
    BCC      :+
    JMP      $EE9C
:   JSR      last_original          ; the game moves its last object into the hole: the original's
    LDY      OBJ_COUNT
    DEY
    LDA      #$00
:   DEY
    BMI      :+
    CLC
    ADC      #$12
    BNE      :-
:   TAY                             ; the last slot
    LDA      WV_ENT,Y
    STA      WV_ENT,X
    LDA      WV_DEF,Y               ; and its marks
    STA      WV_DEF,X
    LDA      WV_MADE,Y
    STA      WV_MADE,X
    LDA      #$00
    STA      WV_ENT,Y
    STA      WV_DEF,Y
    STA      WV_MADE,Y
    LDY      OBJ_COUNT
    DEY
    JMP      $EE9C

; The removal of an object of the original's (X) while objects only the margins keep sit after
; the original's, which are all in front (partition's order): the game's removal works on the
; original's slots alone, as the original's does: its count (WV_N) for the last slot (Y = WV_N -
; 1), its test of the loop's object ($0451, $FF when the hack's runs past the original's), the
; move into the hole and the clearing on the original's time; the records follow; then
; wide_removed_end closes the gap held. C set: Y given (the game's LDY / DEY done), X kept. C
; clear: the other cases (the plain removal).
as_original:
    JSR      margin_only
    BCC      :+
    JMP      @no
:
    STX      WV_RX
    JSR      original_count
    LDA      WV_N
    CMP      OBJ_COUNT
    BCS      @nox                   ; no object only the margins'
    LDA      #$00                  ; the original's all in front?
    STA      WV_PI
@front:
    LDA      WV_PI
    CMP      WV_N
    BCS      @yes
    SLOT_OFFSET
    TAX
    JSR      margin_only
    BCS      @nox
    INC      WV_PI
    BNE      @front
@yes:
    LDA      $0451
    STA      WV_R451
    CMP      WV_N
    BCC      :+
    LDA      #$FF                  ; past the original's: no object of theirs
    STA      $0451
:   LDA      WV_N
    SEC
    SBC      #$01
    STA      WV_RY                  ; the original's last slot
    SLOT_OFFSET
    TAY
    LDX      WV_RX
    LDA      WV_RY
    CMP      $0451
    BEQ      :+                     ; the game's own test: no move
    LDA      WV_ENT,Y               ; its record into the hole
    STA      WV_ENT,X
    LDA      WV_DEF,Y
    STA      WV_DEF,X
    LDA      WV_MADE,Y
    STA      WV_MADE,X
:   LDA      #$00
    STA      WV_ENT,Y
    STA      WV_DEF,Y
    STA      WV_MADE,Y
    LDA      #$01
    STA      WV_FIX
    LDY      WV_N
    DEY
    SEC
    RTS
@nox:
    LDX      WV_RX
@no:
    CLC
    RTS

; The removal's end ($EECE, in place of DEC $034D / PLA / TAX / RTS): after as_original's, the
; objects only the margins keep moved down over the original's cleared last slot, records with
; them, the last slot cleared, $0451 back; all held. Then the game's 18 cycles, less the JMP's 3.
wide_removed_end:
    HOLD_IN
    DEC      $034D
    LDA      WV_FIX
    BNE      :+
    JMP      @out
:   STY      WV_RYS
    LDA      #$00
    STA      WV_FIX
    LDA      WV_R451
    STA      $0451
    LDA      WV_RY
    STA      WV_PI
@move:
    LDA      WV_PI
    CMP      OBJ_COUNT
    BCS      @last
    SLOT_OFFSET
    TAY                             ; to slot PI from PI + 1
    CLC
    ADC      #$12
    TAX
    LDA      #$12
    STA      WV_MO
:   LDA      OBJ_STATUS,X
    STA      OBJ_STATUS,Y
    LDA      WV_ENT,X
    STA      WV_ENT,Y
    LDA      WV_DEF,X
    STA      WV_DEF,Y
    LDA      WV_MADE,X
    STA      WV_MADE,Y
    INX
    INY
    DEC      WV_MO
    BNE      :-
    INC      WV_PI
    BNE      @move
@last:
    LDA      OBJ_COUNT              ; the old last slot cleared
    SLOT_OFFSET
    TAX
    LDA      #$12
    STA      WV_MO
    LDA      #$00
:   STA      OBJ_STATUS,X
    STA      WV_ENT,X
    STA      WV_DEF,X
    STA      WV_MADE,X
    INX
    DEC      WV_MO
    BNE      :-
    LDY      WV_RYS
@out:
    CK       1                    ; per instruction (CK 1, CW 2, CR 4, CR 2, CR 6)
    CW       2
    CR       4
    CR       2
    CR       6
    PLA
    TAX
    RTS

; Kept mode, at the loop's end (held): the object the game removed past its far band this frame
; (WV_KOBJ) back in a new last slot, asleep, only the margins keeping it; its entry alive again.
; The loop over, it takes no iteration of the original's. Keeps Y.
keep_back:
    LDA      WV_KF
    BNE      :+
    RTS
:   STY      WV_RYS
    LDA      #$00
    STA      WV_KF
    LDA      OBJ_COUNT
    SLOT_OFFSET
    STA      WV_RX
    TAX
    LDY      #$00
:   LDA      WV_KOBJ,Y
    STA      OBJ_STATUS,X
    INX
    INY
    CPY      #$12
    BCC      :-
    LDX      WV_RX
    LDA      OBJ_STATUS,X           ; hidden, its removal's mark off
    AND      #$7F
    STA      OBJ_STATUS,X
    LDA      OBJ_FLAGS,X
    AND      #$BF
    STA      OBJ_FLAGS,X
    LDA      WV_KOBJ + $12
    ORA      #$80
    STA      WV_ENT,X
    LDA      #$20
    STA      WV_DEF,X
    LDA      #$01
    STA      WV_MADE,X
    LDA      WV_KOBJ + $12          ; its entry alive again (the game's, made again by drop_kept's
    AND      #$7F                   ; removal of this one when the list makes it)
    BEQ      :+
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      #$01
    STA      WV_ALIVE,Y
:   INC      OBJ_COUNT
    LDA      WV_HMODE
    ORA      #$01
    STA      WV_HMODE
    LDY      WV_RYS
    RTS
; Before the game's removal of object X ($EE96): when its last slot holds an object only the
; margins keep and an object of the original's lies past X, the last of those takes the last slot
; (swapped, records with it), so that the game moves into the hole the object the original moves.
; Keeps X.
last_original:
    STX      WV_PI
    LDA      OBJ_COUNT
    SEC
    SBC      #$01
    SLOT_OFFSET
    STA      WV_PK                  ; the last slot
    CMP      WV_PI
    BEQ      @out                   ; X itself the last: no move
    TAX
    JSR      margin_only
    BCC      @out
@find:
    TXA
    SEC
    SBC      #$12
    BCC      @out
    TAX
    CPX      WV_PI
    BEQ      @out
    BCC      @out
    JSR      margin_only
    BCS      @find
    LDY      WV_PK                  ; X the original's last: swap with the last slot
    LDA      #$12
    STA      WV_MO
:   LDA      OBJ_STATUS,X
    PHA
    LDA      OBJ_STATUS,Y
    STA      OBJ_STATUS,X
    PLA
    STA      OBJ_STATUS,Y
    LDA      WV_ENT,X
    PHA
    LDA      WV_ENT,Y
    STA      WV_ENT,X
    PLA
    STA      WV_ENT,Y
    LDA      WV_DEF,X
    PHA
    LDA      WV_DEF,Y
    STA      WV_DEF,X
    PLA
    STA      WV_DEF,Y
    LDA      WV_MADE,X
    PHA
    LDA      WV_MADE,Y
    STA      WV_MADE,X
    PLA
    STA      WV_MADE,Y
    INX
    INY
    DEC      WV_MO
    BNE      :-
@out:
    LDX      WV_PI
    RTS

; A sprite at WV_SPXH:WV_SPX, WV_SY, tile WV_A, attributes WV_B: on the second page when wholly in
; a margin. Keeps X and Y.
margin_sprite:
    LDA      WV_EXFULL
    BNE      @out
    LDA      WV_SPXH
    BEQ      @out
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_SPX                 ; left: from 256 - OM to -8
    CMP      WV_OMLEFT
    BCC      @out
    CMP      #$F9
    BCS      @out
    BCC      @in
@right:
    LDA      WV_SPX                 ; right: from 256 to 256 + OM - 8
    CLC
    ADC      #$08
    BCS      @out
    CMP      WV_OM
    BEQ      @in
    BCS      @out
@in:
    STY      WV_Y
    LDY      WV_EXN
    LDA      WV_SY
    STA      EXTRA_OAM,Y
    LDA      WV_A
    STA      EXTRA_OAM + 1,Y
    LDA      WV_B
    STA      EXTRA_OAM + 2,Y
    LDA      WV_SPX
    STA      EXTRA_OAM + 3,Y
    LDA      WV_SPXH
    STA      EXTRA_HI,Y
    LDA      WV_TINT
    STA      EXTRA_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_EXN
    BNE      :+
    INC      WV_EXFULL
:   LDY      WV_Y
@out:
    RTS

; ---------------------------------------------------------------------------------------------
; Awake enemies in the margins (margin_freeze off).
;
; The game's handlers move and test only the objects it shows: a hidden one (b7 clear, the 4
; columns past an edge in the original) mostly stands still. In a margin, with margin_freeze off,
; an object acts as on the screen:
;  * at the end of a frame (next_frame) each hidden object whose true x is in a margin is marked
;    (WV_DEF b4; the asleep b5), for the next frame's objects' loop;
;  * there, at its own place in the loop (wide_handler, bank 5 $8083, run_inloop), when the
;    original keeps it (its column within 4 of the screen's), its handler first runs as the
;    original runs it, on the game's time, what that path writes put back after; then, held, it
;    runs as on the screen, with the loop's throttle as it is ($E8, $E9, $0451: it takes a turn
;    only where its handler asks for one), under a camera moved so that the object stands inside
;    the screen on its side (FAKE_RIGHT's note; at the wide view's edge, the screen's edge: there
;    the walkers turn back, $F688), so that every screen x test of the game reads it as at its
;    true place in the wide view. The camera is the game's own (screen $033D, pixel $29, the bands
;    $044D-$0450 worked out for it as $E8EC does), so the game itself puts it there ($F6F9), and
;    makes its shots and children at their true place ($E64B, from the camera); the player's
;    screen x as seen from that camera ($0303, his touch box $0442, his attack box $0444, his
;    shots $0446-$044C) is his true one less the move, held to 0-255 (past it, he is more than a
;    screen away: the distances $F42C, $BCAB, $BD25 and the touches $EED4, $EF9B, $F0C5 come out
;    as from the true place); the player's x is put back with any push the handler gave it (kind
;    $28, $9015);
;  * the objects only the margins keep (margin_only: made by the hack or by those runs, or past
;    the original's far bands) are held through all of their iterations of the objects' loop and
;    of the sprites' build (wide_iter, wide_spr): they cost the original nothing;
;  * the terrain it probes (queued at the moved camera's screen x, read by the game in the
;    nametable at the next vblank) is answered from the map at the true place (mark_probes,
;    probes_pass), written over the vblank's reads before the next handlers (apply_probes);
;  * its handler done, the camera is put back and the object hidden again (the game's sprites
;    never show it, the margins' pass draws it), or put on the screen by $F6F9 when it walked in;
;    what it made the same (marked WV_MADE); the loop's own end follows ($8086-$80E7: past the far
;    band it leaves); what it made runs the same frame, later in the loop.

; C set when the object X is hidden with its true x in a margin, in an area across: margin_freeze
; off, OM not 0. Sets WV_TXH:WV_TXL. Keeps X and Y.
defer_test:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @no
    LDA      WV_OM
    BEQ      @no
    LDA      AXIS
    BMI      @no
    LDA      OBJ_STATUS,X
    BEQ      @no
    BMI      @no
    JSR      true_sx
    JMP      in_margin
@no:
    CLC
    RTS

; WV_TXH:WV_TXL = the object X's true screen x: its world x (the screen in the low nibble of
; $0355) less the objects' camera ($033D, $29). Keeps X and Y.
true_sx:
    LDA      OBJ_WX,X
    SEC
    SBC      SCROLL_X
    STA      WV_TXL
    LDA      OBJ_WSCREEN,X
    AND      #$0F
    SBC      SCREEN
    STA      WV_TXH
    RTS

; C set when WV_TXH:WV_TXL is in a margin: [-OM, 0) or [256, 256 + OM).
in_margin:
    LDA      WV_TXH
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      WV_TXL
    CMP      WV_OM
    BCS      @no
    SEC
    RTS
@left:
    LDA      WV_TXL
    CMP      WV_OMLEFT
    RTS                             ; C set from 256 - OM up
@no:
    CLC
    RTS

; The column of object X (A): screen x 16 + x / 16. Keeps X and Y.
object_column:
    LDA      OBJ_WSCREEN,X
    ASL
    ASL
    ASL
    ASL
    STA      WV_DTMP
    LDA      OBJ_WX,X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_DTMP
    RTS

; After the split (bank 6 mapped, X and Y kept by the caller): the handlers left by the objects'
; loop, in its order from the frame's first object (the one after $E9 as the loop began), then
; what they and their children made (WV_DEF b6). Bank 5 mapped through the game's far call.
run_moved:
    LDY      #FAKE_RIGHT            ; inside the screen on its side (FAKE_RIGHT's note), but where the
    LDA      WV_TXH                 ; wide view's edge is near: there the screen's edge, as far
    BPL      :+
    LDA      WV_TXL                 ; left: x + OM (from 0 at the wide edge) when below FAKE_LEFT
    SEC
    SBC      WV_OMLEFT
    CMP      #FAKE_LEFT
    BCS      @leftin
    TAY
    BCC      @fake
@leftin:
    LDY      #FAKE_LEFT
    BNE      @fake
:   LDA      WV_TXL                 ; right: x - OM (to 255 at the wide edge) when above FAKE_RIGHT
    CLC
    ADC      WV_OMLEFT
    CMP      #FAKE_RIGHT
    BCC      @fake
    TAY
@fake:
    STY      WV_FAKEX
    LDA      WV_TXL                 ; the camera's move: the true x less that
    SEC
    SBC      WV_FAKEX
    STA      WV_DL
    LDA      WV_TXH
    SBC      #$00
    STA      WV_DH
    STX      WV_X2
    LDA      SCROLL_X               ; the game's camera and bands kept
    STA      WV_CAM
    LDA      SCREEN
    STA      WV_CAM + 1
    LDX      #$03
:   LDA      $044D,X
    STA      WV_CAM + 2,X
    DEX
    BPL      :-
    LDA      SCROLL_X               ; the moved camera
    CLC
    ADC      WV_DL
    STA      SCROLL_X
    LDA      SCREEN
    ADC      WV_DH
    STA      SCREEN
    JSR      moved_bands
    LDA      $0303                  ; the player's x as seen from it: $0303, then $0442-$044C by 2
    STA      WV_PX
    JSR      seen_x
    STA      $0303
    STA      WV_PX + 1
    LDX      #$0A
:   LDA      $0442,X
    STA      WV_PXS,X
    JSR      seen_x
    STA      $0442,X
    DEX
    DEX
    BPL      :-
    P1       shots_moved_in         ; Bang's attacks as seen from it, those of the margins too
    LDA      OBJ_COUNT
    STA      WV_C0
    LDX      WV_X2
    JSR      PUT_IN_BAND            ; shown there by the game
    LDA      $034F
    STA      WV_P0
    LDX      WV_X2
    JSR      $8174
    LDX      WV_X2
    JSR      mark_probes
    LDA      $0303                  ; the player's x back, with the handler's push
    SEC
    SBC      WV_PX + 1
    CLC
    ADC      WV_PX
    STA      $0303
    LDX      #$0A
:   LDA      WV_PXS,X
    STA      $0442,X
    DEX
    DEX
    BPL      :-
    P1       shots_moved_out
    LDA      WV_CAM                 ; the camera and its bands back
    STA      SCROLL_X
    LDA      WV_CAM + 1
    STA      SCREEN
    LDX      #$03
:   LDA      WV_CAM + 2,X
    STA      $044D,X
    DEX
    BPL      :-
    LDX      WV_X2
    JMP      settle_made

; A = the screen x at A as seen from the moved camera: A less the move (WV_DH:WV_DL), held to
; 0-255. Keeps X and Y.
seen_x:
    SEC
    SBC      WV_DL
    STA      WV_DTMP
    LDA      #$00
    SBC      WV_DH
    BEQ      @in
    BMI      @low
    LDA      #$FF
    RTS
@low:
    LDA      #$00
    RTS
@in:
    LDA      WV_DTMP
    RTS

; The bands of the moved camera, as $E8EC works them out for an area across ($044E its column,
; $044D 4 before, $044F 16 after, $0450 4 more, at most the area's end).
moved_bands:
    LDA      $033E
    CLC
    ADC      #$01
    ASL
    ASL
    ASL
    ASL
    STA      WV_DTMP + 1
    LDA      SCREEN
    BNE      :+
    LDA      #$10
    BNE      :++
:   AND      #$0F
    ASL
    ASL
    ASL
    ASL
    STA      WV_DTMP
    LDA      SCROLL_X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_DTMP
:   STA      $044E
    SEC
    SBC      #$04
    BCS      :+
    LDA      #$00
:   STA      $044D
    LDA      $044E
    CLC
    ADC      #$10
    STA      $044F
    ADC      #$04
    CMP      WV_DTMP + 1
    BCC      :+
    LDA      WV_DTMP + 1
:   STA      $0450
    RTS

; The object X after its handler (the game's camera back): on the screen ($044E-$044F) put there
; by $F6F9, else hidden as $F7A3 leaves it; the same for what it made (the slots from WV_C0 on,
; marked to run this frame, WV_DEF b6). Keeps X.
settle_made:
    STX      WV_X2
    JSR      settle_one
    LDA      WV_C0
    STA      WV_IDXC
@made:
    LDA      WV_IDXC
    CMP      OBJ_COUNT
    BCS      @done
    SLOT_OFFSET
    TAX
    JSR      settle_one
    LDA      #$01                   ; made by a run the original has not: none of its objects
    STA      WV_MADE,X
    INC      WV_IDXC
    BNE      @made
@done:
    LDA      OBJ_COUNT
    STA      WV_C0
    LDX      WV_X2
    RTS
settle_one:
    LDA      OBJ_STATUS,X
    BEQ      @out
    JSR      object_column
    CMP      $044E
    BCC      @hide
    CMP      $044F
    BEQ      @shown
    BCS      @hide
@shown:
    JMP      PUT_IN_BAND
@hide:
    LDA      OBJ_STATUS,X
    AND      #$7F
    STA      OBJ_STATUS,X
    LDA      #$00
    STA      OBJ_SY,X
    STA      OBJ_SX,X
    STA      $0361,X
@out:
    RTS

; The probes the handler queued (its $034F from WV_P0): from the moved camera, its move and the
; object's x there kept (WV_PXH:WV_PXL = the true x of that screen x WV_PF). Keeps X.
mark_probes:
    LDY      WV_P0
@one:
    CPY      $034F
    BCS      @out
    TYA
    CLC
    ADC      #$0D
    CMP      #PROBES
    BCS      @out
    STY      WV_DTMP
    TAY
    LDA      WV_FAKEX
    STA      WV_PF,Y
    CLC
    ADC      WV_DL
    STA      WV_PXL,Y
    LDA      #$00
    ADC      WV_DH
    STA      WV_PXH,Y
    LDA      #$80
    STA      WV_PM,Y
    STA      WV_PMANY
    LDY      WV_DTMP
    INY
    BNE      @one
@out:
    RTS

; Before the first margin handler of a frame (wide_handler): the answers of the last frame's margins' probes
; written where the vblank put the nametable's ($0496 + k). Keeps X.
apply_probes:
    LDA      WV_APPLY
    BEQ      @out
    LDA      #$00
    STA      WV_APPLY
    LDY      #PROBES - 1
@one:
    LDA      WV_PM,Y
    BPL      @next
    LDA      WV_PRES,Y
    STA      $0496,Y
    LDA      #$00
    STA      WV_PM,Y
@next:
    DEY
    BPL      @one
@out:
    RTS

; The end of the frame (after the margins' pass): the objects the next frame's loop leaves for
; run_inloop (b4: hidden in a margin, margin_freeze off) and the asleep ones (b7, WV_ENT b7);
; WV_HMODE when any. The next loop's first object: the one after $E9.
next_frame:
    LDA      WIDE_OPTIONS           ; margin_freeze and its slotless on: nothing waits nor sleeps
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      :+
    JMP      next_frame_narrow
:   LDA      #$01
    STA      WV_DIRTY
    LDA      #$00
    STA      WV_HMODE
    LDA      OBJ_COUNT
    STA      WV_IDXC
@slot:
    DEC      WV_IDXC
    BMI      @done
    LDA      WV_IDXC
    SLOT_OFFSET
    TAX
    LDA      WV_ENT,X               ; b5 asleep
    AND      #$80
    LSR
    LSR
    STA      WV_DTMP + 2
    JSR      defer_test             ; b4 waiting in a margin
    LDA      #$00
    BCC      :+
    LDA      #$10
:   ORA      WV_DTMP + 2
    STA      WV_DEF,X
    ORA      WV_HMODE
    STA      WV_HMODE
    JMP      @slot
@done:
    LDA      WIDE_OPTIONS           ; awake (margin_freeze off): every handler looked at, an object
    AND      #OPT_FREEZE            ; may walk into a margin on any frame
    BNE      :+
    LDA      #$80
    ORA      WV_HMODE
    STA      WV_HMODE
:   LDA      WV_APPLY               ; the margins' probes answered before the first handler
    ORA      WV_HMODE
    STA      WV_HMODE
    LDA      $E9
    CLC
    ADC      #1
    STA      WV_START
    RTS

; With OM 0 or an area up and down: nothing waits, nothing is asleep.
next_frame_narrow:
    LDA      WV_APPLY
    STA      WV_HMODE
    LDA      WV_DIRTY
    BEQ      @start
    LDA      #$00
    STA      WV_DIRTY
    LDX      #$B3
:   STA      WV_DEF,X
    DEX
    BNE      :-
    STA      WV_DEF
@start:
    LDA      $E9
    CLC
    ADC      #1
    STA      WV_START
    RTS

; The margins' probes answered from the map (as the decoder: wide_decode/clashatdemonhead.rs):
; three passes, bank 1 (the screen, its strip and block), bank 0 (the metatile), bank 1 (its tile
; and the room's event patch).
probes_pass:
    LDA      WV_PMANY               ; none queued from a margin this frame
    BNE      @some
    RTS
@some:
    LDA      #$00
    STA      WV_PMANY
    LDA      $00
    STA      WV_ZP
    LDA      $01
    STA      WV_ZP + 1
    JSR      $E5BA                  ; bank 1
    JSR      probes_blocks
    JSR      $E614
    JSR      $E5B5                  ; bank 0
    JSR      probes_metatiles
    JSR      $E614
    JSR      $E5BA                  ; bank 1
    JSR      probes_tiles
    JSR      $E614
    LDA      WV_ZP
    STA      $00
    LDA      WV_ZP + 1
    STA      $01
    LDA      #$01
    STA      WV_APPLY
    RTS

; Pass 1 (bank 1): per probe its world column (the data frame: screen $033D - 1, pixel $29), row
; ($9350's: y + $2A, 240 lines), screen and 16-pixel column; the block of its strip.
probes_blocks:
    LDY      #PROBES - 1
@one:
    LDA      WV_PM,Y
    BMI      :+
    JMP      @next
:   LDA      $047B,Y                ; its x less the shown one, signed, plus the true one
    SEC
    SBC      WV_PF,Y
    STA      WV_DTMP
    LDA      #$00
    BIT      WV_DTMP
    BPL      :+
    LDA      #$FF
:   STA      WV_DTMP + 1
    LDA      WV_DTMP
    CLC
    ADC      WV_PXL,Y
    STA      WV_DTMP
    LDA      WV_DTMP + 1
    ADC      WV_PXH,Y
    STA      WV_DTMP + 1
    LDA      WV_DTMP                ; + the data camera: ($033D - 1) x 256 + $29
    CLC
    ADC      SCROLL_X
    STA      WV_DTMP
    LDA      WV_DTMP + 1
    ADC      SCREEN
    SEC
    SBC      #$01
    BMI      @none1                 ; before the area
    CMP      $033E              ; the area's data screens: 0 to $033E - 1 ($033E is the count)
    BCC      :+
@none1:
    JMP      @none                  ; past it
:   STA      WV_DTMP + 1            ; the data screen
    LDA      $0460,Y                ; the row, as $9350
    CLC
    ADC      SCROLL_Y
    BCS      @carry
    CMP      #$F0
    BCC      @row
    SBC      #$F0
    JMP      @row
@carry:
    CLC
    ADC      #$10
@row:
    LSR
    LSR
    LSR
    CMP      #30
    BCS      @none1
    STA      WV_PXL,Y               ; the tile row
    LSR                             ; corner: row's low bit x 2 + the column's low bit
    LDA      #$00
    ROL
    ASL
    STA      WV_DTMP + 2
    LDA      WV_DTMP
    AND      #$08
    BEQ      :+
    INC      WV_DTMP + 2
:   LDA      WV_DTMP + 2
    ASL
    ASL
    ASL
    STA      WV_DTMP + 2            ; b3-4
    LDA      WV_DTMP                ; the 16-pixel column in the screen
    LSR
    LSR
    LSR
    LSR
    STA      WV_DTMP + 3
    LDA      WV_DTMP + 1
    ASL
    ASL
    ASL
    ASL
    ORA      WV_DTMP + 3
    STA      WV_PC,Y
    STY      WV_Y
    LDA      $3A                    ; the screen's id: ($3A) + screen
    STA      $00
    LDA      $3B
    STA      $01
    LDY      WV_DTMP + 1
    LDA      ($00),Y
    STA      $00                    ; its record: $95DF + 4 id (+ 2 for columns 8-15)
    LDA      #$00
    ASL      $00
    ROL
    ASL      $00
    ROL
    STA      $01
    LDA      $00
    CLC
    ADC      #<RECORDS
    STA      $00
    LDA      $01
    ADC      #>RECORDS
    STA      $01
    LDY      #$00
    LDA      WV_DTMP + 3
    CMP      #$08
    BCC      :+
    LDY      #$02
:   LDX      WV_Y
    LDA      WV_PXL,X               ; the metatile row: the upper strip's 1-7 for rows 0-13
    LSR
    CMP      #$07
    BCS      :+
    ADC      #$01
    BNE      :++
:   SBC      #$07
    INY
:   ORA      WV_DTMP + 2
    ORA      #$80
    STA      WV_PM,X
    LDA      ($00),Y                ; the strip
    STA      $00                    ; its block: ($40) + 8 strip + (column & 7)
    LDA      #$00
    ASL      $00
    ROL
    ASL      $00
    ROL
    ASL      $00
    ROL
    STA      $01
    LDA      WV_DTMP + 3
    AND      #$07
    ORA      $00
    CLC
    ADC      $40
    STA      $00
    LDA      $01
    ADC      $41
    STA      $01
    LDY      #$00
    LDA      ($00),Y
    LDY      WV_Y
    STA      WV_PRES,Y
    JMP      @next
@none:
    LDA      #$C0                   ; no map there: blank
    STA      WV_PM,Y
    LDA      #$00
    STA      WV_PRES,Y
@next:
    DEY
    BMI      :+
    JMP      @one
:   RTS

; Pass 2 (bank 0): the metatile, ($4A) + 8 block + its row.
probes_metatiles:
    LDY      #PROBES - 1
@one:
    LDA      WV_PM,Y
    BPL      @next
    AND      #$40
    BNE      @next
    STY      WV_Y
    LDA      WV_PRES,Y
    STA      $00
    LDA      #$00
    ASL      $00
    ROL
    ASL      $00
    ROL
    ASL      $00
    ROL
    STA      $01
    LDA      WV_PM,Y
    AND      #$07
    ORA      $00
    CLC
    ADC      $4A
    STA      $00
    LDA      $01
    ADC      $4B
    STA      $01
    LDY      #$00
    LDA      ($00),Y
    LDY      WV_Y
    STA      WV_PRES,Y
@next:
    DEY
    BPL      @one
    RTS

; Pass 3 (bank 1): the tile, ($42) + 4 (metatile & $3F) + its corner; the room's event patch.
probes_tiles:
    LDY      #PROBES - 1
@one:
    LDA      WV_PM,Y
    BPL      @next
    AND      #$40
    BNE      @next
    STY      WV_Y
    LDA      WV_PRES,Y
    AND      #$3F
    STA      $00
    LDA      #$00
    ASL      $00
    ROL
    ASL      $00
    ROL
    STA      $01
    LDA      WV_PM,Y
    LSR
    LSR
    LSR
    AND      #$03
    ORA      $00
    CLC
    ADC      $42
    STA      $00
    LDA      $01
    ADC      $43
    STA      $01
    LDY      #$00
    LDA      ($00),Y
    LDY      WV_Y
    STA      WV_PRES,Y
    JSR      event_tile
@next:
    DEY
    BPL      @one
    RTS

; The tile the room's event puts at probe Y ($8F1D's patches, bank 1 $8FB2-$8FEC, as the
; decoder's event_tile): WV_PRES,Y replaced. Keeps Y.
event_tile:
    LDX      #$08
:   LDA      PATCH_ROOMS,X
    CMP      $0321
    BEQ      @room
    DEX
    BPL      :-
    RTS
@room:
    LDA      WV_PC,Y                ; its data screen
    LSR
    LSR
    LSR
    LSR
    CMP      PATCH_SCREENS,X
    BNE      @out
    CPX      #$08
    BNE      @bits
    LDA      $0591
    BEQ      @out
    LDX      #$07
    BNE      @range
@bits:
    STX      WV_DTMP
    LDA      $057A
:   DEX
    BMI      :+
    LSR
    JMP      :-
:   LDX      WV_DTMP
    AND      #$01
    BEQ      @out
    CPX      #$07
    BNE      @range
    LDA      WV_PC,Y                ; entry 7 ($8F82): columns 2-3 in rows 0-3, column 3 in 18-21
    AND      #$0F
    STA      WV_DTMP
    LDA      WV_PXL,Y
    CMP      #$04
    BCS      :+
    LDA      WV_DTMP
    CMP      #$02
    BCC      @out
    CMP      #$04
    BCS      @out
    BCC      @cover
:   CMP      #18
    BCC      @out
    CMP      #22
    BCS      @out
    LDA      WV_DTMP
    CMP      #$03
    BNE      @out
@cover:
    LDA      #$7C
    STA      WV_PRES,Y
@out:
    RTS
@range:
    LDA      WV_PC,Y                ; first <= column < end
    AND      #$0F
    CMP      PATCH_FIRST,X
    BCC      @out
    CMP      PATCH_END,X
    BCS      @out
    LDA      WV_PXL,Y               ; row0 <= row < row0 + count
    SEC
    SBC      PATCH_ROW,X
    BCC      @out
    CMP      PATCH_COUNT,X
    BCS      @out
    LDA      PATCH_TILE,X
    STA      WV_PRES,Y
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components: their code runs only while their option is on).

; No slowdown: the NMI's OAM address write ($FF09, in place of LDA #$00 / STA $2003): nearly a
; frame more of CPU time (overclock 255), then the game's write.
wide_clock:
    HOLD_IN
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$00
    STA      $2003
    RTS

; Smooth scrolling: the play loop's end (bank 6 $B9D1, in place of JMP $B69F, its wait for the
; NMI): the frame's logic done, the scroll the next vblank writes ($BAFB: $29, $2A) is the next
; picture's. Across: the camera's world x (data screen $033D - 1, pixel $29); y: $2A, the
; playfield above the status bar (line 208). Up and down: y, screen $033D of 240 lines.
wide_smooth:
    HOLD_IN
    CR       0                      ; the patch's JSR (JMP) is the game's own
    LDA      AXIS
    BMI      @vertical
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      SCREEN
    SEC
    SBC      #$01
    STA      REPORT + 2
    LDA      SCROLL_Y
    STA      REPORT + 4
    LDA      #$00
    STA      REPORT + 5
    BEQ      @report
@vertical:
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      #$00
    STA      REPORT + 2
    LDA      SCREEN                 ; y = 240 x the screen + $2A = 256 x it - 16 x it + $2A
    ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      SCROLL_Y
    SEC
    SBC      WV_A
    STA      REPORT + 4
    LDA      SCREEN
    SBC      #$00
    STA      REPORT + 5
@report:
    LDA      #208                   ; the status bar's first line
    STA      REPORT + 7
    LDA      #$15                   ; x, y and the playfield's bottom
    STA      REPORT
    JMP      PLAY_LOOP

; Level select, on the game's own route map (bank 2): at a new game (mode 0, Start goes) and at
; each route's end (mode 1, B cycles the roads, A goes), Select and Up give the next route, Down
; the one before, Right / Left ten routes on, all 42 (1-42, the map's own BCD number $05B8, drawn
; by its own $99C0). Presses only ($28, the game's new buttons). Mode 1 enters the number shown
; through the game's own code ($99AE: $0342 = number - 1); a new game enters route $10 (bank 3
; $AE52, LDA #0 / STA $10), the number - 1 once the player changed it.
wide_pick0:
    HOLD_IN
    CR       0                    ; per instruction (CR 0, CR 2)
    CR       2
    JSR      pick
    LDA      $28
    AND      #$08
    JMP      PICK0_RET

wide_pick1:
    HOLD_IN
    CR       0                    ; per instruction (CR 0, CR 2)
    CR       2
    JSR      pick
    LDA      $28
    AND      #$03
    JMP      PICK1_RET

pick:
    LDA      $28
    LDX      #1
    AND      #(PAD_SELECT | $10)
    BNE      @step
    LDA      $28
    LDX      #$FF
    AND      #$20
    BNE      @step
    LDA      $28
    LDX      #10
    AND      #$80
    BNE      @step
    LDA      $28
    LDX      #$F6                   ; -10
    AND      #$40
    BNE      @step
    RTS
@step:
    STX      WV_STEP
    LDA      $05B8                  ; BCD to 0-41
    LSR
    LSR
    LSR
    LSR
    TAX
    LDA      $05B8
    AND      #$0F
:   DEX
    BMI      :+
    CLC
    ADC      #10
    BNE      :-
:   SEC
    SBC      #1
    BPL      :+                     ; 0 (a new game's map, before its first number): route 1
    LDA      #$00
:   CLC
    ADC      WV_STEP
    BPL      :+
    CLC
    ADC      #42
:   CMP      #42
    BCC      :+
    SBC      #42
    BCS      :-                     ; up to 10 past: once is enough, again keeps it in range
:   CLC
    ADC      #1                     ; 1-42 to BCD
    LDX      #0
:   CMP      #10
    BCC      :+
    SBC      #10
    INX
    BNE      :-
:   STA      WV_STEP + 1
    TXA
    ASL
    ASL
    ASL
    ASL
    ORA      WV_STEP + 1
    STA      $05B8
    LDA      #1
    STA      WV_PICKED
    JMP      MAP_NUMBER

; A new game's first route (bank 3 $AE52, in place of LDA #0 / STA $10): the one picked on the map.
wide_start_route:
    HOLD_IN
    DEBT     3                      ; JSR 6 and NOP 2 for the game's 5
    LDA      #0
    LDX      WV_PICKED
    BEQ      @set
    STA      WV_PICKED
    LDA      $05B8
    LSR
    LSR
    LSR
    LSR
    TAX
    LDA      $05B8
    AND      #$0F
:   DEX
    BMI      :+
    CLC
    ADC      #10
    BNE      :-
:   SEC
    SBC      #1
@set:
    STA      $10
    RTS

wide_end:

; =============================================================================================
; The zone's page 1 ($500B = $81, its code at $2800-$3FFF): Bang's attacks into the margins
; (bang_attacks_4_3 off, an area across, a margin of 16 or more).
;
; The weapons keep their sprites at $04F6 (4 records of 4 bytes, OAM format: y, tile, flags, x),
; moved in screen pixels by bank 6 and removed at the screen's edge (8-bit x >= $F8, or < 8 for
; the bar going left); the hit points ($0445 + 2k: y, x; worked out by $E855 from the records,
; +4 each, the beam's from its first) are compared by the objects' handlers with their boxes
; ($EF9B, $F055) in screen pixels. The hack follows each record's x on 16 bits (true_x: its last
; x and the 8-bit move since, WS_HI the high byte), lets the weapons' tests see the wide view's
; edge (the records go on in the margins, removed past -OM or 256 + OM - 8), draws the records of
; a margin with their high byte (the console's page: WIDE_SPRHI, before the player's sprites are
; laid out at bank 6 $90C8), answers their terrain probes from the map ($0496 + $0A to $0D, the
; gun's and the arc's, as the margins' objects' are: probes_pass; a breakable block's $30 a wall
; there, its tile being written only to the screen's nametable), sets their hit points aside for
; the screen's objects (y $FC: no box reaches it) and gives them, with every record's x, to each
; awake object of the margins as its moved camera sees them (run_moved). With the option on, or
; margin 0, every test is the game's own on its own cycles.

.segment "PAGE1"
.org $2800

; WS_ON (and A, Z clear) when the attacks reach the margins this frame; WS_OM, WS_OMN8, WS_OML.
ws_active:
    LDA      AXIS
    BMI      @off
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @off
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F0
    BEQ      @off
    STA      WS_OM
    SEC
    SBC      #$08
    STA      WS_OMN8
    LDA      WS_OM
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WS_OML
    LDA      #$01
    STA      WS_ON
    RTS
@off:
    LDA      #$00
    STA      WS_ON
    RTS

; Record X (0-3) now at the 8-bit x A: its x on 16 bits (WS_TH:WS_TL), from its last one and the
; signed move since (a record not followed yet starts on the screen); kept as its last. Keeps X, Y.
true_x:
    STA      WS_TL
    LDA      WS_LIVE,X
    BNE      @live
    LDA      #$00
    BEQ      @set
@live:
    LDA      WS_TL
    SEC
    SBC      WS_LX,X
    STA      WS_T1
    CLC                             ; a move of more than 32 pixels: the record taken anew (the
    ADC      #$20                   ; game's death and its scenes reuse the records), on the screen
    CMP      #$41
    LDA      #$00
    BCS      @set
    BIT      WS_T1
    BPL      :+
    LDA      #$FF
:   STA      WS_T2
    LDA      WS_LX,X
    CLC
    ADC      WS_T1
    LDA      WS_HI,X
    ADC      WS_T2
@set:
    STA      WS_TH
    STA      WS_HI,X
    LDA      WS_TL
    STA      WS_LX,X
    LDA      #$01
    STA      WS_LIVE,X
    RTS

; C set when the x WS_TH:WS_TL is out of the wide view: below -OM, or at 256 + OM - 8 or past.
out_of_view:
    LDA      WS_TH
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WS_TL
    CMP      WS_OML
    BCC      @out
@in:
    CLC
    RTS
@right:
    LDA      WS_TL
    CMP      WS_OMN8
    RTS
@out:
    SEC
    RTS

; Record X no longer followed; kill_all: the four.
kill_k:
    LDA      #$00
    STA      WS_LIVE,X
    STA      WS_HI,X
    RTS
kill_all:
    LDX      #$03
:   JSR      kill_k
    DEX
    BPL      :-
    RTS

; A test of the screen's right edge, record X at the x A (CMP #$F8 / BCS removes): C set to remove.
; The game's own test while the attacks stay in 4:3, else past the wide view.
edge_test:
    PHA
    JSR      ws_active
    BNE      @wide
    PLA
    CMP      #$F8
    RTS
@wide:
    PLA
    JSR      true_x
    JMP      out_of_view

.macro SETRET addr
    LDA      #<addr
    STA      WS_RET
    LDA      #>addr
    STA      WS_RET + 1
.endmacro

; The gun (bank 6 $897B, in place of STA $04F9,Y / CMP #$F8 / BCS $898F; A the shot's new x, Y
; its record x 4): the store, then the test, per instruction (the JMP the store's first 3 cycles).
b_t0:
    LDA      WS_A
    STA      $04F9,Y
    JSR      ck_1                   ; STA abs,Y: its dummy read, then its write
    JSR      cw_1
    JSR      cr_2                   ; CMP #$F8
    STX      WS_X
    STY      WS_Y
    TYA
    LSR
    LSR
    TAX
    LDA      WS_A
    JSR      edge_test
    BCS      @gone
    JSR      cr_2                   ; BCS not taken
    SETRET   T0_KEEP
    JMP      t_back_c0
@gone:
    JSR      kill_k
    JSR      cr_3                   ; BCS taken
    SETRET   T0_GONE
    JMP      t_back
; The arc (bank 6 $8CA6, the same instructions; on to $8CAD or $8C92).
b_t2:
    LDA      WS_A
    STA      $04F9,Y
    JSR      ck_1
    JSR      cw_1
    JSR      cr_2
    STX      WS_X
    STY      WS_Y
    TYA
    LSR
    LSR
    TAX
    LDA      WS_A
    JSR      edge_test
    BCS      @gone
    JSR      cr_2
    SETRET   T2_KEEP
    JMP      t_back_c0
@gone:
    JSR      kill_k
    JSR      cr_3
    SETRET   T2_GONE
    JMP      t_back
; The ways back into the game: X and Y the game's, A from WS_A; carry clear, or as it is.
t_back_c0:
    LDX      WS_X
    LDY      WS_Y
    CLC
    JMP      p1_exit
t_back:
    LDX      WS_X
    LDY      WS_Y
    JMP      p1_exit

; The beam (bank 6 $8DCB, in place of JSR $8E02 / CMP #$F8 / BCC $8DDD; A the beam's new x, Y 3):
; $8E02's three stores of the x (records 1-3) done here on its cycles (the JMP the JSR's first 3,
; its pushes, its last read, three STA abs,Y, the RTS), its return address left on the stack as
; the JSR leaves it; then the test. The four records share the x: followed as the first.
b_t3:
    LDA      #$82                   ; the JSR's two pushes, its last read
    STA      WIDE_GOON
    JSR      cr_1
    LDA      WS_A
    STA      $04FA,Y
    STA      $04FE,Y
    STA      $0502,Y
    JSR      ck_4                   ; STA abs,Y three times
    JSR      cw_1
    JSR      ck_4
    JSR      cw_1
    JSR      ck_4
    JSR      cw_1
    JSR      cr_6                   ; RTS
    JSR      cr_2                   ; CMP #$F8
    STX      WS_X
    STY      WS_Y
    LDX      #$00
    LDA      WS_A
    JSR      edge_test
    BCS      @gone
    LDX      #$03
:   LDA      WS_HI
    STA      WS_HI,X
    LDA      WS_LX
    STA      WS_LX,X
    LDA      WS_LIVE
    STA      WS_LIVE,X
    DEX
    BNE      :-
    JSR      cr_3                   ; BCC taken
    SETRET   T3_KEEP
    JMP      @stack
@gone:
    JSR      kill_all
    JSR      cr_2                   ; BCC not taken
    SETRET   T3_GONE
@stack:
    TSX                             ; the JSR's return address, where it pushed it
    LDA      #>T3_RETURN
    STA      $0100,X
    LDA      #<T3_RETURN
    STA      a:$00FF,X              ; (absolute: past $FF into the stack's page)
    LDX      WS_X
    LDY      WS_Y
    LDA      WS_A
    CMP      #$F8                   ; the flags of the game's CMP
    JMP      p1_exit

; The bar going right (bank 6 $907A, in place of LDA $0505 / CMP #$F8 / BCS $908A): its last
; record's x against the right edge.
b_t4r:
    JSR      cr_1                   ; LDA abs: its last read
    JSR      cr_2                   ; CMP #$F8
    STX      WS_X
    STY      WS_Y
    LDA      $0505                  ; (the fourth record is no sprite, y $F8: its place is the first
    STA      WS_A                   ; record's, followed, and their 8-bit offset, 24)
    JSR      ws_active
    BNE      @wide
    LDA      WS_A
    CMP      #$F8
    BCS      @gone
    BCC      @keep
@wide:
    LDX      #$00
    LDA      $04F9
    JSR      true_x
    LDA      WS_A
    SEC
    SBC      $04F9
    CLC
    ADC      WS_TL
    STA      WS_TL
    BCC      :+
    INC      WS_TH
:   JSR      out_of_view
    BCS      @gone
@keep:
    JSR      cr_2                   ; BCS not taken: on (an RTS)
    SETRET   T4_KEEPR
    LDA      WS_A
    CMP      #$F8
    JMP      t_back_c0
@gone:
    JSR      kill_all
    JSR      cr_3
    SETRET   T4_GONE
    JMP      t_back
; The bar going left (bank 6 $9082, in place of LDA $04F9 / CMP #8 / BCC $908A): its first
; record's x against the left edge (the game's: below 8).
b_t4l:
    JSR      cr_1
    JSR      cr_2                   ; CMP #8
    STX      WS_X
    STY      WS_Y
    LDA      $04F9
    STA      WS_A
    JSR      ws_active
    BNE      @wide
    LDA      WS_A
    CMP      #$08
    BCC      @gone
    BCS      @keep
@wide:
    LDX      #$00
    LDA      WS_A
    JSR      true_x
    JSR      out_of_view
    BCS      @gone
@keep:
    JSR      cr_2                   ; BCC not taken: on (an RTS)
    SETRET   T4_KEEPL
    LDA      WS_A
    CMP      #$08
    JMP      t_back
@gone:
    JSR      kill_all
    JSR      cr_3                   ; BCC taken
    SETRET   T4_GONE
    JMP      t_back

; The wave's reach (bank 6 $8B8E, in place of LDA $04F9,Y; then CMP $0303 / BCS and Bang's
; distance, more than $70 on the right or $60 on the left removes it): the game's instructions
; charged on the path its 8-bit values take; the decision on 16 bits in the wide view (its
; distance from Bang, and the wide view's edges).
b_t1:
    JSR      cr_1                   ; LDA abs,Y: its last read
    STX      WS_X
    STY      WS_Y
    JSR      cr_4                   ; CMP $0303
    LDA      $04F9,Y
    CMP      $0303
    BCS      @right
    JSR      cr_2                   ; BCS not taken
    JSR      cr_4                   ; LDA $0303
    JSR      cr_2                   ; SEC
    JSR      cr_4                   ; SBC $04F9,Y
    JSR      cr_2                   ; CMP #$60
    LDA      $0303
    SEC
    SBC      $04F9,Y
    STA      WS_A
    CMP      #$60
    PHP
    SETRET   T1_KEEPL
    JMP      @decide
@right:
    JSR      cr_3                   ; BCS taken
    JSR      cr_4                   ; SBC $0303
    JSR      cr_2                   ; CMP #$70
    SBC      $0303
    STA      WS_A
    CMP      #$70
    PHP
    SETRET   T1_KEEPR
@decide:
    JSR      ws_active
    BNE      @wide
    PLP                             ; the game's decision
    JMP      @branch
@wide:
    PLP
    TYA
    LSR
    LSR
    TAX
    LDA      $04F9,Y
    JSR      true_x
    JSR      out_of_view
    BCS      @branch
    LDA      WS_TL                  ; its distance from Bang on 16 bits
    SEC
    SBC      $0303
    STA      WS_T1
    LDA      WS_TH
    SBC      #$00
    BMI      @left
    BNE      @far
    LDA      WS_T1
    CMP      #$70
    JMP      @branch
@left:
    CMP      #$FF
    BNE      @far
    LDA      WS_T1                  ; -d >= $60: d <= $A0
    CMP      #$A1
    BCC      @far
    CLC
    BCC      @branch
@far:
    SEC
@branch:
    BCS      @gone
    JSR      cr_2                   ; BCS not taken: in reach (an RTS)
    JMP      t_back
@gone:
    LDX      WS_X                   ; (X the game's: kill_k takes the record)
    TYA
    LSR
    LSR
    TAX
    JSR      kill_k
    JSR      cr_3                   ; BCS taken
    SETRET   T1_GONE
    JMP      t_back

; The weapons' dispatch (bank 6 $88E5, in place of LDA $053D): the records followed, the terrain
; probes of those of a margin answered from the map (the vblank read the screen's nametable at
; their 8-bit place); then the game's load.
b_disp:
    JSR      cr_1                   ; LDA abs: its last read
    STX      WS_X
    STY      WS_Y
    JSR      track_all
    LDY      #$0A
@probe:
    LDA      WV_PM,Y
    BPL      @next
    LDA      WV_PRES,Y
    CMP      #$30                   ; a breakable block: a wall (its tile goes to the screen only)
    BNE      :+
    LDA      #$00
:   STA      $0496,Y
    LDA      #$00
    STA      WV_PM,Y
@next:
    INY
    CPY      #$0E
    BCC      @probe
    SETRET   DISPATCH_RET
    LDX      WS_X
    LDY      WS_Y
    LDA      WEAPON
    STA      WS_A
    JMP      p1_exit

; Every record followed (WS_ON), or none (a record still in a margin then removed: the game's
; tests take it as on the screen). A spark born where a shot of a margin was stopped ($8A04: the
; shot's record + 2, at its last x) takes its high byte. Keeps nothing.
track_all:
    JSR      ws_active
    BNE      @on
    LDX      #$03
@off:
    LDA      WS_HI,X
    BEQ      :+
    TXA
    ASL
    ASL
    TAY
    LDA      #$F8
    STA      $04F6,Y
:   JSR      kill_k
    DEX
    BPL      @off
    RTS
@on:
    LDX      #$03
@one:
    TXA
    ASL
    ASL
    TAY
    LDA      $04F6,Y
    CMP      #$F0
    BCC      @alive
    JSR      kill_k
    JMP      @next
@alive:
    LDA      WS_LIVE,X
    BNE      @track
    CPX      #$02
    BCC      @track
    LDA      WS_LIVE - 2,X          ; a spark: its shot followed, now gone, at its x
    BEQ      @track
    LDA      $04F6 - 8,Y
    CMP      #$F0
    BCC      @track
    LDA      $04F9,Y
    CMP      WS_LX - 2,X
    BNE      @track
    STA      WS_LX,X
    LDA      WS_HI - 2,X
    STA      WS_HI,X
    LDA      #$01
    STA      WS_LIVE,X
    BNE      @next
@track:
    LDA      $04F9,Y
    JSR      true_x
@next:
    DEX
    BPL      @one
    RTS

; After the split (from wide_after_split, an area across, OM not 0): the records followed; the
; probes of the gun's and the arc's shots in a margin marked for probes_pass (their true x: the
; record's and the probe's 8-bit offset from it; $0A + shot, the arc's lower $0C + shot); the
; high bytes of the records in a margin for the player's sprites laid out next (bank 6 $90C8,
; from $0214 + $0529: record k at OAM byte $0529 + $14 + 4k), unless the game skips them ($B9 b7).
shots_after_split:
    JSR      track_all
    LDA      WS_ON
    BEQ      @out
    LDA      WEAPON
    BEQ      @probes
    CMP      #$02
    BNE      @high
@probes:
    LDX      #$01
@shot:
    LDA      WS_LIVE,X
    BEQ      @nshot
    TXA
    CLC
    ADC      #$0A
    TAY
    JSR      mark_probe
    LDA      WEAPON
    CMP      #$02
    BNE      @nshot
    INY
    INY
    JSR      mark_probe
@nshot:
    DEX
    BPL      @shot
@high:
    LDA      $B9
    BMI      @out
    LDX      #$03
@hi:
    LDA      WS_HI,X
    BEQ      @nhi
    STA      WS_T1
    TXA
    ASL
    ASL
    CLC
    ADC      $0529
    CLC
    ADC      #$14
    TAY
    LDA      WS_T1
    STA      WIDE_SPRHI,Y
@nhi:
    DEX
    BPL      @hi
@out:
    RTS

; Probe Y of record X: its true x, the record's and the probe's signed 8-bit offset from it; in a
; margin, marked for probes_pass (WV_PF its 8-bit x, so that probes_blocks takes the true one).
mark_probe:
    LDA      $047B,Y
    SEC
    SBC      WS_LX,X
    STA      WS_T1
    LDA      #$00
    BIT      WS_T1
    BPL      :+
    LDA      #$FF
:   STA      WS_T2
    LDA      WS_LX,X
    CLC
    ADC      WS_T1
    STA      WS_TL
    LDA      WS_HI,X
    ADC      WS_T2
    BEQ      @out
    STA      WV_PXH,Y
    LDA      WS_TL
    STA      WV_PXL,Y
    LDA      $047B,Y
    STA      WV_PF,Y
    LDA      #$80
    STA      WV_PM,Y
    STA      WV_PMANY
@out:
    RTS

; The objects' loop's start (from wide_loop_start, after the game's hit points, $E7D3): the
; records followed; the hit points of the records in a margin (their x + 4 past the screen's
; edge) set aside (WS_PT, WS_PH) and their y made $FC, which no screen object's box reaches;
; the beam's (weapon 3) its first point alone (its y range $0445-$0447, x $0446; $F055 skips a
; $0445 of $F0 or more).
shots_loop_start:
    JSR      track_all
    LDX      #$03
    LDA      #$00
:   STA      WS_PH,X
    DEX
    BPL      :-
    LDA      WS_ON
    BEQ      @out
    LDX      #$03
    LDA      WEAPON
    CMP      #$03
    BNE      @one
    LDX      #$00
@one:
    TXA
    ASL
    ASL
    TAY
    LDA      $04F6,Y
    CMP      #$F0
    BCS      @next
    LDA      WS_LIVE,X
    BEQ      @next
    LDA      WS_LX,X
    CLC
    ADC      #$04
    LDA      WS_HI,X
    ADC      #$00
    BEQ      @next
    STA      WS_PH,X
    TXA
    ASL
    TAY
    LDA      $0445,Y
    STA      WS_PT,Y
    LDA      $0446,Y
    STA      WS_PT + 1,Y
    LDA      #$FC
    STA      $0445,Y
@next:
    DEX
    BPL      @one
@out:
    RTS

; An awake object of the margins about to run under its moved camera (run_moved, WV_DH:WV_DL the
; move): the hit points set aside given back as it sees them, and every record's x as it sees
; it (its hits, the spark it makes there, its tests of the shots: $82E6), kept to be put back.
shots_moved_in:
    LDX      #$03
@pt:
    LDA      WS_PH,X
    BEQ      @npt
    STA      WS_T2
    TXA
    ASL
    TAY
    LDA      WS_PT,Y
    STA      $0445,Y
    LDA      WS_PT + 1,Y
    JSR      seen16
    STA      $0446,Y
@npt:
    DEX
    BPL      @pt
    LDX      #$03
@rec:
    LDA      #$00
    STA      WS_TR,X
    TXA
    ASL
    ASL
    TAY
    LDA      $04F6,Y
    CMP      #$F0
    BCS      @nrec
    LDA      #$01
    STA      WS_TR,X
    LDA      $04F9,Y
    STA      WS_RX,X
    PHA
    LDA      WS_HI,X
    STA      WS_T2
    PLA
    JSR      seen16
    STA      $04F9,Y
@nrec:
    DEX
    BPL      @rec
    RTS
; Its handler done: the records' x and the points' y put back.
shots_moved_out:
    LDX      #$03
@rec:
    LDA      WS_TR,X
    BEQ      @nrec
    TXA
    ASL
    ASL
    TAY
    LDA      WS_RX,X
    STA      $04F9,Y
@nrec:
    LDA      WS_PH,X
    BEQ      @npt
    TXA
    ASL
    TAY
    LDA      #$FC
    STA      $0445,Y
@npt:
    DEX
    BPL      @rec
    RTS

; A = the x WS_T2:A as seen from the moved camera (less WV_DH:WV_DL), held to 0-255. Keeps X, Y.
seen16:
    SEC
    SBC      WV_DL
    STA      WS_T1
    LDA      WS_T2
    SBC      WV_DH
    BEQ      @in
    BMI      @low
    LDA      #$FF
    RTS
@low:
    LDA      #$00
    RTS
@in:
    LDA      WS_T1
    RTS

page1_end:
```

### B. `tools/build.py`

```python
"""Builds the Clash at Demonhead (USA) widescreen hack pack.

Usage: python -I tools/build.py <Clash at Demonhead (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed
at $C000), CHR-ROM. A hook's place is a CPU address of the fixed bank, or (16 KiB bank, CPU
address). Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies
them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65,
run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked (8 KiB shown: 2 resident, a 6 KiB
page, the code's first), its registers and RAM at $5000-$5FFF; the zone's code runs with the
machine held ($5007 bit 6), each hook giving back the cycles of the game's code it stands in
for. The zone's code is not data: a table read at $2000-$3FFF is the PPU's, so the code uses
immediates only. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/clashatdemonhead.rs), from the game's own map.
"""

NAME = 'Clash at Demonhead (USA) widescreen'
SOURCE_CRC = 0x82AFA828         # Clash at Demonhead (USA), data without the header
# The builds: (name, region, places moved from the USA's, ca65 defines).
# Dengeki - Big Bang! (Japan): banks 4 and 5 and the fixed bank's code the hack uses unchanged,
# the play loop (bank 6) 330 bytes on, the route map (bank 2) and the new game (bank 3) moved; a
# moved place's game bytes given when they differ (a jump to a moved place).
JAPAN_PLACES = {
    (6, 0xB9B8): (6, 0xBB02),
    (6, 0xB9D1): ((6, 0xBB1B), '4c e9 b7'), (6, 0xB69F): (6, 0xB7E9),
    (2, 0x9927): (2, 0x968D), (2, 0x993E): (2, 0x96A4), (2, 0x99C0): (2, 0x9726),
    (3, 0xAE52): (3, 0xA772),
}
# Dengeki - Big Bang! (Japan) (Beta): the same code shifted in every bank, its RAM the same (src
# wide.s, -D BETA: the other game addresses the code uses); its places found by their code.
BETA_PLACES = {
    (6, 0xB9B8): ((6, 0xBAC5), '20 4a 93'), (6, 0xB9D1): ((6, 0xBADE), '4c b3 b7'), (6, 0xB69F): (6, 0xB7B3),
    0xE91B: 0xE8C4, 0xF79A: 0xF81E, (4, 0x82D3): (4, 0x82CE), (4, 0x8301): (4, 0x82FC),
    (5, 0x907F): (5, 0x90A0),
    (2, 0x9927): (2, 0x968D), (2, 0x993E): (2, 0x96A4), (2, 0x99C0): (2, 0x9726),
    (3, 0xAE52): (3, 0xA772),
    (5, 0x807C): ((5, 0x807C), 'ae 51 04 bd 89 bf aa'), (0, 0xB021): ((0, 0xB021), 'ae 52 04 bd df bf aa'),
    (0, 0xB055): ((0, 0xB055), '20 4f b1'),
    (0, 0xB000): ((0, 0xB000), 'ad 4d 03 d0 05 a2 fc 4c 51 b1'),
    # the weapons' code (bank 6), 12 bytes lower; the beam's JSR to its $8E02 there
    (6, 0x897B): (6, 0x896F), (6, 0x8B8E): (6, 0x8B82), (6, 0x8CA6): (6, 0x8C9A),
    (6, 0x8DCB): ((6, 0x8DBF), '20 f6 8d c9 f8 90 0b'), (6, 0x907A): (6, 0x906E),
    (6, 0x9082): (6, 0x9076), (6, 0x88E5): (6, 0x88D9), (6, 0x8E02): (6, 0x8DF6),
}
BUILDS = {
    0x82AFA828: (NAME, 'ntsc', {}, ()),
    0x23BF0507: ('Dengeki - Big Bang! (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',)),
    0x0C462638: ('Dengeki - Big Bang! (Japan) (Beta) widescreen', 'ntsc', BETA_PLACES, ('BETA',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's core: the reset vector ($FFFC, $C100): the margin asked for once, the path
# ending on the game's own cycle (src/wide.s wide_boot). With every option off the pack costs
# the game no other cycle.
CORE_HOOKS = [
    (0xFFFC, '00 c1', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The margin_enemies component: (place, the game's bytes, the new bytes). The NMI's read of
# $2002 (LDA $2002, before its sprites' DMA): the frame's settings.
HOOKS = [
    (0xFF06, 'ad 02 20', lambda s: jmp(s['wide_nmi'])),
    # The objects in the margins (their bit read by the code; a margin of 0: the game's results):
    # the bands of the areas across ($E8EC's end, its far bands moved out), the objects' sprites
    # (JSR $B000, then the margins' pass on the second sprite page).
    (0xE91B, '8d 4e 04 48 38 e9 04 b0 02 a9 00 8d 4d 04 68 18 69 10 8d 4f 04 69 04 c5 01 90 02 a5 01'
             ' 8d 50 04 60', lambda s: jmp(s['wide_bands'])),
    # All the hack's work after the split (bank 6 $B9B8, JSR $9350: the margins' list scan, the
    # awake handlers, the margins' sprites, the overclock asked); the game's spawns of an entry at its column (bank 4, JSR $81C1, right and
    # left): skipped when the hack made it; an object's removal ($EE98, LDY $034D / DEY): its
    # record follows it.
    ((6, 0xB9B8), '20 50 93', lambda s: jsr(s['wide_after_split'])),
    # An object past the far band ($F79A, its removal's mark): its picture kept (slotless).
    (0xF79A, 'bd 56 03 09 40 9d 56 03', lambda s: jmp(s['wide_gone'])),
    ((4, 0x82D3), '20 c1 81', lambda s: jsr(s['wide_game_spawn'])),
    ((4, 0x8301), '20 c1 81', lambda s: jsr(s['wide_game_spawn'])),
    (0xEE98, 'ac 4d 03 88', lambda s: jmp(s['wide_removed']) + bytes([NOP])),
    (0xEECE, 'ce 4d 03 68 aa 60', lambda s: jmp(s['wide_removed_end'])),
    # Asleep enemies (margin_freeze, its bit read by the code: an entry made ahead is marked so):
    # the objects' loop's call of an object's handler (bank 5, JSR $8174).
    ((5, 0x8083), '20 74 81', lambda s: jsr(s['wide_handler'])),
    # The objects only the margins keep (margin_only) cost the original nothing: held through their
    # iterations of the objects' loop (bank 5 $807C, LDX $0451 / LDA $BFAE,X / TAX; its end $80FE,
    # JSR $E624) and of the sprites' build (bank 0 $B021, LDX $0452 / LDA $BFBC,X / TAX; its test
    # of sprites left $B03C, LDA $06 / CMP #$60; its end $B055, JSR $B12C).
    # The rotations read the count of objects: the loop's first object (bank 5 $806F) and the
    # sprites' build's (bank 0 $B011, $B058) from the original's count, the objects only the
    # margins keep after the original's.
    ((4, 0x802F), '8d 4d 03', lambda s: jmp(s['wide_reset'])),
    ((5, 0x805C), 'ad 4d 03 d0 03 4c 01 81', lambda s: jmp(s['wide_loop_gate'])),
    ((5, 0x8101), 'a5 ea 49 01 85 ea', lambda s: jmp(s['wide_after_loop'])),
    ((5, 0x806F), 'a6 e9 e8 ec 4d 03 90 02 a2 00 8e 51 04', lambda s: jmp(s['wide_loop_start'])),
    ((0, 0xB000), 'ad 4d 03 d0 05 a2 fc 4c 2e b1', lambda s: jmp(s['wide_spr_gate'])),
    ((0, 0xB011), 'ad 4e 03 cd 4d 03 90 05 a9 00 8d 4e 03', lambda s: jmp(s['wide_spr_start'])),
    ((0, 0xB058), 'ee 4e 03 ad 4e 03 cd 4d 03 90 05 a9 00 8d 4e 03', lambda s: jmp(s['wide_spr_turn'])),
    ((5, 0x807C), 'ae 51 04 bd ae bf aa', lambda s: jmp(s['wide_iter'])),
    ((5, 0x80E7), 'a5 e7 cd 4d 03 b0 10 ad 51 04 cd 4d 03 90 86 a9 00 8d 51 04 4c 7c 80', lambda s: jmp(s['wide_loop_next'])),
    ((5, 0x80FE), '20 24 e6', lambda s: jsr(s['wide_iter_end'])),
    ((0, 0xB021), 'ae 52 04 bd bc bf aa', lambda s: jmp(s['wide_spr'])),
    ((0, 0xB042), 'ee 52 04 ad 52 04 cd 4d 03 90 d4 a9 00 8d 52 04 4c 21 b0', lambda s: jmp(s['wide_spr_wrap'])),
    ((0, 0xB03C), 'a5 06 c9 60', lambda s: jmp(s['wide_spr_next']) + bytes([NOP])),
    ((0, 0xB055), '20 2c b1', lambda s: jsr(s['wide_spr_end'])),
    # Bang's attacks into the margins (bang_attacks_4_3 off, its bit 7 read by the code; on, or
    # margin 0, or an area up and down: the game's tests): the weapons' tests of the screen's
    # edge (bank 6, $053D the weapon): 0 the gun's shot (STA $04F9,Y / CMP #$F8 / BCS), 1 the
    # wave's reach from Bang (LDA $04F9,Y, then its 8-bit distances), 2 the arc
    # (STA $04F9,Y / CMP #$F8 / BCS), 3 the beam (JSR $8E02 / CMP #$F8 / BCC), 4 the bar
    # (right: LDA $0505 / CMP #$F8 / BCS; left: LDA $04F9 / CMP #8 / BCC); the weapons'
    # dispatch (LDA $053D): the shots' high bytes followed and their terrain probes answered
    # from the map in a margin (src/wide.s, page 1).
    ((6, 0x897B), '99 f9 04 c9 f8 b0 0d', lambda s: jmp(s['att_t0'])),
    ((6, 0x8B8E), 'b9 f9 04', lambda s: jmp(s['att_t1'])),
    ((6, 0x8CA6), '99 f9 04 c9 f8 b0 e5', lambda s: jmp(s['att_t2'])),
    ((6, 0x8DCB), '20 02 8e c9 f8 90 0b', lambda s: jmp(s['att_t3'])),
    ((6, 0x907A), 'ad 05 05 c9 f8 b0 09', lambda s: jmp(s['att_t4r'])),
    ((6, 0x9082), 'ad f9 04 c9 08 90 01', lambda s: jmp(s['att_t4l'])),
    ((6, 0x88E5), 'ad 3d 05', lambda s: jmp(s['att_disp'])),
]
# The game's code the hack relies on: (place, length): the reset, the NMI's DMA, the far calls to
# banks 0 and 4 and their return, the play loop's wait, the route map's number drawing (bank 2).
CHECKS = [(0xC100, 0x10), (0xFF0E, 0x07), (0xE5B5, 0x05), (0xE5C9, 0x05), (0xE600, 0x15), (0xE614, 0x10),
          ((6, 0xB69F), 0x03), ((2, 0x99C0), 0x20),
          # the beam's $8E02, done by the hack on its cycles (bank 6)
          ((6, 0x8E02), 0x0A)]
# The other widescreen options applied as components (their hooks cost nothing while off):
# (component, label, label_fr, hooks).
OPTIONS = []
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's OAM address write (LDA #$00 / STA $2003): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xFF09, 'a9 00 8d 03 20', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's end (bank 6, JMP $B69F), its frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        ((6, 0xB9D1), '4c 9f b6', lambda s: jmp(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the energy's loss ($C4F9, the one routine every hit and hurting
    # place goes through, eight callers) takes the game's own no-damage path (its test of $B4 made
    # a constant), and the kind that empties the energy at once (bank 5 $907F, LDA #$00 / STA $9F)
    # leaves it.
    ('invincible', 'Invincible', 'Invincible', [
        (0xC4F9, 'a5 b4 d0 0d', 'a9 01 d0 0d'),
        ((5, 0x907F), 'a9 00 85 9f', 'a9 00 ea ea'),
    ]),
    # Level select, on the game's own route map (bank 2): its new-game wait for Start (mode 0,
    # $9927) and its end-of-route choice (mode 1, $993E), both LDA $28 / AND: Select and the pad
    # change the route shown first; a new game's first route (bank 3 $AE52, LDA #0 / STA $10).
    ('level_select', 'Level select (on the route map: Select or Up/Down, Left/Right ten)',
     "Choix du niveau (sur la carte : Select ou Haut/Bas, Gauche/Droite dix)", [
        ((2, 0x9927), 'a5 28 29 08', lambda s: jmp(s['wide_pick0']) + bytes([NOP])),
        ((2, 0x993E), 'a5 28 29 03', lambda s: jmp(s['wide_pick1']) + bytes([NOP])),
        ((3, 0xAE52), 'a9 00 85 10', lambda s: jsr(s['wide_start_route']) + bytes([NOP])),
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
PACK_SIZE = 0x2000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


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
    # The zone (widescreen fantome): the resident 2 KiB and page 0 at $2000-$3FFF (code offsets
    # 0 to $1FFF), page 1 at $2800-$3FFF from code offset $2000 ($800 + 1 x $1800).
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE1: start = $2800, size = $1800, fill = yes, fillval = $FF, file = %O; }\n'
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
    assert sym['wide_end'] <= 0x4000 and sym['page1_end'] <= 0x4000, 'a page is full'
    # page 1's code calls only the resident 2 KiB ($2000-$27FF) or itself: the page switches,
    # the hooks' entries, the charges
    for name in ('p1_call', 'p1_exit', 'hold_in', 'cr_6', 'ck_4', 'cw_2', 'att_disp'):
        assert sym[name] < 0x2800, f'{name} is not resident'
    print(f"page 0 ends at ${sym['wide_end']:04X}, page 1 at ${sym['page1_end']:04X}")
    used = 0x2000 + ((sym['page1_end'] - 0x2800 + 0xFF) & ~0xFF)
    name, region, moved, _ = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        if isinstance(place, tuple) and isinstance(place[0], tuple):
            place, original = place[0], bytes.fromhex(place[1])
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
    for component, label, label_fr, places in OPTIONS + AIDS:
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
