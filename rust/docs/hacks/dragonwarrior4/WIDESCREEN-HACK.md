# Dragon Warrior IV (USA): the widescreen hack

This document describes completely the modification of *Dragon Warrior IV (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `dragonwarrior4wide/disasm` (`SOURCE.txt`): TheAnsarya's, a linear
disassembly of the 32 PRG banks with each byte's address, whose notes are mostly speculative; every
fact below was read from the ROM's code (listed with the probe kit's `dis6502.py`) and checked at
run time with the probe (`probes/`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Dragon Warrior IV (USA)*, MMC1 (SUROM), 512 KiB PRG, CHR-RAM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `506E259D` |
| Pack | `dragonwarrior4-widescreen.zxpk` (format 2, NTSC, MMC1); the Japanese builds' `dragonquest4-japan-widescreen.zxpk` (section 6) |
| Changes | new code in the zone fantÃ´me (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both fixed banks (15 and 31) and in bank 16; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **MMC1 SUROM**: 16 KiB banks at `$8000`, two halves of 256 KiB chosen by the CHR register's bit
  4 (`$0501` bit 4, written by the bank switch `$FF91`, the bank in `$0507`). Each half's last
  bank is fixed at `$C000`: bank 15 while the field runs, bank 31 for the battles and the texts.
  `$C03D`-`$E54B` is the same code in both; the hooks there go in both.
- **The NMI** jumps through RAM (`$0502`: `JMP $C15A`). It does the PPU's work only when it
  interrupted the main loop's wait (`$FF77`-`$FF80`: `NOP / NOP / INC $12 / CMP $050C / BEQ`,
  the wait for `$050C`, the NMI's counter); after its bank restore (`$C1B0`) it has seven `NOP`s
  (`$C1B6`-`$C1BC`). The wait's `INC $12` stirs the game's random numbers (`$C891`, `$12`/`$13`
  and `$050D`) with the CPU's spare time.
- **The field's frame** (`$C9ED`, from the loop `$C97D`): the buttons (`$CB98`; `$14` held, A bit
  0 to Right bit 7), the step (`$CA21`), the object pass (`$E06E`), the step's end (`$CE09`), then
  the wait (`$CA08`: `LDX $052F / JSR $C90C`), then a wait while Select is held (`$CA17`).
- **The camera and the scroll.** The party is drawn at the screen's block 8 across and 7 down.
  Its block: `$42`/`$43` on the overworld, `$44`/`$45` in a town (`$41` bit 7: a town); a step
  moves it at once and `$3E` counts the pixels left, in the direction `$3D` (0 up, 1 right, 2
  down, 3 left). The object pass keeps the camera as blocks and 256ths (`$EC:$EA` across,
  `$ED:$EB` down). The NMI writes `$0508` (and `$0505` bit 0, the nametable) and `$0509` to the
  PPU (`$C2EA`); vertical mirroring, a plane of two nametables side by side, 30 rows down.
- **The map** (`$F147` gives a block's tile number):
  - a town, a castle, a cave: decoded in PRG-RAM at `$7800`, `$3F` blocks across and `$40` down,
    a byte a block, its tile (bits 0-4) and its roof (bits 5-7) (`$D3E6`). Outside the map, the
    border tile `$0520`, or `$058C` on a checker pattern while `$0550` bit 7 is set (`$D459`). A
    block under another roof than the party's (`$46`) is drawn as the roof (tile `$20`) while the
    party is outside, black (`$21`) while it is under a roof (`$D4F3`), but for the border tile
    while `$07BA` is 4;
  - the overworld (`$D251`, bank `$0B`): world `$65`'s rows, from pointers at `$8000 + 2 * world`,
    4 bytes a row (the row's runs, and where to start for columns `$40` and `$C0` up); a run byte
    is a kind (bits 5-7) and a count less one (bits 0-4), `$E0`-`$E7` a run of kind 7, `$E8`-`$FF`
    one block of tile `$08`-`$1F` (`$D333`); a block whose x or y less 3 is past the world's width
    or height (`$D2E3`, `$D2E6`) is water (0). Water takes its shore from its four neighbours
    (`$D4B5`: tile `$20` plus a bit for each of the left, lower, right and upper neighbours that is
    not 0, `$16` nor `$0A`); block `$C2`, `$2E` is kind 2 once `$62A1` bit 7 is set (`$D523`). In
    world 3, kind 1 is tile `$18`, or `$19` at random (`$D490`).
  - a tile's four CHR tiles are at `$7600 + 4 * tile` in PRG-RAM, its palette at `$76C0 + tile`.
- **The people.** The objects are tables of `$20` slots in PRG-RAM (`$6F60 + $20 k`): slot 0 the
  party, then its followers, then the map's people, the list ending with `$FF` at `$7020`. All are
  made when the map is entered: walking all over Burland's town for 2400 frames, the 19 slots and
  their pictures (`$6FE0`) did not change. The object pass (`$E06E`) moves every person each frame
  wherever it is (`$E2EE`) and draws it (`$E169`): hidden under another roof than the party's, or
  outside the screen's rows; then its column (`$E1D3`): its x on the screen is
  `($6FA0:$7100 - $EC:$EA) / 16` (block and 256ths), drawn whole for 0-247, its left half for
  248-255 (`$E26C`), its right half for -8 to -1 (`$E1E6`), hidden otherwise (`$E1A5`). A person
  shown takes one of 15 sprite slots of four sprites (`$E45C`, the masks `$61`/`$62`), the OAM
  place of a slot following the page's rotation (`$C78C`, `$0513`); its picture is 8 bytes at
  `$7200 + 64 * ($6FE0 & $0F) + 16 * ($7000 & 3)` (`$E368`: tile, attribute for the top left, top
  right, bottom left, bottom right sprites). After each NMI the wait swaps sprite groups (`$C91F`).
- **The battles** are random, on their own screen. Hit points: a party member's record is 30
  bytes from `$6001` (hit points at `+1`, `+2`; the companions' from `$610F`, 6 bytes); the battle
  scripts change them through the stat operations of bank 16 (`$8460`: the subtraction of `$76-`
  from `$72-`, `$6E0D` bytes, into `($79),$6E0E`; a borrow writes 0).
- **The towns' places on the overworld**: the entrance table (bank 14 `$BE0D`, 3 bytes: map,
  x, y). A town's exit (`$CE41`: `JSR $CF8D`, the far call `BRK $02 $EF`, bank 30 `$9155`) sees
  the party past the edge of the town's map (`$44` past `$3F`) and goes to the overworld at the
  town's place of map `$63` (submap `$64` 0: a map inside a town goes to the town instead); the
  exit of Santeem marks it left (`$6281` bit 5, `$919A`).

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/dragonwarrior4.rs`) gives every tile of the margins from
  the game's map, as `$F147` and the drawing do: the town's bytes in PRG-RAM with their roofs and
  border, the overworld's runs with their shores, the story block, the tile tables in PRG-RAM. A
  row is placed from the party's block and the step against its direction, snapped to the row's
  own scroll within a block (the game draws its blocks anywhere on the plane, a whole block from
  the map's), and checked against the centre: a row of which fewer than 6 of its 32 columns show
  the map (the title, the name screen, the battles) keeps empty margins. The game's windows sit
  over the centre only; the margins show the map under them. World 3's random tile `$19` is drawn
  as `$18` (the game does not keep which one it drew).
- **The frame's settings** (`wide_nmi`, `$C1B6` in place of three of the NMI's `NOP`s, banks 15
  and 31): the margin asked for (the host's, whole tiles, up to 248), the people's margin (below),
  the second sprite page's mode (`$5007` bit 2, once the page is cleared), and the CPU time:
  without `no_slowdown`, 64 lines while the people are drawn (below), 0 otherwise.
- **The people in the margins** (`margin_enemies`, labelled "People in the margins": the maps'
  only moving things are their people, the fights are random and on their own screen). The game's
  sprites, slots and logic stay the original's: a person's halves that the game leaves out past
  the screen's edges and that are in a margin are drawn on the extension's second sprite page
  (`$3300`, 64 sprites, their x's high bytes at `$3400 + 4 n`), latched with the frame's OAM DMA.
  - `wide_pass` (`$E06E`, in place of `JSR $E147`, the object pass's first call): the last pass's
    sprites of the page hidden (y 247), the page started again;
  - `wide_person` (`$E1D3`, in place of `LDA $7100,X / SEC / SBC $EA`, reached once the person's
    roof and row passed the game's tests): its x on 16 bits from the same subtraction as the game's
    (`$6FA0:$7100 - $EC:$EA`, the block offset signed), its y as the game's (`$E222`: `$E1:$E0 / 16
    - $07BC`), its picture as `$E368` reads it; each half (8 pixels) whose high byte is not 0 (the
    game draws those of high byte 0) and that is in a margin of M (left from `256 - M - 7`, right
    below `M`) gives two sprites. A, the carry, X and Y are the game's after it.
  - `wide_nmi` hides the page when two NMIs went by without an object pass (a battle, a change of
    map), and keeps it through a menu (the people stay where they are).

  A person crossing the screen's edge is drawn by the game on its side and by the page on the
  other, from the same x. The 8-sprites-per-line limit now counts the margins' people too.
- **No slowdown** (component `no_slowdown`): `wide_clock` (`$C1B9`, in place of the NMI's next
  three `NOP`s, banks 15 and 31), after the frame's settings: the overclock 255. Zaxnes ends it at
  the game's wait (`idle_loop` `$FF77`-`$FF7F`).
- **Smooth scrolling** (component `smooth_scroll`): `wide_smooth` at the field's wait (`$CA08`, in
  place of `LDX $052F`, banks 15 and 31), the frame's work done: the object pass's camera
  (`$EC:$EA`, `$ED:$EB`), x and y in pixels with their fractions (`$EA << 4`, `$EB << 4`), status
  `$0F`. Only the field reports; the battles, menus and transitions report nothing.
- **Invincible** (component `invincible`): `wide_hp` at the stat subtraction (bank 16 `$8460`, in
  place of `LDY $6E0E`): a subtraction into a party member's hit points (`$6002 + 30 n`, n 0-7,
  and the companions' `$6110`, `$6116`) ends as the game's own subtraction without a borrow does
  (`$8483`: the operand copied into the accumulator, the carry set, Y past the field), the hit
  points not written. The messages still say the damage.
- **Level select** (component `level_select`): `wide_level` at the field's wait for Select's
  release (`$CA1A`, in place of `LDA $14 / AND #$04`, banks 15 and 31). Select newly pressed while
  the party stands (`$3E` 0) takes it to the overworld at the next of 20 towns (Burland, Izmit,
  Santeem, Surene, Frenor, Tempe, Lakanaba, Endor, Bonmalmo, Branca, Monbaraba, Kievs, Haville,
  Aneaux, Mintos, Soretta, Keeleon, Riverton, Gardenbur, Rosaville): the town's map number in
  `$63`, its own map (`$64` 0), world 0 (`$65`), the party past its map's right edge (`$44` =
  `$3F`), then the game's own exit (`$CF8D`, then `$CEA9` and `$C010` as at `$CE4A`), which puts
  the party on the town's place from the game's entrance table. Santeem's left-the-castle flag
  (`$6281`) is kept as it was. The story's flags are not changed: a town reached early is as the
  game has it then, and the chapters' own limits (the party, the wagon) are the game's.
- **Not here, for this game** (with the code that says so):
  - asleep people and their tint (A3): the hack makes nothing ahead; every person is made when
    the map is entered (the 19 slots of Burland's town, the same over 2400 frames walked) and the
    game moves each one wherever it is each frame (`$E2EE` in the pass, on or off the screen);
  - the player's attacks limited to 4:3 (A4): there are none on the map; the fights are on their
    own screen;
  - edge spawns (A5): no generators; the people come from the map's list, the fights at random;
  - the reserve and slotless sleepers (A6): every person has its object slot from the map's
    start, and the margins' people take none of the game's 15 sprite slots (they are drawn on the
    extension's second page), so the people of the 4:3 screen keep all of them.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the people of the towns, castles and caves drawn in the margins |
| `invincible` | 1 | off | no hit points lost: the stat subtraction leaves the party's hit points |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the object pass's camera, x and y with fractions, reported at the field's wait |
| `level_select` | 4 | off | in the field, Select: the overworld at the next of 20 towns |

With a margin of 0, or `margin_enemies` off, the game is the original: the people's drawing is
the game's, the second page stays empty.

## 5. Checks

- **The decoder's model** against the nametables (a Python copy of it, `probes/model.py`, then
  the Rust decoder's own count of matching columns): the overworld walked from Burland right,
  down, left and up, 960 of 960 tiles on each frame, and 3590 of 3600 rows with all 32 columns
  matching over 120 frames of walking (the 10 others the half row at the screen's bottom the game
  draws next); Burland castle's throne room and Burland's town, 960 of 960 but the status window's
  64 tiles; the attributes 240 of 240 blocks. Pictures at margin 128: the margins go on from the
  centre (forests, hills, mountains, shores; the castle's walls and roofs; the border outside the
  maps), the menus and windows over the centre only.
- **The people** (M = 128): two people put by the probe at blocks 16 and -2 of the screen (`POKE`
  of `$6F66`/`$6FA6` and `$6F67`/`$6FA7`) drawn at x 256 (high byte 1) and x -32 (high byte
  `$FF`), on the party's row; in the castle and the town, people seen in both margins, entering
  and leaving them while walking; a menu opened keeps them. The centre with the people on and off
  (`no_slowdown` on both, so the same overclock) the same, pixel for pixel, over the first 200
  frames walking; afterwards a person moves otherwise, its move picked by the random numbers the
  wait stirs with the CPU's spare time (D11).
- **Parity** (margin 0, every option off, against the ROM without the pack, 150 frames on the
  overworld from the same state): RAM and PRG-RAM the same but `$12`/`$13` (the random numbers,
  stirred by the wait's `INC $12` with the CPU's spare time, which the hack's NMI code shortens)
  and `$0516` (the day counter's random step, `$CDE5`, from `$12`). Over long runs the people's
  moves and the fights follow those numbers.
- **Lag**: walking 2400 frames in Burland's town at margins 128 and 248 with the people on and
  `no_slowdown` off, with 0, 32 and 64 hack lines: the same frames without a field frame each time
  (the field's own waits), none added by the people's drawing; its cost, about 300 cycles a
  person in view, is under 64 lines for 20 people.
- **Smooth scrolling**: on the overworld walking right then left, the camera reported against the
  PPU's playfield on each of the 16 frames it moved, a constant offset (+64: the camera counts in
  world pixels, the plane wraps at 512); walking down, the reported y moved with `$0509` on each
  frame.
- **Invincible**: from a battle a frame before a beetle's hit, the hit point at `$60B6` going 27
  to 25 without the option, kept at 27 with it.
- **Level select**: Select in Burland's throne room: the overworld at Burland (`$A4`, `$2E`), then
  Izmit (`$9A`, `$16`), Santeem (`$27`, `$49`), Surene (`$22`, `$49`), Frenor (`$60`, `$28`), each
  picture the overworld by that town; `$6281` unchanged.
- **Not checked**: the poison and the hurting floors (no way to reach them was found in the probe
  runs; a status set by hand did not hurt while walking); the chapters with the wagon after a warp;
  worlds 1-3 of the overworld and the dark caves in pictures.
## 6. Other builds

*Dragon Quest IV - Michibikareshi Monotachi (Japan)* and its Rev 1 (data CRCs `2DD71ACB`,
`0794F2A5`, NTSC) have the same engine, moved in places (`probes/jpscan.py`, `probes/jp2.py`):

- the same places: the NMI's free bytes (`$C1B6`), the field's wait (`$CA08`), Select's wait
  (`$CA1A`), the stat subtraction (bank 16 `$8460`), the town's exit's far routine (bank 30
  `$9155`), the RAM and PRG-RAM the hack and the decoder read;
- moved (`JAPAN_PLACES` in `tools/build.py`, `-D JAPAN` in `src/wide.s`): the object pass
  (`$E08B`, its first call `$E164`), a person's column (`$E1F0`) and the pictures' table address
  (`$E3FD`), $1D bytes on; the town's exit (`$CE34`: `JSR $CF80`, then `$CE9C`), $0D bytes back;
- the map code ($0D bytes back: the worlds' widths at `$D2D6`) and the entrance table (bank 14
  `$BE6C`, the same records): the decoder `DRAGON_QUEST_4_JAPAN`, registered by both CRCs.

Both revisions give the same pack, `dragonquest4-japan-widescreen.zxpk`, every part found
(`PACKDBG`). Run from power-on through the Japanese name entry into Burland's throne room: the
margins and the people in them, then the level select to Izmit and Santeem with the overworld's
margins (Rev 0), and to Izmit (Rev 1). Not run there: invincible (its bytes are the USA's at the
same place), smooth scrolling (the same code at the same place).

### A. `src/wide.s`

```asm
; Dragon Warrior IV (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the game's RAM and PRG-RAM, the extension's RAM). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dragonwarrior4.rs) builds the blocks around the screen from
; the game's own map data (the town decoded in PRG-RAM, the overworld's runs in bank $0B).
;
; The people of the maps (the game's NPCs, slots 1-$1D of its object tables at $6F60 + $20 k in
; PRG-RAM: the fights are random and on their own screen) move wherever they are (the field's
; object pass, $E06E, each frame); the pass draws those on the screen through sprite slots it
; lends and takes back (bank 15 $E169: the roof, the row, the column; $E1A5 hides one past the
; screen). Here (margin_enemies) the halves of a person past the screen's edges that are in a
; margin are drawn there on the extension's second sprite page ($3300, 64 sprites, their high
; bytes at $3400 + 4 n), from the person's own place and picture, so that the game's sprites,
; slots and logic stay the original's.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_MODE       = EXT + $007    ; bit 2: the second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies (the people)
OPT_NO_SLOWDOWN = $04           ; no_slowdown
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites, OAM format
PAGE2_HI        = EXT + $400    ; + 4 n: the high byte of the x of its sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up, clear of the second page and of the report).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the people's margin (0: the game's screen alone)
WV_LV           = EXT + $202    ; a sprite in the left margin shows from this x low byte up
WV_N            = EXT + $203    ; the second page's sprites made this pass
WV_OLD          = EXT + $204    ; and the last pass's
WV_AGE          = EXT + $205    ; frames since the last pass (the page hidden after 2)
WV_INIT         = EXT + $206    ; $A5 once the second page is cleared
WV_PAD          = EXT + $207    ; the buttons of the last frame (the level select)
WV_TOWN         = EXT + $208    ; the level select's place
WV_XL           = EXT + $209    ; the person's x on 16 bits (pixels)
WV_XH           = EXT + $20A
WV_Y            = EXT + $20B    ; the person's top sprite's y
WV_PTR          = $3210         ; (the picture's pointer is kept in the game's $00/$01 meanwhile)
WV_T0           = EXT + $211
WV_T1           = EXT + $212
WV_HX           = EXT + $213    ; the half being placed: its x
WV_HH           = EXT + $214    ; and its high byte
WV_S0           = EXT + $215    ; the game's $00/$01, kept
WV_S1           = EXT + $216

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 64            ; the CPU time the people's drawing takes, without no_slowdown
.endif

; The game.
NPC_SUB_X       = $7100         ; a person's x within its block (256ths), ,X
NPC_BLOCK_X     = $6FA0         ; its block across
NPC_PICTURE     = $6FE0         ; bits 0-3: its picture set
NPC_STATE       = $7000         ; bits 0-1: its facing
PICTURES        = $7200         ; the pictures: 64 bytes a set, 16 a facing (tile, attribute x 4)
CAMERA_SUB_X    = $EA           ; the camera's sub-block across ($EC its block), down $EB, $ED
CAMERA_X        = $EC
CAMERA_SUB_Y    = $EB
CAMERA_Y        = $ED
NPC_SUB_Y_REL   = $E0           ; the person's place down against the camera (sub-block, block)
NPC_Y_REL       = $E1
SPRITE_Y_ADJUST = $07BC
.ifdef JAPAN                    ; Dragon Quest IV (Japan), both revisions: these moved
OBJECT_PASS     = $E164
TO_OVERWORLD    = $CF80
STEP_END        = $CE9C
.else
OBJECT_PASS     = $E147         ; the hero's sprites, the field's object pass's first call
TO_OVERWORLD    = $CF8D         ; the far call (BRK $02 $EF) a town's exit makes
STEP_END        = $CEA9         ; the exit's next calls, as at $CE4A
.endif
JOYPAD          = $14           ; the buttons held (A bit 0 ... Right bit 7)
IN_SELECT       = $04
STEP_LEFT       = $3E           ; the pixels of the step still to go
WORLD_X         = $42           ; the overworld block of the party
WORLD_Y         = $43
WORLD           = $65
SUBMAP          = $64
MAP_NUMBER      = $63           ; the town (its submap $64)
STORY_SANTEEM   = $6281           ; the map inside a town's ($63 the town's)
TOWN_X          = $44           ; the party's block in a town
TOWN_WIDTH      = $3F
STEP_DONE       = $C010
WAIT_COUNT      = $052F         ; the field's frames to wait
STAT_LEN        = $6E0D         ; the stat operation's length and field
STAT_FIELD      = $6E0E
STAT_PTR        = $79           ; the record it works on
STAT_A          = $71           ; its accumulator ($72-), operand ($76-)

.segment "CODE"
.org $2000

; The NMI's free bytes after its bank restore ($C1B6, in place of NOP NOP NOP, banks 15 and 31):
; the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    ; The people's margin (margin_enemies).
    LDY      #$00
    LDA      WV_M
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDY      WV_M
:   STY      WV_MO
    TYA                             ; a sprite of the left margin: from x 256 - M - 7 (low byte)
    CLC
    ADC      #$07
    BCC      :+
    LDA      #$FF
:   EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LV
    ; The second page: on once it is cleared; hidden when the field's pass stopped (a menu
    ; keeps it, a battle or a change of map does not run the pass: after 2 frames).
    LDA      WV_INIT
    CMP      #$A5
    BNE      @mode
    LDA      WV_AGE
    CMP      #$02
    BCC      @young
    LDA      WV_OLD
    ORA      WV_N
    BEQ      @mode
    JSR      page2_hide
    LDA      #$00
    STA      WV_OLD
    STA      WV_N
    BEQ      @mode
@young:
    INC      WV_AGE
@mode:
    LDA      #$00
    LDX      WV_INIT
    CPX      #$A5
    BNE      :+
    LDA      #$04
:   STA      WIDE_MODE
    ; Without no_slowdown (its own 255): the lines that pay for the people's drawing (Zaxnes ends
    ; them at the game's wait, $FF77).
    LDA      #$00
    LDX      WV_MO
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
    RTS

; No slowdown (the component no_slowdown): the NMI's next free bytes ($C1B9, in place of NOP NOP
; NOP, banks 15 and 31), after the frame's settings: nearly a frame more of CPU time.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    RTS

; The second page's sprites of the last pass hidden (y 247, as the game hides its own).
page2_hide:
    LDA      WV_OLD
    CMP      WV_N
    BCS      :+
    LDA      WV_N
:   ASL
    ASL
    BEQ      @done
    TAX
    LDA      #$F7
@hide:
    DEX
    DEX
    DEX
    DEX
    STA      PAGE2,X
    BNE      @hide
@done:
    RTS

; The field's object pass ($E06E, in place of JSR $E147): the second page starts again; the last
; pass's sprites hidden (the ones this pass makes are drawn again).
wide_pass:
    LDA      WV_INIT
    CMP      #$A5
    BNE      :+
    TXA
    PHA
    JSR      page2_hide
    PLA
    TAX
:   LDA      WV_N
    STA      WV_OLD
    LDA      #$00
    STA      WV_N
    STA      WV_AGE
    JMP      OBJECT_PASS

; The second page cleared once (y 247 everywhere, x high bytes 0), then on.
page2_init:
    LDX      #$00
@clear:
    LDA      #$F7
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    INX
    BNE      @clear
    LDA      #$A5
    STA      WV_INIT
    RTS

; A person's column ($E1D3, in place of LDA $7100,X / SEC / SBC $EA, after the game's tests of its
; roof and row passed): its halves the game leaves out past the screen that are in a margin drawn
; on the second page. A, the carry: the game's; X (the person), Y kept.
wide_person:
    LDA      WV_MO
    BNE      :+
    JMP      @game
:   TYA
    PHA
    TXA
    PHA
    ; x on 16 bits: (block:sub - the camera's) / 16, the block offset signed.
    LDA      NPC_SUB_X,X
    SEC
    SBC      CAMERA_SUB_X
    STA      WV_T0
    LDA      NPC_BLOCK_X,X
    SBC      CAMERA_X
    STA      WV_T1
    LSR      WV_T0
    LSR      WV_T0
    LSR      WV_T0
    LSR      WV_T0
    ASL
    ASL
    ASL
    ASL
    ORA      WV_T0
    STA      WV_XL
    LDA      WV_T1
    LSR
    LSR
    LSR
    LSR
    BIT      WV_T1
    BPL      :+
    ORA      #$F0
:   STA      WV_XH
    ; Its top sprite's y, as the game's ($E222).
    LDA      NPC_Y_REL
    STA      WV_T1
    LDA      NPC_SUB_Y_REL
    LSR      WV_T1
    ROR
    LSR      WV_T1
    ROR
    LSR      WV_T1
    ROR
    LSR      WV_T1
    ROR
    SEC
    SBC      SPRITE_Y_ADJUST
    STA      WV_Y
    ; Its picture (the game's $E368): set * 64 + facing * 16 into $7200.
    LDA      $00
    STA      WV_S0
    LDA      $01
    STA      WV_S1
    LDA      #$00
    STA      $00
    LDA      NPC_PICTURE,X
    AND      #$0F
    LSR
    ROR      $00
    LSR
    ROR      $00
    CLC
    ADC      #>PICTURES
    STA      $01
    LDA      NPC_STATE,X
    AND      #$03
    ASL
    ASL
    ASL
    ASL
    ORA      $00
    STA      $00
    ; The left half (tiles 0 and 2 of the picture), then the right one (1 and 3) 8 pixels on.
    LDA      WV_XL
    STA      WV_HX
    LDA      WV_XH
    STA      WV_HH
    LDY      #$00
    JSR      half
    LDA      WV_XL
    CLC
    ADC      #$08
    STA      WV_HX
    LDA      WV_XH
    ADC      #$00
    STA      WV_HH
    LDY      #$02
    JSR      half
    LDA      WV_S0
    STA      $00
    LDA      WV_S1
    STA      $01
    PLA
    TAX
    PLA
    TAY
@game:
    LDA      NPC_SUB_X,X
    SEC
    SBC      CAMERA_SUB_X
    RTS

; A half of the person at x WV_HX:WV_HH (Y: its top tile's offset in the picture, the bottom one
; 4 on): drawn on the second page when it is in a margin (the game draws it when its high byte
; is 0).
half:
    LDA      WV_HH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @done
    LDA      WV_HX                  ; the left margin: from 256 - M - 7
    CMP      WV_LV
    BCS      @drawn
@done:
    RTS
@right:
    LDA      WV_HX                  ; the right margin: below M
    CMP      WV_MO
    BCS      @done
@drawn:
    LDA      WV_INIT
    CMP      #$A5
    BEQ      :+
    TYA
    PHA
    JSR      page2_init
    PLA
    TAY
:   LDA      WV_Y
    JSR      sprite
    INY
    INY
    INY
    INY
    LDA      WV_Y
    CLC
    ADC      #$08
    JMP      sprite

; A sprite of the second page at y A, x WV_HX:WV_HH, tile and attribute ($00),Y and ($00),Y+1.
sprite:
    LDX      WV_N
    CPX      #64
    BCS      @full
    STA      WV_T0
    TXA
    ASL
    ASL
    TAX
    LDA      WV_T0
    STA      PAGE2,X
    LDA      ($00),Y
    STA      PAGE2 + 1,X
    INY
    LDA      ($00),Y
    DEY
    STA      PAGE2 + 2,X
    LDA      WV_HX
    STA      PAGE2 + 3,X
    LDA      WV_HH
    STA      PAGE2_HI,X
    INC      WV_N
@full:
    RTS

; Smooth scrolling (the component smooth_scroll): the field's wait ($CA08, in place of
; LDX $052F, banks 15 and 31), the frame's work done: the camera of the next picture (the object
; pass's, $EC:$EA across and $ED:$EB down, blocks and 256ths), in pixels and their fraction.
wide_smooth:
    LDA      CAMERA_SUB_X
    LSR
    LSR
    LSR
    LSR
    STA      WV_T0
    LDA      CAMERA_X
    ASL
    ASL
    ASL
    ASL
    ORA      WV_T0
    STA      REPORT + 1
    LDA      CAMERA_X
    LSR
    LSR
    LSR
    LSR
    STA      REPORT + 2
    LDA      CAMERA_SUB_X
    ASL
    ASL
    ASL
    ASL
    STA      REPORT + 3
    LDA      CAMERA_SUB_Y
    LSR
    LSR
    LSR
    LSR
    STA      WV_T0
    LDA      CAMERA_Y
    ASL
    ASL
    ASL
    ASL
    ORA      WV_T0
    STA      REPORT + 4
    LDA      CAMERA_Y
    LSR
    LSR
    LSR
    LSR
    STA      REPORT + 5
    LDA      CAMERA_SUB_Y
    ASL
    ASL
    ASL
    ASL
    STA      REPORT + 6
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
    LDX      WAIT_COUNT
    RTS

; Invincible (the component invincible): the stat operations' subtraction (bank 16 $8460, in
; place of LDY $6E0E): one that would take from a party member's hit points ($6002 + 30 n, the
; companions' $6110 and $6116) ends as the game's own subtraction without a borrow does, the
; hit points not written.
wide_hp:
    LDA      STAT_PTR
    CLC
    ADC      STAT_FIELD
    TAX
    LDA      STAT_PTR + 1
    ADC      #$00
    CMP      #$60
    BEQ      @page60
    CMP      #$61
    BNE      @game
    CPX      #$10
    BEQ      @kept
    CPX      #$16
    BEQ      @kept
@game:
    LDY      STAT_FIELD
    RTS
@page60:
    CPX      #$02
    BEQ      @kept
    CPX      #$20
    BEQ      @kept
    CPX      #$3E
    BEQ      @kept
    CPX      #$5C
    BEQ      @kept
    CPX      #$7A
    BEQ      @kept
    CPX      #$98
    BEQ      @kept
    CPX      #$B6
    BEQ      @kept
    CPX      #$D4
    BEQ      @kept
    BNE      @game
@kept:
    PLA                             ; out of the subtraction, to its caller ($8460 is jumped to)
    PLA
    LDA      STAT_FIELD             ; Y as after the game's loop
    CLC
    ADC      STAT_LEN
    TAY
    LDX      STAT_LEN               ; the game's ending without a borrow ($8483)
@copy:
    LDA      STAT_A + 4,X
    STA      STAT_A,X
    DEX
    BNE      @copy
    SEC
    RTS

; Level select (the component level_select): the field's wait for Select's release (CA1A, in
; place of LDA $14 / AND #$04, banks 15 and 31). Select newly pressed while the party stands
; takes it to the overworld at the next town: the party past the edge of that town's own map,
; the way a town's exit goes there ($CE41-$CE4D, bank 30 $9155).
wide_level:
    LDA      JOYPAD
    TAY
    EOR      WV_PAD
    STY      WV_PAD
    AND      JOYPAD
    AND      #IN_SELECT
    BEQ      @done
    LDA      STEP_LEFT
    BNE      @done
    LDX      WV_TOWN
    INX
    CPX      #20
    BCC      :+
    LDX      #$00
:   STX      WV_TOWN
    JSR      town
    STA      MAP_NUMBER             ; the town left: the overworld at its place
    LDA      #$00
    STA      WORLD
    STA      SUBMAP                 ; a town's own map, not one inside it: its exit is the overworld
    LDA      TOWN_WIDTH             ; the party past the map's right edge: the exit ($9155)
    STA      TOWN_X
    LDA      STORY_SANTEEM          ; (the exit of Santeem marks it left, $919A: kept as it was)
    PHA
    JSR      TO_OVERWORLD
    PLA
    STA      STORY_SANTEEM
    JSR      STEP_END
    JSR      STEP_DONE
@done:
    LDA      JOYPAD
    AND      #IN_SELECT
    RTS

; The towns' map numbers, by the chapters' order (X the town, 0-19; A out): the town's exit puts
; the party at its place on the overworld (the game's entrance table, bank 14 $BE0D: map, x, y).
; (Immediates: a table here would read the PPU.)
town:
    CPX      #0
    BNE      :+
    LDA      #$02                   ; Burland
    RTS
:   CPX      #1
    BNE      :+
    LDA      #$12                   ; Izmit
    RTS
:   CPX      #2
    BNE      :+
    LDA      #$01                   ; Santeem
    RTS
:   CPX      #3
    BNE      :+
    LDA      #$13                   ; Surene
    RTS
:   CPX      #4
    BNE      :+
    LDA      #$0F                   ; Frenor
    RTS
:   CPX      #5
    BNE      :+
    LDA      #$0E                   ; Tempe
    RTS
:   CPX      #6
    BNE      :+
    LDA      #$16                   ; Lakanaba
    RTS
:   CPX      #7
    BNE      :+
    LDA      #$04                   ; Endor
    RTS
:   CPX      #8
    BNE      :+
    LDA      #$05                   ; Bonmalmo
    RTS
:   CPX      #9
    BNE      :+
    LDA      #$06                   ; Branca
    RTS
:   CPX      #10
    BNE      :+
    LDA      #$15                   ; Monbaraba
    RTS
:   CPX      #11
    BNE      :+
    LDA      #$17                   ; Kievs
    RTS
:   CPX      #12
    BNE      :+
    LDA      #$11                   ; Haville
    RTS
:   CPX      #13
    BNE      :+
    LDA      #$10                   ; Aneaux
    RTS
:   CPX      #14
    BNE      :+
    LDA      #$0D                   ; Mintos
    RTS
:   CPX      #15
    BNE      :+
    LDA      #$07                   ; Soretta
    RTS
:   CPX      #16
    BNE      :+
    LDA      #$00                   ; Keeleon
    RTS
:   CPX      #17
    BNE      :+
    LDA      #$0B                   ; Riverton
    RTS
:   CPX      #18
    BNE      :+
    LDA      #$08                   ; Gardenbur
    RTS
:   LDA      #$1B                   ; Rosaville
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Dragon Warrior IV (USA) widescreen hack pack.

Usage: python -I tools/build.py <Dragon Warrior IV (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 SUROM (512 KiB of PRG in 32 banks of
16 KiB, two halves of 256 KiB, each with its last bank fixed at $C000: bank 15 while the field
runs, bank 31 for the battles and the texts; $C03D-$E54B is the same code in both), each hook a
16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes before it
applies them, with checks of the game's code the hack relies on. A hook of the shared part of the
fixed banks goes in both. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/dragonwarrior4.rs),
from the game's map data.
"""

NAME = 'Dragon Warrior IV (USA) widescreen'
SOURCE_CRC = 0x506E259D         # Dragon Warrior IV (USA), data without the header
# The places of the Japanese builds (Dragon Quest IV, both revisions) moved from the USA's: the
# object pass and the people's drawing $1D bytes on, the town's exit $0D bytes back (wide.s: -D
# JAPAN for the routines it calls).
JAPAN_PLACES = {0xE06E: 0xE08B, 0xE1D3: 0xE1F0, 0xE147: 0xE164, 0xE1D9: 0xE1F6, 0xE3E0: 0xE3FD,
                0xCF8D: 0xCF80, 0xCE41: 0xCE34}
# The builds: (name, region, places moved from the USA's, wide.s defines).
BUILDS = {
    0x506E259D: (NAME, 'ntsc', {}, ()),
    0x2DD71ACB: ('Dragon Quest IV (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',)),
    0x0794F2A5: ('Dragon Quest IV (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',)),
}
MOVED = {}                      # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 32
FIXED = (15, 31)                # the two fixed banks of the halves


def both(address):
    """A place of the fixed banks' shared code ($C03D-$E54B): in both halves' fixed banks, moved
    for the build being made."""
    assert 0xC03D <= address <= 0xE54B, hex(address)
    return [(bank, MOVED.get(address, address)) for bank in FIXED]


def layout():
    """The hooks, checks and aids of the build being made (MOVED set)."""
    return HOOKS(), CHECKS(), AIDS()


# The widescreen's patches: (place, the game's bytes, the new bytes); a place (bank, CPU address).
# The NMI's free bytes after its bank restore ($C1B6, three of its seven NOPs): the frame's
# settings. The people in the margins (margin_enemies, its bit read by the code): the field's
# object pass's first call, a person's column once its roof and row passed.
HOOKS = lambda: (
    [(place, 'ea ea ea', lambda s: jsr(s['wide_nmi'])) for place in both(0xC1B6)]
    + [(place, jsr(MOVED.get(0xE147, 0xE147)).hex(), lambda s: jsr(s['wide_pass']))
       for place in both(0xE06E)]
    + [(place, 'bd 00 71 38 e5 ea', lambda s: jsr(s['wide_person'])) for place in both(0xE1D3)]
)
# The game's code the hack relies on: (place, length): the NMI after its free bytes, the object
# pass's call and its column test after the hook, the people's pictures' table address, the
# town's exit the level select goes through, the stat subtraction around its hook.
CHECKS = lambda: (
    [(place, 0x03) for place in both(0xC1BD)]
    + [(place, 0x03) for place in both(0xE147)]
    + [(place, 0x14) for place in both(0xE1D9)]
    + [(place, 0x04) for place in both(0xE3E0)]
    + [(place, 0x04) for place in both(0xCF8D)]
    + [(place, 0x04) for place in both(0xCE41)]
    + [((16, 0x8463), 0x2D)]
)
# The aids: (component, label, label_fr, hooks).
AIDS = lambda: [
    # No slowdown: the NMI's next free bytes ($C1B9): the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements',
     [(place, 'ea ea ea', lambda s: jsr(s['wide_clock'])) for place in both(0xC1B9)]),
    # Smooth scrolling: the field's wait (LDX $052F before JSR $C90C), the frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)',
     [(place, 'ae 2f 05', lambda s: jsr(s['wide_smooth'])) for place in both(0xCA08)]),
    # Invincible: the stat operations' subtraction (bank 16 $8460, LDY $6E0E): none taken from a
    # party member's hit points.
    ('invincible', 'Invincible (no hit points lost)', 'Invincible (aucun point de vie perdu)', [
        ((16, 0x8460), 'ac 0e 6e', lambda s: jsr(s['wide_hp'])),
    ]),
    # Level select: the field's wait for Select's release (LDA $14 / AND #$04): Select there, the
    # overworld at the next town.
    ('level_select', 'Level select (in the field, Select: the next town on the overworld)',
     'Sélecteur de niveau (sur le terrain, Select : la ville suivante, carte du monde)',
     [(place, 'a5 14 29 04', lambda s: jsr(s['wide_level'])) for place in both(0xCA1A)]),
]

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, a hook's place (bank, CPU address)).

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


def offset_of(place):
    bank, address = place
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


def pack(data, out, name, region, defines=()):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    hooks, checks, aids = layout()
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*place, original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in checks:
        core.check(*place, length)
    for place, original, new in hooks:
        hook(core, place, original, new)
    for component, label, label_fr, places in aids:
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
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]} ({crc:08X})'
    name, region, moved, defines = BUILDS[crc]
    MOVED.clear()
    MOVED.update(moved)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], name, region, defines)
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
