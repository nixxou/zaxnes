# Castlevania II: Simon's Quest (USA): the widescreen hack

This document describes completely the modification of *Castlevania II: Simon's Quest (USA)* that
Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`castlevania2wide/disasm`, its `HANDOFF.md`
and `ram.inc`). Its note that the game has fixed rooms is not so: the towns, the roads and the
mansions scroll across (checked in play, below).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Castlevania II - Simon's Quest (USA)*, MMC1, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `C471E42D` |
| Pack | `castlevania2-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$C046`): the scroll (`$C0B8`: `$FD`, `$FC`, the nametable `$FF`
  bit 0), the sound (`$C079`), the frame (`$C07C`, `$C453`, skipped on a lag frame); the main
  loop (`$C03C`) waits for it, adding `$1D` to `$2E` each pass (a random number). `$2C` = 3 is
  the game.
- An area is a grid of whole screens: its header (`$70`, set at its load, `$D187`-`$D1AB`, read
  with PRG bank 2 mapped) starts with its screens across and down (`$D418`, `$D40C`). The camera
  across is `$54:$53`; the scroll stops at the area's first screen and at its last (`$841A`).
- The game draws each block of four columns 88 to 120 pixels past the edge it scrolls toward,
  over two frames each, into the ring of two nametables; entering an area it draws the screens
  around the camera.
- The life `$80` (the most `$81`) is lost through `$D354`/`$D356` (`A` or `$08` the loss): the
  marshes (`$8078`, `$807D`), the enemies' touches (bank 1, `$883C`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$C079` (`JSR $C0FB`) | the NMI's sound | `wide_nmi`: the frame's settings (margin up to 88, the extents), then the sound |
| `$D1AD` (`LDA $30` / `ASL A`) | the area's load, `$70` just set | `wide_area`: the header's address and its screens across kept, then the game's two instructions |

The margins are the ring's, 88 pixels a side (the block drawn ahead), limited to the area in the
game (`$2C` = 3) when the area kept is the one `$70` points to: the left extent is the camera's x
in its first screen (else the whole margin), the right one 256 − `$53` when the next screen is the
area's last, 0 in the last one. Outside the game no margin is shown.

The objects stay on the original screen.

With M = 0 and the options off the game plays the same, with one timing difference: the main loop
adds to its random number `$2E` each pass while it waits for the NMI, and the hook's few cycles
change how many passes a frame has; the random sequence differs from the first frames on, as a
console's would with another power-on timing. Every other byte follows from it.

There is no level select: the game is a world of towns, roads and mansions joined by its paths,
without stages to step through.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 1 | `invincible` | Invincible / Invincible | off | the life's loss returns at once (`$D356`): the enemies, their shots, the marshes |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$FF` bit 0 : `$FD` reported at the NMI's frame step (`$C07C`) |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: at night in Jova, walking among the
  zombies for 7000 frames, the life stayed full with invincible (without it Simon died).
- Objects: the hack does not move the game's spawn tests.
- The margins checked against the screen: each margin column of 475 frames walking Jova's four
  screens right then left, compared with what the screen showed there later: 6518 equal, 20
  differing, the bottom row of the columns of the first two frames after entering the town (the
  game still drawing it).

### A. `src/wide.s`

```asm
; Castlevania II: Simon's Quest (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; An area is a grid of whole screens, its size the first two bytes of its header ($70, read in
; PRG bank 2 by the game, $D418: the screens across, then down). The camera across is $54:$53;
; the game draws each block of columns 88 to 120 pixels past the edge it scrolls toward, into
; the ring of two nametables. The margins are the ring's, 88 pixels a side, limited to the area:
; its size is kept when the game loads the area's header ($D1AD, bank 2 mapped), with the
; header's address, so that another area's is never used.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
WV_AREA         = $3400         ; the kept area: its header's address (2 bytes), its screens across
WV_ACROSS       = WV_AREA + 2

.ifndef MAX_MARGIN
MAX_MARGIN      = 88            ; the block drawn ahead: 88 pixels past the edge at least
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
MODE            = $2C           ; 3: the game
AREA            = $70           ; the area's header (2 bytes)
CAMERA          = $53           ; the camera across, $54 its screen
CAMERA_SCREEN   = $54
SCROLL          = $FD           ; the scroll x, $FF bit 0 the nametable
PPUCTRL_COPY    = $FF
AREA_SET        = $30
SOUND           = $C0FB
FRAME           = $C453

.segment "CODE"
.org $2000

; The NMI's sound ($C079, in place of JSR $C0FB): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      MODE
    CMP      #$03
    BNE      @clock_set
    LDA      AREA
    CMP      WV_AREA
    BNE      @clock_set
    LDA      AREA + 1
    CMP      WV_AREA + 1
    BNE      @clock_set
    ; Left: the camera's x in the area (the whole margin past its first screen).
    LDA      CAMERA_SCREEN
    BEQ      @left_first
    LDA      #$FF
    BNE      @left
@left_first:
    LDA      CAMERA
@left:
    STA      WIDE_LEFT
    ; Right: what is left of the area past the screen's right edge.
    LDA      WV_ACROSS
    SEC
    SBC      CAMERA_SCREEN          ; screens from the camera's to the area's end
    BEQ      @right                 ; (0: past the area)
    CMP      #$01
    BEQ      @right_none            ; the last screen: the right edge is the area's
    CMP      #$02
    BNE      @right_free
    LDA      #$00                   ; the next screen is the last: 256 - camera
    SEC
    SBC      CAMERA
    BNE      @right
@right_free:
    LDA      #$FF
    BNE      @right
@right_none:
    LDA      #$00
@right:
    STA      WIDE_RIGHT
@clock_set:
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

; The area's load ($D1AD, in place of LDA $30 / ASL A; bank 2 mapped, $70 just set): its
; header's address and its screens across kept.
wide_area:
    LDA      AREA
    STA      WV_AREA
    LDA      AREA + 1
    STA      WV_AREA + 1
    LDY      #$00
    LDA      (AREA),Y
    STA      WV_ACROSS
    LDA      AREA_SET
    ASL      A
    RTS

; Smooth scrolling (the component smooth_scroll): the NMI's frame step ($C07C, in place of
; JSR $C453): the scroll the frame shows ($FF bit 0 : $FD, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      PPUCTRL_COPY
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      FRAME

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Castlevania II: Simon's Quest (USA) widescreen hack pack.

Usage: python -I tools/build.py <Castlevania II - Simon's Quest (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'Castlevania II: Simon\'s Quest (USA) widescreen'
SOURCE_CRC = 0xC471E42D         # Castlevania II - Simon's Quest (USA), data without the header
MAPPERS = (1,)
PRG_BANKS = 8

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's sound (JSR $C0FB): the frame's settings; the area's load (LDA $30 /
# ASL A after $70 is set): its size kept.
HOOKS = [
    (0xC079, '20 fb c0', lambda s: jsr(s['wide_nmi'])),
    (0xD1AD, 'a5 30 0a', lambda s: jsr(s['wide_area'])),
]
# The game's code the hack's code relies on: (place, length): the sound and the frame step the
# hooks go on to, the area's load and the size's read ($D418).
CHECKS = [(0xC0FB, 0x06), (0xC453, 0x06), (0xD187, 0x26), (0xD418, 0x10)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the life's loss ($D356, after STA $08 at $D354, or called alone by the enemies'
    # touches, bank 1 $883C) returns at once.
    ('invincible', 'Invincible', 'Invincible', [
        (0xD356, 'a5 80', '60 ea'),
    ]),
    # Smooth scrolling: the NMI's frame step (JSR $C453).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC07C, '20 53 c4', lambda s: jsr(s['wide_smooth'])),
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
