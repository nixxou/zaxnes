# Life Force (USA): the widescreen hack

This document describes completely the modification of *Life Force (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `lifeforcewide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used).

**Partial.** The horizontal stages have their margins; the vertical stages keep empty margins,
and the enemies, the invincibility and a level select are not done (section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Life Force (USA)*, UNROM, 128 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `C4BC85A2` |
| Pack | `lf-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector and two calls of the NMI in the fixed bank (`$C000`); nothing in the game's free space |

## 2. The game

- UNROM: 8 banks of 16 KiB, the last fixed at `$C000`; the engine is all in it, the stages' data
  in the others (`$30` the stage, 0-5).
- The game runs in its NMI (`$E76B`): sprites, PPU, the rendering's set-up (`JSR $E8A3` at
  `$E7A4`), the stage's code (bank 3 `$8001`), the objects, sound, and last `JSR $F54A`
  (`$E7C5`). The main loop (`$E761`) stirs the random number `$2D` (`$2D + $1A`) at each turn.
- A horizontal stage (`$30` even) scrolls right by itself (`$DF8E`): the camera `$44:$43`, its
  fraction `$42`, across two nametables side by side (`$FF` bit 0 the nametable); the stages 2, 4
  and 6 scroll up (`$E0B9`). The state `$18` is 5 in play. The score lines are drawn under the
  playfield from a split (nametable row 29 and below show no stage).
- As in Gradius (the same Konami engine), each column is drawn ahead of the screen's right edge.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/lifeforce.rs`), Gradius's design: the right margin is the
  columns the game has drawn ahead in the nametables, the left one what the screen showed of the
  stage (`wide_decode/history.rs`, by world column and nametable row, emptied at a new stage). The
  vertical stages and the score lines keep empty margins; outside play (`$18` not 5: the
  title, the intros) the margins are empty. The right margin is the nametables' columns, which
  the game draws about 144 pixels ahead: at a margin wider than that, its far columns can still
  hold older ones (checked at M = 128 only). The vertical stages are told by `$30` being odd; the
  game's own orientation flag (`$40`, `HANDOFF.md`) is not used yet.
- **No CPU code of the widescreen runs each frame.** Every cycle the NMI takes is a turn less of
  the main loop that stirs `$2D`, and an interrupt is taken at the end of the instruction it lands
  in: code run in the NMI would move the random numbers. The widescreen runs code once, at the
  reset: the reset vector (`$FFFC`) points to `wide_boot`, which does the game's `CLD` and `SEI`,
  asks for a margin of 248 (the extension gives the host's when it is less) and jumps to the
  game's wait for the PPU (`$E70C`). The path is 14 cycles longer than the game's `CLD` and `SEI`,
  two of the wait's polls of `$2002` (7 cycles each): the wait ends on the same cycle and the game
  runs as the original from there. Each aid's code runs only while its option is on.
- **No slowdown** (component `no_slowdown`, on): the NMI's call at `$E7A4` (`JSR $E8A3`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the NMI's last call (`$E7C5`, `JSR $F54A`), the
  frame's logic done: the camera of a horizontal stage reported (`$43`, `$44`, the fraction
  `$42`); none in a vertical one.

Not here, for this game:
- the vertical stages' margins (A1): they are one screen wide; nothing of the stage lies beside;
- the enemies in the margins (A2) and with them A3, A4, A5 (the waves are spawned from the
  stage's tables, `$4D`) and A6;
- invincible (A7) and a level select (A10): not studied yet.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera of a horizontal stage reported to Zaxnes |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after a played run (section 5).

## 5. Checks

- The margins in stage 1 (the organic cave), the ship left to the game: the left margin the cave
  the screen showed, the right one the cave ahead, the score lines without margins.
- Smooth scrolling (`SMOOTHLOG`, stage 1 from power-on, M = 128): 1161 moving frames, the reported
  camera the playfield's scroll on all (offset 0); the margin asked for read back (`$F8`), the
  overclock 255.
- Parity (options off, against the ROM without the pack, 3000 frames from power-on into stage 1):
  the RAM the same at frames 1500 and 2999, at a margin of 0 and of 128.
- Other builds: the Japanese *Salamander* and the European *Life Force* are left for the end (A12).

### A. `src/wide.s`

```asm
; Life Force (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/lifeforce.rs): the
; horizontal stages, the right margin from the columns the game draws ahead, the left one from
; what the screen showed.
;
; The game runs in its NMI ($E76B); between two NMIs the main loop ($E761) stirs the random
; number $2D at each turn. Every cycle the NMI takes is a turn less, and an interrupt lands on
; another cycle when the instructions it interrupts differ: code run each frame would change the
; random numbers. So the widescreen itself runs code only at the reset (the margin asked for once,
; the host's margin then followed by the extension); each aid's code runs only while its option
; is on.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
RESET_WAIT      = $E70C         ; the reset's first wait for the vertical blank
NMI_TASK        = $E8A3         ; the NMI's call the no_slowdown hook goes on to
NMI_LAST        = $F54A         ; the NMI's last call (its logic done)
CAMERA_FRACTION = $42           ; the camera: fraction, pixels, high byte
CAMERA_X        = $43
CAMERA_X_HIGH   = $44
STAGE           = $30           ; 0-5: the odd ones vertical

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $E70A): the game's CLD and SEI, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's wait for the PPU. The wait polls $2002 every 7 cycles (LDA 4, BPL 3); this path
; takes 14 cycles more than the game's CLD and SEI (the stores 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    CLD
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_WAIT

; No slowdown (the component no_slowdown): the NMI's call after the rendering's set-up ($E7A4,
; in place of JSR $E8A3): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_TASK

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($E7C5, in place of
; JSR $F54A), the frame's logic done: the camera the next frame is scrolled to, in a horizontal
; stage (none in a vertical one).
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      STAGE
    AND      #$01
    BNE      @none
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      REPORT
    JMP      NMI_LAST
@none:
    LDA      #$00
    STA      REPORT
    JMP      NMI_LAST

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Life Force (USA) widescreen hack pack.

Usage: python -I tools/build.py <Life Force (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/lifeforce.rs).
"""

NAME = 'Life Force (USA) widescreen'
SOURCE_CRC = 0xC4BC85A2         # Life Force (USA), data without the header
BUILDS = {
    0xC4BC85A2: (NAME, 'ntsc'),
}
REGION = 'ntsc'
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The reset vector: the reset goes through the hack's code first (the margin
# asked for once; src/wide.s: no code of the widescreen runs each frame, and the reset's wait
# ends on the game's own cycle).
HOOKS = [
    (0xFFFC, '0a e7', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset's start, the NMI's calls around
# the aids' hooks and its end.
CHECKS = [(0xE70A, 0x0C), (0xE7A7, 0x0D), (0xE7C8, 0x0A), (0xE8A3, 0x03), (0xF54A, 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's call after the rendering's set-up (JSR $E8A3): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE7A4, '20 a3 e8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $F54A), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE7C5, '20 4a f5', lambda s: jsr(s['wide_smooth'])),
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
    assert crc in BUILDS, 'not a known build of Life Force'
    NAME, REGION = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
