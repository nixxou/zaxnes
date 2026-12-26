# Double Dragon II: The Revenge (USA): the widescreen hack

This document describes completely the modification of *Double Dragon II: The Revenge (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the disassembly in `dd2wide/disasm` (`SOURCE.txt`): cyneprepou4uk's, of the Japanese
build, which rebuilds that ROM byte for byte and names its RAM and routines; the USA build has the
same fixed bank, mission and screen tables where the hack and the decoder read them (checked in
its bytes).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Double Dragon II - The Revenge (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `13C774DD` |
| Pack | `dd2-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in the fixed bank (`$E000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC3: `$C000`-`$FFFF` fixed (the last 16 KiB), the screens' data in 16 KiB banks at `$8000`.
- A mission (`ram_mission_id_hi`, `$0422`) is a grid of screens 4 wide: its screen numbers at the
  address of `tbl_C933` (a word a mission; a grid ends where the next one starts, the last at
  `sub_C997`). `sub_C8AD` finds the screen at a position: the column of 256 pixels, the row of
  240 (`sub_C8FE` divides the y by 240).
- A screen's entry is 10 bytes at `tbl_C9D8` + 10 x its number: the address of its 30 rows'
  addresses, the address of its 64 attribute bytes, its palette, its 4 background CHR banks and
  the 16 KiB PRG bank of its data. A still screen (the chopper, the undersea base's end, the trap
  rooms) has no attribute address: the game draws it whole from CHR-ROM (`sub_CD20`, its bank
  byte's bit 7) and does not scroll it.
- A row is 32 tiles; the attribute bytes are a nametable's (`sub_C1D9` writes a column of tiles,
  `sub_C326` its attribute bits).
- The camera is at `$D0`-`$D3` (x, then y). The game scrolls a plane of two nametables one above
  the other (horizontal mirroring): a column `c` at column `c` mod 32, an even screen row's rows
  in the lower nametable (`$2800`), an odd one's in the upper; the status bar is drawn under the
  playfield from a raster split.
- The NMI ends with `JSR $D0A0` at `$EC1E`; a mission's main loop waits at `$EDD9`.

## 3. The hack

- **The margins** are not the nametables' (they would repeat the screen): Zaxnes' margin decoder
  for this game (`rust/crates/zax-nes/src/wide_decode/dd2.rs`) gives every tile of the margins
  from the mission's screens as the game draws them: their rows of tiles and their attribute
  bytes. A row is placed by its nametable row against the camera, and checked against the centre:
  a row too little of which shows the screen (the status bar, the title, a still screen) keeps
  empty margins. Past the mission's screens the margins show the backdrop.
- **The frame's settings** (`wide_nmi`, `$EC1E` in place of `JSR $D0A0`): the margin asked for
  (the host's, whole tiles), then the game's call. The extents stay as Zaxnes powers them on.

## 4. Options and aids

None: the hack only widens the view. With a margin of 0 the game is the original: `wide_nmi`
only sets the extension's register before the game's call.

## 5. Checks

- The model against the nametables (the game's own drawing), mission 1 at camera x `$E8`: every
  tile of the 24 playfield rows the same, 762 of 768 attribute quarters the same (the others in
  the column the game was drawing).
- Played (M = 128): mission 1 walked right while fighting, the camera from `$E8` to `$FF`: the
  margins show the screen before and the one after, the buildings, the fence, the rooftop.

### A. `src/wide.s`

```asm
; Double Dragon II: The Revenge (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': the game scrolls a plane one nametable wide (horizontal
; mirroring), so they would repeat the screen. Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dd2.rs) builds them from the game's own screen data: the
; mission's screens, their rows of tiles and their attribute bytes. The hack's code only asks
; for the margin; the extents stay as Zaxnes powers them on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

FRAME_END       = $D0A0         ; the NMI's last call

.segment "CODE"
.org $2000

; The NMI's last call ($EC1E, in place of JSR $D0A0): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    JMP      FRAME_END

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Double Dragon II: The Revenge (USA) widescreen hack pack.

Usage: python -I tools/build.py <Double Dragon II - The Revenge (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, the
last fixed at $E000). A hook's place is written here as an 8 KiB bank and a CPU address; the pack
counts in 16 KiB banks, of which only the low 14 bits of the address are the offset, so an 8 KiB
bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its
size. The margins are the decoder's (Zaxnes, wide_decode/dd2.rs), from the game's screen data.
"""

NAME = 'Double Dragon II: The Revenge (USA) widescreen'
SOURCE_CRC = 0x13C774DD         # Double Dragon II - The Revenge (USA), data without the header
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's last call (JSR $D0A0): the frame's
# settings.
HOOKS = [
    (0xEC1E, '20 a0 d0', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the routine the hook goes on to.
CHECKS = [((0x0E, 0xD0A0), 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = []

# ---------------------------------------------------------------------------------------------
# The builder (MMC3: places in 8 KiB banks, the pack's in 16 KiB ones).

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


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if not isinstance(place, tuple):
        assert place >= 0xE000, hex(place)
        place = (FIXED, place)
    return place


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
