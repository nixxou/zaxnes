# Legacy of the Wizard (USA): the widescreen hack

This document describes completely the modification of *Legacy of the Wizard (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

The background of the margins is the emulator's Legacy of the Wizard margin decoder
(`zax-nes/src/wide_decode/lotw.rs`). Studied from the owner's byte-identical disassembly
(`legacyofthewizardwide/disasm`, its `HANDOFF.md` and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Legacy of the Wizard (USA)*, MMC3, 128 KiB PRG, 64 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `F181C021` |
| Pack | `legacyofthewizard-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed 16 KiB; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in its main loop (`$C06D`, `$C093`), which waits for the NMI at its end
  (`$C158`, `$36`); the NMI (`$D1FE`) does a queued PPU job, then the status bar (scroll 0,
  `$C4`: nametable rows 24-29), a sprite 0 split and the playfield's scroll (`$D36E`: `$1C`, the
  nametable `$1D`), then restores the banks (`$D351`, `$D41D`).
- A room is 64 metatiles of 16 pixels across and 12 down. The game keeps its map in RAM at
  `$0500 + 12 c + r` (`$CA54`): bits 0-5 the metatile, bits 6-7 its sub-palette; the metatiles'
  four tiles (upper left, lower left, upper right, lower right) at `$79`, read with PRG bank 9
  mapped at `$A000` (`$C833`). The camera is `$7C` × 16 + `$7B` (`$C15D`, `$C1C7`). Scrolling, the
  game draws one metatile column 16 pixels past the edge it scrolls toward (`$C7FE`, `$C871`) into
  nametable rows 0-23 of the ring of two nametables.
- The life `$58` (the most `$6D`) is lost one point at a time (`$E7CE`) or several (`$E7DB`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$D351` (`JSR $D41D`) | the NMI's end: the banks restored | `wide_nmi`: the frame's settings (margin up to 248), then the banks |

The margins are the decoder's: rows 0-23 from the room's map in RAM, as the game would draw them
(each row only when most of its centre shows the map), nothing past the room's ends; the status
bar's margins, and those of screens that are not a room (the house, the menus), stay empty: the
ring holds only 16 pixels past the screen's edges.

The objects stay on the original screen.

With M = 0 and the options off the hack changes nothing: 2600 frames from power-on, through the
house and its menus, the walk outside and the climb down into the dungeon, the RAM equal to the
unpatched game's at each of 52 frames.

There is no level select: the game is one dungeon of rooms joined by ladders and doors, its goals
(the four crowns, the dragon) reached in any order.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 1 | `invincible` | Invincible / Invincible | off | the life's losses return at once (`$E7CE`: `CLC`, `$E7DB`: `SEC`, as when life is left) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$1D` : `$1C` reported at the NMI's scroll (`$D357`) |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: in the dungeon's first room, among
  its creatures for 6000 frames, the life stayed at 97 with invincible (without it it fell to 46).
- Objects: the hack does not move the game's spawn tests.
- The decoder reads the map (`$0500`), the metatile table's address (`$79`) and the camera
  (`$7C`, `$7B`, placed against each row's own scroll) as the game writes them. Checked against
  the nametables: outside the house at three camera places across the 1024 pixels (every tile of
  the screen's 32 columns and 24 rows, 768 of 768, and every sub-palette, 384 of 384, equal to the
  decoding).

### A. `src/wide.s`

```asm
; Legacy of the Wizard (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A room is 64 metatiles across; the game keeps its map in RAM ($0500) and draws a metatile
; column only 16 pixels past the edge it scrolls toward. The margin decoder
; (wide_decode/lotw.rs) draws the margins from that map, past the room's ends nothing, the status
; bar's empty. The objects stay on the original screen in this version.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
SCROLL          = $1C           ; the scroll x, $1D its bit 8 (the nametable)
SCROLL_HI       = $1D
BANKS           = $D41D         ; the NMI's banks restored
SCROLL_SET      = $D36E         ; the NMI's PPU registers and scroll

.segment "CODE"
.org $2000

; The NMI's end ($D351, in place of JSR $D41D): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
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
    JMP      BANKS

; Smooth scrolling (the component smooth_scroll): the NMI's scroll ($D357, in place of
; JSR $D36E): the scroll the frame shows ($1D : $1C, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCROLL_HI
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      SCROLL_SET

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Legacy of the Wizard (USA) widescreen hack pack.

Usage: python -I tools/build.py <Legacy of the Wizard (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG, the last 16 KiB
fixed at $C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'Legacy of the Wizard (USA) widescreen'
SOURCE_CRC = 0xF181C021         # Legacy of the Wizard (USA), data without the iNES header
MAPPERS = (4,)
PRG_BANKS = 8

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's end (JSR $D41D): the frame's settings.
HOOKS = [
    (0xD351, '20 1d d4', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack's code relies on: (place, length): the banks' restore and the scroll
# the hooks go on to, the life's losses' callers' targets.
CHECKS = [(0xD41D, 0x06), (0xD36E, 0x06), (0xE7D0, 0x0B), (0xE7DD, 0x13)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the life's two losses return at once, the player alive (a point, $E7CE: CLC as
    # when life is left; A points, $E7DB: SEC as when the subtraction does not go below 0).
    ('invincible', 'Invincible', 'Invincible', [
        (0xE7CE, 'a5 58', '18 60'),
        (0xE7DB, '85 08', '38 60'),
    ]),
    # Smooth scrolling: the NMI's scroll (JSR $D36E).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xD357, '20 6e d3', lambda s: jsr(s['wide_smooth'])),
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
