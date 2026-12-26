# Dragon Warrior (USA): the widescreen hack

This document describes completely the modification of *Dragon Warrior (USA)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `dragonwarriorwide/disasm` (`SOURCE.txt`): nmikstas's, which
rebuilds the ROM's four PRG banks byte for byte and names its RAM, routines and data.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Dragon Warrior (USA)* (PRG0), MMC1, 64 KiB PRG, 16 KiB CHR-ROM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `3B3F88F0` |
| Pack | `dragonwarrior-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in the fixed bank (3, at `$C000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC1: 16 KiB banks at `$8000`, bank 3 fixed at `$C000`. The maps' data, the overworld's rows
  and the block tables are in bank 0; the blocks' tiles in the fixed bank (`GFXTilesTbl`, its
  address at `$F5B3`: 5 bytes a block, its four tiles and its palette).
- The screen is drawn block by block (16 x 16 pixels) around the player: the player at map
  block `CharXPos`, `CharYPos` (`$3A`, `$3B`), shown at nametable block `NTBlockX`, `NTBlockY`
  (`$4A`, `$4B`) of a plane of two nametables side by side, 32 blocks across and 15 down. As the
  player steps, the game scrolls one block and draws the new row or column; the rest of the plane
  holds what was drawn before.
- `GetBlockID` (bank 0 `$AC17`) gives the block at a map position:
  - the overworld (map 1, 120 x 120 blocks): each row a list of runs, a byte the kind (high
    nibble) and its count less one (low nibble), the rows at `WrldMapPtrTbl` (`$A653`); a kind
    becomes a block through `WrldBlkConvTbl` (`$99E3`); water takes the shore of its four
    neighbours (`DoWtrConv`, `GenBlkConvTbl` `$99F0`); the rainbow bridge once made (`$CF` bit 3);
  - the other maps: two blocks a byte, the even one in the high nibble, their data at `$11`-`$12`;
    16 kinds in the towns and castles, 8 in the dungeons, through `GenBlkConvTbl` plus the map type
    (`$16`); a chest taken or a door opened (`$601C`, `$600C`) becomes bricks, as does the princess
    once saved; the stairs behind the Dragonlord's throne stay a force field until found;
  - past the map's edges, the map's boundary block (`$15`); on the overworld, water with the shore
    of the land beside it.
- How it is drawn (bank 0 `$A961`): in a dungeon (map type `$20`) a block farther from the player
  than the light (`$D0`) is black; in a town with covered areas (`$17`-`$18`, a nibble a block like
  the map) a covered block shows small tiles while the player is outside (`$19` = 0), and an
  uncovered one is black while the player is under cover.
- The NMI (`$FE67`) programs the MMC1 at `$FEE0` (`JSR DoMMC1`); the main loop waits for it at
  `$FF78`.

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/dragonwarrior.rs`) gives every tile of the margins from the
  game's map data, as `GetBlockID` and the drawing do, for every map: the overworld with its shores
  and edges, the towns with their covers, the dungeons dark beyond the light. A row is placed by
  its nametable row against the player's block, and checked against the centre (a step may leave
  the player's block and the nametables' a block apart); a row too little of which shows the map
  (the title, the name screen) keeps empty margins. The game's windows sit over the centre only;
  the margins show the map under them.
- **The frame's settings** (`wide_nmi`, `$FEE0` in place of `JSR DoMMC1`): the margin asked for
  (the host's, whole tiles), the people's margin (below), the CPU time (`no_slowdown`), then the
  game's call. The extents stay as Zaxnes powers them on.
- **The people in the margins** (`margin_enemies`, labelled "People in the margins": the maps'
  only moving things are the people of the towns and castles, the fights are random). They move
  wherever they are (DoSprites, bank 0 `$B76F`: two of them each time, on or off the screen); the
  game draws those whose x less the player's, plus 128, has a high byte of 0 (`NPCXScreenCord`
  `$BA52`, the person at `$B913`, each of its four sprites at `$B983`). The hack:
  - `wide_people_start` (`$B8F4`, in place of `LDX #$00 / LDA #$10`): the high bytes of the last
    frame cleared;
  - `wide_person` (`$B913`, in place of `LDA $3F / ADC #$00` before the `BEQ` to the y test): a
    person with any of it in a margin is drawn; any other as the game's test (a person half past
    the right edge);
  - `wide_person_sprite` (`$B983`, in place of `LDA $3F / ADC #$00` before the `BNE` that skips the
    sprite): a sprite in a margin is placed;
  - `wide_person_x` (`$B99D`, in place of `LDA $42 / STA $0203,X`): its x stored with its high byte
    (the second sprite page's, `$3100 + 4n`).

  The game's logic is untouched (the people's moves, their tests of windows and of covered areas
  are the original's). Not here, for this game: asleep people, edge spawns, extra slots (the
  maps' people are all made when the map is entered, 20 at most), the player's attacks (the
  fights are on their own screen).
- **Invincible** (component `invincible`): an enemy's hit (`PlayerHit` `$ED29`, `SBC PlyrDamage`),
  the swamp (`$CDDF`, `SBC #$02`) and the barriers (`$CE44`, `SBC #$0F`) take nothing (`SBC
  #$00`); the message still says the damage.
- **Smooth scrolling** (component `smooth_scroll`): WaitForNMI's start (`$FF74`, in place of
  `LDA #$01 / STA NMIStatus`), the frame's work done: the scroll the next NMI writes to the PPU
  (`$FED6`: `ScrollX` `$05`, its nametable `ActiveNmTbl` `$06`) reported across. (First made from
  the player's x at DoMMC1, `$91:$90`: one picture late, the scroll moving a frame before the
  player's pixel position. Checked on the overworld walking right: the camera reported is the
  PPU's scroll of the next picture on each of the 48 frames it moved.)
- **Level select** (component `level_select`): the field's Start test (`$CAA2`, in place of
  `LDA $47 / AND #$08`): Select pressed there takes the player to the overworld by the next place
  (Tantagel, Brecconary, Garinham, Kol, Rimuldar, Hauksness, Cantlin, Charlock), the way the Return
  spell and the Wyvern wing go (their tail at `$DB14`, its change of map ending with an `RTS` to
  `$CADF` as after the command window). The game's flags are not changed: a place reached early is
  as the game has it then (the Rainbow Bridge to Charlock is not built by it).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the people of the towns and castles drawn in the margins |
| `invincible` | 1 | off | no hit points lost to enemies, the swamp or the barriers |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the scroll the next NMI writes (`$05`, `$06` bit 0) reported at WaitForNMI (`$FF74`) |
| `level_select` | 4 | off | in the field, Select: the overworld by the next place |

With a margin of 0, or `margin_enemies` off, the game is the original: the people's drawing is
the game's.
## 5. Checks

- The decoder's model against the nametables (the game's own drawing): in the throne room and on
  the overworld, every tile the windows do not cover the same (960 of 960 tiles while walking
  left, up and right on the overworld, the menu windows the only differences elsewhere).
- The overworld walked from Tantegel's gate left, up, right and down (M = 128): the margins go on
  from the centre, forests, hills, mountains and the shores of the water.
- The throne room: the margins show the castle's boundary block.
- Dragon Warrior (USA) (Rev 1), data CRC `2545214C`: its bank 0 differs in 2 bytes (``), its text bank
  more, the map data, the tables and the fixed bank are the same: it takes the same pack and decoder.
- The people (M = 128): outside Brecconary walked right into the town: people drawn in the right
  margin, the centre the same as with the people off; the game's RAM the same but the sprite page
  and DoSprites' scratch bytes (`$22`, `$35`, `$40`-`$41`, the sprite index `$4E`).
- Invincible: the hit's `SBC PlyrDamage` read as `SBC #$00` with the option, `SBC $00` without.
- Level select: Select outside Brecconary: the overworld by Brecconary (48, 41), then Garinham
  (2, 2); walked on after each.
- The Rev 1: every hook's bytes at the same places as PRG0's.

### A. `src/wide.s`

```asm
; Dragon Warrior (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dragonwarrior.rs) builds the blocks around the screen from
; the game's own map data, as its GetBlockID does.
;
; The people of the towns and castles (the game's NPCs, the only things on its maps: its fights
; are random) move wherever they are (DoSprites, bank 0 $B76F); the game draws those whose x
; less the player's, plus 128, has a high byte of 0 ($B913, then each sprite at $B983). Here
; (margin_enemies) one in a margin is drawn there, its sprites with their high byte (the second
; sprite page's).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies (the people)
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the people's margin (0: the game's screen alone)
WV_LOL          = EXT + $202    ; 256 - M: a sprite left of the screen is shown from it
WV_H            = EXT + $203    ; the high byte of the sprite being placed
WV_DIRTY        = EXT + $204    ; a sprite's high byte was set (cleared at the next build)
WV_LEFT         = EXT + $205    ; a person left of the screen is drawn from this x + 7
WV_RIGHT        = EXT + $206    ; one right of it below this x + 7
WV_PAD          = EXT + $207    ; the buttons of the last frame (the level select)
WV_TOWN         = EXT + $208    ; the level select's place, 0-7

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
DO_MMC1         = $FDF4         ; the NMI's MMC1 programming
NPC_X_LO        = $3E           ; a person's x less the player's, plus 128 ($3F its high byte)
NPC_X_HI        = $3F
SPRITE_X        = $42           ; the person's sprite's x
OAM             = $0200
CHAR_X_PIXELS   = $90           ; the player's x in pixels ($91 its high byte), y $92-$93
JOYPAD          = $47           ; the buttons held
IN_SELECT       = $04
MAP_NUMBER      = $45
CHAR_X          = $3A           ; the player's block on the map
CHAR_Y          = $3B
CHAR_X_COPY     = $8E
CHAR_Y_COPY     = $8F
RETURN_TAIL     = $DB14         ; the Return spell's and the Wyvern wing's way to the overworld

.segment "CODE"
.org $2000

; The NMI's MMC1 programming ($FEE0, in place of JSR DoMMC1): the settings of the frame.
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
    ; The people's margin (margin_enemies): a person (16 pixels wide, its x + 7 tested) drawn
    ; while any of it is in a margin.
    LDA      #$00
    STA      WV_MO
    LDA      WV_M
    BEQ      @people_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @people_set
    LDA      WV_M
    STA      WV_MO
    CLC
    ADC      #$07
    BCC      @right
    LDA      #$FF
@right:
    STA      WV_RIGHT
    LDA      WV_LOL
    SEC
    SBC      #$09
    BCS      @left
    LDA      #$00
@left:
    STA      WV_LEFT
@people_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #$FF
    BNE      @clock
@normal:
    LDA      #$00
@clock:
    STA      WIDE_OVERCLOCK
    JMP      DO_MMC1

; Smooth scrolling (the component smooth_scroll): WaitForNMI's start ($FF74, in place of
; LDA #$01 / STA NMIStatus), the frame's work done: the scroll the next NMI writes to the PPU
; ($FED6: ScrollX $05, the nametable ActiveNmTbl $06) reported, whole pixels. (Reported at
; DoMMC1 from the player's x, $91:$90, it was one picture late: the scroll moves a frame before
; the player's pixel position.)
wide_smooth:
    LDA      $05
    STA      REPORT + 1
    LDA      $06
    AND      #$01
    STA      REPORT + 2
    LDA      #$01
    STA      REPORT
    STA      $02                    ; the game's NMIStatus = 1
    RTS

; The people's sprites' start (bank 0 $B8F4, in place of LDX #$00 / LDA #$10): the high bytes
; of the last frame cleared.
wide_people_start:
    LDA      WV_DIRTY
    BEQ      @clean
    LDX      #$00
    TXA
@clear:
    STA      WIDE_SPRHI,X
    INX
    INX
    INX
    INX
    BNE      @clear
    STA      WV_DIRTY
@clean:
    LDX      #$00
    LDA      #$10
    RTS

; A person drawn (bank 0 $B913, in place of LDA $3F / ADC #$00 before the BEQ to the y test; the
; carry the low byte's): Z set, drawn; else A is the high byte, for the game's own test of a
; person half past the right edge.
wide_person:
    LDA      NPC_X_HI
    ADC      #$00
    BEQ      @done
    STA      WV_H
    LDA      WV_MO
    BEQ      @game
    LDA      WV_H
    CMP      #$01
    BEQ      @rightm
    CMP      #$FF
    BNE      @game
    LDA      NPC_X_LO
    CMP      WV_LEFT
    BCS      @drawn
    BCC      @game
@rightm:
    LDA      NPC_X_LO
    CMP      WV_RIGHT
    BCS      @game
@drawn:
    LDA      #$00
@done:
    RTS
@game:
    LDA      WV_H
    RTS

; A person's sprite (bank 0 $B983, in place of LDA $3F / ADC #$00 before the BNE that skips it;
; the carry the low byte's, $42): Z set, it is placed. X and Y are the game's.
wide_person_sprite:
    LDA      NPC_X_HI
    ADC      #$00
    STA      WV_H
    BEQ      @done
    LDA      WV_MO
    BEQ      @skip
    LDA      WV_H
    CMP      #$01
    BEQ      @rightm
    CMP      #$FF
    BNE      @skip
    LDA      SPRITE_X                ; the left margin: from 256 - M
    CMP      WV_LOL
    BCS      @placed
    BCC      @skip
@rightm:
    LDA      SPRITE_X                ; the right margin: below M
    CMP      WV_M
    BCS      @skip
@placed:
    LDA      #$00
@done:
    RTS
@skip:
    LDA      #$01
    RTS

; The sprite's x stored (bank 0 $B99D, in place of LDA $42 / STA $0203,X): its high byte too.
wide_person_x:
    LDA      WV_H
    STA      WIDE_SPRHI,X
    BEQ      @low
    STA      WV_DIRTY
@low:
    LDA      SPRITE_X
    STA      OAM + 3,X
    RTS

; Level select (the component level_select): the field's input check (bank 3 $CAA2, in place of
; LDA $47 / AND #$08, the Start test). Select pressed there takes the player to the overworld by
; the next place (Tantagel, Brecconary, Garinham, Kol, Rimuldar, Hauksness, Cantlin, Charlock),
; the way the Return spell and the Wyvern wing go (their tail at $DB14).
wide_level:
    LDA      JOYPAD
    TAY
    EOR      WV_PAD
    STY      WV_PAD
    AND      JOYPAD
    AND      #IN_SELECT
    BEQ      @start
    PLA                             ; the change of map ends with an RTS: to $CADF, as after the
    PLA                             ; command window that the Wyvern wing is used from (then
    LDA      #$CA                  ; JMP JoypadCheckLoop)
    PHA
    LDA      #$DE
    PHA
    LDX      WV_TOWN
    INX
    CPX      #8
    BCC      @town
    LDX      #$00
@town:
    STX      WV_TOWN
    LDA      #$01                   ; MAP_OVERWORLD
    STA      MAP_NUMBER
    JSR      wide_place             ; X: the place's block, Y its row
    STX      CHAR_X
    STX      CHAR_X_COPY
    STX      CHAR_X_PIXELS
    STY      CHAR_Y
    STY      CHAR_Y_COPY
    STY      CHAR_X_PIXELS + 2
    JMP      RETURN_TAIL
@start:
    LDA      JOYPAD
    AND      #$08                   ; IN_START
    RTS

; The places by the overworld's blocks (X: the place, 0-7, in X and Y out). (Immediates: a table
; here would read the PPU.)
wide_place:
    TXA
    BNE      @brecconary
    LDX      #$2A                   ; beside Tantagel, where the Return spell puts the player
    LDY      #$2B
    RTS
@brecconary:
    CMP      #$01
    BNE      @garinham
    LDX      #$30
    LDY      #$29
    RTS
@garinham:
    CMP      #$02
    BNE      @kol
    LDX      #$02
    LDY      #$02
    RTS
@kol:
    CMP      #$03
    BNE      @rimuldar
    LDX      #$68
    LDY      #$0A
    RTS
@rimuldar:
    CMP      #$04
    BNE      @hauksness
    LDX      #$66
    LDY      #$48
    RTS
@hauksness:
    CMP      #$05
    BNE      @cantlin
    LDX      #$19
    LDY      #$59
    RTS
@cantlin:
    CMP      #$06
    BNE      @charlock
    LDX      #$49
    LDY      #$66
    RTS
@charlock:
    LDX      #$30
    LDY      #$30
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Dragon Warrior (USA) widescreen hack pack.

Usage: python -I tools/build.py <Dragon Warrior (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (4 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/dragonwarrior.rs), from the game's map data.
"""

NAME = 'Dragon Warrior (USA) widescreen'
SOURCE_CRC = 0x3B3F88F0         # Dragon Warrior (USA), PRG0, data without the header
MAPPERS = (1,)
PRG_BANKS = 4

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's MMC1 programming (JSR DoMMC1): the frame's settings.
HOOKS = [
    (0xFEE0, '20 f4 fd', lambda s: jsr(s['wide_nmi'])),
    # The people in the margins (margin_enemies, its bit read by the code), DoSprites (bank 0):
    # the people's sprites' start, a person drawn, each sprite placed, its x stored.
    ((0, 0xB8F4), 'a2 00 a9 10', lambda s: jsr(s['wide_people_start'])),
    ((0, 0xB913), 'a5 3f 69 00 f0 10',
     lambda s: jsr(s['wide_person']) + branch(0xF0, 0xB916, 0xB929)),
    ((0, 0xB983), 'a5 3f 69 00 d0 37',
     lambda s: jsr(s['wide_person_sprite']) + branch(0xD0, 0xB986, 0xB9C0)),
    ((0, 0xB99D), 'a5 42 9d 03 02', lambda s: jsr(s['wide_person_x'])),
]
# The game's code the hack relies on: (place, length): DoMMC1 after its first instruction (the
# smooth scrolling's hook), the game's tests after each hook.
CHECKS = [(0xFDF7, 0x03), ((0, 0xB8F8), 0x02), ((0, 0xB919), 0x0D), ((0, 0xB989), 0x04),
          ((0, 0xB9C0), 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: an enemy's hit (PlayerHit, LDA HitPoints / SEC / SBC PlyrDamage), the swamp
    # (SBC #$02) and the barrier (SBC #$0F) take nothing; the message still says the damage.
    ('invincible', 'Invincible', 'Invincible', [
        (0xED29, 'a5 c5 38 e5 00', 'a5 c5 38 e9 00'),
        (0xCDDF, 'a5 c5 38 e9 02', 'a5 c5 38 e9 00'),
        (0xCE44, 'a5 c5 38 e9 0f', 'a5 c5 38 e9 00'),
    ]),
    # Smooth scrolling: WaitForNMI's start (LDA #$01 / STA NMIStatus), the frame's work done: the
    # scroll the next NMI writes to the PPU.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xFF74, 'a9 01 85 02', lambda s: jsr(s['wide_smooth']) + bytes([NOP])),
    ]),
    # Level select: the field's Start test (LDA $47 / AND #$08): Select there, the next place.
    ('level_select', 'Level select (in the field, Select: by the next town on the overworld)',
     'S\u00e9lecteur de niveau (sur le terrain, Select : pr\u00e8s de la ville suivante, carte du monde)', [
         (0xCAA2, 'a5 47 29 08', lambda s: jsr(s['wide_level'])),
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
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region='ntsc', mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(address), length)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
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
    assert zlib.crc32(data) == SOURCE_CRC, f'not {NAME[:-11]}'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
