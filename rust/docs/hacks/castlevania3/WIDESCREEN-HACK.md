# Castlevania III: Dracula's Curse (USA): the widescreen hack

This document describes completely the modification of *Castlevania III: Dracula's Curse (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the disassemblies in `cv3wide/disasm` (`SOURCE.txt`): cyneprepou4uk's, which rebuilds
the ROM byte for byte and names most of the RAM, and vinheim3's, which names the room data and
reads the room maps (`tools/genTilemap.py`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Castlevania III - Dracula's Curse (USA)*, MMC5, 256 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `ED2465BE` (file SHA-1 `F91281D5D9CC26BCF6FB4DE2F5BE086BC633D49B`) |
| Pack | `castlevania3-widescreen.zxpk` (format 2, NTSC, MMC5) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$1F`, at `$E000`) and in bank `$1C`; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC5 in PRG mode 2: 16 KiB at `$8000`, 8 KiB at `$C000` (bank `$1E` there in play) and the
  fixed 8 KiB bank `$1F` at `$E000`. The places below are written as an 8 KiB bank and a CPU
  address.
- The game runs all of its frame in the NMI (`$E053`): the OAM's DMA, the PPU buffer, the
  scanline IRQ under the status bar (`$E103`), the scroll and the CHR banks, the camera's copy
  for the frame (`$E098`: `$6F`/`$70` from `$56`/`$57`), the sound (`$E0A0`, `JSR $E24E`), the
  buttons (`$E27A`, pressed `$F8`, held `$FA`), the main script (`$E37B`, `$18`: 0 the title, 4
  the game, 7 the debug menu), the sprites (bank `$1A`, `$8001`). The main loop (`$E047`) only
  stirs the random value `$1F`.
- A room is a group, a section and a room (`$32`, `$33`, `$34`). Its map is a byte (its screens
  less one, `$71`) and 6 rows of 8 blocks of 32 x 32 pixels a screen (8 a screen in a room that
  scrolls down, `$68` bit 7); the game keeps its address in `$50` (16 KiB at `$8000`), its
  blocks' tiles in `$5D` (16 bytes a block) and their attributes in `$5F` (one byte a block). The
  16 KiB is the room group's, from the fixed bank's table `$C94B` (four rooms of groups `$0D` and
  `$0E` are read in another group's, `$C900`).
- The camera across is `$57:$56` (its fraction `$58`). The game draws each 32-pixel column as
  it scrolls, keeping in the ring of two nametables the blocks from 64 pixels left of the screen
  to 16 right of it at least (`$59`, `$5A`, `$CFCB`). The map's first block row is nametable row
  4; the status bar is rows 0-5, the playfield from row 6.
- The damage a hit deals is `$8263` of bank `$1C` (`$3C` the life; Z set: still alive). Pits
  and crushers kill through `$8398` and `$83F4`.
- The game holds a debug menu (script 7, `$E543`) that no button reaches: it sets the room
  group, section, room and character, and starts there.

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$E0A0` (`JSR $E24E`) | the NMI's sound | `wide_nmi`: the frame's settings (the margin, up to 248; the extents; the CPU time of `no_slowdown`), then the sound |

The margins are the margin decoder's (Zaxnes, `wide_decode/castlevania3.rs`): for each row of
the playfield, the tiles of the room's map at the margins' places, from the blocks and their
attributes the game keeps the addresses of. A column the nametables still hold for its place, as
the game drew it, is taken from them (the game redraws blocks: broken walls, crumbling floors). A
row whose centre does not show what the map gives (the title, a transition, the status bar) keeps
the nametables; past the room's ends the margins are empty, as in a room that scrolls down.

The objects stay on the original screen.

## 4. Options and aids

| Bit | Key | Label | Default | Places |
|---|---|---|---|---|
| 1 | `invincible` | Invincible | off | bank `$1C` `$8263` (`LDA $054E` becomes `LDA #$00` / `RTS`): a hit deals no damage; its knockback, the pits and the crushers stay the game's |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006` = 255 in `wide_nmi`: nearly a frame more of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) | off | `$E098` (`LDA $56` / `STA $6F`): `wide_smooth`, the camera `$57:$56` and its fraction `$58` reported as the frame's copy is made |
| 4 | `level_select` | Level select (title: Select, room menu) | off | `$E3BE` (`LDA $F8` / `AND #$30`): `wide_title`; on the title Select, which there does what Start does, opens the game's debug menu (A and B change the number, Select moves, Start plays), the lives set to 2 as a new game sets them |

With every option off and a margin of 0 the game is the original: `wide_nmi` only sets the
extension's registers before the game's sound.

## 5. Checks

- Every room of the game (140, through the debug menu, walking right then left, M = 128): the
  margins show the room's map, end at its ends, and are empty in the rooms that scroll down.

### A. `src/wide.s`

```asm
; Castlevania III: Dracula's Curse (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The game (MMC5, PRG mode 2: 16 KiB at $8000, 8 KiB at $C000 and $E000, the last fixed) runs
; all of its frame in the NMI; its main loop only stirs the random value ($E047). The margins are
; the margin decoder's (wide_decode/castlevania3.rs: the room's map the game keeps in RAM); a
; room that scrolls down shows none.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use

.ifndef MAX_MARGIN
MAX_MARGIN      = 248
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
SCRIPT          = $18           ; the main script: 0 the title, 7 the debug menu
SUBSCRIPT       = $19
LIVES           = $35
CAMERA_LOW      = $56           ; the camera in the room, $57 its screen
CAMERA_HIGH     = $57
CAMERA_FRACTION = $58
CAMERA_COPY     = $6F           ; the frame's copy of $56
PRESSED         = $F8           ; the buttons pressed this frame
HELD            = $FA           ; the buttons held
BTN_START       = $10
BTN_SELECT      = $20
SOUND           = $E24E         ; the NMI's sound update

.segment "CODE"
.org $2000

; The NMI's sound ($E0A0, in place of JSR $E24E): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      #OVERCLOCK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SOUND

; Smooth scrolling (the component smooth_scroll): the NMI's copy of the camera for the frame
; ($E098, in place of LDA $56 / STA $6F): the camera ($57:$56 and its fraction $58) reported.
wide_smooth:
    LDA      CAMERA_LOW
    STA      CAMERA_COPY
    STA      REPORT + 1
    LDA      CAMERA_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    RTS

; Level select (the component level_select): the title's wait for Start or Select ($E3BE, in
; place of LDA $F8 / AND #$30). Select, which there does what Start does, opens the game's own
; debug menu instead (script 7: the room group, section, room and character, A and B to change,
; Select to move, Start to play), the lives set as a new game sets them; Start is the title's.
wide_title:
    LDA      PRESSED
    AND      #BTN_SELECT
    BEQ      @title
    LDA      #$07
    STA      SCRIPT
    LDA      #$00
    STA      SUBSCRIPT
    LDA      #$02
    STA      LIVES
    LDA      #$00                   ; Z set: the title stays where it is this frame
    RTS
@title:
    LDA      PRESSED
    AND      #(BTN_START | BTN_SELECT)
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Castlevania III: Dracula's Curse (USA) widescreen hack pack.

Usage: python -I tools/build.py <Castlevania III - Dracula's Curse (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC5 (256 KiB of PRG in mode 2: 16 KiB at
$8000, 8 KiB at $C000 and $E000, the last 8 KiB fixed). A hook's place is written here as an 8 KiB
bank and a CPU address; the pack counts in 16 KiB banks, of which only the low 14 bits of the
address are the offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook
carries the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of
the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when
not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the
game's free space and the ROM keeps its size.
"""

NAME = 'Castlevania III: Dracula\'s Curse (USA) widescreen'
SOURCE_CRC = 0xED2465BE         # Castlevania III - Dracula's Curse (USA), data without the header
MAPPERS = (5,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's sound (JSR $E24E): the frame's settings.
HOOKS = [
    (0xE0A0, '20 4e e2', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack's code relies on: (place, length): the sound update the hook goes on
# to.
CHECKS = [(0xE24E, 0x06)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the damage a hit deals ($8263 of bank $1C, Z set: still alive) is none; the
    # hit's knockback and the instant deaths (pits, crushers) stay the game's.
    ('invincible', 'Invincible', 'Invincible', [
        ((0x1C, 0x8263), 'ad 4e 05', 'a9 00 60'),
    ]),
    # Smooth scrolling: the NMI's copy of the camera for the frame (LDA $56 / STA $6F).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE098, 'a5 56 85 6f', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the title's wait for Start or Select (LDA $F8 / AND #$30): Select opens the
    # game's debug menu.
    ('level_select', 'Level select (title: Select, room menu)',
     'Sélecteur de niveau (titre : Select, menu des salles)', [
         (0xE3BE, 'a5 f8 29 30', lambda s: jsr(s['wide_title'])),
     ]),
]


# ---------------------------------------------------------------------------------------------
# The builder (MMC5 in PRG mode 2: places in 8 KiB banks, the pack's in 16 KiB ones).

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


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if isinstance(place, tuple):
        return place
    assert place >= 0xE000, hex(place)
    return FIXED, place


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
    result = hackpack.Pack(NAME, code[:used], region='ntsc', mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(place), length)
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
    assert zlib.crc32(data) == SOURCE_CRC, f'not {NAME[:-11]}'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
