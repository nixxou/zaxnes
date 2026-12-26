# The Legend of Kage (USA): the widescreen hack

This document describes completely the modification of *The Legend of Kage (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

The background of the margins is the emulator's Kage margin decoder
(`zax-nes/src/wide_decode/kage.rs`). Studied from the owner's byte-identical disassembly
(`legendofkagewide/disasm`, its `HANDOFF.md` and `ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Legend of Kage, The (USA)*, CNROM, 32 KiB PRG, 16 KiB CHR-ROM, horizontal mirroring |
| Source data (iNES header excluded) | CRC-32 `BBED6E6E` |
| Pack | `legendofkage-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$88F9`); the main loop (`$817A`) waits for it, drawing a random
  number each pass (`$A52A`, `$0E`/`$0F`), and ends a stretch when `$D1` is set (`$81B2`: the
  next stretch, `$2C` its type: `$00` the forest, `$40` the wall, `$80` the climb, `$C0` the
  castle). Select there only waits for the button's release (`$818F`, `$81AF`).
- Horizontal mirroring: the ring holds one screen across. The forest is two nametables stacked,
  `$2000` (rows 0-23 from the map, 24-29 a ground of four columns repeated) and `$2800` above it
  (the tree tops); the game draws the column at the screen's edge from the map of the camera's
  screen (`$A1C4`, `$D49E`/`$D476` + 2 × screen, tiles `$D278`/`$D377`, attributes
  `$F8E7`/`$F8BF`). The forest has 20 screens; some screens' tree tops point into RAM (`$02C4`).
  The castle is five floors of three screens (`$A0C9`: `$E500`, attributes `$FDCE`, tiles
  `$E3EE`/`$E477`), the floor at the screen's top `$30`.
- The player's hit (`$9B58`, from the enemies' bodies, blades and shots): unless the crystal or
  the game's own invincibility protects him, he falls (`$4E` = `$80`), or, in the air, only drops.

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$890E` (`LDA #$07` / `STA $C6`) | the NMI's busy flag | `wide_nmi`: the frame's settings (margin up to 248), then the flag |

The margins are the decoder's. In the forest and the castle the rows come from the maps as the
game would draw them (each row only when most of its centre shows the map); past a map's ends
nothing is drawn, the ground's rows are the nametables' up to those ends. The wall and the climb
(patterns that repeat across the screen) keep the nametables.

The objects (removed past 256 pixels from the camera, `$9AD1`) stay on the original screen.

With M = 0 and the options off the game plays the same, with one timing difference: the main loop
draws a random number each pass while it waits for the NMI, and the hook's few cycles change how
many passes a frame has; the random sequence (the enemies' choices) differs from the first frames
on (`$0E`/`$0F`), as a console's would with another power-on timing. Every other byte follows from
it.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 1 | `invincible` | Invincible / Invincible | off | the player's hit (`$9B58`) ends at once |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$0106` bit 0 : `$0109` reported at the end of the NMI's commit (`$A4CA`) |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select in play ends the stretch as the game's own end does (`$81AF`: `$D1` = `$FF`, `$52` = 0); the next one follows |

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: invincible kept the lives over 3000
  frames among the enemies; Select went from the forest to the wall, the climb and the castle.
- Objects: the hack does not move the game's spawn tests.
- The decoder reads `$2C` (the stretch), `$C2` (the screen), `$30` (the castle's floor) and
  `$2E:$56` (the camera, placed against each row's own scroll) as the game writes them. Checked
  against the nametables: walking the whole forest (77 frames compared, every row of both
  nametables equal to the decoding) and through two castle floors (tiles and palettes equal).

### A. `src/wide.s`

```asm
; The Legend of Kage (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The game has horizontal mirroring: the ring holds one screen across. The margin decoder
; (wide_decode/kage.rs) draws the forest's horizontal stretches from the map in PRG-ROM (the
; trees and the paths, the ground's repeated rows from the nametables); the other stretches (the
; climbs, the castle) keep the nametables. The objects (removed past 256 pixels from the camera,
; $9AD1) stay on the original screen in this version.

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
DMA_PAGE        = $C6           ; the NMI's busy flag: the sprites' page, nonzero from the DMA on
SCREEN          = $C2           ; the screen: 0 the game
STATE           = $C9           ; 0 the game, $80 a transition, $FF the end
DYING           = $4E           ; nonzero while the player falls
ALIVE           = $46           ; bit 7: dead
FACING          = $52
STAGE_END       = $D1           ; nonzero: the main loop ends the stretch ($81B2)
SCROLL          = $0109         ; the scroll x
PPUCTRL_COPY    = $0106         ; bit 0 the nametable across
ENEMIES         = $C7F4         ; the enemies' update, the NMI's commit's end
WAIT_RELEASE    = $81A5         ; the main loop's wait for Select and Start released

.segment "CODE"
.org $2000

; The NMI ($890E, in place of LDA #$07 / STA $C6): the settings of the frame.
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
    LDA      #$07
    STA      DMA_PAGE
    RTS

; Smooth scrolling (the component smooth_scroll): the end of the NMI's commit ($A4CA, in place
; of JMP $C7F4): the scroll ($0106 bit 0 : $0109, whole pixels) reported.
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
    JMP      ENEMIES

; Level select (the component level_select): the main loop's Select ($81AF, in place of JMP
; $81A5). In play (the player standing, no transition) Select ends the stretch as the game's own
; end of it does ($A039: $D1 = $FF, $52 = 0): the main loop goes on to the next one ($81B2).
wide_select:
    LDA      SCREEN
    ORA      STATE
    ORA      DYING
    BNE      @wait
    LDA      ALIVE
    BMI      @wait
    LDA      #$FF
    STA      STAGE_END
    LDA      #$00
    STA      FACING
@wait:
    JMP      WAIT_RELEASE

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Legend of Kage (USA) widescreen hack pack.

Usage: python -I tools/build.py <Legend of Kage, The (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, CNROM (32 KiB of PRG, not bank-switched),
each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'The Legend of Kage (USA) widescreen'
SOURCE_CRC = 0xBBED6E6E         # Legend of Kage, The (USA), data without the iNES header
MAPPERS = (3,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's DMA page
# (LDA #$07 / STA $C6): the frame's settings.
HOOKS = [
    (0x890E, 'a9 07 85 c6', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack's code relies on: (address, length): the enemies' update the NMI's
# commit goes on to, the main loop's wait for the buttons released and its end of a stretch.
CHECKS = [(0xC7F4, 0x03), (0x81A5, 0x0D), (0x817A, 0x04), (0x81B2, 0x09)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the player's hit ($9B58, from the enemies, their blades and shots) ends at once.
    ('invincible', 'Invincible', 'Invincible', [
        (0x9B58, 'a5 54', '60 ea'),
    ]),
    # Level select: the main loop's Select (JMP $81A5), Select ending the stretch.
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x81AF, '4c a5 81', lambda s: jmp(s['wide_select'])),
     ]),
    # Smooth scrolling: the end of the NMI's commit (JMP $C7F4).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xA4CA, '4c f4 c7', lambda s: jmp(s['wide_smooth'])),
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
