# Metal Storm (USA): the widescreen hack

This document describes completely the modification of *Metal Storm (USA)* that Zaxnes ships as
a built-in hack pack, and its Japanese build *Juuryoku Soukou Metal Storm*. The appendices hold
the new code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `metalstormwide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte). The code of the banks it leaves as data (the zones' generators in bank 5,
the edge entries of bank 7, the removals of bank 9) was read from the ROM's bytes with a 6502
disassembler, at the addresses this document gives.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Metal Storm (USA)*, MMC3, 128 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `BCACBBF4` |
| Pack | `metalstorm-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Other build | *Juuryoku Soukou Metal Storm (Japan)*, data CRC-32 `FDB8AA9A`, `metalstorm-japan-widescreen.zxpk` |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 1, 5, 7 and 9; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0, the last two 8 KiB banks fixed; the game switches pairs of banks
  (`$8000` = 2n, `$A000` = 2n + 1) through `$D783`, the pair in `$3A`.
- All the logic runs in the NMI (`$FCBF`): the sprites' DMA, the PPU queue (`$D7DA`), the
  scroll, `JSR $D9F9` at `$FD27` each NMI, the logic at `$FD56` (the game's state `$34` / `$35`),
  the sound, the pad at `$FD3D` (`JSR $D9D8`). `$30` bit 7 marks the logic busy: an NMI that
  finds it busy skips to `$FD46` (a lag frame). The main loop is `JMP $FCBA`. The pad held is
  `$31` (A `$01`, B `$02`, Select `$04`, Start `$08`, Up `$10`, Down `$20`, Left `$40`, Right
  `$80`); there is no newly-pressed byte.
- **The map.** The stage `$51` (taken modulo `$21`); its map from bank 8's table `$803A`: 8 rows
  of 32x32 metatiles, `$0700` x 8 bytes a row; the metatiles' attributes from `$97BC`, their 16
  tiles from bank 10's `$8020`. The camera across is `$0711:$0710` (fraction `$070F`), down
  `$0713`, which wraps at 240 (the gravity flips: a stage loops vertically). The nametables hold
  two screens (vertical mirroring); the game draws a 16-pixel column (bank 1 `$BA71`) at the
  camera's column `$071C` plus 17 scrolling right, less 1 scrolling left, and spawns that
  column's list entries (`$CE45`).
- **The objects.** 24 slots: 0 the player (the M-308 Gunner), 1 to 3 his shots, 4 to 23 the
  enemies. x on 16 bits in the world (`$0498:$0480`), y `$04B0` (`$04C8`), active `$0510` (bit 7:
  removed past the band), kind `$0528`, list entry `$05E8` (its column, bit 7 for the second
  list). The object loop (`$DCAE`) removes an object past the band `[camera - 64, camera + 320)`
  (`$DCB0`, per slot `$DA8F`), then runs its script (`$DD48`), its collisions (`$E32B`) and its
  fall (`$DB9B`).
- **The lists.** Per stage two lists of entries by 16-pixel column (pair 3, `$800E` + stage x 8),
  made by `$CE45` in a free slot (`$D490`, the entry not already in a slot: `$D49F`).
- **The terrain** under the objects is a ring of 20 columns at `$0300` (the window `[K - 1,
  K + 17]`, K = `$071C`), read by `$EB22`.
- **The generators.** Bank 5's zones (`$AB28`, handlers `$AB59`): a walker made at the camera
  plus `$108` (`$AF30`, its height scanned in the terrain), a flyer (`$B07C`), a zone's spawn
  point (`$AF0E`/`$AF18`); bank 7's edge entries (`$AB00`) placed from the camera. Bank 5
  `$A67C` and bank 9 `$B303` remove objects left of the camera.
- **The sprites.** The build (`$EB5D`), each object's draw (`$F282`), two placers (`$F400`,
  `$F489`), the special kinds (`$80` and up) through `$EEAB`; `$06A8` marks an object drawn.
- **The player's damage.** Tests of `$0660` bit 7 at `$E5AF`, bank 1 `$BA1F` and `$B6EB`; the
  stage clock (`$06C6`) at `$F5B4`; the crush between walls (`$907B`) kills with no such test.
- **A stage's end**: `$34` = 6, `$35` = `$0439` (the tally, then the next stage).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/metalstorm.rs`): each margin column read from the
  stage's map, metatiles and attributes. A row is kept only when 28 of its 32 visible columns are
  the stage's: the title, the tally and the menus keep empty margins. Checked equal to the
  nametables over 64 x 30 tiles and their attributes (stages 0 and `$10`). The game never changes
  its background in a scrolling stage other than by columns (the PPU queue's writers traced in
  stages 3, 6, `$0D`, `$10` and `$13`).
- **The margin** is asked for at the reset: the reset vector points to `wide_boot` (21 cycles,
  the game's own start after it). Zaxnes asks for it again after a state made without the pack
  is restored.
- **The enemies in the margins** (`margin_enemies`, a component: none of its hooks is applied
  when it is off). The objects' margin OM is the host's margin, at most 160. With OM:
  - the removal band becomes `[camera - 64 - OM, camera + 320 + OM)` (`$DCB0`, `wide_band`);
    the left removals of bank 5 `$A67C` and bank 9 `$B303` take the wide view's left edge;
  - each frame (`$FD27`, `wide_nmi`) the sweep spawns, through the game's own `$CE45`, every
    column the wide view's edges reached since the last frame (a frontier on each side); a new
    start (another stage, the camera jumping more than 2 columns) sweeps from the game's own
    columns. A column that finds fewer than two free slots waits and is tried again next frame;
    the game makes it at its own column at the latest;
  - the terrain under an object past the ring (`$EB22`, `wide_cell`) is read from the ROM's map
    (the metatile's solidity byte), the pair switched through `$D783` and given back;
  - the sprite build places each sprite on 16 bits (`$EB5D`, `$F282`, `$F400`, `$F489`,
    `$F399`, `$EEAB`): on the screen as the game does, in a margin written to the second
    sprite page (`$3300`, its high bytes at `$3400`), past it hidden.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An enemy the sweep made in a
  margin sleeps: the object loop (`$DCE7`, `wide_obj`) runs neither its script, nor its
  collisions, nor its fall; it is still removed past the band. Its record is its list entry
  (`$05E8`): a slot the game reuses is never taken for it. It wakes when its column reaches the
  game's own `[K - 1, K + 17]`, where the original makes it, or when one of the player's shots
  comes within 16 pixels of it (it is then hit at once). Greyed with the tint.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: its
  list entry, kind, place, state, frame and flags are kept in a record (12 at most, `$3500`),
  drawn each frame by the game's own draw (`$F282`, from `$EBA6`) in a free slot lent for the
  draw alone. A record whose column reaches the game's own goes, and the game's spawn makes it
  there; one whose column leaves the wide view goes, as the enemy would have been removed; one a
  shot reaches is made again by the spawn, awake (kept a picture while no slot is free). The
  sweep's spawn of a column whose entry is already a picture gives the new slot back.
- **The reserve** (`margin_reserve`). A margin's spawn leaves 4 of the 20 enemy slots free on top
  of its column's two entries, and waits when it cannot. Checked by a build where every margin
  spawn waits (`RES_KEEP` 20): the entries made at the same frames as the original's (stage 1,
  stage 3).
- **Edge spawns** (`margin_edge_spawns`). The generators the game places from the camera rather
  than from a list: the zones' walker (bank 5 `$AF30`: x camera + `$108`, its height scanned
  through `$EB22` row by row), the flyer (`$B07C`), the zone's spawn point (`$AF18`) and bank 7's
  edge entries (`$AB00`) are placed OM further, at the wide view's edge; one-screen rooms (the
  bosses) have no push. Checked in stage 6: born at dx 384 instead of 256.
- **The Gunner's attacks** (`gunner_attacks_4_3`, on). On: his shots (slots 1 to 3) keep the
  game's band (`$DA8F`, `wide_slot_band`) and are not drawn past the screen's edge, as the
  original's. Off: drawn in the margins and removed at the wide band; they can wake a sleeper.
- **CPU time.** The enemies' code runs in the NMI. With `no_slowdown` off, the NMI asks, in play
  (`$34` = 0), for the lines the hack's work of the frame takes (`hack_lines`): a base, a part
  per enemy slot taken, and with the objects' margin a part per enemy the original would not
  have (awake past the game's band, asleep, or a picture). The parts come from the zone's
  instructions counted per frame against the objects (section 5).
- **No slowdown** (component `no_slowdown`, on): `$FD04` asks for 255 lines of overclock. The
  game reads its controllers itself at the NMI's end (`$FD3D`), also during the overclock's
  extra lines (Zaxnes lets the controller ports see time pass there: before that fix the reads
  returned all ones and the game paused itself).
- **Smooth scrolling** (component `smooth_scroll`, `$FD35`): the camera across with its fraction
  and down, unwrapped on 16 bits across the 240-line loop, reported each frame.
- **Invincible** (component `invincible`), bytes only: the three damage tests (`$E5AF`, bank 1
  `$BA1F`, `$B6EB`) skip as for the player's own blinking, the stage clock no longer counts
  (`$F5B4`). The crush still kills (the label says so). The game marks, in the player's
  `$05E8`, each side a moving block or wall pushes him from (bank 0 `$8E43`, `$8ED8`, `$8EEC`,
  `$8FC4`, `$8FFE`); pushed from both sides of one axis it calls `$907B` (the death, `$34` = 2),
  else it moves him by the push (`$68`/`$69`, `$AB0E`). Skipping the death would leave him
  pushed into the other solid thing, inside the terrain, with no way out the game knows; pushing
  him out would need a free place the game never looks for. So it is kept.
- **Level select** (component `level_select`, bank 1 `$ADC5`): Select in play ends the stage the
  game's way (`$34` = 6, `$35` = `$0439`): the tally, then the next stage.
- **The Japanese build** (A12): the same code and RAM; the fixed bank's NMI 12 bytes earlier,
  banks 1, 5, 7 and 9 moved by blocks. The build finds each hook's bytes at its new place, with
  its tables' own addresses, and assembles `wide.s` with `-D JAPAN` (bank 5's and 7's tables, the
  walker's scan).

Not here, for this game:

- the translations found in the Hackset (*Metal Storm* Spanish, CRC `CF521D53`; the two English
  translations of the Japanese build, `1C575064` and `F610D497`) are not in Zaxnes' game
  database, so they get no catalogue entry;
- a stage's start and the one-screen rooms have nothing in their left margin: the map holds no
  column there.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 160 pixels) |
| `invincible` | 1 | off | no damage, the stage clock stopped; being crushed still kills |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in play clears the stage |
| `margin_freeze` | 5 | on | enemies made in a margin asleep until the game's own column, or a shot |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `gunner_attacks_4_3` | 7 | on | the shots unseen past the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the generators placed at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave 4 slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | on | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original. With every option off, nothing of the hack
runs but the reset's request: 6000 frames from power-on (Start, then right, jumps, shots, gravity
flips and a few turns back, Start again after each game over: the game played, fought, lost and
started again) are the original's, the RAM byte for byte at margin 0 and at margin 128 (the picture too at margin 0).
With `margin_enemies` on and `no_slowdown` off, the frames missed (an NMI that finds the logic
busy) over 2000 frames of play, against the original's: stage 1 8 / 11, stage 3 11 / 22, stage 6
10 / 10, stage `$0D` 12 / 13, stage `$10` 18 / 13, stage `$13` 0 / 0 at margin 128; 7, 10, 10,
14, 12, 0 at margin 0 (`hack_lines`).

## 5. Checks

- The margins at margin 128: the stage's walls and floors in both margins, joined to the centre.
- The enemies: the list entries made at margin 0 are a subset of those made at margin 128 (stage
  1, stages 3, 6, `$0D`, `$10` and `$13`): none lost.
- Asleep: margin spawns skipped by the object loop until their column; three woken by shots in
  2000 frames of stage 1 (shots in the margins, attacks off).
- Slotless: fewer slots taken; nine pictures made again by shots in 2000 frames of stage 1.
- The reserve: the build where every margin spawn waits gives the original's entries at the same
  frames (stage 1, stage 3).
- Edge spawns: stage 6's generators born at dx 384 instead of 256.
- Invincible: 2000 frames of stage 1 played into everything: no death (two without), the clock
  stopped.
- Level select: Select at frame 50 of stage 1: "STAGE 2 CLEARED", then stage 2 (`$51` = 1).
- Smooth scrolling: 839 of 839 moving frames at offset 0, at margin 128 and at margin 0.
- Parity: section 4.
- The Japanese build: every hook found, played with margins and enemies.
- A state made without the pack (frame 900 from power-on), loaded with it (default options,
  margin 128): 1000 frames played, the margin asked for again, the enemies in both margins, a
  death and the respawn.
- The controllers with `no_slowdown` (the core's fix): no self-pause over 2000 frames of stage 1.
- Not checked: the smooth y (the probe cannot see it), the crush (none reached by the probe),
  every stage's generators.

### A. `src/wide.s`

```asm
; Metal Storm (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM and the ROM's own tables). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/metalstorm.rs): the stage's
; map, read as the column drawer reads it.
;
; The game's logic runs in its NMI ($FCBF); the main loop is the reset's JMP $FCBA. The core's
; hooks read their options' bits each time; with no objects' margin they give the game's own
; results. Each aid is a component of its own.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: second sprite page; bit 5: high bytes kept per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' high bytes at +4n, flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef OM_MAX
OM_MAX          = 160           ; the objects' margin at most
.endif

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: player_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (second byte): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

; The game.
RESET_GO        = $FC02         ; the reset after its SEI and CLD
NMI_CALL        = $D9F9         ; the NMI's call the frame's settings go on to (every NMI)
PAIR            = $3A           ; the bank pair at $8000-$BFFF (banks 2n and 2n + 1)
SET_PAIR        = $D783         ; maps the pair A (an NMI during the switch redoes it: $58)
STAGE           = $51           ; the stage ($21 and up: the second loop)
CAM_X           = $0710         ; the camera across, pixels and high byte
CAM_X_HI        = $0711
CAM_COL         = $071C         ; the camera's 16-pixel column (the column drawer's)
COLUMN          = $071D         ; the column being drawn / spawned
WIDTH8          = $0700         ; the stage's width in 256 pixels
SPAWN_COLUMN    = $CE45         ; the spawn of a column's two list entries (column $071D)
OBJ_X           = $0480
OBJ_XHI         = $0498
OBJ_ACTIVE      = $0510
OBJ_TYPE        = $0528
OBJ_ID          = $05E8         ; the list entry: its column ($80 + column: the second list)
BAND_RIGHT      = $75           ; the removal band: right $76:$75, left $78:$77
BAND_LEFT       = $77
OUTSIDE         = $0111         ; the byte the collision lookup points at outside the stage (0)
CELL_POINTER    = $6E           ; the collision lookup's answer: a pointer to the cell
CELL_X          = $59           ; the lookup's world x ($5A:$59) and y ($5C:$5B)
CELL_X_HI       = $5A
CELL_Y          = $5B
CELL_GO         = $EB26         ; the lookup past its test of a negative x (A = $5A)
CELL_NEGATIVE   = $EB19         ; the lookup's answer for a negative x
PAD             = $31           ; held: A $01 B $02 Select $04 Start $08 Up $10 Down $20 Left $40 Right $80
; The places of banks 5 and 7 that move in the Japanese build (-D JAPAN; the fixed bank's are
; the same): the zones' spawn x table, the bank 7 edge entry's x table, the walker's scan and
; what follows it.
.ifdef JAPAN
ZONE_X          = $B167
SIDE_X          = $AAF4
WALK_SCAN       = $AFA1
WALK_FOUND      = $AFCF
.else
ZONE_X          = $B105
SIDE_X          = $AB34
WALK_SCAN       = $AF3F
WALK_FOUND      = $AF6D
.endif

; Hack RAM (EXT + $200 up; $3300-$34FF is the second sprite page).
WV_OM           = EXT + $200    ; the objects' margin of this frame (pixels)
WV_OMC          = EXT + $201    ; ... in 16-pixel columns, rounded up
WV_RCOL         = EXT + $202    ; the last column the hack spawned on the right
WV_LCOL         = EXT + $203    ; the first column the hack spawned on the left
WV_STAGE        = EXT + $204    ; the stage and camera column of the last sweep
WV_K            = EXT + $205
WV_LO           = EXT + $206    ; scratch
WV_HI           = EXT + $207
WV_COLSAVE      = EXT + $208    ; the column drawer's $071D, kept across the sweep
WV_PAIRSAVE     = EXT + $209    ; the bank pair, kept across the sweep and the lookups
WV_WIDE         = EXT + $20A    ; the wide band: right $76:$75, left $78:$77 (4 bytes)
WV_ORIG         = EXT + $20E    ; the game's band (4 bytes)
WV_BANDSEL      = EXT + $212    ; the band now in $75-$78: 0 the game's, 1 the wide one
WV_MS           = EXT + $213    ; the sprite being placed: 0 on the screen, $FF left margin, 1 right
WV_P2N          = EXT + $214    ; the second page's sprites placed this build (x 4)
WV_P2OLD        = EXT + $215    ; ... the last build
WV_CELL         = EXT + $216    ; $0111 holds a computed cell (to put back to 0)
WV_TINT         = EXT + $217    ; the sprite build's object is greyed
WV_TARGET       = EXT + $218    ; scratch: the sweep's target column
WV_LEFTMOST     = EXT + $219    ; the stage's last column (16 x width - 1)
WV_SLEEP        = EXT + $220    ; per slot ($18): 0 awake, else the list column + 1 (asleep)
WV_PRE          = EXT + $238    ; per slot ($18): $0510 before a margin's spawn
WV_SID          = EXT + $250    ; per slot ($18): the list entry ($05E8) of an asleep enemy
WV_DREWM        = EXT + $268    ; the object being drawn placed sprites on the second page
WV_P2FIRST      = EXT + $269    ; its first sprite there
WV_SPHI         = EXT + $26A    ; a special object's high byte (a margin)
WV_SPSTART      = EXT + $26B    ; its first sprite on the main page
WV_TILE         = EXT + $26F    ; a margin sprite's tile
WV_VIEWL        = EXT + $270    ; the wide view's left edge (2 bytes), camera - OM, 0 below 0
WV_EDGE         = EXT + $272    ; scratch: the edge spawns' push
WV_Y16          = EXT + $273    ; the smooth scrolling's camera down, followed past the wrap (2)
WV_YPREV        = EXT + $275    ; ... the last frame's $0713
WV_SELPREV      = EXT + $276    ; the level select: Select held at the last frame
WV_PLAY         = EXT + $277    ; the object loop ran since the last NMI (in play)
WV_HXL          = EXT + $278    ; a sleeper's place, for the shots' test
WV_HX           = EXT + $279
WV_HY           = EXT + $27A
WV_AWAKEN       = EXT + $27B    ; a picture hit: its list entry, made again awake
WV_NL           = EXT + $27C    ; hack_lines' sum (2 bytes: run in the NMI, which may interrupt the
                                ; logic's own scratch)

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FC00): the game's SEI and CLD, the
; margin asked for, then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (LDA 4,
; BPL 3); this path takes 21 cycles more than the game's (LDA 2, STA 4, JMP 3, six NOP 12): the
; wait ends on the same cycle, and the game runs as without the hack from there.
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

; No slowdown (the component no_slowdown): the NMI's scroll write ($FD04, in place of
; JSR $D855, every NMI): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      $D855

; Smooth scrolling (the component smooth_scroll): the NMI's end, its logic done ($FD35, in place
; of LDA $0701, its N kept for the BMI): the camera the next picture is scrolled to (the logic set
; $22/$23 from it, bank 1 $B08F), in play only ($34 = 0; the title, the cards, the deaths and the
; pause report nothing). Across: $0711:$0710 and its fraction $070F. Down: the camera $0713 wraps
; at 240 in the stages that loop vertically, so the report follows it as a 16-bit y, each frame's
; motion taken the short way round.
wide_smooth:
    LDA      $34
    BNE      @done
    LDA      CAM_X
    STA      REPORT + 1
    LDA      CAM_X_HI
    STA      REPORT + 2
    LDA      $070F
    STA      REPORT + 3
    LDA      $0713                  ; the motion down since the last frame, -120 to 119
    SEC
    SBC      WV_YPREV
    BCS      :+
    ADC      #$F0                   ; below 0: + 240 (0 to 239)
:   CMP      #$78
    BCC      @down
    SEC                             ; 120 and up: the motion was up (- 240)
    SBC      #$F0
    STA      WV_LO
    LDA      #$FF
    BNE      :+
@down:
    STA      WV_LO
    LDA      #$00
:   STA      WV_HI
    LDA      WV_Y16
    CLC
    ADC      WV_LO
    STA      WV_Y16
    STA      REPORT + 4
    LDA      WV_Y16 + 1
    ADC      WV_HI
    STA      WV_Y16 + 1
    STA      REPORT + 5
    LDA      $0712
    STA      REPORT + 6
    LDA      $0713
    STA      WV_YPREV
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
@done:
    LDA      $0701
    RTS

; Level select (the component level_select): the play frame's call of the object loop (bank 1
; $ADC5, in place of JSR $FF27). Select pressed (its edge from the held byte $31: the game keeps no
; byte of new presses, and uses Select in play nowhere but the pause's menu) in play ends the
; level the game's own way, as a boss destroyed or the level's exit does (bank 4 $9435, bank 5
; $A90D, $AB1E): $34 = 6 with the level's end state $0439, then the next level ($A7D9: $51 + 1).
wide_level:
    LDA      PAD
    AND      #$04
    TAY
    EOR      WV_SELPREV
    STY      WV_SELPREV
    AND      WV_SELPREV
    BEQ      :+
    LDA      $34
    BNE      :+
    LDA      #$06
    STA      $34
    LDA      $0439
    STA      $35
:   JMP      $FF27

; The frame's settings (margin_enemies: at each NMI, $FD27, in place of JSR $D9F9, lag frames
; too): the margin asked for, the objects' margin of the frame (0 with no margin), the overclock
; that pays for the hack's work without no_slowdown (then the controllers read here), the
; collision byte put back.
wide_nmi:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JSR      objects_margin
    STA      WV_OM
    CLC
    ADC      #$0F
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_OMC
    JSR      cell_restore
    LDA      WIDE_OPTIONS           ; with no_slowdown: its own 255 and read
    AND      #OPT_NO_SLOWDOWN
    BNE      @done
    LDY      $34                    ; without: in play ($34 = 0, also at an NMI that finds the
    BEQ      :+                     ; logic still busy) or when the object loop ran since the
    LDA      #$00                   ; last NMI (a death, a stage's end), the lines the hack's work
    LDY      WV_PLAY                ; of the frame takes (hack_lines); 0 on the title, the cards
    BEQ      :++                    ; and the loads (the hack's code barely runs there, the
:   JSR      hack_lines             ; game's timing stays)
:   STA      WIDE_OVERCLOCK
    LDY      #$00
    STY      WV_PLAY
@done:
    JMP      NMI_CALL

; The scanlines of CPU time the hack's work takes in a frame (no_slowdown off), so that the game
; lags as the original does, neither more nor less: a base (the frame's hooks), a part per enemy
; slot taken (its hooks: the loop's calls, the draw, the sprites), and with the objects' margin a
; part per enemy the original would not have: awake past the game's band (the game's own script,
; collisions and draw run for it) and asleep or a picture (its draw), and the sweep's spawns near
; the point where the camera's column moves on. First from the zone's instructions per frame
; against the objects counted (stages 1, 3 and $0D, 1500 frames each: about 560 instructions a
; frame, 96 per slot, 950 of the game's code per extra awake enemy, 360 per picture), then raised
; until the frames missed (an NMI finding the logic busy) over 2000 frames matched the
; original's in stages 1, 3, 6, $0D, $10 and $13 (the logic runs only part of a frame, so a frame
; that lags is one whose work tops it; the averages were too low for those). Capped at 255.
.ifndef LINES_BASE
LINES_BASE      = 32
.endif
.ifndef LINES_SLOT
LINES_SLOT      = 6
.endif
.ifndef LINES_AWAKE
LINES_AWAKE     = 112
.endif
.ifndef LINES_ASLEEP
LINES_ASLEEP    = 40
.endif
.ifndef LINES_SPAWN
LINES_SPAWN     = 48
.endif
hack_lines:
    LDA      #LINES_BASE
    STA      WV_NL
    LDA      #$00
    STA      WV_NL + 1
    LDX      #$17
@slot:
    LDA      OBJ_ACTIVE,X
    BEQ      @next
    LDA      #LINES_SLOT
    JSR      @add
    LDA      WV_OM
    BEQ      @next
    LDA      WV_SLEEP,X
    BNE      @asleep
    LDA      OBJ_X,X                ; past the game's right edge: the original would not have it
    CMP      WV_ORIG
    LDA      OBJ_XHI,X
    SBC      WV_ORIG + 1
    BCS      @awake
    LDA      WV_ORIG + 3            ; left of the game's left edge (none when it wraps below 0)
    BMI      @next
    LDA      OBJ_X,X
    CMP      WV_ORIG + 2
    LDA      OBJ_XHI,X
    SBC      WV_ORIG + 3
    BCS      @next
@awake:
    LDA      #LINES_AWAKE
    JSR      @add
    JMP      @next
@asleep:
    LDA      #LINES_ASLEEP
    JSR      @add
@next:
    DEX
    CPX      #$04
    BCS      @slot
    LDA      WV_OM
    BEQ      @done
    LDA      CAM_X                  ; the camera near the point where $071C moves on (x 8 in a
    AND      #$0F                   ; column, measured: the frames that lagged): the sweep may
    CMP      #$04                   ; spawn the margins' columns in the coming frame (the game's
    BCC      :+                     ; spawn, $CE45, twice)
    CMP      #$0C
    BCS      :+
    LDA      #LINES_SPAWN
    JSR      @add
:   LDY      #RES_SIZE - 1          ; the pictures
:   LDA      WV_RUSE,Y
    BEQ      :+
    LDA      #LINES_ASLEEP
    JSR      @add
:   DEY
    BPL      :--
@done:
    LDA      WV_NL + 1
    BEQ      :+
    LDA      #$FF
    RTS
:   LDA      WV_NL
    RTS
@add:
    CLC
    ADC      WV_NL
    STA      WV_NL
    BCC      :+
    INC      WV_NL + 1
:   RTS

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

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; An object's x is a 16-bit world x ($0498:$0480). The stage's enemies come from two lists
; indexed by the 16-pixel column: when the column drawer draws a column ($071C + $11 scrolling
; right, $071C - 1 scrolling left: bank 1 $BBF8, $BC38) it spawns that column's entries
; ($CC54 JSR $CE45), x = column x 16. The object loop ($DCAE) removes an object past the band
; [camera - 64, camera + 320) ($DA8F). The collisions use world boxes ($E32B); the terrain is a
; ring of 20 columns in RAM ($0300, the column drawer's $D4D8) read by $EB22.
;
; The hack moves the band out by OM, spawns the columns of the margins as the wide view's edge
; reaches them (the same spawn, $CE45), draws the sprites that fall in a margin (on the second
; sprite page, never taking one of the screen's) and answers the terrain lookups past the ring
; from the stage's map in ROM.

; The band ($DCB0, in place of its computation, then on at $DCCE): the game's band, widened by
; OM; first the margins' spawns.
wide_band:
    LDA      #$01
    STA      WV_PLAY
    LDA      CAM_X                  ; the game's: left camera - $40, right camera + $140
    SEC
    SBC      #$40
    STA      WV_ORIG + 2
    LDA      CAM_X_HI
    SBC      #$00
    STA      WV_ORIG + 3
    LDA      CAM_X
    CLC
    ADC      #$40
    STA      WV_ORIG
    LDA      CAM_X_HI
    ADC      #$01
    STA      WV_ORIG + 1
    LDA      WV_ORIG + 2            ; the wide band: OM more on each side
    SEC
    SBC      WV_OM
    STA      WV_WIDE + 2
    LDA      WV_ORIG + 3
    SBC      #$00
    STA      WV_WIDE + 3
    LDA      WV_ORIG
    CLC
    ADC      WV_OM
    STA      WV_WIDE
    LDA      WV_ORIG + 1
    ADC      #$00
    STA      WV_WIDE + 1
    LDA      CAM_X                  ; the wide view's left edge, camera - OM (0 below 0)
    SEC
    SBC      WV_OM
    STA      WV_VIEWL
    LDA      CAM_X_HI
    SBC      #$00
    BCS      :+
    LDA      #$00
    STA      WV_VIEWL
:   STA      WV_VIEWL + 1
    LDX      #$03                   ; the wide band in $75-$78 (OM 0: the game's)
:   LDA      WV_WIDE,X
    STA      BAND_RIGHT,X
    DEX
    BPL      :-
    LDA      #$01
    STA      WV_BANDSEL
    LDA      WV_OM
    BEQ      :+
    JMP      sweep
:   JMP      records_clear

; The band of slot X ($DA8F, in place of LDY $50 / BNE / LDA $04C8,X): the player's shots
; (slots 1-3) with player_attacks_4_3 keep the game's band; the others the wide one. Then the
; game's instructions: A = 0 (Z) when the y tests are skipped ($50 set or $04C8 0), else $04C8,X.
wide_slot_band:
    LDA      WV_OM
    BEQ      @go
    LDY      #$01                   ; the band slot X takes
    CPX      #$04
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    DEY
:   CPY      WV_BANDSEL
    BEQ      @go
    STY      WV_BANDSEL
    TXA
    PHA
    LDX      #$03
    TYA
    BEQ      @orig
:   LDA      WV_WIDE,X
    STA      BAND_RIGHT,X
    DEX
    BPL      :-
    BMI      @set
@orig:
:   LDA      WV_ORIG,X
    STA      BAND_RIGHT,X
    DEX
    BPL      :-
@set:
    PLA
    TAX
@go:
    LDY      $50
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      $04C8,X
    RTS

; The margins' spawns, once a frame in play (from wide_band): the columns the wide view's edges
; reached since the last frame, through the game's own spawn. A new start (another stage, the
; camera jumping) sweeps from the game's own columns. The sweep stops at a column it cannot make
; (no free slot): the column is tried again at the next frame, and the game makes it at its own
; column at the latest.
sweep:
    LDA      WIDTH8                 ; the stage's last column
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    SEC
    SBC      #$01
    STA      WV_LEFTMOST
    LDA      STAGE
    CMP      WV_STAGE
    BNE      @new
    LDA      CAM_COL
    SEC
    SBC      WV_K
    CLC
    ADC      #$02
    CMP      #$05                   ; the camera moved more than 2 columns: a new start
    BCC      @same
@new:
    LDA      STAGE
    STA      WV_STAGE
    LDA      CAM_COL                ; the game's own columns: K + $11 and K - 1
    CLC
    ADC      #$11
    STA      WV_RCOL
    LDA      CAM_COL
    SEC
    SBC      #$01
    STA      WV_LCOL
    JSR      records_clear
@same:
    LDA      CAM_COL
    STA      WV_K
    LDA      PAIR
    STA      WV_PAIRSAVE
    LDA      COLUMN
    STA      WV_COLSAVE
    LDA      WIDE_OPTIONS_HI        ; the records kept or dropped (slotless off: none)
    AND      #OPT_SLOTLESS
    BNE      :+
    JSR      records_clear
:   JSR      records_keep
    ; Right: the columns past WV_RCOL up to K + $11 + OMC.
    LDA      CAM_COL
    CLC
    ADC      #$11
    BCS      @right_done
    CMP      WV_RCOL                ; the game's own column passed the hack's: from there
    BCC      :+
    STA      WV_RCOL
:   LDA      CAM_COL                ; the wide view's: K + $11 + OMC, at most the last column
    CLC
    ADC      #$11
    CLC
    ADC      WV_OMC
    BCS      :+
    CMP      WV_LEFTMOST
    BCC      :++
:   LDA      WV_LEFTMOST
:   STA      WV_TARGET
    CMP      WV_RCOL                ; scrolled back: the columns past the edge made again later
    BCS      @right
    STA      WV_RCOL
@right:
    LDA      WV_RCOL
    CMP      WV_TARGET
    BCS      @right_done
    CLC
    ADC      #$01
    JSR      spawn_column
    BCC      @right_done            ; no slot: tried again next frame
    INC      WV_RCOL
    JMP      @right
@right_done:
    ; Left: the columns before WV_LCOL down to K - 1 - OMC.
    LDA      CAM_COL
    SEC
    SBC      #$01
    BCC      @left_done
    CMP      WV_LCOL                ; the game's own column passed the hack's: from there
    BCS      :+
    STA      WV_LCOL
:   LDA      CAM_COL
    SEC
    SBC      #$01
    SEC
    SBC      WV_OMC
    BCS      :+
    LDA      #$00
:   STA      WV_TARGET
    CMP      WV_LCOL                ; scrolled back: the columns past the edge made again later
    BCC      @left
    STA      WV_LCOL
@left:
    LDA      WV_LCOL
    BEQ      @left_done
    CMP      WV_TARGET
    BEQ      @left_done
    BCC      @left_done
    SEC
    SBC      #$01
    JSR      spawn_column
    BCC      @left_done
    DEC      WV_LCOL
    JMP      @left
@left_done:
    LDA      WV_COLSAVE
    STA      COLUMN
    LDA      WV_PAIRSAVE
    JMP      SET_PAIR

; Spawns column A's list entries with the game's spawn ($CE45, column in $071D); carry clear
; when an entry found no slot (the column to be tried again). Past the stage's last column: none.
spawn_column:
    CMP      WV_LEFTMOST
    BEQ      :+
    BCS      @none
:   STA      COLUMN
    JSR      free_slot_count        ; fewer free slots than a column's two entries: wait (one
    LDY      #$02                   ; would be lost); with margin_reserve, RES_KEEP more kept
    LDA      WIDE_OPTIONS_HI        ; free for the game's own spawns
    AND      #OPT_RESERVE
    BEQ      :+
    LDY      #2 + RES_KEEP
:   STY      WV_HI
    LDA      WV_LO
    CMP      WV_HI
    BCC      @wait
    LDX      #$17                   ; the slots taken before the spawn
:   LDA      OBJ_ACTIVE,X
    STA      WV_PRE,X
    DEX
    BNE      :-
    JSR      SPAWN_COLUMN
    JSR      mark_new
@none:
    SEC
    RTS
@wait:
    CLC
    RTS

; How many enemy slots (4-23) are free, in A.
free_slot_count:
    LDA      #$00
    STA      WV_LO
    LDX      #$17
:   LDA      OBJ_ACTIVE,X
    BNE      :+
    INC      WV_LO
:   DEX
    CPX      #$04
    BCS      :--
    LDA      WV_LO
    RTS

; After a margin's spawn: the slots this spawn took (free before, taken now) marked asleep with
; margin_freeze, until the list column reaches the game's own.
mark_new:
    LDX      #$17
@loop:
    LDA      WV_PRE,X
    BNE      @next
    LDA      OBJ_ACTIVE,X
    BEQ      @next
    LDA      #$00
    STA      WV_SLEEP,X
    JSR      find_record            ; already a picture: this one made again is given back
    BCC      :+
    JSR      free_slot
    JMP      @next
:   LDA      OBJ_ID,X               ; a picture hit, made again: awake
    CMP      WV_AWAKEN
    BEQ      @next
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @next
    LDA      OBJ_ID,X
    STA      WV_SID,X
    LDA      #$01
    STA      WV_SLEEP,X
    LDA      WIDE_OPTIONS_HI        ; slotless: a picture instead (while there is a record free)
    AND      #OPT_SLOTLESS
    BEQ      @next
    JSR      capture
@next:
    DEX
    CPX      #$04
    BCS      @loop
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve): a margin's spawn leaves RES_KEEP of the 20 enemy slots free (on top
; of its column's two entries), and waits when it cannot: tried again at the next frame, made at
; the latest by the game at its own column (wide_band's sweep).
;
; Slotless sleepers (margin_freeze_slotless): an enemy made asleep in a margin gives its slot
; back. It is a record (RES_SIZE of them: its list entry, kind, place, state, frame, flags),
; drawn each frame by the game's own draw ($F282) in a free slot lent for the draw alone, after
; the game's objects (wide_slotless_draw). The game makes it again where it wakes: once its list
; column reaches the game's own columns the record goes, and the game's spawn at its column
; (which no longer finds its entry in a slot) makes it; a record whose column leaves the wide
; view goes too, as the enemy would have been removed. The hack's spawn of a column whose entry
; is already a picture gives the new slot back.

.ifndef RES_KEEP
RES_KEEP        = 4             ; (a test build sets 20: every margin spawn waits)
.endif
RES_SIZE        = 12
WV_RUSE         = EXT + $500    ; per record: 1 taken
WV_RID          = EXT + $510    ; its list entry ($05E8)
WV_RTYPE        = EXT + $520    ; $0528
WV_RXL          = EXT + $530    ; $0480, $0498
WV_RXH          = EXT + $540
WV_RYL          = EXT + $550    ; $04B0, $04C8
WV_RYH          = EXT + $560
WV_RST          = EXT + $570    ; $04E0
WV_RFR          = EXT + $580    ; $04F8
WV_RFL          = EXT + $590    ; $0540
WV_RF2          = EXT + $5A0    ; $0600
WV_RIX          = EXT + $5B0    ; the record being drawn
WV_LEND         = EXT + $5B1    ; the slot lent for it

; Carry set when a record holds slot X's list entry (Y its record). Keeps X.
find_record:
    LDY      #RES_SIZE - 1
:   LDA      WV_RUSE,Y
    BEQ      :+
    LDA      WV_RID,Y
    CMP      OBJ_ID,X
    BEQ      @yes
:   DEY
    BPL      :--
    CLC
    RTS
@yes:
    SEC
    RTS

; Slot X given back free, as the game frees one ($DAF3).
free_slot:
    LDA      #$00
    STA      OBJ_ACTIVE,X
    STA      $06A8,X
    STA      WV_SLEEP,X
    LDA      #$80
    STA      OBJ_XHI,X
    STA      OBJ_ID,X
    RTS

; Asleep slot X into a free record, its slot given back (none free: it stays in its slot).
capture:
    LDY      #RES_SIZE - 1
:   LDA      WV_RUSE,Y
    BEQ      :+
    DEY
    BPL      :-
    RTS
:   LDA      #$01
    STA      WV_RUSE,Y
    LDA      OBJ_ID,X
    STA      WV_RID,Y
    LDA      OBJ_TYPE,X
    STA      WV_RTYPE,Y
    LDA      OBJ_X,X
    STA      WV_RXL,Y
    LDA      OBJ_XHI,X
    STA      WV_RXH,Y
    LDA      $04B0,X
    STA      WV_RYL,Y
    LDA      $04C8,X
    STA      WV_RYH,Y
    LDA      $04E0,X
    STA      WV_RST,Y
    LDA      $04F8,X
    STA      WV_RFR,Y
    LDA      $0540,X
    STA      WV_RFL,Y
    LDA      $0600,X
    STA      WV_RF2,Y
    JMP      free_slot

; The records kept (from wide_band, each frame before the sweep): a record whose list column is in
; the game's own columns [K - 1, K + 17] (the game makes it there) or past the wide view's
; [K - 1 - OMC, K + 17 + OMC] goes. A new start (wide_band) drops them all.
records_keep:
    LDY      #RES_SIZE - 1
@loop:
    LDA      WV_RUSE,Y
    BEQ      @next
    JSR      record_hit             ; hit by a shot: made again awake (the record gone)
    LDA      WV_RUSE,Y
    BEQ      @next
    LDA      WV_RID,Y
    AND      #$7F
    STA      WV_LO
    LDA      CAM_COL                ; past K + 17 + OMC: gone; past K + 17: kept
    CLC
    ADC      #$11
    BCS      @inside_right
    CMP      WV_LO
    BCS      @inside_right
    CLC
    ADC      WV_OMC
    BCS      @next
    CMP      WV_LO
    BCS      @next
    BCC      @drop
@inside_right:                      ; at most K + 17: below K - 1 - OMC gone, below K - 1 kept
    LDA      CAM_COL
    SEC
    SBC      #$01
    BCC      @drop
    CMP      WV_LO
    BEQ      @drop
    BCC      @drop
    SEC
    SBC      WV_OMC
    BCC      @next
    CMP      WV_LO
    BCC      @next
    BEQ      @next
@drop:
    LDA      #$00
    STA      WV_RUSE,Y
@next:
    DEY
    BPL      @loop
    RTS

; Record Y hit by one of the player's shots: its column spawned again by the game's spawn, this
; entry awake (mark_new leaves WV_AWAKEN's entry awake), the record gone; kept when no slot is
; free. Keeps Y.
record_hit:
    LDA      WV_RXL,Y
    STA      WV_HXL
    LDA      WV_RXH,Y
    STA      WV_HX
    LDA      WV_RYL,Y
    STA      WV_HY
    JSR      shot_near
    BCC      @done
    TYA
    PHA
    LDA      #$00
    STA      WV_RUSE,Y
    LDA      WV_RID,Y
    STA      WV_AWAKEN
    AND      #$7F
    JSR      spawn_column
    PLA
    TAY
.ifdef DEBUGWAKE
    BCC      :+
    INC      EXT + $2F1
    SEC
:
.endif
    BCS      :+
    LDA      #$01                   ; no slot: still a picture
    STA      WV_RUSE,Y
:   LDA      #$FF
    STA      WV_AWAKEN
@done:
    RTS

records_clear:
    LDA      #$FF                   ; no picture being made again
    STA      WV_AWAKEN
    LDY      #RES_SIZE - 1
    LDA      #$00
:   STA      WV_RUSE,Y
    DEY
    BPL      :-
    RTS

; The records' pictures ($EBA6, in place of LDX $61 / LDA $0715, after the game's objects are
; drawn): each one through the game's draw in a free slot lent for it (its fields put in, asleep
; for the tint), the slot given back after; then the game's instructions.
wide_slotless_draw:
    LDA      WV_OM
    BNE      :+
    JMP      @done
:   LDY      #RES_SIZE - 1
@loop:
    LDA      WV_RUSE,Y
    BNE      :+
    JMP      @next
:
    LDX      #$17                   ; a free slot to lend
:   LDA      OBJ_ACTIVE,X
    BEQ      :+
    DEX
    CPX      #$04
    BCS      :-
    BCC      @done
:   STY      WV_RIX
    LDA      WV_RID,Y
    STA      OBJ_ID,X
    STA      WV_SID,X
    LDA      WV_RTYPE,Y
    STA      OBJ_TYPE,X
    LDA      WV_RXL,Y
    STA      OBJ_X,X
    LDA      WV_RXH,Y
    STA      OBJ_XHI,X
    LDA      WV_RYL,Y
    STA      $04B0,X
    LDA      WV_RYH,Y
    STA      $04C8,X
    LDA      WV_RST,Y
    STA      $04E0,X
    LDA      WV_RFR,Y
    STA      $04F8,X
    LDA      WV_RFL,Y
    STA      $0540,X
    LDA      WV_RF2,Y
    STA      $0600,X
    LDA      #$00
    STA      $0678,X
    STA      $06A8,X
    STA      $0558,X
    STA      $0570,X
    LDA      #$80
    STA      OBJ_ACTIVE,X
    LDA      #$01
    STA      WV_SLEEP,X
    STX      WV_LEND
    LDY      $61                    ; (the page full, the game skipped this hook: $EB93)
    JSR      $F282
    LDX      WV_LEND
    JSR      free_slot
    LDY      WV_RIX
@next:
    DEY
    BMI      @done
    JMP      @loop
@done:
    LDX      $61
    LDA      $0715
    RTS

; Two kinds of enemies are removed once they are left of the screen, not drawn and seen before
; (bank 5 $A66D; bank 9 $B2FB, which also counts its kind down): the test of their x against the
; camera ($A67C, $B303, in place of CMP $0711 / BCC / BNE / LDA $0480,X / CMP $0710 / BCx): carry
; set when x is right of the wide view's left edge instead, so that they go on in the left margin
; and are removed past it.
wide_left:
    LDA      OBJ_X,X
    CMP      WV_VIEWL
    LDA      OBJ_XHI,X
    SBC      WV_VIEWL + 1
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The game makes some enemies at the screen's edge rather than
; from the stage's lists: the zones of a stage (bank 5 $AB28, by the camera's column) run
; generators: zones $0A-$0D (stage 3) make a walker at the right edge, x = camera + $108, on the
; first floor of that column ($AF30), zone $22 (stage 5) a flyer there ($B07C); zones 1-4, 6 and
; 9 set their spawn point at the zone's start, camera + $FF (camera + $F0 for zone 1: $AF0E); and
; an enemy of bank 7 enters at the left or the right edge, camera - 16 or + 255 ($AB00). With the
; option they come out of the wide view's edges, OM farther (the removal band is OM wider: the
; game's slack before its band is kept). The game's caps stay (its counts $0433). Not in a stage
; one screen wide (the screen's edge is the room's: zone 9's room, stage 4).

; The push: OM with margin_edge_spawns in a stage wider than a screen, 0 otherwise.
edge_push:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    LDA      WIDTH8
    CMP      #$02
    BCC      :+
    LDA      WV_OM
    RTS
:   LDA      #$00
    RTS

; The walker's place ($AF30, in place of $5A:$59 = camera + $108): without a push, the game's
; column and its scan for the first floor from the top ($AF3F, which walks the terrain ring's
; rows itself); pushed, the column OM farther, its rows asked one by one through the lookup
; (wide_cell answers past the ring from the map), then on with the game at $AF6D.
wide_edge_walker:
    JSR      wide_edge59
    LDA      WV_LO
    CMP      #$08
    BNE      :+
    JMP      WALK_SCAN
:   LDA      #$00
    STA      CELL_Y
    STA      CELL_Y + 1
@row:
    JSR      $EB22
    LDY      #$00
    LDA      (CELL_POINTER),Y
    LSR      A
    BCS      @found
    LDA      CELL_Y
    CLC
    ADC      #$10
    STA      CELL_Y
    CMP      #$F0
    BCC      @row
@found:
    JMP      WALK_FOUND

; $5A:$59 = camera + $108 + the push (WV_LO: $08 + the push).
wide_edge59:
    JSR      edge_push
    CLC
    ADC      #$08
    STA      WV_LO
    LDA      #$01
    ADC      #$00
    STA      WV_HI
    LDA      CAM_X
    CLC
    ADC      WV_LO
    STA      CELL_X
    LDA      CAM_X_HI
    ADC      WV_HI
    STA      CELL_X_HI
    RTS

; The flyer's x ($B07C, in place of $0498,X:$0480,X = camera + $108, then on at $B08D).
wide_edge_obj:
    JSR      wide_edge59
    LDA      CELL_X
    STA      OBJ_X,X
    LDA      CELL_X_HI
    STA      OBJ_XHI,X
    RTS

; A zone's spawn point ($AF18, in place of $0435:$0434 = camera + $B105,Y, then on at $AF2A): an
; offset of $F0 and up (the right edge) pushed out.
wide_edge_point:
    LDA      ZONE_X,Y
    STA      WV_LO
    LDA      #$00
    STA      WV_HI
    LDA      WV_LO
    CMP      #$F0
    BCC      :+
    JSR      edge_push
    CLC
    ADC      WV_LO
    STA      WV_LO
    BCC      :+
    INC      WV_HI
:   LDA      CAM_X
    CLC
    ADC      WV_LO
    STA      $0434
    LDA      CAM_X_HI
    ADC      WV_HI
    STA      $0435
    RTS

; The bank 7 enemy's entry at an edge ($AB00, in place of $0498,X:$0480,X = camera + the word
; $AB34,Y, then on at $AB13): -16 pushed left, +255 pushed right.
wide_edge_side:
    JSR      edge_push
    STA      WV_EDGE
    LDA      SIDE_X,Y
    STA      WV_LO
    LDA      SIDE_X + 1,Y
    STA      WV_HI
    BMI      @left
    LDA      WV_LO
    CLC
    ADC      WV_EDGE
    STA      WV_LO
    BCC      @set
    INC      WV_HI
    BNE      @set
@left:
    LDA      WV_LO
    SEC
    SBC      WV_EDGE
    STA      WV_LO
    BCS      @set
    DEC      WV_HI
@set:
    LDA      CAM_X
    CLC
    ADC      WV_LO
    STA      OBJ_X,X
    LDA      CAM_X_HI
    ADC      WV_HI
    STA      OBJ_XHI,X
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, margin_freeze_tint). An enemy the hack made in a margin (its
; column past the game's own) sleeps: the object loop runs neither its script and movement
; ($DD48), nor its collisions with the player and his shots ($E32B), nor its fall ($DB9B), so it
; cannot hurt nor be hurt; it is still removed past the band. It wakes when its list column
; reaches the game's own columns [K - 1, K + 17], where the game would have made it. Its sprites
; are greyed with margin_freeze_tint.

; The object loop's calls ($DCE7, in place of JSR $DD48 / JSR $E32B / JSR $DB9B).
wide_obj:
    JSR      is_asleep
    BEQ      :+
    JSR      shot_on                ; hit by one of the player's shots: awake, hit at once
    BCS      :+
    RTS
:   JSR      $DD48
    JSR      $E32B
    JMP      $DB9B

; Carry set when one of the player's shots (slots 1-3) is within 16 pixels of the place
; WV_HX:WV_HXL, WV_HY (an asleep enemy's or a picture's) on both axes: the sleeper wakes, as hit.
; shot_on takes slot X's place (and wakes it). Keeps X.
shot_on:
    LDA      OBJ_X,X
    STA      WV_HXL
    LDA      OBJ_XHI,X
    STA      WV_HX
    LDA      $04B0,X
    STA      WV_HY
    JSR      shot_near
    BCC      :+
.ifdef DEBUGWAKE
    INC      EXT + $2F0
.endif
    LDA      #$00
    STA      WV_SLEEP,X
:   RTS

shot_near:
    TXA
    PHA
    LDX      #$03
@loop:
    LDA      OBJ_ACTIVE,X
    BEQ      @next
    LDA      OBJ_X,X                ; |dx| < 16: dx + 16 below 32 (16 bits)
    SEC
    SBC      WV_HXL
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      WV_HX
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      #$10
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    BNE      @next
    LDA      WV_LO
    CMP      #$20
    BCS      @next
    LDA      $04B0,X                ; |dy| < 16 (the shots are on the same screen height)
    SEC
    SBC      WV_HY
    CLC
    ADC      #$10
    CMP      #$20
    BCS      @next
    PLA
    TAX
    SEC
    RTS
@next:
    DEX
    BNE      @loop
    PLA
    TAX
    CLC
    RTS

; A slot's init ($D45E, in place of LDA #$00 / STA $04C8,X; every spawn goes through it): awake.
wide_init:
    LDA      #$00
    STA      WV_SLEEP,X
    STA      $04C8,X
    RTS

; Z clear when slot X sleeps (its record checked: the slot still the one the hack made); an
; enemy whose list column reached the game's own wakes here. Keeps X and Y.
is_asleep:
    LDA      WV_SLEEP,X
    BEQ      @awake
    LDA      OBJ_ACTIVE,X
    BEQ      @wake
    LDA      OBJ_ID,X
    CMP      WV_SID,X
    BNE      @wake
    AND      #$7F                   ; its column against [K - 1, K + 17]
    STA      WV_LO
    LDA      CAM_COL
    CLC
    ADC      #$11
    BCS      :+
    CMP      WV_LO
    BCC      @asleep
:   LDA      CAM_COL
    BEQ      @wake
    SEC
    SBC      #$01
    CMP      WV_LO
    BEQ      @wake
    BCS      @asleep
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@awake:
    LDA      #$00
    RTS
@asleep:
    LDA      #$01
    RTS

; ---------------------------------------------------------------------------------------------
; The terrain past the ring (the collision lookup $EB22, in place of LDA $5A / BMI $EB19): a
; world x whose column is outside the ring the column drawer keeps ([K - 1, K + 17], K the
; camera's column) is answered from the stage's map in ROM, read as the drawer fills the ring
; ($D4D8: the stage's collision table at the word $800A of bank 8, 4 cells per metatile), the
; cell put in $0111 (the game's own "outside" byte, put back to 0 at the next lookup and each
; NMI). Inside the ring, or with no objects' margin: the game's lookup.
wide_cell:
    JSR      cell_restore
    LDA      WV_OM
    BEQ      @game
    LDA      CELL_X_HI
    BMI      @game
    STA      WV_HI                  ; the column: x / 16 (the stages are at most 128 columns)
    LDA      CELL_X
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LDY      WV_HI
    BNE      @game                  ; past the stage: the game's
    STA      WV_LO
    LDA      CAM_COL
    SEC
    SBC      #$01
    BCC      :+                     ; K - 1 below 0: the left edge is 0
    CMP      WV_LO
    BEQ      @game
    BCS      @rom
:   LDA      CAM_COL
    CLC
    ADC      #$11
    BCS      @game
    CMP      WV_LO
    BCS      @game
@rom:
    LDA      WV_LO
    CMP      WV_LEFTMOST
    BEQ      :+
    BCS      @game                  ; past the stage's end: the game's answer
:   JSR      rom_cell
    STA      OUTSIDE
    LDA      #$01
    STA      WV_CELL
    LDA      #<OUTSIDE
    STA      CELL_POINTER
    LDA      #>OUTSIDE
    STA      CELL_POINTER + 1
    RTS
@game:
    LDA      CELL_X_HI
    BMI      :+
    JMP      CELL_GO
:   JMP      CELL_NEGATIVE

; $0111 back to the game's 0 when a computed cell was left there.
cell_restore:
    LDA      WV_CELL
    BEQ      :+
    LDA      #$00
    STA      OUTSIDE
    STA      WV_CELL
:   RTS

; The cell of column WV_LO, at the lookup's y $5B, from the map (bank pair 4, banks 8 and 9): the
; metatile at row y / 32, column / 2 (stride $0700 x 8), its collision byte (y / 16 & 1) x 2 +
; (column & 1). The pair is put back after.
rom_cell:
    TXA
    PHA
    LDA      $24                    ; the caller's pointers kept
    PHA
    LDA      $25
    PHA
    LDA      $26
    PHA
    LDA      $27
    PHA
    LDA      PAIR
    PHA
    LDA      #$04
    JSR      SET_PAIR
    LDA      STAGE                  ; $8000 + 2 x stage (less $21 from the second loop)
    CMP      #$21
    BCC      :+
    SBC      #$21
:   ASL      A
    STA      WV_TARGET
    LDA      $800C                  ; the map: the word at ($800C) + 2 x stage
    STA      $24
    LDA      $800D
    STA      $25
    LDY      WV_TARGET
    LDA      ($24),Y
    STA      $26
    INY
    LDA      ($24),Y
    STA      $27
    LDA      CELL_Y                 ; + (y / 32) x stride + column / 2
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      WV_LO
    LSR      A
    CLC
    ADC      $26
    STA      $26
    BCC      :+
    INC      $27
:   CPX      #$00
    BEQ      @row
:   LDA      WIDTH8                 ; stride = $0700 x 8
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      $26
    STA      $26
    BCC      :+
    INC      $27
:   DEX
    BNE      :--
@row:
    LDY      #$00
    LDA      ($26),Y                ; the metatile
    STA      WV_HI
    LDA      $800A                  ; the collision table: the word at ($800A) + 2 x stage
    STA      $24
    LDA      $800B
    STA      $25
    LDY      WV_TARGET
    LDA      ($24),Y
    STA      $26
    INY
    LDA      ($24),Y
    STA      $27
    LDA      #$00                   ; + metatile x 4
    STA      $25
    LDA      WV_HI
    ASL      A
    ROL      $25
    ASL      A
    ROL      $25
    CLC
    ADC      $26
    STA      $26
    LDA      $25
    ADC      $27
    STA      $27
    LDA      CELL_Y                 ; the cell: (y / 16 & 1) x 2 + (column & 1)
    AND      #$10
    LSR      A
    LSR      A
    LSR      A
    STA      WV_HI
    LDA      WV_LO
    AND      #$01
    ORA      WV_HI
    TAY
    LDA      ($26),Y
    STA      WV_HI
    PLA
    JSR      SET_PAIR
    PLA
    STA      $27
    PLA
    STA      $26
    PLA
    STA      $25
    PLA
    STA      $24
    PLA
    TAX
    LDA      WV_HI
    RTS

; ---------------------------------------------------------------------------------------------
; The sprites. The object sprite build ($F282 and its placers $F400, $F489) writes a sprite of
; each 8 x 16 cell whose x less the camera has a high byte of 0 ($72), and goes on at the page's
; next sprite ($FAF4,X) until it is back at the build's start ($42, which turns by $30 each
; frame). A sprite in a margin goes to the second page instead (64 sprites, $5300), its main
; page entry left hidden and not used up: the screen's sprites are never pushed out.

; The build's start ($EB5D, in place of INC $0431): the high bytes kept per page, the second
; page's sprites of the last build hidden, then the game's INC.
wide_spr_start:
    LDA      #$24
    STA      WIDE_LAYOUT
    LDA      #$02
    STA      WIDE_PAGE
    LDX      WV_P2N
    STX      WV_P2OLD
    LDY      #$00
:   CPY      WV_P2OLD
    BCS      :+
    LDA      #$F0
    STA      PAGE2,Y
    LDA      #$00
    STA      PAGE2_HI,Y
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    BNE      :-
:   LDA      #$00
    STA      WV_P2N
    STA      WV_MS
    INC      $0431
    RTS

; An object's draw ($F282, in place of STX $60 / STY $61): the game's, and the object's sprites
; on the second page counted from here.
wide_obj_draw:
    STX      $60
    STY      $61
    LDA      #$00
    STA      WV_DREWM
    STA      WV_TINT
    LDA      WV_P2N
    STA      WV_P2FIRST
    LDA      WV_SLEEP,X             ; an asleep enemy's sprites greyed with margin_freeze_tint
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   RTS

; After an object's sprites are placed ($F399, in place of CPX $61 / BEQ $F3C6 / STX $61, the BEQ
; kept): Z set when the game takes the object as not drawn (no sprite on the screen). Its sprites
; in a margin count as drawn with margin_freeze off (the object falls and moves there); with it
; on they do not, as in the original off the screen (no fall, and the objects that stop when not
; drawn, $0600 bit 6, stop: $F3C6), and such a stopped object is greyed with the tint.
wide_drawn:
    CPX      $61
    BNE      @drawn
    LDA      WV_DREWM
    BEQ      @not
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @drawn
    LDY      $60                    ; stopped by the game: its sprites greyed
    LDA      $0600,Y
    AND      #$40
    BEQ      @not
    LDA      OBJ_ACTIVE,Y
    BPL      @not
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @not
    LDY      WV_P2FIRST
:   CPY      WV_P2N
    BCS      @not
    LDA      #$01
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    BNE      :-
@not:
    LDA      #$00
    RTS
@drawn:
    STX      $61
    LDA      #$01
    RTS

; The special objects' draw (types $80 and up: the player's shots, the enemies' shots, items;
; $EEAB, in place of JMP ($0036) to the type's drawer). Those drawers place one to four sprites
; from $71 (x less the camera) and $73, and skip the object when $72 (its high byte) is not 0
; (the types $85-$88 never test it). An object in a margin of OM is drawn with $72 = 0, then its
; sprites go to the second page with its high byte, the main page's entries given back. The types
; $83, $89 and $8A place theirs through $F487 (wide_sx). The player's shots with
; player_attacks_4_3 stay the game's.
wide_special:
    LDA      $72
    BNE      @try
@game:
    JMP      ($0036)
@try:
    JSR      margin_of
    BEQ      @game
    STA      WV_SPHI
    LDA      OBJ_TYPE,X
    CMP      #$83
    BEQ      @game
    CMP      #$89
    BEQ      @game
    CMP      #$8A
    BEQ      @game
    JSR      hidden_attack
    BNE      @game
    LDA      #$00
    STA      $72
    STA      $76
    LDA      $61
    STA      WV_SPSTART
    JSR      @game                  ; the drawer, back here
    LDX      WV_SPSTART             ; its sprites to the second page
@move:
    CPX      $61
    BEQ      @moved
    LDY      WV_P2N
    CPY      #$FC
    BCS      :+
    LDA      $0200,X
    STA      PAGE2,Y
    LDA      $0201,X
    STA      PAGE2 + 1,Y
    LDA      $0202,X
    STA      PAGE2 + 2,Y
    LDA      $0203,X
    STA      PAGE2 + 3,Y
    LDA      WV_SPHI
    STA      PAGE2_HI,Y
    LDA      #$00
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_P2N
:   LDA      #$F0
    STA      $0200,X
    LDA      $FAF4,X
    TAX
    JMP      @move
@moved:
    LDX      $60
    LDA      WIDE_OPTIONS           ; with margin_freeze: not drawn, as off the screen
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$00
    STA      $06A8,X
:   LDY      WV_SPSTART
    STY      $61
    RTS

; A = $FF (left) or 1 (right) when the place $72:$71 (x less the camera) is in a margin of OM,
; else 0 (Z set).
margin_of:
    LDA      WV_OM
    BEQ      @no
    LDA      $72
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @no
    LDA      $71                    ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @no
    LDA      #$FF
    RTS
@right:
    LDA      $71                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @no
    LDA      #$01
    RTS
@no:
    LDA      #$00
    RTS

; A sprite's x, in the object placer ($F400, in place of LDA $72 / BNE skip / LDA $71 /
; STA $0203,X, the BNE kept): Z set when the game places it. On the screen: the game's (greyed
; for an asleep enemy). In a margin of OM: written to the second page here, as the game's next
; instructions ($F409-$F442) would have written it to the main page (its y, its tile from $0130
; with bit 0 set, the attributes $62 or $79 by the tile's bit 0), the main page's entry left for
; the next sprite; Z clear, the game going on with its next cell. Past the margin: skipped (Z
; clear), as the game skips one off the screen.
wide_sx1:
    LDA      $72
    BNE      @off
    LDA      $71
    STA      $0203,X
    LDA      WV_TINT
    BNE      tint_main
    RTS
@off:
    JSR      margin_sprite
    BEQ      skip_sprite
    LDY      $7A                    ; the tile; a blank one is not placed ($F423)
    LDA      $0130,Y
    BEQ      skip_sprite
    LSR      A
    BCS      :+
    SEC
    ROL      A
    STA      WV_TILE
    LDA      $62
    JMP      page2_sprite
:   ROL      A
    STA      WV_TILE
    LDA      $79
    JMP      page2_sprite

; The same in the explosions' and the HUD's placer ($F489, in place of the same instructions):
; its tile from $0130 as it is, its attributes from $0150 ($F492-$F4BB).
wide_sx2:
    LDA      $72
    BNE      @off
    LDA      $71
    STA      $0203,X
    LDA      WV_TINT
    BNE      tint_main
    RTS
@off:
    JSR      margin_sprite
    BEQ      skip_sprite
    LDY      $7A
    LDA      $0130,Y
    BEQ      skip_sprite
    STA      WV_TILE
    LDA      $0150,Y
    JMP      page2_sprite

; An asleep enemy's sprite on the screen: greyed (A = 1). Z set: placed.
tint_main:
    STA      WIDE_SPRHI + 1,X
    LDA      #$00
    RTS

; Z clear: the game goes on with its next cell, nothing placed on the main page.
skip_sprite:
    LDA      #$01
    RTS

; A sprite of the object in a margin: A = its high byte ($FF, 1), Z clear; Z set when it is in no
; margin, past the screen's edge in the y the game takes ($74 0 and $73 below $F0, or a stage that
; wraps, $50), or one of the player's shots with player_attacks_4_3 on (not drawn past the screen's
; edge, as in the original).
margin_sprite:
    JSR      margin_of
    BEQ      @no
    STA      WV_MS
    LDA      $50
    BNE      :+
    LDA      $74
    BNE      @no
    LDA      $73
    CMP      #$F0
    BCS      @no
:   JSR      hidden_attack
    BNE      @no
    LDA      WV_MS
    RTS
@no:
    LDA      #$00
    RTS

; A margin's sprite to the second page (while it has room): y $73, the tile WV_TILE, the
; attributes A, x $71, its high byte WV_MS and the tint. Z clear (the game's next cell).
page2_sprite:
    LDY      WV_P2N
    CPY      #$FC
    BCS      @full
    STA      PAGE2 + 2,Y
    LDA      $73
    STA      PAGE2,Y
    LDA      WV_TILE
    STA      PAGE2 + 1,Y
    LDA      $71
    STA      PAGE2 + 3,Y
    LDA      WV_MS
    STA      PAGE2_HI,Y
    LDA      WV_TINT
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_P2N
    LDA      #$01
    STA      WV_DREWM
@full:
    LDA      #$01
    RTS

; Z clear when the object being drawn ($60) is one of the player's shots (slots 1-3) and
; player_attacks_4_3 is on: not drawn past the screen's edge, as in the original.
hidden_attack:
    LDA      $60
    BEQ      :+
    CMP      #$04
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    RTS
:   LDA      #$00
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Metal Storm (USA) widescreen hack pack.

Usage: python -I tools/build.py <Metal Storm (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/metalstorm.rs).
"""

NAME = 'Metal Storm (USA) widescreen'
SOURCE_CRC = 0xBCACBBF4         # Metal Storm (USA), data without the header
# The builds: (name, region, places moved from the USA's, assembler defines). Juuryoku Soukou Metal
# Storm (Japan): the same code and RAM, the fixed bank's NMI 12 bytes earlier, banks 1, 5, 7 and
# 9 moved by blocks (the hooks' bytes found at their new places, and the jumps' targets with them);
# wide.s takes bank 5's and 7's tables and the walker's scan with -D JAPAN.
JAPAN = {
    0xFD27: 0xFD1B, 0xFD04: 0xFCF8, 0xFD35: 0xFD29,
    (5, 0xA67C): (5, 0xA6DE), (9, 0xB303): (9, 0xB2CB),
    (5, 0xAF30): (5, 0xAF92), (5, 0xB07C): (5, 0xB0DE), (5, 0xAF18): (5, 0xAF7A),
    (7, 0xAB00): (7, 0xAAC0),
    (1, 0xBA1F): (1, 0xB99F), (1, 0xB6EB): (1, 0xB66B), (1, 0xADC5): (1, 0xAD45),
    # their bytes where the build's own table addresses differ (D20)
    ('bytes', (5, 0xAF18)): 'b9 67 b1 18 6d 10 07 8d 34 04 ad 11 07 69 00 8d 35 04',
    ('bytes', (7, 0xAB00)): 'ad 10 07 18 79 f4 aa 9d 80 04 ad 11 07 79 f5 aa 9d 98 04',
    # the jumps' targets (bank 5, bank 7)
    0xB08D: 0xB0EF, 0xAF2A: 0xAF8C, 0xAB13: 0xAAD3,
}
BUILDS = {
    0xBCACBBF4: (NAME, 'ntsc', {}, ()),
    0xFDB8AA9A: ('Juuryoku Soukou Metal Storm (Japan) widescreen', 'ntsc', JAPAN, ('JAPAN',)),
}


def target(address):
    """A jump's target in the build being made."""
    return BUILD[2].get(address, address)
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)


def bne(at, target):
    """A branch at `at` (its opcode's place) to `target`."""
    offset = target - (at + 2)
    assert -128 <= offset < 128, hex(at)
    return offset & 0xFF


# The widescreen's patches: (place, the game's bytes, the new bytes). The reset only: the margin
# asked for once (src/wide.s: no code of the widescreen runs in a frame with every option off,
# and the reset's wait ends on the game's own cycle).
HOOKS = [
    (0xFFFC, '00 fc', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The enemies in the margins, a component of their own (applied only with margin_enemies on: with
# it off no code of the pack runs in a frame; the other widescreen options' bits are read by its
# code, and with no margin it gives the game's results): the frame's settings at each NMI
# (JSR $D9F9), the object loop's band and the
# margins' spawns, each slot's band, the terrain lookup past the ring, the sprite build's start,
# an object's draw, its sprites' x, the object counted as drawn, the special objects' draw, and
# the object loop's calls (asleep enemies: margin_freeze and its tint).
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    (0xFD27, '20 f9 d9', lambda s: jsr(s['wide_nmi'])),
    (0xDCB0, 'ad 10 07 38 e9 40 85 77 ad 11 07 e9 00 85 78 ad 10 07 18 69 40 85 75 ad 11 07 69 01 85 76',
     lambda s: jsr(s['wide_band']) + jmp(0xDCCE)),
    (0xDA8F, 'a4 50 d0 1d bd c8 04',
     lambda s: jsr(s['wide_slot_band']) + bytes([0xF0, bne(0xDA92, 0xDAB0)])),
    (0xEB22, 'a5 5a 30 f3', lambda s: jmp(s['wide_cell'])),
    (0xEB5D, 'ee 31 04', lambda s: jsr(s['wide_spr_start'])),
    (0xF282, '86 60 84 61', lambda s: jsr(s['wide_obj_draw'])),
    (0xF400, 'a5 72 d0 47 a5 71 9d 03 02',
     lambda s: jsr(s['wide_sx1']) + bytes([0xD0, bne(0xF403, 0xF44B)])),
    (0xF489, 'a5 72 d0 37 a5 71 9d 03 02',
     lambda s: jsr(s['wide_sx2']) + bytes([0xD0, bne(0xF48C, 0xF4C4)])),
    (0xF399, 'e4 61 f0 29 86 61',
     lambda s: jsr(s['wide_drawn']) + bytes([0xF0, bne(0xF39C, 0xF3C6)])),
    (0xEEAB, '6c 36 00', lambda s: jmp(s['wide_special'])),
    (0xDCE7, '20 48 dd 20 2b e3 20 9b db', lambda s: jsr(s['wide_obj']) + jmp(0xDCF0)),
    # Slotless sleepers (margin_freeze_slotless, its bit read by the code): after the game's
    # objects are drawn (LDX $61 / LDA $0715), the records' pictures.
    (0xEBA6, 'a6 61 ad 15 07', lambda s: jsr(s['wide_slotless_draw'])),
    # Two kinds removed once left of the screen (banks 5 and 9): left of the wide view instead.
    ((5, 0xA67C), 'cd 11 07 90 0a d0 20 bd 80 04 cd 10 07 b0 18',
     lambda s: jsr(s['wide_left']) + bytes([0xB0, bne(0xA67F, 0xA6A3), 0x90, bne(0xA681, 0xA68B)])),
    ((9, 0xB303), 'cd 11 07 90 71 d0 08 bd 80 04 cd 10 07 90 67',
     lambda s: jsr(s['wide_left']) + bytes([0x90, bne(0xB306, 0xB379), 0xB0, bne(0xB308, 0xB312)])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the zones' walker column and
    # flyer x at the right edge, a zone's spawn point, the bank 7 enemy's entry at an edge.
    ((5, 0xAF30), 'ad 10 07 18 69 08 85 59 ad 11 07 69 01 85 5a',
     lambda s: jmp(s['wide_edge_walker'])),
    ((5, 0xB07C), 'ad 10 07 18 69 08 9d 80 04 ad 11 07 69 01 9d 98 04',
     lambda s: jsr(s['wide_edge_obj']) + jmp(target(0xB08D))),
    ((5, 0xAF18), 'b9 05 b1 18 6d 10 07 8d 34 04 ad 11 07 69 00 8d 35 04',
     lambda s: jsr(s['wide_edge_point']) + jmp(target(0xAF2A))),
    ((7, 0xAB00), 'ad 10 07 18 79 34 ab 9d 80 04 ad 11 07 79 35 ab 9d 98 04',
     lambda s: jsr(s['wide_edge_side']) + jmp(target(0xAB13))),
])
# The game's code the hack relies on: (place, length): the reset's start, the spawn, the pair
# switch, the lookup's answers, the sprite placers the hack follows
# for a margin's sprite ($F409-$F442, $F492-$F4BB).
CHECKS = [(0xFC02, 0x04), (0xCE45, 0x1B), (0xD783, 0x2C), (0xEB19, 0x09), (0xEB26, 0x04),
          (0xD9F9, 0x03), (0xDCCE, 0x08), (0xF409, 0x3A), (0xF492, 0x2A)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's scroll write (JSR $D855, every NMI): the overclock.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xFD04, '20 55 d8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's end, its logic done (LDA $0701).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xFD35, 'ad 01 07', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: each test of the game's own invincibility ($0660 bit 7, the
    # blinking after a respawn) made a constant: the touch of an enemy or its shot ($E5AF), the
    # hurting tiles (bank 1 $BA1F, $B6EB); and the clock stopped as the game stops it ($06C6
    # bit 7, $F5B4: the time never runs out). Being crushed between two solid things still kills
    # (bank 0 $907B tests no invincibility).
    ('invincible', 'Invincible (being crushed still kills)',
     "Invincible (l'écrasement tue toujours)", [
        (0xE5AF, 'ad 60 06 30 72', 'a9 80 ea 30 72'),
        ((1, 0xBA1F), 'ad 60 06 30 42', 'a9 80 ea 30 42'),
        ((1, 0xB6EB), 'ad 60 06 30 3f', 'a9 80 ea 30 3f'),
        (0xF5B4, 'ad c6 06 30 1f', 'a9 80 ea 30 1f'),
    ]),
    # Level select: Select in play ends the level the game's own way (src/wide.s wide_level).
    ('level_select', 'Level select (Select in play: next level)',
     'Choix du niveau (Select en jeu : niveau suivant)', [
        ((1, 0xADC5), '20 27 ff', lambda s: jsr(s['wide_level'])),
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
    name, region, moved, defines = BUILD
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(list(defines) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(moved.get(('bytes', place), original))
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
