# Dragon Warrior (USA): the widescreen hack

This document describes completely the modification of *Dragon Warrior (USA)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the disassembly in `dragonwarriorwide/disasm` (`SOURCE.txt`): nmikstas's, which
rebuilds the ROM's four PRG banks byte for byte and names its RAM, routines and data.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Dragon Warrior (USA)* (PRG0), MMC1, 64 KiB PRG, 16 KiB CHR-ROM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `3B3F88F0` |
| Pack | `dragonwarrior-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in the fixed bank (3, at `$C000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC1: 16 KiB banks at `$8000`, bank 3 fixed at `$C000`. The maps' data, the overworld's rows
  and the block tables are in bank 0; the blocks' tiles in the fixed bank (`GFXTilesTbl`, its
  address at `$F5B3`: 5 bytes a block, its four tiles and its palette).
- The screen is drawn block by block (16 x 16 pixels) around the player: the player at map
  block `CharXPos`, `CharYPos` (`$3A`, `$3B`), shown at nametable block `NTBlockX`, `NTBlockY`
  (`$4A`, `$4B`) of a plane of two nametables side by side, 32 blocks across and 15 down. As the
  player steps, the game scrolls one block and draws the new row or column; the rest of the plane
  holds what was drawn before.
- `GetBlockID` (bank 0 `$AC17`) gives the block at a map position:
  - the overworld (map 1, 120 x 120 blocks): each row a list of runs, a byte the kind (high
    nibble) and its count less one (low nibble), the rows at `WrldMapPtrTbl` (`$A653`); a kind
    becomes a block through `WrldBlkConvTbl` (`$99E3`); water takes the shore of its four
    neighbours (`DoWtrConv`, `GenBlkConvTbl` `$99F0`); the rainbow bridge once made (`$CF` bit 3);
  - the other maps: two blocks a byte, the even one in the high nibble, their data at `$11`-`$12`;
    16 kinds in the towns and castles, 8 in the dungeons, through `GenBlkConvTbl` plus the map type
    (`$16`); a chest taken or a door opened (`$601C`, `$600C`) becomes bricks, as does the princess
    once saved; the stairs behind the Dragonlord's throne stay a force field until found;
  - past the map's edges, the map's boundary block (`$15`); on the overworld, water with the shore
    of the land beside it.
- How it is drawn (bank 0 `$A961`): in a dungeon (map type `$20`) a block farther from the player
  than the light (`$D0`) is black; in a town with covered areas (`$17`-`$18`, a nibble a block like
  the map) a covered block shows small tiles while the player is outside (`$19` = 0), and an
  uncovered one is black while the player is under cover.
- The NMI (`$FE67`) programs the MMC1 at `$FEE0` (`JSR DoMMC1`); the main loop waits for it at
  `$FF78`.

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/dragonwarrior.rs`) gives every tile of the margins from the
  game's map data, as `GetBlockID` and the drawing do, for every map: the overworld with its shores
  and edges, the towns with their covers, the dungeons dark beyond the light. A row is placed by
  its nametable row against the player's block, and checked against the centre (a step may leave
  the player's block and the nametables' a block apart); a row too little of which shows the map
  (the title, the name screen) keeps empty margins. The game's windows sit over the centre only;
  the margins show the map under them.
- **The frame's settings** (`wide_nmi`, `$FEE0` in place of `JSR DoMMC1`): the margin asked for
  (the host's, whole tiles), then the game's MMC1 programming. The extents stay as Zaxnes powers
  them on.

## 4. Options and aids

None: the hack only widens the view. With a margin of 0 the game is the original: `wide_nmi`
only sets the extension's register before the game's call.

## 5. Checks

- The decoder's model against the nametables (the game's own drawing): in the throne room and on
  the overworld, every tile the windows do not cover the same (960 of 960 tiles while walking
  left, up and right on the overworld, the menu windows the only differences elsewhere).
- The overworld walked from Tantegel's gate left, up, right and down (M = 128): the margins go on
  from the centre, forests, hills, mountains and the shores of the water.
- The throne room: the margins show the castle's boundary block.
- Dragon Warrior (USA) (Rev 1), data CRC `2545214C`: its bank 0 differs in 2 bytes (``), its text bank
  more, the map data, the tables and the fixed bank are the same: it takes the same pack and decoder.

### A. `src/wide.s`

```asm
; Dragon Warrior (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are not the nametables': Zaxnes' decoder for this game
; (rust/crates/zax-nes/src/wide_decode/dragonwarrior.rs) builds the blocks around the screen from
; the game's own map data, as its GetBlockID does. The hack's code only asks for the margin; the
; extents stay as Zaxnes powers them on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

DO_MMC1         = $FDF4         ; the NMI's MMC1 programming

.segment "CODE"
.org $2000

; The NMI's MMC1 programming ($FEE0, in place of JSR DoMMC1): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    JMP      DO_MMC1

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Dragon Warrior (USA) widescreen hack pack.

Usage: python -I tools/build.py <Dragon Warrior (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (4 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/dragonwarrior.rs), from the game's map data.
"""

NAME = 'Dragon Warrior (USA) widescreen'
SOURCE_CRC = 0x3B3F88F0         # Dragon Warrior (USA), PRG0, data without the header
MAPPERS = (1,)
PRG_BANKS = 4

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's MMC1 programming (JSR DoMMC1): the frame's settings.
HOOKS = [
    (0xFEE0, '20 f4 fd', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): DoMMC1, which the hook goes on to.
CHECKS = [(0xFDF4, 0x06)]
# The aids: (component, label, label_fr, hooks).
AIDS = []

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
