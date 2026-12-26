# Crystalis (USA): the widescreen hack

This document describes completely the modification of *Crystalis (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `crystaliswide/disasm` (`SOURCE.txt`): the crystalisdisassembly
project's, which rebuilds the ROM bank by bank (16 KiB PRG banks, the fixed code in
`crystalis_prg_0xF.asm`), with the game's area data checked against the nametables.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Crystalis (USA)*, MMC3, 256 KiB PRG, 128 KiB CHR-ROM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `1335CB05` |
| Pack | `crystalis-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in the fixed bank (`$E000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC3: 8 KiB banks, `$C000`-`$FFFF` fixed (the code of `crystalis_prg_0xF.asm`).
- An area (`$6C`) is a grid of screens. Its header is at the address of the area table (PRG
  `$14300`, two bytes an area; the addresses are of the bank pair at PRG `$14000`, CPU
  `$8000`-`$BFFF`). Its first word leads to the layout: music, width less one, height less one,
  animation, extended screens (the houses' single screens), then the screens row by row. Its
  second word leads to the graphics: three palettes, the tileset (`$80`-`$AC`, the tileset index
  bits 2-6) and its effects page. Its fifth word lists its flags, pairs of a flag and a screen.
- The game keeps the area's screens at `$6300` (8 a row) and, a byte a row and a bit a column,
  the screens whose flag of `$64C0` is set at `$62F0`.
- A screen is 16 x 15 metatiles of 16 x 16 pixels at PRG `screen * $100` (bank `screen >> 5` at
  `$A000`, page `screen & $1F`, `$9A55` in PRG bank `$0D`). A metatile's four tiles are in the
  tileset's four tables of `$100` bytes (PRG `$10000 + index * $400`: top left, top right,
  bottom left, bottom right), its palette two bits of the tileset's attribute table (PRG
  `$13000 + index * $40`, four metatiles a byte, the first in the low bits).
- On a screen whose bit is set, a metatile whose effects byte (PRG bank 9 at `$A000`, the
  effects byte the page) has bit 3 shows the tileset's alternate instead (PRG
  `$13E00 + index * $20`; bank `$0D` `$9A99`-`$9AB7`): a wall gone, a door opened.
- The NMI (`$F3B6`) copies the camera to `$07D8`-`$07DB` (x in pixels, y in screens of 240
  lines and the line in the screen) for the frame, and ends with `JSR $F6AD` at `$F417`; the main
  loop waits for it at `$C900`.
- The game scrolls one nametable 32 tiles wide (horizontal mirroring) that holds the area's tile
  row `r` at row `r` mod 30 and column `c` at column `c` mod 32; the status bar is in the other
  one (`$2B00`), shown from a raster split. The game hides the leftmost 8 pixels, where it keeps
  the column it draws next.

## 3. The hack

- **The margins** are not the nametables' (they would repeat the screen): Zaxnes' margin decoder
  for this game (`rust/crates/zax-nes/src/wide_decode/crystalis.rs`) gives every tile of the
  margins from the area's data as the game draws it: its screens (`$6300`), their metatiles, the
  alternates of the swapped screens, the tileset's tiles and palettes. A row is placed by its
  nametable row against the camera, and checked against the centre: a row too little of which
  shows the map (the title, a change of area) keeps empty margins; a row under a dialog keeps the
  map in its margins when a row 8 or 12 tiles away shows it. The status bar keeps empty margins.
  Past the area's edges there is nothing: the margins show the backdrop, as do the houses' single
  screens. The masked leftmost column is decoded too (the status bar's is the backdrop).
- **The frame's settings** (`wide_nmi`, `$F417` in place of `JSR $F6AD`): the margin asked for
  (the host's, whole tiles), then the game's call. The extents stay as Zaxnes powers them on.

## 4. Options and aids

None: the hack only widens the view. With a margin of 0 the game is the original: `wide_nmi`
only sets the extension's register before the game's call.

## 5. Checks

- The model against the nametables (the game's own drawing): Leaf (area 2, 2 x 2 screens) and the
  Valley of Wind (area 3, 5 x 7) at their cameras, every tile of the rows the game had drawn the
  same; the attribute bits of 13 metatile rows of Leaf the same as the tileset's table.
- Played (M = 128): Leaf walked up and right, the Valley of Wind walked up and left: the margins
  go on from the centre, mountains, forests, the village's houses and walls; past Leaf's right
  edge the backdrop. The title keeps plain margins.

### A. `src/wide.s`

```asm
; Crystalis (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': the game scrolls one nametable 32 tiles wide (horizontal
; mirroring), so they would repeat the screen. Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/crystalis.rs) builds them from the game's own map data:
; the area's screens, their metatiles, the tileset's tiles and palettes. The hack's code only asks
; for the margin; the extents stay as Zaxnes powers them on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

FRAME_END       = $F6AD         ; the NMI's last call

.segment "CODE"
.org $2000

; The NMI's last call ($F417, in place of JSR $F6AD): the settings of the frame.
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
"""Builds the Crystalis (USA) widescreen hack pack.

Usage: python -I tools/build.py <Crystalis (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, the
last fixed at $E000). A hook's place is written here as an 8 KiB bank and a CPU address; the pack
counts in 16 KiB banks, of which only the low 14 bits of the address are the offset, so an 8 KiB
bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its
size. The margins are the decoder's (Zaxnes, wide_decode/crystalis.rs), from the game's map data.
"""

NAME = 'Crystalis (USA) widescreen'
SOURCE_CRC = 0x1335CB05         # Crystalis (USA), data without the header
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's last call (JSR $F6AD): the frame's
# settings.
HOOKS = [
    (0xF417, '20 ad f6', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the routine the hook goes on to.
CHECKS = [(0xF6AD, 0x04)]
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
