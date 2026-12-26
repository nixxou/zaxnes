# City Connection (USA): the widescreen hack

This document describes completely the modification of *City Connection (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`cityconnectionwide/disasm`, its
`HANDOFF.md` and `ram.inc`; the block `$DB00`-`$DFF8` of the fixed bank, shown there as data, is
code: the bank 0 calls it).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *City Connection (USA)*, CNROM, 32 KiB PRG, 32 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `AE8666B4` |
| Pack | `cityconnection-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$838D`): OAM DMA from `$0700`, then the player, its cans, the
  enemies, the stage's end check (`$85F5`), the camera (`$9C69`), the score (sprites), the sound.
  The main loop (`$D149`) waits on the state `$63`.
- The highway scrolls across the ring of two nametables (vertical mirroring, 512 pixels; scroll
  `$25:$24`, `$25` bit 0 the nametable). When the scroll crosses into a nametable the game draws
  the next one whole (two frames), and every road cell the car paints is written at once (`$3D`
  to `$3E`): the ring always holds the world around the screen, painted state included (checked:
  the ring's left 128 pixels against what the screen showed 128 pixels earlier, equal but for the
  cells painted in between).
- The objects (cars, cats, balloons, the oil cans: `$0600` page, screen positions) are moved by
  each kind's own code, by the car's speed `$2E`, and removed at the screen's edges.
- Death: the touch tests `$969B` of a cat (`$979E`), a police car (`$98F8`) and the fixed bank's
  enemies (`$DBD9`) lead to `$951D` / `$97C7` (state `$63` 4 or 2). The stage is won when every
  road is painted (`$85F5`: `$A7`/`$A8` all set, `$63` = 8).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$83E6` (`JSR $8249`) | the NMI's frame count | `wide_nmi`: the frame's settings (margin up to 128, the ring), then the count |

The margins are the nametables' ring (the extension's 128 pixels a side). The objects stay on the
original screen: their 8-bit positions are moved by each kind's code (about forty places), not
widened in this version.

With M = 0 and the options off the hack changes nothing: 2000 frames driving and throwing, the
RAM equal to the unpatched game's at each of 40 frames (with `no_slowdown`, on by default, the lag
frames the game has go, and the runs part).

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 1 | `invincible` | Invincible / Invincible | off | the three killers' touch tests skipped (`$979E`, `$98F8`, `$DBD9` jump past them) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$25:$24` reported at the NMI's end (`$8426`) |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select while driving ends the stage as painting the last road does (`$840A`) |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above; no option for objects in the margins (not done).
- Objects: the hack does not move the game's spawn tests, so every object is made as in the game.
- No decoder reads the game's RAM.

## Appendices

### A. `src/wide.s`

```asm
; City Connection (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The highway scrolls across the ring of two nametables (vertical mirroring, 512 pixels, $25:$24):
; the game draws the next nametable whole when the scroll crosses into it and keeps every column
; up to date (the roads painted as the car drives on them), so the margins are the ring itself
; (the extension's 128 pixels a side). The score is sprites. The objects keep 8-bit screen
; positions, moved by each kind's own code: they stay on the original screen.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 128           ; the nametables' ring: 512 pixels
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
SCROLL          = $24           ; the playfield's scroll, $25 bit 0 its nametable
STATE           = $63           ; bit 3: the stage won; 0 while driving
PADS            = $1D           ; bit 2 Select
PADS_BEFORE     = $1F           ; the last frame's
FRAME_COUNT     = $8249
STAGE_CHECK     = $85F5
STAGE_SOUND     = $A5CC
FRAME_END       = $85AB

.segment "CODE"
.org $2000

; The NMI's frame count ($83E6, in place of JSR $8249): the settings of the frame.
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
    JMP      FRAME_COUNT

; Level select (the component level_select): the NMI's check of the stage's end ($840A, in place
; of JSR $85F5). Select ends the stage as painting the last road does ($85F5's end: $63 = 8,
; $0644 = $80, its sound).
wide_stage:
    LDA      STATE
    BNE      @game
    LDA      PADS
    AND      #$04
    BEQ      @game
    LDA      PADS_BEFORE
    AND      #$04
    BNE      @game
    LDA      #$08
    STA      STATE
    LDA      #$80
    STA      $0644
    JMP      STAGE_SOUND
@game:
    JMP      STAGE_CHECK

; Smooth scrolling (the component smooth_scroll): the NMI's end ($8426, in place of JSR $85AB):
; the scroll ($25:$24, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCROLL + 1
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      FRAME_END

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the City Connection (USA) widescreen hack pack.

Usage: python -I tools/build.py <City Connection (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, CNROM (32 KiB of PRG, not bank-switched),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'City Connection (USA) widescreen'
SOURCE_CRC = 0xAE8666B4         # City Connection (USA), data without the iNES header
MAPPERS = (3,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's frame count
# (JSR $8249): the frame's settings.
HOOKS = [
    (0x83E6, '20 49 82', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack's code relies on: (address, length): the frame count, the stage's
# end check and its end, the frame's end.
CHECKS = [(0x8249, 0x08), (0x85F5, 0x10), (0x862E, 0x0C), (0x85AB, 0x08)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the touches of the three killers (a cat $979E, a police car $98F8, the fixed
    # bank's enemies $DBD9) skipped.
    ('invincible', 'Invincible', 'Invincible', [
        (0x979E, '20 9b 96 90 24', '4c a3 97'),
        (0x98F8, '20 9b 96 b0 11', '4c 0e 99'),
        (0xDBD9, '20 9b 96 b0 1e', '4c fc db'),
    ]),
    # Level select: the stage's end check (JSR $85F5), Select ending the stage.
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x840A, '20 f5 85', lambda s: jsr(s['wide_stage'])),
     ]),
    # Smooth scrolling: the NMI's end (JSR $85AB).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x8426, '20 ab 85', lambda s: jsr(s['wide_smooth'])),
    ]),
]


# ---------------------------------------------------------------------------------------------
# The builder (the same for the games of 32 KiB of PRG, not bank-switched: NROM, CNROM, 87).

import os
import shutil
import subprocess
import sys
import zlib

PRG_SIZE = 0x8000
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


def offset_of(address):
    return address - 0x8000


def pack_place(address):
    offset = offset_of(address)
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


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
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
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
    built = result.build(data, PRG_SIZE)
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
