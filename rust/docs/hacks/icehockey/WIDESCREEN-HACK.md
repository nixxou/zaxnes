# Ice Hockey (USA): the widescreen hack

This document describes completely the modification of *Ice Hockey (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `icehockeywide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: its game
state numbers are wrong, section 2).

**Partial.** The rink is widened; the skaters and the puck are not drawn in the margins yet
(section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Ice Hockey (USA)*, NROM, 32 KiB PRG, 8 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `AE64CA77` |
| Pack | `icehockey-widescreen.zxpk` (format 2, NTSC, NROM) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), two calls of the NMI patched; nothing in the game's free space |

## 2. The game

- NROM: the game's code at `$8000` (the NMI `$805A`, the reset `$8000`), the camera, sprites and
  sound at `$C000`.
- The game runs in its NMI: sprite DMA, the scroll (`$8171`: `$FD` across, `$0574` down), the pads
  (`JSR $82F9` at `$808A`), the state's work (`$8359`), last `JSR $F900` (`$8108`). The main loop
  (`$8050`-`$8058`) only clears `$07` and jumps to itself.
- The rink is 512 pixels wide, drawn whole in the two nametables side by side; the camera `$FD`
  (0-255) follows the puck (`$C606`) and never goes past either end. The state `$08` is 0 at the
  title, the menus and the line-ups (the disassembly's notes give `$0B`-`$15` for play: the probe
  shows 3 in the attract game), 2 and up with the rink on screen.
- The skaters and the puck have world positions in units of 2 pixels (the puck `$21`/`$22`, the
  skaters `$AC`); the sprites are placed at 2 x x - `$FD` (`$A148`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/icehockey.rs`): the rink's columns the screen does not
  show, from the nametables where the game drew them (world column 0-63 = plane column 0-63, with
  their attribute bits), and nothing past the boards. Only with the rink on screen (`$08` from
  2).
- **The frame's settings** (`wide_nmi`, `$808A` in place of `JSR $82F9`): the margin asked for (the
  host's, whole tiles, up to 248) and the CPU time, then the game's call. The main loop only
  waits, so these cycles change nothing of the game.
- **No slowdown** (`no_slowdown`, on): overclock 255; the main loop is declared as the wait
  (`$8050`-`$8058`), so the overclock stops there.
- **Smooth scrolling** (component `smooth_scroll`): at the NMI's last call (`$8108`, in place of
  `JSR $F900`), the frame's logic done, the rink's scroll is reported.

Not here, for this game:
- the skaters and the puck in the margins (A2): their world positions are already 9 bits; the
  sprite builder (`$A148`) drops those off the screen; the place to give them their high byte;
- A3-A6: not applicable to a hockey game (no spawns, the players' shots are the game);
- invincible (A7) and a level select (A10): not applicable (a sport; the teams and the speed are
  chosen in the game's menus).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the rink's scroll reported to Zaxnes |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after 3000 frames of the attract game, but for dead stack bytes (`$01FC`-`$01FE`,
what an NMI pushed when it interrupted the wait at another of its instructions).

## 5. Checks

All the checks below ran in the attract game: the probe did not start a real game from the
menus. A played game is still to be checked in the app.

- The margins in the attract game: past the left boards nothing, right of the screen the rink's
  other half as the game drew it; the title and the menus keep empty margins.
- Smooth scrolling (`SMOOTHLOG`, the attract game, M = 128): 171 moving frames, the reported camera
  the playfield's scroll on all (offset 0).
- Parity: section 4.
- Other builds: the European build is left for the end (A12).

### A. `src/wide.s`

```asm
; Ice Hockey (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/icehockey.rs): the rink the
; game draws whole in its two nametables. The game runs in its NMI ($805A); the main loop ($8050)
; only waits (it clears $07 and jumps to itself), so code in the NMI changes nothing of the game.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
READ_PADS       = $82F9         ; the NMI's pad reading
NMI_LAST        = $F900         ; the NMI's last call (its logic done)
CAMERA          = $FD           ; the rink's scroll across (0-255)

.segment "CODE"
.org $2000

; The NMI's pad reading ($808A, in place of JSR $82F9): the settings of the frame (the margin
; asked for, the host's, whole tiles; the CPU time), then the game's call.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @clock
    LDA      #$FF
@clock:
    STA      WIDE_OVERCLOCK
    JMP      READ_PADS

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($8108, in place of
; JSR $F900), the frame's logic done: the rink's scroll the next frame shows.
wide_smooth:
    LDA      CAMERA
    STA      REPORT + 1
    LDA      #$00
    STA      REPORT + 2
    LDA      #$01                   ; x
    STA      REPORT
    JMP      NMI_LAST

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Ice Hockey (USA) widescreen hack pack.

Usage: python -I tools/build.py <Ice Hockey (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, NROM (32 KiB of PRG: two 16 KiB halves,
$8000 and $C000), CHR-ROM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/icehockey.rs), the rink from the nametables.
"""

NAME = 'Ice Hockey (USA) widescreen'
SOURCE_CRC = 0xAE64CA77         # Ice Hockey (USA), data without the header
BUILDS = {
    0xAE64CA77: (NAME, 'ntsc'),
}
REGION = 'ntsc'
MAPPERS = (0,)
PRG_BANKS = 2                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# $C000-$FFFF, or (half, address) for $8000-$BFFF (half 0). The NMI's pad reading (JSR $82F9):
# the frame's settings (no_slowdown's bit read by the code).
HOOKS = [
    ((0, 0x808A), '20 f9 82', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the NMI's calls around the hook, the pad
# reading, the main loop's wait.
CHECKS = [((0, 0x8082), 0x08), ((0, 0x808D), 0x04), ((0, 0x82F9), 0x04), ((0, 0x8050), 0x09),
          ((0, 0x810B), 0x06), ((1, 0xF900), 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Smooth scrolling: the NMI's last call (JSR $F900), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        ((0, 0x8108), '20 00 f9', lambda s: jsr(s['wide_smooth'])),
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
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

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
    global NAME, REGION
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Ice Hockey'
    NAME, REGION = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
