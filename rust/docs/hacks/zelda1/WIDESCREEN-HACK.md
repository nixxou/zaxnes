# The Legend of Zelda: the widescreen hack

This document describes completely the modification of *The Legend of Zelda* that Zaxnes ships as
built-in hack packs, one for the USA build (also taken by its revisions and editions), one for the
European build, one for the Japanese cartridge. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces.

Studied from the disassembly in `zelda1wide/disasm` (`SOURCE.txt`): aldonunez's, which rebuilds the
ROM byte for byte and names its RAM, its routines and its data.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Legend of Zelda, The (USA)* (PRG0), MMC1, 128 KiB PRG, CHR-RAM, 8 KiB battery PRG-RAM |
| Source data (iNES header excluded) | CRC-32 `3FE272FB` |
| Packs | `zelda1-widescreen.zxpk` (NTSC), `zelda1-europe-widescreen.zxpk` (PAL), `zelda1-japan-widescreen.zxpk` (NTSC); format 2, MMC1 |
| Changes | new code in the zone fantôme (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (7, at `$C000`); nothing in the game's free space, the ROM keeps its size |

| Other builds | USA Rev 1 `EAF7ED72`, Collector's Edition `34540318`, GameCube Edition `46E0D37D` (the USA pack); Europe `ED7F5555` and its Rev 1 `D44B412E` (the Europe pack); *Zelda no Densetsu 1 - The Hyrule Fantasy (Japan)*, the 1994 cartridge, `7AE0BF3C` (the Japan pack) |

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

- **The builds.** The revisions and editions of the USA build have the same code where the hack
  hooks and checks it. The European build calls its sound at `JSR $9810`. The Japanese cartridge
  runs its frame in the main loop once the NMI has set `$F0` (the wait at `$E463`): there the
  sound is `JSR DriveAudio` at `$E473` and the update `JSR UpdateMode` (`JSR $EB70`) at `$E4BF`. All
  of them copy bank 1's code to the same place and keep the room data at the same addresses: the
  decoder serves them all. `tools/build.py` picks the build by its CRC and passes the two calls'
  targets to the code (`DRIVE_AUDIO`, `UPDATE_MODE`).

## 3. The hack

- **The margins** are not the nametables': Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/zelda1.rs`) builds, for each row of the playfield, the
  screens left and right of the one the centre shows from the game's own room data, as
  `LayoutRoomOW` builds a screen (the 112 screens of the overworld checked against the game's tile
  map). It finds the row's place by matching the centre against the room in play and its
  neighbours, so the margins follow the scrolling from one screen to the next, across and down.
  Past the grid's edges, in the status bar, in the dungeons, the caves and the menus the margins
  stay empty.
- **The frame's settings** (`wide_nmi`, in place of `JSR DriveAudio`: `$E561`, Japan `$E473`):
  the margin asked for (the host's, whole tiles), the overclock (`no_slowdown`), then the game's
  sound. The extents stay as Zaxnes powers them on, the decoder limiting what it shows.
- **Invincible** (`wide_update`, in place of `JSR UpdateMode`: `$E570`, Japan `$E4BF`; only with
  the aid on): `Link_BeHarmed` runs from PRG-RAM, so a hook in the ROM would never be seen once
  the game has copied its code. For the update's time only, the copy's `LDY InvRing` (`$7B5B`)
  becomes `JSR wide_harm`, which makes the damage 0 and reads the ring's level as the game does
  (the `BEQ` after it kept); the game's three bytes are written back as soon as the update
  returns. A savestate is made at the game's wait, after the frame: it never holds the hack's
  bytes, nor does the battery file.

## 4. Options and aids

| Bit | Key | Label | Default | Places |
|---|---|---|---|---|
| 1 | `invincible` | Invincible | off | `$E570`, Japan `$E4BF` (`JSR UpdateMode`): `wide_update`; a hit deals no damage (the push back and the sound stay the game's) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006` = 255 in `wide_nmi`: nearly a frame more of CPU time |

The bits are the common ones of every widescreen pack (1 invincible, 2 no slowdown; until
2026-12-26 they were 0 and 1).

Not here, for this game (owner's word 2026-12-26: "Zelda 1 c'est particulier"):

- Enemies in the margins, asleep enemies, edge spawns, the reserve and the slotless sleepers:
  the monsters belong to the room in play, made when its screen is reached and the scroll has
  ended (each room a few fixed slots). The neighbouring rooms the margins show hold nobody until
  Link walks in, so nothing lives or waits there. No generator makes monsters at the screen's
  edge.
- Link's attacks limited to 4:3: the sword beam and the arrows end at the room's edge, which is
  the screen's; past it there is nothing to hit.
- Smooth scrolling: the picture moves only while Link changes screen, by whole pixels each frame
  and no fraction; the rest of the time it is still.
- Level select: the game is one world, its levels entered by walking into them; there are no
  stages to step through.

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
- The other builds (USA Rev 1, Europe, Japan): a new game started from power-on (the title, a
  name registered, its file chosen), then the same walk for 3000 frames: the margins of the start
  and the screen above, the hearts full with `invincible` (off, Link dies in the Japanese build);
  off, Europe's RAM and PRG-RAM the same as the game's at frames 1000 and 2000, Japan's the same but
  for 4 stack bytes below the stack pointer (the hook's call), no state of the game.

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
OPT_NO_SLOWDOWN = $04           ; no_slowdown (the common bit 2)

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef NO_SLOWDOWN_LINES
NO_SLOWDOWN_LINES = 255
.endif

; The game.
; The builds' places (tools/build.py passes them for each build): the frame's sound, JSR
; DriveAudio (USA and Japan $9825, Europe $9810), and its update, JSR UpdateMode (USA and Europe
; $EB30, Japan $EB70).
.ifndef DRIVE_AUDIO
DRIVE_AUDIO     = $9825         ; bank 0, mapped by the game just before
.endif
.ifndef UPDATE_MODE
UPDATE_MODE     = $EB30
.endif
DAMAGE_LOW      = $0E           ; Link_BeHarmed's damage: [0E] low, [0D] high
DAMAGE_HIGH     = $0D
INV_RING        = $0662

.segment "CODE"
.org $2000

; The frame's sound (in place of JSR DriveAudio: USA and Europe $E561 in the NMI, Japan $E473 in
; the main loop after the NMI's signal; bank 0 mapped): the settings of the frame.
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
; while the frame's update runs (JSR UpdateMode: $E570 in the NMI, Japan $E4BF in the main loop):
; the game's bytes are back before it returns, so a savestate (made at the game's wait) and the battery file never
; hold them. In place of LDY InvRing ($7B5B, the BEQ after it kept): the damage made 0, so that no
; heart is lost, the push back and the sound kept; the ring's level read as the game does.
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
"""Builds The Legend of Zelda widescreen hack packs: USA, Europe, Japan.

Usage: python -I tools/build.py <Legend of Zelda, The (USA|Europe) or Zelda no Densetsu 1 (Japan).nes>
       --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): MMC1 (8 banks of 16 KiB, the last fixed at
$C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/zelda1.rs), from the game's room data.

One pack a build: the USA's (NTSC; its Rev 1, Collector's Edition and GameCube Edition have the
same code where the hack hooks and checks it, and take it), Europe's (PAL; its Rev 1 takes it),
Japan's (the 1994 cartridge, NTSC: its frame runs in the main loop after the NMI's signal, the
same calls at other places).
"""

MAPPERS = (1,)
PRG_BANKS = 8

# The builds: data CRC (header excluded) -> name, region, the places of JSR DriveAudio and
# JSR UpdateMode (fixed bank), their targets, the place of the code's copy to PRG-RAM (bank 1).
BUILDS = {
    0x3FE272FB: dict(name='The Legend of Zelda (USA) widescreen', region='ntsc',
                     audio=0xE561, drive_audio=0x9825, update=0xE570, update_mode=0xEB30,
                     copy=0x8D00),
    0xED7F5555: dict(name='The Legend of Zelda (Europe) widescreen', region='pal',
                     audio=0xE561, drive_audio=0x9810, update=0xE570, update_mode=0xEB30,
                     copy=0x8D00),
    0x7AE0BF3C: dict(name='Zelda no Densetsu 1 (Japan) widescreen', region='ntsc',
                     audio=0xE473, drive_audio=0x9825, update=0xE4BF, update_mode=0xEB70,
                     copy=0x8D07),
}
BUILD = None                    # set by main()


def le(word):
    return f'{word & 0xFF:02x} {word >> 8:02x}'


def hooks():
    """The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address
    of the fixed bank. The frame's sound (JSR DriveAudio, bank 0 just mapped): its settings."""
    return [(BUILD['audio'], '20 ' + le(BUILD['drive_audio']), lambda s: jsr(s['wide_nmi']))]


def checks():
    """The game's code the hack relies on: (place, length): the sound the hook goes on to (bank
    0), the update, the copy of bank 1's code from $A500 to $6C90 (bank 1), Link_BeHarmed's
    LDY InvRing / BEQ (bank 1 $B3CB, copied to $7B5B)."""
    return [((0, BUILD['drive_audio']), 0x06), (BUILD['update_mode'], 0x06),
            ((1, BUILD['copy']), 0x10), ((1, 0xB3CB), 0x05)]


def aids():
    """The aids: (component, label, label_fr, hooks). Invincible: Link_BeHarmed runs from the
    game's PRG-RAM copy of bank 1's code; the update (JSR UpdateMode) is wrapped so that its
    LDY InvRing calls the hack's code for that time only, the damage made 0 there (no heart lost,
    the push back kept)."""
    return [('invincible', 'Invincible', 'Invincible', [
        (BUILD['update'], '20 ' + le(BUILD['update_mode']), lambda s: jsr(s['wide_update'])),
    ])]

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
    code, sym = assemble([f'DRIVE_AUDIO=${BUILD["drive_audio"]:04X}',
                          f'UPDATE_MODE=${BUILD["update_mode"]:04X}'] + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(BUILD['name'], code[:used], region=BUILD['region'], mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in checks():
        core.check(*pack_place(address), length)
    for address, original, new in hooks():
        hook(core, address, original, new)
    for component, label, label_fr, places in aids():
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
    global BUILD
    BUILD = BUILDS.get(zlib.crc32(data))
    assert BUILD, 'not a Legend of Zelda build this hack knows'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
