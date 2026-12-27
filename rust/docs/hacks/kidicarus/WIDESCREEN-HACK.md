# Kid Icarus (USA, Europe): the widescreen hack

This document describes completely the modification of *Kid Icarus (USA, Europe)* that Zaxnes
ships as a built-in hack pack, and of its Rev 1 and the Rev 1's Virtual Console release. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

Studied from the local disassembly in `kidicaruswide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used).

**Partial.** Only the vertical stages have margins, and the enemies are not in them (section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Kid Icarus (USA, Europe)*, MMC1, 128 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `D9F0749F` |
| Pack | `ki-widescreen.zxpk` (format 2, NTSC, MMC1); `ki-rev1-widescreen.zxpk` (Rev 1, data CRC `D67FD6A6`), `ki-rev1-vc-widescreen.zxpk` (its Virtual Console release, `654EC7C0`) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`) and in bank 2; nothing in the game's free space |

## 2. The game

- MMC1: 8 banks of 16 KiB, the last fixed at `$C000`. The code bank at `$8000` is `$BE`: 2 for
  the stages (worlds 1-3), 5 for the fortresses.
- The world is `$012F` (0-3), the stage in it `$0130` (0-2; 3 the fortress). Worlds 1 and 3
  (`$012F` 0 and 2) are vertical: one screen wide, closed on themselves across (Pit walks off one
  side and comes in at the other), scrolled up only (`$FD` the line, `$1A` the screen, counting
  down; horizontal mirroring). World 2 scrolls across (`$FE`, `$1B`); world 4 is the sky.
- The game runs in its NMI (a handler per mode, through `$6FFA`; the stages' at bank 2 `$80D5`).
  Between two NMIs the stage loop (bank 2 `$8095`) turns and stirs the random number `$26`
  (`$EB21`) at each turn; it tests `$AB` (bit 7: the stage cleared, then `INC $0130`, the next
  world after the fortress).
- Pit's health is `$A6`; a hit takes its amount from it at `$DB2B` (`SBC ($00),Y`). Paused is
  `$38` = 2; the buttons pressed this frame `$18`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/kidicarus.rs`). In a vertical stage the world left of the
  screen is the stage's right side and the world right of it its left side (the stage closes on
  itself): each margin tile is the stage row's own tile there, from the row the game drew whole
  (32 tiles) as it scrolled in, with its attribute bits. The margins thus show the stage's other
  side, as Pit and the enemies reach it by walking off the edge. The title, the menus, world 2,
  the sky world and the fortresses keep empty margins (`$BE` and `$012F`).
- **No CPU code of the widescreen runs each frame.** Every cycle the NMI takes is a turn less of
  the stage loop that stirs `$26`, and an interrupt is taken at the end of the instruction it
  lands in: code run in the NMI would move the random numbers. The widescreen runs code once, at
  the reset (`wide_boot`, `$C002` in place of `LDA #$00 / STA $2000`, before the wait for the
  PPU): it asks for a margin of 248 (the extension gives the host's when it is less). The path is
  28 cycles longer than the game's two instructions, four of the wait's polls of `$2002` (7
  cycles each): the wait ends on the same cycle and the game runs as the original from there.
  Each aid's code runs only while its option is on (and asks for the margin again).
- **No slowdown** (component `no_slowdown`, on): the NMIs' sprite copy (`$EB2E`, in place of
  `LDA #$00 / STA $2003`): overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the stage loop's stirring (bank 2 `$8095`, in
  place of `JSR $EB21`), the NMI's work done: in a vertical stage the camera the next NMI scrolls
  to, y = screen x 240 + line (`$1A`, `$FD`; modulo 65536, decreasing as Pit climbs); in the other
  stages no report.
- **Level select** (component `level_select`): the stage loop's call after its end test (bank 2
  `$809E`, in place of `JSR $E198`): paused, Select clears the stage as its end does (bit 7 of
  `$AB`): the next stage, the fortress after the third, then the next world. Not in a fortress
  (bank 5's loop is not hooked).
- **Invincible** (component `invincible`): `SBC ($00),Y` at `$DB2E` becomes `SBC #$00`: a hit
  takes nothing. A fall off a vertical stage's bottom still ends a life.

Not here, for this game:
- the margins of world 2, the sky world and the fortresses (A1): their screens come from the
  level data in PRG-RAM (`$7C00`-`$7E0A`) and the drawers of bank 2 and 5 not studied yet;
- the enemies in the margins (A2) and with them A3, A4 and A6: the objects (`$0700`, 16 bytes
  each) have 8-bit x and y, and the enemies of a vertical stage wrap across like Pit;
- edge spawns (A5): none found yet.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `invincible` | 1 | off | the hits take no health |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera of a vertical stage reported to Zaxnes |
| `level_select` | 4 | off | paused in a stage, Select: the next stage |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after a played run (section 5).

## 5. Checks

- The margins in stage 1-1 and 1-2: the stage's other side, as the game draws it.
- Smooth scrolling: the report read back in the extension's registers (stage 1-1, frame 100 of
  a run): y = `$EFFE` = 255 x 240 + 238, the game's `$1A` and `$FD`.
- Level select: paused in 1-1, Select: stage 1-2 (`$0130` = 1).
- Invincible: a run in which Pit is hit (health 7 to 6 without it) keeps 7.
- Parity (options off, against the ROM without the pack, 4000 frames from power-on through the
  title into stage 1-1, walking and jumping): the RAM the same at frames 1000, 2000, 3000 and
  3999, at a margin of 0 and of 128.
- Rev 1 and its Virtual Console release: the fixed bank's code from the damage routine on is
  $38 bytes further (`$DB66`, `$EB66`, `$EB59`, `$E1D0`); bank 2's stage loop is at the same
  places, its calls changed. The builder takes each build's places (`configure`) and checks
  every hook's bytes; Rev 1 played into stage 1-1 at M = 128 with every aid on: the margins
  drawn, the level select to 1-2, the health kept.
- The Japanese original (Famicom Disk System, *Hikari Shinwa*) is another format, not a
  cartridge build.

### A. `src/wide.s`

```asm
; Kid Icarus (USA, Europe) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/kidicarus.rs): the vertical
; stages' rows around.
;
; The game runs in its NMI; between two NMIs a stage's loop (bank 2, $8095) stirs the random
; number $26 at each turn. Every cycle the NMI takes is a turn less, and an interrupt lands on
; another cycle when the instructions it interrupts differ: code run each frame would change the
; random numbers. So the widescreen itself runs code only at the reset (the margin asked for
; once, the host's margin then followed by the extension); each aid's code runs only while its
; option is on.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
PPU_CTRL        = $2000
OAM_ADDR        = $2003
.ifndef STIR
STIR            = $EB21         ; the stage loop's stirring of the random number (Rev 1: $EB59)
.endif
.ifndef PAUSE_TASK
PAUSE_TASK      = $E198         ; the stage loop's call the level select goes on to (Rev 1: $E1D0)
.endif
PAUSED          = $38           ; 2 paused
PAD_EDGE        = $18           ; the buttons pressed this frame
STAGE_FLAGS     = $AB           ; bit 7: the stage cleared (bank 2, $809C)
WORLD           = $012F         ; 0-3: 0 and 2 vertical
SCROLL_Y        = $FD           ; the stage's scroll: line 0-239 of its screen
SCREEN_Y        = $1A           ; the screen, down (it counts down as Pit climbs)

.segment "CODE"
.org $2000

; The reset ($C002, in place of LDA #$00 / STA $2000, before the wait for the PPU): the margin
; asked for, the most the decoder fills (the extension gives the host's when it is less). The
; wait polls $2002 every 7 cycles (LDA 4, BPL 3) until the vertical blank; this path takes 28
; cycles more than the game's two instructions (JSR 6, the stores 12, NOPs 6, RTS 6, the two NOPs
; back at $C005 4, less the game's 6), four polls exactly: the wait ends on the same cycle, and
; the game runs as without the hack from there.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      PPU_CTRL
    NOP
    NOP
    NOP
    RTS

; No slowdown (the component no_slowdown): the NMIs' sprite copy ($EB2E, in place of LDA #$00 /
; STA $2003): nearly a frame more of CPU time (overclock 255), then the game's two instructions.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    STA      OAM_ADDR
    RTS

; Smooth scrolling (the component smooth_scroll): the stage loop's stirring (bank 2 $8095, in
; place of JSR $EB21), the NMI's work done: the camera the next NMI scrolls to, in a vertical
; stage (y = screen x 240 + line; the screen counts down, so y does, modulo 65536); none in the
; other stages.
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WORLD
    AND      #$01
    BNE      @none
    LDA      #$00
    STA      REPORT + 1
    STA      REPORT + 2
    STA      REPORT + 4
    LDA      SCREEN_Y
    STA      REPORT + 5             ; screen x 240 = screen x 256 - screen x 16
    LDA      SCREEN_Y
    ASL
    ASL
    ASL
    ASL
    STA      REPORT + 6             ; scratch: screen x 16 (low byte)
    LDA      SCREEN_Y
    LSR
    LSR
    LSR
    LSR
    STA      REPORT + 7             ; scratch: screen x 16 (high byte)
    LDA      REPORT + 4
    SEC
    SBC      REPORT + 6
    STA      REPORT + 4
    LDA      REPORT + 5
    SBC      REPORT + 7
    STA      REPORT + 5
    LDA      REPORT + 4
    CLC
    ADC      SCROLL_Y
    STA      REPORT + 4
    LDA      REPORT + 5
    ADC      #$00
    STA      REPORT + 5
    LDA      #$00
    STA      REPORT + 6
    STA      REPORT + 7
    LDA      #$05                   ; x and y
    STA      REPORT
    JMP      STIR
@none:
    LDA      #$00
    STA      REPORT
    JMP      STIR

; The level select (the component level_select): the stage loop's call after its test of the
; stage's end (bank 2 $809E, in place of JSR $E198): paused, Select clears the stage the way its
; end does (bit 7 of $AB: the next stage, the fortress after the third, then the next world).
wide_level:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      PAUSED
    CMP      #$02
    BNE      @done
    LDA      PAD_EDGE
    AND      #$20                   ; Select
    BEQ      @done
    LDA      #$00
    STA      PAUSED
    LDA      STAGE_FLAGS
    ORA      #$80
    STA      STAGE_FLAGS
@done:
    JMP      PAUSE_TASK

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Kid Icarus (USA, Europe) widescreen hack pack.

Usage: python -I tools/build.py <Kid Icarus (USA, Europe).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/kidicarus.rs), the vertical stages' rows around.
"""

NAME = 'Kid Icarus (USA, Europe) widescreen'
SOURCE_CRC = 0xD9F0749F         # Kid Icarus (USA, Europe), data without the header
# The builds: (name, region, places). Rev 1 (and its Virtual Console release) moved the fixed
# bank's code from the damage on by $38 bytes; bank 2's stage loop is where the first build has
# it, its calls to the moved routines changed.
FIRST = {'damage': 0xDB2E, 'sprites': 0xEB2E, 'stir': 0xEB21, 'pause': 0xE198}
REV1 = {'damage': 0xDB66, 'sprites': 0xEB66, 'stir': 0xEB59, 'pause': 0xE1D0}
BUILDS = {
    0xD9F0749F: (NAME, 'ntsc', FIRST),
    0xD67FD6A6: ('Kid Icarus (USA, Europe) (Rev 1) widescreen', 'ntsc', REV1),
    0x654EC7C0: ('Kid Icarus (USA, Europe) (Rev 1) (Virtual Console) widescreen', 'ntsc', REV1),
}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB
STAGE_BANK = 2                  # the stages' code (bank 2 at $8000)


def le(address):
    return f'{address & 0xFF:02x} {address >> 8:02x}'


def configure(places):
    """The hooks, checks and aids of a build, from its places; the assembler's defines."""
    global HOOKS, CHECKS, AIDS
    damage, sprites, stir, pause = (places[k] for k in ('damage', 'sprites', 'stir', 'pause'))
    os.environ['WIDE_DEFINES'] = f'STIR=${stir:04X},PAUSE_TASK=${pause:04X}'
    # The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address
    # of the fixed bank, or (bank, address). The reset, before the wait for the PPU: the margin
    # asked for once (src/wide.s: no code of the widescreen runs each frame, and the wait ends on
    # the game's own cycle).
    HOOKS = [
        (0xC002, 'a9 00 8d 00 20', lambda s: jsr(s['wide_boot'])),
    ]
    # The game's code the hack relies on: (place, length): the reset's wait after the hook, the
    # sprite copy after the no_slowdown hook, the damage's store, the stage loop.
    CHECKS = [(0xC007, 0x10), (sprites + 5, 0x05), (damage + 2, 0x06), ((STAGE_BANK, 0x8098), 0x06),
              ((STAGE_BANK, 0x80A1), 0x09), ((STAGE_BANK, 0x80B8), 0x0A)]
    # The aids: (component, label, label_fr, hooks).
    AIDS = [
        # Invincible: the damage taken from the health (SBC ($00),Y) becomes SBC #$00.
        ('invincible', 'Invincible', 'Invincible', [
            (damage, 'f1 00', 'e9 00'),
        ]),
        # No slowdown: the NMIs' sprite copy (LDA #$00 / STA $2003): the overclock first.
        ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
            (sprites, 'a9 00 8d 03 20', lambda s: jsr(s['wide_clock'])),
        ]),
        # Smooth scrolling: the stage loop's stirring (JSR to it), the NMI's work done.
        ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
            ((STAGE_BANK, 0x8095), '20 ' + le(stir), lambda s: jsr(s['wide_smooth'])),
        ]),
        # Level select: the stage loop's call after the stage's end test.
        ('level_select', 'Level select (paused, Select: next stage)',
         'S\u00e9lecteur de niveau (en pause, Select : niveau suivant)', [
            ((STAGE_BANK, 0x809E), '20 ' + le(pause), lambda s: jsr(s['wide_level'])),
        ]),
    ]


import os  # noqa: E402 (configure() above sets the assembler's defines)
HOOKS = CHECKS = AIDS = None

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
    assert crc in BUILDS, 'not a known build of Kid Icarus'
    NAME, REGION, places = BUILDS[crc]
    configure(places)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
