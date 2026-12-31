# Life Force (USA) and Salamander (Japan): the widescreen hack

This document describes completely the modification of *Life Force (USA)* (and its Rev 1,
European and Japanese builds) that Zaxnes ships as built-in hack packs. The appendices hold the
new code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassemblies in `lifeforcewide/disasm/zaxnes-local` (Life Force (USA);
`SOURCE.txt`: rebuilt byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked
where used) and `lifeforcewide/disasm/salamander-local` (Salamander (Japan), every bank
round-tripped).

Every option of the Options window that applies to the game is offered (section 4). What is not
here, and why, is in section 3, "Not here, for this game".

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Life Force (USA)*, UNROM, 128 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `C4BC85A2` |
| Pack | `lf-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Other builds | *Life Force (USA) (Rev 1)* `4061D767` (`lf-widescreen-rev1.zxpk`, NTSC); *Life Force (Europe) (Virtual Console)* `D1DF88C6` (`lf-widescreen-europe-vc.zxpk`, PAL); *Life Force (Europe)* `7002FE8D` (`lf-widescreen-europe.zxpk`, PAL); *Salamander (Japan)* `AC652B47` (`sal-widescreen.zxpk`, NTSC, VRC3 mapper 73) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`, the hack's RAM at `$3200`-`$36FF`), the reset vector and hooks in the fixed bank (`$C000`; Salamander's sprite build in bank 3), listed in `tools/build.py`, each checked; nothing in the game's free space |

## 2. The game

- UNROM: 8 banks of 16 KiB, the last fixed at `$C000`; the engine is all in it, the stages' data
  in the others (`$30` the stage, 0-5; the odd ones vertical, `$40` non-zero).
- The game runs in its NMI (`$E76B`): sprites, PPU, the rendering's set-up (`JSR $E8A3` at
  `$E7A4`), the stage's code, the objects, sound, and last `JSR $F54A` (`$E7C5`). The main loop
  (`$E761`) stirs the random number `$2D` (`$2D + $1A`) at each turn: it is the game's idle loop.
- A horizontal stage scrolls right by itself: the camera `$44:$43`, its fraction `$42`, the whole
  pixels of this frame `$41`, across two nametables side by side. A vertical stage scrolls up:
  `$FC = $EF - $43` in the screen `$44`.
- **The stage's map** (`$DFDE`-`$DFFA`, `$E00C`-`$E0B8`, `$E292`): every 32 pixels of scrolling
  the game draws a column of 32-pixel blocks ahead of the screen: `$49` the block column in its
  page of 8, `$4A` the page's index in the stage's list of pages (`$C27D + 2 x stage`), `$52` the
  nametable; a page is 7 rows of 8 blocks (`$C289`), a block 4 x 4 tiles (`$C295`) and one
  attribute byte (`$C2A1`), all in the stage's map bank (`$E681`). `$6D` non-zero holds the page
  (a boss). Each tile drawn also sets one bit of the collision map `$0500` (`$E30B`: solid when
  `$04FC` <= tile < `$04FF`), which covers the ring of two nametables only.
- **The enemies**: 17 slots (X 0-16): `$0384` state (0 free), `$0352` x (8 bits: the screen),
  `$0331` y, `$0310` picture, `$0373` attributes, `$03FB` kind, `$03C8` the kind a generator makes,
  `$0483` the list's byte (bit 7: a generator's enemy), `$01B8` its generator, `$043F`/`$0494`/
  `$03EA`/`$04A5` a generator's counts (gone, killed, total, done `$88`). The enemies' bullets are
  enemies too (slots).
- **The list** (`$DE88`, from the NMI's `JMP` at `$E68F`): by stage a table of pages (`$C2AD`), a
  page per screen (`$44`), one entry read per frame from `$4D`: its column, its kind (top two bits:
  the count less one), then the y and list byte of each enemy; they are placed at x `$F0`. A list
  byte with bit 7 makes a generator (kind 3), which places its enemies at x `$F0` at its pace
  (`$DCDA`) and counts a failed placement (`$DCF2`).
- **The enemy loop** (`$D4A4`): each slot's handler (`$D578`, called at `$D4C3`), then its tests:
  the touch of the ship (`$D159`), the shots (`$D219`), the missiles (`$D2C0`). The common moves
  (`$D824`-`$D8AC`) remove an enemy whose x falls under 8 (`$D7A8`, which may leave a capsule).
- **The ship's attacks**: shots (objects 4-11, `$0346 + n` x, `$D6 + n` power) move right and are
  removed at x 248 (`$CA0A`), their terrain test `$E3F2` (`$CA30`); missiles (8, `$0198 + n`
  state, `$0188` y, `$0190` x, drawn as objects 0-3 on alternate frames, `$CBB0`) follow the
  ground through the collision map (`$E3B8`: their probes at `$CC9C`, their place at `$CD8D`).
- **The sprites** (`$F676`): an object table of 33 (`$0300` picture, `$0363` attributes, `$0321` y,
  `$0342` x); the enemies are objects `$10`-`$20`. Each object is built by `$F6F0`; the rest of the
  page is filled at `$F6DC`.
- The ship dies only at `$C3E5` (an enemy's touch `$D1B1`, the terrain's at `$C3E2`); `$84,X` is
  the invincibility after a new ship. The pause is `$24` (Start); a stage's end `$4E`.
- **Salamander (Japan)** is the same engine, moved and partly reworked (VRC3: 16 KiB at `$8000`
  switched by `$F000`, the bank kept in `$26`/`$27`, `$E60A`, the IRQ putting `$26` back,
  `$E709`; PRG-RAM at `$6000`): the RAM moved (the enemies' tables +`$A6` from `$0384`, the
  objects 37 with the enemies at `$14`, 10 shots, 10 missiles, `$40`-`$4E` one byte up); the
  sprite build rewritten in bank 3 (`$A8E5`, from `$E55C`); the pages of the map packed
  (`$DDB5`-`$DDF9`, unpacked into `$0600`), the blocks' tiles copied to PRG-RAM `$6800`, the
  collision map of 2-bit terrain types in PRG-RAM (`$E0FA`, `$E17F`). Every place the hack uses
  was found by its role: the USA routine's own instructions found in Salamander, the opcodes the
  same and the operands moved (`probes/align.py`, `alignall.py`; `tools/build.py`: `SAL_HOOKS`).

## 3. The hack

- **The margins** (A1) are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/lifeforce.rs`), decoded from the stage's map: the world
  column of the screen's left edge from the column drawn last (`$4A x 8 + $49` at nametable column
  `$52 x 32 + $49 x 4`), each margin tile the block's at that world column (Salamander's pages
  unpacked as the game unpacks them, its tiles from PRG-RAM). Right of the screen, the columns the
  game has finished drawing are the nametables' (what it drew there), past them the map's; left
  of it, what the screen showed (`wide_decode/history.rs`: the walls grown or shot as they were),
  else the map's. Both margins show the stage at any width (checked at 248 in stages 1, 3 and 5).
  A row is decoded only when most of its columns are the map's, at the line its y scroll puts it
  (the score lines' split keeps empty margins; Salamander's bottom lines, the ring's own rows past
  its IRQ split, keep the nametables'); outside play (`$18` not 5) and on the continue screen
  (`$2C` 6 and up) the margins are empty.
- **The reset**: the reset vector (`$FFFC`) points to `wide_boot`, which does the game's `CLD` and
  `SEI`, asks for a margin of 248 and jumps to the game's wait for the PPU (`$E70C`); the wait
  ends on the same cycle as the original.
- **The components**: the pack's core is the reset vector alone; every other hook of the margins
  (the sprite build, the enemies, the list, the shots, the missiles) is the `margin_enemies`
  component's, each aid its own component's. With every option off the game runs the original's
  code and cycles; Zaxnes' decoder still draws the margins' background.
- **The margin used**, `OM`, is the host's margin (at most 240), rounded down to 8, when
  `margin_enemies` is on and the game is in play; 0 otherwise. With `OM` = 0 every hook does the
  game's own work and nothing more.
- **The enemies in the margins** (A2, `margin_enemies`): each slot keeps a 9-bit x in the hack's
  RAM (`WV_HI`); the game still sees an 8-bit x. A slot right of the screen is run seen at x `$F0`
  (`SEEN_R`), left of it at `$18` (`SEEN_L`), and its move is added to its own x; the handler's
  removal under x 8 is held (`$D850`, `$D86E`, `$D8A7`) and the hack removes an enemy only past the
  band [-`OM`-16, 256+`OM`+16). The sprite builder draws each enemy at its own x (`$F71F`, `$F74A`,
  `$F7B5`, `$F7F1`) with the extension's high x byte (`WIDE_SPRHI`). The enemies' bullets, being
  enemies, do the same. In the vertical stages the enemies go on sideways into the margins too.
- **The list read ahead**: the hack reads the list itself (`$E68F`): its pointer kept, an entry
  whose column is at most `OM` ahead of the screen is made at once in the right margin (x 240 plus
  the distance), the others when the game would make them (at `$F0`). The game's own read order is
  kept: one entry per frame, the same pages, the same list bytes (a jump of the camera, a new
  stage or a camera going back starts the read again from the game's place).
- **Attacks in 4:3** (A3, `vic_attacks_4_3`, off by default): an enemy in a margin does not touch the ship nor
  take its shots or missiles (`$D4C9`). Off, the ship's attacks reach the margins:
  - the shots fly on into the right margin (`$CA0A`, `$CA2A`, their own high x `WV_SHI`), their
    terrain there read from the stage's map (`map_solid`: removed on a solid tile, the terrain
    not broken there), and hit the enemies of their margin (`$D225`, `$D4D8`);
  - the missiles fly on into both margins (`$CD9B` the scroll, `$CDFB` the move and the band
    [8 - `OM`, 256 + `OM`), `$C90B` made, `$CE08` removed, `$CBC7` drawn with their high byte
    `WV_MHI`), their terrain tests (`$CC9C`, `$CD8D`) read the map there (`map_solid`: the block
    and tile as the game draws them, solid as `$E30B` makes it; Salamander's the terrain type as
    `$E0FA` makes it, its pages unpacked into the hack's RAM, the map's bank switched as the game
    switches it), and they hit the enemies of their margin (`$D2D7`).
- **Asleep in the margins** (A4, `margin_freeze`, off by default): an enemy made in the right margin waits
  there, scrolled with the stage (x less `$41` each frame), and wakes when it reaches the screen's
  edge (x 240): from there it runs as the game's; its generator's enemies wait with it.
- **Grey when asleep** (A5, `margin_freeze_tint`, off by default): an asleep enemy's sprites carry the
  extension's tint flag (`WIDE_SPRHI`+1).
- **Asleep take no slot** (A6, `margin_freeze_slotless`, off by default): an asleep enemy is kept as a record
  (24 records, `$3500`-`$36FF`: x, kind, y, list byte, picture) and drawn from it (`$F6CF`),
  without a slot; it gets its slot when it wakes.
- **Spawns at the edge** (A8, `margin_edge_spawns`, on): a generator on screen places its enemies
  at the margin's edge (x 240+`OM`) instead of the screen's (`$DCDA`); at most 3 at a time
  (`EDGE_MAX`) and only with 4 slots free (`EDGE_FREE`), else at the game's place.
- **Reserve** (A9, `margin_reserve`, on): an enemy made in a margin needs 3 free slots
  (`RESERVE_KEEP`); the game's own spawns may take a margin enemy's slot (`$DF18`): an enemy ahead
  goes back to a record, one behind is removed as gone past the band. The screen's enemies always
  get their slot.
- **No slowdown** (A11, `no_slowdown`, on): the NMI's call at `$E7A4` (`JSR $E8A3`) becomes
  `JSR wide_clock`: overclock 255 first. Off, with margin enemies, the hack asks more scanlines
  (the time its own work takes, measured: section 5; 48 for Life Force, 80 for Salamander) so the
  game lags as the original.
- **Smooth scrolling** (A11, `smooth_scroll`, off): the NMI's last call (`$E7C5`, `JSR $F54A`),
  the frame's logic done: the camera reported, x and its fraction in a horizontal stage, y
  (`$EF - ($44 * 240 + $43)`, fraction `-$42`) in a vertical one (Zaxnes' smoothing uses the x;
  the y is reported for when it reads it).
- **Invincible** (A7, `invincible`, off), bytes only: an enemy's touch passed as in the game's own
  invincibility after a new ship (`$D1A9`: `LDA $84,X` made `LDA #$01`), the terrain's touch
  passed (`$C3E2`: its `BNE` to the death made a `BNE` to the next `RTS`).
- **Level select** (A10, `level_select`, off): the pause's frame (`$FD9C`, `JSR $CE1C`): Select
  during the pause ends the stage (`$4E`), the pause lifted; the game goes on to the next stage.
- **Salamander's own hooks** (`SAL_HOOKS`): the same routines at their places (the enemies' loop
  `$D224`, the list `$E59B`, the shots `$C7E8`/`$C804`/`$CFAC`, the missiles `$CBD8`/`$CC38`/
  `$CADD`/`$CBCA`/`$D049`, the aids `$E6C0`, `$E6DB`, `$CF27`, `$C195`, `$F82A`), and its sprite
  build's (bank 3): its start `$A8E5`, each object's x `$A90D`, the pair `$A94E` (one place for
  both sprites, the carry telling which), a list's sprite `$A9F2`, the single sprite `$AA2C`, the
  objects' loop `$A919` (the sleepers' pictures at its end, before the filling `$A91E`).

Not here, for this game:
- the vertical stages' margins (A1): the stage is one nametable wide: the game holds `$FF` to
  nametable 0 (`$E0F1`-`$E0F5`) and draws each page as rows of the same 8 blocks across, 256
  pixels (`$E16B`-`$E185`: the row's address from `$2000`; `$E19E`-`$E1A7`: the block
  `($46 - 3) + 8 x (7 - $49)` of the page); nothing of the stage lies beside. The margins stay
  empty there; the enemies still go on sideways into them (A2).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies live in the margins, the list read ahead |
| `invincible` | 1 | off | enemies and walls harmless |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | pause, then Select: next stage |
| `margin_freeze` | 5 | off | an enemy made in the right margin waits until it reaches the screen |
| `margin_freeze_tint` | 6 | off | asleep enemies drawn grey |
| `vic_attacks_4_3` | 7 | off | enemies in the margins harmless and out of reach |
| `margin_edge_spawns` | 8 | on | generators place their enemies at the margin's edge |
| `margin_reserve` | 9 | on | margin enemies leave slots free for the screen |
| `margin_freeze_slotless` | 10 | off | asleep enemies take no slot |

Zaxnes idles the game in its main loop (`$E761`-`$E76A`; Salamander `$E66E`-`$E677`). With a
margin of 0 and margin_enemies off, or every option off, the game is the original, cycle for cycle (section 5).

## 5. Checks

All in Zaxnes' headless probe (`probes/zz_new.rs`), from savestates of the stages 1, 3, 5
(horizontal) and 2 (vertical), M = 128 unless said.

- **The margins**: stage 1 to its boss (13000 frames, M = 248), stages 3 and 5 6000 frames each:
  both margins the stage's, the boss's arena empty as its screen. The map against the game's own
  nametables and collision map over the whole ring (`probes/ntcmp.py`, `salcmp.py`): every tile
  the same; the collision bits the same but where the game grows or breaks walls (Salamander's
  first stage), which the left margin takes from the screen's record. The European build plays
  stage 1 with both margins.
- **The map's terrain in the 6502** (`-D MAPCHECK`: `map_solid` beside the game's own test on the
  screen, the game's answer kept): stages 1, 3 and 5, 2000 frames each, thousands of tests: equal
  but 11 where the game had grown a wall in stage 3; Salamander: equal but where its walls grow.
- **The list** (`DEDA`/`DE88` counts, 2600 frames): the list's spawns the same as the original's in
  stages 1, 3, 5 (20, 23, 31), at the same frames, a few up to 4 frames earlier (an entry made
  ahead moves its first frame); with every margin spawn made asleep, the same. Generators' sends:
  60 = 60, 40 = 40; stage 5 30 made, 0 failed (the original 25 and 5 failed). Salamander stage 1
  (4000 frames): sends 60 = 60, 0 failed. Vertical stage: the game's own read, counts equal.
- **Margin enemies, asleep, grey, slotless, reserve, edge**: the pictures in the margins at M =
  128 and 248, the asleep ones grey, waking at the edge; each option off in turn (freeze,
  slotless, reserve, attacks, edge) plays without wrong pictures or lost spawns (reserve or freeze
  off: failed sends, as expected without them), in Life Force and in Salamander.
- **Attacks off**: the ship's shots in the right margin, 5 kills there (PC trace of `$D7A8`); the
  missiles in the margins (277 frames of 2000 in stage 5, the ceiling followed into the right
  margin, the picture right); Salamander: shots in the margin 1401 frames of 4000, missiles 7.
- **Invincible**: 3000 frames from power-on, the lives kept (2) against 0 without; Salamander the
  same.
- **Level select**: pause at frame 100, Select at 120: `$4E` set, the stage 0 to 1 by frame 600;
  Salamander stage 0 to 1, then 2 (played at M = 248, its margins the stage's), then 3.
- **Smooth scrolling**: stage 1, M = 128 and 0: 1198 moving frames, the reported camera the
  playfield's scroll on all (offset 0); Salamander 1857 moving frames, offset 0.
- **Lag** (no_slowdown off, 2400 frames from power-on, fire and moves): Life Force `$4C` the
  original, `$4C` at M = 0, `$4E` at M = 128 with 48 lines (32: `$41`, 64: `$4F`); Salamander
  `$48` the original, `$48` at M = 0, `$4A` at M = 128 with 80 lines (72: `$44`, 96: `$4C`).
- **Parity** (every option off, against the ROM without the pack and its options at 0, 6000 frames
  from power-on with fire and moves, nothing pinned): the RAM (stack included) and the PRG-RAM
  the same byte for byte at frames 3000 and 6000, at a margin of 0 and of 128, in Life Force
  (USA), Life Force (Europe) and Salamander: off, the pack applies only the reset vector, whose
  path ends on the game's own cycle.
- **Other builds**: Rev 1, Europe and Europe (Virtual Console): each hooked and checked place
  found (`tools/build.py`'s `BUILDS`), the pack built, stage 1 played with margin enemies at
  M = 128 and its margins at 248; Salamander: its own places (`SAL_HOOKS`, `SAL_CHECKS`, no hook
  over a branch's target: `probes/hookscan.py`), stage 1 played at M = 128 and 248.

Not checked: a full playthrough of every stage with each option; the European builds and
Salamander beyond the stages named; the missiles' terrain in the left margin where the screen had
grown or broken walls (the map's there).

### A. `src/wide.s`

```asm
; Life Force (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM; the game's tables at $8000-$FFFF
; are read where the game reads them). Its registers and RAM are at $3000-$3FFF. Talks to the
; Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/lifeforce.rs): the
; horizontal stages, the right margin from the columns the game draws ahead, the left one from
; what the screen showed.
;
; The game runs in its NMI ($E76B); between two NMIs the main loop ($E761) stirs the random
; number $2D at each turn, so the time the NMI takes moves the random numbers. With every option
; off the hack's hooks take the game's own paths, a few cycles each; the enemies' code below runs
; only with an objects' margin (margin_enemies, a margin, in play).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes and flags cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: vic_attacks_4_3
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 240           ; the objects' margin: x on 9 bits, the band 16 more, in [-256, 512)
.ifndef HACK_LINES
.ifdef SALAMANDER
HACK_LINES      = 80            ; Salamander (its lag frames $4A against the original's $48 at 128;
                                ; 72 lines $44)
.else
HACK_LINES      = 48            ; without no_slowdown: the scanlines the margins' objects take
                                ; (measured: 2400 frames from power-on, firing and moving, at a
                                ; 128-pixel margin, the frame counter $1A $4E against the original's
                                ; $4C; 40 lines $4B; without a margin 0 lines, $4C as the original's)
.endif
.endif
.ifndef RESERVE_KEEP
RESERVE_KEEP    = 3             ; a margin's spawn with the reserve: 3 slots free (2 left after it)
.endif

; The game. Salamander (Japan, VRC3: -D SALAMANDER) has Life Force's engine moved and partly
; reworked (tools/build.py: SAL_HOOKS, each place found by its role, the USA routine's own
; instructions): its places and RAM first, then the USA's.
.ifdef SALAMANDER
RESET_WAIT      = $E614
NMI_TASK        = $E765
NMI_LAST        = $F0AC
CAMERA_FRACTION = $43
CAMERA_X        = $44
CAMERA_X_HIGH   = $45
SCROLL_STEP     = $42
FINE_Y          = $FC
STAGE           = $30
ORIENTATION     = $41
GAME_STATE      = $18
LIST_INDEX      = $4E
CURRENT         = $10
LIST_READ       = $DBB8
LIST_PAGES      = $C065
HANDLER         = $D24C
REMOVE          = $D47C
CLEAR_SLOT      = $DC6C
SLOT_INIT       = $DC60
GEN_SET         = $D8A3
BUILD_ONE       = $A92E         ; (bank 3, the sprite build's: in place when the records are drawn)
SPRITES_LEFT    = $07
SHOT_CLEAR      = $C83D
SHOT_NEXT       = $CFDD
TOUCH           = $CEDE
MISSILES        = $D033
E_STATE         = $042A
E_PICTURE       = $0314
E_Y             = $0339
E_X             = $035E
E_ATTR          = $0383
E_KIND          = $04A1
E_GENKIND       = $046E
E_LISTBYTE      = $0529
E_PARENT        = $05A0
E_GONE          = $04E5
E_KILLED        = $053A
E_TOTAL         = $0490
E_DONE          = $054B
PAD_PRESSED     = $F5
PAUSED          = $24
PLAY_STATE      = $2C
STAGE_END       = $4F
PAUSE_FRAME     = $CC56
OBJ_X           = $034A         ; the objects' x (37: the missiles 0-4, the shots 5-14, the
ENEMY_OBJ       = $14           ; enemies $14 + slot)
SHOT_OBJ        = $05
SHOT_N          = 10
SHOT_X          = OBJ_X + SHOT_OBJ
SHOT_Y          = $032A
SHOT_STATE      = $90
SHOT_POWER      = $D6
MISSILE_OBJ_N   = 5
MISSILE_STATE   = $03B2
SHOT_REMOVE     = $C7F2
TERRAIN         = $E17F         ; the collision map's test: its terrain type (0-3) at a place
MISSILE_X       = $03A8
MISSILE_Y       = $039E
MISSILE_DX      = $0394
DRAW_COLUMN     = $4A
DRAW_PAGE       = $4B
DRAW_NAMETABLE  = $54
PAGE_HELD       = $010D
CAMERA_RING     = $FD
PPU_CTRL        = $FF
PAGE_LISTS      = $C035         ; the lists of pages, the packed pages (by stage, in the map's bank)
PAGES           = $C041
PAGE_UNPACKED   = $0600         ; the page the game unpacked ($DDB5), its index
PAGE_LOADED     = $4C
BLOCK_TILES     = $6800         ; the blocks' tiles, in PRG-RAM
MAP_BANKS       = $E590
TYPE_LIMITS     = $E157         ; a tile's terrain type ($E0FA): the limits by stage, the types
TYPE_OF         = $E17B
BANK_IN_USE     = $26           ; the bank the IRQ puts back ($E709), the bank switched ($E60A)
BANK_LAST       = $27
VRC3_BANK       = $F000
.else
; The game.
OBJ_X           = $0342         ; the objects' x (33: the missiles 0-3, the shots 4-11, the
ENEMY_OBJ       = $10           ; enemies $10 + slot)
SHOT_OBJ        = $04
SHOT_N          = 8
SHOT_X          = OBJ_X + SHOT_OBJ
SHOT_Y          = $0325
SHOT_STATE      = $9E
SHOT_POWER      = $D6
MISSILE_OBJ_N   = 4
MISSILE_STATE   = $0198
RESET_WAIT      = $E70C         ; the reset's first wait for the vertical blank
NMI_TASK        = $E8A3         ; the NMI's call the no_slowdown hook goes on to
; The places of the sprite build and of the NMI's end, by build (tools/build.py: BUILDS).
.if .defined(REV1)
BUILD_SHIFT     = 1             ; Rev 1, Europe's Virtual Console
NMI_LAST        = $F54B
.elseif .defined(EUROPE)
BUILD_SHIFT     = -$11
NMI_LAST        = $F539
.else
BUILD_SHIFT     = 0
NMI_LAST        = $F54A         ; the NMI's last call (its logic done)
.endif
CAMERA_FRACTION = $42           ; the camera: fraction, pixels, high byte (page)
CAMERA_X        = $43
CAMERA_X_HIGH   = $44
SCROLL_STEP     = $41           ; the camera's whole pixels this frame
FINE_Y          = $FC           ; the playfield's y scroll in a horizontal stage
STAGE           = $30           ; 0-5: the odd ones vertical
ORIENTATION     = $40           ; 0 horizontal, else vertical
GAME_STATE      = $18           ; 5 in play
LIST_INDEX      = $4D           ; the game's place in the page's list
CURRENT         = $10           ; the enemy the loop runs
LIST_READ       = $DE88         ; the game's read of the stage's list
LIST_PAGES      = $C2AD         ; by stage: the list's table of pages (in the list's bank)
HANDLER         = $D578         ; an enemy's handler, by its kind and state
REMOVE          = $D7A8         ; the game's removal of an enemy past the band
CLEAR_SLOT      = $DF3C         ; a slot emptied
SLOT_INIT       = $DF30         ; a slot made (its fields cleared)
GEN_SET         = $DBA8         ; a generator's count and pace from the kind it makes
BUILD_ONE       = $F6F0 + BUILD_SHIFT       ; the sprites of one object: A its picture, $00 attr, $01 y, $02 x
SPRITES_LEFT    = $07           ; the sprite build's count of sprites left
SHOT_CLEAR      = $CA4D         ; a shot's terrain test passed
SHOT_NEXT       = $D24C         ; the enemies' test of the shots: the next shot
TOUCH           = $D159         ; an enemy's touch of the ship
MISSILES        = $D2C0         ; the missiles' test of an enemy
SPRITE_FILL     = $F6DC + BUILD_SHIFT       ; the sprite build's filling of the rest of the page (Y the count)
; The enemies' tables (17 slots).
E_STATE         = $0384         ; 0: free
E_PICTURE       = $0310
E_Y             = $0331
E_X             = $0352
E_ATTR          = $0373
E_KIND          = $03FB
E_GENKIND       = $03C8
E_LISTBYTE      = $0483         ; bit 7: a generator's enemy
E_PARENT        = $01B8         ; its generator
E_GONE          = $043F         ; a generator's: its enemies gone past the band, killed, sent in all,
E_KILLED        = $0494         ; ($04A5 $88 when they are all killed or gone)
E_TOTAL         = $03EA
E_DONE          = $04A5
PAD_PRESSED     = $F5           ; the buttons pressed this frame (Select $20, Start $10)
PAUSED          = $24
PLAY_STATE      = $2C           ; 3 in play
STAGE_END       = $4E           ; non-zero: the stage's end under way
PAUSE_FRAME     = $CE1C
SHOT_REMOVE     = $CA14         ; a shot removed (its state 0)
TERRAIN         = $E3B8         ; the collision map's test: A the screen x, Y the y
MISSILE_X       = $0190
MISSILE_Y       = $0188
MISSILE_DX      = $0180
DRAW_COLUMN     = $49           ; the column of blocks drawn last: in its page, the page's index in
DRAW_PAGE       = $4A           ; the stage's list, its nametable; a held page (a boss)
DRAW_NAMETABLE  = $52
PAGE_HELD       = $6D
CAMERA_RING     = $FD           ; the PPU's x scroll and nametable ($FF bit 0)
PPU_CTRL        = $FF
PAGE_LISTS      = $C27D         ; the map's tables by stage (lifeforce.rs), in the map's bank
PAGES           = $C289
BLOCK_TILES     = $C295
MAP_BANKS       = $E681
BANK_TABLE      = $FFD0         ; the bank switch's table (its byte the bank: no bus conflict)
SOLID_FIRST     = $04FC         ; a solid tile: SOLID_FIRST <= tile < SOLID_END ($E30B)
SOLID_END       = $04FF
.endif

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $E70A): the game's CLD and SEI, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's wait for the PPU. The wait polls $2002 every 7 cycles (LDA 4, BPL 3); this path
; takes 14 cycles more than the game's CLD and SEI (the stores 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    CLD
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_WAIT

; No slowdown (the component no_slowdown): the NMI's call after the rendering's set-up ($E7A4,
; in place of JSR $E8A3): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_TASK

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($E7C5, in place of
; JSR $F54A), the frame's logic done, in play ($18 = 5): the camera the next frame is scrolled
; to. A horizontal stage: x $44:$43, its fraction $42. A vertical one scrolls up: the PPU's y is
; $EF - $43 in the screen of 240 lines $44 ($E0F7), reported as y = $EF - ($44 x 240 + $43), its
; fraction less $42.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      GAME_STATE
    CMP      #$05
    BNE      @none
    LDA      ORIENTATION
    BNE      @vertical
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      REPORT
    JMP      NMI_LAST
@vertical:
    LDA      #$00                   ; $EF00 - $43:$42
    SEC
    SBC      CAMERA_FRACTION
    STA      REPORT + 6
    LDA      #$EF
    SBC      CAMERA_X
    STA      WV_T0
    LDA      #$00
    SBC      #$00
    SEC                             ; less $44 x 256
    SBC      CAMERA_X_HIGH
    STA      WV_T1
    LDA      CAMERA_X_HIGH          ; plus $44 x 16
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_T0
    STA      REPORT + 4
    LDA      CAMERA_X_HIGH
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ADC      WV_T1
    STA      REPORT + 5
    LDA      #$0C                   ; y and its fraction
    STA      REPORT
    JMP      NMI_LAST
@none:
    LDA      #$00
    STA      REPORT
    JMP      NMI_LAST

; Level select (the component level_select): the pause's frame ($FD9C, in place of JSR $CE1C;
; the game pauses with Start, $24, and goes on with Start). Select pressed in the pause, in play
; ($2C = 3) and before the stage's end, ends the pause and starts the game's own end of the stage,
; as a boss's death does (bank 0 $96DA: $4E + 1): the ship flies off ($C39B), then the next stage
; ($FC63-$FC7A, $FC9A). A held Select ends one stage: the test reads the newly pressed byte $F5.
wide_level:

    LDA      PAD_PRESSED
    AND      #$20
    BEQ      @game
    LDA      PLAY_STATE
    CMP      #$03
    BNE      @game
    LDA      STAGE_END
    BNE      @game
    INC      STAGE_END
    LDA      #$00
    STA      PAUSED
@game:
    JMP      PAUSE_FRAME

; ---------------------------------------------------------------------------------------------
; The enemies in the margins.
;
; An enemy's x ($0352 + slot, 17 slots) is a screen x on 8 bits. The hack keeps a high byte by
; slot (WV_HI: 0 the screen, 1 right of it, $FF left of it), tracked from each run's move: the
; slot's x before and after its handler, a move of 64 pixels or more being a new place on the
; screen. A slot in a margin is run with its x seen at the screen's edge (SEEN_R, SEEN_L), its
; move then added to its whole x; it collides with nothing. The game's x band ($D853, $D871,
; $D8AA: x below 8 removed) gives way to the wide band [-OM - 16, 256 + OM + 16).

WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_DIRTY        = EXT + $201    ; high bytes written since the last clear
WV_T0           = EXT + $202
WV_T1           = EXT + $203
WV_DHI          = EXT + $204    ; the drawn object's x high byte
WV_DFL          = EXT + $205    ; the drawn object's sprite flags (1: greyed)
WV_BLO          = EXT + $206    ; the run's slot: its x before, low and high byte
WV_BHI          = EXT + $207
WV_SEEN         = EXT + $208    ; the x its handler saw
WV_RUN          = EXT + $209    ; non-zero over a slot's run
WV_CHILD        = EXT + $20A    ; slots made over the run
WV_NOEVICT      = EXT + $20B    ; the hack's own spawn: no slot taken back for it
WV_LO           = EXT + $20C    ; a 16-bit x
WV_HIGH         = EXT + $20D
WV_KIND         = EXT + $20E    ; a spawn: its kind, y, list byte, mode (0 the game's, 1 a margin's)
WV_Y            = EXT + $20F
WV_C            = EXT + $210
WV_MODE         = EXT + $211
WV_RI           = EXT + $212    ; the record in hand
WV_FIRSTRUN     = EXT + $213    ; the run's slot flags before it
WV_SAVEY        = EXT + $21C    ; Y kept
WV_FINDY        = EXT + $21D    ; Y kept over the search of a free slot
SEEN_R          = $F0           ; the x a slot right of the screen is run at (the game's spawn x)
SEEN_L          = $18           ; left of it

; By slot (17 each).
WV_HI           = EXT + $220    ; the x's high byte
WV_FL           = EXT + $240    ; flags, below
WV_SK           = EXT + $260    ; a made-ahead spawn's kind, y and list byte (to make it again)
WV_SY           = EXT + $280
WV_SC           = EXT + $2A0
F_ASLEEP        = $80           ; made ahead, not run (but its first run), out of the collisions
F_INIT          = $40           ; asleep, its first run done
F_AHEAD         = $20           ; made ahead from the list (WV_SK/SY/SC its spawn)
F_EDGE          = $10           ; sent by a generator at the wide edge
F_CHILD         = $08           ; made over another slot's run
F_FIRST         = $04           ; made ahead, its first run to come

; The objects' margin: the host's margin, at most OM_MAX, in play with margin_enemies.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @none
    LDA      GAME_STATE
    CMP      #$05
    BNE      @none
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      @in
    LDA      #OM_MAX
@in:
    AND      #$F8
    RTS
@none:
    LDA      #$00
    RTS

; The sprite build ($F676, in place of LDY $40 / LDA $F674,Y): the frame's objects' margin, the
; high bytes and flags of the last build cleared (the game builds the page here, in the NMI, and
; the next NMI's DMA takes it: on a lag frame the NMI builds nothing and the page goes out again
; with the high bytes it was built with), the overclock without no_slowdown; then the game's two
; instructions. (Not the extension's high bytes kept per page, $5007 bit 5: with it the masked
; left column, composed from the sprites' records, shows the split's sprite 0, behind the
; background at x 0, over the status bar's backdrop.)
wide_draw:
    JSR      objects_margin
    STA      WV_OM
    BNE      @clear
    LDA      WV_DIRTY
    BEQ      @clean
    JSR      records_flush          ; the margins turned off: the records dropped
@clear:
    LDX      #$00
    TXA
@zero:
    STA      WIDE_SPRHI,X
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    BNE      @zero
    LDA      WV_OM
    STA      WV_DIRTY
@clean:
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255): the lines the margins'
    AND      #OPT_NO_SLOWDOWN       ; objects take, Zaxnes ending them at the main loop
    BNE      @game
    LDA      WV_OM
    BEQ      @lines
    LDA      #HACK_LINES
@lines:
    STA      WIDE_OVERCLOCK
@game:
.ifdef SALAMANDER
    LDA      $2E                    ; (Salamander's build, bank 3 $A8E5: LDA $2E / CLC)
    CLC
.else
    LDY      ORIENTATION
    LDA      $F674 + BUILD_SHIFT,Y
.endif
    RTS

; An object's x for its sprites ($F6C3, in place of LDY $0342,X / STY $02; A its picture, X the
; object: 0-$0F the player's, $10 + slot an enemy): its high byte, its flags.
wide_dobj:
    STA      WV_T0
    LDY      OBJ_X,X
    STY      $02
    LDA      #$00
    STA      WV_DHI
    STA      WV_DFL
    LDA      WV_OM
    BEQ      @done
    CPX      #ENEMY_OBJ
    BCS      @enemy
    CPX      #SHOT_OBJ               ; the missiles (objects 0-3), the shots (objects 4-11)
    BCC      @missile
    CPX      #SHOT_OBJ + SHOT_N
    BCS      @done
    LDA      WV_SHI - SHOT_OBJ,X
    STA      WV_DHI
    JMP      @done
@missile:
    LDA      WV_MOHI,X
    STA      WV_DHI
    JMP      @done
@enemy:
    LDA      WV_HI - ENEMY_OBJ,X
    STA      WV_DHI
    LDA      WV_FL - ENEMY_OBJ,X
    BPL      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @done
    LDA      #$01
    STA      WV_DFL
@done:
    LDA      WV_T0
    RTS

; A sprite's place, WV_HIGH:WV_LO (X its place in the page): carry clear when out of the wide
; view (dropped, as the game drops a sprite past the screen's edge), else its high byte and flags
; written, A its x.
spr_place:
    LDA      WV_HIGH
    BEQ      spr_flags
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      WV_LO                  ; left: x + 256 >= 256 - OM
    CLC
    ADC      WV_OM
    BCS      spr_high
@drop:
    CLC
    RTS
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @drop
; The high byte and the flags written, whatever the place.
spr_high:
    LDA      WV_HIGH
    STA      WIDE_SPRHI,X
spr_flags:
    LDA      WV_DFL
    BEQ      @plain
    STA      WIDE_SPRHI + 1,X
@plain:
    LDA      WV_LO
    SEC
    RTS

; The left sprite of a pair ($F71F, in place of LDA $02 / SEC / SBC #$08; its BCC to the dropped
; sprite follows): x - 8.
wide_sx8:
    LDA      WV_OM
    BNE      @wide
    LDA      $02
    SEC
    SBC      #$08
    RTS
@wide:
    LDA      $02
    SEC
    SBC      #$08
    STA      WV_LO
    LDA      WV_DHI
    SBC      #$00
    STA      WV_HIGH
    JMP      spr_place

; The right sprite of a pair ($F74A, in place of LDA $02 / STA $0203,X): x.
wide_sx0:
    LDA      $02
    STA      WV_LO
    LDA      WV_OM
    BEQ      @store
    LDA      WV_DHI
    STA      WV_HIGH
    JSR      spr_high
@store:
    LDA      WV_LO
    STA      $0203,X
    RTS

; A sprite of a list ($F7B5, in place of LDA ($08),Y / CLC / BMI / ADC $02 / BCS; then BCC to
; the dropped sprite and on to its STA $0203,X): x plus the sprite's signed offset. The game's: a
; positive offset past 255 drops the sprite, a negative one wrapping too.
wide_sxo:
    LDA      ($08),Y
    STA      WV_T0
    LDA      WV_OM
    BNE      @wide
    LDA      WV_T0
    CLC
    BMI      @negative
    ADC      $02
    BCS      @drop
    SEC
    RTS
@negative:
    ADC      $02
    BCC      @drop
    RTS
@drop:
    CLC
    RTS
@wide:
    LDA      WV_T0
    CLC
    ADC      $02
    STA      WV_LO
    LDA      WV_DHI
    ADC      #$00
    BIT      WV_T0
    BPL      @sign
    SEC
    SBC      #$01
@sign:
    STA      WV_HIGH
    JMP      spr_place

; The single sprite ($F7F1, in place of LDA #$FC / CLC / ADC $02; its STA $0203,X follows): x - 4.
wide_sxm4:
    LDA      WV_OM
    BNE      @wide
    LDA      #$FC
    CLC
    ADC      $02
    RTS
@wide:
    LDA      $02
    SEC
    SBC      #$04
    STA      WV_LO
    LDA      WV_DHI
    SBC      #$00
    STA      WV_HIGH
    JMP      spr_high

.ifdef SALAMANDER
; Salamander's pair of sprites (bank 3 $A94E, in place of LDA $02 / BCC / SBC #$08 / BCC / CLC;
; carry set: the left one, x - 8, dropped under 0; clear: the right one, x; then a BCS to the
; dropped sprite, $A981, and on to its STA $0203,X with carry clear, as the game's).
wide_s16:
    BCC      @right
    JSR      wide_sx8
    BCC      @drop
    CLC
    RTS
@right:
    LDA      $02
    STA      WV_LO
    LDA      WV_OM
    BEQ      @keep
    LDA      WV_DHI
    STA      WV_HIGH
    JSR      spr_place
    BCC      @drop
@keep:
    LDA      WV_LO
    CLC
    RTS
@drop:
    SEC
    RTS

; Salamander's objects' loop (bank 3 $A919, in place of LDX $05 / DEX / BPL $A8FC): the next
; object, else at the loop's end the slotless sleepers' pictures drawn, then on to the game's
; filling of the rest of the page ($A91E, Y the sprites left), or the build's end when full.
SAL_OBJECT      = $A8FC
wide_spics:
    LDX      $05
    DEX
    BMI      @end
    PLA
    PLA
    JMP      SAL_OBJECT
@end:
    LDA      WV_OM
    BEQ      @game
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    CMP      #REC_PICTURE
    BNE      @next
    LDA      SPRITES_LEFT
    CMP      #$08
    BCC      @game
    STX      WV_RI
    LDA      R_ATTR,X
    STA      $00
    LDA      R_SY,X
    STA      $01
    LDA      R_LO,X
    STA      $02
    LDA      R_HI,X
    STA      WV_DHI
    LDA      #$00
    STA      WV_DFL
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
    STA      WV_DFL
@tint:
    LDA      R_TILE,X
    BEQ      @drawn
    JSR      BUILD_ONE
@drawn:
    LDX      WV_RI
@next:
    DEX
    BPL      @record
@game:
    LDY      SPRITES_LEFT
    BPL      @fill
    PLA                             ; the page full: the build's end
    PLA
@fill:
    RTS
.endif

.ifndef SALAMANDER
; The objects' loop's end ($F6CF, in place of DEC $06 / BMI $F6DC): the game's count of objects
; left; at the loop's end the slotless sleepers' pictures are drawn by the game's builder (while
; 8 sprites are left), then on to the game's filling of the rest of the page ($F6DC).
wide_pics:
    DEC      $06
    BMI      @end
    RTS
@end:
    PLA                             ; the hook's return: on to $F6DC instead
    PLA
    LDA      WV_OM
    BEQ      @game
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    CMP      #REC_PICTURE
    BNE      @next
    LDA      SPRITES_LEFT
    CMP      #$08
    BCC      @game
    STX      WV_RI
    LDA      R_ATTR,X
    STA      $00
    LDA      R_SY,X
    STA      $01
    LDA      R_LO,X
    STA      $02
    LDA      R_HI,X
    STA      WV_DHI
    LDA      #$00
    STA      WV_DFL
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
    STA      WV_DFL
@tint:
    LDA      R_TILE,X
    BEQ      @drawn
    JSR      BUILD_ONE
@drawn:
    LDX      WV_RI
@next:
    DEX
    BPL      @record
@game:
    LDY      SPRITES_LEFT           ; the game's count for its filling ($F6CB's)
    BMI      @full
    JMP      SPRITE_FILL
@full:
    RTS
.endif

; ---------------------------------------------------------------------------------------------
; The enemies' run ($D4C3, in place of JSR $D578; X the slot, $10 too).
wide_run:
    LDA      WV_OM
    BNE      @wide
    JMP      HANDLER
@wide:
    LDA      WV_FL,X
    STA      WV_FIRSTRUN
    BPL      @awake
    AND      #F_INIT
    BEQ      @awake                 ; asleep, its first run to come
    ; Asleep: it moves with the terrain, and wakes at the game's spawn x on the screen.
    LDA      E_X,X
    SEC
    SBC      SCROLL_STEP
    STA      E_X,X
    LDA      WV_HI,X
    SBC      #$00
    STA      WV_HI,X
    BNE      @sleep
    LDA      E_X,X
    CMP      #SEEN_R + 1
    BCS      @sleep
    LDA      WV_FL,X
    AND      #<~(F_ASLEEP | F_INIT)
    STA      WV_FL,X
    STA      WV_FIRSTRUN
    JMP      @awake
@sleep:
    RTS
@awake:
    LDA      E_X,X
    STA      WV_BLO
    LDA      WV_HI,X
    STA      WV_BHI
    BEQ      @seen
    BMI      @left
    LDA      #SEEN_R
    BNE      @set
@left:
    LDA      #SEEN_L
@set:
    STA      E_X,X
@seen:
    LDA      E_X,X
    STA      WV_SEEN
    LDA      #$01
    STA      WV_RUN
    LDA      #$00
    STA      WV_CHILD
    JSR      HANDLER
    LDX      CURRENT
    LDA      #$00
    STA      WV_RUN
    LDA      E_STATE,X
    BNE      @alive
    STA      WV_FL,X                ; ended by its handler
    STA      WV_HI,X
    JMP      children
@alive:
    ; Its move: the x now less the x seen; 64 pixels or more: a new place, on the screen.
    LDA      E_X,X
    SEC
    SBC      WV_SEEN
    STA      WV_T0
    CLC
    ADC      #$40
    CMP      #$80
    BCS      @place
    LDA      WV_BLO
    CLC
    ADC      WV_T0
    STA      E_X,X
    LDA      #$00
    BIT      WV_T0
    BPL      @add
    LDA      #$FF
@add:
    ADC      WV_BHI
    STA      WV_HI,X
    JMP      @moved
@place:
    LDA      WV_FIRSTRUN            ; a made-ahead spawn placing itself on its first run: made
    AND      #F_FIRST               ; again where the game makes it
    BEQ      @screen
    LDA      #REC_LATE
    JSR      slot_to_record
    BCC      @screen                ; (no record free: where it placed itself)
    JMP      children
@screen:
    LDA      #$00
    STA      WV_HI,X
@moved:
    LDA      WV_FL,X
    AND      #<~F_FIRST
    STA      WV_FL,X
    BPL      @band
    ORA      #F_INIT                ; asleep: its first run done
    STA      WV_FL,X
    AND      #F_AHEAD               ; slotless: a picture, its slot given back
    BEQ      @band
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @band
    LDA      #REC_PICTURE
    JSR      slot_to_record
    BCC      @band                  ; (no record free: asleep in its slot)
    JMP      children
@band:
    ; The wide band: [-OM - 16, 256 + OM + 16). On the screen a generator's enemy sent at the
    ; edge is one as any (the reserve may take it back once in a margin again).
    LDA      WV_HI,X
    BNE      @margin
    LDA      WV_FL,X
    AND      #<~F_EDGE
    STA      WV_FL,X
    JMP      children
@margin:
    LDA      WV_BHI                 ; leaving the screen: counted for its generator now
    BNE      @counted
    JSR      escape_count
@counted:
    LDA      WV_HI,X
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_OM                  ; left: x + OM + 16 >= 0
    CLC
    ADC      #$10
    BCS      children
    ADC      E_X,X
    BCS      children
    BCC      @out
@right:
    LDA      WV_OM                  ; right: x - 256 < OM + 16
    CLC
    ADC      #$10
    BCS      children
    CMP      E_X,X
    BEQ      @out
    BCS      children
@out:
    JSR      REMOVE                 ; the game's removal past its band (X = $10)
    LDX      CURRENT
    LDA      #$00
    STA      WV_FL,X
    STA      WV_HI,X
; The slots made over the run: placed from the run's slot when it was in a margin (the x they
; were given against the x it was seen at), asleep with it.
children:
    LDA      WV_CHILD
    BEQ      @done
    LDY      #$10
@slot:
    LDA      WV_FL,Y
    AND      #F_CHILD
    BEQ      @next
    LDA      WV_FL,Y
    AND      #<~F_CHILD
    STA      WV_FL,Y
    LDA      WV_FIRSTRUN            ; made by an asleep one's first run: asleep too
    BPL      @awake
    LDA      WV_FL,Y
    ORA      #F_ASLEEP
    STA      WV_FL,Y
@awake:
    LDA      WV_BHI
    BEQ      @next
    LDA      E_X,Y
    SEC
    SBC      WV_SEEN
    STA      WV_T0
    LDA      WV_BLO
    CLC
    ADC      WV_T0
    STA      E_X,Y
    LDA      #$00
    BIT      WV_T0
    BPL      @add
    LDA      #$FF
@add:
    ADC      WV_BHI
    STA      WV_HI,Y
@next:
    DEY
    BPL      @slot
@done:
    LDX      CURRENT
    RTS

; A generator's enemy (list byte bit 7, its generator $01B8) leaving the screen for a margin:
; counted as gone for its generator as the game's removal past its band counts it ($D7E9-$D7FE:
; the generator ends once all its enemies are killed or gone), so that the generator ends when
; the original's does; the enemy is then no generator's.
escape_count:
    LDA      E_LISTBYTE,X
    BPL      @rts
    AND      #$7F
    STA      E_LISTBYTE,X
    LDY      E_PARENT,X
    LDA      E_GONE,Y
    CLC
    ADC      #$01
    STA      E_GONE,Y
    LDA      E_KILLED,Y
    CLC
    ADC      E_GONE,Y
    CMP      E_TOTAL,Y
    BCC      @rts
    LDA      #$88
    STA      E_DONE,Y
@rts:
    RTS

; The collisions' test ($D4C9, in place of LDA $0310,X; its BEQ past them follows): a slot in a
; margin, or asleep, collides with nothing (A 0).
wide_coll:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_FL,X
    BMI      @none
    LDA      WV_HI,X
    BEQ      @game
    JSR      attacks_wide           ; in a margin: the shots' test only, attacks reaching it
    BEQ      @none
@game:
    LDA      E_PICTURE,X
    RTS
@none:
    LDA      #$00
    RTS

; The x band of the common moves ($D850, $D86E, $D8A7, in place of STA $0352,X / CMP #$08; their
; BCC to the removal follows): with an objects' margin the run's end decides (wide_run).
wide_xband:
    STA      E_X,X
    LDA      WV_OM
    BNE      @keep
    LDA      E_X,X
    CMP      #$08
    RTS
@keep:
    SEC
    RTS

; A slot made ($DF30, in place of LDA #$01 / STA $0384,X; its STA $0450,X follows with A = 1):
; its high byte and flags cleared, marked when made over a run.
wide_alloc:
    LDA      #$00
    STA      WV_HI,X
    LDA      WV_RUN
    BEQ      @flags
    INC      WV_CHILD
    LDA      #F_CHILD
@flags:
    STA      WV_FL,X
    LDA      #$01
    STA      E_STATE,X
    RTS

; A free slot ($DF18, in place of the game's search, which it does: Z set and X the slot, else
; X $FF). With the reserve, a game's spawn that finds none takes back a margin's: a made-ahead
; one made again later (a record), one gone past the edge removed, as the game removes it.
wide_find:
    LDX      #$10
@scan:
    LDA      E_STATE,X
    BEQ      @found
    DEX
    BPL      @scan
    LDA      WV_OM
    BEQ      @none
    LDA      WV_NOEVICT
    BNE      @none
    LDA      WV_RUN                 ; over a run: only for a slot on the screen, awake
    BEQ      @reserve
    LDA      WV_BHI
    BNE      @none
    LDA      WV_FIRSTRUN
    BMI      @none
@reserve:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @none
    STY      WV_FINDY               ; (Y kept for the game's code after the search)
    LDX      #$10
@ahead:
    LDA      WV_FL,X                ; a made-ahead one still asleep or in the right margin
    AND      #F_AHEAD
    BEQ      @next_ahead
    LDA      WV_FL,X
    BMI      @take_ahead
    LDA      WV_HI,X
    BNE      @take_ahead
@next_ahead:
    DEX
    BPL      @ahead
    LDX      #$10
@margin:
    LDA      WV_FL,X                ; one in a margin, not a generator's at the edge
    AND      #F_EDGE
    BNE      @next_margin
    LDA      WV_HI,X
    BNE      @take_margin
@next_margin:
    DEX
    BPL      @margin
@none:
    LDX      #$FF                   ; (Z clear: none)
    RTS
@take_ahead:
    LDA      #REC_PENDING
    JSR      slot_to_record
    BCS      @taken
    DEX                             ; (no record free: the next one)
    BMI      @margins
    JMP      @ahead
@margins:
    LDX      #$10
    JMP      @margin
@take_margin:
    JSR      escape_count           ; counted for its generator: the removal is then a removal
    LDA      CURRENT                ; the game's removal, for this slot
    PHA
    STX      CURRENT
    JSR      REMOVE
    LDX      CURRENT
    PLA
    STA      CURRENT
@taken:
    LDY      WV_FINDY
    LDA      #$00
    STA      WV_FL,X
    STA      WV_HI,X
@found:
    RTS                             ; (Z set: E_STATE 0, or the LDA/STA of 0 above)

; ---------------------------------------------------------------------------------------------
; The ship's attacks (vic_attacks_4_3, on: the original's). The ship's shots and its options'
; are objects 4-11 (their x $0346 + n, $D6 + n their power, 0 none): a shot moves right by
; $BE ($CA0A) and is removed at x 248 and up, the screen's edge. Off, with an objects' margin, in
; a horizontal stage: a shot flies on into the right margin, its x's high byte kept (WV_SHI),
; drawn there, removed past the wide view; there it passes the terrain (the game's collision map
; is the nametables' ring, which holds the columns past the screen's edge only some 48 to 144
; pixels ahead): there its terrain is read from the stage's map (map_solid), the shot removed
; on a solid tile; and it hits an enemy of the same margin: the enemies' test of the shots ($D219)
; takes a pair whose x's high bytes are equal, its 8-bit compare of the low bytes then right.
; The missiles (8, $0198 + n their state, $0188 + n y, $0190 + n x, drawn as objects 0-3 on
; alternate frames, $CBB0) follow the ground through the same collision map ($E3B8 at $CC9C,
; their probes, and $CD8D, their own place): off, they fly on into the margins too, their x's
; high byte kept (WV_MHI), the terrain there from the map, and they hit the enemies of their
; margin ($D2C0).
WV_SHI          = EXT + $2C0    ; the shots' x high byte (SHOT_N)
WV_MHI          = EXT + $300    ; the missiles' x high byte (2 x MISSILE_OBJ_N: 0 the screen, 1 right, $FF left)
WV_MOHI         = EXT + $30A    ; the missiles' objects' x high byte (the missile last drawn there)
WV_MXL          = EXT + $310    ; map_solid: the screen x (16 bits), the y
WV_MXH          = EXT + $311
WV_MY           = EXT + $312
WV_MBANK        = EXT + $313    ; the bank in place before the map's read
WV_MS4          = EXT + $314    ; $04, $05, $07 kept over it
WV_MS5          = EXT + $315
WV_MS7          = EXT + $316


; Off: the shots reaching the margins.
attacks_wide:
    LDA      WV_OM
    BEQ      @no
    LDA      ORIENTATION
    BNE      @no
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @no
    LDA      #$01
    RTS
@no:
    LDA      #$00
    RTS

; A shot made (its first state, $C946, in place of LDA $9E,X / AND #$0F): on the screen.
wide_shot_init:
    LDA      #$00
    STA      WV_SHI,X
    LDA      SHOT_STATE,X
    AND      #$0F
    RTS

; A shot's move right ($CA0A, in place of ADC SHOT_X,X / STA SHOT_X,X / CMP #$F8; its BCC on to the
; shot's terrain test follows, carry set: removed).
wide_shot:
    ADC      SHOT_X,X
    STA      SHOT_X,X
    PHP
    JSR      attacks_wide
    BNE      @wide
    PLP
    LDA      SHOT_X,X
    CMP      #$F8
    RTS
@wide:
    PLP
    LDA      WV_SHI,X
    ADC      #$00
    STA      WV_SHI,X
    BEQ      @keep
    CMP      #$01
    BNE      @out
    LDA      SHOT_X,X                ; right: x - 256 < OM
    CMP      WV_OM
    BCC      @keep
@out:
    LDA      #$00
    STA      WV_SHI,X
    SEC
    RTS
@keep:
    CLC
    RTS

; A shot's terrain test ($CA2A, in place of LDY SHOT_Y,X / LDA SHOT_X,X; JSR $E3F2 follows): a
; shot in the margin reads the stage's map: removed on a solid tile (the terrain there is not
; broken: the game's $E580 breaks it in the ring), else on (to $CA4D, as with no terrain).
wide_shot_map:
    LDA      WV_SHI,X
    BEQ      @game
    STA      WV_MXH
    LDA      SHOT_X,X
    STA      WV_MXL
    LDA      SHOT_Y,X
    STA      WV_MY
    JSR      map_solid
    BEQ      @clear
    LDA      #$00
    STA      WV_SHI,X
    PLA
    PLA
    JMP      SHOT_REMOVE
@clear:
    PLA
    PLA
    JMP      SHOT_CLEAR
@game:
    LDY      SHOT_Y,X
    LDA      SHOT_X,X
    RTS

; The enemies' test of the shots ($D225, in place of LDA $D6,X / BEQ $D24C; X the shot, $10 the
; enemy): a shot with no power, or not in the enemy's margin, is passed by (on to $D24C).
wide_shotgate:
    LDA      SHOT_POWER,X
    BEQ      @pass
    LDA      WV_OM
    BEQ      @test
    LDY      CURRENT
    LDA      WV_SHI,X
    CMP      WV_HI,Y
    BNE      @pass
@test:
    LDA      SHOT_POWER,X
    RTS
@pass:
    PLA
    PLA
    JMP      SHOT_NEXT

; The enemy's touch of the ship ($D4D8, in place of JSR $D159), its missiles' test ($D4EE, in
; place of JSR $D2C0): for an enemy on the screen only.
wide_touch:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_HI,X
    BNE      @none
@game:
    JMP      TOUCH
@none:
    RTS
wide_missiles:
    LDA      WV_OM
    BEQ      @game
    LDA      WV_HI,X
    BEQ      @game
    JSR      attacks_wide           ; an enemy in a margin: the missiles of its margin
    BEQ      @none
@game:
    JMP      MISSILES
@none:
    RTS

; The missiles' test of an enemy, its x ($D2D7, in place of LDA $0190,Y / SBC $09; Y the
; missile, X the enemy, carry as the game left it): a missile of another margin than the
; enemy's misses it (A $FF: past any width).
wide_mhit:
    PHP
    JSR      attacks_wide
    BEQ      @game
    LDA      WV_MHI,Y
    CMP      WV_HI,X
    BNE      @miss
@game:
    PLP
    LDA      MISSILE_X,Y
    SBC      $09
    RTS
@miss:
    PLP
    LDA      #$FF
    RTS

; A missile made ($C90B, in place of STA $0190,X): on the screen.
wide_minit:
    STA      MISSILE_X,X
    PHA
    LDA      #$00
    STA      WV_MHI,X
    PLA
    RTS

; A missile removed ($CE08, in place of LDA #$00 / STA $0198,X).
wide_mgone:
    LDA      #$00
    STA      WV_MHI,X
    STA      MISSILE_STATE,X
    RTS

; A missile drawn ($CBC7, in place of LDA $0190,X / STA $0342,Y; Y its object, 0-3): its x's
; high byte for the sprite build.
wide_mdraw:
    LDA      WV_MHI,X
    STA      WV_MOHI,Y
    LDA      MISSILE_X,X
    STA      OBJ_X,Y
    RTS

; A missile carried left by the scroll ($CD9B, in place of LDA $0190,X / SBC $41 / STA $0190,X;
; carry set): its high byte with it, into the left margin.
wide_mscroll:
    LDA      MISSILE_X,X
    SBC      SCROLL_STEP
    STA      MISSILE_X,X
    BCS      @done
    JSR      attacks_wide
    BEQ      @done
    DEC      WV_MHI,X
@done:
    RTS

; A missile's move ($CDFB, in place of LDA $0190,X / ADC $0180,X / STA $0190,X / CMP #$08; its
; BCS on keeps it, carry clear: removed). The game removes it under x 8 (past the right edge its
; x wraps there too); off, it is kept over the wide view, [8 - OM, 256 + OM).
wide_mmove:
    LDA      MISSILE_X,X
    ADC      MISSILE_DX,X
    STA      MISSILE_X,X
    PHP
    JSR      attacks_wide
    BNE      @wide
    PLP
    LDA      WV_MHI,X               ; left in a margin when the attacks went back to 4:3
    BNE      @out
    LDA      MISSILE_X,X
    CMP      #$08
    RTS
@wide:
    LDA      MISSILE_DX,X           ; the move's sign, for the high byte
    BPL      @right_move
    LDA      #$FF
    BNE      @sign
@right_move:
    LDA      #$00
@sign:
    PLP
    ADC      WV_MHI,X
    STA      WV_MHI,X
    BEQ      @keep
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      MISSILE_X,X            ; left: x - 256 >= 8 - OM
    CLC
    ADC      WV_OM
    BCC      @out
    CMP      #$08
    BCC      @out
@keep:
    SEC
    RTS
@right:
    LDA      MISSILE_X,X            ; right: x - 256 < OM
    CMP      WV_OM
    BCC      @keep
@out:
    LDA      #$00
    STA      WV_MHI,X
    CLC
    RTS

; A missile's terrain test ($CC9C, its probes, and $CD8D, its place: in place of JSR $E3B8; A the
; screen x, a probe's the missile's plus a small offset, Y the y, X the missile): in a margin,
; the stage's map.
wide_mterrain:
    STA      WV_T1
    STY      WV_MY
.ifdef MAPCHECK                     ; (a check: the map read beside the game's test on the
    STA      WV_MXL                 ; screen, the mismatches counted, the game's answer kept)
    LDA      #$00
    STA      WV_MXH
    JSR      map_solid
    STA      EXT + $2E0
    INC      EXT + $2EB             ; (the tests made, 8 bits)
    LDA      WV_MXL
    LDY      WV_MY
    JSR      TERRAIN
    PHP
    PHA
    BEQ      @c0
    LDA      #$01
@c0:
    CMP      EXT + $2E0
    BEQ      @csame
    LDA      EXT + $2E4
    BNE      @ccount
    LDA      WV_MXL
    STA      EXT + $2E1
    LDA      WV_MY
    STA      EXT + $2E2
    LDA      EXT + $2E0
    STA      EXT + $2E3
@ccount:
    INC      EXT + $2E4
@csame:
    PLA
    PLP
    RTS
.endif
    JSR      attacks_wide
    BEQ      @game
    LDA      WV_T1                  ; the probe's offset (signed, a few pixels)
    SEC
    SBC      MISSILE_X,X
    STA      WV_T0
    LDA      MISSILE_X,X
    CLC
    ADC      WV_T0
    STA      WV_MXL
    LDA      WV_T0
    BPL      @ahead
    LDA      #$FF
    BNE      @high
@ahead:
    LDA      #$00
@high:
    ADC      WV_MHI,X
    STA      WV_MXH
    BEQ      @game
    JMP      map_solid
@game:
    LDA      WV_T1
    LDY      WV_MY
    JMP      TERRAIN

; Solid terrain at the screen place WV_MXH:WV_MXL, y WV_MY, as the game's collision map would
; hold it there (A 1 and Z clear: solid), read from the stage's map as the game draws it
; ($E030-$E0B8, $E292: lifeforce.rs): the row as $E3D2 takes it, the place in the world from
; the column drawn last (its page's index $4A, its column $49, its nametable $52) and the
; screen's place in the ring ($FF bit 0, $FD), the block from the page, the tile from the block,
; solid as $E30B makes it ($04FC <= tile < $04FF). Uses $00, $04, $05 and $07 (as $E3B8 does).
map_solid:
    LDA      $04                    ; ($04, $05, $07 kept: the game's own test leaves its values
    STA      WV_MS4                 ; there, which the map's read cannot make; $00 the y, as it)
    LDA      $05
    STA      WV_MS5
    LDA      $07
    STA      WV_MS7
    JSR      map_read
    PHA
    LDA      WV_MS4
    STA      $04
    LDA      WV_MS5
    STA      $05
    LDA      WV_MS7
    STA      $07
    LDA      WV_MY
    STA      $00
    PLA
    RTS
map_read:
    LDA      WV_MY
    CLC
    ADC      FINE_Y
    BCS      @wrap
    CMP      #$F0
    BCC      @row
@wrap:
    ADC      #$0F
@row:
    LSR      A
    LSR      A
    LSR      A
    SEC
    SBC      #$04                   ; the tile rows of the blocks, from nametable row 4
    BEQ      @no                    ; (row 4 is not drawn)
    BCC      @no
    CMP      #28
    BCS      @no
    STA      WV_T0
.ifndef SALAMANDER
    CMP      #25                    ; stage 1 draws to row 28
    BCC      @rows
    LDA      STAGE
    BNE      @rows
.else
    JMP      @rows                  ; (Salamander draws to row 29 in every stage)
.endif
@no:
    LDA      #$00
    RTS
@rows:
    LDA      DRAW_COLUMN            ; D: the drawn column's place in the ring less the screen's
    AND      #$07
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T1                  ; (its x in its page)
    SEC
    SBC      CAMERA_RING
    STA      $04
    LDA      PPU_CTRL
    AND      #$01
    STA      $05
    LDA      DRAW_NAMETABLE
    SBC      $05
    AND      #$01
    STA      $05
    LDA      WV_MXL                 ; the world's x: the drawn column's, less D, plus the x
    SEC
    SBC      $04
    STA      $04
    LDA      WV_MXH
    SBC      $05
    STA      $05
    LDA      $04
    CLC
    ADC      WV_T1
    STA      $04
    LDA      $05
    ADC      DRAW_PAGE
    BPL      @world
    JMP      @empty                 ; (before the stage's start)
@world:
    LDY      PAGE_HELD              ; a held page repeats
    BEQ      @page
    LDA      DRAW_PAGE
@page:
    STA      $07
    LDA      $04
    LSR      A
    LSR      A
    LSR      A
    STA      $00                    ; the tile column in the page: block 4-2, tile 1-0
.ifdef SALAMANDER
    JMP      sal_block
.else
    LDA      $8000                  ; the map's bank (the bank in place kept)
    STA      WV_MBANK
    LDY      STAGE
    LDA      MAP_BANKS,Y
    TAY
    LDA      BANK_TABLE,Y
    STA      BANK_TABLE,Y
    LDA      STAGE
    ASL      A
    TAY
    LDA      PAGE_LISTS,Y
    STA      $04
    LDA      PAGE_LISTS + 1,Y
    STA      $05
    LDY      $07
    LDA      ($04),Y                ; the page's number
    ASL      A
    STA      $07
    LDA      STAGE
    ASL      A
    TAY
    LDA      PAGES,Y
    STA      $04
    LDA      PAGES + 1,Y
    STA      $05
    LDY      $07
    LDA      ($04),Y
    STA      $07
    INY
    LDA      ($04),Y
    STA      $05
    LDA      $07
    STA      $04                    ; the page: 7 rows of 8 blocks
    LDA      WV_T0
    AND      #$1C
    ASL      A
    STA      $07
    LDA      $00
    LSR      A
    LSR      A
    ORA      $07
    TAY
    LDA      ($04),Y                ; the block
    STA      $07
    LDA      STAGE
    ASL      A
    TAY
    LDA      BLOCK_TILES,Y
    STA      $04
    LDA      BLOCK_TILES + 1,Y
    STA      $05
    LDA      $07                    ; + 16 x the block
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      $05
    STA      $05
    LDA      $07
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      $04
    STA      $04
    BCC      @tiles
    INC      $05
@tiles:
    LDA      WV_T0
    AND      #$03
    ASL      A
    ASL      A
    STA      $07
    LDA      $00
    AND      #$03
    ORA      $07
    TAY
    LDA      ($04),Y                ; the tile
    STA      $07
    LDY      WV_MBANK
    LDA      BANK_TABLE,Y
    STA      BANK_TABLE,Y
    LDA      $07
    CMP      SOLID_FIRST
    BCC      @empty
    CMP      SOLID_END
    BCS      @empty
    LDA      #$01
    RTS
.endif
@empty:
    LDA      #$00
    RTS

.ifdef SALAMANDER
; Salamander's block and terrain type at a place (from map_read: $07 the page's index, $00 the
; tile column in the page, WV_T0 the tile rows from row 4): the block from the page the game
; unpacked ($0600, the page $4C), else from the hack's own copy of the page, unpacked as the
; game unpacks it ($DDB5); the tile from PRG-RAM ($6800 + 16 x block), its type as $E0FA
; makes it: the type $E17B + n of the first of the stage's four limits ($E157) above the tile,
; else 0.
sal_block:
    LDA      WV_T0
    AND      #$1C
    ASL      A
    STA      $05
    LDA      $00
    LSR      A
    LSR      A
    ORA      $05
    STA      $05                    ; the block's place in the page
    LDA      $07
    CMP      PAGE_LOADED
    BNE      @other
    LDY      $05
    LDA      PAGE_UNPACKED,Y
    JMP      @block
@other:
    JSR      page_unpack
    LDY      $05
    LDA      WV_PAGE,Y
@block:
    STA      $07
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      #>BLOCK_TILES
    STA      $05
    LDA      $07
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      $04
    LDA      WV_T0
    AND      #$03
    ASL      A
    ASL      A
    STA      $07
    LDA      $00
    AND      #$03
    ORA      $07
    TAY
    LDA      ($04),Y                ; the tile
    STA      $07
    LDA      STAGE
    ASL      A
    TAY
    LDA      TYPE_LIMITS,Y
    STA      $04
    LDA      TYPE_LIMITS + 1,Y
    STA      $05
    LDY      #$00
@limit:
    LDA      $07
    CMP      ($04),Y
    BCC      @type
    INY
    CPY      #$04
    BCC      @limit
    LDA      #$00
    RTS
@type:
    LDA      TYPE_OF,Y
    AND      #$03
    RTS

; The page of index $07 unpacked into WV_PAGE (kept: the next tests of the same page read it).
; The map's bank switched in as the game switches it ($E60A: $26, $27 and the VRC3's $F000; the
; IRQ puts $26 back), then the banks in place before put back.
WV_MBANK2       = EXT + $317
WV_PTAG         = EXT + $318
WV_PSTG         = EXT + $319
WV_PAGE         = EXT + $320    ; 64 blocks
page_unpack:
    LDA      STAGE
    CLC
    ADC      #$01
    CMP      WV_PSTG
    BNE      @do
    LDA      $07
    CMP      WV_PTAG
    BNE      @do
    RTS
@do:
    TXA
    PHA
    LDA      $07
    STA      WV_PTAG
    LDA      STAGE
    CLC
    ADC      #$01
    STA      WV_PSTG
    LDA      BANK_IN_USE
    STA      WV_MBANK
    LDA      BANK_LAST
    STA      WV_MBANK2
    LDY      STAGE
    LDA      MAP_BANKS,Y
    STA      BANK_IN_USE
    STA      BANK_LAST
    STA      VRC3_BANK
    LDA      STAGE
    ASL      A
    TAY
    LDA      PAGE_LISTS,Y
    STA      $04
    LDA      PAGE_LISTS + 1,Y
    STA      $05
    LDY      $07
    LDA      ($04),Y                ; the page's number
    ASL      A
    STA      WV_T1
    LDA      STAGE
    ASL      A
    TAY
    LDA      PAGES,Y
    STA      $04
    LDA      PAGES + 1,Y
    STA      $05
    LDY      WV_T1
    LDA      ($04),Y
    STA      WV_T1
    INY
    LDA      ($04),Y
    STA      $05
    LDA      WV_T1
    STA      $04                    ; the packed page
    LDX      #$00
    LDY      #$00
@byte:
    LDA      ($04),Y
    CMP      #$F0
    BCS      @zeros
    CMP      #$E0
    BCS      @repeat
    CMP      #$D0
    BCS      @above
    STA      WV_PAGE,X
    INX
@next:
    INY
    CPX      #$40
    BCC      @byte
    LDA      WV_MBANK
    STA      BANK_IN_USE
    LDA      WV_MBANK2
    STA      BANK_LAST
    STA      VRC3_BANK
    PLA
    TAX
    RTS
@zeros:
    AND      #$0F
    STA      WV_T1
    LDA      #$00
    BEQ      @run
@repeat:
    AND      #$0F
    STA      WV_T1
    INY
    LDA      ($04),Y
@run:
    CPX      #$40
    BCS      @next
    STA      WV_PAGE,X
    INX
    DEC      WV_T1
    BNE      @run
    BEQ      @next
@above:
    AND      #$0F
    STA      WV_T1
@copy:
    CPX      #$40
    BCS      @next
    CPX      #$08
    BCC      @low
    LDA      WV_PAGE - 8,X
    JMP      @put
@low:
    LDA      PAGE_UNPACKED - 8,X     ; (the row above the first: the RAM before $0600, as the game's)
@put:
    STA      WV_PAGE,X
    INX
    DEC      WV_T1
    BNE      @copy
    BEQ      @next
.endif

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). A generator (kind 3, made from the list: $DEE7) sends its
; enemies one at a time at a pace ($DCA3): each made at x 240, the screen's right edge ($DCDA),
; y its own. With the option, in a horizontal stage with an objects' margin, a generator on the
; screen sends them at the wide view's right edge, 240 + OM, while two slots are left free (else
; at the game's x).
wide_emit:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @game
    LDA      WV_OM
    BEQ      @game
    LDA      WV_BHI                 ; the generator in a margin: its own place
    BNE      @game
    STX      WV_T1
    STY      WV_SAVEY               ; (Y the generator, for the game's code after)
    JSR      count_free
    STA      WV_T0
    JSR      count_edge
    LDX      WV_T1
    LDY      WV_SAVEY
    CMP      #EDGE_MAX              ; at most EDGE_MAX at once on their way in from the edge,
    BCS      @game                  ; and EDGE_FREE slots left free: the generators' own sends
    LDA      WV_T0                  ; (which the reserve never takes back) always find a slot
    CMP      #EDGE_FREE
    BCC      @game
    LDA      #SEEN_R
    CLC
    ADC      WV_OM
    STA      E_X,X
    LDA      #$00
    ADC      #$00
    STA      WV_HI,X
    LDA      WV_FL,X
    ORA      #F_EDGE
    STA      WV_FL,X
    RTS
@game:
    LDA      #SEEN_R
    STA      E_X,X
    RTS

.ifndef EDGE_MAX
EDGE_MAX        = 3
EDGE_FREE       = 4
.endif

; The generators' enemies still in the right margin on their way in, and the generators
; (whose own end waits for all their enemies), counted (in A).
count_edge:
    LDY      #$00
    LDX      #$10
@slot:
    LDA      E_STATE,X
    BEQ      @next
    LDA      E_KIND,X
    CMP      #$03
    BEQ      @count
    LDA      WV_FL,X
    AND      #F_EDGE
    BEQ      @next
@count:
    INY
@next:
    DEX
    BPL      @slot
    TYA
    RTS

; ---------------------------------------------------------------------------------------------
; Records: spawns of the list made ahead that wait, out of the game's slots: R_N of them.
; REC_PENDING: no slot for it yet, made when one is free (by the margins' rule) and at the latest
; where the game makes it; REC_LATE: made only where the game makes it; REC_PICTURE: an asleep
; one's picture (slotless), made where it wakes. Each moves with the terrain.
R_N             = 24
R_ST            = EXT + $500
R_LO            = EXT + $520
R_HI            = EXT + $540
R_K             = EXT + $560
R_Y             = EXT + $580
R_C             = EXT + $5A0
R_TILE          = EXT + $5C0
R_ATTR          = EXT + $5E0
R_SY            = EXT + $600
REC_PENDING     = 1
REC_LATE        = 2
REC_PICTURE     = 3

; Slot X to a free record of state A (its spawn, place and picture), the slot emptied: carry
; set; without a free record nothing is done: carry clear.
slot_to_record:
    STA      WV_T1
    LDY      #R_N - 1
@find:
    LDA      R_ST,Y
    BEQ      @found
    DEY
    BPL      @find
    CLC
    RTS
@found:
    LDA      WV_T1
    STA      R_ST,Y
    LDA      E_X,X
    STA      R_LO,Y
    LDA      WV_HI,X
    STA      R_HI,Y
    LDA      WV_SK,X
    STA      R_K,Y
    LDA      WV_SY,X
    STA      R_Y,Y
    LDA      WV_SC,X
    STA      R_C,Y
    LDA      E_PICTURE,X
    STA      R_TILE,Y
    LDA      E_ATTR,X
    STA      R_ATTR,Y
    LDA      E_Y,X
    STA      R_SY,Y
    JSR      CLEAR_SLOT
    LDA      #$00
    STA      WV_FL,X
    STA      WV_HI,X
    SEC
    RTS

; Every record dropped, and every slot in a margin or asleep emptied (the margins turned off, a
; new start of the list).
records_flush:
    LDA      #$00
    LDX      #R_N - 1
@clear:
    STA      R_ST,X
    DEX
    BPL      @clear
    STA      WV_WON
    LDX      #$10
@slot:
    LDA      E_STATE,X
    BEQ      @flags
    LDA      WV_HI,X
    BNE      @empty
    LDA      WV_FL,X
    BPL      @flags
@empty:
    JSR      CLEAR_SLOT
@flags:
    LDA      #$00
    STA      WV_HI,X
    STA      WV_FL,X
    DEX
    BPL      @slot
    RTS

; The free records, counted (in A).
records_free:
    LDY      #$00
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    BNE      @used
    INY
@used:
    DEX
    BPL      @record
    TYA
    RTS

; The free slots, counted (in A).
count_free:
    LDY      #$00
    LDX      #$10
@slot:
    LDA      E_STATE,X
    BNE      @used
    INY
@used:
    DEX
    BPL      @slot
    TYA
    RTS

; A spawn of the list (WV_KIND, WV_Y, WV_C, at WV_HIGH:WV_LO), made as the game makes it
; ($DEDA-$DF0E, horizontal): carry set when made. WV_MODE 0: the game's own (any slot, the
; reserve taking one back); 1: a margin's (made ahead, leaving slots for the game's with the
; reserve, asleep with margin_freeze).
spawn_one:
    LDA      WV_MODE
    BEQ      @any
    JSR      count_free
    STA      WV_T1
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @one
    LDA      WV_T1
    CMP      #RESERVE_KEEP
    BCC      @fail
@one:
    LDA      WV_T1
    BEQ      @fail
    LDA      #$01
    STA      WV_NOEVICT
@any:
    JSR      wide_find
    BEQ      @found
    LDA      #$00
    STA      WV_NOEVICT
@fail:
    CLC
    RTS
@found:
    LDA      #$00
    STA      WV_NOEVICT
    JSR      SLOT_INIT
    LDA      WV_C
    STA      E_LISTBYTE,X
    ASL      A
    LDA      WV_KIND
    BCC      @plain
    STA      E_GENKIND,X            ; a generator: the kind it sends
    JSR      GEN_SET
    LDA      #$03
@plain:
    STA      E_KIND,X
    LDA      WV_Y
    SEC
    SBC      FINE_Y
    STA      E_Y,X
    LDA      WV_LO
    STA      E_X,X
    LDA      WV_HIGH
    STA      WV_HI,X
    LDA      WV_MODE
    BEQ      @made
    LDA      WV_KIND
    STA      WV_SK,X
    LDA      WV_Y
    STA      WV_SY,X
    LDA      WV_C
    STA      WV_SC,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @awake
    LDA      #F_ASLEEP | F_AHEAD | F_FIRST
    BNE      @flags
@awake:
    LDA      #F_AHEAD | F_FIRST
@flags:
    STA      WV_FL,X
@made:
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The stage's list. The game reads it at $DE88 each frame of play: by page of the camera ($44),
; from its place $4D, an entry made when its column is the camera's ($43) or less, one entry a
; frame, at x 240 (the screen's right edge); an entry: its column, its kind (the top two bits:
; the count of spawns less 1), then each spawn's y and list byte. In a horizontal stage with an
; objects' margin the hack reads ahead (W: WV_WP, WV_WI) every entry whose column is within the
; camera plus OM, made at x 240 plus its distance ahead; the game's place follows behind,
; making nothing (every entry before W is made or in a record).
WV_WON          = EXT + $214    ; W set
WV_WP           = EXT + $215    ; W: the page, the place in it, the page's column so far
WV_WI           = EXT + $216
WV_WX           = EXT + $217
WV_LSTAGE       = EXT + $218    ; the last frame's stage and camera
WV_LCAMH        = EXT + $219
WV_LCAM         = EXT + $21A
WV_PCNT         = EXT + $21B    ; the list's pages, x 2
WV_TBL          = EXT + $21E    ; the stage's table of pages (2)
WV_PG           = EXT + $2F0    ; W's page list (2)

; The game's call of the read ($E68F, in place of JMP $DE88).
wide_list:
    LDA      WV_OM
    BEQ      @game
    LDA      ORIENTATION
    BNE      @game
    JMP      list_wide
@game:
    LDA      #$00
    STA      WV_WON
    JMP      LIST_READ

list_wide:
    LDA      STAGE                  ; the stage's table of pages, at ($08)
    ASL      A
    TAY
    LDA      LIST_PAGES,Y           ; (kept: the game's routines the spawns call use $08)
    STA      $08
    STA      WV_TBL
    LDA      LIST_PAGES + 1,Y
    STA      $09
    STA      WV_TBL + 1
    ; A new start (W not set, another stage, the camera back or 64 pixels ahead at once): W from
    ; the game's place, the records dropped.
    LDA      WV_WON
    BEQ      @start
    LDA      STAGE
    CMP      WV_LSTAGE
    BNE      @start
    LDA      CAMERA_X
    SEC
    SBC      WV_LCAM
    STA      WV_T0
    LDA      CAMERA_X_HIGH
    SBC      WV_LCAMH
    BCC      @start
    BNE      @start
    LDA      WV_T0
    CMP      #$40
    BCC      @go
@start:
    JSR      records_flush
    LDA      #$01
    STA      WV_WON
    LDA      CAMERA_X_HIGH
    STA      WV_WP
    LDA      LIST_INDEX
    STA      WV_WI
    LDA      #$00
    STA      WV_WX
    LDY      #$00                   ; the pages: the first page's place less the table's
    LDA      ($08),Y
    SEC
    SBC      $08
    STA      WV_PCNT
@go:
    LDA      STAGE
    STA      WV_LSTAGE
    LDA      CAMERA_X
    STA      WV_LCAM
    LDA      CAMERA_X_HIGH
    STA      WV_LCAMH
    JSR      records_run            ; (first: a record made by this frame's sweep is at its place)
    JSR      list_sweep
    JMP      list_follow

; The page's list of page A at ($0A); carry clear when the list has no such page.
page_list:
    ASL      A
    CMP      WV_PCNT
    BCS      @none
    TAY
    LDA      WV_TBL
    STA      $08
    LDA      WV_TBL + 1
    STA      $09
    LDA      ($08),Y
    STA      $0A
    STA      WV_PG
    INY
    LDA      ($08),Y
    STA      $0B
    STA      WV_PG + 1
    SEC
    RTS
@none:
    CLC
    RTS

; W: every entry within the camera plus OM made.
list_sweep:
    LDA      WV_WP
    JSR      page_list
    BCS      @entry
    RTS
@entry:
    JSR      records_free           ; W waits while fewer than 4 records are free (an entry
    CMP      #$04                   ; holds up to 4 spawns): no spawn is ever dropped
    BCS      @read
    RTS
@read:
    LDY      WV_WI
    LDA      ($0A),Y
    CMP      #$FF
    BEQ      @page_end
    CMP      WV_WX                  ; its column: not before the page's column so far
    BCS      @column
    LDA      WV_WX
@column:
    STA      WV_T1
    ; Its distance ahead: the page and column less the camera.
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_WP
    SBC      CAMERA_X_HIGH
    STA      WV_HIGH
    BMI      @due                   ; behind the camera: due
    BNE      @done                  ; a page ahead: past any OM
    LDA      WV_LO
    BEQ      @due
    CMP      WV_OM
    BEQ      @ahead
    BCS      @done                  ; past OM: later
@ahead:
    LDA      #$01                   ; a margin's, at x 240 plus the distance
    STA      WV_MODE
    LDA      WV_LO
    CLC
    ADC      #SEEN_R
    STA      WV_LO
    LDA      #$00
    ADC      #$00
    STA      WV_HIGH
    JMP      @make
@due:
    LDA      #$00                   ; the game's own, at x 240
    STA      WV_MODE
    STA      WV_HIGH
    LDA      #SEEN_R
    STA      WV_LO
@make:
    LDA      WV_T1
    STA      WV_WX
    JSR      entry_make
    JMP      @entry
@page_end:
    ; The next page: at once when W's page is behind the camera's, once the camera plus OM
    ; reaches it when it is the camera's.
    LDA      WV_WP
    CMP      CAMERA_X_HIGH
    BCC      @move
    BNE      @done
    LDA      CAMERA_X
    CLC
    ADC      WV_OM
    BCC      @done
@move:
    INC      WV_WP
    LDA      #$00
    STA      WV_WI
    STA      WV_WX
    JMP      list_sweep
@done:
    RTS

; The entry at W's place ($0A),WV_WI: each spawn made (WV_MODE, WV_HIGH:WV_LO), a record when it
; finds no slot; W past it.
entry_make:
    LDY      WV_WI
    INY
    LDA      ($0A),Y                ; its kind; the top two bits: the spawns less 1
    PHA
    AND      #$3F
    BEQ      @kind
    LDX      STAGE                  ; (stages 3 and up: + $40, as $DEB1)
    CPX      #$03
    BCC      @kind
    ADC      #$3F
@kind:
    STA      WV_KIND
    PLA
    ROL      A
    ROL      A
    ROL      A
    AND      #$03
    STA      WV_T0
@spawn:
    INY
    LDA      ($0A),Y
    STA      WV_Y
    INY
    LDA      ($0A),Y
    STA      WV_C
    TYA
    PHA
    LDA      WV_T0
    PHA
    JSR      spawn_one
    BCS      @made
    LDA      #REC_PENDING           ; no slot: a record
    JSR      record_new
@made:
    LDA      WV_PG                  ; (the page's list again: the spawn's routines use $0A)
    STA      $0A
    LDA      WV_PG + 1
    STA      $0B
    PLA
    STA      WV_T0
    PLA
    TAY
    DEC      WV_T0
    BPL      @spawn
    INY
    STY      WV_WI
    RTS

; A free record of state A from the spawn in hand (WV_KIND, WV_Y, WV_C, WV_HIGH:WV_LO).
record_new:
    STA      WV_T1
    LDY      #R_N - 1
@find:
    LDA      R_ST,Y
    BEQ      @found
    DEY
    BPL      @find
    RTS
@found:
    LDA      WV_T1
    STA      R_ST,Y
    LDA      WV_LO
    STA      R_LO,Y
    LDA      WV_HIGH
    STA      R_HI,Y
    LDA      WV_KIND
    STA      R_K,Y
    LDA      WV_Y
    STA      R_Y,Y
    LDA      WV_C
    STA      R_C,Y
    LDA      #$00
    STA      R_TILE,Y
    RTS

; The game's place, one entry a frame as the game reads, never past W: nothing made.
list_follow:
    LDA      CAMERA_X_HIGH
    JSR      page_list
    BCC      @done
    LDY      LIST_INDEX
    LDA      CAMERA_X_HIGH
    CMP      WV_WP
    BCC      @read
    CPY      WV_WI
    BCS      @done
@read:
    LDA      ($0A),Y
    CMP      #$FF
    BEQ      @done
    CMP      CAMERA_X
    BEQ      @past
    BCS      @done
@past:
    INY
    LDA      ($0A),Y
    ROL      A
    ROL      A
    ROL      A
    AND      #$03
    STA      WV_T0
@pair:
    INY
    INY
    DEC      WV_T0
    BPL      @pair
    INY
    STY      LIST_INDEX
@done:
    RTS

; The records, each frame: moved with the terrain; made when due (where the game makes them,
; x 240: any slot) or, pending, as soon as a slot is free by the margins' rule; dropped 16 pixels
; past the place the game makes them at when still without a slot.
records_run:
    LDX      #R_N - 1
@record:
    LDA      R_ST,X
    BNE      @used
    JMP      @next
@used:
    LDA      R_LO,X
    SEC
    SBC      SCROLL_STEP
    STA      R_LO,X
    LDA      R_HI,X
    SBC      #$00
    STA      R_HI,X
    BMI      @due
    BNE      @early
    LDA      R_LO,X
    CMP      #SEEN_R + 1
    BCS      @early
@due:
    LDA      R_HI,X
    BMI      @drop
    LDA      R_LO,X
    CMP      #SEEN_R - $10
    BCC      @drop
    LDA      #$00
    BEQ      @try
@early:
    LDA      R_ST,X
    CMP      #REC_PENDING
    BNE      @next
    LDA      #$01
@try:
    STA      WV_MODE
    STX      WV_RI
    LDA      R_K,X
    STA      WV_KIND
    LDA      R_Y,X
    STA      WV_Y
    LDA      R_C,X
    STA      WV_C
    LDA      R_LO,X
    STA      WV_LO
    LDA      R_HI,X
    STA      WV_HIGH
    JSR      spawn_one
    LDX      WV_RI
    BCC      @next
@drop:
    LDA      #$00
    STA      R_ST,X
@next:
    DEX
    BMI      @done
    JMP      @record
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Life Force (USA) widescreen hack pack.

Usage: python -I tools/build.py <Life Force (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/lifeforce.rs).
"""

NAME = 'Life Force (USA) widescreen'
SOURCE_CRC = 0xC4BC85A2         # Life Force (USA), data without the header
# The builds (data CRC without the header): name, region, the define of src/wide.s, the places
# moved from the USA build. Rev 1 and the European Virtual Console build share one layout (the
# sprite build one byte later, the pause's frame at $FDB2, the NMI's last call to $F54B); the
# European build has its own (the sprite build $11 bytes earlier, $FDA0, $F539). The engine (the
# enemies, the list, the shots, the collisions) is at the USA build's places in all of them.
REV1_PLACES = {0xF676: 0xF677, 0xF6C3: 0xF6C4, 0xF71F: 0xF720, 0xF74A: 0xF74B, 0xF7B5: 0xF7B6,
               0xF7F1: 0xF7F2, 0xF6CF: 0xF6D0, 0xFD9C: 0xFDB2, 0xF54A: 0xF54B, 0xF6F0: 0xF6F1,
               0xF674: 0xF675}
EUROPE_PLACES = {0xF676: 0xF665, 0xF6C3: 0xF6B2, 0xF71F: 0xF70E, 0xF74A: 0xF739, 0xF7B5: 0xF7A4,
                 0xF7F1: 0xF7E0, 0xF6CF: 0xF6BE, 0xFD9C: 0xFDA0, 0xF54A: 0xF539, 0xF6F0: 0xF6DF,
                 0xF674: 0xF663}
# The game's bytes of a hook that hold an address of the ROM moved in the build.
REV1_BYTES = {0xF676: 'a4 40 b9 75 f6', 0xE7C5: '20 4b f5'}
EUROPE_BYTES = {0xF676: 'a4 40 b9 63 f6', 0xE7C5: '20 39 f5'}
BUILDS = {
    0xC4BC85A2: (NAME, 'ntsc', None, {}, {}),
    0x4061D767: ('Life Force (USA) (Rev 1) widescreen', 'ntsc', 'REV1', REV1_PLACES, REV1_BYTES),
    0xD1DF88C6: ('Life Force - Salamander (Europe) (Virtual Console) widescreen', 'pal', 'REV1',
                 REV1_PLACES, REV1_BYTES),
    0x7002FE8D: ('Life Force - Salamander (Europe) widescreen', 'pal', 'EUROPE', EUROPE_PLACES,
                 EUROPE_BYTES),
    0xAC652B47: ('Salamander (Japan) widescreen', 'ntsc', 'SALAMANDER', {}, {}),
}
REGION = 'ntsc'
DEFINE = None
PLACES = {}
BYTES = {}
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The reset vector: the reset goes through the hack's code first (the margin
# asked for once; src/wide.s: no code of the widescreen runs each frame, and the reset's wait
# ends on the game's own cycle).
HOOKS = [
    (0xFFFC, '0a e7', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The sprite build: the frame's objects' margin and the high bytes cleared; each object's
    # high byte; the four sprite x's; the slotless sleepers' pictures at its end.
    (0xF676, 'a4 40 b9 74 f6', lambda s: jsr(s['wide_draw'])),
    (0xF6C3, 'bc 42 03 84 02', lambda s: jsr(s['wide_dobj'])),
    (0xF71F, 'a5 02 38 e9 08', lambda s: jsr(s['wide_sx8'])),
    (0xF74A, 'a5 02 9d 03 02', lambda s: jsr(s['wide_sx0'])),
    (0xF7B5, 'b1 08 18 30 1a 65 02 b0 0e',
     lambda s: jsr(s['wide_sxo']) + branch(0x90, place(0xF7B5) + 3, place(0xF7B5) + 0x17)),
    (0xF7F1, 'a9 fc 18 65 02', lambda s: jsr(s['wide_sxm4'])),
    (0xF6CF, 'c6 06 30 09', lambda s: jsr(s['wide_pics'])),
    # The enemies' loop: each slot's run (its handler), its collisions' test.
    (0xD4C3, '20 78 d5', lambda s: jsr(s['wide_run'])),
    (0xD4C9, 'bd 10 03', lambda s: jsr(s['wide_coll'])),
    # The common moves' x band.
    (0xD850, '9d 52 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xD86E, '9d 52 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xD8A7, '9d 52 03 c9 08', lambda s: jsr(s['wide_xband'])),
    # A slot made, a free slot found.
    (0xDF30, 'a9 01 9d 84 03', lambda s: jsr(s['wide_alloc'])),
    (0xDF18, 'a2 10 bd', lambda s: jmp(s['wide_find'])),
    # The stage's list read.
    (0xE68F, '4c 88 de', lambda s: jmp(s['wide_list'])),
    # A generator's enemy placed at the screen's right edge (horizontal).
    (0xDCDA, 'a9 f0 9d 52 03', lambda s: jsr(s['wide_emit'])),
    # The ship's shots: made, moved right and removed at the edge, their terrain test; the
    # enemies' test of them, the enemy's touch of the ship and the missiles' test.
    (0xC946, 'b5 9e 29 0f', lambda s: jsr(s['wide_shot_init'])),
    (0xCA0A, '7d 46 03 9d 46 03 c9 f8', lambda s: jsr(s['wide_shot'])),
    (0xCA2A, 'bc 25 03 bd 46 03', lambda s: jsr(s['wide_shot_map'])),
    (0xD225, 'b5 d6 f0 23', lambda s: jsr(s['wide_shotgate'])),
    (0xD4D8, '20 59 d1', lambda s: jsr(s['wide_touch'])),
    (0xD4EE, '20 c0 d2', lambda s: jsr(s['wide_missiles'])),
    # The ship's missiles: made, removed, drawn, carried by the scroll, moved (and removed past
    # the edge), their terrain tests (probes and place), the enemies' test of them.
    (0xC90B, '9d 90 01', lambda s: jsr(s['wide_minit'])),
    (0xCE08, 'a9 00 9d 98 01', lambda s: jsr(s['wide_mgone'])),
    (0xCBC7, 'bd 90 01 99 42 03', lambda s: jsr(s['wide_mdraw'])),
    (0xCD9B, 'bd 90 01 e5 41 9d 90 01', lambda s: jsr(s['wide_mscroll'])),
    (0xCDFB, 'bd 90 01 7d 80 01 9d 90 01 c9 08', lambda s: jsr(s['wide_mmove'])),
    (0xCC9C, '20 b8 e3', lambda s: jsr(s['wide_mterrain'])),
    (0xCD8D, '20 b8 e3', lambda s: jsr(s['wide_mterrain'])),
    (0xD2D7, 'b9 90 01 e5 09', lambda s: jsr(s['wide_mhit'])),
]
# The game's code the hack relies on: (place, length): the reset's start, the NMI's calls around
# the aids' hooks and its end; the removal, the slot's clear and init, a generator's set-up, the
# builder of an object's sprites, the handlers' dispatch, the list's read and its pages' table.
CHECKS = [(0xE70A, 0x0C), (0xE7A7, 0x0D), (0xE7C8, 0x0A), (0xE8A3, 0x03), (0xF54A, 0x03),
          (0xD7A8, 0x08), (0xDF3C, 0x08), (0xDF35, 0x06), (0xDBA8, 0x08), (0xF6F0, 0x08),
          (0xD578, 0x08), (0xDE88, 0x08), (0xC2AD, 0x0C), (0xF674, 0x02), (0xCA4D, 0x05),
          (0xD24C, 0x04), (0xD159, 0x04), (0xD2C0, 0x04), (0xCE1C, 0x04), (0xDCA3, 0x08),
          (0xD7E9, 0x18), (0xE761, 0x0A),
          # The map's tables, its bank by stage, the bank switch's table, the collision map's
          # test, the shot's removal, the column routine's reads of the map (lifeforce.rs).
          (0xC27D, 0x30), (0xE681, 0x06), (0xFFD0, 0x08), (0xE3B8, 0x3A), (0xCA14, 0x05),
          (0xE04F, 0x24), (0xE2AC, 0x06), (0xE30B, 0x0F)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's call after the rendering's set-up (JSR $E8A3): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE7A4, '20 a3 e8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $F54A), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE7C5, '20 4a f5', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: an enemy's touch passed as during the game's own invincibility
    # after a new ship ($D1A9: LDA $84,X made LDA #$01), the terrain's touch passed ($C3E2: its
    # BNE to the ship's death made a BNE to the RTS that follows).
    ('invincible', 'Invincible (enemies and walls harmless)', 'Invincible (ennemis et murs inoffensifs)', [
        (0xD1A9, 'b5 84', 'a9 01'),
        (0xC3E2, 'd0 01', 'd0 00'),
    ]),
    # Level select: the pause's frame (JSR $CE1C): Select in the pause ends the stage.
    ('level_select', 'Level select (pause, then Select: next stage)',
     'Choix du niveau (pause, puis Select : niveau suivant)', [
        (0xFD9C, '20 1c ce', lambda s: jsr(s['wide_level'])),
    ]),
]

# Salamander (Japan): VRC3 (mapper 73: 16 KiB at $8000 switched by $F000, the last fixed at
# $C000; PRG-RAM at $6000), Life Force's engine moved and partly reworked. Each place found by its
# role: the USA routine's own instruction sequence found in Salamander (the opcodes the same, the
# operands moved; tmp tools align.py), the sprite build rewritten in bank 3 ($A8E5, from $E55C).
# (bank, address) places are in that switchable bank.
SAL_HOOKS = [
    (0xFFFC, '12 e6', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The sprite build (bank 3): its start, each object's x, the pair's x ($A94E, its BCS on to
    # the dropped sprite $A981), a list's sprite ($A9F2, its BCC to the dropped one $AA05), the
    # single sprite ($AA2C), the objects' loop's end (the sleepers' pictures, then the filling).
    ((3, 0xA8E5), 'a5 2e 18', lambda s: jsr(s['wide_draw'])),
    ((3, 0xA90D), 'bc 4a 03 84 02', lambda s: jsr(s['wide_dobj'])),
    ((3, 0xA94E), 'a5 02 90 05 e9 08 90 2b 18',
     lambda s: jsr(s['wide_s16']) + branch(0xB0, 0xA951, 0xA981)),
    ((3, 0xA9F2), 'b1 08 18 30 16 65 02 b0 0a',
     lambda s: jsr(s['wide_sxo']) + branch(0x90, 0xA9F5, 0xAA05)),
    ((3, 0xAA2C), 'a9 fc 18 65 02', lambda s: jsr(s['wide_sxm4'])),
    ((3, 0xA919), 'a6 05 ca 10 de', lambda s: jsr(s['wide_spics'])),
    # The enemies' loop ($D224): the handler, the collisions' test.
    (0xD230, '20 4c d2', lambda s: jsr(s['wide_run'])),
    (0xD233, 'bd 14 03', lambda s: jsr(s['wide_coll'])),
    (0xD526, '9d 5e 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xD541, '9d 5e 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xD57A, '9d 5e 03 c9 08', lambda s: jsr(s['wide_xband'])),
    (0xDC60, 'a9 01 9d 2a 04', lambda s: jsr(s['wide_alloc'])),
    (0xDC48, 'a2 10 bd', lambda s: jmp(s['wide_find'])),
    (0xE59B, '4c b8 db', lambda s: jmp(s['wide_list'])),
    (0xDA0A, 'a9 f0 9d 5e 03', lambda s: jsr(s['wide_emit'])),
    (0xC71C, 'b5 90 29 0f', lambda s: jsr(s['wide_shot_init'])),
    (0xC7E8, '7d 4f 03 9d 4f 03 c9 f8', lambda s: jsr(s['wide_shot'])),
    (0xC804, 'bc 2a 03 bd 4f 03', lambda s: jsr(s['wide_shot_map'])),
    (0xCFAC, 'b5 d6 f0 2d', lambda s: jsr(s['wide_shotgate'])),
    (0xD238, '20 de ce', lambda s: jsr(s['wide_touch'])),
    (0xD245, '20 33 d0', lambda s: jsr(s['wide_missiles'])),
    (0xC6DA, '9d a8 03', lambda s: jsr(s['wide_minit'])),
    (0xCC45, 'a9 00 9d b2 03', lambda s: jsr(s['wide_mgone'])),
    (0xCA15, 'bd a8 03 99 4a 03', lambda s: jsr(s['wide_mdraw'])),
    (0xCBD8, 'bd a8 03 e5 42 9d a8 03', lambda s: jsr(s['wide_mscroll'])),
    (0xCC38, 'bd a8 03 7d 94 03 9d a8 03 c9 08', lambda s: jsr(s['wide_mmove'])),
    (0xCADD, '20 7f e1', lambda s: jsr(s['wide_mterrain'])),
    (0xCBCA, '20 7f e1', lambda s: jsr(s['wide_mterrain'])),
    (0xD049, 'b9 a8 03 e5 09', lambda s: jsr(s['wide_mhit'])),
]
SAL_CHECKS = [(0xE612, 0x0C), (0xE765, 0x03), (0xF0AC, 0x03), (0xD47C, 0x08), (0xDC6C, 0x08),
              (0xDC65, 0x06), (0xD8A3, 0x08), ((3, 0xA92E), 0x08), (0xD24C, 0x08),
              (0xDBB8, 0x08), (0xC065, 0x0C), (0xC83D, 0x05), (0xCFDD, 0x04), (0xCEDE, 0x04),
              (0xD033, 0x04), (0xCC56, 0x04), (0xD9D3, 0x08), (0xD4BD, 0x18), (0xE66E, 0x0A),
              (0xC035, 0x18), (0xE590, 0x06), (0xE60A, 0x08), (0xE17F, 0x42), (0xC7F2, 0x05),
              (0xDD86, 0x30), (0xE01B, 0x24), (0xE0FA, 0x2A), (0xE157, 0x0C), (0xE17B, 0x04),
              ((3, 0xA8FE), 0x0F), (0xE704, 0x18)]
SAL_AIDS = [
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE6C0, '20 65 e7', lambda s: jsr(s['wide_clock'])),
    ]),
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE6DB, '20 ac f0', lambda s: jsr(s['wide_smooth'])),
    ]),
    ('invincible', 'Invincible (enemies and walls harmless)', 'Invincible (ennemis et murs inoffensifs)', [
        (0xCF27, 'b5 74', 'a9 01'),
        (0xC195, 'd0 01', 'd0 00'),
    ]),
    ('level_select', 'Level select (pause, then Select: next stage)',
     'Choix du niveau (pause, puis Select : niveau suivant)', [
        (0xF82A, '20 56 cc', lambda s: jsr(s['wide_level'])),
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


def place(address):
    """A place of the USA build, in the build being made."""
    return PLACES.get(address, address)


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
    if DEFINE:
        extra.append(DEFINE)
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(BYTES.get(address, original))
        address = place(address)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    # The core: the reset vector alone (its path ends on the game's own cycle) and the checks.
    # Every other hook is the margin enemies' component's: with it off (and every aid off) the
    # pack costs the game no cycle, its RAM the original's byte for byte.
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(place(address)), length)
    margin = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    for address, original, new in HOOKS:
        hook(core if address == 0xFFFC else margin, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks) + len(margin.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global NAME, REGION, DEFINE, PLACES, BYTES
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Life Force'
    NAME, REGION, DEFINE, PLACES, BYTES = BUILDS[crc]
    if DEFINE == 'SALAMANDER':
        global HOOKS, CHECKS, AIDS, MAPPERS
        HOOKS, CHECKS, AIDS, MAPPERS = SAL_HOOKS, SAL_CHECKS, SAL_AIDS, (73,)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
