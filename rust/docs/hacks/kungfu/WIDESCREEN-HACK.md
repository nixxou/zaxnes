# Kung Fu (Japan, USA): the widescreen hack

This document describes completely the modification of *Kung Fu (Japan, USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`kungfuwide/disasm`, its `HANDOFF.md` and
`ram.inc`; its names ENT_X `$B0` and ENT_Y `$8E` are swapped: `$8E` is the screen x, `$B0` the y).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Kung Fu (Japan, USA)*, NROM, 32 KiB PRG, 8 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `D5C64257` |
| Pack | `kungfu-widescreen.zxpk` (format 2, NTSC, NROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$82D6`; the main loop is `JMP $82D3`): OAM DMA, the VRAM strings of
  `$52` (set strings in ROM, `$8056/$80A5`), then the state machine `$51` (`$8392`; gameplay is
  state 2, `$8786`).
- The screen: the status bar (tile rows 0-8 of the left nametable, no scroll), the ceiling's waves
  and lanterns, then a sprite 0 split (`$8E22`) and the playfield, scrolled by `$65:$12` (`$65`
  bit 0 the nametable). The floors are one pattern the camera runs through in the ring of the two
  nametables (vertical mirroring, 512 pixels); the game draws nothing as it scrolls.
- The objects (`$80-$DF`, 7 slots; the player's damage is slot 6): world x `$DF:$CE`; each frame
  `$D5FE` makes their screen x `$9F:$8E` = world - scroll + 256, page `$9F` 1 being the screen.
  Only page 1 is drawn: the draw loop (`$B2C8`, by `$03C2`, the order by x) writes the sprites of
  each object into the list `$0600` (`$4B` bytes, Y / tile / attributes / X), copied with two
  other lists into the OAM (`$8A2E`, `$8A4D`, `$8A6C`, from `$4E`).
- The window (`$ACBA` for slots 4-0, `$AD4D`): an object of page 0 or 2 more than 40 pixels past
  an edge is removed (`$B243`).
- Enemies come in at the edges (`$AAB2`): 10 pixels past the screen (`$A296`: `$F6` for the right
  edge, `$0A` for the left), by the floor's timers.
- The player's damage: `$C462` with X = 6 (`$04A6`, its energy, minus `$037A`). A floor ends at
  `$8C42` (`$58,X` the floor of player `$55`, then `$88B7`, the floor's intro).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$82FD` (`JSR $8E0D`) | the scroll reset after the NMI's strings | `wide_nmi`: the frame's settings (margin up to 128, the ring), then the reset |
| `$B2CD` (`LDA $03C2,X / TAX / LDA $80,X`) | the draw loop's next object | `wide_draw`: an object of page 0 (x ≥ 224 - M) or 2 (x < M + 32) gets page 1 for its turn |
| `$B34B` (`LDX $037D`) | the loop's end of an object | `wide_drawn`: each of its sprites gets the high byte of its x (the object's page, the sprite's x as its x plus a signed offset); one past [-(M + 8), 256 + M) is hidden; its page put back |
| `$8A2E` (the whole copy) | the `$0600` list into the OAM | `wide_copy`: the same, each sprite's high byte with it (`$3100 + 4n`) |
| `$ACBA`, `$AD4D` | the window, 40 pixels past the screen | `wide_keep`: also kept within [-(M + 40), 296 + M) |
| `$AAB2` | an enemy comes in 10 pixels past the screen | `wide_spawn`: M further out with `margin_edge_spawns` |

The margins of the background are the nametables (the extension's 128 pixels a side, what the ring
holds). The margin decoder `wide_decode/kungfu.rs` leaves the margins of the status bar's rows
(0-8) empty: the right nametable there holds blanks and leftovers.

With M = 0, or `margin_enemies` off, every routine does what the code it replaces does: checked,
2000 frames of a floor played (kicks, deaths), RAM equal to the unpatched game's at each of 40
frames.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects kept 40 pixels past the wide view and drawn in the margins |
| 1 | `invincible` | Invincible / Invincible | off | the player's damage none (`$C46F`); the timer still takes a life |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the playfield's scroll `$65:$12` reported at the NMI's end (`$8384`) |
| 4 | `level_select` | Level select (Select: next floor) / Sélecteur de niveau (Select : étage suivant) | off | Select out of the pause: the next floor through `$88B7` (the fifth followed by the first); the score shown starts again from 0 |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the enemies the game sends in at the edges (its generators, by timer) sent in at the wide view's; with `margin_enemies` |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above; the game's enemies all come from its timed generators
  at the edges, so `margin_edge_spawns` is a generator push.
- Objects: the enemies of a floor come by timer at the edges (`$AAB2`), nothing is placed ahead,
  so the wider window misses none. Not yet played to a floor's boss.
- The decoder reads no RAM.

## Appendices

### A. `src/wide.s`

```asm
; Kung Fu (Japan, USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The floors are one pattern the camera runs through in a ring of two nametables (512 pixels,
; vertical mirroring); the game only copies set strings into them. So the margins come from the
; nametables (the extension's 128 pixels a side: the ring), the margin decoder
; (wide_decode/kungfu.rs) leaving the status bar's empty.
;
; The objects ($80-$DF, 7 slots and more) keep a world x ($DF:$CE); each frame $D5FE makes their
; screen x $9F:$8E = world - scroll ($65:$12) + 256: page 1 is the screen, and only page 1 is
; drawn. Here:
;
;  * an object in a margin is drawn: page 1 for its turn of the draw loop ($B2CD-$B34B), then
;    each of its sprites ($0600 list) gets its 16-bit x (the high byte copied with the list into
;    the OAM, $8A2E), its page put back;
;  * the window objects live in ($ACBA, $AD4D: 40 pixels past the screen) is 40 pixels past the
;    wide view;
;  * an enemy coming in at the screen's edge ($AAB2: 10 pixels past it) comes in at the wide
;    view's (option margin_edge_spawns).
;
; With M = 0, or the option margin_enemies off, every routine does what the code it replaces does.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT_HI_EDGE     = $01           ; margin_edge_spawns (bit 8)
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 128           ; the nametables' ring: 512 pixels
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 32
NO_SLOWDOWN_LINES = 255
.endif

WV_M            = EXT + $200    ; margin of this frame
WV_MOBJ         = EXT + $201    ; margin objects live and are drawn in (0: margin_enemies off)
WV_EDGE         = EXT + $202    ; margin the enemies come in at (0: the original)
WV_ENT          = EXT + $203    ; the object being drawn
WV_START        = EXT + $204    ; its first byte in the $0600 list
WV_PAGE         = EXT + $205    ; its page ($9F) as the game had it
WV_X            = EXT + $206    ; its screen x ($8E)
WV_T0           = EXT + $207
WV_T1           = EXT + $208
WV_LOL          = EXT + $209    ; the drawn range [-(M + 8), 256 + M), signed 16-bit
WV_LOH          = EXT + $20A
WV_HIL          = EXT + $20B    ; (its high byte always 1)
WV_KLL          = EXT + $20C    ; the objects' window [-(M + 40), 296 + M), signed 16-bit
WV_KLH          = EXT + $20D
WV_KHL          = EXT + $20E
WV_KHH          = EXT + $20F
WV_HI           = EXT + $400    ; the high byte of the x of each sprite of the $0600 list

; The game.
OAM             = $0200
LIST            = $0600         ; the objects' sprites (Y, tile, attributes, X), $4B bytes
LIST_END        = $4B
OAM_AT          = $4E           ; the next OAM byte the lists are copied to
PAGE            = $9F           ; ,X: the screen page of an object (1: the screen)
SCREEN_X        = $8E           ; ,X: its x in that page
WORLD_XL        = $CE
WORLD_XH        = $DF
SCROLL          = $12           ; the playfield's scroll, $65 its page
SCROLL_HI       = $65
DRAW_SLOT       = $037D         ; the draw loop's index
DRAW_ORDER      = $03C2         ; ,X: the object drawn at that index
FLOOR           = $58           ; ,X: the floor of player X
PLAYER          = $55
PADS_EDGE       = $14           ; buttons pressed this frame ($20 Select)
PAUSED          = $0537
SCROLL_RESET    = $8E0D
PLAYFIELD_SPLIT = $8E85
SOUND           = $F831
FLOOR_START     = $88B7         ; the end of a floor's next step: the floor's intro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The NMI, its strings drawn ($82FD, in place of JSR $8E0D): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WV_M
    STA      WIDE_REQ
    LDA      #$FF                       ; the margins whole (the decoder leaves the status
    STA      WIDE_LEFT                  ; bar's empty)
    STA      WIDE_RIGHT
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    TAX                                 ; the enemies' way in: the option, with the objects
    BEQ      @edge
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_EDGE
    BEQ      @edge
    TXA
@edge:
    STA      WV_EDGE
    ; The drawn range: [-(M + 8), 256 + M).
    LDA      WV_MOBJ
    CLC
    ADC      #$08
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      #$FF
    STA      WV_LOH
    LDA      WV_MOBJ
    STA      WV_HIL
    ; The window: [-(M + 40), 296 + M).
    LDA      WV_MOBJ
    CLC
    ADC      #40
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_KLL
    LDA      #$FF
    STA      WV_KLH
    LDA      WV_MOBJ
    CLC
    ADC      #<296
    STA      WV_KHL
    LDA      #>296
    ADC      #$00
    STA      WV_KHH
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SCROLL_RESET

; ---------------------------------------------------------------------------- ;
; The draw loop's next object ($B2CD, in place of LDA $03C2,X / TAX / LDA $80,X): an object in a
; margin takes page 1 for its turn. Out: X the object, A and Z its $80.
wide_draw:
    LDA      DRAW_ORDER,x
    TAX
    STX      WV_ENT
    LDA      LIST_END
    STA      WV_START
    LDA      PAGE,x
    STA      WV_PAGE
    LDA      SCREEN_X,x
    STA      WV_X
    LDA      WV_MOBJ
    BEQ      @done
    LDA      PAGE,x
    BEQ      @left
    CMP      #$02
    BNE      @done
    LDA      SCREEN_X,x                 ; page 2: drawn while x < M + 32
    SEC
    SBC      WV_MOBJ
    BCC      @in
    CMP      #$20
    BCS      @done
    BCC      @in
@left:
    LDA      SCREEN_X,x                 ; page 0: drawn while x >= 256 - M - 32
    CLC
    ADC      WV_MOBJ
    BCS      @in
    CMP      #$E0
    BCC      @done
@in:
    LDA      #$01
    STA      PAGE,x
@done:
    LDA      $80,x
    RTS

; The draw loop's end of an object ($B34B, in place of LDX $037D): each of its sprites gets the
; high byte of its x (the object's page, the sprite's x taken as its own x plus a signed offset);
; one past the drawn range is hidden; the object's page put back.
wide_drawn:
    LDX      WV_ENT
    LDA      WV_PAGE
    STA      PAGE,x
    LDA      WV_MOBJ
    BEQ      @end
    LDY      WV_START
@sprite:
    CPY      LIST_END
    BCS      @end
    ; real = (page - 1) * 256 + x + (sprite x - x), the offset signed 8-bit
    LDA      LIST + 3,y
    SEC
    SBC      WV_X
    STA      WV_T0                      ; the offset
    LDA      WV_PAGE
    SEC
    SBC      #$01
    STA      WV_T1                      ; the object's high byte
    LDA      WV_X
    CLC
    ADC      WV_T0
    PHP
    LDA      WV_T0
    BMI      @back
    PLP
    BCC      @high
    INC      WV_T1
    BCS      @high
@back:
    PLP
    BCS      @high
    DEC      WV_T1
@high:
    ; In range? [-(M + 8), 256 + M)
    LDA      LIST + 3,y
    CMP      WV_LOL
    LDA      WV_T1
    SBC      WV_LOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @hide
    LDA      LIST + 3,y
    CMP      WV_HIL
    LDA      WV_T1
    SBC      #$01
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @hide
    TYA
    LSR      A
    LSR      A
    TAX
    LDA      WV_T1
    STA      WV_HI,x
    JMP      @next
@hide:
    LDA      #$F8
    STA      LIST,y
@next:
    INY
    INY
    INY
    INY
    BNE      @sprite
@end:
    LDX      DRAW_SLOT
    RTS

; The copy of the objects' list into the OAM ($8A2E, the whole routine): as the game's, each
; sprite's high byte with it (none with margin_enemies off).
wide_copy:
    LDX      OAM_AT
    LDY      #$00
    LDA      LIST_END
    BEQ      @done
@byte:
    TYA
    AND      #$03
    BNE      @copy
    LDA      #$00
    STA      WIDE_SPRHI + 1,x
    LDA      WV_MOBJ
    BEQ      @low
    STY      WV_T0
    TYA
    LSR      A
    LSR      A
    TAY
    LDA      WV_HI,y
    LDY      WV_T0
@low:
    STA      WIDE_SPRHI,x
@copy:
    LDA      LIST,y
    STA      OAM,x
    INX
    CPX      #$FC
    BCS      @done
    INY
    CPY      LIST_END
    BNE      @byte
@done:
    STX      OAM_AT
    RTS

; ---------------------------------------------------------------------------- ;
; Whether object X leaves: C set to remove it. The game's test ($ACBA, $AD4D): page 1 kept; pages
; 0 and 2 kept with x < 40 or x >= 216 (40 pixels past an edge); 3 and more removed. Here, with
; the objects' margin, also kept within [-(M + 40), 296 + M).
wide_keep:
    LDA      PAGE,x
    CMP      #$03
    BCS      @wide
    CMP      #$01
    BEQ      @keep
    LDA      SCREEN_X,x
    CMP      #$28
    BCC      @keep
    CMP      #$D8
    BCS      @keep
@wide:
    LDA      WV_MOBJ
    BEQ      @remove
    LDA      SCREEN_X,x                 ; rel = (page - 1) * 256 + x
    CMP      WV_KLL
    LDA      PAGE,x
    SEC
    SBC      #$01
    STA      WV_T1
    LDA      SCREEN_X,x
    CMP      WV_KLL
    LDA      WV_T1
    SBC      WV_KLH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @remove
    LDA      SCREEN_X,x
    CMP      WV_KHL
    LDA      WV_T1
    SBC      WV_KHH
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @remove
@keep:
    CLC
    RTS
@remove:
    SEC
    RTS

; The first window loop ($ACBA, slots 4-0): removed through $B243.
wide_keep_list:
    JSR      wide_keep
    BCC      @next
    JMP      $B243
@next:
    JMP      $ACD0

; ---------------------------------------------------------------------------- ;
; An enemy coming in at an edge ($AAB2, in place of LDA $12 / SEC / SBC $A296,Y / STA $CE,X /
; BCS / DEC $DF,X): 10 pixels past it as the game's, M more with margin_edge_spawns. Y: 0 the
; right edge, 1 the left.
wide_spawn:
    LDA      SCROLL
    SEC
    SBC      $A296,y
    STA      WORLD_XL,x
    BCS      @borrow
    DEC      WORLD_XH,x
@borrow:
    LDA      WV_EDGE
    BEQ      @done
    CPY      #$00
    BNE      @left
    CLC
    ADC      WORLD_XL,x
    STA      WORLD_XL,x
    BCC      @done
    INC      WORLD_XH,x
    RTS
@left:
    LDA      WORLD_XL,x
    SEC
    SBC      WV_EDGE
    STA      WORLD_XL,x
    BCS      @done
    DEC      WORLD_XH,x
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; Invincible (the component invincible): the damage of slot 6, the player ($C46F, in place of LDA
; $04A0,X / SEC / SBC $037A), none; the enemies' as the game's.
wide_hurt:
    LDA      $04A0,x
    CPX      #$06
    BEQ      @none
    SEC
    SBC      $037A
    RTS
@none:
    LDA      $04A0,x
    SEC
    RTS

; Level select (the component level_select): the gameplay state's start ($8786, in place of LDA
; $0537 / BEQ): Select out of the pause ends the floor as the game's end of a floor does (the
; next floor, the fifth followed by the first), then the floor's intro.
wide_select:
    LDA      PAUSED
    BNE      @game
    LDA      PADS_EDGE
    AND      #$20
    BEQ      @game
    PLA
    PLA
    LDX      PLAYER
    INC      FLOOR,x
    LDA      FLOOR,x
    CMP      #$05
    BCC      @floor
    LDA      #$00
    STA      FLOOR,x
@floor:
    JMP      FLOOR_START
@game:
    LDA      PAUSED
    RTS

; Smooth scrolling (the component smooth_scroll): the NMI's end ($8384, in place of JSR $F831):
; the playfield's scroll ($65:$12, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCROLL_HI
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      SOUND

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Kung Fu (Japan, USA) widescreen hack pack.

Usage: python -I tools/build.py <Kung Fu (Japan, USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, NROM (32 KiB of PRG, no bank switching),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xD5C64257         # Kung Fu (Japan, USA), data without the iNES header
PRG_SIZE = 0x8000
PACK_START = 0x2000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA
BEQ = 0xF0
BCC = 0x90


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


def offset_of(address):
    return address - 0x8000


def pack_place(address):
    offset = offset_of(address)
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def hooks(sym):
    """The widescreen's patches: (address, original bytes, new bytes)."""
    out = []

    def put(address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((address, original, new))

    # The NMI, its strings drawn (JSR $8E0D): the frame's settings.
    put(0x82FD, '20 0d 8e', jsr(sym['wide_nmi']))
    # The draw loop: an object in a margin drawn with page 1, then its sprites' high bytes.
    put(0xB2CD, 'bd c2 03 aa b5 80 f0 76',
        jsr(sym['wide_draw']) + branch(BEQ, 0xB2D0, 0xB34B))
    put(0xB34B, 'ae 7d 03', jsr(sym['wide_drawn']))
    # The copy of the objects' list into the OAM, the high bytes with it.
    put(0x8A2E, 'a6 4e a0 00 a5 4b f0 14', jmp(sym['wide_copy']))
    # The objects' window, both loops.
    put(0xACBA, 'b4 9f c0 03 b0 0d 88 f0 0d b5 8e c9 28 90 07 c9 d8 b0 03',
        jmp(sym['wide_keep_list']))
    put(0xAD4D, 'b5 9f c9 01 f0 10 b5 8e c9 28 90 0a c9 d8 b0 06',
        jsr(sym['wide_keep']) + branch(BCC, 0xAD50, 0xAD63))
    # An enemy coming in at an edge: past the wide view's.
    put(0xAAB2, 'a5 12 38 f9 96 a2 95 ce b0 02 d6 df', jsr(sym['wide_spawn']))
    return out


# The game's code the hack's code relies on: (address, length). The scroll reset and the split's
# scroll the settings go on to, the removal and the window loop's next object, the copy's end
# (the lists after it), the floor's next step, the sound the smooth scrolling goes on to.
CHECKS = [(0x8E0D, 0x0E), (0x8E85, 0x16), (0xB243, 0x08), (0xACD0, 0x04), (0x8A4D, 0x04),
          (0x88B7, 0x10), (0xF831, 0x04), (0xD5FE, 0x18), (0xA296, 0x02)]

# The testing aid: the player's damage (slot 6) none.
INVINCIBLE = (0xC46F, 'bd a0 04 38 ed 7a 03')
# Level select: the gameplay state's start (LDA $0537 / BEQ).
LEVEL_SELECT = (0x8786, 'ad 37 05 f0 06')
# Smooth scrolling: the NMI's end (JSR $F831).
SMOOTH = (0x8384, '20 31 f8')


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
    result = hackpack.Pack('Kung Fu (Japan, USA) widescreen', code[:used], region='ntsc',
                           mappers=(0,))
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(address), length)
    for address, original, new in hooks(sym):
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        core.hook(*pack_place(address), original, new)

    def aid(component, label, label_fr, place, new):
        address, original = place
        original = bytes.fromhex(original)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        result.component(component).group(component, label=label, label_fr=label_fr).hook(
            *pack_place(address), original, new)

    aid('invincible', 'Invincible', 'Invincible', INVINCIBLE, jsr(sym['wide_hurt']))
    aid('level_select', 'Level select (Select: next floor)',
        'Sélecteur de niveau (Select : étage suivant)', LEVEL_SELECT,
        jsr(sym['wide_select']) + branch(BEQ, 0x8789, 0x8791))
    aid('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)',
        SMOOTH, jsr(sym['wide_smooth']))
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_SIZE)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    assert zlib.crc32(data[:PRG_SIZE]) == zlib.crc32(data[:PRG_SIZE]) and zlib.crc32(data) == SOURCE_CRC, \
        'not Kung Fu (Japan, USA)'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
