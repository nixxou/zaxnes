# Super Dodge Ball (USA): the widescreen hack

This document describes completely the modification of *Super Dodge Ball (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

Studied from the local disassembly in `superdodgeballwide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used).

**Partial.** The court has its margins; the players and the ball in the margins are not done
(section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Super Dodge Ball (USA)*, MMC1, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `689971F9` |
| Pack | `superdodgeball-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, a call of the NMI and a call of the main loop in the fixed bank (`$C000`); nothing in the game's free space |

## 2. The game

- MMC1: 8 banks of 16 KiB, the last fixed at `$C000`; the reset (`$FFE8`) resets the MMC1
  (`INC $FFF1`) and goes on at `$FF61`.
- The logic runs in the main loop (`$F09F`); the NMI (`$FF3A`) picks its path from `$0100` (the
  match's is `$EFD9`) and interrupts the logic wherever it is. The main loop loads the scroll from
  the camera (`JSR $DB60` at `$F12E`), waits for sprite 0 and applies it below the team names
  (`$DB42`).
- A match (`$C5` bit 7) is played on a court drawn whole in the two nametables side by side
  (vertical mirroring); the camera `$C4:$C3` follows the play between its clamps (`$E500`), given
  to the PPU as `$FD` and `$FF` bit 0.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/superdodgeball.rs`): the court's columns the screen does
  not show, read from the nametables where the game drew them, and nothing past the ring's ends.
  Only during a match, and only on the rows that scroll with the camera: the team names and the
  menus keep empty margins.
- **No CPU code of the widescreen runs each frame.** The NMI lands wherever the main loop's
  logic is: code added to a frame would move where. The widescreen runs code once, at the reset:
  the reset vector (`$FFFC`) points to `wide_boot`, which resets the MMC1 as the game does
  (`INC $FFF1`), asks for a margin of 248 (the extension gives the host's when it is less) and
  goes on to the game's reset (`$FF61`). The path takes 15 cycles, the same as the game's (`INC`,
  three `NOP`, `JMP`): the game runs as the original from there. Each aid's code runs only while
  its option is on.
- **No slowdown** (component `no_slowdown`, on): the match NMI's first call (`$EFDE`,
  `JSR $FE34`) becomes `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the main loop's load of the scroll (`$F12E`,
  `JSR $DB60`): the camera `$C4:$C3` reported.

Not here, for this game:
- the players and the ball in the margins (A2): their x is on 16 bits (object `+$30/$31`), the
  game hides an object 160 pixels from the screen's centre (`$E3F7`); not done yet;
- A3-A6 do not apply as such (a sport: the teams are fixed by the mode);
- invincible (A7: the players have hit points) and a match select (A10: World Cup is a chain of
  matches): not studied yet.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after a played run (section 5).

## 5. Checks

- The margins in a World Cup match (Team USA): the court, its fences and the city behind in the
  margins, the team names without margins.
- Smooth scrolling (`SMOOTHLOG`, in a match, M = 128): 52 moving frames, the reported camera the
  playfield's scroll on all (offset 0).
- Parity (options off, against the ROM without the pack, 3000 frames from power-on into a match):
  the RAM the same at frame 2999 (margin 0 without the pack, 128 with it).
- Other builds: the European and Japanese builds are left for the end (A12).

### A. `src/wide.s`

```asm
; Super Dodge Ball (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/superdodgeball.rs): the
; court, which the game draws whole in the two nametables.
;
; The game's logic runs in its main loop ($F09F), which the NMI ($FF3A) interrupts wherever it
; is: code added to a frame would move where the NMIs land in the logic. So the widescreen itself
; runs code only at the reset (the margin asked for once, the host's margin then followed by the
; extension); each aid's code runs only while its option is on.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
RESET_GO        = $FF61         ; the reset after the MMC1's reset
NMI_TASK        = $FE34         ; the match NMI's first call the no_slowdown hook goes on to
SCROLL_LOAD     = $DB60         ; the main loop's load of the scroll ($FD from the camera)
CAMERA_X        = $C3           ; the camera across: pixels, high byte
CAMERA_X_HIGH   = $C4

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFE8): the MMC1's reset (INC $FFF1, as
; the game's), the margin asked for, the most the decoder fills (the extension gives the host's
; when it is less), then the game's reset. The path takes 15 cycles, as the game's (INC 6, three
; NOP, JMP 3): its wait for the PPU ends on the same cycle, and the game runs as without the hack
; from there.
wide_boot:
    INC      $FFF1
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; No slowdown (the component no_slowdown): the match NMI's first call ($EFDE, in place of
; JSR $FE34): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_TASK

; Smooth scrolling (the component smooth_scroll): the main loop's load of the scroll ($F12E, in
; place of JSR $DB60): the camera the frame is scrolled to.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      #$01                   ; x
    STA      REPORT
    JMP      SCROLL_LOAD

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Super Dodge Ball (USA) widescreen hack pack.

Usage: python -I tools/build.py <Super Dodge Ball (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), 128 KiB of CHR-ROM. Each hook carries the game's bytes it replaces, checked
by Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s
is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome,
which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers
and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The
margins are the decoder's (Zaxnes, wide_decode/superdodgeball.rs).
"""

NAME = 'Super Dodge Ball (USA) widescreen'
SOURCE_CRC = 0x689971F9         # Super Dodge Ball (USA), data without the header
BUILDS = {
    0x689971F9: (NAME, 'ntsc'),
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The reset vector: the reset goes through the hack's code first (the margin
# asked for once; src/wide.s: no code of the widescreen runs each frame, and the reset's wait
# ends on the game's own cycle).
HOOKS = [
    (0xFFFC, 'e8 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset, the calls the aids go on to.
CHECKS = [(0xFFE8, 0x09), (0xFF61, 0x1A), (0xFE34, 0x03), (0xDB60, 0x03), (0xEFE1, 0x06),
          (0xF131, 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the match NMI's first call (JSR $FE34): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xEFDE, '20 34 fe', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's load of the scroll (JSR $DB60).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xF12E, '20 60 db', lambda s: jsr(s['wide_smooth'])),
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
