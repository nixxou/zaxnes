# The Legend of Zelda (USA): the widescreen hack

This document describes completely the modification of *The Legend of Zelda (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

Studied from the disassembly in `zelda1wide/disasm` (`SOURCE.txt`): aldonunez's, which rebuilds the
ROM byte for byte and names its RAM, its routines and its data.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Legend of Zelda, The (USA)* (PRG0), MMC1, 128 KiB PRG, CHR-RAM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `3FE272FB` |
| Pack | `zelda1-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (7, at `$C000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC1: 16 KiB banks at `$8000`, bank 7 fixed at `$C000`. At power-on the game copies the code of
  PRG bank 1 from `$A500` to PRG-RAM `$6C90`-`$7EFF` (`CopyCommonCodeToRam`) and runs it there,
  Link's and the monsters' code among it; PRG bank 6's data goes to `$67F0`.
- The game runs all of its frame in the NMI (`IsrNmi`, bank 7): the OAM's DMA, the PPU buffer, the
  wait for sprite 0 under the status bar, the scroll, the timers, the buttons, the random values,
  the sound (`$E561`, `JSR DriveAudio`, bank 0 mapped just before), then the mode's update
  (`$E570`, `JSR UpdateMode`). The main loop (`$E45B`) jumps to itself.
- The overworld is a grid of 16 x 8 screens (the room `$EB` = 16 y + x, the level `$10` = 0), one
  shown at a time: as Link walks off an edge the next screen is drawn into the other nametable of
  the ring, a column at a time across, a row at a time up or down. The status bar is nametable
  rows 0-7, the playfield rows 8-29.
- A room's screen is built from its data in PRG-RAM and bank 5 (`LayoutRoomOW`, `$A9F7`): its
  attribute D (`$69FE` + room) & `$7F` picks one of the layouts (16 column descriptors); a
  descriptor picks a column table (`$6827`) and a column in it; a column is 11 squares, each 4
  tiles (`$A97C`, `$A9B4`). Its attributes A and B (`$687E`, `$68FE`) give the outer and inner
  palettes; a room whose secret was found (its world flag's bit 7) shows stairs and caves.
- A hit on Link goes through `Link_BeHarmed` (PRG-RAM `$7B4F`, from bank 1 `$B3BF`): the hurt
  sound, the damage (`$0D:$0E`) halved for each ring (`$7B5B`, `LDY InvRing`), taken from the
  partial heart and the hearts, Link dying when none is left.

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/zelda1.rs`) builds, for each row of the playfield, the
  screens left and right of the one the centre shows from the game's own room data, as
  `LayoutRoomOW` builds a screen (the 112 screens of the overworld checked against the game's tile
  map). It finds the row's place by matching the centre against the room in play and its
  neighbours, so the margins follow the scrolling from one screen to the next, across and down.
  Past the grid's edges, in the status bar, in the dungeons, the caves and the menus the margins
  stay empty.
- **The frame's settings** (`wide_nmi`, `$E561` in place of `JSR DriveAudio`): the margin asked
  for (the host's, whole tiles), the overclock (`no_slowdown`), then the game's sound. The
  extents stay as Zaxnes powers them on, the decoder limiting what it shows.
- **Invincible** (`wide_update`, `$E570` in place of `JSR UpdateMode`, only with the aid on):
  `Link_BeHarmed` runs from PRG-RAM, so a hook in the ROM would never be seen once the game has
  copied its code. For the update's time only, the copy's `LDY InvRing` (`$7B5B`) becomes
  `JSR wide_harm`, which makes the damage 0 and reads the ring's level as the game does (the
  `BEQ` after it kept); the game's three bytes are written back as soon as the update returns,
  before the NMI ends. A savestate is made at the game's wait, after the NMI: it never holds the
  hack's bytes, nor does the battery file.

## 4. Options and aids

| Bit | Key | Label | Default | Places |
|---|---|---|---|---|
| 0 | `invincible` | Invincible | off | `$E570` (`JSR UpdateMode`): `wide_update`; a hit deals no damage (the push back and the sound stay the game's) |
| 1 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006` = 255 in `wide_nmi`: nearly a frame more of CPU time |

With every option off or a margin of 0 the game is the original: `wide_nmi` only sets the
extension's registers before the game's sound.

## 5. Checks

- The decoder: the 112 screens of the overworld built by the decoder's model and compared with
  the game's own tile map, each screen reached from the start; the margins across a scroll left,
  right, up and down, continuous with the centre. During a scroll up or down a row being drawn may
  show empty margins for a frame.
- Invincible: Link walked into the octoroks of the screens above the start for 2400 frames: off,
  he loses his hearts and dies; on, the hearts stay full, and the copy's bytes at `$7B5B` are the
  game's at every frame's end.
- Off: the RAM and PRG-RAM the same as the game without the pack at frames 800 and 1600 of that
  walk, with a margin of 0 and of 128 and every option off.

### A. `src/wide.s`

```asm
; The Legend of Zelda (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The overworld is a grid of 16 x 8 screens, one shown at a time, the next one drawn into the
; other nametable as Link walks off an edge. The margins are not the nametables': Zaxnes' decoder
; for this game (rust/crates/zax-nes/src/wide_decode/zelda1.rs) builds the screens left and right
; of the one the centre shows from the game's own room data, as the game's LayoutRoomOW does, and
; leaves the margins empty past the grid's edges, in the dungeons, the caves and the menu. So the
; hack's code only asks for the margin and the frame's extra CPU time; the extents stay as
; Zaxnes powers them on (the whole margin), the decoder limiting what it shows.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $02           ; no_slowdown

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef NO_SLOWDOWN_LINES
NO_SLOWDOWN_LINES = 255
.endif

; The game.
DRIVE_AUDIO     = $9825         ; bank 0, mapped by the NMI just before
DAMAGE_LOW      = $0E           ; Link_BeHarmed's damage: [0E] low, [0D] high
DAMAGE_HIGH     = $0D
INV_RING        = $0662

.segment "CODE"
.org $2000

; The NMI's sound ($E561, in place of JSR DriveAudio; bank 0 mapped): the settings of the frame.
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
    LDA      #NO_SLOWDOWN_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      DRIVE_AUDIO

; Invincible (the component invincible). Link_BeHarmed is in the code the game copies from PRG
; bank 1 ($A500) to PRG-RAM ($6C90) at power-on, so its bytes are patched in PRG-RAM, and only
; while the frame's update runs (the NMI's JSR UpdateMode, $E570): the game's bytes are back
; before the NMI returns, so a savestate (made at the game's wait) and the battery file never
; hold them. In place of LDY InvRing ($7B5B, the BEQ after it kept): the damage made 0, so that no
; heart is lost, the push back and the sound kept; the ring's level read as the game does.
UPDATE_MODE     = $EB30
HARM_RING       = $7B5B         ; LDY InvRing in Link_BeHarmed's PRG-RAM copy

wide_update:
    LDA      #$20               ; JSR wide_harm
    STA      HARM_RING
    LDA      #<wide_harm
    STA      HARM_RING + 1
    LDA      #>wide_harm
    STA      HARM_RING + 2
    JSR      UPDATE_MODE
    LDA      #$AC               ; LDY InvRing again
    STA      HARM_RING
    LDA      #<INV_RING
    STA      HARM_RING + 1
    LDA      #>INV_RING
    STA      HARM_RING + 2
    RTS

wide_harm:
    LDA      #$00
    STA      DAMAGE_LOW
    STA      DAMAGE_HIGH
    LDY      INV_RING
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Legend of Zelda (USA) widescreen hack pack.

Usage: python -I tools/build.py <Legend of Zelda, The (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/zelda1.rs), from the game's room data.
"""

NAME = 'The Legend of Zelda (USA) widescreen'
SOURCE_CRC = 0x3FE272FB         # Legend of Zelda, The (USA), PRG0, data without the header
MAPPERS = (1,)
PRG_BANKS = 8

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's sound (JSR DriveAudio, bank 0 just mapped): the frame's settings.
HOOKS = [
    (0xE561, '20 25 98', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the sound the hook goes on to (bank 0),
# the update, Link_BeHarmed's LDY InvRing / BEQ (bank 1, copied to $7B5B).
CHECKS = [((0, 0x9825), 0x06), (0xEB30, 0x06), ((1, 0xB3CB), 0x05)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: Link_BeHarmed runs from the game's PRG-RAM copy of bank 1's code; the NMI's
    # update (JSR UpdateMode) is wrapped so that its LDY InvRing calls the hack's code for that
    # time only, the damage made 0 there (no heart lost, the push back kept).
    ('invincible', 'Invincible', 'Invincible', [
        (0xE570, '20 30 eb', lambda s: jsr(s['wide_update'])),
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
