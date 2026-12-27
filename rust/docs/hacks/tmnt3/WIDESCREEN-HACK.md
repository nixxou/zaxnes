# Teenage Mutant Ninja Turtles III: The Manhattan Project (USA): the widescreen hack

This document describes completely the modification of *Teenage Mutant Ninja Turtles III: The
Manhattan Project (USA)* that Zaxnes ships as a built-in hack pack. The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `tmnt3wide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used).

**Partial.** The stages have their margins; the enemies in the margins and a level select are not
done (section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Teenage Mutant Ninja Turtles III: The Manhattan Project (USA)*, MMC3, 256 KiB PRG, 256 KiB CHR |
| Source data (iNES header excluded) | CRC-32 `BB6D7949` |
| Pack | `tmnt3-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector and two calls of the NMI in the fixed banks; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 1: the file's 8 KiB bank 30 fixed at `$8000` (the disassembly's
  `bank_fixed.asm` shows it at `$C000`), 31 at `$E000`; the stage's data banks `$59` and
  `$59 + 1` at `$A000`/`$C000` (`$8705`).
- The game runs in its NMI (`$F814`): the sprites' DMA (`JSR $F8D1`), the scroll (`$F889`), the
  logic (`JSR $8000`), last `JSR $9300` (`$F856`). The main loop (`$F7F1`) stirs the random number
  `$43/$44` at each turn.
- A stage is loaded at `$C9E7` from the word at `$8F99 + 2 x $58`: the screen table `$86`, the
  blocks `$88`, their attributes `$8A`, the width `$8E` and height `$8F` in screens, the bank `$59`.
  A screen is 64 bytes, a 32x32 block per byte, 8 to a row; a block 16 tiles; the screens row by
  row, `$8E + 1` to a row (`$8DA9`).
- The camera is `$7C:$7B` across and `$7E:$7D` down (240 pixels to a screen). The nametables are
  stacked (horizontal mirroring): across, a ring of 256 pixels; the screen row's parity picks the
  nametable (`$CBB4`, `$FF` bit 1). The status bar is below the stage, from a split.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/tmnt3.rs`): for each margin column, the world column under
  it read from the stage's screen table, blocks and attributes, the pointers in RAM. A row is kept
  only when 28 of its 32 visible columns are the stage's: the title, the menus, the cut scenes and
  the status bar keep empty margins.
- **No CPU code of the widescreen runs each frame.** Every cycle the NMI takes is a turn less of
  the main loop that stirs `$43/$44`, and an interrupt is taken at the end of the instruction it
  lands in: code run in the NMI would move the random numbers. The widescreen runs code once, at
  the reset: the reset vector (`$FFFC`) points to `wide_boot`, which does the game's `SEI` and
  `CLD`, asks for a margin of 248 (the extension gives the host's when it is less) and goes on to
  the game's reset (`$F7AA`). The path is 14 cycles longer than the game's `SEI` and `CLD`, two of
  the waits' polls of `$2002` (7 cycles each): the wait ends on the same cycle and the game runs
  as the original from there. Each aid's code runs only while its option is on.
- **No slowdown** (component `no_slowdown`, on): the NMI's call at `$F822` (`JSR $F8D1`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Invincible** (component `invincible`): a player's health is `$04F1,X` (X 0 and 1). The
  file writes it at six places: four subtract, `SBC $04EF,X` (bank 6 `$A442` and `$AA3B`),
  `SBC #$08` (bank 7 `$D208`) and `SBC #$10` (bank 7 `$D85B`); the other two set it (bank 6
  `$B8B0`, bank 7 `$C31B`). The four subtractions' stores become `JSR wide_hit`, which stores
  for the other objects and skips the players, the subtraction's flags kept.
- **Smooth scrolling** (component `smooth_scroll`): the NMI's last call (`$F856`, `JSR $9300`),
  the frame's logic done: the camera `$7B` reported, with the nametable bit the game gives the PPU
  (`$FF` bit 0, 0 in the horizontal stages) as its high byte: the report wraps every 256 pixels
  as the PPU's scroll does (reporting `$7C` put it 256 pixels off the playfield).

Not here, for this game:
- the enemies in the margins (A2) and with them A3, A4, A5 and A6: not studied yet;
- a level select (A10): not studied yet.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `invincible` | 1 | off | a hit takes nothing from the players' health |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after a played run (section 5).

## 5. Checks

- The margins in stage 1 (the beach), walking right: both margins the stage, joined to the centre
  without a seam, the status bar without margins.
- Smooth scrolling (`SMOOTHLOG`, stage 1, M = 128): 43 moving frames, the reported camera the
  playfield's scroll on all (offset 0).
- Invincible (stage 1, M = 128, walking right into the Foot soldiers for 900 frames): the health
  stays `$77`; without the option it goes down to `$5B` in the same run.
- Parity (options off, against the ROM without the pack, 2400 frames from power-on into stage 1):
  the RAM the same at frame 2399 (margin 0 without the pack, 128 with it).
- Other builds: the Japanese *Teenage Mutant Ninja Turtles 2* is left for the end (A12).

### A. `src/wide.s`

```asm
; Teenage Mutant Ninja Turtles III: The Manhattan Project (USA) widescreen hack: the code the
; patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tmnt3.rs): the stage's
; screens, from the game's own layouts.
;
; The game runs in its NMI ($F814); between two NMIs the main loop ($F7F1) stirs the random
; number $43/$44 at each turn. Every cycle the NMI takes is a turn less, and an interrupt lands on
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
RESET_GO        = $F7AA         ; the reset after its SEI and CLD
NMI_DMA         = $F8D1         ; the NMI's call the no_slowdown hook goes on to
NMI_LAST        = $9300         ; the NMI's last call (its logic done), the bank at $8000
CAMERA_X        = $7B           ; the camera across, pixels
HEALTH          = $04F1         ; the objects' health, the players' first
PPU_CTRL        = $FF           ; the game's copy of $2000: its bit 0 the nametable across

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $F7A8): the game's SEI and CLD, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (LDA 4, BPL 3); this path
; takes 14 cycles more than the game's SEI and CLD (the stores 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_GO

; No slowdown (the component no_slowdown): the NMI's call before the sprites' DMA ($F822, in
; place of JSR $F8D1): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_DMA

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($F856, in place of
; JSR $9300), the frame's logic done: the camera the next frame is scrolled to, its high bit
; the one the game gives the PPU, $FF bit 0 (0 in the horizontal stages: the nametables are
; stacked, across a ring of 256 pixels; the report wraps there as the PPU's scroll does, which
; is what Zaxnes compares it with: reporting $7C put it 256 pixels off the playfield).
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      PPU_CTRL               ; the high bit the PPU scrolls with (the nametable across)
    AND      #$01
    STA      REPORT + 2
    LDA      #$01                   ; x
    STA      REPORT
    JMP      NMI_LAST

; Invincible (the component invincible): the stores of a player's health after a hit (bank 6
; $A449 and $AA44, bank 7 $D214 and $D861, in place of STA $04F1,X): kept for the other objects, skipped for the
; players (X 0 and 1). The flags of the game's subtraction are kept for the code after.
wide_hit:
    PHP
    CPX      #$02
    BCC      @player
    PLP
    STA      HEALTH,X
    RTS
@player:
    PLP
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Teenage Mutant Ninja Turtles III: The Manhattan Project (USA) widescreen hack pack.

Usage: python -I tools/build.py <Teenage Mutant Ninja Turtles III (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 1: the file's bank 30 fixed at $8000, 31 at $E000; the disassembly's bank_fixed.asm shows
bank 30 at $C000). A hook's place is written here as an 8 KiB bank of the file and a CPU address;
the pack counts in 16 KiB banks, of which only the low 14 bits of the address are the offset, so
an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's bytes it
replaces, checked by Zaxnes before it applies them, with checks of the game's code the hack
relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for
$2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the
ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/tmnt3.rs), from the
game's own screen layouts.
"""

NAME = 'Teenage Mutant Ninja Turtles III (USA) widescreen'
SOURCE_CRC = 0xBB6D7949         # TMNT III: The Manhattan Project (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0xBB6D7949: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000
LOW = 0x1E                      # the bank fixed at $8000 (PRG mode 1)

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (8 KiB bank, CPU
# address). The reset vector: the reset goes through the hack's code first (the margin asked for
# once; src/wide.s: no code of the widescreen runs each frame, and the reset's wait ends on the
# game's own cycle).
HOOKS = [
    ((FIXED, 0xFFFC), 'a8 f7', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the reset's start and its first wait, the
# NMI's calls around the aids' hooks.
CHECKS = [((FIXED, 0xF7A8), 0x1C), ((FIXED, 0xF825), 0x08), ((FIXED, 0xF859), 0x0F),
          ((FIXED, 0xF8D1), 0x07), ((LOW, 0x9300), 0x01)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's call before the sprites' DMA (JSR $F8D1): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((FIXED, 0xF822), '20 d1 f8', lambda s: jsr(s['wide_clock'])),
    ]),
    # Invincible: the four stores of a player's health after a hit (the file's every subtraction
    # from $04F1,X: SBC $04EF,X at bank 6 $A442 and $AA3B, SBC #$08 at bank 7 $D208, SBC #$10 at
    # bank 7 $D85B; the two other stores, bank 6 $B8B0 and bank 7 $C31B, set it): skipped for the
    # players (X 0 and 1).
    ('invincible', 'Invincible', 'Invincible', [
        ((0x06, 0xA449), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        ((0x06, 0xAA44), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        ((0x07, 0xD214), '9d f1 04', lambda s: jsr(s['wide_hit'])),
        ((0x07, 0xD861), '9d f1 04', lambda s: jsr(s['wide_hit'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $9300), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((FIXED, 0xF856), '20 00 93', lambda s: jsr(s['wide_smooth'])),
    ]),
]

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
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed banks ($C000
    and $E000, PRG mode 0)."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED - 1 if place < 0xE000 else FIXED, place)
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
    name, region, moved = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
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
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
