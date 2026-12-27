# Tecmo Super Bowl (USA): the widescreen hack

This document describes completely the modification of *Tecmo Super Bowl (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the disassembly in `tecmosuperbowlwide/disasm/bruddog` (`SOURCE.txt`): bruddog's
asm6 disassembly of the USA build, which names its RAM, its routines and its tables. The places
the hack hooks were found in the ROM's bytes from the disassembly's code (the builder checks
every one of them).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Tecmo Super Bowl (USA)*, MMC3, 256 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `179A0D57` |
| Pack | `tsb-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks (`$C000`-`$DFFF`) and in banks 20 and 23 (the disassembly's numbering, from 1); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC3, PRG mode 0: `$8000` and `$A000` switched, the file's banks 30 and 31 fixed at `$C000`
  and `$E000`. The disassembly numbers its banks from 1 (its `Bank23` is the file's 22).
- The game runs as tasks. The NMI (`NMI_START`) copies the sprite page, draws a field column if
  one is waiting, sets the screen's splits, plays the sound, reads the pads, calls
  `UPDATE_ALL_RANDOMS` (`JSR $C46D` at `$C29E`), counts the frame (`$30`) and runs the tasks
  that are due. When a task has not given the CPU back by the next NMI, that NMI only sets the
  splits (`NMI_TASK_BUSY`): the game slows down. When every task is done for the frame, the CPU
  runs the sprites' sorting loop (bank 23 at `$8000`, `$9047`-`$90CE`) until the next NMI: that
  loop is the game's wait. It is not declared as the catalogue's `idle_loop`: Zaxnes tells the
  idle loop by the program counter alone, and `$9047`-`$90CE` is a switched bank's, where other
  banks hold other code at the same addresses, so a
  declared range would stop the overclock in code that is not the wait. The consequences: with
  `no_slowdown` the 255 lines are spent every frame (the sorting loop runs on through them, the
  game's result the same), and a state is never made at the idle loop (Zaxnes saves a state where
  the frame ends, wherever the CPU is).
- The field is one strip of 64 columns of 32 pixels: the stands behind the left end zone, the
  field, the stands behind the right one (bank 23): `GAME_FIELD_24x192_META` (`$8428`) gives each
  column a record of `GAME_FIELD_24x4_META_TBL` (`$8468`, 8 bytes: six 4x4 metatiles from the
  top, a blank, a command for the colours or the stands' graphics), a metatile is 17 bytes of
  `GAME_FIELD_4x4_ATTR_TILE_TBL` (`$8580`: its attribute byte, then four rows of four tiles). The
  field's world x starts at `$0400`. `DRAW_GAME_FIELD` draws 16 columns into the two nametables
  side by side (vertical mirroring); `CHECK_DRAW_NEW_COL` then draws one 384 pixels to the right
  or 96 to the left when the camera crosses a column. A column goes to nametable rows 4-27, at
  nametable column `(x >> 3) & 63`.
- The camera is `CURR_X_SCROLL` (`$54`/`$55`), world pixels. The screen has three splits: the
  banner (rows 0-3), the stands (`IRQ_1`, their own scroll) and the field (`IRQ_2`, the camera
  less 16, `UPDATE_FIELD_X_SCROLL` at `$DCE5`).
- The 22 players always exist, each a `$20`-byte record from `$039F`: x on 24 bits (`X_POS`,
  `+$13`: fraction, pixel, page), y (`+$16`), the pair of 8x16 sprites it uses (`+$0C`). Each
  frame the players' task (`UPDATE_PLAYERS_MAIN_LOOP`, fixed bank) moves them and places a
  player's right sprite at its x less the camera and its left one 8 pixels to the left, hiding a
  half past the screen's edge (`$DB54`-`$DBAC`, y `$F0`). The tackles, the catches and the
  players' aims are of the world positions: nothing is decided by what is drawn.
- The sprites' sorting task (bank 23 at `$8000`, `$9047`-`$90CE`) swaps two players' pairs on the
  sprite page to cycle their priority, and counts the sprites in bands of 16 lines, hiding a ninth
  (its own flicker, four loops at `$913D`, `$9163`, `$9189`, `$91AF`).
- The P1 and P2 markers above the controlled players (sprites 0 and 1, `$DBE5`-`$DC7D`) turn into
  arrows at the screen's edge when their player is past it; the pass target's marker (sprite 3,
  bank 20 at `$A000`, `$A27A`-`$A2B6`) likewise.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/tecmosuperbowl.rs`): each margin tile is read from the
  field's tables as `DRAW_GAME_FIELD` reads them, at the world column under it (the row's left
  edge on the ring of 64 columns placed near the camera). A row is decoded only when 28 of its 32
  visible tiles are the field's: the banner rows, the menus, the play select, the coin toss and
  the cut scenes keep empty margins. Past the strip the margins show the backdrop.
- **The frame's settings** (`wide_nmi`, `$C29E` in place of `JSR $C46D`): the margin asked for
  (the host's, whole tiles, up to 248), the objects' margin, the sprites' high bytes kept from
  one sprite page to the next while it is on (`$5007` bit 3: the players' task, which writes
  them, misses a slow frame; without the objects' margin each page starts from zero), the CPU
  time, then the game's call.
- **The players in the margins** (`margin_enemies`):
  - `wide_player` (`$DB54`, `JMP` in place of the first 11 bytes of the players' screen test):
    with the objects' margin, each half of a player is placed at its 16-bit x less the camera when
    it falls in the wide picture, with its high byte (`$3100 + 4n`, a copy at `$3400 + 4n`), and
    hidden past it, then the game goes on with the jump sprite (`$DBAD`). Without it, the replaced
    instructions and the game's own branches (`$DB5F`, `$DB78`): the original's code and cost.
  - `wide_extra` (`$DBC6`, in place of `STA $0203,X`): the jump or dive sprite, placed by the game
    at the player's left sprite plus a small offset, takes its high byte (moved on or back when
    the offset crosses a page).
  - `wide_swap` (bank 23 `$90AA`, in place of `LSR $2C / STX $41` after the sorting's swap of two
    pairs): the pairs' high bytes swapped as their sprites were.
  - `wide_mark1`, `wide_mark2`, `wide_mark3` (`$DC0C`, `$DC57`, bank 20 `$A293`, in place of `TYA /
    SBC $55`): a marker whose player is in a margin is drawn there above it, with its number or
    the target sign; `wide_arrow_*` and `wide_tarrow_*` (`$DC15`, `$DC1C`, `$DC60`, `$DC67`, bank
    20 `$A29C`, `$A2A9`): past the margins, the arrow is at the wide picture's edge.
  - `wide_ball` and `wide_xmark` (bank 23 `$9DB6`, `$9E18`, in place of `TYA / SBC $55`): the ball
    and its shadow (sprites 2 and 57), and a kick's landing marker (sprite 56), shown in the
    margins as the markers are.
  - `wide_clear` (`SET_ALL_SPR_OFFSCREEN` `$D571`, in place of `LDX #$00 / LDA #$F0`): when the
    game hides every sprite (a menu, a scene, the play select), their high bytes are cleared too,
    so that no sprite of the next screen (the menus' arrows, the field goal's arrow, the injury's
    referee) keeps a margin's.
  - `wide_extra` and `wide_swap` do their high-byte work only with the objects' margin.

  The game's logic is untouched: the players are the original's, at the original's positions,
  only drawn where they are.

  Not here, for this game (each reason read from the game's code):
  - asleep players and their grey (A3, `margin_freeze`, `margin_freeze_tint`): nothing is made
    ahead. The players' task (`UPDATE_PLAYERS_MAIN_LOOP`, `$DA7D`) runs every frame over the
    same 22 records (`LDA #$16` at `$DA8A`, the records from `$039F`, `$20` bytes each), which the
    formation code fills at the snap for the whole field whatever the camera; no record is made
    or freed by a position, so there is no spawn to move out and none to put to sleep. A player in
    a margin is a player the original also moves there, off its screen;
  - the attacks limited to 4:3 (A4, `<hero>_attacks_4_3`): the original removes nothing at the
    screen's edge. A pass goes to any eligible receiver, the target picked among them whatever
    its screen position (`UPDATE_CURRENT_TARGET_AND_INDICATOR`, bank 20): a target past the
    screen gets the edge arrow of the original (bank 20 `$A29C`, `$A2A9`), and the ball flies
    to it in world coordinates (bank 23's ball animation). Tackles, blocks and catches compare
    the players' world positions (`CHECK_IF_OFFENSE_COLLIDED`/`CHECK_IF_DEF_COLLIDED`, bank 21).
    There is no band at the 4:3 edge for an option to keep;
  - edge spawns (A5, `margin_edge_spawns`): no generators; nothing is made at the screen's edge
    by a timer or a page, the 22 players are all there from the snap;
  - extra slots and slotless sleepers (A6, `margin_reserve`, `margin_freeze_slotless`): the 22
    records are the 22 players on the field, a fixed number by the game's design; the margins
    take no record from the game, so no complement is needed.
- **No slowdown** (`no_slowdown`, on): overclock 255, the game's tasks finish within the frame.
  Off, the hack asks the lines its own code takes (48 with the players in the margins, 2
  without, measured: section 5): it lags no more than the original. Without the objects' margin
  the hooks do the replaced instructions alone: `wide_clear` leaves the 64 high bytes to the
  extension (each sprite page starts from zero then), the markers and the ball skip
  `wide_shown` and its stack work.
- **Invincible** (component `invincible`, off): there is no life in this game; the only harm a
  player takes is an injury (a season game's random check after a tackle, about 1 % a play, 3 %
  on a return, the player out for the game and his weeks of recovery kept in the season's
  save). `wide_injury1` and `wide_injury2` (bank 19 at `$8000`, `$9E6A` and `$9E82`, a `JMP` in place
  of `LDA P1/P2_MAN_POS_ID_ICON_STATUS / AND #$1F`, where `P1/P2_CHECK_FOR_INJURY_NORM` and
  `CHECK_INJURY_KR_PR_P1/P2` go on): when the side is played by a person (`TEAM_CONTROL_TYPES`
  `$75`: MAN or COA), the check returns to its caller at once, as its `NO_INJURY_EXIT` does;
  otherwise the replaced instructions and a `JMP` back to the place + 4 (no return address of the
  hack on the stack, so an option changed meanwhile leaves nothing pointing into the hook). A
  side played by the computer (COM, SKP) keeps the game's check. The tackles are kept: they end
  the down by the rules of football, the game itself; making the ball carrier untackleable
  would not be an aid but the end of the game (every play a touchdown), as a battle engine's
  cheat was left out of Final Fantasy. The game's own debug (Down pressed on the intro, seven
  times: `SLOW_MOTION_PAUSE_DEBUG`, Select + A pauses, Select + B half speed, read by the NMI after `$C29E`) has no
  invincibility.
- **Level select** (component `level_select`, off): the game has no stages; its parts are the
  quarters, its own menus choosing the mode, the teams and the quarters' length. `wide_quarter`
  is the clock task's wait of one frame (`UPDATE_CLOCK_TASK`, bank 18 at `$A000`: `$A269`,
  `$A274`, `$A296`, `$A2B3`, `$A2C7`, the `JSR DELAY_TASK` after `LDA #$01` made a `JSR` here):
  Select newly pressed (`JOY_PRESS_BOTH` `$3A`, either pad) in quarters 1-4 sets the clock to
  0:01, then the game's wait is entered by a `JMP`, so that the task waits with the game's own
  return address (the option turned off while it waits resumes it in the game's code). The
  clock's next second (`UPDATE_CURRENT_CLOCK_TIME` `$A2F9`) ends the quarter the game's own way:
  the gunshot, `GAME_STATUS` bit 3, the play under way played out, then the next quarter, the
  half time or the game's end. With the clock stopped (after an incomplete pass, at a quarter's
  start), that second comes after the next snap. Overtime is sudden death: Select does nothing
  there. The game uses Select in play only for its own debug above (armed, Select also pauses
  or slows it as in the original).
- **Smooth scrolling** (component `smooth_scroll`): where the field's scroll for the next picture
  is set (`$DCE5`, and after an injury bank 20 `$A2FE`, in place of `LDA $0054`), the camera
  (`$55:$54`) is reported.
- **No flicker** (component `no_flicker`, off): the sorting's four band counts compare with
  `$FF` instead of 9 (`CMP #$09` made `CMP #$FF`): the game hides no sprite. In the wide picture
  more players are on the field at once, so the game's own flicker hides more of them; Zaxnes
  draws a sprite in a margin whatever the eight sprites of its line. The game's limiter counts
  the sprites of the margins too (their y is real), so without the option the original screen
  flickers more than in the original game.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the players, their jump sprites and the markers drawn in the margins |
| `invincible` | 1 | off | no injury to the players of a side a person plays |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no slowdown |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | Select in a game: the clock goes to 0:01, the quarter ends |
| `no_flicker` | 11 | off | the game's own sprite limiter off: no flicker |

Not listed, for the reasons of section 3: `margin_freeze` (5), `margin_freeze_tint` (6), the
attacks limited to 4:3 (7), `margin_edge_spawns` (8), `margin_reserve` (9),
`margin_freeze_slotless` (10).

With a margin of 0, or every option off, the game runs its own code: the hooks go back to the
game's instructions and the hack asks the few lines of CPU time its hooks take. A played run's
logic is the original's; its timing differs by the lag frames the extra lines spare (the frame
counter and the random numbers, which the NMI updates each frame the tasks are done, follow the
lag frames: see section 5).

## 5. Checks

- The model against the nametables: the margins of the field at the kickoff (camera `$064A`) and
  in play (`$06B8`, `$0713`, `$0724`) show the stands, the end zone, the yard lines and the NFL
  shield where the game draws them; the menus and the play select have empty margins.
- The players (M = 128): an onside kick, the kicking team's player 20 at 290 and 356 pixels from
  the camera drawn in the right margin, player 0 at -4 in the left one; a pass play, the receivers
  running into the right margin.
- The markers (M = 128, player 1's x held by the probe): at -148 from the camera (past the left
  margin) the arrow is 8 pixels inside the wide left edge, at 412 (past the right one) 16 inside
  the wide right edge; in a margin the marker is above its player.
- No flicker: in a pass play's frame, one half hidden by the game's limiter without the option,
  none with it.
- Smooth scrolling (the probe's `SMOOTHLOG`, 3500 frames from power-on through the menus, the
  kickoff and a run play with Right held, at M = 128 and at M = 0): 408 moving frames each time,
  the reported camera against the PPU's field scroll a constant +16 on all (the field's split is
  the camera less 16: harmless); nothing reported on the menus and the play select.
- Level select (a preseason game, BUF against IND, from power-on): Select at the play select of
  the first down (clock 4:30, stopped) sets `$6B:$6A` to 0:01 (the write from the hook); after the
  snap the clock's next second (`$A2F9`) makes 0:00, `GAME_STATUS` takes bit 3 (`$A2E9`), the play
  is played out and `QUARTER` goes 0 to 1 (`$A0F6`), the clock 5:00: the play select of the
  second quarter. The same in the Japanese build. A state saved with the option on, loaded with
  it off while the clock task waits in it, goes on in the game's code (the clock ticks 4:30,
  4:29...).
- Invincible (a season game, BUF played by a person against MIA, from power-on, with a test build
  whose injury chance is 255: every check injures): option off, the kickoff's returner is injured
  (the member change screen, his name crossed); option on, the kickoff and a run play with no
  injury, the game goes on to the second down.
- No slowdown off (the game's frame counter `$30`, which the NMI counts only when the tasks are
  done, against the ROM without the pack, every 100 frames from 2600 to 3599 of a run from
  power-on through the menus, the kickoff and a run play, and at 1200 and 2400): with the first
  values (24 lines with the players, 6 without) the pack fell 8 frames (players) and 1 frame
  (margin 0) behind the original by 3599; with 48 lines with the players it is never behind (1
  to 4 frames ahead). Margin 0, options off, after the margin-0 work was cut (`wide_clear` and
  the markers, above), with the random numbers pinned so that both runs play the same game: 0
  lines leave it a frame behind, 2 lines a frame ahead from 2400 on and never behind, 6 lines
  two ahead. With the option on (255) it is 12 frames ahead.
- The other builds: Japan (*Tecmo Super Bowl (Japan)*, data CRC `022589B9`, NTSC) has the USA's
  code and field tables at the same places (every hook's bytes and check found by the builder):
  its own pack `tsb-japan-widescreen.zxpk` of the same code, the USA decoder. Played from power-on
  into a pass play at M = 128: the field in the margins, a receiver in the right one; Select at
  the play select ended the first quarter.
- The USA beta (*Tecmo Super Bowl (USA) (Beta)*, a prototype, data CRC `DB2D4F9D`, NTSC): the
  release's code moved, its own pack `tsb-beta-widescreen.zxpk` (`build.py` `BUILDS`,
  `beta_places`, `BETA_BYTES`, `wide.s` assembled with `-D BETA`). Each place was found by its
  role and bytes (`probes/betascan2.py`: the beta's offset whose bytes differ the least): the
  fixed bank's routines are 4 bytes earlier up to the NMI (`$C29A`, `UPDATE_ALL_RANDOMS`
  `$C469`), 68 from the players' task on (`$DB10`, the markers `$DBC8`-`$DC23`, the field's
  scroll `$DCA1`), 3 later at `SET_ALL_SPR_OFFSCREEN` (`$D574`); bank 20's 13 earlier (`$A286`-
  `$A2F1`), bank 23's ball and kick marks 139 (`$9D2B`, `$9D8D`; its sorting and limiter in
  place); the clock task's waits 4 (`$A265`, `$A270`, `$A292`, `$A2AF`, `$A2C3`, calling its
  `DELAY_TASK` `$CCA8`); the injury checks in place (`$9E6A`, `$9E82`). Its zero page is one byte
  lower from `$72` up (a variable fewer before `QUARTER`, `$75` there): the players' pointer
  `$AD`, their sprite pair `$B7`, `TEAM_CONTROL_TYPES` `$74`, the icons `$87`/`$88`, read in its
  code at the same roles. Its field tables are the release's, 5 bytes earlier (the decoder's
  `BETA`). Played from power-on at M = 128: the kickoff with players in the right
  margin, the field in both, and Select at the play select ending the first quarter (`QUARTER`
  `$75` 0 to 1, clock 5:00).
- Parity (margin 0, options off, against the ROM without the pack, from power-on through the
  menus, the kickoff and a run play): the same code paths. The RAM, random numbers included, is
  the original's at frames 500, 1000 and 1500 but the stack (the hooks' return addresses) and
  `$0300`-`$0304` (the registers the NMI and the IRQ saved at the instant they came). The random
  numbers (`$3B`-`$3D`) are stirred by the NMI on each frame its tasks are done: by 2000 one lag
  frame fewer (the 2 lines) parts them and the frame counter `$30` is one ahead, and the game
  goes its own way from there (the coin toss, the plays). With 12 lines, before the margin-0
  work was cut, they parted before frame 1000.

### A. `src/wide.s`

```asm
; Tecmo Super Bowl (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tecmosuperbowl.rs): the
; field read from the game's own tables of bank 23 (the disassembly's numbering).
;
; The 22 players always exist, with x on 24 bits (fraction, pixel, page: X_POS of their $20-byte
; RAM at $039F). Each frame the players' task (UPDATE_PLAYERS_MAIN_LOOP, fixed bank) places a
; player's two 8x16 sprites at x less the camera (CURR_X_SCROLL, $54/$55) and x less 8, in the
; pair of the sprite page the player's RAM names (+$0C), and hides a half past the screen's edge
; (y $F0, $DB54). Here (margin_enemies) a half in a margin is placed there with its high byte. The
; sprites' sorting task (bank 23 $9094 at $8000) swaps two players' pairs to cycle their
; priority: the high bytes are swapped with them. The jump and dive sprite takes the player's.
; The P1 and P2 markers above the controlled players (and their arrows when the player is past
; the screen) go into the margins too.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 3: sprite high bytes kept from one page to the next
MODE_KEEP_HIGH  = $08
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M: a sprite left of the screen is shown from it
WV_DL           = EXT + $203    ; a sprite's x less the camera, low and high
WV_DH           = EXT + $204
WV_SRC          = EXT + $205    ; the jump sprite's source x
WV_T            = EXT + $206    ; scratch
WV_T2           = EXT + $207    ; a marker's second sprite
WV_HIGH         = EXT + $400    ; a copy of the sprites' high bytes (+ 4 n), the sorting's
.ifndef OBJECT_LINES
OBJECT_LINES    = 48            ; the time the objects' extra code takes (22 players, measured)
.endif
.ifndef HACK_LINES
HACK_LINES      = 2             ; the time the hooks take without the objects' margin (measured)
.endif

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game. The USA beta (-D BETA) is the same code moved: its fixed bank's routines 4 to 68
; bytes earlier, bank 20's 13, bank 23's 139, and its zero page one byte lower from $72 up
; (a variable fewer before QUARTER).
.ifdef BETA
RANDOMS         = $C469
PLAYER          = $AD
SPRITE          = $B7
PLAYER_ON       = $DB1B
PLAYER_OFF      = $DB34
PLAYER_DONE     = $DB69
TARGET_SAVE     = $A2A3
DELAY_TASK      = $CCA8
QUARTER         = $75
TEAM_CONTROL    = $74
P1_ICON         = $87
P2_ICON         = $88
.else
RANDOMS         = $C46D         ; UPDATE_ALL_RANDOMS: the NMI's call before the frame counter
PLAYER          = $AE           ; CURRENT_PLAYER_ADDR: the player's RAM
SPRITE          = $B8           ; PLAYER_SPR_INDEX_TEMP: the player's pair on the sprite page
PLAYER_ON       = $DB5F         ; the players' task: a player on the screen, past it, done
PLAYER_OFF      = $DB78
PLAYER_DONE     = $DBAD
TARGET_SAVE     = $A2B0         ; the pass target's arrow: its store
DELAY_TASK      = $CC9A         ; a task's wait of A frames
QUARTER         = $76
TEAM_CONTROL    = $75           ; TEAM_CONTROL_TYPES: P1 bits 4-5, P2 bits 0-1 (MAN 0, COA 1)
P1_ICON         = $88           ; P1/P2_MAN_POS_ID_ICON_STATUS
P2_ICON         = $89
.endif
INJURY1_NEXT    = $9E6E         ; the injury checks after their hooks (bank 19, both builds)
INJURY2_NEXT    = $9E86
CAMERA_X        = $54           ; CURR_X_SCROLL, world pixels
CAMERA_XH       = $55
NEW_Y           = $45           ; temp_Y_loc: the player's y this frame
OAM_Y           = $0200
OAM_X           = $0203
HIDDEN          = $F0           ; SPRITE_OFFSCREEN
BANK_FLAG       = $2C
SORT_INDEX      = $41           ; cur_spr_index of the sorting task

.segment "CODE"
.org $2000

; The NMI's call of UPDATE_ALL_RANDOMS ($C29E, in place of JSR $C46D): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    EOR      #$FF                   ; 256 - M (0 when M is 0: no margin)
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      #$00
    STA      WV_MO
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    STA      WV_MO
@objects_set:
    ; The players' high bytes are written by their task, which a busy frame skips: kept from one
    ; sprite page to the next while the objects' margin is on; without it, each page starts from
    ; zero (no sprite is left with a high byte of the margin).
    LDX      #$00
    LDA      WV_MO
    BEQ      @mode
    LDX      #MODE_KEEP_HIGH
@mode:
    STX      WIDE_MODE
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #$FF
    BNE      @clock
@normal:
    LDA      #HACK_LINES
    LDX      WV_MO
    BEQ      @clock
    LDA      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      RANDOMS

; Whether the x less the camera in WV_DH:WV_DL is shown: carry clear and A its high byte (0 on
; the screen, $FF the left margin, 1 the right one), carry set when it is past the margins (past
; the screen when the objects' margin is 0, as the game's own test).
wide_shown:
    LDA      WV_DH
    BEQ      @screen
    LDY      WV_MO
    BEQ      @out
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_DL
    CMP      WV_LOL
    BCC      @out
    LDA      #$FF
    CLC
    RTS
@right:
    LDA      WV_DL
    CMP      WV_M
    BCS      @out
    LDA      #$01
    RTS
@screen:
    CLC
    RTS
@out:
    SEC
    RTS

; A player's sprites ($DB54, JMP in place of SEC / SBC $54 / TAX / INY / LDA ($AE),Y / SBC $55 /
; BNE: A the x's pixel, Y the index of X_POS + 1): with the objects' margin, its right half at x
; less the camera, its left half 8 to the left, each shown or hidden, and the game goes on at
; $DBAD (the jump sprite); without it, the replaced instructions and the game's own branches
; ($DB5F on the screen, $DB78 past it), so that the original costs no more CPU time.
wide_player:
    LDX      WV_MO
    BNE      @wide
    SEC                             ; no objects' margin: the game's own code, at its cost
    SBC      CAMERA_X
    TAX
    INY
    LDA      (PLAYER),Y
    SBC      CAMERA_XH
    BNE      @off
    JMP      PLAYER_ON
@off:
    JMP      PLAYER_OFF
@wide:
    SEC
    SBC      CAMERA_X
    STA      WV_DL
    INY
    LDA      (PLAYER),Y
    SBC      CAMERA_XH
    STA      WV_DH
    LDX      SPRITE
    JSR      wide_sprites
    JMP      PLAYER_DONE

wide_sprites:
    ; The right half (the pair's second sprite).
    JSR      wide_shown
    BCS      @right_hidden
    STA      WIDE_SPRHI + 4,X
    STA      WV_HIGH + 4,X
    LDA      WV_DL
    STA      OAM_X + 4,X
    LDA      NEW_Y
    STA      OAM_Y + 4,X
    JMP      @left
@right_hidden:
    LDA      #$00
    STA      WIDE_SPRHI + 4,X
    STA      WV_HIGH + 4,X
    LDA      #HIDDEN
    STA      OAM_Y + 4,X
@left:
    ; The left half, 8 pixels to the left.
    LDA      WV_DL
    SEC
    SBC      #$08
    STA      WV_DL
    LDA      WV_DH
    SBC      #$00
    STA      WV_DH
    JSR      wide_shown
    BCS      @left_hidden
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    LDA      WV_DL
    STA      OAM_X,X
    LDA      NEW_Y
    STA      OAM_Y,X
    RTS
@left_hidden:
    LDA      #$00
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    LDA      #HIDDEN
    STA      OAM_Y,X
    RTS

; The jump or dive sprite's x ($DBC6, in place of STA $0203,X: A the player's left half's x,
; $0203,Y, plus a small signed offset): its high byte from the left half's.
wide_extra:
    STA      OAM_X,X
    PHA
    LDA      WV_MO
    BNE      @wide
    PLA
    RTS
@wide:
    PLA
    STA      WV_T
    LDA      OAM_X,Y
    STA      WV_SRC
    LDA      WV_HIGH,Y
    PHA
    LDA      WV_T
    SEC
    SBC      WV_SRC
    BMI      @back                  ; the offset to the left
    LDA      WV_T                   ; to the right: a wrap past 255 moves the page on
    CMP      WV_SRC
    PLA
    BCS      @set
    CLC
    ADC      #$01
    JMP      @set
@back:
    LDA      WV_SRC                 ; to the left: a wrap below 0 moves the page back
    CMP      WV_T
    PLA
    BCS      @set
    SEC
    SBC      #$01
@set:
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    RTS

; The sorting's end of a swap ($90AA of bank 23 at $8000, in place of LSR $2C / STX $41: X is
; the second pair's index): the two pairs' high bytes swapped as their sprites were.
wide_swap:
    LSR      BANK_FLAG
    STX      SORT_INDEX
    LDA      WV_MO
    BEQ      @none
    TXA
    SEC
    SBC      #$08
    TAX                             ; the first pair
    LDY      #$02
@pair:
    LDA      WV_HIGH,X
    STA      WV_T
    LDA      WV_HIGH + 8,X
    STA      WV_HIGH,X
    STA      WIDE_SPRHI,X
    LDA      WV_T
    STA      WV_HIGH + 8,X
    STA      WIDE_SPRHI + 8,X
    INX
    INX
    INX
    INX
    DEY
    BNE      @pair
@none:
    LDX      SORT_INDEX
    RTS

; The P1 and P2 markers ($DC0C and $DC57, in place of TYA / SBC $55, the BEQ after them taken
; for a marker shown): X the marker's x less the camera. Shown in a margin, it is placed there.
wide_mark1:
    LDA      #$00
    BEQ      wide_mark
wide_mark2:
    LDA      #$04
    BNE      wide_mark
wide_mark3:
    LDA      #$0C                   ; the pass target's marker
    BNE      wide_mark
wide_xmark:
    LDA      #$E0                   ; the kick's landing marker
wide_mark:
    STA      WV_T2                  ; one sprite
wide_mark_two:
    STA      WV_T                   ; the marker's sprite, and WV_T2 a second one
    LDA      WV_MO
    BNE      @wide
    TYA                             ; no objects' margin: the replaced instructions alone (the
    SBC      CAMERA_XH              ; carry is the caller's; LDA and BNE keep it), the page's
    RTS                             ; high bytes cleared by the extension (WIDE_MODE bit 3 off)
@wide:
    STX      WV_DL
    TYA
    SBC      CAMERA_XH
    PHP
    STA      WV_DH
    TXA
    PHA
    JSR      wide_shown
    BCS      @game
    LDX      WV_T
    STA      WIDE_SPRHI,X
    LDX      WV_T2
    STA      WIDE_SPRHI,X
    PLA
    TAX
    PLA                             ; the game's flags dropped: shown
    LDA      #$00
    RTS
@game:
    LDX      WV_T
    LDA      #$00
    STA      WIDE_SPRHI,X
    LDX      WV_T2
    STA      WIDE_SPRHI,X
    PLA
    TAX
    LDA      WV_DH
    PLP                             ; past the margins: the game's arrow
    RTS

; The ball and its shadow (bank 23 $9DB6, in place of TYA / SBC $55: sprites 2 and 57), the
; BNE after it taken past the margins: drawn in the margins as the markers are.
wide_ball:
    LDA      #$E4
    STA      WV_T2
    LDA      #$08
    BNE      wide_mark_two

; All the sprites hidden (SET_ALL_SPR_OFFSCREEN $D571, in place of LDX #$00 / LDA #$F0: the
; field's sprites dropped for a menu, a scene, the play select): their high bytes cleared too, so
; that no sprite of the next screen keeps a margin's. Without the objects' margin the extension
; clears them itself on each sprite page (WIDE_MODE bit 3 off): only the replaced instructions.
wide_clear:
    LDX      #$00
    LDA      WV_MO
    BEQ      @done
    TXA
@clear:
    STA      WIDE_SPRHI,X
    STA      WV_HIGH,X
    INX
    INX
    INX
    INX
    BNE      @clear
@done:
    LDA      #HIDDEN
    RTS

; A marker's arrow at the left or right edge ($DC15, $DC1C, $DC60, $DC67, in place of LDX #x /
; LDY #attributes): at the wide picture's edge.
wide_arrow_l1:
    LDY      #$40
    LDA      #$00
    BEQ      wide_arrow_left
wide_arrow_l2:
    LDY      #$42
    LDA      #$04
wide_arrow_left:
    TAX
    LDA      WV_MO
    BEQ      @edge
    LDA      #$FF
    STA      WIDE_SPRHI,X
    LDA      WV_LOL
    CLC
    ADC      #$08
    TAX
    LDA      #$33
    RTS
@edge:
    STA      WIDE_SPRHI,X
    LDX      #$08
    LDA      #$33
    RTS

wide_arrow_r1:
    LDY      #$00
    LDA      #$00
    BEQ      wide_arrow_right
wide_arrow_r2:
    LDY      #$02
    LDA      #$04
wide_arrow_right:
    TAX
    LDA      WV_MO
    CMP      #$10
    LDA      #$00
    BCC      @edge
    LDA      #$01
    STA      WIDE_SPRHI,X
    LDA      WV_MO
    SEC
    SBC      #$10
    TAX
    LDA      #$33
    RTS
@edge:
    STA      WIDE_SPRHI,X
    LDX      #$F0
    LDA      #$33
    RTS

; The pass target marker's arrows at the left and right edges (bank 20 at $A000: $A29C in place
; of LDA $020E / ORA #$40 / STA $020E / LDX #$08, $A2A9 JMP in place of LDX #$F0 / JMP $A2B0):
; at the wide picture's edge. Y, the tile, is kept.
TARGET_ATTR     = $020E
wide_tarrow_l:
    LDA      TARGET_ATTR
    ORA      #$40
    STA      TARGET_ATTR
    LDA      WV_MO
    BEQ      @edge
    LDA      #$FF
    STA      WIDE_SPRHI + $0C
    LDA      WV_LOL
    CLC
    ADC      #$08
    TAX
    RTS
@edge:
    STA      WIDE_SPRHI + $0C
    LDX      #$08
    RTS

wide_tarrow_r:
    LDA      WV_MO
    CMP      #$10
    LDA      #$00
    BCC      @edge
    LDA      #$01
    STA      WIDE_SPRHI + $0C
    LDA      WV_MO
    SEC
    SBC      #$10
    TAX
    JMP      TARGET_SAVE
@edge:
    STA      WIDE_SPRHI + $0C
    LDX      #$F0
    JMP      TARGET_SAVE

; Smooth scrolling (the component smooth_scroll): the field's scroll for the next picture
; ($DCE5 and, after an injury, bank 20 $A2FE; in place of LDA $0054): the camera reported.
wide_smooth:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_XH
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    LDA      CAMERA_X
    RTS

; Level select (the component level_select): the clock task's waits of one frame (bank 18 at
; $A000: $A269, $A274, $A296, $A2B3, $A2C7, the JSR DELAY_TASK after LDA #$01 made a JSR here).
; Select newly pressed on either pad in quarters 1-4 sets the clock to 0:01: the clock task's
; next second (UPDATE_CURRENT_CLOCK_TIME $A2F9) ends the quarter the game's own way (the gunshot,
; GAME_STATUS bit 3, the play under way finished). Then the game's wait, entered by a JMP: the
; task waits with the game's own return address on its stack, so that turning the option off
; while it waits (the hook's bytes put back) resumes it in the game's code. The task's X (its
; frame count) and Y are kept; A is 1 again for DELAY_TASK.
CLOCK_SECONDS   = $6A
CLOCK_MINUTES   = $6B
JOY_PRESS_BOTH  = $3A
SELECT_BUTTON   = $20
wide_quarter:
    LDA      JOY_PRESS_BOTH
    AND      #SELECT_BUTTON
    BEQ      @done
    LDA      QUARTER
    CMP      #$04                   ; overtime: sudden death, no clock to run out
    BCS      @done
    LDA      CLOCK_MINUTES
    ORA      CLOCK_SECONDS
    BEQ      @done                  ; already run out
    LDA      #$00
    STA      CLOCK_MINUTES
    LDA      #$01
    STA      CLOCK_SECONDS
@done:
    LDA      #$01
    JMP      DELAY_TASK

; Invincible (the component invincible): the injury check of a human side's player (bank 19 at
; $8000: P1 $9E6A, P2 $9E82, a JMP and a NOP in place of LDA P1/P2_MAN_POS_ID_ICON_STATUS /
; AND #$1F, reached from P1/P2_CHECK_FOR_INJURY_NORM and CHECK_INJURY_KR_PR_P1/P2). When that side
; is played by a person (TEAM_CONTROL_TYPES: MAN or COA), the check returns to its caller at once
; (RTS), as its NO_INJURY_EXIT does: no injury. A computer side (COM, SKP) does the replaced
; instructions and goes back to the game by a JMP to the hook's place + 4: no return address of
; the hack is ever on the stack, so the option changed while this runs leaves nothing pointing
; into the hook's bytes.
wide_injury1:
    LDA      TEAM_CONTROL
    AND      #$30
    CMP      #$20
    BCS      @game                  ; COM or SKP
    RTS                             ; a person's side: back to the check's caller
@game:
    LDA      P1_ICON
    AND      #$1F
    JMP      INJURY1_NEXT

wide_injury2:
    LDA      TEAM_CONTROL
    AND      #$03
    CMP      #$02
    BCS      @game
    RTS
@game:
    LDA      P2_ICON
    AND      #$1F
    JMP      INJURY2_NEXT

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Tecmo Super Bowl (USA) widescreen hack pack.

Usage: python -I tools/build.py <Tecmo Super Bowl (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 30 fixed at $C000, 31 at $E000). A hook's place is written here as an
8 KiB bank of the file (the disassembly numbers them from 1: its Bank23 is the file's 22) and a
CPU address; the pack counts in 16 KiB banks, of which only the low 14 bits of the address are
the offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/tecmosuperbowl.rs), from the game's field tables.
"""

NAME = 'Tecmo Super Bowl (USA) widescreen'
SOURCE_CRC = 0x179A0D57         # Tecmo Super Bowl (USA), data without the header


def beta_places():
    """The USA beta (a prototype): the same code, moved. Its fixed bank's routines are 4 bytes
    earlier up to the NMI, 68 from the players' task on, 3 later at SET_ALL_SPR_OFFSCREEN; bank
    20's 13 earlier, bank 23's ball and marks 139 (its sorting task in place), the clock task 4,
    the injury checks in place. Each place was found by its role and bytes (betascan2.py)."""
    fixed = {0xC29E: -4, 0xC46D: -4, 0xD571: 3, 0xD575: 3}
    for place in (0xDB54, 0xDBC6, 0xDC0C, 0xDC15, 0xDC1C, 0xDC57, 0xDC60, 0xDC67, 0xDBAD, 0xDB5F,
                  0xDB78, 0xDC0F, 0xDC19, 0xDC20, 0xDC5A, 0xDC64, 0xDC6B, 0xDCE5):
        fixed[place] = -68
    moved = {place: place + shift for place, shift in fixed.items()}
    for address in (0xA293, 0xA29C, 0xA2A9, 0xA296, 0xA2A6, 0xA2B0, 0xA2FE):
        moved[(0x13, address)] = (0x13, address - 13)
    for address in (0x9DB6, 0x9E18, 0x9DB9, 0x9E1B):
        moved[(SORT_BANK, address)] = (SORT_BANK, address - 139)
    for address in CLOCK_WAITS:
        moved[(0x11, address)] = (0x11, address - 4)
    return moved


# The beta's own bytes where they differ from the USA's (its zero page one byte lower from $72
# up, its routines moved): place (the USA's) -> the bytes the hook replaces there.
BETA_BYTES = {
    0xC29E: '20 69 c4',
    0xDB54: '38 e5 54 aa c8 b1 ad e5 55 d0 19',
    (0x13, 0xA2A9): 'a2 f0 4c a3 a2',
    (0x12, 0x9E6A): 'a5 87 29 1f',
    (0x12, 0x9E82): 'a5 88 29 1f',
}
# The builds: (name, region, places moved from the USA's, assembler defines, bytes of their own).
BUILDS = {
    0x179A0D57: (NAME, 'ntsc', {}, (), {}),
    0x022589B9: ('Tecmo Super Bowl (Japan) widescreen', 'ntsc', {}, (), {}),
    0xDB2D4F9D: ('Tecmo Super Bowl (USA) (Beta) widescreen', 'ntsc', None, ('BETA',), BETA_BYTES),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)
SORT_BANK = 0x16                # the disassembly's bank 23: the field, the sprites' sorting

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed banks, or (8 KiB bank, CPU address). The NMI's call of UPDATE_ALL_RANDOMS before it
# counts the frame: the frame's settings.
HOOKS = [
    (0xC29E, '20 6d c4', lambda s: jsr(s['wide_nmi'])),
    # The players in the margins (margin_enemies, its bit read by the code): a player's two
    # sprites, the jump or dive sprite, the sprites' sorting's swap, the P1/P2 markers and their
    # arrows past the screen.
    (0xDB54, '38 e5 54 aa c8 b1 ae e5 55 d0 19',
     lambda s: jmp(s['wide_player'])),
    (0xDBC6, '9d 03 02', lambda s: jsr(s['wide_extra'])),
    ((SORT_BANK, 0x90AA), '46 2c 86 41', lambda s: jsr(s['wide_swap'])),
    (0xDC0C, '98 e5 55', lambda s: jsr(s['wide_mark1'])),
    (0xDC15, 'a2 08 a0 40', lambda s: jsr(s['wide_arrow_l1'])),
    (0xDC1C, 'a2 f0 a0 00', lambda s: jsr(s['wide_arrow_r1'])),
    (0xDC57, '98 e5 55', lambda s: jsr(s['wide_mark2'])),
    (0xDC60, 'a2 08 a0 42', lambda s: jsr(s['wide_arrow_l2'])),
    (0xDC67, 'a2 f0 a0 02', lambda s: jsr(s['wide_arrow_r2'])),
    # The pass target's marker and its arrows (bank 19 of the file, the disassembly's 20, at
    # $A000).
    ((0x13, 0xA293), '98 e5 55', lambda s: jsr(s['wide_mark3'])),
    ((0x13, 0xA29C), 'ad 0e 02 09 40 8d 0e 02 a2 08', lambda s: jsr(s['wide_tarrow_l'])),
    ((0x13, 0xA2A9), 'a2 f0 4c b0 a2', lambda s: jmp(s['wide_tarrow_r'])),
    # The ball and its shadow, and the kick's landing marker (bank 23 at $8000); all the sprites
    # hidden (the field's dropped: their high bytes cleared).
    ((SORT_BANK, 0x9DB6), '98 e5 55', lambda s: jsr(s['wide_ball'])),
    ((SORT_BANK, 0x9E18), '98 e5 55', lambda s: jsr(s['wide_xmark'])),
    (0xD571, 'a2 00 a9 f0', lambda s: jsr(s['wide_clear'])),
]
# The game's code the hack relies on: (place, length): the routine the NMI's hook goes on to, the
# players' task after a player's sprites (the jump sprite), the swap's loop around its hook, the
# markers' branches and stores after their hooks.
CHECKS = [(0xC46D, 0x03), (0xDBAD, 0x08), (0xDB5F, 0x19), (0xDB78, 0x35), ((SORT_BANK, 0x9098), 0x12), ((SORT_BANK, 0x90AE), 0x03),
          (0xDC0F, 0x02), (0xDC19, 0x03), (0xDC20, 0x03), (0xDC5A, 0x02), (0xDC64, 0x03),
          (0xDC6B, 0x03),
          ((0x13, 0xA296), 0x02), ((0x13, 0xA2A6), 0x03), ((0x13, 0xA2B0), 0x07),
          ((SORT_BANK, 0x9DB9), 0x05), ((SORT_BANK, 0x9E1B), 0x05), (0xD575, 0x08)]
# The game's own sprite limiter (bank 23, four loops: a sprite past 8 in a band of 16 lines is
# hidden, CMP #$09): the limit made one no band reaches.
LIMITER = [(SORT_BANK, 0x913D), (SORT_BANK, 0x9163), (SORT_BANK, 0x9189), (SORT_BANK, 0x91AF)]
# The clock task's waits of one frame (UPDATE_CLOCK_TASK, bank 17 of the file at $A000): the
# wait for the snap, the clock check loop, the normal clock's loop, its wait for the snap, the
# play select's loop.
CLOCK_WAITS = [0xA269, 0xA274, 0xA296, 0xA2B3, 0xA2C7]
# The beta's clock task waits call its DELAY_TASK, $CCA8.
BETA_BYTES.update({(0x11, address): 'a9 01 20 a8 cc' for address in CLOCK_WAITS})
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Smooth scrolling: the field's scroll for the next picture (LDA $0054 / SEC / SBC #$10 /
    # STA $0311), in play and after an injury (bank 19, the disassembly's 20).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xDCE5, 'ad 54 00', lambda s: jsr(s['wide_smooth'])),
        ((0x13, 0xA2FE), 'ad 54 00', lambda s: jsr(s['wide_smooth'])),
    ]),
    # No flicker: the game hides a ninth sprite in a band of 16 lines and cycles which (its own
    # limit, kept in 4:3 by the console's); here none is hidden.
    ('no_flicker', 'No flicker (the game hides no sprite past 8 in a band of 16 lines)',
     'Sans clignotement (le jeu ne cache plus de sprite au-delà de 8 par bande de 16 lignes)',
     [(place, 'c9 09', 'c9 ff') for place in LIMITER]),
    # Level select: the clock task's waits of one frame (bank 17 of the file, the disassembly's
    # 18, at $A000): Select sets the clock to 0:01, the quarter ends at its next second.
    ('level_select', 'Level select (Select in a game: the clock goes to 0:01, the quarter ends)',
     'Choix du niveau (Select en match : l\'horloge passe à 0:01, le quart-temps finit)',
     [((0x11, place), 'a9 01 20 9a cc', lambda s: b'\xa9\x01' + jsr(s['wide_quarter']))
      for place in CLOCK_WAITS]),
    # Invincible: the injury check of a side a person plays (bank 18 of the file, the
    # disassembly's 19, at $8000) returns at once.
    ('invincible', 'Invincible (no injury to the players of a side a person plays)',
     'Invincible (aucune blessure pour les joueurs d\'un camp joué par une personne)', [
         ((0x12, 0x9E6A), 'a5 88 29 1f', lambda s: jmp(s['wide_injury1'])),
         ((0x12, 0x9E82), 'a5 89 29 1f', lambda s: jmp(s['wide_injury2'])),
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
    name, region, moved, defines, own_bytes = BUILD
    if moved is None:
        moved = beta_places()
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        # The build's own bytes where its code differs (the USA's place as the key).
        original = bytes.fromhex(own_bytes.get(place, original))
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
