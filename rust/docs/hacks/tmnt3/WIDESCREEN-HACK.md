# Teenage Mutant Ninja Turtles III: The Manhattan Project (USA): the widescreen hack

This document describes completely the modification of *Teenage Mutant Ninja Turtles III: The
Manhattan Project (USA)* that Zaxnes ships as a built-in hack pack. The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `tmnt3wide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: several of
their names are wrong, see section 2). Addresses below are the CPU's while the code runs: the
disassembly shows every bank at `$8000` (and bank 30 at `$C000`), so its `L_8000` of bank 0 is
`$A000` here and its `L_D35C` of `bank_fixed.asm` is `$935C`.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Teenage Mutant Ninja Turtles III: The Manhattan Project (USA)*, MMC3, 256 KiB PRG, 256 KiB CHR |
| Source data (iNES header excluded) | CRC-32 `BB6D7949` |
| Pack | `tmnt3-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, hooks in banks 1, 6, 7, 11, 14, 30 and 31; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 1: the file's 8 KiB bank 30 fixed at `$8000`, 31 at `$E000`; the swapped
  banks go in pairs, an even bank at `$A000` and the next at `$C000` (`$8705`). The objects'
  loop runs with banks 0 and 1 there (`$8398`, `$FE94`).
- The game runs in its NMI (`$F814`): the sprites' DMA (`JSR $F8D1`), the scroll (`$F889`), the
  logic (`JSR $8000`: the mode `$20`, 6 the game, its state `$40` dispatched at `$F9BD`, `$0E`
  play), last the sprite build (`JSR $9300`, `$F856`). The main loop (`$F7F1`-`$F813`) stirs the
  random number `$43/$44` at each turn between two NMIs: the game's wait.
- A stage is loaded at `$C9E7` from the word at `$8F99 + 2 x $58`: the screen table `$86`, the
  blocks `$88`, their attributes `$8A`, the width `$8E` and height `$8F` in screens, the bank `$59`.
  A screen is 64 bytes, a 32x32 block per byte, 8 to a row; a block 16 tiles; the screens row by
  row, `$8E + 1` to a row (`$8DA9`).
- The camera is `$7C:$7B` across and `$7E:$7D` down (240 pixels to a screen); `$79`/`$7A` its move
  this frame. The nametables are stacked (horizontal mirroring): across, a ring of 256 pixels;
  the screen row's parity picks the nametable (`$CBB4`, `$FF` bit 1). The status bar is below the
  stage, from a split.
- **The objects**: 30 slots of the same tables, 30 bytes apart (`$0400`, `$041E`, ... `$0478` x,
  `$0496` y, `$04B4` height): slots 0-1 the turtles, 2-9 the enemies, the rest their throws and
  effects. An enemy has more tables indexed by its number e (0-7, slot e + 2): `$0529,e` its kind
  (0 free), `$0531,e` its step, `$0539,e` the high byte of its x, `$0541,e` of its y. Its place is
  16-bit and relative to the screen: the scroll moves every enemy (bank 1 `$DAE6`, the high byte
  of x put back to `$FF` from `$FE`, `$DB1A`), and one with a high byte not 0 is not drawn: bit 7
  of its `$0400` (set at `$DB64`; on the screen bit 7 is a copy of bit 5, its blink, `$DB6B`;
  bank 3 `$D333` the same). `ram.inc` calls `$047A` "x world" and `$0539` "x high world": they are
  the enemies' x on the screen, low and high.
- **The drawing**: the list of the objects to draw (`$9731`: a slot with a sprite `$041E` and bit
  7 of `$0400` clear), sorted by y; two passes (`$935C`, `$93C0`, the flicker) give each object's x
  `$0A`, an enemy's plus its drawing offset `$0667` (signed, its overflow tested: `$9369`,
  `$93CF`); the sprite loops (`$9661`, `$96CD`) add each sprite's offset and leave out a sprite
  past the screen's edge (`$96A7`, `$970B`). The turtles have their own loops (`$94B2`).
- **Where the enemies come from.** (1) The waves: a stage's list entry with bit 5 starts a script
  (`$0770`, tables `$AEDF`/`$AFDF`, run by bank 0 `$A31B`) that makes its enemies while fewer
  than its cap are alive (`$076F` against `$1A`, `$A323`). An enemy's first step (bank 1 `$DB99`,
  by the script's place mode `$076E`) puts it at x -1 or 257 (modes 1-3, `$DC2E`; mode 3 picks the
  side at random), or at `$0767` on the page left or right (`$DBE2`, `$DBFB`, the kinds from
  `$70`), above or below (modes 5-6) or on the screen (0, 4). There it waits, not drawn (its
  sprite 0), then walks in. (2) The stage's list (bank 0 `$A001`, index `$0766`): events at an
  exact camera position (`$0761/$0762` the camera, `$FE7B`; the compare `$A02B`-`$A03D` is equal
  only, a passed entry dropped at `$A042`): scroll locks (bit 3, `$A232`), waves (bit 5), objects
  (bit 6, `$A0A1`), each placed relative to the screen of that moment. Of its 116 object entries,
  26 are placed past the right edge (x 256 to 480) and 2 past the left one (x -257); of the right
  ones, 17 are the stage's props and hidden helpers (kinds from `$C0`: `$0402 = $A0` at `$A3A0`)
  and 9 enemies (kinds `$20`, `$35`, `$43`), the two left ones enemies of kind `$43`: made there at
  their camera, they walk in.
- **Off the screen**: an enemy keeps acting (its AI runs, it walks back in); the game sets its
  "entering" mode (`$DA55`-`$DA7F`), stops its attacks on the turtles (`$0631`, `$DAB5`) and ends
  its missile bit (`$DAAD`). The stage's objects from kind `$C0` are removed as soon as the scroll
  leaves them off the screen (bank 11 `$CEE1`, run for them at bank 1 `$DB93`).
- **Collisions** take only enemies on the screen: a turtle's blow (bank 14 `$AA6A`: the enemy's
  high byte 0), an enemy's attack on a turtle (`$A9ED`), a knocked or thrown enemy against the
  others (`$A7B6`: while its `$05C9,e` bit 7 is set; `$A8C7`: both high bytes 0).
- **The turtles**: x on 8 bits, kept in the screen (the camera follows them); health `$04F1,X`
  (X 0 and 1), dead when it goes below 0 (`$6A,X` bit 7-6). Buttons: `$F8` pressed this frame (A
  `$80`, B `$40`, Select `$20`, Start `$10`). The pause: Start in play (`$FDF9`, `$45`), ended by
  Start (`$FE22`-`$FE26`).
- **The end of a stage**: a boss's defeat sets the state `$40 = $0F`, `$41 = 0` (bank 10 `$A8E4`,
  bank 5 `$D0D2`, bank 4 `$A95A`): the turtle walks off, the clear and its bonus (`$11`), then the
  next stage (`$DA8F`, `$58` + 1).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/tmnt3.rs`): for each margin column, the world column under
  it read from the stage's screen table, blocks and attributes, the pointers in RAM. A row is kept
  only when 28 of its 32 visible columns are the stage's: the title, the menus, the cut scenes and
  the status bar keep empty margins.
- **The frame's settings** (`wide_pre`, the sprite build's start `$9300`, in place of
  `LDA $2B / BNE $92F8`): the margin asked for (248; it is also asked for at the reset, the vector
  `$FFFC` pointing to `wide_boot`); the high bytes kept per sprite page (`$5007` bit 5) and the
  page `$02` declared (`$500C`: its high bytes cleared, also for the menus' build `$92F8`, which
  draws no margin sprite); the objects' margin OM (the host's, at most 224; 0 with
  `margin_enemies` off); the overclock lines without `no_slowdown` (section 5); then the game's
  test of the menus' build.
- **Enemies in the margins** (`margin_enemies`, on). The enemies already live off the screen,
  16-bit and acting; only their drawing is cut. The list of the objects to draw (`$973A`, in place
  of `LDA $0400,X`; `wide_list`) takes an enemy (slots 2-9) whose bit 7 is set when it would be
  drawn on the screen (bit 5 clear, the high byte of y 0, its height on the screen as `$DA82`
  tests it) and its x within OM + 32 of the edge. Its place across (`$9369` and `$93CF`, in place
  of the offset's add and overflow test; `wide_obj`) is 16-bit; the other objects' high byte is 0
  (`$937E`, `$93DC`, `$9412`: `wide_obj0`, `wide_obj0b`, `wide_obj_end`). Each sprite's x
  (`$96A7`, `$970B`; `wide_sx`) is the object's 16-bit x plus the sprite's offset: on the screen
  the game's; in a margin of OM drawn, its high byte at `WIDE_SPRHI + 4n`; past it left out as the
  game leaves one out. A sprite of an object on the screen that overhangs the edge is drawn in the
  margin too. The flags stay the game's: an enemy in a margin acts and does not collide, as the
  original's off the screen. The stage's objects from kind `$C0` are kept within OM + 32 of the
  edge when the scroll leaves them (bank 11 `$CF15`, in place of `LDA $79 / BEQ $CF5B`;
  `wide_band`); past it the game's own test removes them.
- **Edge spawns** (`margin_edge_spawns`, on): the waves' places at the screen's edge (bank 1
  `$DC2E`, in place of the stores of x -1 or 257: `wide_edge`; `$DBB9`, in place of
  `LDA $0767 / STA $047A,X`: `wide_edge_page`) are pushed out by OM: x -1 - OM, 257 + OM, the
  page's `$0767` less or plus OM (not past -256 nor 511), and never out of the stage: the push is
  at most what keeps the enemy's x in the world (the camera's plus its own) from 0 to the end of
  the stage's `$8E + 1` screens (`edge_left`, `edge_right`). The enemy waits there, not drawn, as
  at the screen's edge, then walks in through the margin. The waves make as many enemies as without
  the option: the script's cap counts the living ones, wherever they are (section 5). With
  `margin_enemies` off (OM 0) the places are the game's.
- **The turtles' attacks** (`turtle_attacks_4_3`, on: the original's). A turtle fights with its
  hands and stays in the screen; what flies is an enemy it knocked or threw, a missile against the
  other enemies while its `$05C9,e` bit 7 is set. On, the game ends that bit as the enemy leaves
  the screen and takes only pairs on the screen. Off, the bit is kept while the enemy flies in a
  margin of OM (bank 1 `$DAAD`, in place of `LDA $05C9,X / AND #$7F`; `wide_thrown`) and the pair
  test (bank 14 `$A8C7`, in place of the three high-byte loads; `wide_pair`) takes two enemies of
  the same margin, their x's high bytes equal, so that the game's 8-bit distances are right: the
  thrown enemy knocks down the enemies there.
- **No slowdown** (component `no_slowdown`, on): the NMI's call at `$F822` (`JSR $F8D1`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Invincible** (component `invincible`): a player's health is `$04F1,X` (X 0 and 1). The
  file subtracts from it at four places, `SBC $04EF,X` (bank 6 `$A442` and `$AA3B`), `SBC #$08`
  (bank 7 `$D208`) and `SBC #$10` (bank 7 `$D85B`), and decrements it at two, the drains while a
  turtle is held (bank 6 `$AD0C`, `$B22E`, every 16 frames); its other stores set or refill it
  (bank 6 `$B8B0`, bank 7 `$C31B`, bank 8 `$AC94`, bank 11 `$C540`, bank 21 `$CF14`). The four
  subtractions' stores become `JSR wide_hit` (stored for the other objects, skipped for the
  players, the subtraction's flags kept), the two decrements `JSR wide_drain` (the same, the
  game's `BPL` then finding the health not below 0). The deaths of the code go through a health
  below 0: the 21 jumps to bank 6 `$A487` (those looked at, `$A640`, `$AAC3`, bank 7 `$D89E`,
  follow the health's test) and `$A44C`, `$AD12`, `$B231`. A fall off the bottom of the playfield
  still kills (bank 7 `$D826`: the turtle's y less its height past `$D6`). The game's own
  OPTION menu (below) sets the lives, not an invincibility; no other flag of the kind was found.
- **Smooth scrolling** (component `smooth_scroll`): the NMI's last call (`$F856`, `JSR $9300`),
  the frame's logic done, in play only (the mode `$20` 6, the state `$40` `$0E`, the play's own
  sprite build, `$2B` 0): the camera `$7B` reported with the nametable bit the game gives the PPU
  (`$FF` bit 0, 0 in the horizontal stages) as its high byte (the report wraps every 256 pixels as
  the PPU's scroll does), and down the world's y, `$7E` x 240 + `$7D`. Elsewhere the status 0.
- **Level select** (component `level_select`): the pause's test of Start (`$FE22`, in place of
  `AND #$10 / BEQ $FE21`; `wide_level`). Select pressed while paused (the game uses no Select in
  its pause) ends the pause as Start does and sets the state a boss's defeat gives (`$40 = $0F`,
  `$41 = 0`, `$46 = 0`): the turtle walks off, the stage's clear with its bonus, then the next
  stage. One press, one stage (`$F8` is the buttons pressed this frame). The game has a stage
  choice of its own, kept as it is: on the title's menu (mode `$20` 2, `$21` 3, `$8056`), Up Up
  Down Down Left Right Left Right A B (bank 12 `$A62C`, code 0 at `$A68A`, the only one the USA
  build takes: `$FFEF` 0; its other three are the Japanese build's) opens the OPTION menu (`$2E`
  1): SCENE (the stage, `$2D`, bank 19 `$D9D4`), the difficulty, the lives, the sound; the game
  then starts at that stage (`$D942`). It is reached by its code before a game; the aid adds the
  skip from a game in progress (the score, the lives and the turtle kept).

Not here, for this game:
- **Asleep enemies** (A3: `margin_freeze`, `margin_freeze_tint`): the game makes nothing ahead
  of its own edge, and the hack makes nothing earlier than the game. Every enemy appears at or
  just past the screen's edge: the waves at x -1 or 257 (bank 1 `$DC2E`, `$DBE2`, `$DBFB`), the
  list's 11 enemy entries placed past the right edge at x 256 to 288 at their camera; all of them
  then walk in, acting, as the original's (Kung Fu, Double Dragon II: every enemy comes at an
  edge). The list is not a read-ahead to move: its entries are events at an exact camera position
  (bank 0 `$A02B`-`$A03D`, a passed one dropped), mixed in one cursor `$0766` with the scroll
  locks and the waves they belong to, and an enemy entry places its object relative to the screen
  of that moment; the margins show these enemies from the frame the game makes them (drawn by
  `margin_enemies`), and the waves' from the wide edge (`margin_edge_spawns`). Nothing would sleep.
- **The reserve and slotless sleepers** (A6: `margin_reserve`, `margin_freeze_slotless`): the hack
  makes no enemy of its own and takes no slot: the edge spawns move the game's own enemies, the
  wave scripts keep their cap of living enemies (`$076F` against `$1A`, bank 0 `$A323`) and the
  list makes its entries in the game's eight slots at the game's moment, as the original. There is
  nothing for a reserve to hold, and no sleeper to take out of a slot.
- **The Japanese build** (*Teenage Mutant Ninja Turtles 2: The Manhattan Project*, `[Japan][!!]`,
  data CRC `490E8A4C`, A12): looked at (Hackset). Banks 0-29 keep the hooks of banks 1, 6, 7, 11
  and 14 at the same places, but its fixed banks differ: bank 30's sprite build is 115 bytes
  earlier (`$973A` at `$96C7`, `$9369` at `$92F6`, `$96A7` at `$9634`...) and its `$9300`, `$9412`,
  the reset vector, the NMI's calls (`$F822`, `$F856`) and its checks are not found as such; bank
  31's code moved by 227 to 255 bytes (`$FE22` at `$FF21`, `$F7A8` at `$F88B`). It needs a pack of
  its own places, its RAM names checked, and the decoder's tables with its CRC: not done yet.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies off the screen drawn in the margins (up to 224 pixels); the stage's objects kept within the wide view when the scroll leaves them |
| `margin_edge_spawns` | 8 | on | the waves' enemies made at the wide view's edge instead of the screen's: they walk in through the margin |
| `turtle_attacks_4_3` | 7 | on | a knocked or thrown enemy stops being a missile at the screen's edge (off: it flies on into the margin and knocks down the enemies there) |
| `invincible` | 1 | off | a hit or a hold takes nothing from the turtles' health (a fall off the bottom still kills) |
| `level_select` | 4 | off | pause, then Select: the stage ends the game's way, on to the next |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes, in play |

With a margin of 0, or `margin_enemies` off, every enemy test gives the game's own result: the
original game but for the random number's timing (section 5).

## 5. Checks

All runs from power-on with the same scripted inputs (title, one turtle, Leo), probe
`tmnt3wide/probes`.

- **The margins** in stage 1 (the beach), walking right: both margins the stage, joined to the
  centre without a seam, the status bar without margins.
- **Enemies in the margins** (M = 128): the first wave at camera `$80`, its Foot soldiers drawn
  walking in from the left margin (x -73 at frame 1880, drawn at 55 of the 512-pixel picture) and
  from the right one (x 357, drawn at 485), their sprites cut where they cross 4:3 no more. Through
  every stage with the level select (14 stages, M = 128): enemies drawn in both margins, no
  stray sprite in the menus, the clears and the cut scenes.
- **Edge spawns** (M = 128, 6000 frames of play into the first waves): the waves' enemies made at
  x 385 (257 + OM) and -128 instead of 257 and -1, waiting there not drawn, then walking in; at the
  first wave the camera is at 128, so the left push stops at the stage's start (x -128, the
  world's 0; M = 248: 481 and -128); the births in the enemies' slots (`$0529,e` from 0): 17 with the option and 17 without it
  (invincible on in both, the turtle lives on into the next wave), 15 with every option off as
  without the pack.
- **The turtles' attacks**: an enemy in the right margin (x 320) given the missile bit keeps it
  with the option off (`$05CD = $80` after `$DAAD`) and loses it with the option on (0, as the
  original's).
- **Invincible** (stage 1, M = 128, the turtle standing in the first wave for 3400 frames): the
  health stays `$7F`; without the option it goes down to `$14` and the turtle dies (`$6A` `$C3`)
  in the same run.
- **Level select**: paused at frame 1700 in stage 1, Select at 1730: the state `$0F` at 1740, the
  clear at 2200, stage 2 (`$58` 1) played at 2900; then the stages in a row up to stage 11 (`$58`
  10) in one run of 20000 frames. The game's own OPTION menu: the code entered on the title's menu
  at frames 460-514 gives `$2E` 1, the OPTION menu shown at frame 1800.
- **Smooth scrolling** (`SMOOTHLOG`, stage 1, M = 128): 128 moving frames, the reported camera
  the playfield's scroll on all (offset 0); nothing reported on the 1427 frames of the title, the
  menus and the stage's start.
- **CPU time.** Without `no_slowdown`, the hack asks for HACK_LINES_0 = 6 lines without an objects'
  margin and HACK_LINES = 24 with one (Zaxnes ends them at the game's wait, `idle_loop`
  `$F7F1`-`$F813`). The game's frame counter `$23` after 2400 frames from power-on (the title, the
  menus, the first wave, walking): `$5B` without the pack; with it, options off, at margin 0 and
  128 alike: `$5B` with 0 lines, `$5A` with 4, `$5B` with 6, `$5C` with 8 and 12; with the objects'
  margin (`margin_enemies` and the edge spawns on): `$5B` at M = 128 and `$5C` at M = 248 with 16,
  20 and 24 lines (with 8: `$58`). The count also moves with the random number (the enemies'
  choices, and so the work of a frame, differ run to run): the lines are chosen so that the hack
  never lags more than the original over the run. The fast path of `wide_sx` without a margin is
  the game's own add and test.
- **Parity** (options off, margin 0, against the ROM without the pack, 2400 frames): the frame
  counter the same (`$5B`); the enemies' births in 6000 frames the same (15). The RAM differs by the random number `$43/$44` and what the enemies
  then choose with it: the hack's hooks run in the NMI, so the main loop turns a few times less
  between two NMIs (REQUIREMENTS.md D11, as Castlevania III, Contra). With every option off the
  hooks still run their test of the option; at margin 0 every test gives the game's result.
- **Other builds**: the Japanese *Teenage Mutant Ninja Turtles 2* is not done yet (section 3).

### A. `src/wide.s`

```asm
; Teenage Mutant Ninja Turtles III: The Manhattan Project (USA) widescreen hack: the code the
; patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tmnt3.rs): the stage's
; screens, from the game's own layouts.
;
; The game runs in its NMI ($F814); between two NMIs the main loop ($F7F1) stirs the random
; number $43/$44 at each turn. The enemies' code below runs each frame in the NMI (hooks of the
; core, their options' bits read by the code): it takes cycles of the NMI, so the main loop turns
; a few times less and the random numbers differ from the original's (as in Castlevania III,
; Contra: REQUIREMENTS.md D11); with no objects' margin every test gives the game's own result.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n (+1: bit 0 greyed)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 224           ; the objects' margin: the game keeps an enemy's x on 16 bits,
                                ; relative to the screen, never below -256 (bank 1 $DB1A)
.ifndef HACK_LINES
HACK_LINES      = 24            ; with the objects' margin (measured: section 5 of the doc)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 6             ; without the objects' margin (measured: section 5 of the doc)
.endif

; The game.
RESET_GO        = $F7AA         ; the reset after its SEI and CLD
NMI_DMA         = $F8D1         ; the NMI's call the no_slowdown hook goes on to
NMI_LAST        = $9300         ; the NMI's last call (its logic done), the bank at $8000
CAMERA_X        = $7B           ; the camera across, pixels
CAMERA_X_HIGH   = $7C
CAMERA_Y        = $7D           ; the camera down: pixels in the screen, screens of 240
CAMERA_Y_HIGH   = $7E
GAME_MODE       = $20           ; the game's mode: 6 the game (title, menus, cut scenes before)
MODE_GAME       = $06
GAME_STATE      = $40           ; the game's state in it ($F9BD): $0E play, $0F the stage's end
STATE_PLAY      = $0E
STATE_END       = $0F
SCROLL_STEP     = $79           ; the camera's move this frame across (signed)
HEALTH          = $04F1         ; the objects' health, the players' first
PPU_CTRL        = $FF           ; the game's copy of $2000: its bit 0 the nametable across
MENU_FLAG       = $2B           ; not 0: the menus' sprite build (title, maps, scenes)
MENU_BUILD      = $92F8         ; the menus' sprite build
OBJ_LIST        = $9731         ; the list of the objects to draw ($B0, $18 of them)
SPRITE_PAGE     = $02           ; the game's sprite page (OAM DMA from $0200)

; The objects: 30 slots of the same tables (0-1 the players, 2-9 the enemies, the rest the
; players' and enemies' throws and effects). An enemy's tables indexed by its number e (0-7,
; slot e + 2) at $047A,e, $0539,e... are the slot's at $0478 + slot, $0537 + slot.
OBJ_FLAGS       = $0400         ; bit 7 not drawn; bit 5 hidden (a blink), bit 7 its copy on the screen
OBJ_X           = $0478         ; x relative to the screen, low byte
OBJ_Y           = $0496         ; y, its low byte
OBJ_Z           = $04B4         ; the height above the ground
OBJ_XHI         = $0537         ; an enemy's x, high byte (0 on the screen, $FF left, 1 right)
OBJ_YHI         = $053F         ; an enemy's y, high byte
OBJ_ZHI         = $0547         ; an enemy's height, high byte
OBJ_MODE        = $05CF         ; an enemy's mode: bit 6 its height counted in its y
OBJ_CENTRE      = $0667         ; an enemy's drawing offset across (signed)

; The hack's RAM.
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_BAND         = EXT + $201    ; OM + 32: an enemy's place drawn from (its sprites clipped)
WV_OHI          = EXT + $202    ; the object being drawn: its x's high byte
WV_LO           = EXT + $203    ; scratch
WV_HI           = EXT + $204

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $F7A8): the game's SEI and CLD, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (LDA 4, BPL 3); this path
; takes 14 cycles more than the game's SEI and CLD (the stores 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_GO

; No slowdown (the component no_slowdown): the NMI's call before the sprites' DMA ($F822, in
; place of JSR $F8D1): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_DMA

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($F856, in place of
; JSR $9300), the frame's logic done: the camera the next frame is scrolled to, its high bit
; the one the game gives the PPU, $FF bit 0 (0 in the horizontal stages: the nametables are
; stacked, across a ring of 256 pixels; the report wraps there as the PPU's scroll does, which
; is what Zaxnes compares it with: reporting $7C put it 256 pixels off the playfield).
; In play only (the game's mode $20 6, its state $40 $0E, the play's own sprite build, $2B 0):
; the title, the menus, the cut scenes, the stage's start and end report nothing. Down, the
; world's y: $7E screens of 240 plus $7D (the stages that scroll down and up).
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      GAME_MODE
    CMP      #MODE_GAME
    BNE      @none
    LDA      GAME_STATE
    CMP      #STATE_PLAY
    BNE      @none
    LDA      MENU_FLAG
    BNE      @none
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      PPU_CTRL               ; the high bit the PPU scrolls with (the nametable across)
    AND      #$01
    STA      REPORT + 2
    LDA      CAMERA_Y_HIGH          ; y = $7E x 240 + $7D = $7E x 256 - $7E x 16 + $7D
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO
    LDA      CAMERA_Y_HIGH
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_HI
    LDA      REPORT + 4
    SEC
    SBC      WV_LO
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      WV_HI
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      CAMERA_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      #$05                   ; x and y
    BNE      :+
@none:
    LDA      #$00                   ; nothing known this frame
:   STA      REPORT
    JMP      NMI_LAST

; Invincible (the component invincible): the stores of a player's health after a hit (bank 6
; $A449 and $AA44, bank 7 $D214 and $D861, in place of STA $04F1,X): kept for the other objects,
; skipped for the players (X 0 and 1). The flags of the game's subtraction are kept for the code
; after.
wide_hit:
    PHP
    CPX      #$02
    BCC      @player
    PLP
    STA      HEALTH,X
    RTS
@player:
    PLP
    RTS

; The drains of a player's health while held (bank 6 $AD0C, every 16 frames of $050B,X, and
; $B22E, every 16 frames of $23; in place of DEC $04F1,X): skipped for the players, the game's
; BPL then finding it not below 0 (N clear); the others' kept, with their flags.
wide_drain:
    CPX      #$02
    BCC      :+
    DEC      HEALTH,X
    RTS
:   LDA      #$00
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies).
;
; The game keeps an enemy's place on 16 bits relative to the screen (x $0539,e:$047A,e, y
; $0541,e:$0498,e): the scroll moves it (bank 1 $DAE6), and an enemy with a high byte of x or y
; not 0 is not drawn (bit 7 of its $0402,e, set at $DB64; bit 5 is its blink, copied to bit 7
; on the screen at $DB6B). Its collisions and attacks test the high bytes (no hit off the screen).
; The hack draws the enemies of the margins: the list of the objects to draw takes them, their
; sprites get 16-bit x's, their high bytes in WIDE_SPRHI. The flags stay the game's: an enemy in
; a margin acts as the original's off the screen.

; OM: the host's margin, at most OM_MAX; 0 with margin_enemies off or no margin: the original.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   RTS

; The NMI's last call, the sprite build ($9300, in place of LDA $2B / BNE $92F8): the frame's
; settings, the high bytes of the sprite page cleared (by either build), then the game's test of
; the menus' build.
wide_pre:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$20                   ; the high bytes kept per sprite page: a lag frame shows the
    STA      WIDE_LAYOUT            ; page with the ones it was built with
    LDA      #SPRITE_PAGE           ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    JSR      objects_margin
    STA      WV_OM
    CLC
    ADC      #32
    BCC      :+
    LDA      #$FF
:   STA      WV_BAND
    LDA      #$00
    STA      WV_OHI
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), the lines that pay for
    AND      #OPT_NO_SLOWDOWN       ; the hack's work: HACK_LINES with the objects' margin,
    BNE      :++                    ; HACK_LINES_0 without (Zaxnes ends them at the game's wait)
    LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      MENU_FLAG
    BEQ      :+
    PLA                             ; the menus: their own build, from the game's caller
    PLA
    JMP      MENU_BUILD
:   RTS

; The list of the objects to draw (bank 30 $973A, in place of LDA $0400,X; the game's BMI
; skips the object when N is set): an enemy of a margin (slots 2-9) is drawn when it would be on
; the screen (bit 5 clear, its y's high byte 0, its height on the screen as $DA82 tests it) and
; its x within OM + 32 of the screen's edge. X and Y kept.
wide_list:
    LDA      OBJ_FLAGS,X
    BPL      @done                  ; drawn by the game
    CPX      #$02
    BCC      @hide
    CPX      #$0A
    BCS      @hide
    LDA      WV_OM
    BEQ      @hide
    LDA      OBJ_FLAGS,X
    AND      #$20
    BNE      @hide
    LDA      OBJ_YHI,X
    BNE      @hide
    LDA      OBJ_MODE,X
    AND      #$40
    BEQ      :+
    LDA      OBJ_Y,X                ; y less the height, on the screen
    CMP      OBJ_Z,X
    LDA      OBJ_YHI,X
    SBC      OBJ_ZHI,X
    BNE      @hide
:   LDA      OBJ_XHI,X
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      OBJ_X,X                ; left: x - 256 >= -(OM + 32)
    CLC
    ADC      WV_BAND
    BCC      @hide
    BCS      @show
@right:
    LDA      OBJ_X,X                ; right: x - 256 < OM + 32
    CMP      WV_BAND
    BCS      @hide
@show:
    LDA      #$00                   ; N clear: drawn
    RTS
@hide:
    LDA      #$80                   ; N set: skipped, as the game skips it
@done:
    RTS

; An enemy's place across (bank 30 $9369 and $93CF, in place of ADC $0667,Y / STA $0A /
; ROR A / EOR $0667,Y): its x plus its drawing offset, on 16 bits; the low byte in $0A, the high
; one kept for its sprites. N set when it is not drawn: past the screen's edge as the game's test
; (its overflow), in a margin of OM drawn. A is the x's low byte, the carry clear; Y the slot.
wide_obj:
    STA      WV_LO
    LDA      #$00
    STA      WV_HI
    LDA      OBJ_CENTRE,Y
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_LO
    STA      $0A
    LDA      OBJ_XHI,Y
    ADC      WV_HI
    STA      WV_OHI
    BEQ      @shown
    LDX      WV_OM                  ; X is the game's index in the list: kept
    BEQ      @hidden
    CMP      #$01
    BEQ      @shown
    CMP      #$FF
    BEQ      @shown
@hidden:
    LDX      $0D
    LDA      #$80
    RTS
@shown:
    LDX      $0D
    LDA      #$00
    RTS

; The other objects' place (bank 30 $937E, in place of STA $0A / AND #$40 / CMP $1A; $93DC in
; place of STA $0A / LDA $0496,Y; $9412 after the objects, in place of LDA $23 / AND #$01): on
; the screen, x's high byte 0.
wide_obj0:
    STA      $0A
    LDA      #$00
    STA      WV_OHI
    LDA      $0A
    AND      #$40
    CMP      $1A
    RTS

wide_obj0b:
    STA      $0A
    LDA      #$00
    STA      WV_OHI
    LDA      OBJ_Y,Y
    RTS

wide_obj_end:
    LDA      #$00
    STA      WV_OHI
    LDA      $23
    AND      #$01
    RTS

; A sprite's x (bank 30 $96A7 and $970B, in place of the game's add of the object's x $0A and
; its test of the carry): the object's 16-bit x plus the sprite's signed offset A (the carry
; clear). On the screen: the carry clear, A the x. In a margin of OM: the same, its high byte
; written at WIDE_SPRHI. Past it: the carry set, the sprite left out
; as the game leaves out one past the screen's edge. X is the sprite's place in the page, kept,
; and Y.
wide_sx:
    PHA
    LDA      WV_OM                  ; no objects' margin, the object on the screen: the game's
    ORA      WV_OHI                 ; own add and test (its carry clear here)
    BNE      @wide
    PLA
    BPL      @positive
    ADC      $0A                    ; to the left: drawn when the add carries
    BCC      @out
    CLC
    RTS
@positive:
    ADC      $0A                    ; to the right: drawn when it does not
    RTS
@wide:
    PLA
    STA      WV_LO
    LDA      #$00
    STA      WV_HI
    LDA      WV_LO
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      $0A
    STA      WV_LO
    LDA      WV_OHI
    ADC      WV_HI
    BEQ      @screen
    STA      WV_HI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO                  ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @margin
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @out
@margin:
    LDA      WV_HI
    STA      WIDE_SPRHI,X
@screen:
    LDA      WV_LO
    CLC
    RTS
@out:
    SEC
    RTS

; The stage's objects from kind $C0 on (props, hazards, the hidden helpers) are removed as soon
; as the scroll leaves them off the screen (bank 11 $CEE1, run by bank 1 $DB93 for them alone):
; past the screen's edge on the side the camera moves away from ($CF15-$CF27). The band moves out
; to the wide view's (bank 11 $CF15, in place of LDA $79 / BEQ $CF5B): an object still within
; OM + 32 of the edge is kept; past it, the game's own test. X is the enemy's number.
wide_band:
    LDA      WV_OM
    BEQ      @game
    LDA      ENEMY_XHI,X
    CMP      #$FF
    BNE      @right
    LDA      ENEMY_X,X              ; left: x - 256 >= -(OM + 32)
    CLC
    ADC      WV_BAND
    BCS      @keep
    BCC      @game
@right:
    CMP      #$01
    BNE      @game
    LDA      ENEMY_X,X              ; right: x - 256 < OM + 32
    CMP      WV_BAND
    BCC      @keep
@game:
    LDA      SCROLL_STEP            ; the game's: no move across, kept; else its N for $CF19
    BEQ      @keep
    RTS
@keep:
    PLA                             ; kept: back from $CEE1 (its RTS at $CF5B)
    PLA
    RTS

; ---------------------------------------------------------------------------------------------
; The turtles' attacks (turtle_attacks_4_3, on: the original's). The turtles fight with their
; hands: a turtle (slots 0-1, x on 8 bits, kept in the screen) hits only an enemy on the screen
; (bank 14 $AA6A tests its high byte). What flies is an enemy a turtle knocked or threw: while
; its $05C9,e bit 7 is set it is a missile against the other enemies (bank 14 $A7B6, $A86A), on
; the screen only ($A8C7: both high bytes 0), and the game ends it as it leaves the screen (bank 1
; $DAAD). Off, a thrown enemy flies on into a margin of OM (its bit kept there) and knocks down
; the enemies of the same margin: the pair is taken when their x's high bytes are equal, so that
; the game's 8-bit distances are right.

OPT_ATTACKS_4_3 = $80           ; bit 7: turtle_attacks_4_3
ENEMY_THROWN    = $05C9         ; bit 7: the enemy flies, a missile (indexed by its number)
ENEMY_BUSY      = $0629         ; not 0: the enemy cannot be hit

; The objects' margin for the thrown enemies: OM with turtle_attacks_4_3 off, 0 on.
attack_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      WV_OM
    RTS

; An enemy off the screen (bank 1 $DAAD, in place of LDA $05C9,X / AND #$7F): its missile bit
; cleared, as the game's, unless it flies in a margin of the attacks' margin.
wide_thrown:
    JSR      attack_margin
    BEQ      @clear
    STA      WV_LO
    LDA      ENEMY_XHI,X
    CMP      #$FF
    BNE      @right
    LDA      ENEMY_X,X              ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_LO
    BCS      @keep
    BCC      @clear
@right:
    CMP      #$01
    BNE      @clear
    LDA      ENEMY_X,X              ; right: x - 256 < OM
    CMP      WV_LO
    BCC      @keep
@clear:
    LDA      ENEMY_THROWN,X
    AND      #$7F
    RTS
@keep:
    LDA      ENEMY_THROWN,X
    RTS

; The missile's pair (bank 14 $A8C7, in place of LDA $0539,X / ORA $0539,Y / ORA $0629,Y; the
; game's BNE skips the pair when Z is clear): X the thrown enemy, Y the other.
wide_pair:
    LDA      ENEMY_XHI,X
    ORA      ENEMY_XHI,Y
    ORA      ENEMY_BUSY,Y
    BEQ      @done                  ; the game's: both on the screen
    JSR      attack_margin
    BEQ      @no
    LDA      ENEMY_BUSY,Y
    BNE      @done
    LDA      ENEMY_XHI,X            ; the same margin
    CMP      ENEMY_XHI,Y
    RTS
@no:
    LDA      #$01
@done:
    RTS

; ---------------------------------------------------------------------------------------------
; Level select (the component level_select): the pause's test of Start (bank 31 $FE22, in
; place of AND #$10 / BEQ $FE21; A the buttons pressed this frame, $F8, the game paused).
; Select pressed while paused ends the stage the game's own way: the pause ended as Start ends
; it ($FE26), then the state a boss's defeat gives ($40 = $0F, $41 = 0, as bank 10 $A8E4 and the
; other bosses do): the turtle walks off, the stage's clear and its bonus, then the next stage
; ($DA8F). The game uses no Select in the pause.
PAD_SELECT      = $20
PAD_START       = $10
GAME_STEP       = $41
BOSS_STATE      = $46

wide_level:
    STA      WV_LO
    AND      #PAD_SELECT
    BEQ      @start
    LDA      #STATE_END
    STA      GAME_STATE
    LDA      #$00
    STA      GAME_STEP
    STA      BOSS_STATE
    RTS                             ; on to the game's end of the pause ($FE26)
@start:
    LDA      WV_LO
    AND      #PAD_START
    BNE      :+
    PLA                             ; neither: the game's BEQ $FE21 (its RTS)
    PLA
:   RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The waves of a stage's scripts ($AEDF/$AFDF, run by bank 0
; $A31B) make their enemies at the screen's edge: the enemy's first step (bank 1 $DB99, by the
; script's place mode $076E) puts it at x -1 or 257 (modes 1-3, $DC2E; mode 3 picks the side
; at random), or at $0767 on the page left or right ($DBE2, $DBFB) for the kinds from $70 on.
; There it waits, not drawn, then walks in. With the option the place is pushed out by OM to
; the wide view's edge: the enemy walks in through the margin.

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns
SPAWN_X         = $0767         ; the script's place across, its low byte
STAGE_WIDTH     = $8E           ; the stage's last screen across (its rows: $8E + 1)
WV_TMP          = EXT + $206    ; scratch
ENEMY_X         = $047A         ; the enemy's x, indexed by its number (X)
ENEMY_XHI       = $0539

; The push: OM with margin_edge_spawns on, 0 otherwise.
edge_margin:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    JMP      objects_margin
:   RTS

; The push to the left of an enemy at x = -WV_LO (WV_LO 1 to 256, WV_HI its high byte): the edge
; margin, at most the camera less WV_LO, so that the enemy stays in the stage (its x in the world,
; the camera's plus its own, not below 0). In A.
edge_left:
    LDA      CAMERA_X               ; the room: camera - WV_HI:WV_LO
    SEC
    SBC      WV_LO
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    SBC      WV_HI
    BCC      @none                  ; the camera nearer the stage's start than that
    BNE      @margin                ; 256 and more
    JSR      edge_margin
    CMP      WV_LO
    BCC      :+
    LDA      WV_LO
:   RTS
@margin:
    JMP      edge_margin
@none:
    LDA      #$00
    RTS

; The push to the right of an enemy at x = 256 + WV_LO (WV_LO 0 to 255): the edge margin, at most
; the room to the stage's end, ($8E + 1) screens (the stage's rows of screens, $8DA9), so that its
; x in the world stays below it. In A.
edge_right:
    LDA      #$00                   ; the room: ($8E + 1) x 256 - camera - 257 - WV_LO
    SEC
    SBC      CAMERA_X
    STA      WV_HI                  ; (the low byte, kept in WV_HI for now)
    LDA      STAGE_WIDTH
    SBC      CAMERA_X_HIGH          ; + 1 - 1: the 256 of the screen's own width
    STA      WV_TMP
    LDA      WV_HI
    SEC
    SBC      #$01
    STA      WV_HI
    LDA      WV_TMP
    SBC      #$00
    STA      WV_TMP
    LDA      WV_HI
    SEC
    SBC      WV_LO
    STA      WV_LO
    LDA      WV_TMP
    SBC      #$00
    BCC      @none
    BNE      @margin
    JSR      edge_margin
    CMP      WV_LO
    BCC      :+
    LDA      WV_LO
:   RTS
@margin:
    JMP      edge_margin
@none:
    LDA      #$00
    RTS

; Modes 1-3 (bank 1 $DC2E, in place of STA $047A,X / STA $0539,X): A is $FF (x -1) or 1 (x
; 257, A its two bytes); pushed out by the edge margin, the enemy kept in the stage.
wide_edge:
    CMP      #$01
    BEQ      @right
    STA      ENEMY_XHI,X            ; left: -1 - E
    STA      ENEMY_X,X
    LDA      #$01
    STA      WV_LO
    LDA      #$00
    STA      WV_HI
    JSR      edge_left
    STA      WV_LO
    LDA      ENEMY_X,X
    SEC
    SBC      WV_LO
    STA      ENEMY_X,X
    RTS
@right:
    STA      ENEMY_XHI,X            ; right: 257 + E
    LDA      #$01
    STA      WV_LO
    JSR      edge_right
    CLC
    ADC      #$01
    STA      ENEMY_X,X
    RTS

; The kinds from $70 on (bank 1 $DBB9, in place of LDA $0767 / STA $047A,X): x $0767 on the
; page the mode set ($0539,X $FF left, 1 right, 0 on the screen: kept), pushed out on a side, the
; enemy kept in the stage (and on its page: not below -256, not past 511).
wide_edge_page:
    LDA      ENEMY_XHI,X
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @screen
    LDA      #$00                   ; left: $FF:$0767 = -(256 - $0767)
    SEC
    SBC      SPAWN_X
    STA      WV_LO
    LDA      #$01
    SBC      #$00
    STA      WV_HI
    JSR      edge_left
    STA      WV_LO
    LDA      SPAWN_X
    SEC
    SBC      WV_LO
    BCS      @store
    LDA      #$00
    BEQ      @store
@right:
    LDA      SPAWN_X                ; right: 1:$0767 = 256 + $0767
    STA      WV_LO
    JSR      edge_right
    CLC
    ADC      SPAWN_X
    BCC      @store
    LDA      #$FF
    BNE      @store
@screen:
    LDA      SPAWN_X
@store:
    STA      ENEMY_X,X
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Teenage Mutant Ninja Turtles III: The Manhattan Project (USA) widescreen hack pack.

Usage: python -I tools/build.py <Teenage Mutant Ninja Turtles III (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 1: the file's bank 30 fixed at $8000, 31 at $E000; the disassembly's bank_fixed.asm shows
bank 30 at $C000). A hook's place is written here as an 8 KiB bank of the file and a CPU address;
the pack counts in 16 KiB banks, of which only the low 14 bits of the address are the offset, so
an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's bytes it
replaces, checked by Zaxnes before it applies them, with checks of the game's code the hack
relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for
$2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the
ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/tmnt3.rs), from the
game's own screen layouts.
"""

NAME = 'Teenage Mutant Ninja Turtles III (USA) widescreen'
SOURCE_CRC = 0xBB6D7949         # TMNT III: The Manhattan Project (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0xBB6D7949: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000
LOW = 0x1E                      # the bank fixed at $8000 (PRG mode 1)

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (8 KiB bank, CPU
# address). The reset vector: the reset goes through the hack's code first (the margin asked for
# at once, the reset's wait ending on the game's own cycle); then the enemies' hooks, each frame
# (src/wide.s: with no objects' margin every one gives the game's own result).
def rel(at, target):
    """A branch's offset byte from the branch at `at` (2 bytes) to `target`."""
    d = target - (at + 2)
    assert -128 <= d <= 127, (hex(at), hex(target))
    return d & 0xFF


HOOKS = [
    ((FIXED, 0xFFFC), 'a8 f7', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The sprite build's start (LDA $2B / BNE $92F8): the frame's settings, the page's high bytes.
    ((LOW, 0x9300), 'a5 2b d0 f4', lambda s: jsr(s['wide_pre']) + bytes([NOP])),
    # The list of the objects to draw: the enemies of the margins taken.
    ((LOW, 0x973A), 'bd 00 04', lambda s: jsr(s['wide_list'])),
    # An enemy's place across, the build's two passes (ADC $0667,Y / STA $0A / ROR A /
    # EOR $0667,Y / BMI): on 16 bits.
    ((LOW, 0x9369), '79 67 06 85 0a 6a 59 67 06 30 40',
     lambda s: jsr(s['wide_obj']) + bytes([0x30, rel(0x936C, 0x93B4)]) + jmp(0x9374)),
    ((LOW, 0x93CF), '79 67 06 85 0a 6a 59 67 06 30 30 10 02',
     lambda s: jsr(s['wide_obj']) + bytes([0x30, rel(0x93D2, 0x940A), 0xB9, 0x96, 0x04])
     + jmp(0x93E1)),
    # The other objects' place: their x's high byte 0.
    ((LOW, 0x937E), '85 0a 29 40 c5 1a', lambda s: jsr(s['wide_obj0'])),
    ((LOW, 0x93DC), '85 0a b9 96 04', lambda s: jsr(s['wide_obj0b'])),
    ((LOW, 0x9412), 'a5 23 29 01', lambda s: jsr(s['wide_obj_end'])),
    # A sprite's x, the objects' two sprite loops (BPL / ADC $0A / BCx / ADC $0A / BCS): on 16
    # bits, then the game's store or skip.
    ((LOW, 0x96A7), '10 06 65 0a 90 11 b0 04 65 0a b0 0b',
     lambda s: jsr(s['wide_sx']) + bytes([0xB0, rel(0x96AA, 0x96BE), 0x90, rel(0x96AC, 0x96B3)])),
    ((LOW, 0x970B), '10 06 65 0a b0 06 90 0f 65 0a b0 0b',
     lambda s: jsr(s['wide_sx']) + bytes([0xB0, rel(0x970E, 0x9722), 0x90, rel(0x9710, 0x9717)])),
    # Edge spawns: the script waves' places at the screen's edge (bank 1, the enemy's first step).
    ((0x01, 0xDC2E), '9d 7a 04 9d 39 05', lambda s: jsr(s['wide_edge'])),
    ((0x01, 0xDBB9), 'ad 67 07 9d 7a 04', lambda s: jsr(s['wide_edge_page'])),
    # The removal of the stage's objects (kinds from $C0) the scroll leaves: the wide view's band.
    ((0x0B, 0xCF15), 'a5 79 f0 42', lambda s: jsr(s['wide_band'])),
    # The turtles' attacks: a thrown enemy's missile bit off the screen, the missile's pair test.
    ((0x01, 0xDAAD), 'bd c9 05 29 7f', lambda s: jsr(s['wide_thrown'])),
    ((0x0E, 0xA8C7), 'bd 39 05 19 39 05 19 29 06 d0 f0',
     lambda s: jsr(s['wide_pair']) + bytes([0xD0, rel(0xA8CA, 0xA8C2)]) + jmp(0xA8D2)),
]
# The game's code the hack relies on: (place, length): the reset's start and its first wait, the
# NMI's calls around the aids' hooks, and the places the hooks go on to or jump to: the menus'
# sprite build, the list of the objects to draw and the build's passes, the sprite loops' store
# and next sprite, the missile's pair test, the removal test's two ends, the end of the pause.
CHECKS = [((FIXED, 0xF7A8), 0x1C), ((FIXED, 0xF825), 0x08), ((FIXED, 0xF859), 0x0F),
          ((FIXED, 0xF8D1), 0x07), ((LOW, 0x9300), 0x01),
          ((LOW, 0x92F8), 0x03), ((LOW, 0x9731), 0x04), ((LOW, 0x9374), 0x02),
          ((LOW, 0x93B4), 0x02), ((LOW, 0x940A), 0x02), ((LOW, 0x93E1), 0x02),
          ((LOW, 0x96B3), 0x03), ((LOW, 0x96BE), 0x02), ((LOW, 0x9717), 0x03),
          ((LOW, 0x9722), 0x02), ((0x0E, 0xA8C2), 0x02), ((0x0E, 0xA8D2), 0x03),
          ((0x0B, 0xCF19), 0x02), ((0x0B, 0xCF5B), 0x01), ((FIXED, 0xFE26), 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's call before the sprites' DMA (JSR $F8D1): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((FIXED, 0xF822), '20 d1 f8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Invincible: the four stores of a player's health after a hit (the file's every subtraction
    # from $04F1,X: SBC $04EF,X at bank 6 $A442 and $AA3B, SBC #$08 at bank 7 $D208, SBC #$10 at
    # bank 7 $D85B; the other stores, bank 6 $B8B0, bank 7 $C31B, bank 8 $AC94, bank 11 $C540 and
    # bank 21 $CF14, set or refill it) and its two decrements (bank 6 $AD0C, $B22E, the drains
    # while held): skipped for the players (X 0 and 1).
    ('invincible', 'Invincible (falls still kill)', 'Invincible (les chutes tuent toujours)', [
        ((0x06, 0xA449), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        ((0x06, 0xAA44), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        ((0x07, 0xD214), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        ((0x07, 0xD861), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        # The two drains while a player is held (DEC $04F1,X).
        ((0x06, 0xAD0C), 'de f1 04', lambda s: jsr(s['wide_drain'])),
        ((0x06, 0xB22E), 'de f1 04', lambda s: jsr(s['wide_drain'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $9300), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((FIXED, 0xF856), '20 00 93', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the pause's test of Start; Select while paused ends the stage.
    ('level_select', 'Level select (pause, then Select: next stage)',
     'Sélecteur de niveau (pause, puis Select : scène suivante)', [
        ((FIXED, 0xFE22), '29 10 f0 fb', lambda s: jsr(s['wide_level'])),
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
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name, region, moved = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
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
    # mode (the hack keeps nothing of the game's state of its own).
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
