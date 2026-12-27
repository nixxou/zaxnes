# StarTropics (USA): the widescreen hack

This document describes completely the modification of *StarTropics (USA)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from jogalleciez's disassembly in `startropicswide/disasm/jogalleciez` (`SOURCE.txt`:
rebuilt byte for byte with our own ca65/ld65); its names, `docs/DATA.md` and
`docs/ARCHITECTURE.md` are used throughout.

**Partial.** The overworld has its margins; the dungeons, the enemies in the margins and the
smooth scrolling are not done (section 3).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *StarTropics (USA)*, MMC6 (mapper 4), 256 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `889129CB` |
| Pack | `startropics-widescreen.zxpk` (format 2, NTSC, mapper 4) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), one hook in bank 30 (the NMI), one in bank 26 and one byte of bank 30's header for the aids; nothing in the game's free space, the MMC6's RAM untouched |

## 2. The game

- MMC6 in PRG mode 1: bank 30 fixed at `$8000`, bank 31 at `$E000`, the map or data bank at
  `$C000` (R6), another at `$A000`.
- `GameMode` (`$00`): 0/1 the overworld and villages, 2 a scene, 3 a dungeon. The game logic runs
  in the NMI (`NMI_FrameServices`: scroll, frame counters, `ReadControllers` at `$80AB`, buttons,
  `UpdateRandom`, sound, then the mode's logic). The main loop only waits (`WaitFrame` on a
  counter the NMI counts down, or a mode change): the random number moves once an NMI.
- The overworld is a grid of screens, 16 a row (`MapScreens`, `$0400`); a screen is 16 x 15
  metatiles of 16 pixels, in the map bank `MapBank` (`$0132`) at `$C000`, map set `MapSet`
  (`$0133`): its screen table (`$C002 + set`), metatiles of 6 bytes (`$C004 + set`; +1 the
  attribute, +2-+5 the tiles). A screen's 15 row pointers and each row's 16 metatiles are
  run-length coded (`MapDecodeScreen`, `MapUnpackRow`, bank 30; `docs/DATA.md` "Maps").
- The camera follows Mike: Mike's x (`$33:$32`) less 128 pixels; the playfield scroll `$13`/`$14`
  (vertical mirroring, two nametables side by side), the status bar at the bottom from a split.
- Hearts are `Hearts` (`$0112`, half hearts); damage is `PendingDamage` (`$016A`), taken from
  them by `Hud_Playing` (bank 26 `$A163`, `SBC PendingDamage`).
- Bank 30's byte at `$8001` is a debug switch (0 in the cartridge): nonzero, the reset opens the
  chapter select on Select+Start and the dungeon select on Start (`docs/ARCHITECTURE.md`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/startropics.rs`), in the overworld and the villages
  (`GameMode` 0/1): each margin tile is decoded from the map screens left and right of the
  screen, as the game decodes them (row pointers, then the row, then the metatile's tile and
  palette), at the world column under it (the ring of 64 columns near the camera, Mike's x less
  128). A nametable row is a row of a screen (15 metatiles = 30 rows); the decoder picks for each
  row the screen row of the grid (Mike's, the one above or below while the camera scrolls between
  them) that the row's centre shows, and keeps the margins empty when 26 of its 32 visible tiles
  are not the map's (the status bar, the scenes, the dungeons, the menus). Checked against the
  nametables on chapter 1's first screen: 939 of 960 tiles (the others are the tile patches the
  game puts on the map, and the second layer of some metatiles).
- **The frame's settings** (`wide_nmi`, bank 30 `$80AB` in place of `JSR ReadControllers`): the
  margin asked for (the host's, whole tiles, up to 248) and the CPU time, then the game's call.
  The random number is stirred once an NMI and the main loop only waits, so these cycles change
  nothing of the game.
- **No slowdown** (`no_slowdown`, on): overclock 255. Off, none.
- **Invincible** (component `invincible`): `SBC PendingDamage` at bank 26 `$A163` becomes
  `SBC #$00`: no damage nor poison lowers the hearts.
- **Level select** (component `level_select`): bank 30's byte at `$8001` set to 1: the game's own
  debug start. At power-on, hold Select+Start for the chapter select (then A), Start for the
  dungeon select. A Start held at the very power-on opens the dungeon select instead of the title.

Not here, for this game:
- the dungeons' margins (A1): their rooms are flip-screen, 16 x 12 metatiles on an 8-wide grid
  (`docs/DATA.md` "Room layouts"); the margins would show the rooms beside, as Zelda's;
- the enemies in the margins (A2) and with them A3, A4 and A6;
- smooth scrolling (A9): the camera's world x needs the screen of `$14`'s nametable bit resolved
  against Mike's position, not done yet.
- edge spawns (A5): none in this game (the overworld's and the rooms' enemies are listed).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `invincible` | 1 | off | no damage lowers the hearts |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `level_select` | 4 | off | the game's chapter and dungeon select at power-on |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after 3000 frames of the title and the name entry, but for dead stack bytes
below the stack pointer (`$01E2`-`$01E9`, `$01F8`: the return addresses an interrupt left there
when it landed in the hack's code; the game never reads them).

## 5. Checks

- The margins: chapter 1's first screens, walked left: the land, the trees and the sea of the
  neighbouring screens as the game draws them; the status bar keeps empty margins.
- Level select: power-on with Select+Start: the chapter select, chapter 1 starts; with Start: the
  dungeon select, a dungeon starts (`GameMode` 3).
- Invincible: in a dungeon, 2 half hearts of pending damage written: 6 half hearts stay 6 with it,
  become 4 without it.
- Parity: section 4.
- Other builds: StarTropics was released in the USA and Europe; the European build is left for the
  end (A12).

### A. `src/wide.s`

```asm
; StarTropics (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/startropics.rs): the
; overworld's screens around. The game logic runs in the NMI; the main loop only waits for a
; frame (WaitFrame) or a mode change, and the random number is stirred once an NMI
; (UpdateRandom): code in the NMI moves no random number.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_NO_SLOWDOWN = $04           ; no_slowdown

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
READ_CONTROLLERS = $87EC        ; the NMI's pad reading (bank 30, fixed at $8000)

.segment "CODE"
.org $2000

; The NMI's pad reading (NMI_FrameServices, bank 30 $80AB, in place of JSR ReadControllers):
; the settings of the frame (the margin asked for, the host's, whole tiles; the CPU time), then
; the game's call.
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
    JMP      READ_CONTROLLERS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the StarTropics (USA) widescreen hack pack.

Usage: python -I tools/build.py <StarTropics (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC6 (mapper 4: 256 KiB of PRG in 8 KiB
banks, PRG mode 1: the file's bank 30 fixed at $8000, 31 at $E000, the map banks switched in at
$C000), 256 KiB of CHR-ROM. A hook's place is written here as (8 KiB bank of the file, CPU
address); the pack counts in 16 KiB banks, of which only the low 14 bits of the address are the
offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook carries the game's
bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's code the
hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for
$2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space (the
MMC6's RAM is not used) and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/startropics.rs), from the overworld's map screens. Names and addresses are the
disassembly's (startropicswide/disasm/jogalleciez).
"""

NAME = 'StarTropics (USA) widescreen'
SOURCE_CRC = 0x889129CB         # StarTropics (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x889129CB: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # bank8k's default for a bare $E000 address (bank 31)
NMI_BANK = 30                   # NMI, controllers (fixed at $8000)
HUD_BANK = 26                   # the HUD, its hearts (at $A000)

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (8 KiB bank of
# the file, CPU address). NMI_FrameServices' pad reading (JSR ReadControllers): the frame's
# settings.
HOOKS = [
    ((NMI_BANK, 0x80AB), '20 ec 87', lambda s: jsr(s['wide_nmi'])),
]
# The game's code the hack relies on: (place, length): the NMI's frame services around the hook,
# the controllers' routine, Hud_Playing's damage after its hook.
CHECKS = [((NMI_BANK, 0x80A4), 0x07), ((NMI_BANK, 0x80AE), 0x09), ((NMI_BANK, 0x87EC), 0x04),
          ((HUD_BANK, 0xA166), 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: Hud_Playing takes the pending damage from the hearts (SBC PendingDamage):
    # SBC #$00, so no damage (nor poison) lowers them.
    ('invincible', 'Invincible', 'Invincible', [
        ((HUD_BANK, 0xA163), 'ed 6a 01', 'e9 00 ea'),
    ]),
    # Level select: the debug start the game keeps (bank 30's byte at $8001, 0 in the cartridge):
    # 1, and at power-on Select+Start opens the chapter select, Start the dungeon select.
    ('level_select', 'Level select (at power-on: Select+Start chapters, Start dungeons)',
     'Sélecteur de niveau (à l’allumage : Select+Start chapitres, Start donjons)', [
        ((NMI_BANK, 0x8001), '00', '01'),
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
