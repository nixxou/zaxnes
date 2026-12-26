# Gradius (USA): the widescreen hack

This document describes completely the modification of *Gradius (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every hook
after checking the bytes it replaces.

The background of the margins is the emulator's Gradius margin decoder
(`zax-nes/src/wide_decode/gradius.rs`, with `history.rs`). Studied from the owner's
byte-identical disassembly (`gradiuswide/disasm`, its `HANDOFF.md` and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Gradius (USA)*, CNROM, 32 KiB PRG, 32 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `350D835E` |
| Pack | `gradius-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$8070`, skipped while `$04` says the last one has not ended); the
  main loop is `JMP $8067`. The state `$00` 5 is the gameplay (`$9650`), its sub-state `$1B`:
  `$8x` flying, bit 4 the next stage (`$96CF`: `$19` + 1, the stage's start), set by the stage's
  end after its boss (`$9926`, `$1B` = `$90`).
- A stage scrolls right by itself (`$98EE`: `$3D` += `$80`, the camera `$3F:$3E`) across the ring
  of two nametables (vertical mirroring; the stars are background tiles). The game draws each
  column about 144 pixels past the screen's right edge, a few tiles a frame (measured: the columns
  written land 376 to 450 pixels right of the screen's left edge). The status bar is nametable
  rows 27-29, after a sprite 0 split (`$8BC3`).
- A touch that kills (`$C1B8` an object, `$C247` an enemy's shot, `$C28C` an option's, `$C2B5`
  the terrain) first spends the shield `$46`, else goes to `$C1D6` (the player's death).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$80A1` (`JSR $ED02`) | the NMI's music | `wide_nmi`: the frame's settings (margin up to 120), then the music |

The margins are the decoder's: the right one from the nametables (the columns ahead), the left one
from what the screen showed (`history.rs`: each frame the screen's tiles recorded by world column
and nametable row, the stage `$19` the record's key). The status bar's margins are empty, and
outside the gameplay state the nametables are shown as they are. 120 pixels: the right margin ends
before the columns the game is still writing.

The objects (16-bit x, removed past the screen's left edge) stay on the original screen.

With M = 0 and the options off the hack changes nothing: 2000 frames flying and firing, the RAM
equal to the unpatched game's at each of 40 frames.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 1 | `invincible` | Invincible / Invincible | off | each killing touch goes on as when the shield takes it, the shield kept (`$C1BF`, `$C24B`, `$C290`, `$C2C1`) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the camera `$3F:$3E` and its fraction `$3D` reported at the NMI's last step (`$80B0`) |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select while flying sets `$1B` bit 4 (`$96A5`): the next stage, as after a boss |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above.
- Objects: the hack does not move the game's spawn tests.
- The decoder reads `$00` (the state), `$19` (the stage, the record's key), `$3F:$3E` (the camera,
  placed against each row's own scroll) as the game writes them; checked in play: the left margin
  shows the terrain that scrolled off the screen, the right one the terrain coming, through stage 1
  and into stage 2.

## Appendices

### A. `src/wide.s`

```asm
; Gradius (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A stage scrolls right by itself ($98EE, half a pixel a frame) across the ring of two
; nametables; the game draws each column some 144 pixels past the screen's right edge. The
; margin decoder (wide_decode/gradius.rs) draws the right margin from the nametables and the left
; one from what the screen showed; the margin asked for is 120 pixels, which the columns ahead
; always cover. The objects (16-bit x, removed past the screen's left edge) stay on the original
; screen in this version.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

MAX_MARGIN      = 120           ; the columns ahead: 144 pixels past the screen's edge
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
CAMERA_FRAC     = $3D           ; the camera's fraction (256ths), $3E:$3F the camera
CAMERA          = $3E
SUBSTATE        = $1B           ; the gameplay's: $8x flying, bit 4 the next stage
PRESSED         = $05           ; the buttons pressed this frame ($20 Select)
MUSIC           = $ED02
NMI_END         = $8641

.segment "CODE"
.org $2000

; The NMI's music ($80A1, in place of JSR $ED02): the settings of the frame.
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
    JMP      MUSIC

; Smooth scrolling (the component smooth_scroll): the NMI's last step ($80B0, in place of JSR
; $8641): the camera ($3F:$3E) and its fraction ($3D) reported.
wide_smooth:
    LDA      CAMERA
    STA      REPORT + 1
    LDA      CAMERA + 1
    STA      REPORT + 2
    LDA      CAMERA_FRAC
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      NMI_END

; Level select (the component level_select): the gameplay state's test of the next stage ($96A5,
; in place of LDA #$10 / AND $1B). Select while flying ($1B = $8x) sets $1B bit 4, as the
; stage's end after its boss does ($9926: $1B = $90): the next stage, its start ($96CF).
wide_select:
    LDA      PRESSED
    AND      #$20
    BEQ      @game
    LDA      SUBSTATE
    AND      #$F0
    CMP      #$80
    BNE      @game
    LDA      SUBSTATE
    ORA      #$10
    STA      SUBSTATE
@game:
    LDA      #$10
    AND      SUBSTATE
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Gradius (USA) widescreen hack pack.

Usage: python -I tools/build.py <Gradius (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, CNROM (32 KiB of PRG, not bank-switched),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'Gradius (USA) widescreen'
SOURCE_CRC = 0x350D835E         # Gradius (USA), data without the iNES header
MAPPERS = (3,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's music
# (JSR $ED02): the frame's settings.
HOOKS = [
    (0x80A1, '20 02 ed', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack's code relies on: (address, length): the music and the NMI's end the
# hooks go on to, the stage's end test after the level select, the stage ends' table.
CHECKS = [(0xED02, 0x06), (0x8641, 0x06), (0x96A9, 0x06), (0x96CF, 0x1D)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: each touch that kills (an object $C1BF, an enemy's shot $C24B, an option's
    # $C290, the terrain $C2C1) goes on as when the shield takes it, the shield kept.
    ('invincible', 'Invincible', 'Invincible', [
        (0xC1BF, 'f0 15', 'f0 0c'),
        (0xC24B, '4c d6 c1', '4c 50 c2'),
        (0xC290, '4c d6 c1', '4c 95 c2'),
        (0xC2C1, '4c d6 c1', '4c c4 c2'),
    ]),
    # Level select: the gameplay state's test of the next stage (LDA #$10 / AND $1B).
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x96A5, 'a9 10 25 1b', lambda s: jsr(s['wide_select'])),
     ]),
    # Smooth scrolling: the NMI's last step (JSR $8641).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x80B0, '20 41 86', lambda s: jsr(s['wide_smooth'])),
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
