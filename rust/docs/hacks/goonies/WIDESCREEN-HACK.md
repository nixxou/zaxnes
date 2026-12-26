# The Goonies (Japan): the widescreen hack

This document describes completely the modification of *The Goonies (Japan)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`goonieswide/disasm`, its `HANDOFF.md` and
`ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Goonies (Japan)*, mapper 87, 32 KiB PRG, 16 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `E6DF6616` |
| Pack | `goonies-widescreen.zxpk` (format 2, NTSC, mapper 87) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$808F`): the status bar, a sprite 0 split, the playfield's scroll
  (`$8400`: `$18`, the nametable `$80` bit 0, `$80E6`), the sound (`$80F8`), then the game logic
  (`$8104`, `$8158`, skipped on a lag frame); the main loop (`$8076`) waits for it, going through
  its tasks (`$0D`).
- The camera is `$80:$18`: the screen `$80` and the scroll in it. A zone is a run of whole screens:
  the scroll stops at its first screen (`$CC19`, the list `$D79E`) and at its last (`$CE43`, the
  list `$D783`). On entering a zone the game draws the whole ring of two nametables; while it
  scrolls it draws the next block of four columns 88 to 120 pixels past the edge it scrolls toward
  (`$CBEB`, `$CC4E`, three frames a block, `$BD1F`). Some things are drawn into the background
  later, as they come in (doors, ladders, bombs), 20 to 50 pixels past the screen's edge.
- The life `$A0` (0-23, `$FF` dead) changes through `$9F` (`$BE36`): bit 7 a loss, else a gain.

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$80F8` (`JSR $F201`) | the NMI's sound | `wide_nmi`: the frame's settings (margin up to 88, the extents), then the sound |

The margins are the ring's, 88 pixels a side (the block drawn ahead), limited to the zone in play
(`$00` = 5): the left extent is the scroll `$18` when the camera is in the zone's first screen
(else the whole margin), the right one 256 − `$18` when the next screen is the zone's last, 0 in
the last one. Outside the game no margin is shown. The things drawn into the background as they
come in appear there 20 to 50 pixels past the original screen's edge, as the game draws them.

The objects stay on the original screen.

With M = 0 and the options off the game plays the same: 2000 frames walking, climbing down and
punching, the RAM equal to the unpatched game's at each of 40 frames but the main loop's task
index `$0D` (which task a frame's NMI interrupts: the hook's few cycles move it).

There is no level select in this version: the game goes from one stage to the next through its
doors and keys, the stage `$A3` following from the camera's screen (`$CA93`, `$D7CC`), with no
entry of its own to start a stage from.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 1 | `invincible` | Invincible / Invincible | off | the life's losses skipped, its gains kept (`$BE40`: `BMI` to the change's end) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$80` bit 0 : `$18` reported before the NMI's game logic (`$8104`) |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: invincible kept the life full over
  3000 frames among the rats (without it the life fell to 5).
- Objects: the hack does not move the game's spawn tests.
- The margins checked against the screen: each margin column of 200 frames (walking right then
  left across the first zone) compared with what the screen showed there later; the blocks equal,
  the differences only the things drawn as they come in (above).

### A. `src/wide.s`

```asm
; The Goonies (Japan) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's own tables). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A zone is a run of whole screens (the camera $80:$18, the screen $80 and the scroll $18); the
; game draws its columns into the ring of two nametables 32 pixels at a time, the block 88 to
; 120 pixels past the edge it scrolls toward ($CBEB, $CC4E), and the whole ring when it enters
; the zone. The margins are the ring's, 88 pixels a side, limited to the zone: its first screen
; is the last entry of $D79E not past the camera's (the game's left stop, $CC19), its last the
; first entry of $D783 not before it (the right stop, $CE43). The objects stay on the original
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

.ifndef MAX_MARGIN
MAX_MARGIN      = 88            ; the block drawn ahead: 88 pixels past the edge at least
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
STATE           = $00           ; 5: the game
SCREEN          = $80           ; the camera's screen
SCROLL          = $18           ; the camera's x in its screen
ZONE_FIRST      = $D79E         ; the zones' first screens, $FF ending the list
ZONE_LAST       = $D783         ; the zones' last screens, $FF ending the list
SOUND           = $F201
LOGIC           = $8158

.segment "CODE"
.org $2000

; The NMI's sound ($80F8, in place of JSR $F201): the settings of the frame.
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
    LDA      STATE
    CMP      #$05
    BNE      @clock_set
    ; The zone's first screen: the last entry not past the camera's.
    LDX      #$FF
@first:
    INX
    LDA      ZONE_FIRST,X
    CMP      #$FF
    BEQ      @first_end
    CMP      SCREEN
    BCC      @first
    BEQ      @first
@first_end:
    DEX
    BMI      @left_free             ; none: no stop
    LDA      ZONE_FIRST,X
    CMP      SCREEN
    BNE      @left_free             ; a screen or more before: the whole margin
    LDA      SCROLL
    BCS      @left                  ; (carry set by the equal compare)
@left_free:
    LDA      #$FF
@left:
    STA      WIDE_LEFT
    ; The zone's last screen: the first entry not before the camera's.
    LDX      #$FF
@last:
    INX
    LDA      ZONE_LAST,X
    CMP      #$FF
    BEQ      @right_free
    CMP      SCREEN
    BCC      @last
    BEQ      @right_none            ; the last screen: the right edge is the zone's
    SEC
    SBC      SCREEN
    CMP      #$01
    BNE      @right_free
    LDA      #$00                   ; the next screen is the last: 256 - scroll
    SEC
    SBC      SCROLL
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

; Smooth scrolling (the component smooth_scroll): the NMI's game logic ($8104, in place of
; JSR $8158): the scroll the frame shows ($80 bit 0 : $18, whole pixels) reported.
wide_smooth:
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCREEN
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      LOGIC

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Goonies (Japan) widescreen hack pack.

Usage: python -I tools/build.py <Goonies (Japan).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, mapper 87 (32 KiB of PRG, not
bank-switched), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'The Goonies (Japan) widescreen'
SOURCE_CRC = 0xE6DF6616         # Goonies (Japan), data without the iNES header
MAPPERS = (87,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's sound
# (JSR $F201): the frame's settings.
HOOKS = [
    (0x80F8, '20 01 f2', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack's code relies on: (address, length): the sound and the game logic the
# hooks go on to, the zones' tables (first and last screens), the life's change's end.
CHECKS = [(0xF201, 0x06), (0x8158, 0x06), (0xD783, 0x36), (0xBE82, 0x05)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the life's change ($BE36, $9F) skips a loss (bit 7) as when none is pending.
    ('invincible', 'Invincible', 'Invincible', [
        (0xBE40, '30 12', '30 40'),
    ]),
    # Smooth scrolling: the NMI's game logic (JSR $8158).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x8104, '20 58 81', lambda s: jsr(s['wide_smooth'])),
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
