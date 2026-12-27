# Bionic Commando (USA): the widescreen hack

This document describes completely the modification of *Bionic Commando (USA)* that Zaxnes
ships as a built-in hack pack, and of its European build. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `bioniccommandowide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used).

**Partial.** The enemies are not in the margins yet, and the invincibility and the level select
are not done (section 3): this pack widens the areas and brings the CPU time and the smooth
scrolling.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Bionic Commando (USA)*, MMC1, 256 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `D2574720` |
| Pack | `bc-widescreen.zxpk` (format 2, NTSC, MMC1); `bc-europe-widescreen.zxpk` (PAL) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`); nothing in the game's free space |

## 2. The game

- MMC1: 16 banks of 16 KiB, the last fixed at `$C000`.
- The main loop waits for the NMI at `$C123` (`$39` against `$38`), reads the pad, runs the mode
  and calls bank `$0C`'s game loop, then `JMP $C123` (`$C145`). The NMI (`$C058`) copies the
  sprites, sends the PPU buffers, scrolls from `$B7` and `$BA` (`$B6` bit 0 the nametable) and
  ends with `JSR $D6AF` (`$C0AA`).
- An area is a grid of screens `$45` wide; the camera is `$B6:$B7` across, `$B9:$BA` down (a
  screen 240 lines). The row and column drawers (`$CF63`, `$CFB8`) read: the screen at grid
  index `s` from `($F0)` in bank 2; its 64-byte layout from the word at `($F2)` + 2 x screen in
  bank 0 (bit 14 its bank, 0 or 1); a 32x32 block's 7 bytes at `($F4)` + 7 x block in bank `$F6`:
  the first tile of its four 16x16 quarters, column by column, then its attribute bits. A
  quarter is its first tile and the next three, column by column.
- The objects (12 slots, the player slot 0) keep a 16-bit world x (`$055C`/`$056F`) and y; bank
  `$0D` removes an object whose screen x is below 10 or from 248 (`$847F`), and the sprite builder
  (`$D51F`/`$D55F`, bank `$0A`) places them by an 8-bit screen x.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/bioniccommando.rs`): each margin tile is read from the
  area's screens, layouts and blocks as the drawers read them, at the world column under it (the
  row's left edge on the ring of 64 columns near the camera; a nametable row above the camera's
  line is of the screen below). A row is decoded only when 26 of its 32 visible tiles are the
  area's: the briefings, the map and the menus keep empty margins. The order of a block's
  quarters and of a quarter's tiles was checked against the nametables in area 1: 960 of 960
  tiles.
- **The frame's settings** (`wide_nmi`, `$C0AA` in place of `JSR $D6AF`): the margin asked for
  (the host's, whole tiles, up to 248) and the CPU time, then the game's call.
- **Smooth scrolling** (component `smooth_scroll`): at the main loop's end (`$C145`, in place of
  `JMP $C123`) the camera is reported, across and down (y = screen x 240 + line).
- **No slowdown** (`no_slowdown`, on): overclock 255. Off, none.

Not here yet, for this game:
- the enemies in the margins (A2), and with them asleep enemies (A3), the attacks limited to 4:3
  (A4) and the reserve (A6): the objects have 16-bit world positions, but bank `$0D` removes them
  10 pixels from the screen's edges and the sprite builder works on 8-bit screen x; the removal
  band (`$847F`: `CMP #$0A` / `CMP #$F8`) and the sprite x (bank `$0A`) are the places to move;
- invincible (A7): the player's damage routine was not found yet;
- a level select (A10): the game's map lets the player fly to the areas joined to the ones
  done; a free pick of the area was not made yet.
Edge spawns (A5): no generators found (the objects come from the areas' tables, `$8A50`).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |

With a margin of 0, or every option off, the game is the original (RAM the same after a played
run, section 5).

## 5. Checks

- The model against the nametables: area 1 at its start and walked right (camera `$0155`, `$01A9`):
  the margins show the rocks, the towers and the building as the game draws them; the briefing
  and the map have empty margins.
- Smooth scrolling (`SMOOTHLOG`, area 1 with Right held, M = 128): 155 moving frames, the reported
  camera the PPU's playfield scroll on all (offset 0).
- Parity (margin 0, options off, against the ROM without the pack, 5200 frames from power-on
  through the briefing and the map into area 1): the RAM the same at frames 2000, 4000 and 5199.
- The European build (data CRC `FA7EE642`, PAL): the USA's code at the same places (the builder
  checks every hook's bytes), its own PAL pack; played into area 1 at M = 128, the margins drawn.
  Not done yet: the Japanese original (*Hitler no Fukkatsu*, data CRC `16A0A3A3`): its code differs
  (the NMI's call and the main loop are not at these places); it needs a port of its own.

### A. `src/wide.s`

```asm
; Bionic Commando (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/bioniccommando.rs): every
; area read from the game's own screen layouts.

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
NMI_END         = $D6AF         ; the NMI's last call
MAIN_LOOP       = $C123         ; the main loop's wait for the NMI
CAMERA_X_HIGH   = $B6           ; the camera: across (screens, pixels), down (screens, lines)
CAMERA_X        = $B7
CAMERA_Y_HIGH   = $B9
CAMERA_Y        = $BA

.segment "CODE"
.org $2000

; The NMI's last call ($C0AA, in place of JSR $D6AF): the settings of the frame.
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
    JMP      NMI_END

; Smooth scrolling (the component smooth_scroll): the main loop's end ($C145, in place of
; JMP $C123), its frame's work done: the camera the NMI will scroll to, across and down (a
; screen is 240 lines down: y = screen x 240 + line).
wide_smooth:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_Y_HIGH
    STA      REPORT + 5             ; screen x 240 = screen x 256 - screen x 16
    LDA      #$00
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    ASL
    ASL
    ASL
    ASL
    STA      REPORT + 6             ; scratch: screen x 16 (low byte)
    LDA      REPORT + 4
    SEC
    SBC      REPORT + 6
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      #$00
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      CAMERA_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 6
    LDA      #$05                   ; x and y
    STA      REPORT
    JMP      MAIN_LOOP

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Bionic Commando (USA) widescreen hack pack.

Usage: python -I tools/build.py <Bionic Commando (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (256 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/bioniccommando.rs), from the areas' screen layouts.
"""

NAME = 'Bionic Commando (USA) widescreen'
SOURCE_CRC = 0xD2574720         # Bionic Commando (USA), data without the header
# The builds: (name, region). The European one has the USA's code where the hack hooks and
# checks (a PAL pack of the same code); the Japanese original (Hitler no Fukkatsu) differs.
BUILDS = {
    0xD2574720: (NAME, 'ntsc'),
    0xFA7EE642: ('Bionic Commando (Europe) widescreen', 'pal'),
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 16                  # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The NMI's last call (JSR $D6AF): the frame's settings.
HOOKS = [
    (0xC0AA, '20 af d6', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the NMI's last call's target and the
# NMI's end, the main loop's wait.
CHECKS = [(0xD6AF, 0x03), (0xC0AD, 0x06), (0xC123, 0x06)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Smooth scrolling: the main loop's end (JMP $C123), its frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC145, '4c 23 c1', lambda s: jmp(s['wide_smooth'])),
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
    assert crc in BUILDS, 'not a known build of Bionic Commando'
    NAME, REGION = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
