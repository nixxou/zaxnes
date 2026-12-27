# Gargoyle's Quest II (USA): the widescreen hack

## 1. Identity

| | |
|---|---|
| Source ROM | *Gargoyle's Quest II (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `F0E9971B` |
| Other builds | *Gargoyle's Quest II (Europe)* `86C495C6` (PAL pack, same code); *Red Arremer II (Japan)* `530BCCB4` (its own pack, `-D JAPAN`) |
| Packs | `gargoylesquest2-widescreen.zxpk`, `gargoylesquest2-europe-widescreen.zxpk`, `redarremer2-japan-widescreen.zxpk` (format 2, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 10, 12 and 13; nothing in the game's free space |
| Disassembly | `disasm/zaxnes-local` (made locally from the ROM, rebuilt byte for byte; its HANDOFF swaps x and y, see below) |

## 2. The game

Addresses are of the USA build. Bank *n* is the file's 8 KiB bank *n*; the game maps banks in
pairs (`$FF33`: bank A at `$8000`, A + 1 at `$A000`), the last two fixed at `$C000`/`$E000`.

- **Tasks.** The game runs tasks (`$80`-`$8F`); its scheduler waits for a ready one at
  `$FEA4`-`$FEB7` (the idle loop). The NMI (`$C000`) copies the camera to the scroll (`$C014`),
  writes it (`$C0B5`), counts the frame (`$C0E8 INC $92`) and readies the task waiting for the
  frame; it returns through `$C122`, which runs the sound unless a bank switch was interrupted
  (`$FF5E`, deferred to `$FF59`). The interrupted PC is kept at `$E8`/`$E9` and stirs the random
  numbers (`$E660`, `$E719`...).
- **Axes** (the disassembly's HANDOFF has them swapped). Across: objects `$0328` (pixels) and
  `$033C` (screens of 256), the camera `$FC`/`$F9`, written first to `$2005`. Down: objects `$0364`
  (0-239) and `$0378` (screens of 240), the camera `$FA`/`$FB`. The previous frame's camera at
  `$AA`-`$AD` (`$E438`; screens `$FE` at a room's start, `$D967`).
- **Maps.** `$40` is the map, 0-29: 0-2 top-down (overworld, towns, castle; vertical
  mirroring, both nametables across), 3 and up side views (horizontal mirroring, one nametable
  across, the status bar rows 24-29 of the second nametable by an MMC3 IRQ, `$C15E`). A map is
  `$27` screens across (`$28 + 1`, `$D563`) and `$29 + 1` down (`$D581`); its screen list at the
  word `$5E` (fixed bank), a screen index `y x $27 + x`.
- **Map data** (the drawers `$C9A7`, `$CACA`, `$CEF5`, `$CFA2`, `$D0A6`). A screen: 64 bytes at the
  word `$50` plus 64 x its number, banks `$41`/`$41 + 1` (2, or 4 past `$C000` less `$4000`), 8 x 8
  blocks of 32 x 32 (the last row half used); a block: 4 metatiles at the word `$52` plus 4 x the
  block in the map's tile banks (`$D0ED` by map); a metatile: 4 tiles at the words `$54`, `$56`,
  `$58`, `$5A`, its kind and palette at `$5C` (low 2 bits the palette). In a side map a metatile of
  kind `$A0`/`$B0` is a changeable place: its rank in the map's list (`$6C`, 3 bytes: screen index,
  block, quadrant) selects a bit of `$0680` (bit rank & 7 of byte rank / 8, `$CF58`), set when the
  block is broken or the item taken (bank 12 `$8BAC`); the game then draws tile 0.
- **Objects.** 20 slots: 0 Firebrand, 1-3 his shots (`$F478` loops them), 4-19 enemies and their
  shots (free slot `$F521`/`$F531`). Every slot's handler runs each frame (bank 12 `$87E0`); after
  it, `$8816` takes the shots' hits (`$F478`) and the touch of Firebrand (`$F3DC`). All
  positions are 16-bit world positions; the hits and the touch take 16-bit distances, but for
  `$F117` (Firebrand's distance across, its low byte only, 4 callers in the handlers), `$F2F8`
  (the solid and platform tests take bit 0 of the high byte only) and the block breaker's screen
  x (bank 12 `$8B90`, 8-bit: it acts between 20 and 239).
- **The spawn list** (side maps, bank 13 `$B520`): per map, a list per screen row; an entry
  (screen across, x, y, kind) is made when it comes into the 256 x 240 view: in it now and not in
  last frame's (`$B584`-`$B5C1`). Its rank (`$02 +` its place in the row) is kept in the slot
  (`$0404`); `$0100` keeps the ranks made for good (`$F661`); without a free slot the row stops
  for the frame (`$B5C6`) and the entry is lost until it comes in again.
- **The sprite build** (bank 10 `$8000`, objects in alternating order): for a world object
  (`$04CC` bit 4) its x and y less the camera's; on the screen it sets bit 7 of `$04CC` (drawn; the
  hits and the touch need it); off it, kept unseen up to 64 pixels past an edge and removed past
  them (side maps, `$80B8`), Firebrand's shots removed as soon as they leave it (`$80A7`). That is
  the game's own sleep off the screen (D27): an object 1-64 pixels off acts but cannot touch nor
  be hit. Its sprites go to `$0200` from `$9F`, x = `$13` + the sprite's offset (`$822B`).
- **Top-down maps**: the people of a town are made with the room (bank 9 `$BA80`, `$DC81`); off
  the screen they are not drawn, never removed.
- **Damage.** The touch of an enemy or its shot, and the floors of kind `$E0` (`$E865` sets `$68`,
  `$E3ED` the hurt state 5) put Firebrand in state 5, whose first frame takes a life point
  (bank 12 `$8390 DEC $38`); some kinds take one at the touch (`$88F5`); floors of kind `$F0` kill
  at once (state 6). Life `$38`, lives `$39`; the game's own invincibility after a hit is `$0544`.
- **Pads**: new presses `$14`, held `$16` (A `$80`, B `$40`, Select `$20`, Start `$10`, U/D/L/R
  8/4/2/1). Start pauses in a side map (`$E30B`); Select is never read in play.
- **Dead debug code** at `$E49D`, reached by nothing: `INC $40` (29 wraps to 0), the map's start
  position from `$DE1C`/`$DE3A`/`$DE58`/`$DE76`, the map loaded (`$D832`, `$DCA8`), on to the play
  loop (`$E430`).

## 3. The hack

- **Margins (A1)**: the decoder `wide_decode/gargoylesquest2.rs` reads the map's screens exactly as
  the drawers do (the pointers in RAM, the layout and tile banks, the changeable places and their
  bits in `$0680`), rows at the world row modulo 30, columns modulo 32 (side) or 64 (top-down). A
  row is kept when its 31 visible columns (column 0 is where the game draws the next column) show
  the map's tiles and colours: all of them (a row of sky), or 12 non-blank ones with 3 misses at
  most (sprites never count; a dialog box, the menus, the title and the status bar differ). The
  margins go up to 248 pixels.
- **The core**: the reset vector only (`wide_boot`): the margin asked once, then the game's reset
  (`$FDD2`), 21 cycles later, a multiple of its 7-cycle `$2002` wait, so the wait ends on the same
  cycle. With every option off the hack runs no code at all (no NMI hook, no overclock request).
- **The frame (in `margin_enemies`)**: the NMI's frame count (`$C0E8`): the margin asked for, the
  enemies' margin of the frame, the CPU time, the second sprite page.
- **Enemies in the margins (A2, the component `margin_enemies`)**: its hooks are applied only with
  the option on. The list's view is widened by the margin (`wide_entry`, `$B584`), the sprite
  build's screen and band too (`wide_vis`, `$8062`: on the screen in the wide view, kept unseen 64
  pixels past it, removed past them); a sprite in a margin goes to the second sprite page
  (`$5300`, its high byte at `$5400`), the game's own sprite put below the screen, so the 4:3
  screen's sprites keep the game's page (`wide_spr_x`, `$822B`); `$F117` returns `$FF` past 255
  pixels, its own byte and flags within 255 or with no margin (`wide_dx`); `$F2F8` tests the whole
  high byte (`$F318`); the block breaker's screen x is 16-bit, 0 off the 4:3 screen (its
  `CMP #$14 / BCC` then skips it), the game's byte with no margin (`wide_brk`, bank 12 `$8B90`).
  The people of the towns are drawn in the margins the same way.
- **Asleep (A3, `margin_freeze`, `margin_freeze_tint`)**: an entry made in a margin sleeps: the
  object loop skips it like an empty slot (`wide_loop`, `$87E4`: no handler, no hit, no touch), its
  bit 7 is cleared after the build (`wide_spr_end`, `$803F`), its sprites are grey on the second
  page; it wakes when the game's own test makes its entry (it comes into the 4:3 view). Only the
  list's entries sleep. An asleep enemy cannot be hit (out of the collisions both ways), so it
  wakes at its band only.
- **Firebrand's shots (A4, `firebrand_attacks_4_3`)**: on, slots 1-3 keep the game's screen (removed
  as they leave it), and an enemy off the 4:3 screen is not hit (`wide_hit`, bank 12 `$882A`: the
  game leaves such an enemy out of the collisions, bit 7 of `$04CC` clear, which the margin sets for
  it to be drawn); off, they are on the screen in the margins and removed past the wide view,
  hitting the enemies there (`$F478` takes 16-bit distances and no screen box across).
- **The reserve (A6, `margin_reserve`)**: a margin's spawn leaves two enemy slots free and waits,
  retried each frame while its entry is in the wide view, made at the latest by the game's own test;
  when the game's own spawn finds no slot, an asleep enemy gives its slot (its "made" bit cleared:
  it never acted) and waits again.
- **Slotless (A6, `margin_freeze_slotless`)**: an asleep entry takes no slot: it is listed each
  frame and drawn by the game's own draw (`$8052`) in an empty slot lent for the draw alone, its 14
  bytes put back; the game's own spawn makes it when it comes into the 4:3 view. While it holds a
  picture the lent slot's handler is the game's removal (`$F692`): a frame that ends during the
  pictures (a late frame) and a state taken then, loaded without the pack, the game's object loop
  removes it on its first turn (with the pack the draw goes on and puts the slot back).
- **The pause**: the play loop's `JSR $E00E` (`$E311`) runs through `wide_pause`, which marks the
  pause: the NMI then keeps the second page as it is (the margins' sprites stay with the game's
  4:3 ones) and asks no lines; the page is cleared as before once the game leaves play without
  building its sprites.
- **Blocks in the margins** are not broken: the claw shot's break (bank 12 `$8B75`, kind `$B0`
  tiles) takes the block's x on the 4:3 screen (`wide_brk`, 0 off it), as a broken block is
  redrawn through the 32-column nametable ring, where a column of a margin is one of the 4:3
  picture's (the ring holds the 31 shown and the next): the game would write the block's blank into
  a visible column.
- **Invincible (A7)**: bytes only: the hurt state's `DEC $38` and the touch's `DEC $38` made
  `LDA $38`: hits knock Firebrand back (and give the game's blinking), his life kept. The floors of
  instant death (kind `$F0`) are made hurting ones: the play loop's `INY` to the dying state 6
  (`$E408`) made a `NOP`, so they give state 5, as the floors `$E0` (knocked back, life kept).
- **No slowdown (A8)**: the NMI's `STX $90 / INX` (`$C0EC`), after the core: overclock 255.
- **Smooth scrolling (A9)**: the play loop's wait for the frame (`$E479`, `JSR $FF18`), the camera
  final for the next picture: x `$F9:$FC`, y `$FB x 240 + $FA`, and in a side map the playfield's
  bottom line 192. No fraction (the game keeps none).
- **Level select (A10)**: the play loop's door test (`$E388`): Select pressed (edge-detected from
  the held byte) while playing (no door, no dying, Firebrand's state below 4 in a side map as the
  pause allows, standing on the grid on a top-down map as the talk allows) runs the game's dead
  debug code `$E49D`: the next map from its start; Left held: the previous one. The story flags are
  not changed (a map reached early is as walked to).
- **CPU time** (no_slowdown off): the hack counts the cycles its work makes the frame take as its
  paths run (`COST_IN`: a list entry in the wide view, in the y view, a picture's entry, a rank's
  slot test, an object drawn in a margin and each of its sprites, a sprite of the second page, a
  picture, the lent slot), by event (list entries far out or just out, every sprite, every object
  drawn, from tables made once) and a fixed part from the frame's start (the NMI's settings, the
  object loop's and the build's slot tests, this count). An awake enemy drawn more than 64 pixels
  past the 4:3 screen (where the game would have removed it) is marked by the build and its
  handler and hit tests counted in the next object loop (`wide_loop`), by its kind: the kinds'
  cycles measured with the probe (`CYCLOG`, the object loop's turn of each slot by kind,
  `probes/zz_new.rs`), less an empty slot's (21 cycles); a kind not measured takes the median (256
  cycles). The lines (114 cycles, rounded to the nearest) are asked as the frame goes, the
  overclock being armed at line 240 with what is there then: at the NMI the last frame's, at the
  list's start this frame's so far and the last frame's rest after it, at the build's start the
  same, at the build's end (`cost_lines`, the frame's last work) this frame's own; 0 in the pause
  and once no build has run for two frames (a map's loading, a menu: the game's own timing). The
  paths' cycles are fits of the probe's per-frame cycles of the zone's code and of the game code it
  calls (`probes/prof.py`, `probes/fit3.py`, `probes/fit4.py`), the game's draw of an object (182
  cycles) and of a sprite (152) a fit of the original's sprite build. A list entry out of the wide
  view takes a quick test (the game's skip) unless its rank waits or is a picture. `idle_loop`
  `$FEA4`-`$FEB9`.

**Not here, for this game.**

- **Edge spawns (A5, `margin_edge_spawns`)**: not listed. Every enemy comes from the maps' spawn
  lists (bank 13 `$B520`) or from another object (`$EF65`/`$EFB3`, at its own position). A scan of
  the whole PRG for reads of the camera (`LDA`/`ADC`/`SBC`/`LDX` of `$F9`, `$FA`, `$FB`, `$FC`) finds
  only the list, the sprite build, the scrolling and drawers, the menus' text (`$F925`, banks 6, 7
  and 9) and two objects that remove themselves off the screen (bank 13 `$B2C8`, bank 12 `$8B90`):
  no code makes an enemy at the screen's edge.
- **Bosses (D33)**: with `margin_freeze` on (the default), margin entries of a locked arena stay
  asleep pictures until they come into the 4:3 view, which a locked camera never shows: they never
  join a fight. With it off they act as any margin enemy.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the map's enemies (and the town people) made, moving and drawn in the margins |
| `invincible` | 1 | off | the touch of enemies, their shots and the floors (hurting and deadly) knock Firebrand back, no life lost |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in play: the next map (Left + Select: the previous one) |
| `margin_freeze` | 5 | on | enemies made in a margin asleep until they come into the 4:3 view |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `firebrand_attacks_4_3` | 7 | on | Firebrand's shots removed at the 4:3 edge, as the original's; no hit off the 4:3 screen |
| `margin_reserve` | 9 | on | margin spawns leave two slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | on | asleep enemies are pictures and take no slot |

## 5. Checks

The probe (`probes/`, accessors `tools/zaxnes-probe-accessors.patch`), the USA build:

- **Decoder**: the model (`probes/model.py`) against the nametables: map 9 934 of 960 tiles, the
  26 others column 0 (the next column) and none in the playfield; the town (map 1) every tile of
  the shown 32 columns. Pictures at margin 128: side maps and towns continuous; title, dialogs,
  menus and the status bar plain.
- **Changeable places (REVIEW point 3)**: map 17, the platform of ranks 0-7: before, drawn in the
  right margin; its bits set in `$0680` (as `$8BAC` does), gone from the right margin at once; the
  game's own redraw when it scrolls into the screen gives the same (the model matches the
  nametables with the bits set, 954 of 960, column 0 the rest).
- **Objects made (REVIEW point 2)**: the player swept across maps 4 and 6 at margin 0 and at 128,
  RNG pinned: every kind made as many times or more with the margins, with every option set; with
  `margin_freeze` the margin's entries are made asleep or as pictures and the game's own spawns
  happen where the original's do; with the reserve a margin spawn refused (map 6, kind `$48`) was
  made where the game makes it. Enemies removed at -192 (margin 128) instead of -64.
- **Second page**: at map 6 frame 520, two grey sprites (`$5401` = 1) of the asleep enemies in
  slots 4-7, their high byte 1.
- **Shots**: `firebrand_attacks_4_3` on: removed at dx 257; off: at 386 (margin 128).
- **A shot's hit in a margin** (staged, `probes/hit.ps1`): map 5 (the judge's state `m5hit.st`), a
  shootable kind `$17` held in place (its handler an `RTS`, `$03DC` = `$C0`), the camera held at
  `$70`, Firebrand shooting right: the enemy at screen x 258 or 277 (the right margin) is hit once
  with `firebrand_attacks_4_3` off (`663`), never with it on (`6E3`) nor in the original (margin 0);
  at screen x 224 it is hit in all three.
- **A block in a margin** (staged, `probes/brk.ps1`): map 8's breakable blocks (kind `$B0`, x
  `$580`), the claw shot (`$37` = 1, handler `$8B75`) fired at them by Firebrand held at their
  height, the camera held: with the block at screen x 336 (the right margin) it stays (`$0682` = 0),
  with it at 208 it breaks (`$0682` = 4), as in the original.
- **Invincible**: map 4, 1500 frames into enemies: life 3 kept through hurt states; without the
  option 3 to 1 and a death. A deadly floor (`$68` = `$F0` poked in play, map 4): with the option,
  state 5, life 3 kept, back to play; without, state 6, life 0, a life lost.
- **Distance across (`wide_dx`)**: the game's `$F117` and the hack's compared over 400,000 pairs of
  positions: the same result and carry for every distance within 255 pixels at margins 0 and 128,
  and for every pair at margin 0.
- **CPU time** (lag: the frames where the main loop's count `$9D` did not move, 2000 frames from
  the map states with the judge's inputs, right held 60 of every 90 frames, A, B twice, at its 8
  phases 1, 8, 16, 31, 46, 53, 61, 76, `probes/phases.ps1`): the original (options `02`, margin 0)
  against the pack (`6E3`, no_slowdown off) at margin 0 and at margin 128.

  | Map | Run | Phases 1, 8, 16, 31, 46, 53, 61, 76 | Sum |
  |---|---|---|---|
  | 4 | original | 100 61 32 21 57 105 38 36 | 450 |
  | 4 | pack, margin 0 | 100 39 71 86 68 110 29 40 | 543 |
  | 4 | pack, margin 128 | 90 83 95 90 105 43 113 45 | 664 |
  | 6 | original | 54 46 43 52 48 52 51 55 | 401 |
  | 6 | pack, margin 0 | 48 34 38 46 45 31 53 42 | 337 |
  | 6 | pack, margin 128 | 57 39 47 49 44 51 53 49 | 389 |
  | 7 | original | 16 25 19 16 19 22 14 22 | 153 |
  | 7 | pack, margin 0 | 14 24 18 15 19 25 17 21 | 153 |
  | 7 | pack, margin 128 | 18 23 25 14 21 22 23 22 | 168 |
  | 8 | original | 5 6 3 9 5 5 5 5 | 43 |
  | 8 | pack, margin 0 | 6 6 4 9 6 5 5 5 | 46 |
  | 8 | pack, margin 128 | 5 4 4 9 5 5 5 4 | 41 |

  Map 4 parts ways at f470 (the spike pit), where the original's own runs go from 10 to 92 lag
  frames by phase: before f470 the original lags 122 frames in all, the pack 117 at margin 0 and
  141 at margin 128; after it 328, 426 and 523. At margin 0 the runs keep the same lag frames
  until the first that differs, where the pack mostly lags on the next frame instead (the same
  event one frame later: map 8 phases 1, 31, 53, 61 at 1181/1182, 1391/1392, 1233/1234,
  1241/1242; map 7 phases 16, 31, 53, 61, 76; map 4 phases 1, 8, 16), once not at all (map 7
  phase 1, the original's 318); the random numbers then part the runs. Before:
  223 against 153 on map 7 at margin 128 (the judge's), 122 against 16 with the first 96 lines.
- **The lent slot**: map 4 at margin 128, 2000 frames: 11 frames end in the pictures' draw, the
  lent slot 19 holding a picture (kind `$21`, rank `$FF`) with the removal as its handler; a state
  taken at f192 and loaded with the pack goes on and puts the slot back. Loaded without it, the
  slot is empty after one frame, but the game does not go on: the state was taken with the CPU in
  the hack's code, which the original lacks (the states section only promises a state made at the
  game's wait; any late frame ends in the hack's code).
- **The pause**: map 7, Start at f781 with 9 sprites on the second page: they stay through the
  pause (`WV_BUILT` held at 1; the page was cleared 3 frames in before), the game's own sprites too.
- **Level select**: from map 3, Select 30 times: maps 4 to 29 then 0 (the overworld), each loaded
  and played; Left + Select back one. Ignored while hurt (state 5).
- **Smooth scrolling**: map 4, 600 frames walking: on the 538 moving frames the camera equals the
  playfield's scroll (483) or the same modulo 256 (55, the one-nametable ring). Down, map 9 swept
  vertically: the report written in a frame equals the next picture's playfield y (modulo 240) on
  all 7 moving frames (`probes/smoothy.py`).
- **Parity (A11)**: every option off, nothing pinned, against `PATCH=0`: 6000 frames from power-on
  (title, intro, castle, town) at margin 0 and at margin 128, and 6000 from a state of map 9
  (walking, jumps, shots): all RAM byte for byte, the stack, `$E4`-`$E8` and `$A8` included, and the
  nametables, at every frame compared. The same from power-on for the European and Japanese builds.
  (The game stirs its random numbers with the interrupted PC `$E8`: a first core with an NMI hook
  moved them; the core is now the reset alone.)
- **States**: states made without the pack load with it (all the runs above); a state made with
  asleep enemies loads without the pack and plays on.
- **Builds**: Europe and Japan run from power-on into map 9 at margin 128, every part found, the
  level select into maps 10 and 11.

**Not checked**: a shot's hit and a block's break in a margin in unstaged play (the game's camera
keeps Firebrand near the screen's middle and his shots' range is short, so neither happens without
the staging above); the owner's movies (none for the game); the Japanese build beyond its first
maps.

### A. `src/wide.s`

```asm
; Gargoyle's Quest II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gargoylesquest2.rs): the
; map's screens, from the game's own layouts.
;
; The game runs tasks; the NMI ($C000) readies the one that waits for the frame and its frame
; count is the hack's per-frame call (the core). The enemies' hooks are the component
; margin_enemies (applied only with that option on): their code reads the other widescreen
; options' bits. Each aid is a component of its own.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' high bytes of x at +4n, flags at +4n+1 (bit 0: grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: firebrand_attacks_4_3
OPT_RESERVE     = $02           ; bit 9 (high byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (high byte): margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef OM_MAX
OM_MAX          = 248           ; the objects' x are 16-bit, their tests made 16-bit
.endif
; The CPU time the hack's work takes each frame, in cycles: counted as its paths run, given back
; as overclock lines (114 cycles each) so that the game lags as without the hack (cost_lines).
; Each value is the path's cycles more than the game's own, measured (the probe's CYCLOG).
.ifndef COST_BASE
COST_BASE       = 1900          ; every frame: the NMI's settings, the object loop's and the sprite
.endif                          ; build's tests of each slot, the second page's clearing, the count
.ifndef COST_FAR
COST_FAR        = 36            ; a list entry a screen or more past the wide view
.endif
.ifndef COST_NEAR
COST_NEAR       = 68            ; a list entry just out of the wide view (its bits tested)
.endif
.ifndef COST_WHOLE
COST_WHOLE      = 235           ; a list entry in the wide view, up to the y test
.endif
.ifndef COST_SLOW
COST_SLOW       = 110           ; and in the y view (the whole test)
.endif
.ifndef COST_SPR
COST_SPR        = 56            ; any sprite: the hack's x test
.endif
.ifndef COST_OBJ
COST_OBJ        = 57            ; any object drawn: the hack's x test (wide_vis)
.endif
.ifndef COST_SPR2
COST_SPR2       = 60            ; a sprite of the second page (the hack's copy)
.endif
.ifndef COST_XSPR
COST_XSPR       = 250           ; a sprite of an object in a margin (the game's sprite, the hack's test)
.endif
.ifndef COST_VIS
COST_VIS        = 250           ; an object drawn in a margin (the game's draw of an object)
.endif
.ifndef COST_PIC
COST_PIC        = 950           ; a picture drawn in the lent slot (its sprites as COST_SPR2)
.endif
.ifndef COST_MARGIN
COST_MARGIN     = 165           ; a list entry in a margin (its tests of waiting and picture)
.endif
.ifndef COST_INIT
COST_INIT       = 13900         ; the second page's first clearing and the tables made
.endif
.ifndef COST_LISTPIC
COST_LISTPIC    = 300           ; a picture's entry listed (its tests and its copy)
.endif
.ifndef COST_LEND
COST_LEND       = 250           ; the slot lent to the pictures (kept and put back)
.endif
.ifndef COST_TAKEN
COST_TAKEN      = 200           ; a rank's test of the slots (rank_taken)
.endif
RESERVE_FREE    = 2             ; enemy slots a margin's spawn leaves free for the game's own

; Hack RAM ($3200-$32FF, $3500-$37EF: $3300-$34FF is the second sprite page).
WV_OM           = EXT + $200    ; the enemies' margin of this frame (0: the original)
WV_OMS          = EXT + $201    ; the margin of Firebrand's shots (0 with attacks 4:3)
WV_M            = EXT + $202    ; scratch: the margin of the object being drawn
WV_DXL          = EXT + $203    ; the object being drawn: its x less the camera's
WV_DXH          = EXT + $204
WV_DOBJ         = EXT + $205    ; its slot ($FF: none)
WV_P2           = EXT + $206    ; the second page's next sprite (x 4)
WV_P2OLD        = EXT + $207    ; the sprites of the second page last built
WV_BUILT        = EXT + $208    ; frames since the last sprite build
INIT_MARK       = $A7          ; (a state of an older pack makes them again)
WV_INIT         = EXT + $209    ; INIT_MARK once the second page is cleared and the tables made
WV_T0           = EXT + $20A    ; scratch
WV_T1           = EXT + $20B
WV_T2           = EXT + $20C
WV_Y            = EXT + $20D    ; the list entry: its offset (x fine), its rank
WV_RANK         = EXT + $20E
WV_FLAGS        = EXT + $20F    ; bit 0 O, 1 Op, 2 W, 3 Wp, 4 y new
WV_SEL          = EXT + $210    ; Select held last frame (level select)
WV_PICT         = EXT + $211    ; a picture is being drawn
WV_NPIC         = EXT + $212    ; the pictures listed this frame
WV_SAVE         = EXT + $230    ; the lent slot's bytes (14)
WV_LEND         = EXT + $222    ; the slot lent to the pictures, the picture drawn
WV_PIDX         = EXT + $223
WV_DGREY        = EXT + $224    ; the object being drawn is asleep (1) or awake (0)
WV_BITS         = EXT + $248    ; a byte's bits 0-7 (8): the zone has no data of its own
WV_COSTL        = EXT + $225    ; the frame's CPU time so far, in cycles (see cost_lines)
WV_COSTH        = EXT + $226
WV_NSMALL       = EXT + $227    ; the frame's small events: list entries far out, sprites
WV_NSPR         = EXT + $228
WV_NNEAR        = EXT + $229
WV_NOBJ         = EXT + $253    ; the frame's objects drawn
WV_TOBJ         = EXT + $900
WV_DEXTRA       = EXT + $22A    ; the object being drawn is in a margin
WV_TFAR         = EXT + $600    ; count x cycles of the small events (0-63): low bytes, high at +64
WV_TNEAR        = EXT + $680
WV_TSPR         = EXT + $700
WV_LINES        = EXT + $22B    ; the last frame's lines (asked at the NMI)
WV_PRL          = EXT + $22C    ; the last frame's cycles from the list's start (word)
WV_PRS          = EXT + $22E    ; and from the sprite build's start (word)
WV_SL           = EXT + $246    ; this frame's cycles at the list's start (word)
WV_SS           = EXT + $250    ; and at the sprite build's start (word)
WV_PAUSED       = EXT + $252    ; the game's pause runs ($E00E)
WV_XTRA         = EXT + $5A0    ; per slot: an enemy drawn more than 64 pixels past the 4:3 screen
WV_KCOST        = EXT + $800    ; per kind: its handler and hit tests, in 16 cycles (256)
WV_MA           = EXT + $240    ; scratch of cost_lines
WV_MBL          = EXT + $241
WV_MBH          = EXT + $242
WV_TT0          = EXT + $243
WV_TT1          = EXT + $244
WV_TT2          = EXT + $245
WV_MASK         = EXT + $220    ; scratch: a rank's bit and byte
WV_BYTE         = EXT + $221
WV_SLEEP        = EXT + $500    ; per slot: its list rank + 1 while asleep, 0 awake (20)
WV_PEND         = EXT + $520    ; per rank: waiting for a slot (32 bytes, a bit each)
WV_PIC          = EXT + $540    ; per rank: a picture, asleep without a slot (32 bytes)
WV_PICX         = EXT + $560    ; the pictures of this frame (8): x, x high, y, y page,
WV_PICXH        = EXT + $568    ; flags, kind, action
WV_PICY         = EXT + $570
WV_PICYH        = EXT + $578
WV_PICF         = EXT + $580
WV_PICK         = EXT + $588
WV_PICA         = EXT + $590
PIC_MAX         = 8

; The game.
FRAME_COUNT     = $92           ; the NMI's frame counter
.ifdef JAPAN
RESET_GO        = $FE02         ; the reset after its SEI and CLD
.else
RESET_GO        = $FDD2         ; the reset after its SEI and CLD
.endif
MAP             = $40           ; the map (0-2 top-down, 3 and up side views)
CAM_X           = $FC           ; the camera across: pixels, screens of 256
CAM_X_PAGE      = $F9
CAM_Y           = $FA           ; the camera down: pixels 0-239, screens of 240
CAM_Y_PAGE      = $FB
PREV_X          = $AA           ; the last frame's camera ($E438; $FE screens at a room's start)
PREV_X_PAGE     = $AB
PREV_Y          = $AC
PREV_Y_PAGE     = $AD
OBJ_TYPE        = $0300
OBJ_X           = $0328
OBJ_X_PAGE      = $033C
OBJ_Y           = $0364
OBJ_Y_PAGE      = $0378
OBJ_RANK        = $0404         ; the list entry a slot was made from ($FF none)
OBJ_FLAGS       = $04CC         ; bit 7: on the screen (collisions), bit 4: world position
OBJ_ACTION      = $04F4
OBJ_ANIM        = $0508
OBJ_FRAME       = $04E0
OBJ_BLINK       = $0544
OBJ_HANDLER     = $0530         ; its handler (high byte; bit 7: set)
OBJ_HANDLER_LO  = $051C
OBJ_0418        = $0418
KILLED          = $0100         ; per rank: killed for good (the game's bits, $B5E7)
SPR_SLOT        = $9E           ; the sprite build's slot
LIST_ROW        = $10           ; the list's row (word), its y page $07, its first rank $02
.ifdef JAPAN                    ; Red Arremer II (Japan): the fixed bank's routines moved
FREE_SLOT       = $F933         ; an enemy slot free (X, carry clear)
REMOVE          = $FAA4         ; removes slot X
HIT_TEST        = $F88A         ; a shot's hit on enemy X (carry clear: hit, Y the shot)
.else
HIT_TEST        = $F478         ; a shot's hit on enemy X (carry clear: hit, Y the shot)
FREE_SLOT       = $F521         ; an enemy slot free (X, carry clear)
REMOVE          = $F692         ; removes slot X
.endif
LIST_SPAWN      = $B5DA         ; bank 13: makes the entry (Y its kind) in slot X
LIST_SKIP       = $B5D1         ; bank 13: the next entry (Y at the x fine byte)
LIST_NEXT       = $B5D3         ; bank 13: the next entry (Y at the kind byte)
LIST_STOP       = $B5D6         ; bank 13: the row ends (no slot)
KIND_FLAGS      = $BDF4         ; bank 13: by kind, the object's flags, type, action
KIND_TYPE       = $BE44
KIND_ACTION     = $BEE4
.ifdef JAPAN                    ; bank 10 four bytes earlier, the play loop 16 bytes later
VIS_ON          = $807B
VIS_REMOVE      = $80A9
DRAW_OBJECT     = $804E
NEXT_MAP        = $E4AD
PLAY_DOOR       = $E3BE
FRAME_WAIT      = $FF48
PAUSE           = $E01E
.else
VIS_ON          = $807F         ; bank 10: the y test, the x on the screen
VIS_REMOVE      = $80AD         ; bank 10: removed (past the band)
DRAW_OBJECT     = $8052         ; bank 10: an object's sprites
NEXT_MAP        = $E49D         ; the game's dead debug code: the next map, from its start
PLAY_DOOR       = $E3AE         ; the play loop: a door's path ($B1 counting)
FRAME_WAIT      = $FF18         ; the task waits for the next frame
PAUSE           = $E00E         ; the play loop's pause (Start in a side map)
.endif
PAD_HELD        = $16           ; A $80, B $40, Select $20, Start $10, U 8, D 4, L 2, R 1
PAD_SELECT      = $20
PAD_LEFT        = $02
PLAYER_STATE    = $30           ; 0-3 playing, 4 and up hurt, dying, cut scenes
DOOR            = $EB
DOOR_WAIT       = $B1
DYING           = $69

; A path's cycles added to the frame's as it runs (A and the carry changed).
.macro COST_IN cycles
    LDA      WV_COSTL
    CLC
    ADC      #<(cycles)
    STA      WV_COSTL
    LDA      WV_COSTH
    ADC      #>(cycles)
    STA      WV_COSTH
.endmacro

; A small event's count (at most 63 counted) times its cycles added to the frame's, from its
; table (cost_table); X changed.
.macro PREDICT at, pred
    LDA      WV_COSTL
    SEC
    SBC      at
    STA      pred
    LDA      WV_COSTH
    SBC      at + 1
    STA      pred + 1
    BCS      :+
    LDA      #$00
    STA      pred
    STA      pred + 1
:
.endmacro

.macro COST_TAB count, table
    LDX      count
    CPX      #64
    BCC      :+
    LDX      #63
:   LDA      WV_COSTL
    CLC
    ADC      table,X
    STA      WV_COSTL
    LDA      WV_COSTH
    ADC      table + 64,X
    STA      WV_COSTH
.endmacro

; A small event's table, made once (the second page's first clearing): n x its cycles, n 0-63.
.macro COST_TABLE table, cycles
    LDA      #$00
    STA      WV_TT0
    STA      WV_TT1
    TAX
:   LDA      WV_TT0
    STA      table,X
    CLC
    ADC      #<(cycles)
    STA      WV_TT0
    LDA      WV_TT1
    STA      table + 64,X
    ADC      #>(cycles)
    STA      WV_TT1
    INX
    CPX      #64
    BNE      :-
.endmacro
; An event's count times its cycles added to the frame's (immediates: the zone has no data).
.macro COST_ADD count, cycles
    LDA      #<(cycles)
    STA      WV_MBL
    LDA      #>(cycles)
    STA      WV_MBH
    LDA      count
    JSR      cost_add
.endmacro

; An awake enemy drawn more than 64 pixels past the 4:3 screen (where the game would have removed
; it) runs its handler and the hit tests ($8816) each frame: their cycles by kind, measured with
; the probe (CYCLOG, the object loop's turn of each slot less an empty slot's, 21, plus this
; count's own path), in 16 cycles; a kind not measured takes the median.
KCOST_DEFAULT   = 16
.macro KIND_COSTS
    KC $01, 8
    KC $07, 9
    KC $14, 214
    KC $17, 14
    KC $18, 28
    KC $1A, 21
    KC $1B, 15
    KC $20, 30
    KC $21, 29
    KC $24, 12
    KC $2D, 12
    KC $2E, 14
    KC $31, 95
    KC $3A, 95
    KC $3C, 183
    KC $3E, 88
    KC $3F, 16
    KC $4E, 26
    KC $52, 32
    KC $53, 19
    KC $55, 10
    KC $59, 11
    KC $6D, 8
.endmacro
.macro KC kind, units
    LDA      #units
    STA      WV_KCOST + kind
.endmacro

; The cycles so far plus a prediction (the word at `pred`) made lines and asked now: the
; overclock is armed at line 240 with what is there then.
.macro ARM_LINES pred
    LDA      WV_COSTL
    CLC
    ADC      pred
    STA      WV_TT0
    LDA      WV_COSTH
    ADC      pred + 1
    STA      WV_TT1
    JSR      lines_of
    STA      WIDE_OVERCLOCK
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core: the reset only (the vector at $FFFC points here instead of $FDD0): the game's SEI and
; CLD, the margin asked for once (the decoder fills any the host offers), then the game's reset.
; Its waits for the PPU poll $2002 every 7 cycles (LDA 4, BPL 3); this path takes 21 cycles more
; than the game's SEI and CLD (the LDA/STA 6, six NOP 12, the JMP 3): the wait ends on the same
; cycle, and the game runs as without the hack from there. Nothing else of the hack runs while
; every option is off: each per-frame hook is in its option's component.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP
    JMP      RESET_GO

; The frame's settings (the component margin_enemies): the NMI's frame count ($C0E8, in place of
; INC $92 / LDX #$FF), reached by both of its paths. The margin asked for, the enemies' margin of
; the frame, the CPU time, the second sprite page, then the game's two instructions (X = $FF, the
; LDX's flags).
wide_nmi:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WV_INIT
    CMP      #INIT_MARK
    BEQ      @ready
    JSR      page2_clear_all
    LDA      #INIT_MARK
    STA      WV_INIT
    COST_IN  COST_INIT              ; (measured: the clearing and the tables, once)
@ready:
    LDA      #$04                   ; the second sprite page
    STA      WIDE_LAYOUT
    LDA      #$00
    STA      WV_OMS
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      @om
    LDA      #OM_MAX
@om:
    STA      WV_OM
    BEQ      @shots
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @shots
    LDA      WV_OM
    STA      WV_OMS
@shots:
    ; the CPU time of the last sprite build's frame given back (cost_lines), none once no build
    ; has run for two frames (a map's loading, a menu: the game's own timing). A frame running
    ; late (its build after line 240) gets the frame before's, as it needs about the same.
    LDA      WV_PAUSED              ; the pause: the game's own timing, the second page kept
    BNE      @paused
    LDA      WV_BUILT
    CMP      #$02
    LDA      #$00
    BCS      @clock
    LDA      WV_LINES
@clock:
    STA      WIDE_OVERCLOCK
    ; the second page cleared when no sprite build ran for 4 frames (a menu, a change of map)
    INC      WV_BUILT
    LDA      WV_BUILT
    CMP      #$04
    BNE      @game
    LDA      #$00
    STA      WV_P2
    JSR      page2_clear
@game:
    INC      FRAME_COUNT
    LDX      #$FF
    RTS
@paused:
    LDA      #$00
    STA      WIDE_OVERCLOCK
    BEQ      @game

; The second page's sprites from WV_P2 to the last build's count put below the screen.
page2_clear:
    LDX      WV_P2
@loop:
    CPX      WV_P2OLD
    BCS      @done
    LDA      #$F8
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    STA      PAGE2_HI + 1,X
    INX
    INX
    INX
    INX
    BNE      @loop
@done:
    LDA      WV_P2
    STA      WV_P2OLD
    RTS

page2_clear_all:
    LDA      #$00
    STA      WV_P2
    LDA      #$FC
    STA      WV_P2OLD
    JSR      page2_clear
    LDA      #$F8                   ; the last one (the loop stops below $FC)
    STA      PAGE2 + $FC
    LDA      #$00
    STA      PAGE2_HI + $FC
    STA      PAGE2_HI + $FD
    LDX      #$13
@sleep:
    STA      WV_SLEEP,X
    DEX
    BPL      @sleep
    LDX      #$07                   ; the bits of a byte
    LDA      #$80
@bits:
    STA      WV_BITS,X
    LSR      A
    DEX
    BPL      @bits
    COST_TABLE WV_TFAR, COST_FAR
    COST_TABLE WV_TNEAR, COST_NEAR
    COST_TABLE WV_TSPR, COST_SPR
    COST_TABLE WV_TOBJ, COST_OBJ
    LDA      #KCOST_DEFAULT         ; the kinds' handlers (kind_costs)
    LDX      #$00
@kinds:
    STA      WV_KCOST,X
    INX
    BNE      @kinds
    KIND_COSTS
    LDX      #$13
    LDA      #$00
@xtra:
    STA      WV_XTRA,X
    DEX
    BPL      @xtra
    STA      WV_PAUSED
    RTS

; ---------------------------------------------------------------------------------------------
; No slowdown (the component no_slowdown): the NMI's STX $90 / INX ($C0EC), after the core's
; settings: nearly a frame more of CPU time (overclock 255), then the game's two instructions.
wide_clock:
    STX      $90
    INX
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the play loop's wait for the next frame
; ($E479, in place of JSR $FF18), the frame's logic done and its camera final (the NMI copies it
; for the next picture, $C014). Across $F9:$FC; down $FB screens of 240 plus $FA; in a side map
; the playfield ends at line 192 (the status bar below it, its own scroll).
wide_smooth:
    LDA      CAM_X
    STA      REPORT + 1
    LDA      CAM_X_PAGE
    STA      REPORT + 2
    ; y = $FB x 240 + $FA = $FB x 256 - $FB x 16 + $FA
    LDA      CAM_Y_PAGE
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T0
    LDA      CAM_Y_PAGE
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_T1
    LDA      #$00
    SEC
    SBC      WV_T0
    STA      WV_T0
    LDA      CAM_Y_PAGE
    SBC      WV_T1
    STA      WV_T1
    LDA      WV_T0
    CLC
    ADC      CAM_Y
    STA      REPORT + 4
    LDA      WV_T1
    ADC      #$00
    STA      REPORT + 5
    LDA      #192
    STA      REPORT + 7
    LDA      MAP
    CMP      #$03
    LDA      #$05                   ; x and y
    BCC      @report
    LDA      #$15                   ; x, y and the playfield's bottom
@report:
    STA      REPORT
    JMP      FRAME_WAIT

; ---------------------------------------------------------------------------------------------
; Level select (the component level_select): the play loop's test of a door's wait ($E388, in
; place of LDA $B1 / BNE $E3AE). Select pressed (edge-detected from the held buttons) while the
; player plays (no door, no dying; in a side map Firebrand's state below 4, as the pause allows;
; on a top-down map standing on the grid, as the talk allows) runs the game's own dead debug code
; at $E49D: the next map from its start (Left held: the previous one). Otherwise the game's
; two instructions.
wide_level:
    LDA      PAD_HELD
    AND      #PAD_SELECT
    STA      WV_T0                  ; held now
    LDA      WV_SEL
    EOR      #$FF
    AND      WV_T0                  ; held now, not last frame
    STA      WV_T1
    LDA      WV_T0
    STA      WV_SEL
    LDA      WV_T1
    BEQ      @play
    LDA      DOOR
    ORA      DOOR_WAIT
    ORA      DYING
    BNE      @play
    LDA      MAP
    CMP      #$03
    BCC      @grid
    LDA      PLAYER_STATE
    CMP      #$04
    BCS      @play
    BCC      @go
@grid:
    LDA      OBJ_X
    AND      #$0F
    CMP      #$08
    BNE      @play
    LDA      OBJ_Y
    AND      #$0F
    CMP      #$08
    BNE      @play
@go:
    LDA      PAD_HELD
    AND      #PAD_LEFT
    BEQ      @next
    LDA      MAP                    ; back two, the debug code's INC giving the one before
    SEC
    SBC      #$02
    BCS      @prev
    ADC      #$1E
@prev:
    STA      MAP
@next:
    PLA                             ; the hook's return dropped: the debug code ends at $E430
    PLA
    JMP      NEXT_MAP
@play:
    LDA      DOOR_WAIT
    BEQ      @done
    PLA
    PLA
    JMP      PLAY_DOOR
@done:
    RTS

wide_end_aids:


; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies).
;
; The game makes a map's enemies from its spawn list (bank 13 $B520): an entry is made when it
; comes into the 256 x 240 view (in it now, not in last frame's). Each object keeps a 16-bit
; world position; the sprite build (bank 10 $8052) marks it on the screen (bit 7 of $04CC: drawn,
; it collides) or off it, removes an enemy 64 pixels past the screen and Firebrand's shots (slots
; 1-3) as soon as they leave it. The collisions take 16-bit distances, but for two tests ($F117,
; $F2F8) made 16-bit here, with the block breaker's screen x (bank 12 $8B90). With Firebrand's
; attacks 4:3 an enemy off the 4:3 screen is not hit (bank 12 $882A), as the game's.
;
; The hack widens the list's view, the screen of the sprite build and its removal band by the
; enemies' margin OM; the sprites in a margin go to the second sprite page with their high byte
; of x. An entry made in a margin sleeps (margin_freeze): its handler is not run, it is out of
; the collisions (bit 7 kept clear), drawn grey (margin_freeze_tint), until the game's own test
; would make it (it comes into the 4:3 view). With margin_freeze_slotless it takes no slot: a
; picture drawn in a lent slot, made by the game's own spawn when it comes into the 4:3 view.
; With margin_reserve a margin's spawn leaves two enemy slots free and waits when it cannot;
; and the game's own spawn takes an asleep enemy's slot when no other is free.

; A rank's bit: WV_BYTE its byte (0-31), WV_MASK its bit (A = the rank, the bit from WV_BITS).
; Keeps X and Y.
rank_bit:
    STX      WV_T2
    PHA
    LSR      A
    LSR      A
    LSR      A
    STA      WV_BYTE
    PLA
    AND      #$07
    TAX
    LDA      WV_BITS,X
    STA      WV_MASK
    LDX      WV_T2
    RTS

; WV_PEND / WV_PIC of the rank WV_RANK: set (A = the table's offset, 0 pending, $20 picture),
; cleared, or tested (Z clear when set). Keep X.
bit_offset:
    LDA      WV_RANK
    JSR      rank_bit
    RTS

pend_set:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PEND,X
    ORA      WV_MASK
    STA      WV_PEND,X
    PLA
    TAX
    RTS

pend_clear:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_MASK
    EOR      #$FF
    AND      WV_PEND,X
    STA      WV_PEND,X
    LDA      WV_MASK
    EOR      #$FF
    AND      WV_PIC,X
    STA      WV_PIC,X
    PLA
    TAX
    RTS

pic_set:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PIC,X
    ORA      WV_MASK
    STA      WV_PIC,X
    PLA
    TAX
    RTS

pend_test:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PEND,X
    AND      WV_MASK
    STA      WV_T2
    PLA
    TAX
    LDA      WV_T2
    RTS

pic_test:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PIC,X
    AND      WV_MASK
    STA      WV_T2
    PLA
    TAX
    LDA      WV_T2
    RTS

; Whether the rank WV_RANK is killed for good (the game's bit, $B5E7) or held by a slot (the
; game's own test of its spawn, $B5F9): Z clear when it is. Keeps nothing.
rank_taken:
    COST_IN  COST_TAKEN
    LDA      WV_RANK
    JSR      rank_bit
    LDX      WV_BYTE
    LDA      KILLED,X
    AND      WV_MASK
    BNE      @done
    LDX      #$13
@slot:
    LDA      OBJ_TYPE,X
    BEQ      @next
    LDA      OBJ_RANK,X
    CMP      WV_RANK
    BEQ      @held
@next:
    DEX
    CPX      #$03
    BNE      @slot
    LDA      #$00
    RTS
@held:
    LDA      #$01
@done:
    RTS

; The list's start each frame (bank 13 $B520, in place of LDX $40 / CPX #$03): the pictures of
; the frame listed again; at a room's start (the last camera $FE, $D967) the waiting entries and
; the pictures forgotten. Then the game's two instructions and their flags.
wide_list_start:
    LDA      WV_COSTL               ; this frame's cycles so far, the last frame's rest after this
    STA      WV_SL
    LDA      WV_COSTH
    STA      WV_SL + 1
    ARM_LINES WV_PRL
    LDA      #$00
    STA      WV_NPIC
    LDA      PREV_X_PAGE
    CMP      #$FE
    BNE      @game
    LDX      #$5F                   ; the asleep slots, the waiting entries, the pictures
    LDA      #$00
@clear:
    STA      WV_SLEEP,X
    DEX
    BPL      @clear
@game:
    LDX      MAP
    CPX      #$03
    RTS

; An entry's x within [start - M, start + 256 + M): A the high byte, WV_T0 the low byte of the
; entry less the camera, M in WV_T1. Carry set when it is.
in_view:
    CMP      #$00
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_T0                  ; left: low + M past 255
    CLC
    ADC      WV_T1
    RTS
@right:
    LDA      WV_T0                  ; right: low below M
    CMP      WV_T1
    BCS      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; An entry of the list (bank 13 $B584, in place of the game's tests from SEC / SBC $FC to its
; LDA $00 / BEQ): A its x fine ($04), $05 its x page, Y at its x fine byte, $07 the row's y page.
; The game's own spawn (the entry comes into the 4:3 view) wakes an asleep enemy of that entry,
; or makes it in a free slot (the row ends without one, as the game's); an entry coming into a
; margin (into the wide view, or waiting there) is made asleep, or made a picture, or waits for
; a slot. With OM = 0 the game's own results.
wide_entry:
    ; the quick test: an entry out of the wide view now, neither waiting nor a picture, has
    ; nothing to make or to forget: the game's skip ($B58B; with OM = 0 its own test)
    SEC
    SBC      CAM_X
    STA      WV_T0
    LDA      $05
    SBC      CAM_X_PAGE
    BEQ      @whole                 ; across the 4:3 view
    CMP      #$01
    BNE      @quick_left
    LDA      WV_T0                  ; right: in the margin when low < OM
    CMP      WV_OM
    BCC      @whole
    BCS      @quick
@quick_left:
    CMP      #$FF
    BNE      @far
    LDA      WV_T0                  ; left: in the margin when low + OM carries
    CLC
    ADC      WV_OM
    BCS      @whole
@quick:
    TYA                             ; the byte of its rank's bits, waiting or a picture
    LSR      A
    LSR      A
    CLC
    ADC      $02
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      WV_PEND,X              ; (the byte of 8 ranks: the whole test for any of them)
    ORA      WV_PIC,X
    BNE      @whole
    INC      WV_NNEAR
    JMP      LIST_SKIP
@far:                               ; a screen or more past the wide view: no bits (an entry
    INC      WV_NSMALL              ; leaving the view had them cleared on its way out)
    JMP      LIST_SKIP
@whole:
    COST_IN  COST_WHOLE
    STY      WV_Y
    TYA
    LSR      A
    LSR      A
    CLC
    ADC      $02
    STA      WV_RANK
    INY                             ; the y fine ($06), as the game reads it
    LDA      (LIST_ROW),Y
    STA      $06
    DEY
    ; the y view, the game's: in it now, else the entry is skipped
    LDA      $06
    SEC
    SBC      CAM_Y
    BCS      :+
    SBC      #$0F
    CLC
:   LDA      $07
    SBC      CAM_Y_PAGE
    BEQ      @y_now
    JMP      @out_wide
@y_now:
    COST_IN  COST_SLOW
    LDA      #$00
    STA      WV_FLAGS
    LDA      $06
    SEC
    SBC      PREV_Y
    BCS      :+
    SBC      #$0F
    CLC
:   LDA      $07
    SBC      PREV_Y_PAGE
    BEQ      :+
    LDA      #$10                   ; new in the y view
    STA      WV_FLAGS
:   ; x now: O (the 4:3 view) and W (the wide view)
    LDA      $04
    SEC
    SBC      CAM_X
    STA      WV_T0
    LDA      $05
    SBC      CAM_X_PAGE
    PHA
    LDX      #$00
    STX      WV_T1
    JSR      in_view
    BCC      :+
    LDA      WV_FLAGS
    ORA      #$01
    STA      WV_FLAGS
:   LDA      WV_OM
    STA      WV_T1
    PLA
    JSR      in_view
    BCC      :+
    LDA      WV_FLAGS
    ORA      #$04
    STA      WV_FLAGS
:   ; x last frame: Op and Wp
    LDA      $04
    SEC
    SBC      PREV_X
    STA      WV_T0
    LDA      $05
    SBC      PREV_X_PAGE
    PHA
    LDX      #$00
    STX      WV_T1
    JSR      in_view
    BCC      :+
    LDA      WV_FLAGS
    ORA      #$02
    STA      WV_FLAGS
:   LDA      WV_OM
    STA      WV_T1
    PLA
    JSR      in_view
    BCC      :+
    LDA      WV_FLAGS
    ORA      #$08
    STA      WV_FLAGS
:   LDA      WV_FLAGS
    AND      #$04
    BNE      @in_wide
@out_wide:
    JSR      pend_clear             ; out of the wide view: no longer waiting, no picture
    LDY      WV_Y
    JMP      LIST_SKIP
@in_wide:
    ; the game's own spawn: O, and not Op or new in y
    LDA      WV_FLAGS
    AND      #$01
    BEQ      @margin
    LDA      WV_FLAGS
    AND      #$12
    CMP      #$02
    BEQ      @seen                  ; Op and not new in y: already seen
    JMP      @game_spawn
@seen:
    LDY      WV_Y
    JMP      LIST_SKIP              ; in the 4:3 view since last frame (the game's skip)
@margin:
    ; in a margin: made when it comes into the wide view (not Wp or new in y) or waits there
    COST_IN  COST_MARGIN
    LDA      WV_FLAGS
    AND      #$18
    CMP      #$08
    BNE      @margin_new
    JSR      pend_test
    BNE      @margin_new
    JSR      pic_test
    BEQ      @skip
    JMP      @list_picture
@skip:
    LDY      WV_Y
    JMP      LIST_SKIP
@margin_new:
    JSR      pend_clear
    JSR      rank_taken
    BNE      @skip
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @made
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @made
    JSR      pic_set                ; asleep without a slot: a picture
    JMP      @list_picture
@made:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @free
    LDX      #$13                   ; the reserve: at least RESERVE_FREE + 1 slots free
    LDY      #$00
@count:
    LDA      OBJ_TYPE,X
    BNE      :+
    INY
:   DEX
    CPX      #$03
    BNE      @count
    CPY      #RESERVE_FREE + 1
    BCC      @wait
@free:
    JSR      FREE_SLOT
    BCC      @spawn_margin
@wait:
    JSR      pend_set               ; no room: it waits, retried each frame in the wide view
    JMP      @skip
@spawn_margin:
    LDY      WV_Y
    INY
    INY
    LDA      (LIST_ROW),Y
    JSR      LIST_SPAWN
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      OBJ_TYPE,X
    BEQ      @next
    LDA      OBJ_RANK,X
    CMP      WV_RANK
    BNE      @next
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @next
    LDA      WV_RANK                ; asleep until the game's own spawn
    CLC
    ADC      #$01
    STA      WV_SLEEP,X
@next:
    LDY      WV_Y
    INY
    INY
    JMP      LIST_NEXT

@game_spawn:
    ; wake an asleep enemy of this entry, forget its picture or its wait
    JSR      pend_clear
    LDX      #$13
@wake:
    LDA      OBJ_TYPE,X
    BEQ      :+
    LDA      OBJ_RANK,X
    CMP      WV_RANK
    BNE      :+
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      WV_OM                  ; woken (with margins): nothing more to make
    BEQ      :+
    LDY      WV_Y
    JMP      LIST_SKIP
:   DEX
    CPX      #$03
    BNE      @wake
    JSR      FREE_SLOT              ; the game's spawn ($B5C3)
    BCC      @game_made
    LDA      WIDE_OPTIONS_HI        ; with the reserve, an asleep enemy gives its slot
    AND      #OPT_RESERVE
    BEQ      @stop
    LDA      WV_OM
    BEQ      @stop
    LDX      #$13
@evict:
    LDA      WV_SLEEP,X
    BEQ      :+
    SEC
    SBC      #$01
    CMP      OBJ_RANK,X
    BEQ      @evicted
:   DEX
    CPX      #$03
    BNE      @evict
@stop:
    JMP      LIST_STOP              ; no slot: the row ends, as the game's
@evicted:
    LDA      WV_RANK                ; the asleep one waits again for its turn, as never made
    PHA
    LDA      OBJ_RANK,X
    STA      WV_RANK
    JSR      pend_set
    LDY      WV_BYTE                ; its "made once" bit cleared ($F661 sets it at the spawn of
    LDA      WV_MASK                ; some kinds): it never acted
    EOR      #$FF
    AND      KILLED,Y
    STA      KILLED,Y
    PLA
    STA      WV_RANK
    LDA      #$00
    STA      WV_SLEEP,X
    JSR      REMOVE
@game_made:
    LDY      WV_Y
    INY
    INY
    LDA      (LIST_ROW),Y
    JSR      LIST_SPAWN
    LDA      #$00
    STA      WV_SLEEP,X
    LDY      WV_Y
    INY
    INY
    JMP      LIST_NEXT

@list_picture:
    ; listed for the sprite build (at most PIC_MAX a frame), unless killed or held
    COST_IN  COST_LISTPIC
    JSR      rank_taken
    BNE      @gone
    LDX      WV_NPIC
    CPX      #PIC_MAX
    BCS      @full
    LDA      $04
    STA      WV_PICX,X
    LDA      $05
    STA      WV_PICXH,X
    LDA      $06
    STA      WV_PICY,X
    LDA      $07
    STA      WV_PICYH,X
    LDY      WV_Y
    INY
    INY
    LDA      (LIST_ROW),Y
    TAY
    LDA      KIND_FLAGS,Y
    STA      WV_PICF,X
    LDA      KIND_TYPE,Y
    STA      WV_PICK,X
    LDA      KIND_ACTION,Y
    STA      WV_PICA,X
    INC      WV_NPIC
@full:
    LDY      WV_Y
    JMP      LIST_SKIP
@gone:
    JSR      pend_clear
    LDY      WV_Y
    JMP      LIST_SKIP

; The object loop (bank 12 $87E4, in place of LDY $0300,X, the BEQ kept): an asleep enemy is
; skipped as an empty slot (its handler and its collisions not run).
wide_loop:
    LDA      WV_SLEEP,X
    BEQ      @awake
    SEC
    SBC      #$01
    CMP      OBJ_RANK,X
    BNE      @stale
    LDA      OBJ_TYPE,X
    BEQ      @stale
    LDY      #$00
    RTS
@stale:
    LDA      #$00
    STA      WV_SLEEP,X
@awake:
    LDA      WV_XTRA,X              ; far in a margin: its handler's cycles (its kind's)
    BNE      @extra
    LDY      OBJ_TYPE,X
    RTS
@extra:
    LDY      OBJ_TYPE,X
    BEQ      @gone
    LDA      WV_KCOST,Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_T2
    LDA      WV_KCOST,Y
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_COSTL
    STA      WV_COSTL
    LDA      WV_T2
    ADC      WV_COSTH
    STA      WV_COSTH
    LDY      OBJ_TYPE,X
    RTS
@gone:
    LDA      #$00                   ; an empty slot: its mark forgotten (Z set, as the LDY's)
    STA      WV_XTRA,X
    RTS

; The game's pause (the play loop's JSR $E00E at $E311): marked while it runs, the NMI then
; keeps the second page as it is and asks no lines.
wide_pause:
    LDA      #$01
    STA      WV_PAUSED
    JSR      PAUSE
    LDA      #$00
    STA      WV_PAUSED
    RTS

; Whether slot X is asleep (Z clear when it is). Keeps X and Y.
asleep:
    LDA      WV_SLEEP,X
    BEQ      @done
    SEC
    SBC      #$01
    CMP      OBJ_RANK,X
    BNE      @no
    LDA      OBJ_TYPE,X
    BEQ      @done
    LDA      #$01
    RTS
@no:
    LDA      #$00
@done:
    RTS

; The sprite build's start (bank 10 $8000, in place of INC $95 / LDA #$00): the second page from
; its first sprite, then the game's two instructions.
wide_spr_start:
    LDA      WV_COSTL               ; this frame's cycles so far, the last frame's build after this
    STA      WV_SS
    LDA      WV_COSTH
    STA      WV_SS + 1
    ARM_LINES WV_PRS
    LDA      #$00
    STA      WV_P2
    STA      WV_BUILT
    LDA      #$FF
    STA      WV_DOBJ
.ifdef JAPAN
    LDA      #$00                   ; the Japanese build's first two (LDA #$00 / STA $0128)
    STA      $0128
.else
    INC      $95
    LDA      #$00
.endif
    RTS

; An object's x on the screen (bank 10 $8062, a JMP in place of the game's test to its CMP #$40
; / BCS): its x less the camera's; on the 4:3 screen on to the y test; in the margin of its kind
; (the enemies' OM, Firebrand's shots' OMS, none for Firebrand) on to the y test as on the
; screen; past it, 64 pixels kept as the game's off-screen, then removed. With no margin the
; game's own test.
wide_vis:
    INC      WV_NOBJ
    LDA      WV_SLEEP,X             ; asleep: its sprites grey (wide_spr_x)
    BEQ      :+
    JSR      asleep
:   STA      WV_DGREY
    LDA      #$00                   ; drawn in a margin: its sprites counted (COST_XSPR)
    STA      WV_DEXTRA
    STA      WV_XTRA,X              ; far in a margin (set below)
    LDA      OBJ_X,X
    SEC
    SBC      CAM_X
    STA      $13
    STA      WV_DXL
    LDA      OBJ_X_PAGE,X
    SBC      CAM_X_PAGE
    STA      WV_DXH
    STX      WV_DOBJ
    BNE      @off
    JMP      VIS_ON
@off:
    PHP                             ; the carry of the game's subtraction
    LDA      #$00
    CPX      #$00
    BEQ      @margin
    LDA      WV_OMS
    CPX      #$04
    BCC      @margin
    LDA      WV_OM
@margin:
    STA      WV_M
    BEQ      @game
    LDA      #$01
    STA      WV_DEXTRA
    CPX      #$04                   ; an enemy more than 64 pixels past the 4:3 screen: its
    BCC      @mark_done             ; handler counted in the next object loop (wide_loop)
    LDA      WV_DXH
    CMP      #$01
    BEQ      @mark_right
    CMP      #$FF
    BNE      @mark_far
    LDA      WV_DXL                 ; left: x less the camera below -64
    CMP      #$C0
    BCS      @mark_done
    BCC      @mark_far
@mark_right:
    LDA      WV_DXL                 ; right: 64 past the last pixel
    CMP      #$40
    BCC      @mark_done
@mark_far:
    LDA      #$01
    STA      WV_XTRA,X
@mark_done:
    LDA      WV_PICT                ; (a picture's draw is counted as one, COST_PIC)
    BNE      :+
    COST_IN  COST_VIS
:
    LDA      WV_DXH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @game
    LDA      WV_DXL                 ; left: in it when low + M carries
    CLC
    ADC      WV_M
    BCS      @inside
    EOR      #$FF                   ; past it by 256 - (low + M)
    ADC      #$01
    JMP      @beyond
@right:
    LDA      WV_DXL
    SEC
    SBC      WV_M
    BCC      @inside
@beyond:
    PLP
    INC      $00
    CMP      #$40
    BCS      @remove
    JMP      VIS_ON
@inside:
    PLP
    JMP      VIS_ON
@game:
    PLP                             ; the game's: past the screen by the low byte (or less it)
    INC      $00
    LDA      $13
    BCS      :+
    EOR      #$FF
    ADC      #$01
:   CMP      #$40
    BCS      @remove
    JMP      VIS_ON
@remove:
    JMP      VIS_REMOVE

; A sprite's x (bank 10 $822B, in place of LDA $13 / CLC / ADC $07 / STA $0203,X): X the
; sprite's offset in the page, $07 its signed x in the object. On the 4:3 screen it stays in the
; game's page; in a margin it goes to the second page with its high byte (grey for an asleep
; enemy or a picture), the game's sprite put below the screen; past the margins it is left out.
; The carry says it to the game's next tests (kept: carry set for a sprite left of its object).
wide_spr_x:
    INC      WV_NSPR
    LDA      WV_DOBJ
    CMP      SPR_SLOT
    BNE      @screen_object
    LDA      WV_DXH                 ; the quick path: an awake object across the 4:3 view, its
    ORA      WV_PICT                ; sprite on it (the game's sum without a carry out)
    ORA      WV_DGREY
    BNE      @whole
    LDA      $07
    BMI      @quick_left
    CLC
    ADC      WV_DXL
    BCS      @whole
    STA      $0203,X
    LDA      $07                    ; carry clear: a right offset
    ASL      A
    RTS
@quick_left:
    CLC
    ADC      WV_DXL
    BCC      @whole
    STA      $0203,X
    LDA      $07                    ; carry set: a left offset
    ASL      A
    RTS
@screen_object:
    LDA      #$00
    STA      WV_DEXTRA
    LDA      $13                    ; an object at a screen position
    STA      WV_DXL
    LDA      #$00
    STA      WV_DXH
    TXA                             ; asleep or not (wide_vis's for an object at a world one)
    PHA
    LDX      SPR_SLOT
    JSR      asleep
    STA      WV_DGREY
    PLA
    TAX
@whole:
    LDA      WV_DEXTRA              ; a sprite of an object in a margin: the game's work too
    BEQ      :+
    COST_IN  COST_XSPR
:   TYA
    PHA
    LDY      #$00                   ; the sprite's offset, sign-extended
    LDA      $07
    BPL      :+
    DEY
:   CLC
    ADC      WV_DXL
    STA      WV_T0
    TYA
    ADC      WV_DXH
    STA      WV_T1
    BNE      @margin
    LDA      WV_PICT                ; grey: an asleep enemy or a picture (all its sprites on
    ORA      WV_DGREY               ; the second page)
    BNE      @page2
    LDA      WV_T0                  ; on the screen: the game's page
    STA      $0203,X
    PLA
    TAY
    LDA      $07                    ; kept: carry set for a negative offset
    ASL      A
    RTS
@margin:
    LDA      WV_OM
    STA      WV_M
    LDA      WV_T1
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_T0
    CLC
    ADC      WV_M
    BCS      @page2
    BCC      @out
@right:
    LDA      WV_T0
    CMP      WV_M
    BCS      @out
@page2:
    COST_IN  COST_SPR2
    LDY      WV_P2
    CPY      #$FC
    BCS      @out
    LDA      $0200,X
    STA      PAGE2,Y
    LDA      $0201,X
    STA      PAGE2 + 1,Y
    LDA      $0202,X
    STA      PAGE2 + 2,Y
    LDA      WV_T0
    STA      PAGE2 + 3,Y
    LDA      WV_T1
    STA      PAGE2_HI,Y
    LDA      WV_PICT
    ORA      WV_DGREY
    BEQ      @tint
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
@tint:
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_P2
@out:
    PLA
    TAY
    LDA      $07                    ; left out: carry clear for a negative offset
    ASL      A
    ROL      A
    EOR      #$01
    LSR      A
    RTS

; The sprite build's end (bank 10 $803F, in place of DEC $95 / LDA $40): the pictures drawn by
; the game's own draw in an empty slot lent for it, the asleep enemies kept out of the
; collisions (their bit 7 cleared), the second page's rest cleared; then the game's two
; instructions.
wide_spr_end:
    LDA      WV_NPIC
    BNE      :+
    JMP      @asleep
:
    LDX      #$13                   ; an empty enemy slot
@empty:
    LDA      OBJ_TYPE,X
    BEQ      @lend
    DEX
    CPX      #$03
    BNE      @empty
    JMP      @asleep
@lend:
    STX      WV_LEND                  ; the lent slot
    COST_IN  COST_LEND
    JSR      slot_save
    LDA      #$00
    STA      WV_PIDX
@picture:
    COST_IN  COST_PIC
    LDY      WV_PIDX
    LDX      WV_LEND
    LDA      WV_PICK,Y
    STA      OBJ_TYPE,X
    LDA      WV_PICF,Y
    STA      OBJ_FLAGS,X
    LDA      WV_PICA,Y
    STA      OBJ_ACTION,X
    LDA      WV_PICX,Y
    STA      OBJ_X,X
    LDA      WV_PICXH,Y
    STA      OBJ_X_PAGE,X
    LDA      WV_PICY,Y
    STA      OBJ_Y,X
    LDA      WV_PICYH,Y
    STA      OBJ_Y_PAGE,X
    LDA      #$00
    STA      OBJ_ANIM,X
    STA      OBJ_FRAME,X
    STA      OBJ_BLINK,X
    LDA      #$FF
    STA      OBJ_RANK,X
    LDA      #>REMOVE               ; a frame ending in the draw (a state taken then, loaded
    STA      OBJ_HANDLER,X          ; without the pack): the game's object loop removes it
    LDA      #<REMOVE
    STA      OBJ_HANDLER_LO,X
    STX      SPR_SLOT
    LDA      #$01
    STA      WV_PICT
    JSR      DRAW_OBJECT
    LDA      #$00
    STA      WV_PICT
    INC      WV_PIDX
    LDA      WV_PIDX
    CMP      WV_NPIC
    BEQ      :+
    JMP      @picture
:
    LDX      WV_LEND
    JSR      slot_restore
@asleep:
    LDX      #$13
@clear:
    LDA      WV_SLEEP,X
    BEQ      :+
    JSR      asleep
    BEQ      :+
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
:   DEX
    BPL      @clear
    JSR      page2_clear
    JSR      cost_lines
.ifdef JAPAN
    LDA      MAP                    ; the Japanese build's LDA $40 / CMP #$03
    CMP      #$03
.else
    DEC      $95
    LDA      MAP
.endif
    RTS

; The lent slot's bytes kept (X the slot) and put back.
slot_save:
    LDA      OBJ_TYPE,X
    STA      WV_SAVE
    LDA      OBJ_FLAGS,X
    STA      WV_SAVE + 1
    LDA      OBJ_ACTION,X
    STA      WV_SAVE + 2
    LDA      OBJ_ANIM,X
    STA      WV_SAVE + 3
    LDA      OBJ_FRAME,X
    STA      WV_SAVE + 4
    LDA      OBJ_BLINK,X
    STA      WV_SAVE + 5
    LDA      OBJ_X,X
    STA      WV_SAVE + 6
    LDA      OBJ_X_PAGE,X
    STA      WV_SAVE + 7
    LDA      OBJ_Y,X
    STA      WV_SAVE + 8
    LDA      OBJ_Y_PAGE,X
    STA      WV_SAVE + 9
    LDA      OBJ_RANK,X
    STA      WV_SAVE + 10
    LDA      OBJ_HANDLER,X
    STA      WV_SAVE + 11
    LDA      OBJ_0418,X
    STA      WV_SAVE + 12
    LDA      OBJ_HANDLER_LO,X
    STA      WV_SAVE + 13
    RTS

slot_restore:
    LDA      WV_SAVE
    STA      OBJ_TYPE,X
    LDA      WV_SAVE + 1
    STA      OBJ_FLAGS,X
    LDA      WV_SAVE + 2
    STA      OBJ_ACTION,X
    LDA      WV_SAVE + 3
    STA      OBJ_ANIM,X
    LDA      WV_SAVE + 4
    STA      OBJ_FRAME,X
    LDA      WV_SAVE + 5
    STA      OBJ_BLINK,X
    LDA      WV_SAVE + 6
    STA      OBJ_X,X
    LDA      WV_SAVE + 7
    STA      OBJ_X_PAGE,X
    LDA      WV_SAVE + 8
    STA      OBJ_Y,X
    LDA      WV_SAVE + 9
    STA      OBJ_Y_PAGE,X
    LDA      WV_SAVE + 10
    STA      OBJ_RANK,X
    LDA      WV_SAVE + 11
    STA      OBJ_HANDLER,X
    LDA      WV_SAVE + 12
    STA      OBJ_0418,X
    LDA      WV_SAVE + 13
    STA      OBJ_HANDLER_LO,X
    LDA      #$00
    STA      WV_XTRA,X
    RTS

; The frame's CPU time (the end of the sprite build, the frame's last work before its wait): the
; cycles the hack's paths counted as they ran (COST_IN), the frame's fixed part and its small
; events (list entries far out, sprites) times their cycles, made lines of 114 cycles (rounded
; up, at most 255) for the next NMI to ask ($5006 is armed at line 240: this frame's own when it
; runs late, written here too). The count then starts again.
cost_lines:
    COST_TAB WV_NSMALL, WV_TFAR
    COST_TAB WV_NNEAR, WV_TNEAR
    COST_TAB WV_NSPR, WV_TSPR
    COST_TAB WV_NOBJ, WV_TOBJ
.ifdef COST_LOG                         ; (a test build: the counts kept for the probe)
    LDA      WV_NSMALL
    STA      EXT + $260
    LDA      WV_NSPR
    STA      EXT + $263
    LDA      WV_NNEAR
    STA      EXT + $264
    LDA      WV_NPIC
    STA      EXT + $265
    LDA      WV_P2
    STA      EXT + $266
    LDA      WV_COSTL
    STA      EXT + $261
    LDA      WV_COSTH
    STA      EXT + $262
.endif
    LDA      #$00
    STA      WV_NSMALL
    STA      WV_NSPR
    STA      WV_NNEAR
    STA      WV_NOBJ
    ; the next frame's predictions: this frame's cycles from the list's start and from the
    ; build's start (none when a start did not run this frame)
    PREDICT  WV_SL, WV_PRL
    PREDICT  WV_SS, WV_PRS
    LDA      WV_COSTL               ; this frame's own lines
    STA      WV_TT0
    LDA      WV_COSTH
    STA      WV_TT1
    JSR      lines_of
    STA      WV_LINES
    STA      WIDE_OVERCLOCK
    LDA      #<COST_BASE            ; the next frame's count, from its fixed part
    STA      WV_COSTL
    STA      WV_SL
    STA      WV_SS
    LDA      #>COST_BASE
    STA      WV_COSTH
    STA      WV_SL + 1
    STA      WV_SS + 1
    RTS

; Cycles (WV_TT0/TT1) made lines of 114 cycles: x 9 / 1024 (1 / 113.8), rounded to the nearest,
; at most 255 (A). X kept.
lines_of:
    LDA      WV_TT0
    STA      WV_MBL
    LDA      WV_TT1
    STA      WV_MBH
    LDA      #$00
    STA      WV_TT2
    ASL      WV_TT0
    ROL      WV_TT1
    ROL      WV_TT2
    ASL      WV_TT0
    ROL      WV_TT1
    ROL      WV_TT2
    ASL      WV_TT0
    ROL      WV_TT1
    ROL      WV_TT2
    LDA      WV_TT0
    CLC
    ADC      WV_MBL
    LDA      WV_TT1
    ADC      WV_MBH
    STA      WV_TT1
    LDA      WV_TT2
    ADC      #$00
    STA      WV_TT2
    LDA      WV_TT1                 ; + 512: rounded
    CLC
    ADC      #$02
    STA      WV_TT1
    LDA      WV_TT2
    ADC      #$00
    LSR      A
    ROR      WV_TT1
    LSR      A
    ROR      WV_TT1
    CMP      #$00
    BNE      @most
    LDA      WV_TT1
    RTS
@most:
    LDA      #$FF
    RTS

; The count A times the cycles WV_MBL/WV_MBH added to the frame's (at most $FFFF).
cost_add:
    STA      WV_MA
@loop:
    LSR      WV_MA
    BCC      @shift
    LDA      WV_COSTL
    CLC
    ADC      WV_MBL
    STA      WV_COSTL
    LDA      WV_COSTH
    ADC      WV_MBH
    STA      WV_COSTH
    BCC      @shift
    LDA      #$FF
    STA      WV_COSTL
    STA      WV_COSTH
    RTS
@shift:
    ASL      WV_MBL
    ROL      WV_MBH
    LDA      WV_MA
    BNE      @loop
    RTS

; Firebrand's distance across to slot X (the fixed bank's $F117, a JMP in place of its first
; LDA $0328): with a margin, the game's 8-bit |dx| made 16-bit, $FF past 255 (an enemy in a
; margin can be more than 256 pixels away, the game's byte would wrap); the carry set when
; Firebrand is right of it. Within 255 pixels, or without a margin, the game's own result and
; flags (its byte wrapped).
wide_dx:
    LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    STA      WV_T0
    LDA      OBJ_X_PAGE
    SBC      OBJ_X_PAGE,X
    BCC      @left
    BEQ      @right
    LDA      WV_OM
    BEQ      @right
    LDA      #$FF                   ; past 255 on the right
    SEC
    RTS
@right:
    LDA      WV_T0
    SEC
    RTS
@left:
    CMP      #$FF
    BNE      @far_left
    LDA      WV_T0
    BNE      @near_left
@far_left:
    LDA      WV_OM
    BEQ      @near_left
    LDA      #$FF                   ; past 255 on the left
    CLC
    RTS
@near_left:
    LDA      WV_T0
    EOR      #$FF
    CLC
    ADC      #$01
    CLC
    RTS

; The block breaker's x on the screen (bank 12 $8B90, in place of LDA $0328,X / SEC / SBC $FC):
; with a margin, 16-bit: off the 4:3 screen it reads 0 (the game's CMP #$14 / BCC then skips it,
; as for an object at the screen's left edge). Without a margin the game's own byte.
wide_brk:
    LDA      OBJ_X,X
    SEC
    SBC      CAM_X
    STA      WV_T0
    LDA      OBJ_X_PAGE,X
    SBC      CAM_X_PAGE
    BEQ      @screen
    LDA      WV_OM
    BEQ      @screen
    LDA      #$00
    RTS
@screen:
    LDA      WV_T0
    RTS

; A shot's hit on enemy X (bank 12 $882A, in place of JSR $F478): with Firebrand's attacks 4:3
; and a margin, an enemy off the 4:3 screen is missed (the carry set, as $F478's miss): the game
; leaves such an enemy out of the collisions (its bit 7 of $04CC clear), the margin's marks it
; drawn. Otherwise the game's test.
wide_hit:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BEQ      @game
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_X,X
    SEC
    SBC      CAM_X
    LDA      OBJ_X_PAGE,X
    SBC      CAM_X_PAGE
    BEQ      @game
    SEC
    RTS
@game:
    JMP      HIT_TEST

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Gargoyle's Quest II (USA) widescreen hack pack.

Usage: python -I tools/build.py <Gargoyle's Quest II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/gargoylesquest2.rs).
"""

NAME = "Gargoyle's Quest II (USA) widescreen"
SOURCE_CRC = 0xF0E9971B         # Gargoyle's Quest II (USA), data without the header
# Red Arremer II (Japan): bank 10 four bytes earlier (its sprite build has no INC $95 / DEC $95:
# its first and last hooks take other instructions, below), the play loop 16 bytes later, the
# fixed bank's last routines 1042 bytes later; wide.s assembled with -D JAPAN for its calls.
JAPAN_PLACES = {
    (10, 0x8062): (10, 0x805E), (10, 0x822B): (10, 0x8227), (10, 0x807F): (10, 0x807B),
    (10, 0x80AD): (10, 0x80A9), (10, 0x8052): (10, 0x804E),
    0xF117: 0xF529, 0xF318: 0xF72A, 0xF521: 0xF933, 0xF692: 0xFAA4, 0xFF18: 0xFF48,
    0xFDD0: 0xFE00, 0xE408: 0xE418, 0xE380: 0xE390, 0xE388: 0xE398, 0xE3AE: 0xE3BE, 0xE479: 0xE489, 0xE49D: 0xE4AD,
}
# The hooks whose bytes differ in the Japanese build: (USA place) -> (its place, its bytes).
JAPAN_HOOKS = {
    (10, 0x8000): ((10, 0x8000), 'a9 00 8d 28 01'),     # LDA #$00 / STA $0128
    (10, 0x803F): ((10, 0x803D), 'a5 40 c9 03'),        # LDA $40 / CMP #$03
    0xE479: (0xE489, '20 48 ff'),                       # JSR $FF48, its wait for the frame
    0xFFFC: (0xFFFC, '00 fe'),                          # the reset vector, $FE00
    (12, 0x882A): ((12, 0x882A), '20 8a f8'),           # JSR $F88A, a shot's hit
    0xE311: (0xE321, '20 1e e0'),                       # JSR $E01E, the pause
}
# The builds: (name, region, places moved from the USA's, wide.s defines, hooks of other bytes).
BUILDS = {
    0xF0E9971B: (NAME, 'ntsc', {}, (), {}),
    # Europe: the USA's code at every place the hack uses (its sounds, speeds and text differ).
    0x86C495C6: ("Gargoyle's Quest II (Europe) widescreen", 'pal', {}, (), {}),
    0x530BCCB4: ('Red Arremer II (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',), JAPAN_HOOKS),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset vector: the margin asked for once, the reset going on on the game's own cycle.
    # Nothing else is in the core: with every option off the hack runs no code.
    (0xFFFC, 'd0 fd', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the play loop around the level select's
# hook and its door path, the dead debug code the level select runs, the list's spawn and its
# exits, the sprite build's paths the enemies' hooks go on to, the free slot and the removal.
CHECKS = [(0xFDD0, 0x08), (0xE380, 0x08), (0xE3AE, 0x02), (0xE49D, 0x41), (0xFF18, 0x03), ((13, 0xB5D1), 0x06),
          ((13, 0xB5DA), 0x09), ((10, 0x807F), 0x04), ((10, 0x80AD), 0x04), ((10, 0x8052), 0x04),
          (0xF521, 0x10), (0xF692, 0x05)]
# The components: (component, label, label_fr, hooks). margin_enemies is a widescreen option
# applied as a component: its hooks are not there with the option off (the original game).
AIDS = [
    # Enemies in the margins: the list's start and its entries' test (bank 13), the object loop
    # (bank 12), the sprite build's start, its x test, its sprites' x and its end (bank 10), and
    # Firebrand's two 8-bit distance tests made 16-bit (the fixed bank). The code reads the
    # asleep, grey, attacks, reserve and slotless options' bits.
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
        # The frame's settings: the NMI's frame count (INC $92 / LDX #$FF), on both of its paths.
        (0xC0E8, 'e6 92 a2 ff', lambda s: jsr(s['wide_nmi'])),
        ((13, 0xB520), 'a6 40 e0 03', lambda s: jsr(s['wide_list_start'])),
        ((13, 0xB584), '38 e5 fc', lambda s: jmp(s['wide_entry'])),
        ((12, 0x87E4), 'bc 00 03', lambda s: jsr(s['wide_loop'])),
        ((10, 0x8000), 'e6 95 a9 00', lambda s: jsr(s['wide_spr_start'])),
        ((10, 0x8062), 'bd 28 03', lambda s: jmp(s['wide_vis'])),
        ((10, 0x822B), 'a5 13 18 65 07 9d 03 02', lambda s: jsr(s['wide_spr_x'])),
        ((10, 0x803F), 'c6 95 a5 40', lambda s: jsr(s['wide_spr_end'])),
        (0xF117, 'ad 28 03', lambda s: jmp(s['wide_dx'])),
        (0xF318, '29 01', '29 ff'),
        # The block breaker's x on the screen made 16-bit (bank 12), a shot's hit on an enemy off
        # the 4:3 screen missed with Firebrand's attacks 4:3 (bank 12).
        ((12, 0x8B90), 'bd 28 03 38 e5 fc', lambda s: jsr(s['wide_brk'])),
        ((12, 0x882A), '20 78 f4', lambda s: jsr(s['wide_hit'])),
        # The pause (the play loop's JSR $E00E): marked, the margins' sprites kept while it runs.
        (0xE311, '20 0e e0', lambda s: jsr(s['wide_pause'])),
    ]),
    # No slowdown: the NMI's STX $90 / INX, after the core's settings: the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC0EC, '86 90 e8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's wait for the frame (JSR $FF18), its camera final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xE479, '20 18 ff', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the hurt state's DEC $38 (bank 12, the touch of an enemy or its
    # shot, the hurting floors $E0) and the touch's DEC $38 of the hurting kinds made LDA $38: the
    # hit knocks Firebrand back, his life kept. The floors of instant death ($F0) made hurting ones
    # (the play loop's INY to the dying state 6 at $E408 made a NOP: the hurt state 5).
    ('invincible', 'Invincible (hits and deadly floors only knock back)',
     'Invincible (coups et sols mortels : recul seulement)', [
        ((12, 0x8390), 'c6 38', 'a5 38'),
        ((12, 0x88F5), 'c6 38', 'a5 38'),
        (0xE408, 'c8', 'ea'),
    ]),
    # Level select: Select in play runs the game's dead debug code (next map, Left: previous).
    ('level_select', 'Level select (Select in play: next map, Left + Select: previous)',
     'Choix du niveau (Select en jeu : carte suivante, Gauche + Select : pr\u00e9c\u00e9dente)', [
        (0xE388, 'a5 b1 d0 22', lambda s: jsr(s['wide_level'])),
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
    name, region, moved, defines, other_hooks = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        if place in other_hooks:
            place, original = other_hooks[place]
        else:
            place = moved.get(place, place)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again at their columns.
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
